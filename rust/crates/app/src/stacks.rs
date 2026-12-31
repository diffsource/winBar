//! App folders and the folder shelf: StackFolderPalette.cs, IdentityStackProtocol.cs,
//! StackFolderPopup.cs and FolderStackPopup.cs.
//!
//! The helper in Explorer draws the folder tiles on the taskbar and reports hover, clicks and
//! drops. This module builds the `WBS1` snapshot it draws from and shows an open folder or the
//! folder shelf as a Direct2D surface.
//!
//! An open folder has an on-demand search field, a bounded scrollable grid and drag-out to the
//! taskbar. No background scan is needed; the list is rebuilt only when a folder opens.

use crate::bindings::*;
use crate::cycle::{self, AppWindow};
use crate::gfx::{Align, Canvas, Surface};
use crate::settings::{AppStacks, Settings, StackGroup, StackMember};
use crate::win::{self, Rect};
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::time::{Duration, Instant};
use windows_core::PCWSTR;

/// A completed shell lookup wakes the UI thread; no timer runs for folder icons.
pub const WM_STACK_ICONS: u32 = 0x8000 + 52;

/// A shell extension may stall inside SHParseDisplayName. A burst of folder switches must not
/// create an unbounded number of blocked threads in the background.
static ACTIVE_ICON_WORKERS: AtomicUsize = AtomicUsize::new(0);
const MAX_ICON_WORKERS: usize = 2;
// Settings accepts at most twelve members in a valid folder. Keep startup prefetch bounded even
// if a hand-edited settings file contains more; opening the folder can still load the rest.
const MAX_PREFETCH_MEMBERS_PER_GROUP: usize = 12;

struct WorkerPermit;

impl WorkerPermit {
    fn reserve() -> Option<Self> {
        let mut active = ACTIVE_ICON_WORKERS.load(Ordering::Acquire);
        loop {
            if active >= MAX_ICON_WORKERS {
                return None;
            }
            match ACTIVE_ICON_WORKERS.compare_exchange_weak(
                active,
                active + 1,
                Ordering::AcqRel,
                Ordering::Acquire,
            ) {
                Ok(_) => return Some(Self),
                Err(current) => active = current,
            }
        }
    }
}

impl Drop for WorkerPermit {
    fn drop(&mut self) {
        ACTIVE_ICON_WORKERS.fetch_sub(1, Ordering::AcqRel);
    }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
struct IconKey {
    app_id: String,
    launch_path: Option<String>,
}

impl From<&StackMember> for IconKey {
    fn from(member: &StackMember) -> Self {
        Self {
            app_id: member.app_id.clone(),
            launch_path: member.launch_path.clone(),
        }
    }
}

/// HICONs are process-wide Win32 handles. Store the integer value so a worker can hand
/// ownership to the UI thread without carrying a Rust raw pointer across threads.
struct Icon(isize);

impl Icon {
    fn new(icon: HICON) -> Self {
        Self(icon as isize)
    }

    fn handle(&self) -> HICON {
        self.0 as HICON
    }
}

impl Drop for Icon {
    fn drop(&mut self) {
        if self.0 != 0 {
            let _ = unsafe { DestroyIcon(self.handle()) };
        }
    }
}

struct PendingIcons {
    keys: Vec<IconKey>,
    receiver: Receiver<Vec<(IconKey, Arc<Icon>)>>,
    cancel: Arc<AtomicBool>,
}

/// Reuse shell icons across popup opens. New lookups never block the message loop; the bounded
/// cache owns at most one icon per member and a closed popup may keep its own Arc briefly.
#[derive(Default)]
pub struct IconCache {
    icons: HashMap<IconKey, Arc<Icon>>,
    pending: Option<PendingIcons>,
    prefetched: Option<AppStacks>,
}

impl IconCache {
    fn get(&self, member: &StackMember) -> Option<Arc<Icon>> {
        self.icons.get(&IconKey::from(member)).cloned()
    }

    /// Begin the first icon lookup when folders become available, instead of after the first
    /// popup is already painted. A settings refresh normally does no work beyond a comparison.
    pub fn prefetch(&mut self, stacks: &AppStacks) -> bool {
        if self.prefetched.as_ref() == Some(stacks) {
            return false;
        }
        if !stacks.enabled {
            self.prefetched = Some(stacks.clone());
            return true;
        }
        let members: Vec<StackMember> = stacks
            .groups
            .iter()
            .take(4)
            .filter(|group| group.enabled)
            .flat_map(|group| stack_members_limited(group, MAX_PREFETCH_MEMBERS_PER_GROUP))
            .collect();
        self.ensure(&members);
        // If both bounded shell workers are busy, let the next normal refresh retry.
        if self.pending.is_some()
            || members
                .iter()
                .all(|member| self.icons.contains_key(&IconKey::from(member)))
        {
            self.prefetched = Some(stacks.clone());
        }
        true
    }

    fn ensure(&mut self, members: &[StackMember]) {
        // A failed COM initialization disconnects the channel without posting a message.
        // Reap it now so a later opening can retry the same folder.
        let _ = self.complete();
        let mut missing: Vec<(IconKey, StackMember)> = Vec::new();
        for member in members {
            let key = IconKey::from(member);
            if !self.icons.contains_key(&key) && !missing.iter().any(|(known, _)| known == &key) {
                missing.push((key, member.clone()));
            }
        }
        let keys: Vec<IconKey> = missing.iter().map(|(key, _)| key.clone()).collect();
        // Opening one folder must not cancel an in-flight prefetch for all folders.
        if self
            .pending
            .as_ref()
            .is_some_and(|p| keys.iter().all(|key| p.keys.contains(key)))
        {
            return;
        }
        if let Some(old) = self.pending.take() {
            old.cancel.store(true, Ordering::Release);
        }
        if missing.is_empty() {
            return;
        }
        let Some(permit) = WorkerPermit::reserve() else {
            // A stalled shell extension cannot block opening or consume more threads.
            return;
        };
        let (sender, receiver) = mpsc::channel();
        let cancel = Arc::new(AtomicBool::new(false));
        self.pending = Some(PendingIcons {
            keys,
            receiver,
            cancel: cancel.clone(),
        });
        let shell = crate::gfx::SHELL.load(Ordering::Acquire) as isize;
        let started = std::thread::Builder::new()
            .name("winBar folder icons".into())
            .spawn(move || {
                let _permit = permit;
                // SHParseDisplayName may load shell extensions; it belongs on a COM-initialized
                // worker, never on the single GetMessage thread that must show the popup promptly.
                if unsafe { CoInitializeEx(core::ptr::null_mut(), 2) }.is_err() {
                    return;
                }
                let mut found = Vec::with_capacity(missing.len());
                for (key, member) in missing {
                    if cancel.load(Ordering::Acquire) {
                        break;
                    }
                    found.push((key, Arc::new(Icon::new(app_icon(&member)))));
                }
                unsafe { CoUninitialize() };
                if !cancel.load(Ordering::Acquire) && sender.send(found).is_ok() {
                    let _ = unsafe { PostMessageW(shell as HWND, WM_STACK_ICONS, 0, 0) };
                }
            });
        if started.is_err() {
            // A resource-starved system still gets a usable folder with initials. Retry on
            // its next opening instead of panicking on the message loop.
            self.pending = None;
        }
    }

    /// Called only on the posted completion message. Dropping a canceled receiver frees any
    /// icons the worker resolved before it noticed cancellation.
    pub fn complete(&mut self) -> bool {
        let Some(pending) = self.pending.as_ref() else {
            return false;
        };
        let found = match pending.receiver.try_recv() {
            Ok(found) => found,
            Err(TryRecvError::Empty) => return false,
            Err(TryRecvError::Disconnected) => {
                self.pending = None;
                return false;
            }
        };
        self.pending = None;
        // Shell lookups can fail briefly while Explorer is starting. A null handle still paints
        // the initial, but it must not prevent the next folder opening from trying again.
        let resolved = found
            .iter()
            .filter(|(_, icon)| !icon.handle().is_null())
            .count();
        if self.icons.len() + resolved > 48 {
            self.icons.clear();
        }
        for (key, icon) in found {
            if !icon.handle().is_null() {
                self.icons.insert(key, icon);
            }
        }
        true
    }
}

fn stack_members(group: &StackGroup) -> Vec<StackMember> {
    stack_members_limited(group, usize::MAX)
}

fn stack_members_limited(group: &StackGroup, limit: usize) -> Vec<StackMember> {
    if !group.members.is_empty() {
        return group.members.iter().take(limit).cloned().collect();
    }
    group
        .launch_paths
        .iter()
        .take(limit)
        .map(|path| StackMember {
            app_id: path.clone(),
            name: std::path::Path::new(path)
                .file_stem()
                .map_or_else(|| path.clone(), |name| name.to_string_lossy().into_owned()),
            launch_path: Some(path.clone()),
        })
        .collect()
}

/// Folder colors, RGB.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    pub surface: u32,
    pub folder: u32,
    pub text: u32,
    pub muted: u32,
    pub edge: u32,
    /// Opaque Edge Islands treatment for the folder and its own window previews.
    pub islands: bool,
}

/// The taskbar treatment on the popup's own monitor, sampled when the folder opens.
#[derive(Clone, Copy)]
pub struct PopupLook {
    pub style: u32,
    /// Effective ABGR tint from the same resolver as the Explorer snapshot.
    pub accent_color: u32,
}

fn luminance(rgb: u32) -> f64 {
    let [_, r, g, b] = rgb.to_be_bytes();
    (0.2126 * f64::from(r) + 0.7152 * f64::from(g) + 0.0722 * f64::from(b)) / 255.0
}

fn blend(from: u32, to: u32, amount: f64) -> u32 {
    let [_, fr, fg, fb] = from.to_be_bytes();
    let [_, tr, tg, tb] = to.to_be_bytes();
    let mix = |a: u8, b: u8| {
        (f64::from(a) * (1.0 - amount) + f64::from(b) * amount).round_ties_even() as u32
    };
    mix(fr, tr) << 16 | mix(fg, tg) << 8 | mix(fb, tb)
}

fn relative_luminance(rgb: u32) -> f64 {
    let [_, r, g, b] = rgb.to_be_bytes();
    let linear = |value: u8| {
        let value = f64::from(value) / 255.0;
        if value <= 0.04045 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b)
}

fn contrast_ratio(a: u32, b: u32) -> f64 {
    let a = relative_luminance(a);
    let b = relative_luminance(b);
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// Worst contrast across black/white windows behind the translucent shell. `hover` models the
/// brighter tile or search surface painted on top of it.
fn worst_glass_contrast(foreground: u32, surface: u32, alpha: f64, hover: f64) -> f64 {
    [0, 0xFFFFFF]
        .into_iter()
        .flat_map(|background| {
            let shell = blend(background, surface, alpha);
            [shell, blend(shell, 0xFFFFFF, hover)]
        })
        .map(|background| contrast_ratio(foreground, background))
        .fold(f64::INFINITY, f64::min)
}

/// Keep normal text at 4.5:1 even when a custom tint sits on an opposite-color window. Medium
/// tints use a denser shell because neither dark nor light text is reliable over a wide blend.
fn glass_treatment(surface: u32) -> (u32, f64, u32, u32) {
    let base = if luminance(surface) > 0.55 {
        0.92
    } else {
        0.88
    };
    glass_treatment_at(surface, base)
}

fn glass_treatment_at(surface: u32, minimum_alpha: f64) -> (u32, f64, u32, u32) {
    let light = luminance(surface) > 0.55;
    let candidates = if light {
        [0x18273D, 0x000000, 0xFFFFFF]
    } else {
        [0xFFFFFF, 0x18273D, 0x000000]
    };
    // Some mid-tone tints have no color with 4.5:1 contrast both on an idle tile and
    // on its light hover. Gently deepen the same tint before giving up translucency.
    for painted in [
        surface,
        blend(surface, 0, 0.10),
        blend(surface, 0, 0.20),
        blend(surface, 0xFFFFFF, 0.10),
        blend(surface, 0xFFFFFF, 0.20),
    ] {
        for alpha in [minimum_alpha, minimum_alpha.max(0.96), 1.0] {
            for text in candidates {
                if worst_glass_contrast(text, painted, alpha, 0.12) >= 4.5 {
                    let softer = if text == 0xFFFFFF { 0xEEF3FA } else { 0x46566F };
                    let muted = if worst_glass_contrast(softer, painted, alpha, 0.0) >= 4.5 {
                        softer
                    } else {
                        text
                    };
                    return (painted, alpha, text, muted);
                }
            }
        }
    }
    (blend(surface, 0, 0.80), 1.0, 0xFFFFFF, 0xFFFFFF)
}

fn visible_accent(folder: u32, surface: u32, alpha: f64, hover: f64) -> u32 {
    if worst_glass_contrast(folder, surface, alpha, hover) >= 3.0 {
        return folder;
    }
    for amount in [0.2, 0.4, 0.6, 0.8, 1.0] {
        for target in [0, 0xFFFFFF] {
            let candidate = blend(folder, target, amount);
            if worst_glass_contrast(candidate, surface, alpha, hover) >= 3.0 {
                return candidate;
            }
        }
    }
    if worst_glass_contrast(0, surface, alpha, hover)
        > worst_glass_contrast(0xFFFFFF, surface, alpha, hover)
    {
        0
    } else {
        0xFFFFFF
    }
}

fn islands_folder_mark(folder: u32) -> u32 {
    visible_accent(folder, 0x000000, 1.0, 0.0)
}

#[derive(Clone, Copy)]
struct Glass {
    painted: u32,
    alpha: f64,
    text: u32,
    muted: u32,
    light: bool,
    mark: u32,
}

impl Glass {
    fn new(palette: Palette) -> Self {
        let (painted, alpha, text, muted) = glass_treatment(palette.surface);
        Self::from_treatment(palette, painted, alpha, text, muted)
    }

    fn for_style(palette: Palette, style: u32) -> Self {
        // The popup is intentionally denser than the taskbar so text stays readable over any
        // foreground window. Solid/tinted styles stay opaque; acrylic has the lightest shell.
        let alpha = match style {
            1 => 0.90,
            2 => 1.0,
            3 => 0.92,
            4 => 0.87,
            5 => 0.94,
            _ => 0.96,
        };
        let (painted, alpha, text, muted) = glass_treatment_at(palette.surface, alpha);
        Self::from_treatment(palette, painted, alpha, text, muted)
    }

    fn from_treatment(palette: Palette, painted: u32, alpha: f64, text: u32, muted: u32) -> Self {
        let light = luminance(painted) > 0.55;
        let mark = visible_accent(
            palette.folder,
            painted,
            alpha,
            if light { 0.12 } else { 0.08 },
        );
        Self {
            painted,
            alpha,
            text,
            muted,
            light,
            mark,
        }
    }
}

/// `StackFolderPalette.For`.
pub fn palette(s: &Settings, group: &StackGroup) -> Palette {
    if s.dock_shape == 1 {
        return Palette {
            surface: 0x000000,
            folder: group.folder_color.unwrap_or(0x0A84FF),
            text: 0xFFFFFF,
            muted: 0xA6A6A6,
            edge: 0x666666,
            islands: true,
        };
    }
    let theme = s.theme();
    let tint = s.color & 0xFF_FFFF;
    let surface = theme.map_or(
        match s.style {
            2 => blend(0x1A2637, tint, 0.72),
            3 | 4 => blend(0x1E2B3E, tint, 0.50),
            5 => 0xE1E9F4,
            _ => 0x1E2B3E,
        },
        |t| t.preview_base,
    );
    let folder = match (group.folder_color, theme) {
        (Some(color), _) => color,
        (None, Some(t)) if t.id == "clarity" => t.preview_tint,
        (None, Some(t)) => t.accent,
        (None, None) if matches!(s.style, 2..=4) => blend(tint, 0xFFFFFF, 0.38),
        (None, None) => 0x7FAFE2,
    };
    let light = luminance(surface) > 0.55;
    // This palette is also serialized on the Engine::apply path. Keep it cheap; the
    // backdrop-aware contrast calculation belongs to the popup paint path only.
    let (text, muted) = if light {
        (0x18273D, 0x46566F)
    } else {
        (0xFFFFFF, 0xEEF3FA)
    };
    Palette {
        surface,
        folder,
        text,
        muted,
        edge: if light { 0xA3B7CF } else { 0x6984A9 },
        islands: false,
    }
}

/// A clear or Windows-default bar has no dependable tint in settings.json. Resolve its popup
/// surface once when opened from the system mode; the matching taskbar tile uses the same mode.
fn popup_palette(s: &Settings, group: &StackGroup, look: PopupLook) -> Palette {
    let mut result = palette(s, group);
    if result.islands {
        return result;
    }
    if matches!(look.style, 0 | 1) || look.accent_color >> 24 == 0 {
        set_system_popup_surface(&mut result, crate::win::system_uses_light_theme());
    } else {
        // Match the tile's light/dark tint direction while keeping the popup dense enough for
        // text over a window. The folder pigment still comes from the user's group or theme.
        let tint = (look.accent_color & 0xFF) << 16
            | (look.accent_color & 0xFF00)
            | (look.accent_color >> 16 & 0xFF);
        let light = luminance(tint) > 0.55;
        result.surface = blend(
            if light { 0xEAEFF6 } else { 0x18202B },
            tint,
            if light { 0.16 } else { 0.27 },
        );
        if light {
            result.text = 0x18273D;
            result.muted = 0x46566F;
            result.edge = 0xA3B7CF;
        } else {
            result.text = 0xFFFFFF;
            result.muted = 0xEEF3FA;
            result.edge = 0x6984A9;
        }
    }
    result
}

fn set_system_popup_surface(palette: &mut Palette, light: bool) {
    if light {
        palette.surface = 0xE9EEF4;
        palette.text = 0x18273D;
        palette.muted = 0x46566F;
        palette.edge = 0xA3B7CF;
    } else {
        palette.surface = 0x20232A;
        palette.text = 0xFFFFFF;
        palette.muted = 0xCDD3DB;
        palette.edge = 0x65727F;
    }
}

/// `StackFolderPalette.Contrast`: text color on `background`.
pub fn contrast(background: u32) -> u32 {
    if luminance(background) > 0.56 {
        0x192739
    } else {
        0xFFFFFF
    }
}

/// `IdentityStackProtocol.Send`: the `WBS1` payload. One unusable group (hand-edited, or a
/// disabled group sharing an app with another) goes out empty instead of blocking the others.
pub fn payload(s: &Settings) -> Option<Vec<u8>> {
    let groups = &s.app_stacks.groups;
    if groups.len() > 4 {
        return None;
    }
    let mut seen: Vec<String> = Vec::new();
    let mut wire: [proto::StackGroup; 4] = Default::default();
    for (slot, out) in wire.iter_mut().enumerate() {
        out.glyphs = [0x20; 4];
        let Some(group) = groups.get(slot) else {
            continue;
        };
        let mut ids: Vec<String> = group
            .members
            .iter()
            .map(|m| m.app_id.trim().to_string())
            .collect();
        let unusable = ids.len() == 1
            || ids.len() > 12
            || ids
                .iter()
                .any(|id| id.is_empty() || id.encode_utf16().count() > 256 || id.contains('\0'))
            || ids
                .iter()
                .enumerate()
                .any(|(i, a)| ids[..i].iter().any(|b| b.eq_ignore_ascii_case(a)))
            || ids
                .iter()
                .any(|id| seen.iter().any(|s| s.eq_ignore_ascii_case(id)));
        let members: &[StackMember] = if unusable {
            ids.clear();
            &[]
        } else {
            &group.members
        };
        seen.extend(ids.iter().cloned());
        out.color = 0xFF00_0000 | palette(s, group).folder;
        for (i, glyph) in out.glyphs.iter_mut().enumerate() {
            let mut unit = match members.get(i) {
                Some(m) => m.name.trim().encode_utf16().next().unwrap_or(0),
                None => 0x20,
            };
            if i == 3 && members.len() > 4 {
                unit = u16::from(b'+');
            }
            if (0xD800..=0xDFFF).contains(&unit) || unit < 0x20 || (0x7F..=0x9F).contains(&unit) {
                unit = u16::from(b'?');
            }
            *glyph = upper(unit);
        }
        out.open_on_click = group.open_on_click;
        out.ids = ids.iter().map(|id| id.encode_utf16().collect()).collect();
    }
    proto::encode_stacks(&wire)
}

/// `char.ToUpperInvariant` for one UTF-16 unit.
fn upper(unit: u16) -> u16 {
    let Some(c) = char::from_u32(u32::from(unit)) else {
        return unit;
    };
    let mut up = c.to_uppercase();
    match (up.next(), up.next()) {
        (Some(u), None) if u32::from(u) <= 0xFFFF => u32::from(u) as u16,
        _ => unit,
    }
}

/// The large shell icon of an app (`StackAppIcon`), or null. The caller destroys it.
pub(crate) fn app_icon(member: &StackMember) -> HICON {
    let mut info = SHFILEINFOW::default();
    let size = size_of::<SHFILEINFOW>() as u32;
    if !member.app_id.contains('\\') {
        let name = win::wide(&format!("shell:AppsFolder\\{}", member.app_id));
        let mut pidl: LPITEMIDLIST = core::ptr::null_mut();
        unsafe {
            if SHParseDisplayName(
                PCWSTR(name.as_ptr()),
                core::ptr::null_mut(),
                &mut pidl,
                0,
                core::ptr::null_mut(),
            )
            .is_ok()
                && !pidl.is_null()
            {
                SHGetFileInfoW(PCWSTR(pidl as *const u16), 0, &mut info, size, 0x100 | 0x8); // SHGFI_ICON | SHGFI_PIDL
                CoTaskMemFree(pidl.cast());
            }
        }
    }
    if info.hIcon.is_null()
        && let Some(path) = &member.launch_path
    {
        return path_icon(path);
    }
    info.hIcon
}

fn path_icon(path: &str) -> HICON {
    let mut info = SHFILEINFOW::default();
    let path = win::wide(path);
    unsafe {
        SHGetFileInfoW(
            PCWSTR(path.as_ptr()),
            0,
            &mut info,
            size_of::<SHFILEINFOW>() as u32,
            0x100, // SHGFI_ICON
        )
    };
    info.hIcon
}

fn shell_open(target: &str, directory: Option<&str>) -> bool {
    let (open, target) = (win::wide("open"), win::wide(target));
    let directory = directory.map(win::wide);
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        // SEE_MASK_FLAG_NO_UI: no error box. It would run a modal loop while the engine is busy
        // with this click, and a failed AppId launch falls back to the launch path anyway.
        fMask: 0x400,
        lpVerb: PCWSTR(open.as_ptr()),
        lpFile: PCWSTR(target.as_ptr()),
        lpDirectory: directory
            .as_ref()
            .map_or(PCWSTR::null(), |d| PCWSTR(d.as_ptr())),
        nShow: 1, // SW_SHOWNORMAL
        ..Default::default()
    };
    unsafe { ShellExecuteExW(&mut info) }.as_bool()
}

/// Launches an app file the user picked; false when it is missing or unsafe (`AppStackLauncher`).
pub fn launch_path(path: &str) -> bool {
    let directory = std::path::Path::new(path)
        .parent()
        .and_then(|p| p.to_str())
        .map(str::to_string);
    crate::settings::is_safe_launch_path(path)
        && std::path::Path::new(path).is_file()
        && shell_open(path, directory.as_deref())
}

/// `StackFolderPopup.OpenApp`: the app through its AppId, else its launch path.
pub fn open_app(member: &StackMember) -> bool {
    (!member.app_id.contains('\\')
        && shell_open(&format!("shell:AppsFolder\\{}", member.app_id), None))
        || member.launch_path.as_deref().is_some_and(launch_path)
}

/// The visible windows of a member, most recently active first (Z order).
pub fn member_windows<'a>(member: &StackMember, windows: &'a [AppWindow]) -> Vec<&'a AppWindow> {
    windows
        .iter()
        .filter(|window| {
            if window
                .app_id
                .as_deref()
                .is_some_and(|id| id.eq_ignore_ascii_case(&member.app_id))
            {
                return true;
            }
            // Packaged apps can share a host EXE, so a mismatched AppId cannot fall back to
            // that path. Classic apps still use their selected EXE when their process advertises
            // a different optional identity.
            !member.app_id.contains('!')
                && member
                    .launch_path
                    .as_deref()
                    .is_some_and(|path| window.path.eq_ignore_ascii_case(path))
        })
        .collect()
}

/// Classic apps with a selected EXE path need no extra process identity lookup.
pub fn needs_identity_scan(member: &StackMember) -> bool {
    member.launch_path.is_none() || member.app_id.contains('!')
}

/// Opens a folder of the shelf.
pub fn open_folder(path: &str) {
    shell_open(path, None);
}

enum Target {
    App(StackMember),
    Folder(String),
}

struct Tile {
    target: Target,
    label: String,
    icon: Option<Arc<Icon>>,
    running: bool,
    recent: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Owner {
    /// An app folder: the taskbar and the group's slot. `keyboard` when a shortcut opened it.
    Stack {
        bar: isize,
        slot: usize,
        keyboard: bool,
    },
    Shelf,
}

/// What a click in a popup asks the caller to do.
pub enum Click {
    App {
        slot: usize,
        member: StackMember,
        anchor: Rect,
    },
    Menu {
        slot: usize,
        member: StackMember,
    },
    Extract {
        slot: usize,
        member: StackMember,
        point: (i32, i32),
    },
    Folder(String),
    Close,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Hit {
    Tile(usize),
    Search,
    Close,
}

#[derive(Debug, PartialEq)]
enum ReleaseAction {
    Extract(usize),
    Activate(Hit),
}

/// A stack tile only acts on a release if its press still belongs to this popup. Capture can be
/// stolen by Explorer during a drag, and the next release must not launch the app by accident.
fn release_action(
    owner: Owner,
    pressed: Option<(usize, i32, i32)>,
    dragging: bool,
    hit: Option<Hit>,
) -> Option<ReleaseAction> {
    if let Some((index, _, _)) = pressed {
        if dragging && matches!(owner, Owner::Stack { .. }) {
            return Some(ReleaseAction::Extract(index));
        }
        return (hit == Some(Hit::Tile(index)))
            .then_some(ReleaseAction::Activate(Hit::Tile(index)));
    }
    match hit? {
        Hit::Tile(_) if matches!(owner, Owner::Stack { .. }) => None,
        other => Some(ReleaseAction::Activate(other)),
    }
}

/// A precision wheel may report several partial deltas for one notch. Scroll only after a full
/// 120-unit step so a touchpad gesture does not skip multiple rows at once.
fn wheel_rows(remainder: &mut i32, delta: i32) -> i32 {
    let total = (*remainder).saturating_add(delta);
    *remainder = total % 120;
    total / 120
}

struct View {
    owner: Owner,
    title: String,
    subtitle: &'static str,
    empty: &'static str,
    tiles: Vec<Tile>,
    matches: Vec<usize>,
    query: String,
    input: Vec<u16>,
    search_hint: &'static str,
    search_empty: &'static str,
    search_focused: bool,
    scroll_row: usize,
    visible_rows: usize,
    palette: Palette,
    glass: Option<Glass>,
    mark: u32,
    hover: Option<Hit>,
    size: (f32, f32),
}

pub struct Popup {
    surface: Surface,
    view: View,
    anchor: Rect,
    bounds: Rect,
    scale: f32,
    entered: bool,
    outside_since: Option<Instant>,
    close_at: Option<Instant>,
    opened: Instant,
    pressed: Option<(usize, i32, i32)>,
    dragging: bool,
    wheel_remainder: i32,
}

/// A pointer on the same taskbar but away from the anchor has left this mouse-open folder.
/// The gap between its taskbar anchor and popup is outside `bar`, so it keeps the normal grace.
fn pointer_on_neighbor(
    owner: Owner,
    protected: bool,
    anchor: Rect,
    popup: Rect,
    bar: Rect,
    pointer: (i32, i32),
) -> bool {
    // The anchor is centered on the click point, which may be at one edge of a 32-DIP tile.
    // Keep a small horizontal corridor so crossing the tile itself cannot dismiss the popup.
    let near_anchor =
        pointer.0 >= anchor.left.saturating_sub(16) && pointer.0 < anchor.right.saturating_add(16);
    matches!(
        owner,
        Owner::Stack {
            keyboard: false,
            ..
        }
    ) && !protected
        && bar.contains(pointer.0, pointer.1)
        && !near_anchor
        && !popup.contains(pointer.0, pointer.1)
}

const CLOSE_BUTTON: (f32, f32, f32, f32) = (431.0, 20.0, 28.0, 28.0);
const STACK_SEARCH: (f32, f32, f32, f32) = (18.0, 56.0, 368.0, 34.0);
const STACK_GRID_Y: f32 = 101.0;
const STACK_ROW_HEIGHT: f32 = 90.0;
const ISLANDS_SEARCH: (f32, f32, f32, f32) = (18.0, 55.0, 196.0, 34.0);
const ISLANDS_GRID_Y: f32 = 101.0;
const ISLANDS_ROW_HEIGHT: f32 = 76.0;

impl View {
    fn compact(&self) -> bool {
        self.tiles.len() <= 4
    }

    fn search(&mut self) {
        self.query = String::from_utf16_lossy(&self.input);
        let needle = self.query.trim().to_lowercase();
        self.matches = self
            .tiles
            .iter()
            .enumerate()
            .filter(|(_, tile)| needle.is_empty() || tile.label.to_lowercase().contains(&needle))
            .map(|(index, _)| index)
            .collect();
        self.scroll_row = 0;
        self.hover = None;
    }

    fn scroll(&mut self, rows: i32) -> bool {
        if matches!(self.owner, Owner::Stack { .. }) && self.compact() {
            return false;
        }
        let columns = if self.owner == Owner::Shelf {
            4
        } else if self.palette.islands {
            2
        } else {
            3
        };
        let max = self
            .matches
            .len()
            .div_ceil(columns)
            .saturating_sub(self.visible_rows);
        let next = self
            .scroll_row
            .saturating_add_signed(rows as isize)
            .min(max);
        let changed = next != self.scroll_row;
        self.scroll_row = next;
        changed
    }

    fn visible(&self) -> impl Iterator<Item = (usize, usize)> + '_ {
        let (start, count) = match self.owner {
            Owner::Shelf => (self.scroll_row * 4, self.visible_rows * 4),
            Owner::Stack { .. } if self.compact() => (0, 4),
            Owner::Stack { .. } if self.palette.islands => {
                (self.scroll_row * 2, self.visible_rows * 2)
            }
            Owner::Stack { .. } => (self.scroll_row * 3, self.visible_rows * 3),
        };
        self.matches
            .iter()
            .skip(start)
            .take(count)
            .copied()
            .enumerate()
    }

    fn tile_rect(&self, i: usize) -> (f32, f32, f32, f32) {
        match self.owner {
            Owner::Shelf => (
                25.0 + (i % 4) as f32 * 105.0,
                88.0 + (i / 4) as f32 * 98.0,
                99.0,
                92.0,
            ),
            Owner::Stack { .. } if self.palette.islands => {
                let width = 94.0;
                let left = if self.compact() && self.tiles.len() <= 1 {
                    (self.size.0 - width) / 2.0
                } else {
                    18.0 + (i % 2) as f32 * 102.0
                };
                let top = if self.compact() {
                    if self.tiles.len() <= 2 {
                        39.0
                    } else {
                        38.0 + (i / 2) as f32 * 77.0
                    }
                } else {
                    ISLANDS_GRID_Y + (i / 2) as f32 * ISLANDS_ROW_HEIGHT
                };
                (left, top, width, 70.0)
            }
            Owner::Stack { .. } if self.compact() => {
                let width = 94.0;
                let left = if self.tiles.len() <= 1 {
                    (self.size.0 - width) / 2.0
                } else {
                    18.0 + (i % 2) as f32 * (width + 8.0)
                };
                let top = if self.tiles.len() <= 2 {
                    39.0
                } else {
                    38.0 + (i / 2) as f32 * 77.0
                };
                (left, top, width, 70.0)
            }
            Owner::Stack { .. } => (
                18.0 + (i % 3) as f32 * 124.0,
                STACK_GRID_Y + (i / 3) as f32 * STACK_ROW_HEIGHT,
                116.0,
                82.0,
            ),
        }
    }

    fn measure(&mut self) {
        let n = self.tiles.len();
        self.size = match self.owner {
            Owner::Shelf => (
                478.0,
                (85 + n.div_ceil(4).min(self.visible_rows) * 98 + 18).max(204) as f32,
            ),
            Owner::Stack { .. } if self.palette.islands && self.compact() => {
                (232.0, if n <= 2 { 128.0 } else { 205.0 })
            }
            Owner::Stack { .. } if self.palette.islands => (
                232.0,
                ISLANDS_GRID_Y
                    + n.div_ceil(2).min(self.visible_rows) as f32 * ISLANDS_ROW_HEIGHT
                    + 14.0,
            ),
            Owner::Stack { .. } if self.compact() => match n {
                0 | 1 => (180.0, 120.0),
                2 => (232.0, 120.0),
                _ => (232.0, 197.0),
            },
            Owner::Stack { .. } => (
                404.0,
                STACK_GRID_Y
                    + n.div_ceil(3).min(self.visible_rows) as f32 * STACK_ROW_HEIGHT
                    + 12.0,
            ),
        };
    }

    fn hit(&self, x: f32, y: f32) -> Option<Hit> {
        let inside = |(rx, ry, rw, rh): (f32, f32, f32, f32)| {
            x >= rx && y >= ry && x < rx + rw && y < ry + rh
        };
        if self.owner == Owner::Shelf && inside(CLOSE_BUTTON) {
            return Some(Hit::Close);
        }
        let search = if self.palette.islands {
            ISLANDS_SEARCH
        } else {
            STACK_SEARCH
        };
        if matches!(self.owner, Owner::Stack { .. }) && !self.compact() && inside(search) {
            return Some(Hit::Search);
        }
        self.visible()
            .find(|(position, _)| inside(self.tile_rect(*position)))
            .map(|(_, index)| Hit::Tile(index))
    }

    fn paint(&self, c: &Canvas, pressed: Option<usize>, tail_x: f32, tail_bottom: bool) {
        match self.owner {
            Owner::Shelf => self.paint_shelf(c),
            Owner::Stack { .. } => self.paint_stack(c, pressed, tail_x, tail_bottom),
        }
    }

    fn paint_stack(&self, c: &Canvas, pressed: Option<usize>, tail_x: f32, tail_bottom: bool) {
        if self.palette.islands {
            self.paint_islands_stack(c, pressed, tail_x, tail_bottom);
            return;
        }
        let p = self.palette;
        let (w, h) = self.size;
        let glass = self.glass.unwrap_or_else(|| Glass::new(p));
        let (painted, alpha, text, muted, light, mark) = (
            glass.painted,
            glass.alpha,
            glass.text,
            glass.muted,
            glass.light,
            glass.mark,
        );
        let compact = self.compact();
        let shell_radius = if compact { 28.0 } else { 24.0 };
        // A single translucent shell preserves legibility over either a light or dark window.
        c.fill_round_alpha((0.0, 0.0, w, h), shell_radius, painted, alpha as f32);
        c.outline_round_alpha(
            (0.7, 0.7, w - 1.4, h - 1.4),
            shell_radius - 0.7,
            1.0,
            p.edge,
            if light { 0.18 } else { 0.16 },
        );
        // A single small dot carries the chosen folder pigment. The title and app artwork
        // remain the first things to read, even when the folder uses a vivid custom color.
        c.ellipse((21.0, 22.0), 2.5, mark);
        c.text_ellipsis(
            &self.title,
            (32.0, 11.0, w - 51.0, 23.0),
            13.0,
            600,
            Align::Left,
            text,
        );
        if self.tiles.is_empty() {
            c.text(
                self.empty,
                (17.0, 50.0, w - 34.0, h - 62.0),
                12.0,
                400,
                Align::Center,
                muted,
            );
        }
        if !compact {
            c.fill_round_alpha(
                STACK_SEARCH,
                17.0,
                if light { 0xFFFFFF } else { 0xE8F4FF },
                if light { 0.20 } else { 0.07 },
            );
            if self.search_focused {
                c.outline_round_alpha(STACK_SEARCH, 17.0, 1.0, mark, 0.8);
            }
            c.glyph('\u{E721}', (27.0, 63.0, 16.0, 18.0), 13.0, muted);
            c.text(
                if self.query.is_empty() {
                    self.search_hint
                } else {
                    &self.query
                },
                (52.0, 59.0, 317.0, 27.0),
                12.0,
                400,
                Align::Left,
                if self.query.is_empty() { muted } else { text },
            );
            if self.matches.is_empty() {
                c.text(
                    self.search_empty,
                    (18.0, STACK_GRID_Y, w - 36.0, h - STACK_GRID_Y - 10.0),
                    12.0,
                    400,
                    Align::Center,
                    muted,
                );
            }
        }
        // GDI icons need an opaque base on this layered surface. A quiet, consistent plate
        // makes that requirement intentional while keeping the app icons dominant.
        let icon_back = blend(painted, p.folder, 0.05);
        for (i, index) in self.visible() {
            let tile = &self.tiles[index];
            let (x, y, tw, th) = self.tile_rect(i);
            let hovered = self.hover == Some(Hit::Tile(index));
            let held = pressed == Some(index);
            if hovered || held {
                c.fill_round_alpha(
                    (x, y, tw, th),
                    12.0,
                    if light { 0xFFFFFF } else { 0xDCEEFF },
                    if held {
                        if light { 0.20 } else { 0.13 }
                    } else if light {
                        0.12
                    } else {
                        0.08
                    },
                );
            }
            let (ix, iy, size) = (x + (tw - 39.0) / 2.0, y + 5.0, 39.0);
            // A tight opaque base keeps GDI icons with unusual alpha masks intact.
            c.fill_round((ix, iy, size, size), 11.0, icon_back);
            if tile.running && self.mark == 2 {
                c.outline_round_alpha((ix, iy, size, size), 11.0, 1.5, mark, 0.9);
            }
            let icon = tile
                .icon
                .as_ref()
                .map_or(core::ptr::null_mut(), |icon| icon.handle());
            if icon.is_null() {
                let initial: String = tile.label.chars().take(1).collect();
                c.text(
                    &initial.to_uppercase(),
                    (ix, iy, size, size),
                    17.0,
                    600,
                    Align::Center,
                    contrast(icon_back),
                );
            } else {
                c.icon(icon, (ix + 2.0, iy + 2.0), size - 4.0);
            }
            c.text_ellipsis(
                &tile.label,
                if compact {
                    (x + 5.0, y + 49.0, tw - 10.0, 18.0)
                } else {
                    (x + 5.0, y + 51.0, tw - 10.0, 19.0)
                },
                11.5,
                if hovered { 600 } else { 400 },
                Align::Center,
                text,
            );
            if tile.running {
                match self.mark {
                    0 => {
                        c.ellipse((x + tw - 16.0, y + 13.0), 3.0, mark);
                    }
                    1 => {
                        c.fill_round((x + tw - 26.0, y + 11.5, 14.0, 3.0), 1.5, mark);
                    }
                    _ => {}
                }
            }
            if tile.recent {
                c.fill_round((x + (tw - 14.0) / 2.0, y + 47.0, 14.0, 2.0), 1.0, mark);
            }
        }
        if !self.compact() && self.matches.len() > self.visible_rows * 3 {
            let rows = self.matches.len().div_ceil(3);
            let track = self.visible_rows as f32 * STACK_ROW_HEIGHT;
            let handle = track * (self.visible_rows as f32 / rows as f32);
            let offset =
                (track - handle) * (self.scroll_row as f32 / (rows - self.visible_rows) as f32);
            c.fill_round_alpha(
                (w - 7.0, STACK_GRID_Y + offset, 3.0, handle),
                1.5,
                p.edge,
                0.65,
            );
        }
    }

    /// Black island style: a small icon-first pill for a few apps, growing into a
    /// scrollable rectangle only when a folder needs the space. The tail stays outside the hit
    /// area, and the same tile geometry is used for painting and pointer input.
    fn paint_islands_stack(
        &self,
        c: &Canvas,
        pressed: Option<usize>,
        tail_x: f32,
        tail_bottom: bool,
    ) {
        let p = self.palette;
        let (w, h) = self.size;
        let compact = self.compact();
        let body_height = if tail_bottom && !compact { h - 10.0 } else { h };
        c.fill_round(
            (0.0, 0.0, w, body_height),
            if compact { 28.0 } else { 24.0 },
            0x000000,
        );
        if tail_bottom && !compact {
            c.triangle(
                [
                    (tail_x - 12.0, body_height - 1.0),
                    (tail_x + 12.0, body_height - 1.0),
                    (tail_x, h),
                ],
                0x000000,
            );
        }
        let folder_mark = islands_folder_mark(p.folder);
        c.ellipse((21.0, 22.0), 2.5, folder_mark);
        c.text_ellipsis(
            &self.title,
            (32.0, 11.0, w - 51.0, 23.0),
            13.0,
            600,
            Align::Left,
            0xFFFFFF,
        );
        if self.tiles.is_empty() {
            c.text(
                self.empty,
                (18.0, 49.0, w - 36.0, 48.0),
                12.0,
                400,
                Align::Center,
                0xA6A6A6,
            );
        }
        if !compact {
            c.fill_round_alpha(ISLANDS_SEARCH, 17.0, 0xFFFFFF, 0.07);
            if self.search_focused {
                c.outline_round(ISLANDS_SEARCH, 17.0, 1.0, 0x0A84FF);
            }
            c.glyph('\u{E721}', (27.0, 62.0, 16.0, 18.0), 13.0, 0xA6A6A6);
            c.text_ellipsis(
                if self.query.is_empty() {
                    self.search_hint
                } else {
                    &self.query
                },
                (50.0, 59.0, 160.0, 27.0),
                12.0,
                400,
                Align::Left,
                if self.query.is_empty() {
                    0xA6A6A6
                } else {
                    0xFFFFFF
                },
            );
            if self.matches.is_empty() {
                c.text(
                    self.search_empty,
                    (18.0, ISLANDS_GRID_Y, w - 36.0, 40.0),
                    12.0,
                    400,
                    Align::Center,
                    0xA6A6A6,
                );
            }
        }
        for (position, index) in self.visible() {
            let tile = &self.tiles[index];
            let (x, y, tw, th) = self.tile_rect(position);
            let hovered = self.hover == Some(Hit::Tile(index));
            let held = pressed == Some(index);
            if hovered || held {
                c.fill_round_alpha(
                    (x, y, tw, th),
                    15.0,
                    0xFFFFFF,
                    if held { 0.14 } else { 0.075 },
                );
            }
            let icon_area = (x + (tw - 40.0) / 2.0, y + 5.0, 40.0, 40.0);
            // DrawIconEx needs an opaque base for older icons. Keep it close to the black shell
            // so app artwork reads as the content rather than a row of decorative cards.
            c.fill_round(icon_area, 10.0, 0x121214);
            if tile.running && self.mark == 2 {
                c.outline_round_alpha(icon_area, 10.0, 1.0, 0x30D158, 0.88);
            }
            let icon = tile
                .icon
                .as_ref()
                .map_or(core::ptr::null_mut(), |icon| icon.handle());
            if icon.is_null() {
                let initial: String = tile.label.chars().take(1).collect();
                c.text(
                    &initial.to_uppercase(),
                    icon_area,
                    17.0,
                    600,
                    Align::Center,
                    0xFFFFFF,
                );
            } else {
                c.icon(icon, (icon_area.0 + 2.0, icon_area.1 + 2.0), 36.0);
            }
            c.text_ellipsis(
                &tile.label,
                (x + 4.0, y + 49.0, tw - 8.0, 17.0),
                11.5,
                if hovered { 600 } else { 500 },
                Align::Center,
                0xFFFFFF,
            );
            if tile.running {
                match self.mark {
                    0 => c.ellipse((x + tw - 14.0, y + 10.0), 2.5, 0x30D158),
                    1 => c.fill_round((x + tw - 23.0, y + 8.5, 10.0, 3.0), 1.5, 0x30D158),
                    _ => {}
                }
            }
            if tile.recent && !compact {
                c.fill_round((x + (tw - 12.0) / 2.0, y + 67.0, 12.0, 1.5), 0.75, 0x77777B);
            }
        }
        if !compact && self.matches.len() > self.visible_rows * 2 {
            let rows = self.matches.len().div_ceil(2);
            let track = self.visible_rows as f32 * ISLANDS_ROW_HEIGHT;
            let handle = track * (self.visible_rows as f32 / rows as f32);
            let offset =
                (track - handle) * (self.scroll_row as f32 / (rows - self.visible_rows) as f32);
            c.fill_round_alpha(
                (w - 7.0, ISLANDS_GRID_Y + offset, 2.5, handle),
                1.25,
                0xFFFFFF,
                0.40,
            );
        }
    }

    fn paint_shelf(&self, c: &Canvas) {
        let (w, h) = self.size;
        c.panel((w, h), 9.0, 0x1B2536, 0x5E779A);
        c.text(
            &self.title,
            (23.0, 15.0, 320.0, 33.0),
            21.0,
            700,
            Align::Left,
            0xFFFFFF,
        );
        c.text(
            self.subtitle,
            (25.0, 48.0, 360.0, 25.0),
            12.0,
            400,
            Align::Left,
            0xABC1E1,
        );
        let close_fill = if self.hover == Some(Hit::Close) {
            0x3A4F6C
        } else {
            0x2A3A50
        };
        c.fill_round(CLOSE_BUTTON, 14.0, close_fill);
        c.text("\u{00D7}", CLOSE_BUTTON, 16.0, 400, Align::Center, 0xFFFFFF);
        if self.tiles.is_empty() {
            c.text(
                self.empty,
                (22.0, 85.0, 434.0, 120.0),
                12.0,
                400,
                Align::Center,
                0xABC1E1,
            );
        }
        for (i, index) in self.visible() {
            let tile = &self.tiles[index];
            let (x, y, tw, th) = self.tile_rect(i);
            let fill = if self.hover == Some(Hit::Tile(index)) {
                0x34496A
            } else {
                0x28374D
            };
            c.fill_round((x, y, tw, th), 8.0, 0x3F5472);
            c.fill_round((x + 1.0, y + 1.0, tw - 2.0, th - 2.0), 7.0, fill);
            if let Some(icon) = tile
                .icon
                .as_ref()
                .map(|icon| icon.handle())
                .filter(|icon| !icon.is_null())
            {
                c.icon(icon, (x + (tw - 32.0) / 2.0, y + 14.0), 32.0);
            }
            c.text(
                &tile.label,
                (x + 6.0, y + 54.0, tw - 12.0, 30.0),
                12.0,
                400,
                Align::Center,
                0xFFFFFF,
            );
        }
        if self.matches.len() > self.visible_rows * 4 {
            let rows = self.matches.len().div_ceil(4);
            let track = self.visible_rows as f32 * 98.0;
            let handle = track * (self.visible_rows as f32 / rows as f32);
            let offset =
                (track - handle) * (self.scroll_row as f32 / (rows - self.visible_rows) as f32);
            c.fill_round_alpha((472.0, 88.0 + offset, 3.0, handle), 1.5, 0xABC1E1, 0.7);
        }
    }
}

/// Where a popup of `size` pixels goes: centered on `anchor`, above it in the lower half of
/// the screen and below it in the upper half, inside the working area.
fn place(anchor: Rect, (w, h): (i32, i32), gap: i32) -> Rect {
    let (cx, cy) = (
        anchor.left + anchor.width() / 2,
        anchor.top + anchor.height() / 2,
    );
    let screens = win::screens();
    let work = screens
        .iter()
        .find(|s| s.bounds.contains(cx, cy))
        .or_else(|| screens.iter().find(|s| s.primary))
        .map_or(anchor, |s| s.work);
    let x = (anchor.left + (anchor.width() - w) / 2)
        .clamp(work.left + 8, (work.right - w - 8).max(work.left + 8));
    let y = if cy > work.top + work.height() / 2 {
        anchor.top - gap - h
    } else {
        anchor.bottom + gap
    }
    .clamp(work.top, (work.bottom - h).max(work.top));
    Rect {
        left: x,
        top: y,
        right: x + w,
        bottom: y + h,
    }
}

/// Keep the entire popup inside the monitor's work area at high DPI. Larger grids show fewer
/// rows before reducing the scale; every row remains available through the wheel.
fn fit_view_to_work(view: &mut View, anchor: Rect, work: Rect, gap: i32, dpi: f32) -> f32 {
    let mut scale = dpi.min((work.width() - 16).max(1) as f32 / view.size.0);
    let room = (anchor.top - work.top)
        .max(work.bottom - anchor.bottom)
        .saturating_sub(gap + 8)
        .max(1);
    if view.owner == Owner::Shelf || !view.compact() {
        while view.visible_rows > 1 && view.size.1 * scale > room as f32 {
            view.visible_rows -= 1;
            view.measure();
        }
    }
    scale = scale.min(room as f32 / view.size.1);
    scale
}

impl Popup {
    fn show(mut view: View, anchor: Rect, gap: i32) -> Option<Self> {
        let surface = Surface::new(false)?;
        let mut scale = crate::gfx::dpi_scale(anchor);
        let (cx, cy) = (
            anchor.left + anchor.width() / 2,
            anchor.top + anchor.height() / 2,
        );
        let screens = win::screens();
        if let Some(work) = screens
            .iter()
            .find(|screen| screen.bounds.contains(cx, cy))
            .or_else(|| screens.iter().find(|screen| screen.primary))
            .map(|screen| screen.work)
        {
            scale = fit_view_to_work(&mut view, anchor, work, gap, scale);
        }
        let size = (
            (view.size.0 * scale).round() as i32,
            (view.size.1 * scale).round() as i32,
        );
        let mut popup = Self {
            surface,
            view,
            anchor,
            bounds: place(anchor, size, gap),
            scale,
            entered: false,
            outside_since: None,
            close_at: None,
            opened: Instant::now(),
            pressed: None,
            dragging: false,
            wheel_remainder: 0,
        };
        popup.redraw();
        Some(popup)
    }

    fn redraw(&mut self) {
        let view = &self.view;
        let pressed = self.pressed.map(|(index, _, _)| index);
        let tail_x = ((self.anchor.left + self.anchor.width() / 2 - self.bounds.left) as f32
            / self.scale)
            .clamp(30.0, view.size.0 - 30.0);
        let tail_bottom = self.bounds.bottom <= self.anchor.top;
        let opacity = if matches!(view.owner, Owner::Stack { .. }) {
            255
        } else {
            250
        };
        self.surface.draw(self.bounds, self.scale, opacity, |c| {
            view.paint(c, pressed, tail_x, tail_bottom)
        });
    }

    /// Reassert the folder's topmost position after Explorer opens a late thumbnail above it.
    pub fn raise(&mut self) {
        self.redraw();
    }

    pub fn owner(&self) -> Owner {
        self.view.owner
    }

    pub fn palette(&self) -> Palette {
        self.view.palette
    }

    pub fn window(&self) -> HWND {
        self.surface.window
    }

    /// Apply completed shell lookups to this popup only; a different folder never receives
    /// another folder's icons, and a closed popup simply releases its references.
    pub fn update_icons(&mut self, cache: &IconCache) {
        let mut changed = false;
        for tile in &mut self.view.tiles {
            let Target::App(member) = &tile.target else {
                continue;
            };
            if tile.icon.is_none()
                && let Some(icon) = cache.get(member)
            {
                tile.icon = Some(icon);
                changed = true;
            }
        }
        if changed {
            self.redraw();
        }
    }

    /// `StackFolderPopup.Show`. `german` picks the empty text.
    #[allow(clippy::too_many_arguments)]
    pub fn open_stack(
        s: &Settings,
        group: &StackGroup,
        look: PopupLook,
        icons: &mut IconCache,
        slot: usize,
        bar: isize,
        anchor: Rect,
        keyboard: bool,
        empty: &'static str,
    ) -> Option<Self> {
        // A worker can finish while the popup is closed. Reuse its icons on this first paint
        // even if its posted message has not been dispatched yet.
        let _ = icons.complete();
        // Legacy positional groups have no members: show their launch files instead.
        let members = stack_members(group);
        let windows = if members.is_empty() {
            Vec::new()
        } else if members.iter().any(needs_identity_scan) {
            cycle::app_windows_with_ids()
        } else {
            cycle::app_windows()
        };
        let mut entries: Vec<(StackMember, bool)> = members
            .into_iter()
            .map(|m| {
                let running = !member_windows(&m, &windows).is_empty();
                (m, running)
            })
            .collect();
        match group.content_mode {
            1 => entries.retain(|(_, running)| *running),
            2 => entries.sort_by_key(|(_, running)| !*running), // stable: favorites keep their order
            _ => {}
        }
        let tiles: Vec<Tile> = entries
            .into_iter()
            .map(|(member, running)| Tile {
                label: if member.name.trim().is_empty() {
                    member.app_id.clone()
                } else {
                    member.name.clone()
                },
                icon: icons.get(&member),
                running,
                recent: group
                    .last_used
                    .as_deref()
                    .is_some_and(|id| id.eq_ignore_ascii_case(&member.app_id)),
                target: Target::App(member),
            })
            .collect();
        let (search_hint, search_empty) = match crate::language(&s.language) {
            crate::Language::Chinese => (
                crate::zh_cn::text("Search apps"),
                crate::zh_cn::text("No matching apps"),
            ),
            crate::Language::German => ("Apps suchen", "Keine passenden Apps"),
            crate::Language::Swiss => ("Apps sueche", "Kei passende Apps"),
            crate::Language::English => ("Search apps", "No matching apps"),
        };
        let colors = popup_palette(s, group, look);
        let mut view = View {
            owner: Owner::Stack {
                bar,
                slot,
                keyboard,
            },
            title: group.name.clone(),
            subtitle: "",
            empty,
            tiles,
            matches: Vec::new(),
            query: String::new(),
            input: Vec::new(),
            search_hint,
            search_empty,
            search_focused: false,
            scroll_row: 0,
            visible_rows: 3,
            palette: colors,
            glass: (!colors.islands).then(|| Glass::for_style(colors, look.style)),
            mark: group.running_mark,
            hover: None,
            size: (0.0, 0.0),
        };
        view.search();
        view.measure();
        let mut popup = Self::show(view, anchor, 8)?;
        let members: Vec<StackMember> = popup
            .view
            .tiles
            .iter()
            .filter_map(|tile| match &tile.target {
                Target::App(member) => Some(member.clone()),
                Target::Folder(_) => None,
            })
            .collect();
        icons.ensure(&members);
        popup.update_icons(icons);
        Some(popup)
    }

    /// `FolderStackPopup.ShowFolders`: up to 20 existing folders.
    pub fn open_shelf(
        paths: &[String],
        anchor: Rect,
        title: String,
        subtitle: &'static str,
        empty: &'static str,
    ) -> Option<Self> {
        let tiles = paths
            .iter()
            .filter(|p| std::path::Path::new(p).is_dir())
            .take(20)
            .map(|path| Tile {
                label: std::path::Path::new(path)
                    .file_name()
                    .map_or_else(|| path.clone(), |n| n.to_string_lossy().into_owned()),
                icon: Some(Arc::new(Icon::new(path_icon(path)))),
                running: false,
                recent: false,
                target: Target::Folder(path.clone()),
            })
            .collect();
        let mut view = View {
            owner: Owner::Shelf,
            title,
            subtitle,
            empty,
            tiles,
            matches: Vec::new(),
            query: String::new(),
            input: Vec::new(),
            search_hint: "",
            search_empty: "",
            search_focused: false,
            scroll_row: 0,
            visible_rows: 5,
            palette: Palette {
                surface: 0,
                folder: 0,
                text: 0,
                muted: 0,
                edge: 0,
                islands: false,
            },
            glass: None,
            mark: 3,
            hover: None,
            size: (0.0, 0.0),
        };
        view.search();
        view.measure();
        Self::show(view, anchor, 10)
    }

    /// Mouse input on the popup, in client pixels.
    pub fn mouse(&mut self, message: u32, x: i32, y: i32) -> Option<Click> {
        if message == 0x0100 && x == 0x1B {
            // First Escape clears the search; a second Escape closes the folder.
            if self.view.search_focused && !self.view.input.is_empty() {
                self.view.input.clear();
                self.view.search();
                self.wheel_remainder = 0;
                self.redraw();
                return None;
            }
            return Some(Click::Close);
        }
        if message == 0x0102 && self.view.search_focused {
            // WM_CHAR carries one UTF-16 code unit. Keep pairs intact via from_utf16_lossy.
            match x as u16 {
                8 => {
                    self.view.input.pop();
                    if self
                        .view
                        .input
                        .last()
                        .is_some_and(|c| (0xD800..=0xDBFF).contains(c))
                    {
                        self.view.input.pop();
                    }
                }
                c if c >= 32 && self.view.input.len() < 64 => self.view.input.push(c),
                _ => return None,
            }
            self.view.search();
            self.wheel_remainder = 0;
            self.redraw();
            return None;
        }
        if message == 0x020A {
            let rows = wheel_rows(&mut self.wheel_remainder, x);
            if rows != 0 {
                if self.view.scroll(-rows) {
                    self.redraw();
                } else {
                    self.wheel_remainder = 0;
                }
            }
            return None;
        }
        let hit = self.view.hit(x as f32 / self.scale, y as f32 / self.scale);
        match message {
            0x0200 => {
                // WM_MOUSEMOVE
                self.entered = true;
                self.close_at = None;
                if let Some((_, start_x, start_y)) = self.pressed
                    && (x - start_x).abs() + (y - start_y).abs() > 14
                {
                    self.dragging = true;
                }
                if hit != self.view.hover {
                    self.view.hover = hit;
                    self.redraw();
                }
                None
            }
            0x0201 => {
                // WM_LBUTTONDOWN: capture lets a tile be dropped on the taskbar outside the popup.
                if let Some(Hit::Tile(index)) = hit {
                    if matches!(self.view.owner, Owner::Stack { .. }) {
                        self.view.search_focused = false;
                        self.pressed = Some((index, x, y));
                        self.dragging = false;
                        let _ = unsafe { SetCapture(self.surface.window) };
                        if unsafe { GetCapture() } != self.surface.window {
                            self.pressed = None;
                        }
                        self.view.hover = hit;
                        self.redraw();
                    }
                } else if hit == Some(Hit::Search) {
                    self.cancel_close();
                    let _ = unsafe { SetForegroundWindow(self.surface.window) };
                    let _ = unsafe { SetFocus(self.surface.window) };
                    // A no-activate surface can be activated explicitly, but Windows may deny
                    // foreground activation. Do not show a focused search field without input.
                    self.view.search_focused = unsafe {
                        GetForegroundWindow() == self.surface.window
                            && GetFocus() == self.surface.window
                    };
                    self.redraw();
                }
                None
            }
            0x0215 => {
                // WM_CAPTURECHANGED: no release is guaranteed after another window takes capture.
                let was_pressed = self.pressed.take().is_some();
                self.dragging = false;
                if was_pressed {
                    self.redraw();
                }
                self.schedule_close();
                None
            }
            0x02A3 => {
                // WM_MOUSELEAVE
                if self.view.hover.take().is_some() {
                    self.redraw();
                }
                self.schedule_close();
                None
            }
            0x0202 => {
                let pressed = self.pressed.take();
                if pressed.is_some() && unsafe { GetCapture() } == self.surface.window {
                    let _ = unsafe { ReleaseCapture() };
                }
                if pressed.is_some() {
                    self.redraw();
                }
                let action = release_action(
                    self.view.owner,
                    pressed,
                    std::mem::take(&mut self.dragging),
                    hit,
                )?;
                if let ReleaseAction::Extract(index) = action {
                    let Owner::Stack { slot, .. } = self.view.owner else {
                        return None;
                    };
                    let Target::App(member) = &self.view.tiles.get(index)?.target else {
                        return None;
                    };
                    return Some(Click::Extract {
                        slot,
                        member: member.clone(),
                        point: (self.bounds.left + x, self.bounds.top + y),
                    });
                }
                let ReleaseAction::Activate(hit) = action else {
                    return None;
                };
                match (hit, self.view.owner) {
                    // WM_LBUTTONUP
                    (Hit::Close, _) => Some(Click::Close),
                    (Hit::Tile(i), owner) => match (&self.view.tiles.get(i)?.target, owner) {
                        (Target::App(member), Owner::Stack { slot, .. }) => Some(Click::App {
                            slot,
                            member: member.clone(),
                            anchor: self.bounds,
                        }),
                        (Target::Folder(path), _) => Some(Click::Folder(path.clone())),
                        _ => None,
                    },
                    (Hit::Search, _) => None,
                }
            }
            0x0205 => match (hit?, self.view.owner) {
                // WM_RBUTTONUP
                (Hit::Tile(i), Owner::Stack { slot, .. }) => {
                    match &self.view.tiles.get(i)?.target {
                        Target::App(member) if !member.app_id.contains('\\') => Some(Click::Menu {
                            slot,
                            member: member.clone(),
                        }),
                        _ => None,
                    }
                }
                _ => None,
            },
            _ => None,
        }
    }

    /// `ScheduleClose`: closes 280 ms from now unless the pointer comes back.
    pub fn schedule_close(&mut self) {
        self.close_at
            .get_or_insert(Instant::now() + Duration::from_millis(280));
    }

    pub fn cancel_close(&mut self) {
        self.close_at = None;
        self.outside_since = None;
    }

    /// Close promptly when the pointer visits another part of this taskbar. Outside grace still
    /// lets the pointer cross the gap into this popup, and an in-progress tile drag stays open.
    pub fn pointer_on_taskbar_away_from_anchor(&self, pointer: (i32, i32), bar: Rect) -> bool {
        let protected = self.pressed.is_some()
            || self.dragging
            || (self.view.search_focused
                && unsafe { GetForegroundWindow() } == self.surface.window);
        pointer_on_neighbor(
            self.view.owner,
            protected,
            self.anchor,
            self.bounds,
            bar,
            pointer,
        )
    }

    /// The idle check of the overlay poll: true when the popup should close. It closes once the
    /// pointer was outside the popup and its anchor for 450 ms. A popup opened from the keyboard
    /// waits for the pointer to come in first, at most 8 s.
    pub fn expired(&mut self, pointer: (i32, i32)) -> bool {
        if self.pressed.is_some()
            || (self.view.search_focused && unsafe { GetForegroundWindow() } == self.surface.window)
        {
            return false;
        }
        let now = Instant::now();
        let on_popup = self.bounds.contains(pointer.0, pointer.1);
        if on_popup || self.anchor.contains(pointer.0, pointer.1) {
            self.outside_since = None;
            if on_popup {
                self.close_at = None;
            }
            return false;
        }
        if self.close_at.is_some_and(|at| now >= at) {
            return true;
        }
        let since = *self.outside_since.get_or_insert(now);
        let keyboard = matches!(
            self.view.owner,
            Owner::Shelf | Owner::Stack { keyboard: true, .. }
        );
        if keyboard && !self.entered {
            return now - self.opened >= Duration::from_secs(8);
        }
        now - since >= Duration::from_millis(450)
    }
}

impl Drop for Popup {
    fn drop(&mut self) {
        if unsafe { GetCapture() } == self.surface.window {
            let _ = unsafe { ReleaseCapture() };
        }
    }
}

/// A separate, non-layered top-level window lets DWM compose the app's actual windows into
/// the overview. No screenshot copies or frame timer run in winBar.
struct PreviewTile {
    window: HWND,
    title: String,
    thumbnail: HTHUMBNAIL,
}

struct PreviewView {
    tiles: Vec<PreviewTile>,
    title: String,
    palette: Palette,
    scale: f32,
    size: (i32, i32),
    hover: Option<usize>,
}

impl PreviewView {
    fn rect(index: usize) -> (f32, f32, f32, f32) {
        (
            12.0 + (index % 3) as f32 * 207.0,
            47.0 + (index / 3) as f32 * 161.0,
            198.0,
            151.0,
        )
    }

    fn hit(&self, x: i32, y: i32) -> Option<usize> {
        let (x, y) = (x as f32 / self.scale, y as f32 / self.scale);
        (0..self.tiles.len()).find(|&index| {
            let (left, top, width, height) = Self::rect(index);
            x >= left && x < left + width && y >= top && y < top + height
        })
    }

    fn paint(&self, c: &Canvas) {
        let p = self.palette;
        let surface_size = (
            self.size.0 as f32 / self.scale,
            self.size.1 as f32 / self.scale,
        );
        if p.islands {
            c.fill_round((0.0, 0.0, surface_size.0, surface_size.1), 20.0, 0x000000);
        } else {
            c.panel(surface_size, 17.0, p.surface, p.edge);
        }
        c.text(
            &self.title,
            (18.0, 10.0, self.size.0 as f32 / self.scale - 36.0, 26.0),
            14.0,
            if p.islands { 600 } else { 700 },
            Align::Left,
            p.text,
        );
        for (index, tile) in self.tiles.iter().enumerate() {
            let (x, y, w, h) = Self::rect(index);
            let tile_color = if p.islands {
                if self.hover == Some(index) {
                    0x222222
                } else {
                    0x151515
                }
            } else {
                blend(
                    p.surface,
                    p.folder,
                    if self.hover == Some(index) {
                        0.32
                    } else {
                        0.16
                    },
                )
            };
            c.fill_round((x, y, w, h), if p.islands { 12.0 } else { 9.0 }, tile_color);
            c.fill_round(
                (x + 7.0, y + 7.0, w - 14.0, 105.0),
                if p.islands { 8.0 } else { 5.0 },
                if p.islands {
                    0x0C0C0C
                } else {
                    blend(p.surface, 0x000000, 0.13)
                },
            );
            c.text(
                &tile.title,
                (x + 10.0, y + 117.0, w - 20.0, 24.0),
                11.0,
                500,
                Align::Left,
                p.text,
            );
        }
    }
}

pub struct PreviewPopup {
    window: HWND,
    view: Box<PreviewView>,
    bounds: Rect,
    anchor: Rect,
    outside_since: Option<Instant>,
}

impl PreviewPopup {
    pub fn open(
        windows: &[&AppWindow],
        title: &str,
        palette: Palette,
        anchor: Rect,
    ) -> Option<Self> {
        let count = windows.len().min(6);
        if count == 0 {
            return None;
        }
        let scale = crate::gfx::dpi_scale(anchor);
        let size = (
            ((12 + count.min(3) * 207) as f32 * scale).round() as i32,
            ((47 + count.div_ceil(3) * 161 + 12) as f32 * scale).round() as i32,
        );
        let bounds = place(anchor, size, 8);
        let class = win::wide("winBar.Preview");
        let instance = unsafe { GetModuleHandleW(PCWSTR::null()) };
        let wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(preview_proc),
            hInstance: instance,
            lpszClassName: PCWSTR(class.as_ptr()),
            ..Default::default()
        };
        unsafe { RegisterClassExW(&wc) };
        let window = unsafe {
            CreateWindowExW(
                0x80 | 0x0800_0000 | 0x8, // TOOLWINDOW | NOACTIVATE | TOPMOST
                PCWSTR(class.as_ptr()),
                PCWSTR::null(),
                0x8000_0000, // WS_POPUP
                bounds.left,
                bounds.top,
                size.0,
                size.1,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                instance,
                core::ptr::null_mut(),
            )
        };
        if window.is_null() {
            return None;
        }
        let tiles = windows
            .iter()
            .take(count)
            .map(|w| PreviewTile {
                window: w.handle,
                title: w.title.clone(),
                thumbnail: core::ptr::null_mut(),
            })
            .collect();
        let mut popup = Self {
            window,
            view: Box::new(PreviewView {
                tiles,
                title: title.to_string(),
                palette,
                scale,
                size,
                hover: None,
            }),
            bounds,
            anchor,
            outside_since: None,
        };
        unsafe {
            SetWindowLongPtrW(window, -21, (&mut *popup.view as *mut PreviewView) as isize);
            let region = CreateRoundRectRgn(
                0,
                0,
                size.0 + 1,
                size.1 + 1,
                ((if palette.islands { 40.0 } else { 17.0 }) * scale) as i32,
                ((if palette.islands { 40.0 } else { 17.0 }) * scale) as i32,
            );
            if SetWindowRgn(window, region, false.into()) == 0 {
                let _ = DeleteObject(region as HGDIOBJ);
            }
            let _ = SetWindowPos(
                window,
                -1isize as HWND,
                bounds.left,
                bounds.top,
                size.0,
                size.1,
                0x0010 | 0x0040,
            ); // NOACTIVATE | SHOWWINDOW
            let _ = InvalidateRect(window, core::ptr::null(), false.into());
        }
        // DWM owns the live composition. Its source sizes determine letterboxed destinations.
        let mut registered = 0;
        for (index, tile) in popup.view.tiles.iter_mut().enumerate() {
            if unsafe { DwmRegisterThumbnail(window, tile.window, &mut tile.thumbnail) }.is_err() {
                continue;
            }
            let (x, y, w, _) = PreviewView::rect(index);
            let (mut width, mut height) = ((w - 14.0) * scale, 105.0 * scale);
            let mut source = SIZE::default();
            if unsafe { DwmQueryThumbnailSourceSize(tile.thumbnail, &mut source) }.is_ok()
                && source.cx > 0
                && source.cy > 0
            {
                let fit = (width / source.cx as f32).min(height / source.cy as f32);
                width = source.cx as f32 * fit;
                height = source.cy as f32 * fit;
            }
            let left = ((x + 7.0) * scale + ((w - 14.0) * scale - width) / 2.0) as i32;
            let top = ((y + 7.0) * scale + (105.0 * scale - height) / 2.0) as i32;
            let properties = DWM_THUMBNAIL_PROPERTIES {
                dwFlags: 0x1 | 0x4 | 0x8, // RECTDESTINATION | OPACITY | VISIBLE
                rcDestination: RECT {
                    left,
                    top,
                    right: left + width as i32,
                    bottom: top + height as i32,
                },
                opacity: 255,
                fVisible: true.into(),
                ..Default::default()
            };
            if unsafe { DwmUpdateThumbnailProperties(tile.thumbnail, &properties) }.is_ok() {
                registered += 1;
            }
        }
        if registered == 0 {
            return None;
        }
        Some(popup)
    }

    pub fn window(&self) -> HWND {
        self.window
    }

    pub fn mouse(&mut self, message: u32, x: i32, y: i32) -> bool {
        match message {
            0x0200 => {
                self.outside_since = None;
                let hover = self.view.hit(x, y);
                if hover != self.view.hover {
                    self.view.hover = hover;
                    let _ = unsafe { InvalidateRect(self.window, core::ptr::null(), false.into()) };
                }
            }
            0x0202 => {
                if let Some(index) = self.view.hit(x, y) {
                    cycle::bring(self.view.tiles[index].window);
                    return true;
                }
            }
            _ => {}
        }
        false
    }

    pub fn expired(&mut self, pointer: (i32, i32)) -> bool {
        if self.bounds.contains(pointer.0, pointer.1) || self.anchor.contains(pointer.0, pointer.1)
        {
            self.outside_since = None;
            return false;
        }
        Instant::now() - *self.outside_since.get_or_insert_with(Instant::now)
            > Duration::from_millis(650)
    }
}

impl Drop for PreviewPopup {
    fn drop(&mut self) {
        for tile in &self.view.tiles {
            if !tile.thumbnail.is_null() {
                let _ = unsafe { DwmUnregisterThumbnail(tile.thumbnail) };
            }
        }
        unsafe {
            SetWindowLongPtrW(self.window, -21, 0);
            let _ = DestroyWindow(self.window);
        }
    }
}

unsafe extern "system" fn preview_proc(
    window: HWND,
    message: u32,
    w: WPARAM,
    l: LPARAM,
) -> LRESULT {
    match message {
        0x000F => {
            // WM_PAINT
            let mut paint = PAINTSTRUCT::default();
            let dc = unsafe { BeginPaint(window, &mut paint) };
            let view = unsafe { GetWindowLongPtrW(window, -21) as *const PreviewView };
            if !view.is_null() {
                let view = unsafe { &*view };
                crate::gfx::paint_dc(
                    dc,
                    RECT {
                        left: 0,
                        top: 0,
                        right: view.size.0,
                        bottom: view.size.1,
                    },
                    view.scale,
                    |c| view.paint(c),
                );
            }
            let _ = unsafe { EndPaint(window, &paint) };
            0
        }
        0x0200 | 0x0202 | 0x02A3 => {
            if message == 0x0200 {
                let mut track = TRACKMOUSEEVENT {
                    cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: 0x2,
                    hwndTrack: window,
                    dwHoverTime: 0,
                };
                let _ = unsafe { TrackMouseEvent(&mut track) };
            }
            let shell = crate::gfx::SHELL.load(std::sync::atomic::Ordering::Acquire);
            if !shell.is_null() {
                let packed = (i64::from(message) << 32) | ((l as u32) as i64);
                let _ = unsafe {
                    PostMessageW(
                        shell,
                        crate::gfx::WM_SURFACE_MOUSE,
                        window as usize,
                        packed as isize,
                    )
                };
            }
            0
        }
        0x0021 => 3, // MA_NOACTIVATE
        _ => unsafe { DefWindowProcW(window, message, w, l) },
    }
}

/// `Rect(x - 24, bar.top, 48, bar.height)`, kept on the bar: the hover anchor of a folder tile.
pub fn hover_anchor(bar: Rect, x: i32) -> Rect {
    let left = (x - 24).clamp(bar.left, (bar.right - 48).max(bar.left));
    Rect {
        left,
        top: bar.top,
        right: left + 48,
        bottom: bar.bottom,
    }
}

/// A 48 px anchor in the middle of a bar: folders and the shelf opened from the keyboard.
pub fn center_anchor(bar: Rect) -> Rect {
    hover_anchor(bar, bar.left + bar.width() / 2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packaged_members_match_exact_running_app_id_without_a_launch_path() {
        let notepad = StackMember {
            app_id: "Microsoft.WindowsNotepad_8wekyb3d8bbwe!App".into(),
            name: "Notepad".into(),
            launch_path: None,
        };
        let app = |app_id: Option<&str>, path: &str| AppWindow {
            handle: core::ptr::null_mut(),
            path: path.into(),
            title: "Window".into(),
            app_id: app_id.map(str::to_string),
        };
        let windows = [
            app(
                Some("microsoft.windowsnotepad_8WEKYB3D8BBWE!app"),
                r"C:\WindowsApps\Notepad.exe",
            ),
            app(Some("Other.Package!App"), r"C:\WindowsApps\Notepad.exe"),
            app(None, r"C:\WindowsApps\Notepad.exe"),
            app(None, r"C:\Apps\plain.exe"),
            app(Some("Optional.Desktop.Identity"), r"C:\Apps\plain.exe"),
        ];
        assert_eq!(member_windows(&notepad, &windows).len(), 1);
        assert!(needs_identity_scan(&notepad));
        let plain = StackMember {
            app_id: "Plain.App".into(),
            name: "Plain".into(),
            launch_path: Some(r"C:\Apps\plain.exe".into()),
        };
        assert_eq!(member_windows(&plain, &windows).len(), 2);
        assert!(!needs_identity_scan(&plain));
        let wrong_package = StackMember {
            app_id: "Other.Package!App".into(),
            name: "Other".into(),
            launch_path: Some(r"C:\WindowsApps\Notepad.exe".into()),
        };
        assert_eq!(member_windows(&wrong_package, &windows).len(), 1);
        assert!(needs_identity_scan(&wrong_package));
    }

    #[test]
    fn islands_icon_grid_keeps_each_app_inside_the_pill_and_clickable_after_scroll() {
        for count in [1, 2, 4, 5, 8] {
            let tiles: Vec<Tile> = (0..count)
                .map(|index| Tile {
                    target: Target::App(StackMember {
                        app_id: format!("app-{index}"),
                        name: format!("App {index}"),
                        launch_path: None,
                    }),
                    label: format!("App {index}"),
                    icon: None,
                    running: false,
                    recent: false,
                })
                .collect();
            let mut view = View {
                owner: Owner::Stack {
                    bar: 0,
                    slot: 0,
                    keyboard: false,
                },
                title: "Folder".into(),
                subtitle: "",
                empty: "Empty",
                matches: (0..count).collect(),
                tiles,
                query: String::new(),
                input: Vec::new(),
                search_hint: "Search",
                search_empty: "No matches",
                search_focused: false,
                scroll_row: 0,
                visible_rows: 3,
                palette: Palette {
                    surface: 0,
                    folder: 0x0A84FF,
                    text: 0xFFFFFF,
                    muted: 0xA6A6A6,
                    edge: 0,
                    islands: true,
                },
                glass: None,
                mark: 0,
                hover: None,
                size: (0.0, 0.0),
            };
            view.measure();
            let check = |view: &View| {
                for (position, index) in view.visible() {
                    let (x, y, width, height) = view.tile_rect(position);
                    assert!(x >= 0.0 && x + width <= view.size.0);
                    assert!(y >= 0.0 && y + height <= view.size.1 - 10.0);
                    assert_eq!(
                        view.hit(x + width / 2.0, y + height / 2.0),
                        Some(Hit::Tile(index))
                    );
                }
            };
            check(&view);
            if count == 8 {
                assert!(view.scroll(1));
                check(&view);
            }
        }
    }

    #[test]
    fn neighbor_taskbar_pointer_closes_mouse_folder_but_not_its_popup_or_drag() {
        let owner = Owner::Stack {
            bar: 1,
            slot: 0,
            keyboard: false,
        };
        let rect = |left, top, right, bottom| Rect {
            left,
            top,
            right,
            bottom,
        };
        let bar = rect(0, 1008, 1920, 1080);
        let anchor = rect(100, 1008, 148, 1080);
        let popup = rect(80, 820, 428, 1000);
        let close = |owner, protected, pointer| {
            pointer_on_neighbor(owner, protected, anchor, popup, bar, pointer)
        };
        assert!(close(owner, false, (180, 1030))); // neighbor
        assert!(!close(owner, false, (120, 1030))); // anchor
        assert!(!close(owner, false, (156, 1030))); // tile edge near anchor
        assert!(!close(owner, false, (120, 900))); // popup
        assert!(!close(owner, false, (120, 1004))); // gap into popup
        assert!(!close(owner, true, (180, 1030))); // pressed or dragging
        assert!(!pointer_on_neighbor(
            Owner::Stack {
                bar: 1,
                slot: 0,
                keyboard: true,
            },
            false,
            anchor,
            popup,
            bar,
            (180, 1030),
        ));
        assert!(!close(Owner::Shelf, false, (180, 1030)));
    }

    #[test]
    fn completed_icon_lookup_reuses_the_app_identity_but_not_a_changed_launch_path() {
        let member = StackMember {
            app_id: "notes.app".into(),
            name: "Notes".into(),
            launch_path: Some(r"C:\Apps\notes.exe".into()),
        };
        let key = IconKey::from(&member);
        let icon = Arc::new(Icon(0));
        let mut cache = IconCache::default();
        cache.icons.insert(key, icon.clone());
        assert!(Arc::ptr_eq(&cache.get(&member).unwrap(), &icon));
        let renamed = StackMember {
            name: "My Notes".into(),
            ..member.clone()
        };
        assert!(Arc::ptr_eq(&cache.get(&renamed).unwrap(), &icon));
        let moved = StackMember {
            launch_path: Some(r"C:\Apps\notes-new.exe".into()),
            ..member
        };
        assert!(cache.get(&moved).is_none());
    }

    #[test]
    fn failed_icon_lookup_can_retry_on_the_next_folder_opening() {
        let member = StackMember {
            app_id: "notes.app".into(),
            name: "Notes".into(),
            launch_path: None,
        };
        let key = IconKey::from(&member);
        let (sender, receiver) = mpsc::channel();
        let mut cache = IconCache {
            pending: Some(PendingIcons {
                keys: vec![key.clone()],
                receiver,
                cancel: Arc::new(AtomicBool::new(false)),
            }),
            ..IconCache::default()
        };
        sender.send(vec![(key, Arc::new(Icon(0)))]).unwrap();
        assert!(cache.complete());
        assert!(cache.pending.is_none());
        assert!(cache.get(&member).is_none());
    }

    fn settings(json: &str) -> Settings {
        let dir = std::env::temp_dir().join(format!(
            "winbar-stacks-{}-{}",
            std::process::id(),
            json.len()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("settings.json");
        std::fs::write(&path, json).unwrap();
        let s = crate::settings::Store::load(&path).settings;
        let _ = std::fs::remove_dir_all(&dir);
        s
    }

    #[test]
    fn palette_follows_theme_and_style() {
        let glass = settings(
            r#"{ "Style": 4, "Color": -1607843750, "ContextStyle": true, "MaximizedStyle": 2,
                 "AppStacks": { "Groups": [ { "Members": [] } ] } }"#,
        );
        let group = &glass.app_stacks.groups[0];
        let p = palette(&glass, group);
        assert_eq!(
            (p.surface, p.folder, p.text),
            (0x27384E, 0x9AC6F6, 0xFFFFFF)
        );
        let plain = settings(r#"{ "AppStacks": { "Groups": [ { "FolderColor": -16776961 } ] } }"#);
        let p = palette(&plain, &plain.app_stacks.groups[0]);
        assert_eq!((p.surface, p.folder), (0x1E2B3E, 0x0000FF));
        let islands = settings(r#"{ "DockShape": 1, "AppStacks": { "Groups": [ {} ] } }"#);
        let p = palette(&islands, &islands.app_stacks.groups[0]);
        assert_eq!(
            (p.surface, p.text, p.muted, p.islands),
            (0, 0xFFFFFF, 0xA6A6A6, true)
        );
        assert_eq!(contrast(0xFFFFFF), 0x192739);
        assert_eq!(blend(0x000000, 0xFFFFFF, 0.5), 0x808080);
    }

    #[test]
    fn popup_uses_its_taskbar_monitor_tint_instead_of_the_global_theme() {
        let settings = settings(
            r#"{ "Style": 4, "Color": -1607843750, "ContextStyle": true, "MaximizedStyle": 2,
                 "AppStacks": { "Groups": [ {} ] } }"#,
        );
        let group = &settings.app_stacks.groups[0];
        let warm = popup_palette(
            &settings,
            group,
            PopupLook {
                style: 4,
                accent_color: 0xFF20_20D0, // ABGR for a warm red monitor tint.
            },
        );
        let cool = popup_palette(
            &settings,
            group,
            PopupLook {
                style: 3,
                accent_color: 0xFFD0_4020, // ABGR for a cool blue monitor tint.
            },
        );
        assert_ne!(warm.surface, cool.surface);
        assert_ne!(warm.surface, palette(&settings, group).surface);
        assert_eq!(warm.folder, cool.folder);
        assert_eq!(warm.folder, palette(&settings, group).folder);
        for (surface, style) in [(warm, 4), (cool, 3)] {
            let finish = Glass::for_style(surface, style);
            assert!(worst_glass_contrast(finish.text, finish.painted, finish.alpha, 0.12) >= 4.5);
        }
    }

    #[test]
    fn popup_text_stays_readable_over_light_and_dark_windows() {
        for surface in [0xE1E9F4, 0xDCE7F3, 0x465B74, 0x808080, 0xA15D89] {
            let (painted, alpha, text, muted) = glass_treatment(surface);
            assert!(
                worst_glass_contrast(text, painted, alpha, 0.12) >= 4.5,
                "text over {surface:06X} at {alpha}"
            );
            assert!(
                worst_glass_contrast(muted, painted, alpha, 0.0) >= 4.5,
                "secondary text over {surface:06X} at {alpha}"
            );
        }
    }

    #[test]
    fn popup_finish_follows_style_and_keeps_text_and_folder_mark_legible() {
        let light = Palette {
            surface: 0xE6EEF8,
            folder: 0x3C6294,
            text: 0x18273D,
            muted: 0x46566F,
            edge: 0xA3B7CF,
            islands: false,
        };
        let dark = Palette {
            surface: 0x27384E,
            folder: 0x9AC6F6,
            text: 0xFFFFFF,
            muted: 0xEEF3FA,
            edge: 0x6984A9,
            islands: false,
        };
        let acrylic = Glass::for_style(dark, 4);
        let solid = Glass::for_style(dark, 2);
        assert!(acrylic.alpha < solid.alpha);
        for (palette, style) in [(light, 3), (dark, 4), (dark, 2), (dark, 0)] {
            let finish = Glass::for_style(palette, style);
            assert!(
                worst_glass_contrast(finish.text, finish.painted, finish.alpha, 0.12) >= 4.5,
                "title over {:06X} style {style}",
                palette.surface
            );
            assert!(
                worst_glass_contrast(finish.muted, finish.painted, finish.alpha, 0.0) >= 4.5,
                "secondary text over {:06X} style {style}",
                palette.surface
            );
            assert!(
                worst_glass_contrast(
                    finish.mark,
                    finish.painted,
                    finish.alpha,
                    if finish.light { 0.12 } else { 0.08 }
                ) >= 3.0,
                "folder mark over {:06X} style {style}",
                palette.surface
            );
        }
    }

    #[test]
    fn islands_popup_keeps_distinct_custom_folder_colors_on_black() {
        let red = settings(
            r#"{ "DockShape": 1, "AppStacks": { "Groups": [ { "FolderColor": -65536 } ] } }"#,
        );
        let green = settings(
            r#"{ "DockShape": 1, "AppStacks": { "Groups": [ { "FolderColor": -16711936 } ] } }"#,
        );
        let red = palette(&red, &red.app_stacks.groups[0]);
        let green = palette(&green, &green.app_stacks.groups[0]);
        let red_mark = islands_folder_mark(red.folder);
        let green_mark = islands_folder_mark(green.folder);
        assert_eq!((red.surface, green.surface), (0, 0));
        assert_ne!(red_mark, green_mark);
        assert!(contrast_ratio(red_mark, 0) >= 3.0);
        assert!(contrast_ratio(green_mark, 0) >= 3.0);
    }

    #[test]
    fn default_popup_surface_is_readable_in_both_system_modes() {
        let settings = settings(r#"{ "AppStacks": { "Groups": [ {} ] } }"#);
        let base = palette(&settings, &settings.app_stacks.groups[0]);
        let mut light = base;
        let mut dark = base;
        set_system_popup_surface(&mut light, true);
        set_system_popup_surface(&mut dark, false);
        assert!(luminance(light.surface) > 0.55);
        assert!(luminance(dark.surface) < 0.25);
        for surface in [light, dark] {
            let finish = Glass::for_style(surface, 1);
            assert!(worst_glass_contrast(finish.text, finish.painted, finish.alpha, 0.12) >= 4.5);
            assert!(worst_glass_contrast(finish.muted, finish.painted, finish.alpha, 0.0) >= 4.5);
        }
    }

    #[test]
    fn folder_accent_remains_visible_at_color_extremes() {
        for (folder, surface, hover) in [
            (0xFFFFFF, 0xE1E9F4, 0.19),
            (0x000000, 0x27384E, 0.05),
            (0xE1E9F4, 0xE1E9F4, 0.19),
        ] {
            let (painted, alpha, _, _) = glass_treatment(surface);
            let accent = visible_accent(folder, painted, alpha, hover);
            assert!(
                worst_glass_contrast(accent, painted, alpha, hover) >= 3.0,
                "accent {folder:06X} over {surface:06X} at {alpha}"
            );
        }
    }

    #[test]
    fn payload_matches_identity_stack_protocol() {
        let s = settings(
            r#"{ "AppStacks": { "Enabled": true, "Groups": [
                 { "OpenOnClick": true, "Members": [ { "AppId": "a", "Name": "ärger" }, { "AppId": "b", "Name": "" },
                   { "AppId": "c", "Name": "c" }, { "AppId": "d", "Name": "d" }, { "AppId": "e", "Name": "e" } ] },
                 { "Members": [ { "AppId": "A", "Name": "x" }, { "AppId": "z", "Name": "y" } ] } ] } }"#,
        );
        let wire = proto::decode_stacks(&payload(&s).unwrap()).unwrap();
        assert_eq!(wire[0].ids.len(), 5);
        assert!(wire[0].open_on_click);
        assert_eq!(
            wire[0].glyphs,
            ['Ä' as u16, '?' as u16, 'C' as u16, '+' as u16]
        );
        // The second group repeats "a": it goes out empty.
        assert!(wire[1].ids.is_empty());
        assert_eq!(wire[1].glyphs, [0x20; 4]);
        assert_eq!(wire[2].color, 0);
        assert_eq!(wire[0].color >> 24, 0xFF);
    }

    #[test]
    fn anchors_stay_on_the_bar() {
        let bar = Rect {
            left: 0,
            top: 1032,
            right: 1920,
            bottom: 1080,
        };
        assert_eq!(hover_anchor(bar, 10).left, 0);
        assert_eq!(hover_anchor(bar, 1915).right, 1920);
        assert_eq!(center_anchor(bar).left, 936);
    }

    #[test]
    fn stack_tile_release_requires_a_live_press() {
        let stack = Owner::Stack {
            bar: 0,
            slot: 0,
            keyboard: false,
        };
        let tile = Some(Hit::Tile(1));
        assert_eq!(release_action(stack, None, false, tile), None);
        assert_eq!(
            release_action(stack, Some((1, 0, 0)), false, tile),
            Some(ReleaseAction::Activate(Hit::Tile(1)))
        );
        assert_eq!(
            release_action(stack, Some((1, 0, 0)), false, Some(Hit::Tile(2))),
            None
        );
        assert_eq!(
            release_action(stack, Some((1, 0, 0)), true, None),
            Some(ReleaseAction::Extract(1))
        );
        assert_eq!(
            release_action(Owner::Shelf, None, false, tile),
            Some(ReleaseAction::Activate(Hit::Tile(1)))
        );
    }

    #[test]
    fn compact_folder_tiles_fit_and_remain_individually_hittable() {
        let tiles = (0..4)
            .map(|index| Tile {
                target: Target::App(StackMember {
                    app_id: format!("app-{index}"),
                    name: format!("App {index}"),
                    launch_path: None,
                }),
                label: format!("App {index}"),
                icon: None,
                running: false,
                recent: false,
            })
            .collect::<Vec<_>>();
        let mut view = View {
            owner: Owner::Stack {
                bar: 0,
                slot: 0,
                keyboard: false,
            },
            title: "Apps".to_string(),
            subtitle: "",
            empty: "",
            tiles,
            matches: Vec::new(),
            query: String::new(),
            input: Vec::new(),
            search_hint: "",
            search_empty: "",
            search_focused: false,
            scroll_row: 0,
            visible_rows: 3,
            palette: Palette {
                surface: 0,
                folder: 0,
                text: 0,
                muted: 0,
                edge: 0,
                islands: false,
            },
            glass: None,
            mark: 0,
            hover: None,
            size: (0.0, 0.0),
        };
        for (count, expected_size) in [
            (4, (232.0, 197.0)),
            (3, (232.0, 197.0)),
            (2, (232.0, 120.0)),
            (1, (180.0, 120.0)),
        ] {
            view.tiles.truncate(count);
            view.search();
            view.measure();
            assert_eq!(view.size, expected_size);
            let rects: Vec<_> = (0..count).map(|i| view.tile_rect(i)).collect();
            for (i, &(x, y, w, h)) in rects.iter().enumerate() {
                assert!(x >= 0.0 && y >= 36.0 && x + w <= view.size.0 && y + h <= view.size.1);
                assert_eq!(view.hit(x + w / 2.0, y + h / 2.0), Some(Hit::Tile(i)));
                for &(other_x, other_y, other_w, other_h) in &rects[..i] {
                    assert!(
                        x + w <= other_x
                            || other_x + other_w <= x
                            || y + h <= other_y
                            || other_y + other_h <= y,
                        "compact tiles overlap at {count} apps"
                    );
                }
            }
            if count == 2 {
                assert_eq!(view.hit(116.0, 80.0), None);
            }
        }
    }

    #[test]
    fn folder_search_and_scroll_keep_original_tile_identity() {
        let tiles = (0..12)
            .map(|index| Tile {
                target: Target::App(StackMember {
                    app_id: format!("app-{index}"),
                    name: format!("App {index}"),
                    launch_path: None,
                }),
                label: format!("App {index}"),
                icon: None,
                running: false,
                recent: false,
            })
            .collect();
        let mut view = View {
            owner: Owner::Stack {
                bar: 0,
                slot: 0,
                keyboard: false,
            },
            title: String::new(),
            subtitle: "",
            empty: "",
            tiles,
            matches: Vec::new(),
            query: String::new(),
            input: Vec::new(),
            search_hint: "Search apps",
            search_empty: "No matching apps",
            search_focused: false,
            scroll_row: 0,
            visible_rows: 3,
            palette: Palette {
                surface: 0,
                folder: 0,
                text: 0,
                muted: 0,
                edge: 0,
                islands: false,
            },
            glass: None,
            mark: 0,
            hover: None,
            size: (0.0, 0.0),
        };
        view.search();
        view.measure();
        assert_eq!(view.matches.len(), 12);
        assert_eq!(view.size, (404.0, 383.0));
        assert!(view.scroll(1));
        assert_eq!(
            view.visible().map(|(_, index)| index).collect::<Vec<_>>(),
            (3..12).collect::<Vec<_>>()
        );
        assert_eq!(view.hit(20.0, 110.0), Some(Hit::Tile(3)));
        assert_eq!(view.hit(270.0, 110.0), Some(Hit::Tile(5)));
        assert!(!view.scroll(1));
        view.input = "APP 10".encode_utf16().collect();
        view.search();
        assert_eq!(view.matches, vec![10]);
        assert_eq!(view.scroll_row, 0);
        assert_eq!(view.hit(20.0, 110.0), Some(Hit::Tile(10)));
        assert!(!view.scroll(1));
        view.visible_rows = 2;
        view.input.clear();
        view.search();
        view.measure();
        assert_eq!(view.size, (404.0, 293.0));
        assert!(view.scroll(2));
        assert_eq!(view.hit(20.0, 110.0), Some(Hit::Tile(6)));
        view.owner = Owner::Shelf;
        view.visible_rows = 2;
        view.search();
        view.measure();
        assert_eq!(view.size, (478.0, 299.0));
        assert!(view.scroll(1));
        assert_eq!(view.hit(30.0, 95.0), Some(Hit::Tile(4)));
        assert_eq!(view.hit(30.0, 190.0), Some(Hit::Tile(8)));
        assert_eq!(view.hit(30.0, 285.0), None);

        // Islands uses two readable columns and scrolls the original identities, not the
        // positions left over from Explorer's three-column folder layout.
        view.owner = Owner::Stack {
            bar: 0,
            slot: 0,
            keyboard: false,
        };
        view.palette.islands = true;
        view.visible_rows = 4;
        view.search();
        view.measure();
        assert_eq!(view.size, (232.0, 419.0));
        assert_eq!(view.hit(30.0, 110.0), Some(Hit::Tile(0)));
        assert_eq!(view.hit(178.0, 110.0), Some(Hit::Tile(1)));
        assert_eq!(view.hit(30.0, 62.0), Some(Hit::Search));
        assert!(view.scroll(1));
        assert_eq!(view.hit(30.0, 110.0), Some(Hit::Tile(2)));
        assert_eq!(view.visible().count(), 8);
    }

    #[test]
    fn precision_wheel_waits_for_a_full_notch() {
        let mut remainder = 0;
        assert_eq!(wheel_rows(&mut remainder, -40), 0);
        assert_eq!(wheel_rows(&mut remainder, -40), 0);
        assert_eq!(wheel_rows(&mut remainder, -40), -1);
        assert_eq!(remainder, 0);
        assert_eq!(wheel_rows(&mut remainder, 240), 2);
        assert_eq!(wheel_rows(&mut remainder, 60), 0);
        assert_eq!(wheel_rows(&mut remainder, -60), 0);
    }

    #[test]
    fn fitting_popup_reduces_rows_and_then_scale() {
        let tiles = (0..12)
            .map(|index| Tile {
                target: Target::Folder(format!("folder-{index}")),
                label: format!("Folder {index}"),
                icon: None,
                running: false,
                recent: false,
            })
            .collect();
        let mut view = View {
            owner: Owner::Shelf,
            title: String::new(),
            subtitle: "",
            empty: "",
            tiles,
            matches: Vec::new(),
            query: String::new(),
            input: Vec::new(),
            search_hint: "",
            search_empty: "",
            search_focused: false,
            scroll_row: 0,
            visible_rows: 5,
            palette: Palette {
                surface: 0,
                folder: 0,
                text: 0,
                muted: 0,
                edge: 0,
                islands: false,
            },
            glass: None,
            mark: 3,
            hover: None,
            size: (0.0, 0.0),
        };
        view.search();
        view.measure();
        let work = Rect {
            left: 0,
            top: 0,
            right: 800,
            bottom: 552,
        };
        let anchor = Rect {
            left: 400,
            top: 552,
            right: 448,
            bottom: 600,
        };
        let scale = fit_view_to_work(&mut view, anchor, work, 10, 2.0);
        assert!(view.visible_rows < 3);
        assert!((view.size.0 * scale).round() <= 784.0);
        assert!((view.size.1 * scale).round() <= 534.0);
        assert!(view.scroll(1));
        view.owner = Owner::Stack {
            bar: 0,
            slot: 0,
            keyboard: false,
        };
        view.visible_rows = 3;
        view.search();
        view.measure();
        let stack_scale = fit_view_to_work(&mut view, anchor, work, 8, 2.0);
        assert_eq!(view.visible_rows, 1);
        assert!((view.size.0 * stack_scale).round() <= 784.0);
        assert!((view.size.1 * stack_scale).round() <= 536.0);
    }
}
