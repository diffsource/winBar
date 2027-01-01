//! Decides the taskbar look and pushes it to Explorer: window accents, helper messages and the
//! per-monitor WBM6 snapshot. Port of the visual pass in Program.cs (MainForm timer, Taskbar,
//! SendMonitorLayouts) and MonitorAccent.cs.
//!
//! `refresh` runs on events (window messages, WinEvents, raw Alt input) instead of a 100 ms
//! timer; `Needs` tells the shell which events and timers the current settings require.

use crate::alt_shelf::AltShelf;
use crate::autohide::AutoHide;
use crate::bindings::*;
use crate::capsule::Capsule;
use crate::clock::{self, Clock};
use crate::colors::Colors;
use crate::cycle::WindowCycle;
use crate::hider::ProgramHider;
use crate::media::Media;
use crate::settings::{self, MonitorLayout, Settings, StackMember, Store};
use crate::stack_icons;
use crate::stacks::{self, Click, IconCache, Owner, Popup, PreviewPopup};
use crate::win::{self, Rect, Screen, Taskbar};
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::time::{Duration, Instant};
use windows_core::{PCSTR, PCWSTR};

/// Posted to the shell window when an injection attempt finished.
pub const WM_INJECTED: u32 = 0x8000 + 40;
const ACCENT_FOR_STYLE: [u32; 6] = [0, 2, 2, 3, 4, 2];

/// What the current settings and state need from the shell.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Needs {
    /// Raw keyboard input, to react to Alt.
    pub alt: bool,
    /// 100 ms pointer timer: Peek modes, or a reveal that ends when the pointer leaves.
    pub pointer: bool,
    /// Foreground, minimize and maximize events.
    pub foreground: bool,
    /// Location events of the foreground window (maximize and restore).
    pub foreground_location: bool,
    /// 2 s Clarity sampling.
    pub clarity: bool,
    /// Injection retry while the helper is missing.
    pub inject: bool,
    /// A cheap 5 s Explorer PID check while native helper features are in use. TaskbarCreated
    /// broadcasts can be missed when the shell dies and comes back before winBar receives it.
    pub explorer_watch: bool,
    /// Re-send pinned hiding every 5 s to the older C++ helper.
    pub legacy_pinned: bool,
    /// Location events of Explorer's taskbar windows: entrance motion and edge handle.
    pub taskbar_moves: bool,
    /// Pointer timer for the fullscreen reveal fix: a fullscreen-looking window is in front.
    pub fullscreen: bool,
    /// Shell hook for new top-level windows: hidden programs or the focus lens are on.
    pub new_windows: bool,
    /// 150 ms pointer poll for the overlays: clock card, media card, Alt capsule.
    pub hover_poll: bool,
    /// Short-lived animation timer for the elevated Alt search island.
    pub shelf_motion: bool,
    /// One-shot repaint at each new minute while a styled clock is shown.
    pub clock_tick: bool,
    /// 1 s media rail progress while a track plays.
    pub media_tick: bool,
}

#[derive(Default)]
struct Sent {
    background: Option<bool>,
    dock_shape: Option<u32>,
    search_hidden: Option<bool>,
    start_logo: Option<u32>,
    tray: Option<u32>,
    pinned: Option<usize>,
    accent: Option<(u32, u32)>,
    snapshot: Option<Vec<u8>>,
    hover: Option<u32>,
    wheel: Option<bool>,
    receiver: Option<usize>,
    stacks: Option<(u64, usize)>,
    stack_groups: Option<Vec<u8>>,
    /// WBS1 bytes last evaluated for icon sources; normal pointer refreshes need no decode.
    stack_icon_wire: Option<Vec<u8>>,
    stack_icons: Option<stack_icons::Source>,
}

/// What the shell does after input on a surface; menus run there, outside the engine borrow.
pub enum Followup {
    Capsule(crate::capsule::Action),
    AltShelf(crate::alt_shelf::Action),
    /// A folder member changed, so publish the new Explorer snapshot after the engine borrow.
    Refresh,
    /// Right-click on an app in a folder: offer "Remove from folder".
    RemoveMenu {
        slot: usize,
        app_id: String,
    },
    /// Window overview of an app: its windows, most recent first.
    Windows(Vec<(isize, String)>),
}

pub struct Engine {
    pub store: Store,
    pub colors: Colors,
    pub autohide: AutoHide,
    pub cycle: WindowCycle,
    pub hider: ProgramHider,
    pub clock: Clock,
    pub capsule: Capsule,
    pub alt_shelf: AltShelf,
    reduced_motion: bool,
    show_task_view: bool,
    pub media: Media,
    /// The open app folder or folder shelf.
    pub popup: Option<Popup>,
    stack_icons_popup: IconCache,
    preview: Option<PreviewPopup>,
    /// Window pair undo state.
    pub pairing: crate::workspace::Pairing,
    /// The automatic scene in effect, and the settings from before it.
    active_scene: Option<String>,
    before_scene: Option<serde_json::Map<String, serde_json::Value>>,
    last_monitor_count: usize,
    /// Scene rules are checked every 2 s for a while after a display change.
    display_check_until: Instant,
    workspace_busy: Arc<AtomicBool>,
    pub workspace_stop: Arc<AtomicBool>,
    /// Folders show as one tile (AutoCompact decides while it is on).
    stack_collapse: bool,
    next_density: Instant,
    /// Presentation mode (Ctrl+Alt+P): not saved, like the C# build.
    pub presentation: bool,
    /// End of the running focus session.
    pub focus_until: Option<Instant>,
    tap: HWND,
    sent: Sent,
    /// Cancels an icon render if its helper or folder membership changed while WIC was working.
    stack_icon_generation: Arc<AtomicU64>,
    applied: HashMap<isize, (i32, u32)>,
    native_ready: bool,
    /// The last refresh hid the taskbars (HideTaskbar), so turning it off must show them again.
    taskbar_hidden: bool,
    pinned_revealed: bool,
    right_revealed: bool,
    right_reveal_until: Instant,
    /// Pointer over a bar, and over its right area, at the last pointer tick.
    pointer_state: Option<(bool, bool)>,
    last_system_light: Option<bool>,
    start_logo_light: Option<bool>,
    // Injection
    injecting: Arc<AtomicBool>,
    injected_pid: Arc<AtomicU32>,
    explorer_pid: u32,
    next_inject: Instant,
    fast_inject_until: Instant,
    last_inject: Option<Instant>,
    explorer_crashes: u32,
    inject_resume_at: Option<Instant>,
    pub needs: Needs,
}

/// MonitorVisual: the appearance that applies to one display.
#[derive(Clone, Copy)]
struct Visual {
    style: u32,
    color: u32,
    auto_contrast: bool,
    app_accent: bool,
    context_style: bool,
    maximized_style: u32,
    wallpaper_accent: bool,
}

fn visual(s: &Settings, layout: Option<&MonitorLayout>, native_ready: bool) -> Visual {
    let any_remembered = !s.app_accent_colors.is_empty();
    match layout.filter(|l| native_ready && l.appearance) {
        Some(l) => Visual {
            style: l.style,
            color: l.color,
            auto_contrast: l.auto_contrast,
            app_accent: l.app_accent || any_remembered,
            context_style: l.context_style,
            maximized_style: l.maximized_style,
            wallpaper_accent: s.wallpaper_accent,
        },
        None => Visual {
            style: s.style,
            color: s.color,
            auto_contrast: s.auto_contrast,
            app_accent: s.app_accent || any_remembered,
            context_style: s.context_style,
            maximized_style: s.maximized_style,
            wallpaper_accent: s.wallpaper_accent,
        },
    }
}

/// Windows treats a zero-alpha acrylic tint inconsistently. One alpha step keeps 0% opacity
/// effectively transparent without jumping to a dark tint.
pub fn ensure_acrylic_color(argb: u32) -> u32 {
    if argb & 0xFF00_0000 != 0 {
        return argb;
    }
    let rgb = argb & 0xFF_FFFF;
    0x0100_0000 | if rgb == 0 { 0x2A405A } else { rgb }
}

/// NearRightArea: the pointer is over the tray end of a bar.
fn near_right_area(bar: Rect, (x, y): (i32, i32)) -> bool {
    bar.contains(x, y)
        && if bar.width() > bar.height() * 3 {
            x >= bar.right - (bar.width() / 3).min(260)
        } else {
            y >= bar.bottom - (bar.height() / 3).min(260)
        }
}

fn same_screen(a: Option<&Screen>, b: &Screen) -> bool {
    a.is_some_and(|a| a.device.eq_ignore_ascii_case(&b.device))
}

fn recent_injected_explorer_exit(
    previous_pid: u32,
    current_pid: u32,
    injected_pid: u32,
    last_inject: Option<Instant>,
    now: Instant,
) -> bool {
    previous_pid != 0
        && current_pid != 0
        && previous_pid != current_pid
        && injected_pid == previous_pid
        && last_inject.is_some_and(|at| now.saturating_duration_since(at) < Duration::from_secs(60))
}

fn cooldown_elapsed(resume_at: Option<Instant>, now: Instant) -> bool {
    resume_at.is_some_and(|at| now >= at)
}

/// The helper window in Explorer: the Rust DLL first, then the C++ one.
pub fn tap_window() -> (HWND, bool) {
    let rust = win::find_message_window(proto::TAP_CLASS);
    if !rust.is_null() {
        return (rust, false);
    }
    for class in proto::LEGACY_TAP_CLASSES {
        let legacy = win::find_message_window(class);
        if !legacy.is_null() {
            return (legacy, true);
        }
    }
    (core::ptr::null_mut(), false)
}

impl Engine {
    pub fn new(store: Store) -> Self {
        let now = Instant::now();
        Self {
            store,
            colors: Colors::default(),
            autohide: AutoHide::default(),
            cycle: WindowCycle::default(),
            hider: ProgramHider::default(),
            clock: Clock::default(),
            capsule: Capsule::default(),
            alt_shelf: AltShelf::default(),
            reduced_motion: win::reduced_motion(),
            show_task_view: win::user_dword(
                r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced",
                "ShowTaskViewButton",
            )
            .unwrap_or(1)
                != 0,
            media: Media::default(),
            popup: None,
            stack_icons_popup: IconCache::default(),
            preview: None,
            pairing: Default::default(),
            active_scene: None,
            before_scene: None,
            last_monitor_count: win::screens().len(),
            display_check_until: now,
            workspace_busy: Arc::new(AtomicBool::new(false)),
            workspace_stop: Arc::new(AtomicBool::new(false)),
            stack_collapse: true,
            next_density: now,
            presentation: false,
            focus_until: None,
            tap: core::ptr::null_mut(),
            sent: Sent::default(),
            stack_icon_generation: Arc::new(AtomicU64::new(0)),
            applied: HashMap::new(),
            native_ready: false,
            taskbar_hidden: false,
            pinned_revealed: false,
            right_revealed: false,
            right_reveal_until: now,
            pointer_state: None,
            last_system_light: None,
            start_logo_light: None,
            injecting: Arc::new(AtomicBool::new(false)),
            injected_pid: Arc::new(AtomicU32::new(0)),
            explorer_pid: win::window_process(win::find_window("Shell_TrayWnd")),
            next_inject: now,
            fast_inject_until: now + Duration::from_secs(30),
            last_inject: None,
            explorer_crashes: 0,
            inject_resume_at: None,
            needs: Needs::default(),
        }
    }

    /// Explorer restarted: new taskbar windows, no helper yet.
    pub fn explorer_restarted(&mut self) -> bool {
        let pid = win::window_process(win::find_window("Shell_TrayWnd"));
        if pid == 0 || pid == self.explorer_pid {
            return false;
        }
        let previous_pid = std::mem::replace(&mut self.explorer_pid, pid);
        let now = Instant::now();
        // Count only a changed Explorer PID after a *successful* recent injection. Duplicate
        // TaskbarCreated broadcasts or an unsuccessful attempt must not disable folders.
        if recent_injected_explorer_exit(
            previous_pid,
            pid,
            self.injected_pid.load(Ordering::Acquire),
            self.last_inject,
            now,
        ) {
            self.explorer_crashes += 1;
            if self.explorer_crashes >= 2 {
                // A repeatedly crashing helper must not restart Explorer in a tight loop.
                // Keep the low-frequency PID watch alive so a stable shell can recover later.
                self.inject_resume_at = Some(now + Duration::from_secs(300));
            }
        } else {
            self.explorer_crashes = 0;
        }
        self.next_inject = now;
        self.fast_inject_until = now + Duration::from_secs(30);
        self.applied.clear();
        self.sent = Sent::default();
        self.stack_icon_generation.fetch_add(1, Ordering::AcqRel);
        self.hider.explorer_restarted();
        true
    }

    /// Retry after a bounded safety pause. The Explorer watchdog stays active during it.
    pub fn resume_injection_after_cooldown(&mut self) -> bool {
        let now = Instant::now();
        if !cooldown_elapsed(self.inject_resume_at, now) {
            return false;
        }
        self.inject_resume_at = None;
        self.explorer_crashes = 0;
        self.next_inject = now;
        self.fast_inject_until = now + Duration::from_secs(30);
        true
    }

    /// Presentation or a focus session: the whole right area is hidden.
    fn quiet(&self) -> bool {
        self.presentation || self.focus_until.is_some_and(|end| Instant::now() < end)
    }

    /// `ApplyProfile`: settings, registry tweaks and auto-hide. False when the slot is empty.
    pub fn apply_profile(&mut self, slot: usize) -> bool {
        let Some(extras) = self.store.apply_profile(slot) else {
            return false;
        };
        for (name, value) in extras.tweaks {
            if let Some(&(_, key, _, _)) = settings::TWEAKS.iter().find(|t| t.0 == name) {
                win::set_user_dword(key, name, value);
            }
        }
        win::set_taskbar_auto_hide(extras.auto_hide);
        let _ = self.store.save();
        win::notify_tray_settings();
        self.colors.invalidate_system();
        self.applied.clear();
        true
    }

    /// `CaptureProfile` into `slot`, with the current registry tweaks and auto-hide.
    pub fn save_profile(&mut self, slot: usize) {
        let tweaks: Vec<(&str, u32)> = settings::TWEAKS
            .iter()
            .map(|&(name, key, default, _)| (name, win::user_dword(key, name).unwrap_or(default)))
            .collect();
        self.store
            .save_profile(slot, &tweaks, win::taskbar_auto_hides());
        let _ = self.store.save();
    }

    /// Theme or accent changed; Windows may also reset the window accent then.
    pub fn theme_changed(&mut self, wallpaper: bool) {
        self.colors.invalidate_system();
        self.start_logo_light = None;
        if wallpaper {
            self.colors.invalidate_wallpaper();
        }
        self.applied.clear();
    }

    pub fn display_changed(&mut self) {
        self.colors.invalidate_wallpaper();
        self.display_check_until = Instant::now() + Duration::from_secs(10);
    }

    /// Writes a scene and its auto-hide (`ApplyScene`). False for an unknown scene version.
    fn write_scene(&mut self, scene: &serde_json::Map<String, serde_json::Value>) -> bool {
        let Some(auto_hide) = self.store.apply_scene(scene) else {
            return false;
        };
        if win::taskbar_auto_hides() != auto_hide {
            win::set_taskbar_auto_hide(auto_hide);
        }
        let _ = self.store.save();
        self.colors.invalidate_system();
        self.applied.clear();
        true
    }

    /// A scene the user picked: it also ends any automatic scene.
    pub fn apply_scene(&mut self, id: &str) -> bool {
        let Some(scene) = self.store.scene(id) else {
            return false;
        };
        self.active_scene = None;
        self.before_scene = None;
        self.write_scene(&scene)
    }

    /// `EvaluateAutomaticScenes`, run on display changes and at the time the last check asked
    /// for. Returns whether settings changed and the delay in ms until the next check (`None`
    /// without rules).
    pub fn evaluate_scenes(&mut self) -> (bool, Option<u32>) {
        let screens = win::screens();
        let count = screens.len();
        // A connected external monitor restores the first workspace that asks for it.
        if count > self.last_monitor_count && count > 1 {
            let dock = self
                .store
                .settings
                .workspaces
                .iter()
                .find(|w| w.restore_on_connect)
                .cloned();
            if let Some(workspace) = dock {
                crate::workspace::restore_in_background(
                    workspace,
                    self.workspace_busy.clone(),
                    self.workspace_stop.clone(),
                );
            }
        }
        self.last_monitor_count = count;
        let rules = self.store.settings.scene_rules.clone();
        if rules.is_empty() && self.active_scene.is_none() {
            return (false, None);
        }
        let now = crate::workspace::now();
        let devices: Vec<String> = screens.iter().map(|s| s.device.clone()).collect();
        let foreground_rules = rules
            .iter()
            .any(|r| r.foreground.is_some() || r.fullscreen_only);
        let (foreground, fullscreen) = if foreground_rules {
            let window = unsafe { GetForegroundWindow() };
            let path = win::process_path(win::window_process(window));
            let full = win::screen_of(window).is_some_and(|s| win::covered_by_fullscreen(s.bounds));
            (path, full)
        } else {
            (None, false)
        };
        let scene = settings::select_rule(&rules, now, &devices, foreground.as_deref(), fullscreen)
            .and_then(|rule| self.store.scene(&rule.scene_id));
        let scene_id = scene
            .as_ref()
            .and_then(|s| s.get("Id"))
            .and_then(|id| id.as_str())
            .map(str::to_string);
        let mut changed = false;
        match (scene, scene_id) {
            (Some(scene), Some(id)) if self.active_scene.as_deref() != Some(id.as_str()) => {
                if self.before_scene.is_none() {
                    self.before_scene = Some(
                        self.store
                            .capture_scene("Before automatic scene", win::taskbar_auto_hides()),
                    );
                }
                if self.write_scene(&scene) {
                    self.active_scene = Some(id);
                    changed = true;
                }
            }
            (None, _) if self.active_scene.is_some() => {
                if let Some(before) = self.before_scene.take() {
                    changed = self.write_scene(&before);
                }
                self.active_scene = None;
            }
            _ => {}
        }
        let mut delay = settings::next_boundary(&rules, now).map_or(60_000, |seconds| {
            (seconds * 1000 + 150).clamp(1000, 60_000) as u32
        });
        if foreground_rules || Instant::now() < self.display_check_until {
            delay = delay.min(2000);
        }
        (changed, (!rules.is_empty()).then_some(delay))
    }

    /// Restores a saved workspace on a worker thread.
    pub fn open_workspace(&mut self, index: usize) {
        if let Some(workspace) = self.store.settings.workspaces.get(index).cloned() {
            crate::workspace::restore_in_background(
                workspace,
                self.workspace_busy.clone(),
                self.workspace_stop.clone(),
            );
        }
    }

    /// Follow Windows light/dark: apply the chosen theme only when the Windows mode changed,
    /// so a theme picked under the same mode is not undone. Returns true when settings changed.
    pub fn sync_windows_theme(&mut self, force: bool) -> bool {
        if !self.store.settings.follow_windows_theme {
            self.last_system_light = None;
            return false;
        }
        let light = win::system_uses_light_theme();
        if !force && self.last_system_light == Some(light) {
            return false;
        }
        self.last_system_light = Some(light);
        let s = &self.store.settings;
        let wanted = if light {
            &s.light_theme_id
        } else {
            &s.dark_theme_id
        };
        if wanted.starts_with("shared-") {
            // An imported design; when it is gone, keep the current look rather than replace it.
            let Some(p) = self.store.shared_theme(wanted) else {
                return false;
            };
            if p.matches(&self.store.settings) {
                return false;
            }
            let store = &mut self.store;
            store.set("Style", p.style.into());
            store.set("Color", (p.color as i32).into());
            store.set("AutoContrast", p.auto_contrast.into());
            store.set("AppAccent", false.into());
            store.set("WallpaperAccent", false.into());
            store.set("ContextStyle", p.context_style.into());
            store.set("MaximizedStyle", p.maximized_style.into());
            store.set("DockShape", p.dock_shape.into());
            let _ = store.save();
            return true;
        }
        let Some(theme) = settings::find_theme(wanted)
            .or_else(|| settings::find_theme(if light { "pearl" } else { "glass" }))
        else {
            return false;
        };
        if self.store.theme_match().is_some_and(|t| t.id == theme.id) {
            return false;
        }
        self.store.apply_theme(theme);
        let _ = self.store.save();
        true
    }

    /// The 100 ms pointer timer's cheap check: true when a refresh could change something,
    /// that is the pointer entered or left a bar or its right area, or a tray reveal may expire.
    pub fn pointer_moved(&mut self) -> bool {
        let pointer = win::cursor();
        let state = win::taskbar_windows()
            .into_iter()
            .filter_map(win::window_rect)
            .fold((false, false), |(on, near), bar| {
                (
                    on || bar.contains(pointer.0, pointer.1),
                    near || near_right_area(bar, pointer),
                )
            });
        let changed = self.pointer_state.replace(state) != Some(state);
        changed || self.right_revealed
    }

    /// Recomputes and sends the look. `clarity_reread` re-samples Clarity's pixels.
    pub fn refresh(&mut self, shell: HWND, clarity_reread: bool) {
        self.resume_injection_after_cooldown();
        self.explorer_restarted();
        let s = self.store.settings.clone();
        if self.stack_icons_popup.prefetch(&s.app_stacks)
            && let Some(popup) = self.popup.as_mut()
        {
            popup.update_icons(&self.stack_icons_popup);
        }
        if clarity_reread {
            self.colors.new_clarity_round();
        }
        let now = Instant::now();
        self.reduced_motion = win::reduced_motion();
        self.show_task_view = win::user_dword(
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced",
            "ShowTaskViewButton",
        )
        .unwrap_or(1)
            != 0;
        let alt = win::alt_down();
        let pointer = win::cursor();
        let bars = win::taskbars();
        let on_bar = bars.iter().any(|b| b.bounds.contains(pointer.0, pointer.1));
        let near_right = bars.iter().any(|b| near_right_area(b.bounds, pointer));

        if alt {
            self.pinned_revealed = true;
        } else if self.pinned_revealed && !on_bar {
            self.pinned_revealed = false;
        }
        // RightAreaModes.UpdateAltReveal: Alt reveals the tray; it stays while the pointer is over it.
        if alt || (self.right_revealed && near_right) {
            self.right_revealed = true;
            self.right_reveal_until = now + Duration::from_millis(450);
        } else if now >= self.right_reveal_until {
            self.right_revealed = false;
        }
        let stack_ranges = s.app_stacks.pack_ranges();
        let identity_mask = s.app_stacks.identity_mask();
        let has_stacks = stack_ranges != 0 || identity_mask != 0;
        // Folders replace pinned hiding: both would fight over the same buttons.
        let pinned_hidden = !has_stacks && s.hide_pinned_until_alt && !self.pinned_revealed;
        if has_stacks && now >= self.next_density {
            self.next_density = now + Duration::from_secs(2);
            self.stack_collapse = stack_collapse(&s, &bars, self.stack_collapse);
        }
        let stack_flags = (if has_stacks {
            alt as usize
                | (on_bar as usize) << 1
                | (self.stack_collapse as usize) << 2
                | (identity_mask as usize) << 3
        } else {
            0
        }) | if s.app_stacks.enabled {
            proto::STACKS_ALLOW_CREATE
        } else {
            0
        };
        let mouse_peek = settings::has_mouse_peek(&s.right_modes);
        let quiet = self.quiet();
        let tray_mask = if quiet {
            31
        } else {
            settings::hidden_mask(
                &s.right_modes,
                self.right_revealed,
                mouse_peek && near_right,
            )
        };

        let foreground = unsafe { GetForegroundWindow() };
        let lens = s.focus_lens || self.focus_until.is_some_and(|end| now < end);
        let mut hidden = s.hidden_programs.clone();
        if self.presentation {
            hidden.extend(s.presentation_hidden_programs.iter().cloned());
        }
        self.hider.update(hidden, lens, alt, foreground as isize);
        let maximized = !foreground.is_null() && unsafe { IsZoomed(foreground) }.as_bool();
        let foreground_screen = win::screen_of(foreground);
        let sample_icon = s.app_accent || s.monitor_layouts.iter().any(|l| l.app_accent);
        let app_tint = if sample_icon || !s.app_accent_colors.is_empty() {
            self.colors
                .app_tint(foreground, sample_icon, |path| s.accent_color_for(path))
        } else {
            None
        };

        let (tap, legacy) = tap_window();
        if tap != self.tap {
            // A new helper knows nothing yet: send everything, also to a reused HWND value.
            self.tap = tap;
            self.sent = Sent::default();
            self.stack_icon_generation.fetch_add(1, Ordering::AcqRel);
            if !tap.is_null() {
                // An earlier winBar may have left stacks or hover on the helper: clear them.
                post(tap, proto::MSG_STACKS, 0, 0);
            }
        }
        // Explorer's old C++ helper does not know the Edge Islands shape. Keep its existing taskbar
        // background until the Rust helper is active after a normal Explorer restart.
        let islands_requested = s.dock_shape == 1 && !legacy && !tap.is_null();
        let islands = if islands_requested && self.sent.dock_shape != Some(1) {
            // The one-time acknowledgement queues XAML creation before WBM6 hides the native
            // fill. A failed transition keeps Explorer's regular background for this pass.
            let installed = send_control(tap, proto::MSG_DOCK_SHAPE, 1);
            if installed {
                self.sent.dock_shape = Some(1);
            }
            installed
        } else {
            islands_requested
        };
        let mut clarity = false;
        self.native_ready = !tap.is_null()
            && self.send_snapshot(
                &s,
                &bars,
                alt,
                pointer,
                foreground_screen.as_ref(),
                maximized,
                app_tint,
                &mut clarity,
                islands,
            );
        // Only replace the native Search host once the helper has accepted the current look.
        // Otherwise Alt must still be able to reveal Windows' own Search control.
        let search_hidden = s.search_only_with_alt && (!alt || (islands && self.native_ready));

        let active_style = if s.context_style && maximized {
            s.maximized_style
        } else {
            s.style
        };
        let hide_background = active_style > 0 || islands;
        if !tap.is_null() {
            if self.sent.background != Some(hide_background) {
                post(tap, proto::MSG_BACKGROUND, hide_background as usize, 0);
                self.sent.background = Some(hide_background);
            }
            if !legacy
                && !islands
                && self.sent.dock_shape != Some(0)
                && send_control(tap, proto::MSG_DOCK_SHAPE, 0)
            {
                // Restore the regular fill before removing the islands.
                self.sent.dock_shape = Some(0);
            }
            if self.sent.tray != Some(tray_mask) {
                post(tap, proto::MSG_TRAY, tray_mask as usize, 0);
                self.sent.tray = Some(tray_mask);
            }
            if !legacy && self.sent.search_hidden != Some(search_hidden) {
                post(tap, proto::MSG_SEARCH, search_hidden as usize, 0);
                self.sent.search_hidden = Some(search_hidden);
            }
            let pinned = ((s.keep_pinned as usize) << 1) | pinned_hidden as usize;
            if self.sent.pinned != Some(pinned) {
                post(tap, proto::MSG_PINNED, pinned, 0);
                self.sent.pinned = Some(pinned);
            }
            if self.sent.hover != Some(s.hover_animation) {
                post(tap, proto::MSG_HOVER_MOTION, s.hover_animation as usize, 0);
                self.sent.hover = Some(s.hover_animation);
            }
            if !legacy {
                // Bit 0 enables the replacement glyph. Bit 1 also carries Windows' current
                // light mode to closed app folders, even when the native Start glyph stays on.
                let light = *self
                    .start_logo_light
                    .get_or_insert_with(win::system_uses_light_theme);
                let logo_mode = u32::from(s.match_start_logo) | (u32::from(light) << 1);
                if self.sent.start_logo != Some(logo_mode) {
                    post(tap, proto::MSG_START_LOGO, logo_mode as usize, 0);
                    self.sent.start_logo = Some(logo_mode);
                }
            }
            if self.sent.wheel != Some(s.wheel_cycle) {
                post(tap, proto::MSG_WHEEL, s.wheel_cycle as usize, 0);
                self.sent.wheel = Some(s.wheel_cycle);
            }
            // Folder hover, drops (which create the first folder) and wheel notches go to the receiver.
            let receiver = shell as usize;
            if self.sent.receiver != Some(receiver) {
                post(tap, proto::MSG_HOVER_RECEIVER, receiver, 0);
                self.sent.receiver = Some(receiver);
            }
            if self.sent.stacks != Some((stack_ranges, stack_flags)) {
                post(
                    tap,
                    proto::MSG_STACKS,
                    stack_ranges as usize,
                    stack_flags as isize,
                );
                self.sent.stacks = Some((stack_ranges, stack_flags));
            }
            let groups_payload = stacks::payload(&s);
            if let Some(groups) = groups_payload.as_ref()
                && self.sent.stack_groups.as_ref() != Some(groups)
                && send_copy_data(tap, proto::WBS1, groups)
            {
                self.sent.stack_groups = Some(groups.clone());
            }
            // WBS1 remains the wire contract for older helpers. Only the Rust helper accepts
            // the optional WBS2 bitmap; shell icon resolution and WIC scaling stay off both the
            // app's message thread and Explorer's XAML thread.
            if !legacy
                && self.sent.stack_groups.as_ref() == groups_payload.as_ref()
                && let Some(groups) = self.sent.stack_groups.as_ref()
                && (self.sent.stack_icon_wire.as_ref() != Some(groups)
                    || !self
                        .sent
                        .stack_icons
                        .as_ref()
                        .is_some_and(|known| known.matches_settings(&s)))
                && let Some(wire) = proto::decode_stacks(groups)
            {
                self.sent.stack_icon_wire = Some(groups.clone());
                let source = stack_icons::Source::from_settings(&s, &wire);
                if self.sent.stack_icons.as_ref() != Some(&source) {
                    self.sent.stack_icons = Some(source.clone());
                    let generation = self.stack_icon_generation.fetch_add(1, Ordering::AcqRel) + 1;
                    if source.has_members() {
                        let latest = self.stack_icon_generation.clone();
                        let receiver = tap as usize;
                        // Failure to create a worker leaves the WBS1 initial tile usable. It
                        // must not panic on the app message thread and exit winBar.
                        let _ = std::thread::Builder::new().spawn(move || {
                            if latest.load(Ordering::Acquire) != generation {
                                return;
                            }
                            let payload = stack_icons::render(&source);
                            if latest.load(Ordering::Acquire) == generation
                                && let Some(payload) = payload
                                && !send_copy_data(receiver as HWND, proto::WBS2, &payload)
                            {
                                // Explorer may be busy rebuilding its taskbar after a drop.
                                // One delayed retry stays on this short-lived worker.
                                std::thread::sleep(Duration::from_millis(250));
                                if latest.load(Ordering::Acquire) == generation {
                                    let _ = send_copy_data(receiver as HWND, proto::WBS2, &payload);
                                }
                            }
                        });
                    }
                }
            }
        }

        // The global brush follows the primary display.
        let screens = win::screens();
        if let Some(primary) = screens.iter().find(|screen| screen.primary) {
            let global = visual(&s, None, false);
            let active = same_screen(foreground_screen.as_ref(), primary);
            let accent = if islands {
                (0, 0)
            } else {
                self.resolve(primary, global, active, maximized, app_tint, &mut clarity)
            };
            if !tap.is_null() && self.sent.accent != Some(accent) {
                post(tap, proto::MSG_ACCENT, accent.0 as usize, accent.1 as isize);
                self.sent.accent = Some(accent);
            }
        }
        let native_brush = self.native_ready || !tap.is_null();
        self.apply_accents(
            &s,
            &bars,
            foreground_screen.as_ref(),
            maximized,
            app_tint,
            native_brush,
            &mut clarity,
            islands,
        );
        if s.hide_taskbar {
            for bar in &bars {
                let _ = unsafe { ShowWindow(bar.handle, 0) }; // SW_HIDE
            }
            self.taskbar_hidden = true;
        } else if std::mem::take(&mut self.taskbar_hidden) {
            for bar in &bars {
                let _ = unsafe { ShowWindow(bar.handle, 5) }; // SW_SHOW
            }
        }

        let accent = self.store.theme_match().map_or(0x8BB8E8, |t| t.accent);
        self.autohide.update_pills(
            s.edge_handle && !s.hide_taskbar && !self.presentation,
            &bars,
            accent,
            s.edge_handle_style,
        );
        let watch_fullscreen = self.autohide.fullscreen_watch(s.hide_taskbar, &bars);

        let require_helper = s.has_native_overrides()
            || s.hover_animation != 0
            || s.entrance_animation != 0
            || s.wheel_cycle
            || has_stacks
            || s.search_only_with_alt
            || s.match_start_logo
            || s.dock_shape == 1;
        let wants_helper = hide_background || tray_mask != 0 || pinned_hidden || require_helper;
        if tap.is_null() && wants_helper {
            self.inject(shell);
        }
        let layout_modes = s
            .monitor_layouts
            .iter()
            .filter(|l| l.native_visibility)
            .filter_map(|l| l.right_modes);
        let any_peek = settings::has_peek(&s.right_modes)
            || layout_modes.clone().any(|m| settings::has_peek(&m));
        let any_mouse_peek =
            mouse_peek || layout_modes.clone().any(|m| settings::has_mouse_peek(&m));
        let layout_pins = s
            .monitor_layouts
            .iter()
            .any(|l| l.native_pinned && l.hide_pinned_until_alt);
        let context = s.context_style
            || s.monitor_layouts
                .iter()
                .any(|l| l.appearance && l.context_style);
        let auto_hides = self.autohide.enabled();
        self.needs = Needs {
            alt: any_peek
                || s.hide_pinned_until_alt
                || s.search_only_with_alt
                || layout_pins
                || lens
                || has_stacks,
            pointer: has_stacks
                || any_mouse_peek
                || self.pinned_revealed
                || self.right_revealed
                || (alt && (any_peek || s.hide_pinned_until_alt || layout_pins)),
            // With Windows auto-hide, a fullscreen app coming to the front starts the reveal watch.
            foreground: context
                || auto_hides
                || lens
                || sample_icon
                || !s.app_accent_colors.is_empty()
                || s.has_native_overrides(),
            foreground_location: context,
            clarity,
            inject: tap.is_null() && wants_helper && self.inject_resume_at.is_none(),
            explorer_watch: wants_helper,
            legacy_pinned: legacy && pinned_hidden,
            fullscreen: watch_fullscreen,
            taskbar_moves: !s.hide_taskbar && (s.entrance_animation != 0 || s.edge_handle),
            new_windows: self.hider.active(),
            ..Needs::default()
        };
        if s.entrance_animation == 0 || s.hide_taskbar {
            self.autohide.forget_entrance();
        } else {
            self.autohide.seed_entrance(&bars);
        }
        if s.hide_taskbar || quiet {
            self.popup = None;
            self.preview = None;
        }
        self.update_overlays(shell, &s, &bars, alt, pointer);
    }

    /// Styled clock, media rail and Alt capsule (phase 4 surfaces).
    fn update_overlays(
        &mut self,
        shell: HWND,
        s: &Settings,
        bars: &[Taskbar],
        alt: bool,
        pointer: (i32, i32),
    ) {
        let language = crate::language(&s.language);
        if s.hide_taskbar || self.presentation || !s.any_clock() {
            self.clock.hide_all();
        } else {
            let revealed = self.right_revealed || alt;
            let native = self.native_ready;
            self.clock.update(
                bars,
                &s.world_time_zones,
                language,
                s.dock_shape == 1,
                |bar: &Taskbar| {
                    let layout = s.layout_for(&bar.screen.device);
                    let own = layout.filter(|l| l.clock_enabled);
                    let (wanted, second) = match own {
                        Some(l) => (l.clock_layout, l.secondary_time_zone.clone()),
                        None => (s.clock_layout, s.secondary_time_zone.clone()),
                    };
                    let allowed = own.is_some() || !s.clock_on_primary_only || bar.screen.primary;
                    let modes = layout
                        .filter(|l| native && l.native_visibility)
                        .and_then(|l| l.right_modes)
                        .unwrap_or(s.right_modes);
                    let pointer_revealed =
                        settings::has_mouse_peek(&modes) && near_right_area(bar.bounds, pointer);
                    let shown =
                        allowed && settings::clock_visible(&modes, revealed, pointer_revealed);
                    clock::Want {
                        layout: if shown { wanted } else { 0 },
                        second_zone: second,
                    }
                },
            );
        }
        let media = s.show_media_rail && !self.quiet() && !s.hide_taskbar;
        self.media.enable(media, shell);
        self.media.set_islands(s.dock_shape == 1);
        self.needs.alt |= !s.hide_taskbar; // the Alt capsule
        self.poll_overlays_with(s, bars, alt, pointer);
    }

    /// The 150 ms overlay poll: card hover, capsule and media progress, without a full refresh.
    pub fn poll_overlays(&mut self) {
        let s = self.store.settings.clone();
        let bars = win::taskbars();
        self.poll_overlays_with(&s, &bars, win::alt_down(), win::cursor());
    }

    fn poll_overlays_with(
        &mut self,
        s: &Settings,
        bars: &[Taskbar],
        alt: bool,
        pointer: (i32, i32),
    ) {
        let lang = crate::language(&s.language);
        let label = crate::t(lang, "Settings", "Optionen", "Optione");
        let visible: Vec<Rect> = bars
            .iter()
            .filter_map(|b| clock::visible_bar(b.bounds, b.screen.bounds))
            .collect();
        self.alt_shelf.update(
            s.dock_shape == 1
                && s.search_only_with_alt
                && self.native_ready
                && !s.hide_taskbar
                && !self.presentation,
            alt,
            &visible,
            pointer,
            lang,
            self.show_task_view,
            self.reduced_motion,
        );
        self.capsule.update(
            !s.hide_taskbar,
            alt,
            &visible,
            label,
            lang,
            s.dock_shape == 1,
            self.alt_shelf.bounds(),
        );
        self.clock.hover(pointer, bars);
        self.media.update(bars, pointer, lang);
        let on_other_taskbar_area = self.popup.as_ref().is_some_and(|popup| {
            let Owner::Stack { bar, .. } = popup.owner() else {
                return false;
            };
            bars.iter()
                .find(|candidate| candidate.handle as isize == bar)
                .and_then(|taskbar| clock::visible_bar(taskbar.bounds, taskbar.screen.bounds))
                .is_some_and(|bounds| popup.pointer_on_taskbar_away_from_anchor(pointer, bounds))
        });
        if on_other_taskbar_area || self.popup.as_mut().is_some_and(|p| p.expired(pointer)) {
            self.popup = None;
        }
        if self.preview.as_mut().is_some_and(|p| p.expired(pointer)) {
            self.preview = None;
        }
        self.needs.hover_poll = self.popup.is_some()
            || self.preview.is_some()
            || self.clock.card_possible()
            || self.media.shown()
            || self.capsule.visible()
            || self.alt_shelf.visible()
            || self.alt_shelf.animating()
            || self.alt_shelf.watching_search()
            || self.alt_shelf.search_shift_active()
            || (alt && !s.hide_taskbar);
        self.needs.shelf_motion = self.alt_shelf.animating();
        self.needs.clock_tick = self.clock.any_shown();
        self.needs.media_tick = self.media.playing();
    }

    /// Mouse input on a surface; returns what the shell must do next.
    pub fn surface_mouse(&mut self, window: HWND, l: LPARAM) -> Option<Followup> {
        let (message, x, y) = crate::gfx::unpack(l);
        if self.alt_shelf.window() == Some(window) {
            return self.alt_shelf.mouse(message, x, y).map(Followup::AltShelf);
        }
        if self.capsule.window() == Some(window) {
            return self.capsule.mouse(message, x, y).map(Followup::Capsule);
        }
        if let Some(popup) = self.popup.as_mut().filter(|p| p.window() == window) {
            let click = popup.mouse(message, x, y)?;
            return self.popup_click(click);
        }
        if let Some(preview) = self.preview.as_mut().filter(|p| p.window() == window) {
            if preview.mouse(message, x, y) {
                self.preview = None;
            }
            return None;
        }
        if self.media.card_window() == Some(window) && message == 0x0202 {
            self.media.click(x, y);
        }
        None
    }

    fn popup_click(&mut self, click: Click) -> Option<Followup> {
        match click {
            Click::Close => self.popup = None,
            Click::Folder(path) => {
                self.popup = None;
                stacks::open_folder(&path);
            }
            Click::Menu { slot, member } => {
                return Some(Followup::RemoveMenu {
                    slot,
                    app_id: member.app_id,
                });
            }
            Click::Extract {
                slot,
                member,
                point,
            } => {
                // Commit only over a taskbar or its auto-hide edge on the owning display.
                // A canceled drag keeps the member in its folder. Starting a closed favorite
                // gives it a taskbar tile.
                let on_bar = win::taskbars()
                    .iter()
                    .any(|bar| folder_extract_drop_zone(bar.bounds, bar.screen.bounds, point));
                if on_bar {
                    self.remove_stack_member(slot, &member.app_id);
                    let windows = if stacks::needs_identity_scan(&member) {
                        crate::cycle::app_windows_with_ids()
                    } else {
                        crate::cycle::app_windows()
                    };
                    if stacks::member_windows(&member, &windows).is_empty() {
                        stacks::open_app(&member);
                    }
                    return Some(Followup::Refresh);
                }
            }
            Click::App {
                slot,
                member,
                anchor,
            } => {
                let palette = self.popup.as_ref().map(|p| p.palette());
                self.popup = None;
                let windows = if stacks::needs_identity_scan(&member) {
                    crate::cycle::app_windows_with_ids()
                } else {
                    crate::cycle::app_windows()
                };
                let mine = stacks::member_windows(&member, &windows);
                let overview = self
                    .store
                    .settings
                    .app_stacks
                    .groups
                    .get(slot)
                    .is_some_and(|g| g.app_click_mode == 1);
                let followup = if overview && mine.len() > 1 {
                    let title = if member.name.trim().is_empty() {
                        &member.app_id
                    } else {
                        &member.name
                    };
                    self.preview =
                        palette.and_then(|p| PreviewPopup::open(&mine, title, p, anchor));
                    if self.preview.is_none() {
                        Some(Followup::Windows(
                            mine.iter()
                                .map(|w| (w.handle as isize, w.title.clone()))
                                .collect(),
                        ))
                    } else {
                        None
                    }
                } else if let Some(window) = mine.first() {
                    crate::cycle::bring(window.handle);
                    None
                } else {
                    stacks::open_app(&member);
                    None
                };
                self.remember_last_used(slot, &member.app_id);
                return followup;
            }
        }
        None
    }

    /// `RememberLastUsed`: marks the app launched last in an identity folder.
    fn remember_last_used(&mut self, slot: usize, app_id: &str) {
        let mut stacks = self.store.settings.app_stacks.clone();
        let Some(group) = stacks
            .groups
            .get_mut(slot)
            .filter(|g| !g.members.is_empty())
        else {
            return;
        };
        if group
            .last_used
            .as_deref()
            .is_some_and(|id| id.eq_ignore_ascii_case(app_id))
        {
            return;
        }
        group.last_used = Some(app_id.to_string());
        self.store.set_stacks(&stacks, None);
        let _ = self.store.save();
    }

    /// "Remove from folder": a folder left with one app is removed.
    pub fn remove_stack_member(&mut self, slot: usize, app_id: &str) {
        let mut stacks = self.store.settings.app_stacks.clone();
        if stacks.remove_member(slot, app_id) {
            self.popup = None;
            self.store.set_stacks(&stacks, None);
            let _ = self.store.save();
        }
    }

    pub fn close_popup(&mut self) -> bool {
        let folder = self.popup.take().is_some();
        let preview = self.preview.take().is_some();
        folder || preview
    }

    /// A shell icon worker finished. The popup may have closed or switched folders since then.
    pub fn popup_icons_ready(&mut self) {
        if self.stack_icons_popup.complete()
            && let Some(popup) = self.popup.as_mut()
        {
            popup.update_icons(&self.stack_icons_popup);
        }
    }

    /// Sample the same effective appearance that WBM6 sends for this taskbar. Popup paint then
    /// uses this one value instead of resolving a potentially different foreground monitor.
    fn stack_popup_look(&mut self, bar: &Taskbar) -> stacks::PopupLook {
        let foreground = unsafe { GetForegroundWindow() };
        let maximized = !foreground.is_null() && unsafe { IsZoomed(foreground) }.as_bool();
        let foreground_screen = win::screen_of(foreground);
        let active = same_screen(foreground_screen.as_ref(), &bar.screen);
        let s = &self.store.settings;
        let v = visual(s, s.layout_for(&bar.screen.device), self.native_ready);
        let style = if v.context_style && maximized && active {
            v.maximized_style
        } else {
            v.style
        }
        .min(5);
        // The helper already has this per-monitor snapshot. Reuse its exact tint rather than
        // re-sampling the foreground icon or wallpaper on a click.
        if let Some(accent_color) = self
            .sent
            .snapshot
            .as_deref()
            .and_then(proto::decode)
            .and_then(|entries| {
                entries
                    .into_iter()
                    .find(|entry| entry.taskbar == bar.handle as u64)
            })
            .map(|entry| entry.accent_color)
        {
            return stacks::PopupLook {
                style,
                accent_color,
            };
        }
        let sample_icon = s.app_accent || s.monitor_layouts.iter().any(|l| l.app_accent);
        let app_tint = if sample_icon || !s.app_accent_colors.is_empty() {
            self.colors
                .app_tint(foreground, sample_icon, |path| s.accent_color_for(path))
        } else {
            None
        };
        let islands = s.dock_shape == 1;
        let accent_color = if islands {
            0
        } else {
            self.resolve(&bar.screen, v, active, maximized, app_tint, &mut false)
                .1
        };
        stacks::PopupLook {
            style,
            accent_color,
        }
    }

    /// `OnStackPreviewHover`: the helper reports the pointer on or off a folder tile.
    pub fn stack_hover(&mut self, bar: HWND, slot: u32, entered: bool, clicked: bool) {
        let slot = slot as usize;
        if !entered {
            // A drag needs the folder out of the pointer path at once.
            if clicked {
                self.popup = None;
            } else if let Some(popup) = self.popup.as_mut().filter(|p| {
                matches!(p.owner(), Owner::Stack { bar: open_bar, slot: open_slot, keyboard: false }
                    if open_slot == slot && (bar.is_null() || open_bar == bar as isize))
            }) {
                popup.schedule_close();
            }
            return;
        }
        // A click on a folder replaces an app window preview. A preview left open from the
        // previous pointer target must not swallow the folder's explicit click.
        if self.preview.is_some() {
            if !clicked {
                return;
            }
            self.preview = None;
        }
        // Explorer can deliver a queued move after the pointer left the taskbar.
        let pointer = win::cursor();
        let bars = win::taskbars();
        // A task button can live in an XAML root without a taskbar owner. Resolve the visible
        // bar under the pointer when the helper sends zero or a stale handle.
        let target = bars
            .iter()
            .filter(|b| b.handle == bar)
            .find_map(|b| {
                stack_pointer_bar(b.bounds, b.screen.bounds, pointer, clicked)
                    .map(|visible| (b, visible))
            })
            .or_else(|| {
                bars.iter().find_map(|b| {
                    stack_pointer_bar(b.bounds, b.screen.bounds, pointer, clicked)
                        .map(|visible| (b, visible))
                })
            });
        let Some((target_bar, visible)) = target else {
            return;
        };
        let bar = target_bar.handle;
        let same = |p: &Popup| {
            p.owner()
                == Owner::Stack {
                    bar: bar as isize,
                    slot,
                    keyboard: false,
                }
        };
        let s = &self.store.settings;
        let layout = self
            .native_ready
            .then(|| s.layout_for(&target_bar.screen.device))
            .flatten();
        let config = s.app_stacks.for_layout(layout);
        let group = config
            .groups
            .get(slot)
            .filter(|g| config.enabled && g.enabled && !s.hide_taskbar && !self.presentation);
        let Some(group) = group else {
            if let Some(popup) = self.popup.as_mut() {
                popup.schedule_close();
            }
            return;
        };
        // A click-open folder must not cover another folder tile the pointer moves to.
        if self.popup.as_ref().is_some_and(|p| !same(p)) {
            self.popup = None;
        }
        if group.open_on_click && !clicked {
            return;
        }
        if let Some(popup) = self.popup.as_mut() {
            popup.cancel_close();
            if clicked {
                popup.raise();
            }
            return;
        }
        let anchor = stacks::hover_anchor(visible, pointer.0);
        let empty = empty_folder_text(s);
        let group = group.clone();
        let look = self.stack_popup_look(target_bar);
        let s = &self.store.settings;
        self.popup = Popup::open_stack(
            s,
            &group,
            look,
            &mut self.stack_icons_popup,
            slot,
            bar as isize,
            anchor,
            false,
            empty,
        );
    }

    /// Ctrl+Alt+F1-F12 (`OpenStackByShortcut`): toggles the folder with that key on the primary bar.
    pub fn open_stack_shortcut(&mut self, key: u32) {
        let s = &self.store.settings;
        let found = s
            .app_stacks
            .groups
            .iter()
            .enumerate()
            .find(|(_, g)| g.enabled && g.members.len() >= 2 && g.shortcut_key == key)
            .filter(|_| s.app_stacks.enabled);
        let Some((slot, group)) = found.filter(|_| !s.hide_taskbar && !self.presentation) else {
            return;
        };
        let bars = win::taskbars();
        let Some(bar) = bars.iter().find(|b| b.screen.primary).or(bars.first()) else {
            return;
        };
        if self
            .popup
            .take()
            .is_some_and(|p| matches!(p.owner(), Owner::Stack { slot: open, .. } if open == slot))
        {
            return;
        }
        let empty = empty_folder_text(s);
        let group = group.clone();
        let look = self.stack_popup_look(bar);
        let s = &self.store.settings;
        self.popup = Popup::open_stack(
            s,
            &group,
            look,
            &mut self.stack_icons_popup,
            slot,
            bar.handle as isize,
            stacks::center_anchor(bar.bounds),
            true,
            empty,
        );
    }

    /// The folder shelf (Ctrl+Alt+O, `--folders`): toggles it on the bar under the pointer, else
    /// on the primary bar.
    pub fn toggle_shelf(&mut self) {
        if self.popup.take().is_some_and(|p| p.owner() == Owner::Shelf) {
            return;
        }
        let s = &self.store.settings;
        let pointer = win::cursor();
        let bars = win::taskbars();
        let anchor = match bars
            .iter()
            .find(|b| b.bounds.contains(pointer.0, pointer.1))
        {
            Some(b) if b.bounds.width() > b.bounds.height() => {
                stacks::hover_anchor(b.bounds, pointer.0)
            }
            _ => match bars.iter().find(|b| b.screen.primary).or(bars.first()) {
                Some(b) => stacks::center_anchor(b.bounds),
                None => return,
            },
        };
        let lang = crate::language(&s.language);
        self.popup = Popup::open_shelf(
            &s.folder_paths,
            anchor,
            crate::t(lang, "Folder shelf", "Ordnerstapel", "Ordnerstapel").to_string(),
            crate::t(
                lang,
                "Your folders, one click away",
                "Deine Ordner, ein Klick entfernt",
                "Dini Ordner, en Klick wiit ewäg",
            ),
            crate::t(
                lang,
                "No folders selected yet. Add some in winBar settings.",
                "Noch keine Ordner ausgewählt. Füge sie in den winBar-Einstellungen hinzu.",
                "No kei Ordner usgwählt. Füeg sie i de winBar-Iistellige dezue.",
            ),
        );
    }

    /// `CreateStackFromDrag`: an app icon was dropped on another one in the taskbar.
    pub fn stack_drop(&mut self, drop: &proto::Drop) {
        let s = &self.store.settings;
        if !s.app_stacks.enabled || s.hide_taskbar || self.presentation {
            return;
        }
        let bars = win::taskbars();
        let Some(bar) = bars.iter().find(|b| b.handle as u64 == drop.taskbar) else {
            return;
        };
        let windows = crate::cycle::app_windows();
        let apps = crate::cycle::taskbar_apps(bar.handle, &windows);
        // Explorer can reorder buttons during its own drag gesture. The current UI Automation
        // rectangles may therefore no longer match the source's *start* rectangle. Prefer the
        // AppIds observed by the Explorer helper, and use coordinates only when it missed one.
        let Some((source, target)) = stack_drop_ids(drop, &apps) else {
            return;
        };
        let member = |id: &str| {
            apps.iter()
                .find(|a| a.app_id.eq_ignore_ascii_case(id))
                .map(|a| StackMember {
                    app_id: a.app_id.clone(),
                    name: a.name.clone(),
                    launch_path: a.launch_path.clone(),
                })
        };
        let (Some(source), Some(target)) = (member(&source), member(&target)) else {
            return;
        };
        let mut stacks = s.app_stacks.clone();
        let Some(key) = stacks.apply_drop(&source, &target) else {
            return;
        };
        let device = bar.screen.device.clone();
        self.store.set_stacks(&stacks, Some((&device, &key)));
        let _ = self.store.save();
    }

    /// Explorer moved a taskbar window: start the entrance motion when its auto-hide reveal
    /// begins, and show or hide the edge handle once a slide ends.
    pub fn taskbar_moved(&mut self, bar: HWND) {
        let s = &self.store.settings;
        if s.hide_taskbar || !self.autohide.enabled() {
            self.autohide.hide_pills();
            return;
        }
        let (mode, duration) = (s.entrance_animation, s.entrance_ms);
        let edge = s.edge_handle && !self.presentation;
        if mode != 0 && self.autohide.reveal_started(bar) && !self.tap.is_null() {
            post(
                self.tap,
                proto::MSG_ENTRANCE,
                bar as usize,
                ((duration << 8) | mode) as isize,
            );
        }
        if edge {
            let accent = self.store.theme_match().map_or(0x8BB8E8, |t| t.accent);
            self.autohide
                .update_pills(true, &win::taskbars(), accent, s.edge_handle_style);
        }
    }

    /// Pointer timer tick while a fullscreen-looking window is in front.
    pub fn poll_fullscreen(&mut self) {
        self.autohide
            .poll_fullscreen(self.store.settings.hide_taskbar);
    }

    /// MonitorAccent.Resolve: accent state and ABGR tint for one display.
    #[allow(clippy::too_many_arguments)]
    fn resolve(
        &mut self,
        screen: &Screen,
        v: Visual,
        active_here: bool,
        maximized: bool,
        app_tint: Option<u32>,
        clarity: &mut bool,
    ) -> (u32, u32) {
        let style = if v.context_style && maximized && active_here {
            v.maximized_style
        } else {
            v.style
        }
        .min(5);
        let mut color = if style == 5 {
            *clarity = true;
            self.colors.clarity_tint(screen)
        } else if v.wallpaper_accent {
            self.colors.wallpaper_tint(screen, v.color)
        } else if let (true, true, Some(tint)) = (v.app_accent, active_here, app_tint) {
            (v.color & 0xFF00_0000) | tint
        } else if v.auto_contrast {
            self.colors.system_tint(v.color)
        } else {
            v.color
        };
        let state = ACCENT_FOR_STYLE[style as usize];
        if state == 4 {
            color = ensure_acrylic_color(color);
        }
        (state, if style == 1 { 0 } else { proto::to_abgr(color) })
    }

    #[allow(clippy::too_many_arguments)]
    fn apply_accents(
        &mut self,
        s: &Settings,
        bars: &[Taskbar],
        fg: Option<&Screen>,
        maximized: bool,
        app_tint: Option<u32>,
        native_brush: bool,
        clarity: &mut bool,
        islands: bool,
    ) {
        for bar in bars {
            let v = visual(s, s.layout_for(&bar.screen.device), self.native_ready);
            let (state, abgr) = if islands {
                (0, 0)
            } else {
                self.resolve(
                    &bar.screen,
                    v,
                    same_screen(fg, &bar.screen),
                    maximized,
                    app_tint,
                    clarity,
                )
            };
            // The XAML fill owns tint and opacity. Keep the window transparent beneath it,
            // otherwise its backdrop turns solid before the brush samples it.
            let (state, abgr) = if islands || native_brush && (2..=4).contains(&state) {
                (2, 0)
            } else {
                (state as i32, abgr)
            };
            if self.applied.get(&(bar.handle as isize)) == Some(&(state, abgr)) {
                continue;
            }
            if win::set_accent(bar.handle, state, abgr)
                || (state == 4 && win::set_accent(bar.handle, 2, abgr))
            {
                self.applied.insert(bar.handle as isize, (state, abgr));
            }
        }
        self.applied
            .retain(|handle, _| bars.iter().any(|b| b.handle as isize == *handle));
    }

    /// SendMonitorLayouts: one WBM6 entry per taskbar. Returns true when the helper has it.
    #[allow(clippy::too_many_arguments)]
    fn send_snapshot(
        &mut self,
        s: &Settings,
        bars: &[Taskbar],
        alt: bool,
        pointer: (i32, i32),
        fg: Option<&Screen>,
        maximized: bool,
        app_tint: Option<u32>,
        clarity: &mut bool,
        islands: bool,
    ) -> bool {
        if bars.is_empty() || bars.len() > proto::MAX_ENTRIES {
            return false;
        }
        let mut entries = Vec::with_capacity(bars.len());
        for bar in bars {
            let layout = s.layout_for(&bar.screen.device);
            let v = visual(s, layout, true);
            let active = same_screen(fg, &bar.screen);
            let style = if v.context_style && maximized && active {
                v.maximized_style
            } else {
                v.style
            };
            let (accent_state, accent_color) = if islands {
                (0, 0)
            } else {
                self.resolve(&bar.screen, v, active, maximized, app_tint, clarity)
            };
            let modes = layout
                .filter(|l| l.native_visibility)
                .and_then(|l| l.right_modes)
                .unwrap_or(s.right_modes);
            let pointer_revealed =
                settings::has_mouse_peek(&modes) && near_right_area(bar.bounds, pointer);
            let tray_mask = if self.quiet() {
                31
            } else {
                settings::hidden_mask(&modes, alt || self.right_revealed, pointer_revealed)
            };
            let (hide_pinned, keep_pinned) = match layout.filter(|l| l.native_pinned) {
                Some(l) => (l.hide_pinned_until_alt && !alt, l.keep_pinned),
                None => (
                    s.hide_pinned_until_alt && !self.pinned_revealed,
                    s.keep_pinned,
                ),
            };
            let stacks = s.app_stacks.for_layout(layout);
            let (stack_ranges, identity_mask) = (stacks.pack_ranges(), stacks.identity_mask());
            // Alt, pointer and collapse matter only to bars with folders; elsewhere they would
            // make the helper re-apply every button whenever the pointer crosses the bar.
            let stacks_here = stack_ranges != 0 || identity_mask != 0;
            let on_bar = bar.bounds.contains(pointer.0, pointer.1);
            let flag = |on: bool, bit: u32| if on { bit } else { 0 };
            entries.push(proto::MonitorEntry {
                taskbar: bar.handle as u64,
                stack_ranges,
                identity_mask,
                tray_mask,
                flags: flag(style > 0 || islands, proto::FLAG_BACKGROUND)
                    | flag(hide_pinned && !stacks_here, proto::FLAG_PINNED)
                    | flag(stacks_here && alt, proto::FLAG_REVEAL_STACKS)
                    | flag(stacks_here && on_bar, proto::FLAG_POINTER)
                    | flag(
                        stacks_here && self.stack_collapse,
                        proto::FLAG_COLLAPSE_STACKS,
                    ),
                keep_pinned,
                accent_state,
                accent_color,
            });
        }
        let Some(payload) = proto::encode(&entries) else {
            return false;
        };
        if self.sent.snapshot.as_ref() == Some(&payload) {
            return true;
        }
        let sent = send_copy_data(self.tap, proto::WBM6, &payload);
        self.sent.snapshot = sent.then_some(payload);
        sent
    }

    /// Loads TaskbarTap.dll into Explorer on a worker thread; it posts `WM_INJECTED` when done.
    fn inject(&mut self, shell: HWND) {
        let now = Instant::now();
        if self.inject_resume_at.is_some()
            || now < self.next_inject
            || self.injecting.swap(true, Ordering::AcqRel)
        {
            return;
        }
        // Explorer may still be starting: retry every second just after sign-in or a restart, later every 5 s.
        self.next_inject =
            now + Duration::from_secs(if now < self.fast_inject_until { 1 } else { 5 });
        let dll = win::exe_dir().join("TaskbarTap.dll");
        let pid = win::window_process(win::find_window("Shell_TrayWnd"));
        // Injected fine but no window: an old DLL from the same path is loaded. Re-injecting would stack it up.
        if pid == 0 || pid == self.injected_pid.load(Ordering::Acquire) || !dll.is_file() {
            self.injecting.store(false, Ordering::Release);
            return;
        }
        self.last_inject = Some(now);
        let (injecting, injected) = (self.injecting.clone(), self.injected_pid.clone());
        let shell = shell as usize;
        std::thread::spawn(move || {
            if inject_into(pid, &dll) {
                injected.store(pid, Ordering::Release);
            }
            injecting.store(false, Ordering::Release);
            let _ = unsafe { PostMessageW(shell as HWND, WM_INJECTED, 0, 0) };
        });
    }

    /// The older C++ helper needs pinned hiding re-sent now and then (Program.cs Taskbar.Tap).
    pub fn resend_pinned(&mut self) {
        self.sent.pinned = None;
    }

    /// Puts Explorer's own look back: clears snapshot, accents, helper state and shows the taskbar.
    pub fn restore(&mut self) {
        self.stack_icon_generation.fetch_add(1, Ordering::AcqRel);
        self.hider.release();
        let (tap, _) = tap_window();
        if !tap.is_null() {
            let _ = proto::encode(&[]).map(|empty| send_copy_data(tap, proto::WBM6, &empty));
            let _ = proto::encode_stacks(&Default::default())
                .map(|empty| send_copy_data(tap, proto::WBS1, &empty));
            post(tap, proto::MSG_STACKS, 0, 0);
            post(tap, proto::MSG_BACKGROUND, 0, 0);
            post(tap, proto::MSG_DOCK_SHAPE, 0, 0);
            post(tap, proto::MSG_SEARCH, 0, 0);
            post(tap, proto::MSG_START_LOGO, 0, 0);
            post(tap, proto::MSG_TRAY, 0, 0);
            post(tap, proto::MSG_PINNED, 0, 0);
            // Otherwise Explorer keeps magnifying icons after winBar exits.
            post(tap, proto::MSG_HOVER_MOTION, 0, 0);
            post(tap, proto::MSG_WHEEL, 0, 0);
            post(tap, proto::MSG_HOVER_RECEIVER, 0, 0);
        }
        self.autohide.release();
        self.clock.hide_all();
        self.capsule.hide();
        self.alt_shelf.hide();
        self.popup = None;
        self.preview = None;
        self.workspace_stop.store(true, Ordering::Release);
        self.media.enable(false, core::ptr::null_mut());
        for &handle in self.applied.keys() {
            win::set_accent(handle as HWND, 0, 0);
        }
        self.applied.clear();
        for bar in win::taskbar_windows() {
            let _ = unsafe { ShowWindow(bar, 5) }; // SW_SHOW
        }
    }
}

/// `AutoCompact`: estimates how full the widest horizontal bar is, with 8 % hysteresis.
fn stack_collapse(s: &Settings, bars: &[Taskbar], collapsed: bool) -> bool {
    let stacks = &s.app_stacks;
    if !stacks.auto_compact {
        return true;
    }
    let width = bars
        .iter()
        .map(|b| b.bounds)
        .filter(|r| r.width() > r.height() * 3)
        .map(|r| r.width())
        .max()
        .unwrap_or(0);
    let pins = stacks
        .groups
        .iter()
        .filter(|g| g.enabled && g.members.is_empty())
        .map(|g| g.start + g.count - 1)
        .max()
        .unwrap_or(0);
    let estimated = pins * 44 + crate::cycle::app_windows().len() as i64 * 44 + 270;
    let percent = if width > 0 {
        estimated * 100 / i64::from(width)
    } else {
        0
    };
    let threshold = stacks.compact_at.clamp(45, 95);
    if percent >= threshold {
        true
    } else if percent <= threshold - 8 {
        false
    } else {
        collapsed
    }
}

/// Resolve the two taskbar AppIds after Explorer may have reordered its buttons. A captured
/// helper AppId is authoritative when the app is still present in the taskbar snapshot.
fn stack_drop_ids(
    drop: &proto::Drop,
    apps: &[crate::cycle::TaskbarApp],
) -> Option<(String, String)> {
    let captured_source = String::from_utf16_lossy(&drop.source);
    let captured_target = String::from_utf16_lossy(&drop.target);
    let known = |id: &str| apps.iter().find(|app| app.app_id.eq_ignore_ascii_case(id));
    let unique_at = |(x, y): (i32, i32), exclude: Option<&str>| {
        let mut matches = apps.iter().filter(|app| {
            app.bounds.contains(x, y)
                && !exclude.is_some_and(|id| app.app_id.eq_ignore_ascii_case(id))
        });
        match (matches.next(), matches.next()) {
            (Some(app), None) => Some(app.app_id.clone()),
            _ => None,
        }
    };
    // A nonempty ID that vanished from UI Automation must never be replaced with a different
    // app now occupying the same rectangle. Only an absent hint gets a geometric fallback.
    let source = if captured_source.is_empty() {
        drop.start.and_then(|point| unique_at(point, None))
    } else {
        known(&captured_source).map(|app| app.app_id.clone())
    }?;
    let target = if captured_target.is_empty() {
        unique_at(drop.point, Some(&source))
    } else {
        known(&captured_target)
            .filter(|app| !app.app_id.eq_ignore_ascii_case(&source))
            .map(|app| app.app_id.clone())
    }?;
    Some((source, target))
}

/// A folder tile keeps mouse capture while it is dragged out. Windows auto-hide may therefore
/// leave the taskbar almost entirely offscreen until after the release. Accept a narrow edge
/// strip only on that taskbar's own display and only when its window is near that edge.
fn folder_extract_drop_zone(bar: Rect, screen: Rect, point: (i32, i32)) -> bool {
    let (x, y) = point;
    if !screen.contains(x, y) || bar.width() <= 0 || bar.height() <= 0 {
        return false;
    }
    if let Some(visible) = clock::visible_bar(bar, screen) {
        return visible.contains(x, y);
    }
    let overlap = bar.intersect(&screen);
    if bar.width() >= bar.height() {
        if x < overlap.left || x >= overlap.right {
            return false;
        }
        let depth = bar.height().clamp(24, 72);
        let near_top = bar.bottom >= screen.top - depth && bar.bottom <= screen.top + depth;
        let near_bottom = bar.top >= screen.bottom - depth && bar.top <= screen.bottom + depth;
        (near_top && y < screen.top + depth) || (near_bottom && y >= screen.bottom - depth)
    } else {
        if y < overlap.top || y >= overlap.bottom {
            return false;
        }
        let depth = bar.width().clamp(24, 72);
        let near_left = bar.right >= screen.left - depth && bar.right <= screen.left + depth;
        let near_right = bar.left >= screen.right - depth && bar.left <= screen.right + depth;
        (near_left && x < screen.left + depth) || (near_right && x >= screen.right - depth)
    }
}

/// A helper click comes from the actual folder tile. Keep hover strict, but allow a clicked tile
/// to open when Explorer has left its auto-hide HWND just outside the display. Hover animation
/// can also lift the tile a few pixels above the reported taskbar rectangle.
fn stack_pointer_bar(bar: Rect, screen: Rect, point: (i32, i32), clicked: bool) -> Option<Rect> {
    if let Some(visible) = clock::visible_bar(bar, screen) {
        if visible.contains(point.0, point.1) {
            return Some(visible);
        }
        if clicked {
            let hit = Rect {
                left: visible.left,
                top: visible.top.saturating_sub(12).max(screen.top),
                right: visible.right,
                bottom: visible.bottom.saturating_add(12).min(screen.bottom),
            };
            if hit.contains(point.0, point.1) {
                return Some(visible);
            }
        }
        return None;
    }
    if !clicked || !stack_clicked_edge_with_lift(bar, screen, point) {
        return None;
    }
    if bar.width() >= bar.height() {
        let depth = bar.height().clamp(24, 72);
        let (top, bottom) = if bar.top >= screen.bottom - depth {
            (screen.bottom - depth, screen.bottom)
        } else {
            (screen.top, screen.top + depth)
        };
        Some(Rect {
            left: bar.left.max(screen.left),
            top,
            right: bar.right.min(screen.right),
            bottom,
        })
    } else {
        let depth = bar.width().clamp(24, 72);
        let (left, right) = if bar.left >= screen.right - depth {
            (screen.right - depth, screen.right)
        } else {
            (screen.left, screen.left + depth)
        };
        Some(Rect {
            left,
            top: bar.top.max(screen.top),
            right,
            bottom: bar.bottom.min(screen.bottom),
        })
    }
}

/// A real folder click may land just above a parked auto-hide bar when the icon grows on hover.
/// Extraction keeps its stricter edge zone; only this click path gets twelve extra pixels.
fn stack_clicked_edge_with_lift(bar: Rect, screen: Rect, point: (i32, i32)) -> bool {
    if !screen.contains(point.0, point.1) {
        return false;
    }
    if folder_extract_drop_zone(bar, screen, point) {
        return true;
    }
    let lifted = if bar.width() >= bar.height() {
        let depth = bar.height().clamp(24, 72);
        if bar.top >= screen.bottom - depth {
            (point.0, point.1.saturating_add(12).min(screen.bottom - 1))
        } else {
            (point.0, point.1.saturating_sub(12).max(screen.top))
        }
    } else {
        let depth = bar.width().clamp(24, 72);
        if bar.left >= screen.right - depth {
            (point.0.saturating_add(12).min(screen.right - 1), point.1)
        } else {
            (point.0.saturating_sub(12).max(screen.left), point.1)
        }
    };
    folder_extract_drop_zone(bar, screen, lifted)
}

fn empty_folder_text(s: &Settings) -> &'static str {
    crate::t(
        crate::language(&s.language),
        "No selected apps are running yet.",
        "Noch keine ausgewählte App läuft.",
        "No kei usgwählti App lauft.",
    )
}

fn post(window: HWND, message: u32, w: usize, l: isize) {
    let _ = unsafe { PostMessageW(window, message, w, l) };
}

/// A bounded one-time mode transition; unlike a posted message it is ordered before the
/// synchronous monitor snapshot that may hide Explorer's original background.
fn send_control(window: HWND, message: u32, value: usize) -> bool {
    let mut result = 0usize;
    let ok = unsafe { SendMessageTimeoutW(window, message, value, 0, 0x0003, 250, &mut result) }; // SMTO_BLOCK | SMTO_ABORTIFHUNG
    ok != 0 && result != 0
}

fn send_copy_data(window: HWND, kind: usize, payload: &[u8]) -> bool {
    #[repr(C)]
    struct CopyData {
        data: usize,
        size: u32,
        pointer: *const u8,
    }
    let copy = CopyData {
        data: kind,
        size: payload.len() as u32,
        pointer: payload.as_ptr(),
    };
    let mut result = 0usize;
    let ok = unsafe {
        SendMessageTimeoutW(
            window,
            0x004A,
            0,
            &copy as *const CopyData as LPARAM,
            0x0003,
            500,
            &mut result,
        ) // SMTO_BLOCK | SMTO_ABORTIFHUNG
    };
    ok != 0 && result != 0
}

/// Explorer accepts only its own endpoint names (VisualDiagConnection1, 2, ...) and rejects
/// others with ERROR_NOT_FOUND; names are reusable, so scan from 1.
fn inject_into(pid: u32, dll: &std::path::Path) -> bool {
    type Initialize = unsafe extern "system" fn(
        PCWSTR,
        u32,
        PCWSTR,
        PCWSTR,
        windows_core::GUID,
        PCWSTR,
    ) -> windows_core::HRESULT;
    let library = win::wide("Windows.UI.Xaml.dll");
    let module = unsafe { LoadLibraryW(PCWSTR(library.as_ptr())) };
    if module.is_null() {
        return false;
    }
    let Some(address) = (unsafe {
        GetProcAddress(
            module,
            PCSTR(c"InitializeXamlDiagnosticsEx".as_ptr().cast()),
        )
    }) else {
        return false;
    };
    let initialize: Initialize = unsafe { core::mem::transmute(address) };
    let dll = win::wide(&dll.to_string_lossy());
    let clsid = windows_core::GUID::from_u128(proto::TAP_CLSID);
    for i in 1..=100 {
        let endpoint = win::wide(&format!("VisualDiagConnection{i}"));
        let hr = unsafe {
            initialize(
                PCWSTR(endpoint.as_ptr()),
                pid,
                PCWSTR::null(),
                PCWSTR(dll.as_ptr()),
                clsid,
                PCWSTR::null(),
            )
        };
        if hr.is_ok() {
            return true;
        }
        if hr.0 != 0x80070490_u32 as i32 {
            return false;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explorer_restart_guard_counts_only_a_recent_loaded_helper_in_a_new_process() {
        let now = Instant::now();
        let recent = Some(now - Duration::from_secs(10));
        assert!(recent_injected_explorer_exit(10, 11, 10, recent, now));
        assert!(!recent_injected_explorer_exit(10, 10, 10, recent, now));
        assert!(!recent_injected_explorer_exit(10, 11, 0, recent, now));
        assert!(!recent_injected_explorer_exit(10, 11, 9, recent, now));
        assert!(!recent_injected_explorer_exit(
            10,
            11,
            10,
            Some(now - Duration::from_secs(61)),
            now,
        ));
    }

    #[test]
    fn injection_safety_pause_ends_only_after_its_deadline() {
        let now = Instant::now();
        let resume_at = now + Duration::from_secs(300);
        assert!(!cooldown_elapsed(Some(resume_at), now));
        assert!(!cooldown_elapsed(
            Some(resume_at),
            resume_at - Duration::from_millis(1)
        ));
        assert!(cooldown_elapsed(Some(resume_at), resume_at));
        assert!(!cooldown_elapsed(None, resume_at));
    }

    #[test]
    fn stack_drop_keeps_captured_ids_after_explorer_reorders_buttons() {
        let app = |id: &str, left: i32| crate::cycle::TaskbarApp {
            app_id: id.into(),
            name: id.into(),
            launch_path: None,
            bounds: Rect {
                left,
                top: 100,
                right: left + 48,
                bottom: 148,
            },
        };
        // A started at x=0, but Explorer moved B into that slot before the drop arrived.
        let apps = [app("B", 0), app("A", 48)];
        let drop = proto::Drop {
            taskbar: 1,
            start: Some((24, 124)),
            point: (72, 124),
            source: "A".encode_utf16().collect(),
            target: "B".encode_utf16().collect(),
        };
        assert_eq!(stack_drop_ids(&drop, &apps), Some(("A".into(), "B".into())));

        let missed_target = proto::Drop {
            target: Vec::new(),
            point: (24, 124),
            ..drop
        };
        assert_eq!(
            stack_drop_ids(&missed_target, &apps),
            Some(("A".into(), "B".into()))
        );

        let vanished_source = proto::Drop {
            source: "gone".encode_utf16().collect(),
            ..missed_target
        };
        assert_eq!(stack_drop_ids(&vanished_source, &apps), None);
    }

    #[test]
    fn folder_extract_accepts_only_the_own_taskbar_edge() {
        let screen = Rect {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1080,
        };
        let hidden_bottom = Rect {
            left: 0,
            top: 1079,
            right: 1920,
            bottom: 1127,
        };
        assert!(folder_extract_drop_zone(hidden_bottom, screen, (960, 1079)));
        assert!(!folder_extract_drop_zone(
            hidden_bottom,
            screen,
            (960, 1010)
        ));
        assert!(!folder_extract_drop_zone(
            hidden_bottom,
            screen,
            (2010, 1079)
        ));
        assert!(!folder_extract_drop_zone(
            hidden_bottom,
            screen,
            (960, 1080)
        ));

        let hidden_top = Rect {
            left: 0,
            top: -47,
            right: 1920,
            bottom: 1,
        };
        assert!(folder_extract_drop_zone(hidden_top, screen, (960, 0)));
        assert!(!folder_extract_drop_zone(hidden_top, screen, (960, 1079)));

        let hidden_left = Rect {
            left: -47,
            top: 0,
            right: 1,
            bottom: 1080,
        };
        assert!(folder_extract_drop_zone(hidden_left, screen, (0, 540)));
        assert!(!folder_extract_drop_zone(hidden_left, screen, (1919, 540)));

        let visible_bottom = Rect {
            left: 0,
            top: 1032,
            right: 1920,
            bottom: 1080,
        };
        assert!(folder_extract_drop_zone(
            visible_bottom,
            screen,
            (960, 1040)
        ));
        assert!(!folder_extract_drop_zone(
            visible_bottom,
            screen,
            (960, 1020)
        ));
    }

    #[test]
    fn folder_click_reaches_a_visible_tile_when_explorer_parks_its_bar_offscreen() {
        let screen = Rect {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1080,
        };
        let hidden = Rect {
            left: 0,
            top: 1079,
            right: 1920,
            bottom: 1127,
        };
        assert_eq!(stack_pointer_bar(hidden, screen, (960, 1079), false), None);
        assert_eq!(
            stack_pointer_bar(hidden, screen, (960, 1079), true),
            Some(Rect {
                left: 0,
                top: 1032,
                right: 1920,
                bottom: 1080,
            })
        );
        assert_eq!(stack_pointer_bar(hidden, screen, (960, 1026), false), None);
        assert!(stack_pointer_bar(hidden, screen, (960, 1026), true).is_some());
        assert_eq!(stack_pointer_bar(hidden, screen, (960, 1019), true), None);
        assert_eq!(stack_pointer_bar(hidden, screen, (960, 1000), true), None);
        assert_eq!(stack_pointer_bar(hidden, screen, (2000, 1079), true), None);

        let visible = Rect {
            left: 0,
            top: 1032,
            right: 1920,
            bottom: 1080,
        };
        assert_eq!(stack_pointer_bar(visible, screen, (960, 1026), false), None);
        assert_eq!(
            stack_pointer_bar(visible, screen, (960, 1026), true),
            Some(visible)
        );
    }

    #[test]
    fn acrylic_never_gets_zero_alpha() {
        assert_eq!(ensure_acrylic_color(0x0000_0000), 0x012A_405A);
        assert_eq!(ensure_acrylic_color(0x0012_3456), 0x0112_3456);
        assert_eq!(ensure_acrylic_color(0x8012_3456), 0x8012_3456);
    }

    #[test]
    fn near_right_area_uses_the_tray_end() {
        let bar = Rect {
            left: 0,
            top: 1032,
            right: 1920,
            bottom: 1080,
        };
        assert!(near_right_area(bar, (1800, 1050)));
        assert!(!near_right_area(bar, (900, 1050)));
        assert!(!near_right_area(bar, (1800, 1000)));
    }
}
