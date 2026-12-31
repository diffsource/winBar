//! `%AppData%\TaskbarTweaker\settings.json`, shared with the C# build.
//!
//! The file stays a JSON document: the typed view below covers only the fields the Rust build
//! uses, and saving writes back the whole document with just the changed keys replaced. Fields
//! the Rust build does not know yet survive untouched. Defaults and clamps follow
//! `Settings.Parse` in Program.cs.

use serde_json::{Map, Value};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

const CONFIG_FORMAT: &str = "winbar-full-config";
const CONFIG_VERSION: u64 = 1;
const MAX_CONFIG_BYTES: u64 = 4 * 1024 * 1024;

/// Right-area modes, see RightAreaModes.cs.
pub const ALWAYS: u32 = 0;
pub const PEEK: u32 = 1;
pub const OFF: u32 = 2;
pub const ALT_ONLY: u32 = 3;
const RIGHT_BITS: [u32; 4] = [1, 2, 4, 8];

/// `ShortcutConfig` order: open settings, open folders, presentation, work profile, personal profile.
pub const SHORTCUT_NAMES: [&str; 5] = [
    "OpenSettings",
    "OpenFolders",
    "Presentation",
    "WorkProfile",
    "PersonalProfile",
];
const SHORTCUT_KEYS: [u32; 5] = [0x53, 0x4F, 0x50, 0x31, 0x32]; // S, O, P, 1, 2

/// `HotkeyChord`. Modifier bits: Ctrl 1, Alt 2, Shift 4.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Chord {
    pub modifiers: u32,
    pub key: u32,
}

const DEFAULT_SHORTCUTS: [Chord; 5] = {
    let mut chords = [Chord {
        modifiers: 3,
        key: 0,
    }; 5];
    let mut i = 0;
    while i < 5 {
        chords[i].key = SHORTCUT_KEYS[i];
        i += 1;
    }
    chords
};

/// Windows taskbar options a profile carries (`MainForm.Tweaks`): value name, key, default,
/// number of options (0 for on/off).
pub const TWEAKS: [(&str, &str, u32, u32); 13] = {
    const ADV: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced";
    [
        ("TaskbarAl", ADV, 1, 2),
        (
            "SearchboxTaskbarMode",
            r"Software\Microsoft\Windows\CurrentVersion\Search",
            1,
            4,
        ),
        ("TaskbarGlomLevel", ADV, 0, 3),
        ("ShowTaskViewButton", ADV, 1, 0),
        ("TaskbarDa", ADV, 1, 0),
        ("ShowCopilotButton", ADV, 1, 0),
        ("TaskbarMn", ADV, 1, 0),
        ("TaskbarBadges", ADV, 1, 0),
        ("TaskbarFlashing", ADV, 1, 0),
        ("ShowSecondsInSystemClock", ADV, 0, 0),
        ("TaskbarSd", ADV, 1, 0),
        ("MMTaskbarEnabled", ADV, 1, 0),
        (
            "TaskbarEndTask",
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\TaskbarDeveloperSettings",
            0,
            0,
        ),
    ]
};

/// What a profile changes outside settings.json: registry tweaks and Windows auto-hide.
#[derive(Debug, PartialEq)]
pub struct ProfileExtras {
    /// Value name and the clamped value to write, only for names in `TWEAKS`.
    pub tweaks: Vec<(&'static str, u32)>,
    pub auto_hide: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Theme {
    pub id: &'static str,
    pub name: &'static str,
    pub style: u32,
    pub color: u32,
    pub auto_contrast: bool,
    pub context_style: bool,
    pub maximized_style: u32,
    /// RGB used for small accents such as the edge handle (PreviewAccent).
    pub accent: u32,
    /// Preview surface and tint RGB, used by the app folder palette.
    pub preview_base: u32,
    pub preview_tint: u32,
}

/// Built-in themes, ThemeCatalog.cs.
pub const THEMES: [Theme; 6] = [
    Theme {
        id: "pearl",
        name: "Pearl",
        style: 3,
        color: 0xD6E4ECF5,
        auto_contrast: false,
        context_style: false,
        maximized_style: 2,
        accent: 0x3C6294,
        preview_base: 0xE6EEF8,
        preview_tint: 0xB1C8E1,
    },
    Theme {
        id: "glass",
        name: "Glass",
        style: 4,
        color: 0xA02A405A,
        auto_contrast: false,
        context_style: true,
        maximized_style: 2,
        accent: 0x9AC6F6,
        preview_base: 0x27384E,
        preview_tint: 0x86A5C5,
    },
    Theme {
        id: "glacier",
        name: "Glacier",
        style: 3,
        color: 0xB05D7895,
        auto_contrast: false,
        context_style: true,
        maximized_style: 2,
        accent: 0xD9EBFA,
        preview_base: 0x465B74,
        preview_tint: 0xA9C0D7,
    },
    Theme {
        id: "ink",
        name: "Ink",
        style: 2,
        color: 0xE8172435,
        auto_contrast: false,
        context_style: false,
        maximized_style: 2,
        accent: 0xB0CCEF,
        preview_base: 0x1A2331,
        preview_tint: 0x37485F,
    },
    Theme {
        id: "adaptive",
        name: "Adaptive",
        style: 3,
        color: 0xA02A405A,
        auto_contrast: true,
        context_style: true,
        maximized_style: 2,
        accent: 0xB7D6FF,
        preview_base: 0x2A3A53,
        preview_tint: 0x5B7CA9,
    },
    Theme {
        id: "clarity",
        name: "Clarity",
        style: 5,
        color: 0x241C3047,
        auto_contrast: false,
        context_style: false,
        maximized_style: 2,
        accent: 0xCFE5FC,
        preview_base: 0xDCE7F3,
        preview_tint: 0x263D56,
    },
];

pub fn find_theme(id: &str) -> Option<&'static Theme> {
    THEMES.iter().find(|t| t.id.eq_ignore_ascii_case(id))
}

/// A shareable design (ThemePackage.cs): visual values only, never paths or profiles.
#[derive(Clone, Debug, PartialEq)]
pub struct ThemePackage {
    pub name: String,
    pub description: String,
    pub style: u32,
    pub color: u32,
    pub auto_contrast: bool,
    pub context_style: bool,
    pub maximized_style: u32,
    /// Optional dock silhouette. Version 1 designs always use the standard shape.
    pub dock_shape: u32,
}

impl ThemePackage {
    /// Version 1 remains compatible with C# designs; Version 2 adds the dock silhouette.
    pub fn import(json: &str) -> Option<Self> {
        if json.len() > 16 * 1024 {
            return None;
        }
        let Ok(Value::Object(p)) = serde_json::from_str(json.trim_start_matches('\u{FEFF}')) else {
            return None;
        };
        const FIELDS: [&str; 8] = [
            "Version",
            "Name",
            "Description",
            "Style",
            "Color",
            "AutoContrast",
            "ContextStyle",
            "MaximizedStyle",
        ];
        let version = p.get("Version").and_then(Value::as_u64)?;
        let v2 = version == 2;
        if !matches!(version, 1 | 2)
            || p.len() != FIELDS.len() + (if v2 { 1 } else { 0 })
            || !FIELDS.iter().all(|f| p.contains_key(*f))
            || (v2 && !p.contains_key("DockShape"))
        {
            return None;
        }
        let number = |key: &str| p.get(key).and_then(Value::as_i64);
        let boolean = |key: &str| p.get(key).and_then(Value::as_bool);
        let line = |key: &str, max: usize| {
            let text = p.get(key)?.as_str()?.trim();
            let length = text.chars().count();
            ((1..=max).contains(&length) && !text.chars().any(char::is_control))
                .then(|| text.to_string())
        };
        let style = number("Style").filter(|s| (0..=5).contains(s))?;
        let maximized = number("MaximizedStyle").filter(|s| (0..=5).contains(s))?;
        let color = number("Color").and_then(|c| i32::try_from(c).ok())?;
        let dock_shape = if v2 {
            number("DockShape").filter(|shape| (0..=1).contains(shape))? as u32
        } else {
            0
        };
        Some(Self {
            name: line("Name", 32)?,
            description: line("Description", 80)?,
            style: style as u32,
            color: color as u32,
            auto_contrast: boolean("AutoContrast")?,
            context_style: boolean("ContextStyle")?,
            maximized_style: maximized as u32,
            dock_shape,
        })
    }

    pub fn export(&self) -> String {
        let value = serde_json::json!({
            "Version": if self.dock_shape == 0 { 1 } else { 2 },
            "Name": self.name,
            "Description": self.description,
            "Style": self.style,
            "Color": self.color as i32,
            "AutoContrast": self.auto_contrast,
            "ContextStyle": self.context_style,
            "MaximizedStyle": self.maximized_style,
        });
        let mut value = value;
        if self.dock_shape != 0 {
            value["DockShape"] = self.dock_shape.into();
        }
        serde_json::to_string_pretty(&value).unwrap_or_default()
    }

    /// Version 1 keeps the C# id; Version 2 includes the shape to avoid a palette collision.
    pub fn id(&self) -> String {
        let bool_text = |b: bool| if b { "True" } else { "False" };
        let mut canonical = format!(
            "{}\n{}\n{}\n{}\n{}\n{}\n{}",
            self.name,
            self.description,
            self.style,
            self.color as i32,
            bool_text(self.auto_contrast),
            bool_text(self.context_style),
            self.maximized_style
        );
        if self.dock_shape != 0 {
            canonical.push('\n');
            canonical.push_str(&self.dock_shape.to_string());
        }
        let mut input = canonical.into_bytes();
        let mut hash = [0u8; 32];
        // BCRYPT_SHA256_ALG_HANDLE is the pseudo handle 0x41.
        let status = unsafe {
            crate::bindings::BCryptHash(
                0x41 as crate::bindings::BCRYPT_ALG_HANDLE,
                core::ptr::null_mut(),
                0,
                input.as_mut_ptr(),
                input.len() as u32,
                hash.as_mut_ptr(),
                32,
            )
        };
        if status.0 != 0 {
            return String::new();
        }
        let hex: String = hash.iter().map(|b| format!("{b:02x}")).collect();
        format!("shared-{}", &hex[..12])
    }

    /// Same look as the current settings (`ThemeCatalog.Match` compares these fields).
    pub fn matches(&self, s: &Settings) -> bool {
        self.style == s.style
            && self.color == s.color
            && self.auto_contrast == s.auto_contrast
            && self.context_style == s.context_style
            && self.maximized_style == s.maximized_style
            && self.dock_shape == s.dock_shape
            && !s.app_accent
            && !s.wallpaper_accent
    }
}

/// Per-display override, MonitorLayout.cs. Only `Version == 1` layouts apply.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MonitorLayout {
    pub device_name: String,
    pub appearance: bool,
    pub style: u32,
    pub color: u32,
    pub auto_contrast: bool,
    pub app_accent: bool,
    pub context_style: bool,
    pub maximized_style: u32,
    pub native_visibility: bool,
    pub right_modes: Option<[u32; 4]>,
    pub native_pinned: bool,
    pub hide_pinned_until_alt: bool,
    pub keep_pinned: u32,
    pub native_stacks: bool,
    /// Own styled clock for this display instead of the global one.
    pub clock_enabled: bool,
    pub clock_layout: u32,
    pub secondary_time_zone: Option<String>,
    /// Group ids (`guid_key`) shown on this display when `native_stacks` is on.
    pub visible_stacks: Vec<String>,
}

/// `StackAppMember`.
#[derive(Clone, Debug, PartialEq)]
pub struct StackMember {
    pub app_id: String,
    pub name: String,
    pub launch_path: Option<String>,
}

/// `AppStackGroup`. Groups with `members` are identity folders; without, legacy positional ranges.
#[derive(Clone, Debug, PartialEq)]
pub struct StackGroup {
    /// As stored, usually the `Guid` "D" format. Empty when missing; a save assigns one.
    pub id: String,
    pub enabled: bool,
    pub name: String,
    /// Opaque RGB; `None` follows the theme.
    pub folder_color: Option<u32>,
    /// 0 all favorites, 1 running only, 2 running first.
    pub content_mode: u32,
    /// 0 most recent window, 1 window overview.
    pub app_click_mode: u32,
    /// 0 dot, 1 pill, 2 halo, 3 none.
    pub running_mark: u32,
    pub open_on_click: bool,
    /// 0 off, 1-12 for Ctrl+Alt+F1-F12.
    pub shortcut_key: u32,
    pub last_used: Option<String>,
    pub start: i64,
    pub count: i64,
    pub launch_paths: Vec<String>,
    pub members: Vec<StackMember>,
}

impl StackGroup {
    fn new(name: String, members: Vec<StackMember>) -> Self {
        Self {
            id: new_guid(),
            enabled: true,
            name,
            folder_color: None,
            content_mode: 2,
            app_click_mode: 0,
            running_mark: 0,
            // A folder created by dropping one app on another opens deliberately on click.
            open_on_click: true,
            shortcut_key: 0,
            last_used: None,
            start: 1,
            count: 2,
            launch_paths: Vec::new(),
            members,
        }
    }

    /// The id as `MonitorLayout.VisibleStackIds` stores it ("N" format).
    pub fn key(&self) -> String {
        guid_key(&self.id)
    }

    fn has(&self, app_id: &str) -> bool {
        self.members
            .iter()
            .any(|m| m.app_id.eq_ignore_ascii_case(app_id))
    }
}

/// `AppStackConfig`, normalized like `Normalize()`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AppStacks {
    pub enabled: bool,
    pub auto_compact: bool,
    pub compact_at: i64,
    pub groups: Vec<StackGroup>,
}

impl AppStacks {
    fn parse(value: Option<&Value>) -> Self {
        let Some(map) = value.and_then(Value::as_object) else {
            return Self {
                compact_at: 75,
                ..Self::default()
            };
        };
        let groups = map
            .get("Groups")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_object)
            .map(|g| {
                let member = |m: &Map<String, Value>| StackMember {
                    app_id: text(m, "AppId", ""),
                    name: text(m, "Name", ""),
                    launch_path: m
                        .get("LaunchPath")
                        .and_then(Value::as_str)
                        .filter(|p| is_safe_launch_path(p))
                        .map(str::to_string),
                };
                StackGroup {
                    id: text(g, "Id", ""),
                    enabled: g.get("Enabled").and_then(Value::as_bool).unwrap_or(true),
                    name: match g.get("Name") {
                        None => "Stack".to_string(),
                        Some(v) => v.as_str().unwrap_or("").to_string(),
                    },
                    folder_color: int(g, "FolderColor").map(|c| c as u32 & 0xFF_FFFF),
                    content_mode: clamp(g, "ContentMode", 0, 0, 2),
                    app_click_mode: int(g, "AppClickMode").unwrap_or(0).clamp(0, 1) as u32,
                    running_mark: int(g, "RunningMarkStyle")
                        .filter(|m| (0..=3).contains(m))
                        .unwrap_or(0) as u32,
                    open_on_click: flag(g, "OpenOnClick"),
                    shortcut_key: int(g, "ShortcutFunctionKey")
                        .filter(|k| (0..=12).contains(k))
                        .unwrap_or(0) as u32,
                    last_used: g
                        .get("LastUsedAppId")
                        .and_then(Value::as_str)
                        .map(str::to_string),
                    start: int(g, "Start").unwrap_or(1),
                    count: int(g, "Count").unwrap_or(2),
                    launch_paths: g
                        .get("LaunchPaths")
                        .and_then(Value::as_array)
                        .into_iter()
                        .flatten()
                        .filter_map(Value::as_str)
                        .filter(|p| is_safe_launch_path(p))
                        .map(str::to_string)
                        .collect(),
                    members: g
                        .get("Members")
                        .and_then(Value::as_array)
                        .into_iter()
                        .flatten()
                        .filter_map(Value::as_object)
                        .map(member)
                        .filter(|m| !m.app_id.trim().is_empty())
                        .collect(),
                }
            })
            .collect();
        Self {
            enabled: flag(map, "Enabled"),
            auto_compact: flag(map, "AutoCompact"),
            compact_at: int(map, "CompactAtPercent").unwrap_or(75),
            groups,
        }
    }

    fn to_value(&self) -> Value {
        let groups: Vec<Value> = self
            .groups
            .iter()
            .map(|g| {
                let members: Vec<Value> = g
                    .members
                    .iter()
                    .map(|m| {
                        serde_json::json!({
                            "AppId": m.app_id, "Name": m.name, "LaunchPath": m.launch_path,
                        })
                    })
                    .collect();
                serde_json::json!({
                    "Id": if g.id.is_empty() { new_guid() } else { g.id.clone() },
                    "Enabled": g.enabled,
                    "Name": g.name,
                    "FolderColor": g.folder_color.map(|c| (c | 0xFF00_0000) as i32),
                    "ContentMode": g.content_mode,
                    "AppClickMode": g.app_click_mode,
                    "RunningMarkStyle": g.running_mark,
                    "OpenOnClick": g.open_on_click,
                    "ShortcutFunctionKey": g.shortcut_key,
                    "LastUsedAppId": g.last_used,
                    "Start": g.start,
                    "Count": g.count,
                    "LaunchPaths": g.launch_paths,
                    "Members": members,
                })
            })
            .collect();
        serde_json::json!({
            "Enabled": self.enabled,
            "AutoCompact": self.auto_compact,
            "CompactAtPercent": self.compact_at,
            "Groups": groups,
        })
    }

    /// The groups this display shows: a layout with `native_stacks` picks its own visible set.
    pub fn for_layout(&self, layout: Option<&MonitorLayout>) -> std::borrow::Cow<'_, Self> {
        match layout {
            Some(l) if l.native_stacks => {
                let mut stacks = self.clone();
                stacks.enabled = true;
                for g in &mut stacks.groups {
                    g.enabled = l.visible_stacks.contains(&g.key());
                }
                std::borrow::Cow::Owned(stacks)
            }
            _ => std::borrow::Cow::Borrowed(self),
        }
    }

    /// One bit per slot with an enabled identity folder.
    pub fn identity_mask(&self) -> u32 {
        if !self.enabled {
            return 0;
        }
        self.groups
            .iter()
            .take(4)
            .enumerate()
            .filter(|(_, g)| g.enabled && g.members.len() >= 2)
            .fold(0, |mask, (i, _)| mask | 1 << i)
    }

    /// Four 10-bit slots of legacy ranges: 5-bit zero-based start, 5-bit count. Invalid or
    /// overlapping ranges are left out. Like C#, this ignores `enabled` of the whole config.
    pub fn pack_ranges(&self) -> u64 {
        let mut packed = 0;
        let mut occupied = 0u32;
        for (slot, g) in self.groups.iter().take(4).enumerate() {
            if !g.enabled || !g.members.is_empty() {
                continue;
            }
            let Some(mask) = range_mask(g.start - 1, g.count) else {
                continue;
            };
            if occupied & mask != 0 {
                continue;
            }
            occupied |= mask;
            packed |= ((g.start - 1) as u64 | (g.count as u64) << 5) << (slot * 10);
        }
        packed
    }

    /// `IsValid`.
    pub fn is_valid(&self) -> bool {
        if self.groups.len() > 4 {
            return false;
        }
        let mut occupied = 0u32;
        let mut keys = 0u32;
        let mut ids: Vec<&str> = Vec::new();
        for g in self.groups.iter().filter(|g| g.enabled) {
            if g.shortcut_key > 12 || (g.shortcut_key != 0 && keys & 1 << g.shortcut_key != 0) {
                return false;
            }
            keys |= 1 << g.shortcut_key;
            if !g.members.is_empty() {
                if !(2..=12).contains(&g.members.len())
                    || g.members.iter().any(|m| {
                        m.app_id.trim().is_empty() || m.app_id.encode_utf16().count() > 256
                    })
                {
                    return false;
                }
                for m in &g.members {
                    if ids.iter().any(|id| id.eq_ignore_ascii_case(&m.app_id)) {
                        return false;
                    }
                    ids.push(&m.app_id);
                }
                continue;
            }
            match range_mask(g.start - 1, g.count) {
                Some(mask) if occupied & mask == 0 => occupied |= mask,
                _ => return false,
            }
        }
        true
    }

    /// `RemoveMember`: a folder left with one app is removed.
    pub fn remove_member(&mut self, group: usize, app_id: &str) -> bool {
        let Some(g) = self.groups.get_mut(group) else {
            return false;
        };
        let before = g.members.len();
        g.members.retain(|m| !m.app_id.eq_ignore_ascii_case(app_id));
        if g.members.len() == before {
            return false;
        }
        if g.members.len() < 2 {
            self.groups.remove(group);
        } else if g
            .last_used
            .as_deref()
            .is_some_and(|id| id.eq_ignore_ascii_case(app_id))
        {
            g.last_used = None;
        }
        true
    }

    /// `TryApplyDrop`: `source` was dropped on `target`. Returns the key of the changed group.
    pub fn apply_drop(&mut self, source: &StackMember, target: &StackMember) -> Option<String> {
        if source.app_id.trim().is_empty()
            || target.app_id.trim().is_empty()
            || source.app_id.eq_ignore_ascii_case(&target.app_id)
        {
            return None;
        }
        let mut next = self.clone();
        let source_group = next.groups.iter().position(|g| g.has(&source.app_id));
        let target_group = next.groups.iter().position(|g| g.has(&target.app_id));
        if source_group.is_some() && source_group == target_group {
            return None;
        }
        let changed = match (source_group, target_group) {
            (Some(s), Some(t)) => {
                let moved = next.groups[s].members.clone();
                let into = &mut next.groups[t];
                for m in moved {
                    if !into.has(&m.app_id) {
                        into.members.push(m);
                    }
                }
                next.groups.remove(s);
                if s < t { t - 1 } else { t }
            }
            (None, Some(t)) => {
                next.groups[t].members.push(source.clone());
                t
            }
            (Some(s), None) => {
                next.groups[s].members.push(target.clone());
                s
            }
            (None, None) => {
                if next.groups.len() >= 4 {
                    return None;
                }
                next.groups.push(StackGroup::new(
                    format!("{} + {}", target.name, source.name),
                    vec![target.clone(), source.clone()],
                ));
                next.groups.len() - 1
            }
        };
        if next.groups[changed].id.is_empty() {
            next.groups[changed].id = new_guid();
        }
        next.groups[changed].enabled = true;
        next.enabled = true;
        for g in next.groups.iter_mut().filter(|g| g.members.len() >= 2) {
            let mut paths: Vec<String> = Vec::new();
            for p in g.members.iter().filter_map(|m| m.launch_path.clone()) {
                if !paths.iter().any(|q| q.eq_ignore_ascii_case(&p)) {
                    paths.push(p);
                }
            }
            g.launch_paths = paths;
        }
        if !next.is_valid() {
            return None;
        }
        let key = next.groups[changed].key();
        *self = next;
        Some(key)
    }
}

/// Bits of a valid zero-based range inside the first 32 taskbar apps.
fn range_mask(start: i64, count: i64) -> Option<u32> {
    if !(0..32).contains(&start) || !(2..=31).contains(&count) || start + count > 32 {
        return None;
    }
    Some((((1u64 << count) - 1) << start) as u32)
}

/// A GUID string in the "N" format, lower case: what `VisibleStackIds` compares.
pub fn guid_key(id: &str) -> String {
    id.chars()
        .filter(char::is_ascii_hexdigit)
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

/// A random version-4 GUID in the "D" format.
pub fn new_guid() -> String {
    use std::hash::{BuildHasher, Hasher};
    let half = || {
        let mut h = std::collections::hash_map::RandomState::new().build_hasher();
        h.write_u128(
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos()),
        );
        h.finish()
    };
    let bits = (u128::from(half()) << 64 | u128::from(half())) & !(0xF000 << 64 | 0xC << 60)
        | (0x4000 << 64)
        | (0x8 << 60);
    let hex = format!("{bits:032x}");
    format!(
        "{}-{}-{}-{}-{}",
        &hex[..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..]
    )
}

/// `TaskbarAppDiscovery.IsSafeLaunchPath`: a full `.exe` or `.lnk` path that is not a host process.
pub fn is_safe_launch_path(path: &str) -> bool {
    const HOSTS: [&str; 6] = [
        "ApplicationFrameHost.exe",
        "RuntimeBroker.exe",
        "ShellExperienceHost.exe",
        "StartMenuExperienceHost.exe",
        "SearchHost.exe",
        "dllhost.exe",
    ];
    let invalid = path
        .chars()
        .any(|c| c < ' ' || matches!(c, '"' | '<' | '>' | '|'));
    let name = path.rsplit(['\\', '/']).next().unwrap_or("");
    let lower = name.to_ascii_lowercase();
    !path.trim().is_empty()
        && !invalid
        && is_fully_qualified(path)
        && (lower.ends_with(".exe") || lower.ends_with(".lnk"))
        && !HOSTS.iter().any(|h| h.eq_ignore_ascii_case(name))
}

/// Local weekday (0 Sunday) and second of the day.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moment {
    pub weekday: u32,
    pub seconds: u32,
}

/// `SceneRule` (Version 1, enabled, with a scene id; others never match and are left out).
#[derive(Clone, Debug, PartialEq)]
pub struct SceneRule {
    pub scene_id: String,
    pub priority: i64,
    pub min_monitors: i64,
    pub max_monitors: Option<i64>,
    pub monitor: Option<String>,
    /// Seconds of the day.
    pub start: Option<u32>,
    pub end: Option<u32>,
    /// 0 Sunday .. 6 Saturday; empty means every day.
    pub days: Vec<u32>,
    pub foreground: Option<String>,
    pub fullscreen_only: bool,
}

impl SceneRule {
    fn parse(r: &Map<String, Value>) -> Option<Self> {
        let scene_id = text(r, "SceneId", "");
        let enabled = r.get("Enabled").and_then(Value::as_bool).unwrap_or(true);
        if !enabled || int(r, "Version").unwrap_or(1) != 1 || scene_id.trim().is_empty() {
            return None;
        }
        let some_text = |key: &str| {
            r.get(key)
                .and_then(Value::as_str)
                .filter(|v| !v.trim().is_empty())
                .map(str::to_string)
        };
        Some(Self {
            scene_id,
            priority: int(r, "Priority").unwrap_or(0),
            min_monitors: int(r, "MinMonitorCount").unwrap_or(1),
            max_monitors: int(r, "MaxMonitorCount"),
            monitor: some_text("MonitorDeviceName"),
            start: r
                .get("StartLocalTime")
                .and_then(Value::as_str)
                .and_then(time_of_day),
            end: r
                .get("EndLocalTime")
                .and_then(Value::as_str)
                .and_then(time_of_day),
            days: r
                .get("DaysOfWeek")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                // Keep invalid entries (as never-matching days): dropping them all would turn
                // a rule into "every day", while C# matches no day.
                .map(|d| {
                    d.as_i64()
                        .and_then(|d| u32::try_from(d).ok())
                        .unwrap_or(u32::MAX)
                })
                .collect(),
            foreground: some_text("ForegroundAppPath"),
            fullscreen_only: flag(r, "FullscreenOnly"),
        })
    }

    fn includes(&self, weekday: u32) -> bool {
        self.days.is_empty() || self.days.contains(&weekday)
    }

    /// `SceneRule.Matches`. `monitors` are the device names of the connected displays.
    pub fn matches(
        &self,
        now: Moment,
        monitors: &[String],
        foreground: Option<&str>,
        fullscreen: bool,
    ) -> bool {
        let count = monitors.len() as i64;
        if count < self.min_monitors.max(1) || count > self.max_monitors.unwrap_or(i64::MAX) {
            return false;
        }
        if self.fullscreen_only && !fullscreen {
            return false;
        }
        if let Some(path) = &self.foreground
            && !foreground.is_some_and(|f| f.eq_ignore_ascii_case(path))
        {
            return false;
        }
        if let Some(device) = &self.monitor
            && !monitors.iter().any(|m| m.eq_ignore_ascii_case(device))
        {
            return false;
        }
        let (Some(start), Some(end)) = (self.start, self.end) else {
            return self.includes(now.weekday);
        };
        let time = now.seconds;
        let yesterday = (now.weekday + 6) % 7;
        if start == end {
            self.includes(now.weekday)
        } else if start < end {
            self.includes(now.weekday) && time >= start && time < end
        } else {
            (self.includes(now.weekday) && time >= start)
                || (self.includes(yesterday) && time < end)
        }
    }
}

/// `SceneRuleEvaluator.Select`: highest priority, then most monitors, then the first in the list.
pub fn select_rule<'a>(
    rules: &'a [SceneRule],
    now: Moment,
    monitors: &[String],
    foreground: Option<&str>,
    fullscreen: bool,
) -> Option<&'a SceneRule> {
    let mut best: Option<&SceneRule> = None;
    for rule in rules
        .iter()
        .filter(|r| r.matches(now, monitors, foreground, fullscreen))
    {
        if best.is_none_or(|b| (rule.priority, rule.min_monitors) > (b.priority, b.min_monitors)) {
            best = Some(rule);
        }
    }
    best
}

/// `SceneRuleEvaluator.NextTimeBoundary`: seconds until the next start or end of a timed rule.
pub fn next_boundary(rules: &[SceneRule], now: Moment) -> Option<i64> {
    let now_seconds = i64::from(now.seconds);
    let mut next: Option<i64> = None;
    for rule in rules {
        let (Some(start), Some(end)) = (rule.start, rule.end) else {
            continue;
        };
        for offset in -1i64..=8 {
            let weekday = (i64::from(now.weekday) + offset).rem_euclid(7) as u32;
            if !rule.includes(weekday) {
                continue;
            }
            let day = offset * 86_400 - now_seconds;
            let begin = day + i64::from(start);
            let finish = day + i64::from(end) + if end <= start { 86_400 } else { 0 };
            for at in [begin, finish] {
                if at > 0 && next.is_none_or(|n| at < n) {
                    next = Some(at);
                }
            }
        }
    }
    next
}

/// A `TimeOnly` as System.Text.Json writes it: "HH:mm:ss" with optional fraction, or "HH:mm".
pub fn time_of_day(text: &str) -> Option<u32> {
    let mut parts = text.trim().split(':');
    let hours: u32 = parts.next()?.parse().ok()?;
    let minutes: u32 = parts.next()?.parse().ok()?;
    let seconds: u32 = match parts.next() {
        Some(s) => s.split('.').next()?.parse().ok()?,
        None => 0,
    };
    (parts.next().is_none() && hours < 24 && minutes < 60 && seconds < 60)
        .then_some(hours * 3600 + minutes * 60 + seconds)
}

/// `WorkspaceWindowPlacement`: position as fractions of the monitor's working area.
#[derive(Clone, Debug, PartialEq)]
pub struct Placement {
    pub app_path: String,
    pub title: String,
    pub monitor: String,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub maximized: bool,
}

/// `WorkspaceScene`.
#[derive(Clone, Debug, PartialEq)]
pub struct Workspace {
    pub id: String,
    pub name: String,
    pub restore_on_connect: bool,
    pub apps: Vec<String>,
    pub windows: Vec<Placement>,
}

impl Workspace {
    fn parse(w: &Map<String, Value>) -> Self {
        let number =
            |p: &Map<String, Value>, key: &str| p.get(key).and_then(Value::as_f64).unwrap_or(0.0);
        Self {
            id: text(w, "Id", ""),
            name: text(w, "Name", "Workspace"),
            restore_on_connect: flag(w, "RestoreOnMonitorConnect"),
            apps: full_paths(w.get("Apps")),
            windows: w
                .get("Windows")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(Value::as_object)
                .map(|p| Placement {
                    app_path: text(p, "AppPath", ""),
                    title: text(p, "Title", ""),
                    monitor: text(p, "Monitor", ""),
                    x: number(p, "X"),
                    y: number(p, "Y"),
                    width: number(p, "Width"),
                    height: number(p, "Height"),
                    maximized: flag(p, "Maximized"),
                })
                .collect(),
        }
    }
}

/// What the Rust core reads from settings.json.
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub style: u32,
    /// 0 native taskbar silhouette, 1 Edge Islands silhouette.
    pub dock_shape: u32,
    /// Draw a high-contrast Start logo that follows the effective taskbar appearance.
    pub match_start_logo: bool,
    /// ARGB, stored in JSON as a signed 32-bit integer.
    pub color: u32,
    pub auto_contrast: bool,
    pub context_style: bool,
    pub maximized_style: u32,
    pub app_accent: bool,
    /// Remembered RGB tints by full EXE path, compared case-insensitively.
    pub app_accent_colors: Vec<(String, u32)>,
    pub wallpaper_accent: bool,
    pub follow_windows_theme: bool,
    pub light_theme_id: String,
    pub dark_theme_id: String,
    pub hide_taskbar: bool,
    pub right_modes: [u32; 4],
    pub hide_pinned_until_alt: bool,
    /// Collapse the native Search control except while Alt is physically held.
    pub search_only_with_alt: bool,
    pub keep_pinned: u32,
    pub monitor_layouts: Vec<MonitorLayout>,
    pub language: String,
    /// Click-through cue at the screen edge while auto-hide hides the bar.
    pub edge_handle: bool,
    /// 0 accent cue, 1 neutral home indicator. Ignored while EdgeHandle is off.
    pub edge_handle_style: u32,
    /// Scroll over an app icon to cycle its windows.
    pub wheel_cycle: bool,
    /// 0 off, 1 magnify, 2 lift, 3 quick pop.
    pub hover_animation: u32,
    /// Auto-hide reveal: 0 Windows default, 1 rise, 2 fade, 3 glide and fade.
    pub entrance_animation: u32,
    pub entrance_ms: u32,
    pub shortcuts: [Chord; 5],
    pub focus_lens: bool,
    pub hidden_programs: Vec<String>,
    pub presentation_hidden_programs: Vec<String>,
    /// Styled clock: 0 off, 1 time, 2 time and date.
    pub clock_layout: u32,
    pub clock_on_primary_only: bool,
    pub secondary_time_zone: Option<String>,
    /// At most two more Windows time zone IDs for the clock card.
    pub world_time_zones: Vec<String>,
    pub show_media_rail: bool,
    pub app_stacks: AppStacks,
    /// Folder shelf: up to 20 distinct full paths.
    pub folder_paths: Vec<String>,
    /// Saved scenes: id and name. `Store::scene` has the full object.
    pub scenes: Vec<(String, String)>,
    pub scene_rules: Vec<SceneRule>,
    pub workspaces: Vec<Workspace>,
}

/// A checked full-config file, ready for a confirmation dialog before replacing settings.
/// This format is deliberately distinct from a single profile or shared theme.
pub struct ConfigImport {
    doc: Map<String, Value>,
    settings: Settings,
    app_version: String,
}

impl ConfigImport {
    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    pub fn app_version(&self) -> &str {
        &self.app_version
    }

    pub fn key_count(&self) -> usize {
        self.doc.len()
    }
}

/// The settings document plus its typed view.
pub struct Store {
    path: PathBuf,
    doc: Map<String, Value>,
    /// The file existed but did not parse. It is moved aside before the first save.
    invalid: bool,
    /// The file exists but could not be read (locked, access denied): never overwrite it.
    unreadable: bool,
    pub settings: Settings,
}

impl Store {
    pub fn default_path() -> PathBuf {
        let base = std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_default();
        base.join("TaskbarTweaker").join("settings.json")
    }

    pub fn load(path: &Path) -> Self {
        let (doc, invalid, unreadable) = match std::fs::read(path) {
            Ok(bytes) => match parse_document(&decode_text(&bytes)) {
                Some(doc) => (doc, false, false),
                None => (Map::new(), true, false),
            },
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (Map::new(), false, false),
            Err(_) => (Map::new(), false, true),
        };
        let settings = Settings::from_document(&doc);
        Self {
            path: path.to_path_buf(),
            doc,
            invalid,
            unreadable,
            settings,
        }
    }

    /// Exports the complete settings document, including fields this build does not know.
    /// The caller must pass `overwrite_existing` only after a save dialog has confirmed it.
    pub fn export_config(&self, path: &Path, overwrite_existing: bool) -> io::Result<()> {
        if self.invalid || self.unreadable {
            return Err(io::Error::other(
                "the current settings file is invalid or unreadable",
            ));
        }
        if path == self.path
            || (path.exists()
                && self.path.exists()
                && std::fs::canonicalize(path)? == std::fs::canonicalize(&self.path)?)
        {
            return Err(invalid_config("choose a file other than settings.json"));
        }
        let mut envelope = Map::new();
        envelope.insert("format".into(), CONFIG_FORMAT.into());
        envelope.insert("version".into(), CONFIG_VERSION.into());
        envelope.insert("appVersion".into(), env!("CARGO_PKG_VERSION").into());
        envelope.insert("settings".into(), Value::Object(self.doc.clone()));
        let mut bytes =
            serde_json::to_vec_pretty(&Value::Object(envelope)).map_err(io::Error::other)?;
        bytes.push(b'\n');
        if bytes.len() as u64 > MAX_CONFIG_BYTES {
            return Err(invalid_config("configuration is too large to export"));
        }
        write_config(path, &bytes, overwrite_existing)
    }

    /// Reads and validates a full config without changing the running app or its settings file.
    /// The UI can inspect the typed, clamped values before asking the user to apply it.
    pub fn read_config(path: &Path) -> io::Result<ConfigImport> {
        let file = std::fs::File::open(path)?;
        let mut bytes = Vec::new();
        file.take(MAX_CONFIG_BYTES + 1).read_to_end(&mut bytes)?;
        if bytes.len() as u64 > MAX_CONFIG_BYTES {
            return Err(invalid_config("configuration file is too large"));
        }
        let text = config_text(&bytes)?;
        let Value::Object(mut envelope) = serde_json::from_str::<Value>(&text)
            .map_err(|_| invalid_config("configuration is not valid JSON"))?
        else {
            return Err(invalid_config("configuration root must be an object"));
        };
        if envelope.get("format").and_then(Value::as_str) != Some(CONFIG_FORMAT) {
            return Err(invalid_config("file is not a full winBar configuration"));
        }
        if envelope.get("version").and_then(Value::as_u64) != Some(CONFIG_VERSION) {
            return Err(invalid_config("unsupported winBar configuration version"));
        }
        let app_version: String = envelope
            .get("appVersion")
            .and_then(Value::as_str)
            .unwrap_or("unknown")
            .chars()
            .take(128)
            .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '+' | '_'))
            .take(64)
            .collect();
        let app_version = if app_version.is_empty() {
            "unknown".to_string()
        } else {
            app_version
        };
        let Some(Value::Object(doc)) = envelope.remove("settings") else {
            return Err(invalid_config("configuration has no settings object"));
        };
        let settings = Settings::from_document(&doc);
        Ok(ConfigImport {
            doc,
            settings,
            app_version,
        })
    }

    /// Applies a confirmed config. A unique copy of the previous settings file is saved first.
    /// The in-memory document changes only after the atomic settings write succeeds.
    pub fn apply_config(&mut self, imported: ConfigImport) -> io::Result<Option<PathBuf>> {
        if self.unreadable {
            return Err(io::Error::other("settings.json could not be read at start"));
        }
        let backup = backup_before_import(&self.path)?;
        let mut next = Self {
            path: self.path.clone(),
            doc: imported.doc,
            invalid: false,
            unreadable: false,
            settings: imported.settings,
        };
        next.save()?;
        *self = next;
        Ok(backup)
    }

    /// Changes one top-level field in the document (and nothing else).
    /// A top-level field as stored, for editors that keep fields the typed view drops.
    pub fn value(&self, key: &str) -> Option<&Value> {
        self.doc.get(key)
    }

    pub fn set(&mut self, key: &str, value: Value) {
        self.doc.insert(key.to_string(), value);
        self.settings = Settings::from_document(&self.doc);
    }

    /// An imported design (`SharedThemes`) by its `shared-` id.
    pub fn shared_theme(&self, id: &str) -> Option<ThemePackage> {
        self.doc
            .get("SharedThemes")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .filter_map(ThemePackage::import)
            .take(16)
            .find(|p| p.id().eq_ignore_ascii_case(id))
    }

    pub fn apply_theme(&mut self, theme: &Theme) {
        self.set("Style", theme.style.into());
        self.set("Color", (theme.color as i32).into());
        self.set("AutoContrast", theme.auto_contrast.into());
        self.set("AppAccent", false.into());
        self.set("WallpaperAccent", false.into());
        self.set("ContextStyle", theme.context_style.into());
        self.set("MaximizedStyle", theme.maximized_style.into());
    }

    /// Writes through a temporary file, so a crash never leaves half a file behind.
    pub fn save(&mut self) -> std::io::Result<()> {
        if self.unreadable {
            return Err(std::io::Error::other(
                "settings.json could not be read at start",
            ));
        }
        if let Some(dir) = self.path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        if self.invalid {
            // Keep the unreadable file for the user instead of overwriting it.
            let stamp = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_secs());
            let _ = std::fs::rename(
                &self.path,
                self.path.with_extension(format!("json.invalid-{stamp}")),
            );
            self.invalid = false;
        }
        let text = serde_json::to_string(&self.doc).map_err(std::io::Error::other)?;
        let temp = self.path.with_extension("json.tmp");
        {
            use std::io::Write;
            let mut file = std::fs::File::create(&temp)?;
            file.write_all(text.as_bytes())?;
            // On disk before the rename, so a power loss cannot leave an empty settings file.
            file.sync_all()?;
        }
        std::fs::rename(&temp, &self.path)
    }

    /// Writes `AppStacks` back. `show_on` adds a group key to that display's visible set when
    /// its layout picks its own stacks (`CreateStackFromDrag`).
    pub fn set_stacks(&mut self, stacks: &AppStacks, show_on: Option<(&str, &str)>) {
        self.doc.insert("AppStacks".to_string(), stacks.to_value());
        if let Some((device, key)) = show_on {
            let layouts = self
                .doc
                .get_mut("MonitorLayouts")
                .and_then(Value::as_array_mut);
            for l in layouts
                .into_iter()
                .flatten()
                .filter_map(Value::as_object_mut)
            {
                let here = l
                    .get("DeviceName")
                    .and_then(Value::as_str)
                    .is_some_and(|d| d.eq_ignore_ascii_case(device));
                if !here || !flag(l, "NativeStacksEnabled") {
                    continue;
                }
                let visible = l
                    .entry("VisibleStackIds")
                    .or_insert_with(|| Value::Array(Vec::new()));
                if !visible.is_array() {
                    *visible = Value::Array(Vec::new());
                }
                if let Some(list) = visible.as_array_mut()
                    && !list
                        .iter()
                        .filter_map(Value::as_str)
                        .any(|id| guid_key(id) == key)
                {
                    list.push(key.into());
                }
            }
        }
        self.settings = Settings::from_document(&self.doc);
    }

    /// The saved scene with this id.
    pub fn scene(&self, id: &str) -> Option<Map<String, Value>> {
        objects(&self.doc, "Scenes")
            .find(|scene| scene.get("Id").and_then(Value::as_str) == Some(id))
            .cloned()
    }

    /// `SceneSnapshot.Capture` of the current settings, for undoing an automatic scene.
    pub fn capture_scene(&self, name: &str, auto_hide: bool) -> Map<String, Value> {
        let d = &self.doc;
        let s = &self.settings;
        let mut scene = Map::new();
        let mut put = |key: &str, value: Value| {
            scene.insert(key.to_string(), value);
        };
        put("Version", 1.into());
        put("Id", guid_key(&new_guid()).into());
        put("Name", name.into());
        put("ThemeId", s.theme().map(|t| t.id).into());
        put("Style", s.style.into());
        if s.dock_shape != 0 {
            put("DockShape", s.dock_shape.into());
        }
        put("MatchStartLogo", s.match_start_logo.into());
        put("Color", (s.color as i32).into());
        put("AutoContrast", s.auto_contrast.into());
        put("WallpaperAccent", s.wallpaper_accent.into());
        put("AppAccent", s.app_accent.into());
        put("ContextStyle", s.context_style.into());
        put("MaximizedStyle", s.maximized_style.into());
        put("ClockLayout", s.clock_layout.into());
        put("ShowMediaRail", s.show_media_rail.into());
        put("ClockOnPrimaryOnly", s.clock_on_primary_only.into());
        put("SecondaryTimeZoneId", s.secondary_time_zone.clone().into());
        put("HidePinnedUntilAlt", s.hide_pinned_until_alt.into());
        put("SearchOnlyWithAlt", s.search_only_with_alt.into());
        put("AppStacksEnabled", s.app_stacks.enabled.into());
        put("KeepPinnedCount", s.keep_pinned.into());
        put("TrayHide", int(d, "TrayHide").unwrap_or(0).into());
        put("TrayOnDemand", flag(d, "TrayOnDemand").into());
        put("RightModes", s.right_modes.to_vec().into());
        put("FocusLens", s.focus_lens.into());
        put("HoverAnimation", s.hover_animation.into());
        put("EntranceAnimation", s.entrance_animation.into());
        put("EntranceDurationMs", s.entrance_ms.into());
        put("AutoHide", auto_hide.into());
        put("HiddenPrograms", s.hidden_programs.clone().into());
        let visible: Vec<String> = s
            .app_stacks
            .groups
            .iter()
            .filter(|g| g.enabled)
            .map(StackGroup::key)
            .filter(|k| !k.is_empty())
            .collect();
        put("VisibleStackIds", visible.into());
        put(
            "MonitorLayouts",
            d.get("MonitorLayouts")
                .filter(|v| v.is_array())
                .cloned()
                .unwrap_or(Value::Null),
        );
        scene
    }

    /// `SceneSnapshot.ApplyTo` plus `MainForm.ApplyScene`: writes the scene's settings and returns
    /// the Windows auto-hide it wants. `None` for an unknown scene version.
    pub fn apply_scene(&mut self, scene: &Map<String, Value>) -> Option<bool> {
        if int(scene, "Version").unwrap_or(1) != 1 {
            return None;
        }
        let num = |key: &str, default: i64| int(scene, key).unwrap_or(default);
        let range = |key: &str, default: i64, min: i64, max: i64| {
            Value::from(num(key, default).clamp(min, max))
        };
        let clock = num("ClockLayout", 0).clamp(0, 2);
        let tray_hide = num("TrayHide", 0) & 31;
        let right_modes = modes(scene.get("RightModes"))
            .unwrap_or_else(|| modes_from_legacy(tray_hide, flag(scene, "TrayOnDemand")));
        let mut hidden: Vec<String> = Vec::new();
        for path in full_paths(scene.get("HiddenPrograms")) {
            if !hidden.iter().any(|p| p.eq_ignore_ascii_case(&path)) {
                hidden.push(path);
            }
        }
        let fields = [
            ("Style", range("Style", 0, 0, 5)),
            ("Color", Value::from(num("Color", 0) as i32)),
            ("MaximizedStyle", range("MaximizedStyle", 2, 0, 5)),
            ("ClockLayout", clock.into()),
            ("ShowDesignClock", (clock != 0).into()),
            ("KeepPinnedCount", range("KeepPinnedCount", 0, 0, 5)),
            ("TrayHide", tray_hide.into()),
            ("HiddenPrograms", hidden.into()),
            ("CleanBackup", Value::Null),
            ("HoverAnimation", range("HoverAnimation", 0, 0, 3)),
            ("EntranceAnimation", range("EntranceAnimation", 0, 0, 3)),
            (
                "EntranceDurationMs",
                range("EntranceDurationMs", 200, 80, 450),
            ),
            ("RightModes", right_modes.to_vec().into()),
            (
                "SecondaryTimeZoneId",
                scene
                    .get("SecondaryTimeZoneId")
                    .filter(|v| v.is_string())
                    .cloned()
                    .unwrap_or(Value::Null),
            ),
        ];
        for (key, value) in fields {
            self.doc.insert(key.to_string(), value);
        }
        // A scene saved before dock shapes existed restores the original silhouette.
        if scene.contains_key("DockShape") {
            self.doc
                .insert("DockShape".to_string(), range("DockShape", 0, 0, 1));
        } else {
            self.doc.remove("DockShape");
        }
        for key in [
            "AutoContrast",
            "WallpaperAccent",
            "AppAccent",
            "ContextStyle",
            "ShowMediaRail",
            "ClockOnPrimaryOnly",
            "HidePinnedUntilAlt",
            "TrayOnDemand",
            "FocusLens",
        ] {
            self.doc.insert(key.to_string(), flag(scene, key).into());
        }
        // Old scenes predate this optional behavior. Keep the current preference when absent.
        if scene.contains_key("SearchOnlyWithAlt") {
            self.doc.insert(
                "SearchOnlyWithAlt".to_string(),
                flag(scene, "SearchOnlyWithAlt").into(),
            );
        }
        if let Some(value) = scene.get("MatchStartLogo").and_then(Value::as_bool) {
            self.doc.insert("MatchStartLogo".to_string(), value.into());
        }
        let stacks_enabled = scene.get("AppStacksEnabled").and_then(Value::as_bool);
        let visible: Option<Vec<String>> = scene
            .get("VisibleStackIds")
            .and_then(Value::as_array)
            .map(|ids| {
                ids.iter()
                    .filter_map(Value::as_str)
                    .map(guid_key)
                    .filter(|k| !k.is_empty())
                    .collect()
            });
        if stacks_enabled.is_some() || visible.is_some() {
            let mut stacks = self.settings.app_stacks.clone();
            if let Some(enabled) = stacks_enabled {
                stacks.enabled = enabled;
            }
            if let Some(visible) = &visible {
                for g in &mut stacks.groups {
                    g.enabled = visible.contains(&g.key());
                }
            }
            self.doc.insert("AppStacks".to_string(), stacks.to_value());
        }
        if let Some(layouts) = scene.get("MonitorLayouts").filter(|v| v.is_array()) {
            self.doc
                .insert("MonitorLayouts".to_string(), layouts.clone());
        }
        self.settings = Settings::from_document(&self.doc);
        Some(flag(scene, "AutoHide"))
    }

    /// The saved profile in `slot` (0 work, 1 personal), if any.
    pub fn profile(&self, slot: usize) -> Option<&Map<String, Value>> {
        self.doc.get("Profiles")?.as_array()?.get(slot)?.as_object()
    }

    /// `AssignProfile`: writes the profile's settings, with the C# clamps, and returns what the
    /// caller must apply outside settings.json. `None` when the slot is empty.
    pub fn apply_profile(&mut self, slot: usize) -> Option<ProfileExtras> {
        let p = self.profile(slot)?.clone();
        let num = |key: &str, default: i64| int(&p, key).unwrap_or(default);
        let range = |key: &str, default: i64, min: i64, max: i64| {
            Value::from(num(key, default).clamp(min, max))
        };
        let clock = num("ClockLayout", 0).clamp(0, 2);
        let right_modes = modes(p.get("RightModes"))
            .unwrap_or_else(|| modes_from_legacy(num("TrayHide", 0), flag(&p, "TrayOnDemand")));
        let fields = [
            ("Style", range("Style", 0, 0, 5)),
            ("Color", Value::from(num("Color", 0) as i32)),
            ("MaximizedStyle", range("MaximizedStyle", 2, 0, 5)),
            ("ClockLayout", clock.into()),
            ("ShowDesignClock", (clock != 0).into()),
            (
                "SecondaryTimeZoneId",
                p.get("SecondaryTimeZoneId")
                    .filter(|v| v.is_string())
                    .cloned()
                    .unwrap_or(Value::Null),
            ),
            ("KeepPinnedCount", range("KeepPinnedCount", 0, 0, 5)),
            ("HoverAnimation", range("HoverAnimation", 0, 0, 3)),
            ("EntranceAnimation", range("EntranceAnimation", 0, 0, 3)),
            (
                "EntranceDurationMs",
                range("EntranceDurationMs", 200, 80, 450),
            ),
            // C# falls back to a new AppStackConfig for null.
            (
                "AppStacks",
                p.get("AppStacks")
                    .filter(|v| v.is_object())
                    .cloned()
                    .unwrap_or(Value::Null),
            ),
            ("RightModes", right_modes.to_vec().into()),
            ("TrayHide", (num("TrayHide", 0) & 31).into()),
            ("HiddenPrograms", full_paths(p.get("HiddenPrograms")).into()),
            ("CleanBackup", Value::Null),
        ];
        for (key, value) in fields {
            self.doc.insert(key.to_string(), value);
        }
        // Legacy profiles have no dock shape and restore the standard silhouette.
        if p.contains_key("DockShape") {
            self.doc
                .insert("DockShape".to_string(), range("DockShape", 0, 0, 1));
        } else {
            self.doc.remove("DockShape");
        }
        for key in [
            "AutoContrast",
            "WallpaperAccent",
            "AppAccent",
            "ContextStyle",
            "ClockOnPrimaryOnly",
            "ShowMediaRail",
            "HidePinnedUntilAlt",
            "FocusLens",
            "WheelCycleWindows",
            "TrayOnDemand",
            "EdgeHandle",
        ] {
            self.doc.insert(key.to_string(), flag(&p, key).into());
        }
        if p.contains_key("SearchOnlyWithAlt") {
            self.doc.insert(
                "SearchOnlyWithAlt".to_string(),
                flag(&p, "SearchOnlyWithAlt").into(),
            );
        }
        if let Some(value) = p.get("MatchStartLogo").and_then(Value::as_bool) {
            self.doc.insert("MatchStartLogo".to_string(), value.into());
        }
        // Legacy profiles have no style and should restore the original accent cue.
        if p.contains_key("EdgeHandleStyle") {
            self.doc.insert(
                "EdgeHandleStyle".to_string(),
                clamp(&p, "EdgeHandleStyle", 0, 0, 1).into(),
            );
        } else {
            self.doc.remove("EdgeHandleStyle");
        }
        self.settings = Settings::from_document(&self.doc);
        let saved = p.get("Tweaks").and_then(Value::as_object);
        let tweaks = TWEAKS
            .iter()
            .filter_map(|&(name, _, _, options)| {
                let value = saved?.get(name)?.as_i64()?;
                let value = if options > 0 {
                    value.clamp(0, i64::from(options) - 1) as u32
                } else {
                    u32::from(value != 0)
                };
                Some((name, value))
            })
            .collect();
        Some(ProfileExtras {
            tweaks,
            auto_hide: flag(&p, "AutoHide"),
        })
    }

    /// `CaptureProfile` into `slot`. `tweaks` are the current registry values.
    pub fn save_profile(&mut self, slot: usize, tweaks: &[(&str, u32)], auto_hide: bool) {
        let d = &self.doc;
        let s = &self.settings;
        let clock = match int(d, "ClockLayout").unwrap_or(0) {
            0 if flag(d, "ShowDesignClock") => 2,
            layout => layout.clamp(0, 2),
        };
        let mut p = Map::new();
        let mut put = |key: &str, value: Value| {
            p.insert(key.to_string(), value);
        };
        put("Version", 1.into());
        put("Style", s.style.into());
        if s.dock_shape != 0 {
            put("DockShape", s.dock_shape.into());
        }
        put("MatchStartLogo", s.match_start_logo.into());
        put("Color", (s.color as i32).into());
        put("AutoContrast", s.auto_contrast.into());
        put("WallpaperAccent", s.wallpaper_accent.into());
        put("AppAccent", s.app_accent.into());
        put("ContextStyle", s.context_style.into());
        put("MaximizedStyle", s.maximized_style.into());
        put("ClockLayout", clock.into());
        put("ClockOnPrimaryOnly", flag(d, "ClockOnPrimaryOnly").into());
        put(
            "SecondaryTimeZoneId",
            d.get("SecondaryTimeZoneId")
                .filter(|v| v.is_string())
                .cloned()
                .unwrap_or(Value::Null),
        );
        put("ShowMediaRail", flag(d, "ShowMediaRail").into());
        put("HidePinnedUntilAlt", s.hide_pinned_until_alt.into());
        put("SearchOnlyWithAlt", s.search_only_with_alt.into());
        put("FocusLens", s.focus_lens.into());
        put("WheelCycleWindows", s.wheel_cycle.into());
        put("HoverAnimation", s.hover_animation.into());
        put("EntranceAnimation", s.entrance_animation.into());
        put("EntranceDurationMs", s.entrance_ms.into());
        put(
            "AppStacks",
            d.get("AppStacks")
                .filter(|v| v.is_object())
                .cloned()
                .unwrap_or(Value::Null),
        );
        put("KeepPinnedCount", s.keep_pinned.into());
        put("TrayHide", int(d, "TrayHide").unwrap_or(0).into());
        put("TrayOnDemand", flag(d, "TrayOnDemand").into());
        put("RightModes", s.right_modes.to_vec().into());
        put("AutoHide", auto_hide.into());
        put("EdgeHandle", s.edge_handle.into());
        if d.contains_key("EdgeHandleStyle") {
            put("EdgeHandleStyle", s.edge_handle_style.into());
        }
        put(
            "Tweaks",
            tweaks
                .iter()
                .map(|&(name, value)| (name.to_string(), Value::from(value)))
                .collect::<Map<_, _>>()
                .into(),
        );
        put("HiddenPrograms", s.hidden_programs.clone().into());
        // Settings.Parse keeps exactly two slots.
        let mut profiles: Vec<Value> = d
            .get("Profiles")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        profiles.resize(2, Value::Null);
        if let Some(target) = profiles.get_mut(slot) {
            *target = Value::Object(p);
        }
        profiles.truncate(2);
        self.set("Profiles", profiles.into());
    }

    pub fn theme_match(&self) -> Option<&'static Theme> {
        self.settings.theme()
    }
}

impl Settings {
    /// `ThemeCatalog.Match`: the built-in theme these settings equal, if any.
    pub fn theme(&self) -> Option<&'static Theme> {
        let s = self;
        THEMES.iter().find(|t| {
            !s.app_accent
                && !s.wallpaper_accent
                && s.style == t.style
                && s.color == t.color
                && s.auto_contrast == t.auto_contrast
                && s.context_style == t.context_style
                && s.maximized_style == t.maximized_style
        })
    }
}

/// `None` for invalid JSON or a non-object root. PowerShell 5.1 writes a BOM; System.Text.Json accepts it.
/// Text of a settings file as C# `File.ReadAllText` reads it: UTF-16 by its byte order mark,
/// otherwise UTF-8 with invalid bytes replaced (an ANSI file from `Set-Content`).
fn decode_text(bytes: &[u8]) -> String {
    let utf16 = |rest: &[u8], word: fn([u8; 2]) -> u16| {
        let words: Vec<u16> = rest.as_chunks::<2>().0.iter().map(|&c| word(c)).collect();
        String::from_utf16_lossy(&words)
    };
    match bytes {
        [0xFF, 0xFE, rest @ ..] => utf16(rest, u16::from_le_bytes),
        [0xFE, 0xFF, rest @ ..] => utf16(rest, u16::from_be_bytes),
        _ => String::from_utf8_lossy(bytes).into_owned(),
    }
}

fn invalid_config(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

fn config_text(bytes: &[u8]) -> io::Result<String> {
    let decode_utf16 = |rest: &[u8], word: fn([u8; 2]) -> u16| {
        let (pairs, remainder) = rest.as_chunks::<2>();
        if !remainder.is_empty() {
            return Err(invalid_config("configuration has incomplete UTF-16 text"));
        }
        let words: Vec<u16> = pairs.iter().map(|&pair| word(pair)).collect();
        String::from_utf16(&words)
            .map_err(|_| invalid_config("configuration has invalid UTF-16 text"))
    };
    match bytes {
        [0xFF, 0xFE, rest @ ..] => decode_utf16(rest, u16::from_le_bytes),
        [0xFE, 0xFF, rest @ ..] => decode_utf16(rest, u16::from_be_bytes),
        [0xEF, 0xBB, 0xBF, rest @ ..] => std::str::from_utf8(rest)
            .map(str::to_string)
            .map_err(|_| invalid_config("configuration has invalid UTF-8 text")),
        _ => std::str::from_utf8(bytes)
            .map(str::to_string)
            .map_err(|_| invalid_config("configuration has invalid UTF-8 text")),
    }
}

fn file_stamp() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |time| time.as_nanos())
}

fn write_config(path: &Path, bytes: &[u8], overwrite_existing: bool) -> io::Result<()> {
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    std::fs::create_dir_all(parent)?;
    if !overwrite_existing && path.exists() {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "configuration file already exists",
        ));
    }
    let stamp = file_stamp();
    for attempt in 0..16 {
        let temp = parent.join(format!(".winbar-config-{stamp}-{attempt}.tmp"));
        let mut file = match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp)
        {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        };
        let written = file.write_all(bytes).and_then(|_| file.sync_all());
        drop(file);
        if let Err(error) = written {
            let _ = std::fs::remove_file(&temp);
            return Err(error);
        }
        if !overwrite_existing && path.exists() {
            let _ = std::fs::remove_file(&temp);
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                "configuration file already exists",
            ));
        }
        let moved = std::fs::rename(&temp, path);
        if moved.is_err() {
            let _ = std::fs::remove_file(&temp);
        }
        return moved;
    }
    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "could not create a temporary configuration file",
    ))
}

fn backup_before_import(path: &Path) -> io::Result<Option<PathBuf>> {
    let mut original = match std::fs::File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    let stamp = file_stamp();
    for attempt in 0..16 {
        let backup = path.with_extension(format!("json.before-import-{stamp}-{attempt}"));
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&backup)
        {
            Ok(mut file) => {
                let copied = io::copy(&mut original, &mut file).and_then(|_| file.sync_all());
                drop(file);
                if let Err(error) = copied {
                    let _ = std::fs::remove_file(&backup);
                    return Err(error);
                }
                return Ok(Some(backup));
            }
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    }
    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "could not create a settings backup",
    ))
}

fn parse_document(text: &str) -> Option<Map<String, Value>> {
    match serde_json::from_str(text.trim_start_matches('\u{FEFF}')) {
        Ok(Value::Object(map)) => Some(map),
        _ => None,
    }
}

fn int(doc: &Map<String, Value>, key: &str) -> Option<i64> {
    doc.get(key)?.as_i64()
}

fn clamp(doc: &Map<String, Value>, key: &str, default: i64, min: i64, max: i64) -> u32 {
    int(doc, key).unwrap_or(default).clamp(min, max) as u32
}

fn flag(doc: &Map<String, Value>, key: &str) -> bool {
    doc.get(key).and_then(Value::as_bool).unwrap_or(false)
}

fn text(doc: &Map<String, Value>, key: &str, default: &str) -> String {
    doc.get(key)
        .and_then(Value::as_str)
        .unwrap_or(default)
        .to_string()
}

fn argb(value: Option<i64>, default: u32) -> u32 {
    value
        .and_then(|v| i32::try_from(v).ok())
        .map_or(default, |v| v as u32)
}

fn modes(value: Option<&Value>) -> Option<[u32; 4]> {
    let list = value?.as_array()?;
    if list.len() != 4 {
        return None;
    }
    let mut modes = [ALWAYS; 4];
    for (mode, item) in modes.iter_mut().zip(list) {
        *mode = item
            .as_i64()
            .unwrap_or(0)
            .clamp(i64::from(ALWAYS), i64::from(ALT_ONLY)) as u32;
    }
    Some(modes)
}

/// Modes for settings saved before `RightModes` existed.
fn modes_from_legacy(hidden: i64, on_demand: bool) -> [u32; 4] {
    if hidden & 16 != 0 {
        return [OFF; 4];
    }
    let mut modes = [ALWAYS; 4];
    for (i, (mode, bit)) in modes.iter_mut().zip(RIGHT_BITS).enumerate() {
        if hidden & i64::from(bit) != 0 {
            *mode = if on_demand && i >= 2 { PEEK } else { OFF };
        }
    }
    modes
}

impl Settings {
    fn from_document(doc: &Map<String, Value>) -> Self {
        let app_accent_colors = doc
            .get("AppAccentColors")
            .and_then(Value::as_object)
            .map(|colors| {
                let mut list: Vec<(String, u32)> = Vec::new();
                for (path, value) in colors {
                    let Some(rgb) = value.as_i64() else { continue };
                    if !is_fully_qualified(path) {
                        continue;
                    }
                    // Later duplicates win, like the C# GroupBy(...).Last().
                    let rgb = rgb as u32 & 0xFF_FFFF;
                    match list.iter().position(|(p, _)| p.eq_ignore_ascii_case(path)) {
                        Some(index) => list[index].1 = rgb,
                        None if list.len() < 40 => list.push((path.clone(), rgb)),
                        None => {}
                    }
                }
                list
            })
            .unwrap_or_default();
        let monitor_layouts = doc
            .get("MonitorLayouts")
            .and_then(Value::as_array)
            .map(|layouts| {
                layouts
                    .iter()
                    .filter_map(Value::as_object)
                    .filter(|l| int(l, "Version").unwrap_or(1) == 1)
                    .map(|l| MonitorLayout {
                        device_name: text(l, "DeviceName", ""),
                        appearance: flag(l, "AppearanceEnabled"),
                        style: clamp(l, "Style", 0, 0, 5),
                        color: argb(int(l, "Color"), 0),
                        auto_contrast: flag(l, "AutoContrast"),
                        app_accent: flag(l, "AppAccent"),
                        context_style: flag(l, "ContextStyle"),
                        maximized_style: clamp(l, "MaximizedStyle", 2, 0, 5),
                        native_visibility: flag(l, "NativeVisibilityEnabled"),
                        right_modes: modes(l.get("RightModes")),
                        native_pinned: flag(l, "NativePinnedEnabled"),
                        hide_pinned_until_alt: flag(l, "HidePinnedUntilAlt"),
                        keep_pinned: clamp(l, "KeepPinnedCount", 0, 0, 5),
                        native_stacks: flag(l, "NativeStacksEnabled"),
                        clock_enabled: flag(l, "ClockEnabled"),
                        clock_layout: clamp(l, "ClockLayout", 0, 0, 2),
                        secondary_time_zone: zone_id(l.get("SecondaryTimeZoneId")),
                        visible_stacks: l
                            .get("VisibleStackIds")
                            .and_then(Value::as_array)
                            .into_iter()
                            .flatten()
                            .filter_map(Value::as_str)
                            .map(guid_key)
                            .collect(),
                    })
                    .collect()
            })
            .unwrap_or_default();
        Self {
            style: clamp(doc, "Style", 0, 0, 5),
            dock_shape: clamp(doc, "DockShape", 0, 0, 1),
            match_start_logo: flag(doc, "MatchStartLogo"),
            color: argb(int(doc, "Color"), 0x4000_0000),
            auto_contrast: flag(doc, "AutoContrast"),
            context_style: flag(doc, "ContextStyle"),
            maximized_style: clamp(doc, "MaximizedStyle", 2, 0, 5),
            app_accent: flag(doc, "AppAccent"),
            app_accent_colors,
            wallpaper_accent: flag(doc, "WallpaperAccent"),
            follow_windows_theme: flag(doc, "FollowWindowsTheme"),
            light_theme_id: text(doc, "LightThemeId", "pearl"),
            dark_theme_id: text(doc, "DarkThemeId", "glass"),
            hide_taskbar: flag(doc, "HideTaskbar"),
            right_modes: modes(doc.get("RightModes")).unwrap_or_else(|| {
                modes_from_legacy(int(doc, "TrayHide").unwrap_or(0), flag(doc, "TrayOnDemand"))
            }),
            hide_pinned_until_alt: flag(doc, "HidePinnedUntilAlt"),
            search_only_with_alt: flag(doc, "SearchOnlyWithAlt"),
            keep_pinned: clamp(doc, "KeepPinnedCount", 0, 0, 5),
            monitor_layouts,
            language: text(doc, "Language", "English"),
            edge_handle: flag(doc, "EdgeHandle"),
            edge_handle_style: clamp(doc, "EdgeHandleStyle", 0, 0, 1),
            wheel_cycle: flag(doc, "WheelCycleWindows"),
            hover_animation: clamp(doc, "HoverAnimation", 0, 0, 3),
            entrance_animation: clamp(doc, "EntranceAnimation", 0, 0, 3),
            entrance_ms: clamp(doc, "EntranceDurationMs", 200, 80, 450),
            shortcuts: shortcuts(doc.get("Shortcuts")),
            focus_lens: flag(doc, "FocusLens"),
            hidden_programs: full_paths(doc.get("HiddenPrograms")),
            presentation_hidden_programs: full_paths(doc.get("PresentationHiddenPrograms")),
            // Settings saved before ClockLayout existed only have ShowDesignClock.
            clock_layout: match int(doc, "ClockLayout").unwrap_or(0) {
                0 if flag(doc, "ShowDesignClock") => 2,
                layout => layout.clamp(0, 2) as u32,
            },
            clock_on_primary_only: flag(doc, "ClockOnPrimaryOnly"),
            secondary_time_zone: zone_id(doc.get("SecondaryTimeZoneId")),
            world_time_zones: {
                let mut zones: Vec<String> = Vec::new();
                let list = doc.get("WorldTimeZoneIds").and_then(Value::as_array);
                for id in list.into_iter().flatten().filter_map(|v| zone_id(Some(v))) {
                    if zones.len() < 2 && !zones.iter().any(|z| z.eq_ignore_ascii_case(&id)) {
                        zones.push(id);
                    }
                }
                zones
            },
            show_media_rail: flag(doc, "ShowMediaRail"),
            app_stacks: AppStacks::parse(doc.get("AppStacks")),
            folder_paths: {
                let mut paths: Vec<String> = Vec::new();
                for p in full_paths(doc.get("FolderStackPaths")) {
                    if paths.len() < 20 && !paths.iter().any(|q| q.eq_ignore_ascii_case(&p)) {
                        paths.push(p);
                    }
                }
                paths
            },
            scenes: objects(doc, "Scenes")
                .map(|scene| (text(scene, "Id", ""), text(scene, "Name", "Scene")))
                .filter(|(id, _)| !id.trim().is_empty())
                .collect(),
            scene_rules: objects(doc, "SceneRules")
                .filter_map(SceneRule::parse)
                .collect(),
            workspaces: objects(doc, "Workspaces").map(Workspace::parse).collect(),
        }
    }

    /// Styled clock on any display.
    pub fn any_clock(&self) -> bool {
        self.clock_layout != 0
            || self
                .monitor_layouts
                .iter()
                .any(|l| l.clock_enabled && l.clock_layout > 0)
    }

    /// The layout for a display, `None` if missing or ambiguous (two layouts with one name).
    pub fn layout_for(&self, device: &str) -> Option<&MonitorLayout> {
        let mut matches = self
            .monitor_layouts
            .iter()
            .filter(|l| l.device_name.eq_ignore_ascii_case(device));
        let first = matches.next()?;
        matches.next().is_none().then_some(first)
    }

    pub fn has_native_overrides(&self) -> bool {
        self.monitor_layouts
            .iter()
            .any(|l| l.appearance || l.native_visibility || l.native_pinned || l.native_stacks)
    }

    pub fn accent_color_for(&self, path: &str) -> Option<u32> {
        self.app_accent_colors
            .iter()
            .find(|(p, _)| p.eq_ignore_ascii_case(path))
            .map(|(_, rgb)| *rgb)
    }
}

/// The objects of an array field.
fn objects<'a>(
    doc: &'a Map<String, Value>,
    key: &str,
) -> impl Iterator<Item = &'a Map<String, Value>> {
    doc.get(key)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_object)
}

/// `ShortcutConfig` with `IsValid`: an invalid set falls back to the defaults as a whole.
fn shortcuts(value: Option<&Value>) -> [Chord; 5] {
    let Some(map) = value.and_then(Value::as_object) else {
        return DEFAULT_SHORTCUTS;
    };
    let mut chords = DEFAULT_SHORTCUTS;
    for (chord, name) in chords.iter_mut().zip(SHORTCUT_NAMES) {
        match map.get(name) {
            // A missing property keeps the class default; null or another type is invalid.
            None => {}
            Some(Value::Object(c)) => {
                let field = |key, default| int(c, key).unwrap_or(default);
                let (Ok(modifiers), Ok(key)) = (
                    u32::try_from(field("Modifiers", 3)),
                    u32::try_from(field("Key", 0)),
                ) else {
                    return DEFAULT_SHORTCUTS;
                };
                *chord = Chord { modifiers, key };
            }
            Some(_) => return DEFAULT_SHORTCUTS,
        }
    }
    let usable = |c: &Chord| {
        matches!(c.modifiers, 3 | 5 | 6)
            && matches!(c.key, 0x41..=0x5A | 0x30..=0x39 | 0x70..=0x7B)
            // Ctrl+Alt+F1-F12 belong to the app folders.
            && !(c.modifiers == 3 && (0x70..=0x7B).contains(&c.key))
    };
    let distinct = chords
        .iter()
        .enumerate()
        .all(|(i, a)| chords.iter().skip(i + 1).all(|b| a != b));
    if chords.iter().all(usable) && distinct {
        chords
    } else {
        DEFAULT_SHORTCUTS
    }
}

/// A non-empty time zone ID string.
fn zone_id(value: Option<&Value>) -> Option<String> {
    value
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|id| !id.is_empty())
        .map(str::to_string)
}

/// String entries that are fully qualified paths (`ProgramHider.Update`).
fn full_paths(value: Option<&Value>) -> Vec<String> {
    value
        .and_then(Value::as_array)
        .map(|list| {
            list.iter()
                .filter_map(Value::as_str)
                .filter(|p| !p.trim().is_empty() && is_fully_qualified(p))
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

/// `Path.IsPathFullyQualified` for the paths this file stores: `C:\...` or `\\server\...`.
fn is_fully_qualified(path: &str) -> bool {
    let bytes = path.as_bytes();
    matches!(bytes, [drive, b':', b'\\' | b'/', ..] if drive.is_ascii_alphabetic())
        || path.starts_with("\\\\")
        || path.starts_with("//")
}

pub fn has_peek(modes: &[u32; 4]) -> bool {
    modes.iter().any(|&m| m == PEEK || m == ALT_ONLY)
}

pub fn has_mouse_peek(modes: &[u32; 4]) -> bool {
    modes.contains(&PEEK)
}

/// `proto::TRAY_*` mask of parts to hide, RightAreaModes.HiddenMask.
pub fn hidden_mask(modes: &[u32; 4], alt_revealed: bool, pointer_revealed: bool) -> u32 {
    let mut mask = 0;
    for (&mode, bit) in modes.iter().zip(RIGHT_BITS) {
        if mode == OFF
            || (mode == PEEK && !alt_revealed && !pointer_revealed)
            || (mode == ALT_ONLY && !alt_revealed)
        {
            mask |= bit;
        }
    }
    if mask & 15 == 15 {
        mask |= 16; // collapse the otherwise empty system tray frame
    }
    mask
}

/// RightAreaModes.ClockVisible: the styled clock follows the clock's mode.
pub fn clock_visible(modes: &[u32; 4], alt_revealed: bool, pointer_revealed: bool) -> bool {
    match modes[0] {
        ALWAYS => true,
        PEEK => alt_revealed || pointer_revealed,
        ALT_ONLY => alt_revealed,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(json: &str) -> Settings {
        Settings::from_document(&parse_document(json).unwrap())
    }

    #[test]
    fn home_indicator_style_is_clamped_and_saved_in_profiles() {
        assert_eq!(parse("{}").edge_handle_style, 0);
        assert_eq!(parse(r#"{"EdgeHandleStyle": 7}"#).edge_handle_style, 1);
        let mut store = Store {
            path: PathBuf::new(),
            doc: Map::new(),
            invalid: false,
            unreadable: false,
            settings: parse("{}"),
        };
        store.set("EdgeHandle", true.into());
        store.set("EdgeHandleStyle", 1.into());
        store.save_profile(0, &[], true);
        store.set("EdgeHandleStyle", 0.into());
        store.apply_profile(0).unwrap();
        assert!(store.settings.edge_handle);
        assert_eq!(store.settings.edge_handle_style, 1);
    }

    #[test]
    fn dock_shape_defaults_and_round_trips_through_scenes_and_profiles() {
        assert_eq!(parse("{}").dock_shape, 0);
        assert_eq!(parse(r#"{"DockShape": 9}"#).dock_shape, 1);
        let mut store = Store {
            path: PathBuf::new(),
            doc: Map::new(),
            invalid: false,
            unreadable: false,
            settings: parse("{}"),
        };
        store.set("DockShape", 1.into());
        let scene = store.capture_scene("Islands", false);
        store.save_profile(0, &[], false);
        store.set("DockShape", 0.into());
        store.apply_scene(&scene).unwrap();
        assert_eq!(store.settings.dock_shape, 1);
        store.set("DockShape", 0.into());
        store.apply_profile(0).unwrap();
        assert_eq!(store.settings.dock_shape, 1);

        let legacy_scene = serde_json::json!({"Version": 1});
        store
            .apply_scene(legacy_scene.as_object().unwrap())
            .unwrap();
        assert_eq!(store.settings.dock_shape, 0);
        assert!(store.value("DockShape").is_none());
        store.set("DockShape", 1.into());
        store.set("Profiles", serde_json::json!([{"Version": 1}, null]));
        store.apply_profile(0).unwrap();
        assert_eq!(store.settings.dock_shape, 0);
        assert!(store.value("DockShape").is_none());
    }

    #[test]
    fn alt_search_survives_scene_and_profile_changes_without_rewriting_legacy_snapshots() {
        assert!(!parse("{}").search_only_with_alt);
        assert!(parse(r#"{"SearchOnlyWithAlt":true}"#).search_only_with_alt);
        let mut store = Store {
            path: PathBuf::new(),
            doc: Map::new(),
            invalid: false,
            unreadable: false,
            settings: parse("{}"),
        };
        store.set("SearchOnlyWithAlt", true.into());
        let scene = store.capture_scene("Quiet", false);
        store.save_profile(0, &[], false);
        store.set("SearchOnlyWithAlt", false.into());
        store.apply_scene(&scene).unwrap();
        assert!(store.settings.search_only_with_alt);
        store.set("SearchOnlyWithAlt", false.into());
        store.apply_profile(0).unwrap();
        assert!(store.settings.search_only_with_alt);

        let legacy_scene = serde_json::json!({"Version": 1});
        store
            .apply_scene(legacy_scene.as_object().unwrap())
            .unwrap();
        assert!(store.settings.search_only_with_alt);
        store.set("Profiles", serde_json::json!([{"Version": 1}, null]));
        store.apply_profile(0).unwrap();
        assert!(store.settings.search_only_with_alt);
    }

    #[test]
    fn start_logo_theme_setting_round_trips_and_old_snapshots_preserve_it() {
        assert!(!parse("{}").match_start_logo);
        assert!(parse(r#"{"MatchStartLogo": true}"#).match_start_logo);
        let mut store = Store {
            path: PathBuf::new(),
            doc: Map::new(),
            invalid: false,
            unreadable: false,
            settings: parse("{}"),
        };
        store.set("MatchStartLogo", true.into());
        let scene = store.capture_scene("Logo", false);
        store.save_profile(0, &[], false);
        store.set("MatchStartLogo", false.into());
        store.apply_scene(&scene).unwrap();
        assert!(store.settings.match_start_logo);
        store.set("MatchStartLogo", false.into());
        store.apply_profile(0).unwrap();
        assert!(store.settings.match_start_logo);
        store
            .apply_scene(serde_json::json!({"Version": 1}).as_object().unwrap())
            .unwrap();
        assert!(store.settings.match_start_logo);
        store.set("MatchStartLogo", true.into());
        store.set("Profiles", serde_json::json!([{"Version": 1}, null]));
        store.apply_profile(0).unwrap();
        assert!(store.settings.match_start_logo);
        store.set("MatchStartLogo", false.into());
        let off = store.capture_scene("Off", false);
        store.set("MatchStartLogo", true.into());
        store.apply_scene(&off).unwrap();
        assert!(!store.settings.match_start_logo);
    }

    #[test]
    fn clock_and_media_fields_follow_csharp() {
        let s = parse(
            r#"{ "ShowDesignClock": true, "SecondaryTimeZoneId": " ", "ShowMediaRail": true,
                 "WorldTimeZoneIds": ["Tokyo Standard Time", "", "tokyo standard time", "UTC", "GMT Standard Time"],
                 "MonitorLayouts": [{ "DeviceName": "X", "ClockEnabled": true, "ClockLayout": 9 }] }"#,
        );
        assert_eq!(s.clock_layout, 2);
        assert_eq!(s.secondary_time_zone, None);
        assert_eq!(s.world_time_zones, ["Tokyo Standard Time", "UTC"]);
        assert!(s.show_media_rail && s.any_clock());
        assert_eq!(s.monitor_layouts[0].clock_layout, 2);
        assert_eq!(
            parse(r#"{ "ClockLayout": 1, "ShowDesignClock": true }"#).clock_layout,
            1
        );
        assert!(!parse("{}").any_clock());
        assert!(clock_visible(&[PEEK, 0, 0, 0], false, true));
        assert!(!clock_visible(&[ALT_ONLY, 0, 0, 0], false, true));
        assert!(!clock_visible(&[OFF, 0, 0, 0], true, true));
    }

    #[test]
    fn app_stacks_follow_app_stack_config() {
        let s = parse(
            r#"{ "AppStacks": { "Enabled": true, "Groups": [
                 { "Id": "6F9619FF-8B86-D011-B42D-00C04FC964FF", "Name": "Web", "ContentMode": 9,
                   "RunningMarkStyle": 7, "ShortcutFunctionKey": 13,
                   "LaunchPaths": ["C:\\Windows\\System32\\dllhost.exe", "C:\\a.exe", "b.exe"],
                   "Members": [ { "AppId": "a", "LaunchPath": "C:\\a.exe" }, { "AppId": " " },
                                { "AppId": "B", "LaunchPath": "C:\\x.txt" } ] },
                 { "Start": 3, "Count": 4 }, { "Start": 4, "Count": 2 }, null ] },
               "FolderStackPaths": ["C:\\A", "c:\\a", "rel", "D:\\B"],
               "MonitorLayouts": [{ "DeviceName": "X", "NativeStacksEnabled": true,
                                    "VisibleStackIds": ["6f9619ff8b86d011b42d00c04fc964ff"] }] }"#,
        );
        let stacks = &s.app_stacks;
        let web = &stacks.groups[0];
        assert_eq!(
            (web.content_mode, web.running_mark, web.shortcut_key),
            (2, 0, 0)
        );
        assert_eq!(web.launch_paths, ["C:\\a.exe"]);
        assert_eq!(web.members.len(), 2);
        assert_eq!(web.members[1].launch_path, None);
        assert_eq!(stacks.identity_mask(), 1);
        // Slot 1 holds 2..5; slot 2 overlaps and is left out.
        assert_eq!(stacks.pack_ranges(), (2 | 4 << 5) << 10);
        assert_eq!(s.folder_paths, ["C:\\A", "D:\\B"]);
        let here = stacks.for_layout(s.layout_for("X"));
        assert!(here.groups[0].enabled && !here.groups[1].enabled);
        assert_eq!(here.identity_mask(), 1);
        assert_eq!(here.pack_ranges(), 0);
        assert_eq!(parse("{}").app_stacks.compact_at, 75);
    }

    #[test]
    fn drops_merge_folders_and_removing_releases_them() {
        let member = |id: &str| StackMember {
            app_id: id.to_string(),
            name: id.to_uppercase(),
            launch_path: Some(format!("C:\\{id}.exe")),
        };
        let mut stacks = AppStacks::default();
        let key = stacks.apply_drop(&member("a"), &member("b")).unwrap();
        assert_eq!(key.len(), 32);
        assert!(stacks.enabled);
        assert_eq!(stacks.groups[0].name, "B + A");
        assert!(stacks.groups[0].open_on_click);
        assert_eq!(stacks.groups[0].launch_paths, ["C:\\b.exe", "C:\\a.exe"]);
        assert!(stacks.apply_drop(&member("A"), &member("b")).is_none());
        stacks.apply_drop(&member("c"), &member("d")).unwrap();
        // Dropping a folder anchor on another folder merges the dropped folder into the target.
        let merged = stacks.apply_drop(&member("c"), &member("a")).unwrap();
        assert_eq!(stacks.groups.len(), 1);
        assert_eq!(stacks.groups[0].key(), merged);
        assert_eq!(stacks.groups[0].members.len(), 4);
        stacks.groups[0].last_used = Some("C".into());
        assert!(stacks.remove_member(0, "c"));
        assert_eq!(stacks.groups[0].last_used, None);
        assert!(stacks.remove_member(0, "a") && stacks.remove_member(0, "b"));
        assert!(stacks.groups.is_empty());
        let value = {
            let mut s = AppStacks::default();
            s.apply_drop(&member("a"), &member("b")).unwrap();
            s.to_value()
        };
        assert_eq!(AppStacks::parse(Some(&value)).groups[0].members.len(), 2);
        assert!(is_safe_launch_path("C:\\Apps\\x.lnk"));
        assert!(!is_safe_launch_path("C:\\Windows\\RuntimeBroker.EXE"));
    }

    #[test]
    fn scene_rules_follow_scene_rule_evaluator() {
        let s = parse(
            r#"{ "SceneRules": [
                 { "SceneId": "night", "StartLocalTime": "22:00:00", "EndLocalTime": "06:30:00", "DaysOfWeek": [5] },
                 { "SceneId": "desk", "MinMonitorCount": 2, "Priority": 1, "MonitorDeviceName": "\\\\.\\DISPLAY2" },
                 { "SceneId": "off", "Enabled": false },
                 { "SceneId": "", "Priority": 9 },
                 { "SceneId": "game", "FullscreenOnly": true, "ForegroundAppPath": "C:\\g.exe", "Priority": 1 } ] }"#,
        );
        assert_eq!(s.scene_rules.len(), 3);
        let one = ["\\\\.\\DISPLAY1".to_string()];
        let two = [one[0].clone(), "\\\\.\\display2".to_string()];
        let at = |weekday, h: u32, m: u32| Moment {
            weekday,
            seconds: h * 3600 + m * 60,
        };
        let pick = |now, monitors: &[String], fg, full| {
            select_rule(&s.scene_rules, now, monitors, fg, full).map(|r| r.scene_id.as_str())
        };
        // Friday 23:00 and, carried over, Saturday 05:00; not Saturday 23:00.
        assert_eq!(pick(at(5, 23, 0), &one, None, false), Some("night"));
        assert_eq!(pick(at(6, 5, 0), &one, None, false), Some("night"));
        assert_eq!(pick(at(6, 23, 0), &one, None, false), None);
        // Priority wins over the earlier rule.
        assert_eq!(pick(at(5, 23, 0), &two, None, false), Some("desk"));
        assert_eq!(
            pick(at(1, 12, 0), &one, Some("c:\\G.exe"), true),
            Some("game")
        );
        assert_eq!(pick(at(1, 12, 0), &one, Some("c:\\G.exe"), false), None);
        // Friday 21:00: next boundary is the start at 22:00.
        assert_eq!(next_boundary(&s.scene_rules, at(5, 21, 0)), Some(3600));
        assert_eq!(
            time_of_day("08:30:15.5000000"),
            Some(8 * 3600 + 30 * 60 + 15)
        );
        assert_eq!(time_of_day("24:00"), None);
    }

    #[test]
    fn scenes_apply_and_capture_like_scene_snapshot() {
        let dir = std::env::temp_dir().join(format!("winbar-scene-{}", std::process::id()));
        let mut store = Store::load(&dir.join("settings.json"));
        store.set(
            "AppStacks",
            serde_json::json!({ "Enabled": false, "Groups": [
                { "Id": "11111111-1111-1111-1111-111111111111", "Enabled": true, "Start": 1, "Count": 2 },
                { "Id": "22222222-2222-2222-2222-222222222222", "Enabled": false, "Start": 4, "Count": 2 } ] }),
        );
        let before = store.capture_scene("Before", true);
        let scene = serde_json::json!({ "Version": 1, "Style": 9, "ClockLayout": 1, "TrayHide": 4,
            "TrayOnDemand": true, "HiddenPrograms": ["C:\\a.exe", "c:\\A.exe", "b.exe"], "AutoHide": true,
            "AppStacksEnabled": true, "VisibleStackIds": ["22222222222222222222222222222222"] });
        let auto_hide = store.apply_scene(scene.as_object().unwrap()).unwrap();
        let s = &store.settings;
        assert!(auto_hide);
        assert_eq!((s.style, s.clock_layout), (5, 1));
        assert_eq!(s.right_modes, [ALWAYS, ALWAYS, PEEK, ALWAYS]);
        assert_eq!(s.hidden_programs, ["C:\\a.exe"]);
        assert!(s.app_stacks.enabled);
        assert!(!s.app_stacks.groups[0].enabled && s.app_stacks.groups[1].enabled);
        assert_eq!(store.apply_scene(&before), Some(true));
        assert_eq!(store.settings.style, 0);
        assert!(store.settings.app_stacks.groups[0].enabled);
        let future = serde_json::json!({ "Version": 2 });
        assert_eq!(store.apply_scene(future.as_object().unwrap()), None);
    }

    #[test]
    fn empty_file_gives_csharp_defaults() {
        let s = parse("{}");
        assert_eq!(s.style, 0);
        assert_eq!(s.color, 0x4000_0000);
        assert_eq!(s.maximized_style, 2);
        assert_eq!(s.right_modes, [ALWAYS; 4]);
        assert_eq!(
            (s.light_theme_id.as_str(), s.dark_theme_id.as_str()),
            ("pearl", "glass")
        );
        assert_eq!(s.language, "English");
    }

    #[test]
    fn shortcuts_fall_back_to_defaults_as_a_set() {
        assert_eq!(parse("{}").shortcuts, DEFAULT_SHORTCUTS);
        let custom = parse(r#"{ "Shortcuts": { "Presentation": { "Modifiers": 5, "Key": 77 } } }"#);
        assert_eq!(
            custom.shortcuts[2],
            Chord {
                modifiers: 5,
                key: 77
            }
        );
        assert_eq!(custom.shortcuts[0], DEFAULT_SHORTCUTS[0]);
        for invalid in [
            r#"{ "Shortcuts": { "OpenSettings": { "Modifiers": 3, "Key": 79 } } }"#, // duplicate of OpenFolders
            r#"{ "Shortcuts": { "OpenSettings": { "Modifiers": 3, "Key": 112 } } }"#, // Ctrl+Alt+F1
            r#"{ "Shortcuts": { "OpenSettings": { "Modifiers": 1, "Key": 65 } } }"#, // Ctrl only
            r#"{ "Shortcuts": { "OpenSettings": null } }"#,
        ] {
            assert_eq!(parse(invalid).shortcuts, DEFAULT_SHORTCUTS, "{invalid}");
        }
    }

    #[test]
    fn hidden_program_lists_keep_only_full_paths() {
        let s = parse(r#"{ "HiddenPrograms": ["C:\\a.exe", "b.exe", " ", 3], "FocusLens": true }"#);
        assert_eq!(s.hidden_programs, ["C:\\a.exe"]);
        assert!(s.presentation_hidden_programs.is_empty() && s.focus_lens);
    }

    #[test]
    fn profiles_round_trip_with_csharp_clamps() {
        let dir = std::env::temp_dir().join(format!("winbar-profile-{}", std::process::id()));
        let mut store = Store::load(&dir.join("settings.json"));
        assert!(store.apply_profile(0).is_none());
        store.set("Style", 4.into());
        store.set("HiddenPrograms", vec!["C:\\x.exe"].into());
        store.save_profile(1, &[("TaskbarAl", 0)], true);
        assert!(store.profile(0).is_none());
        store.set("Style", 0.into());
        store.set("HiddenPrograms", Value::Array(vec![]));
        let extras = store.apply_profile(1).unwrap();
        assert_eq!(store.settings.style, 4);
        assert_eq!(store.settings.hidden_programs, ["C:\\x.exe"]);
        assert_eq!(
            extras,
            ProfileExtras {
                tweaks: vec![("TaskbarAl", 0)],
                auto_hide: true
            }
        );
        store.set(
            "Profiles",
            serde_json::json!([{ "Style": 9, "EntranceDurationMs": 5, "ClockLayout": 1,
                "Tweaks": { "TaskbarGlomLevel": 7, "TaskbarDa": 5, "Unknown": 1 } }]),
        );
        let extras = store.apply_profile(0).unwrap();
        assert_eq!((store.settings.style, store.settings.entrance_ms), (5, 80));
        assert_eq!(store.doc["ShowDesignClock"], true);
        assert_eq!(store.doc["AppStacks"], Value::Null);
        assert_eq!(extras.tweaks, [("TaskbarGlomLevel", 2), ("TaskbarDa", 1)]);
    }

    #[test]
    fn out_of_range_values_are_clamped() {
        let s = parse(
            r#"{ "Style": 9, "MaximizedStyle": 42, "KeepPinnedCount": 99, "RightModes": [9, -1, 2, 3],
                 "HoverAnimation": -3, "EntranceAnimation": 7, "EntranceDurationMs": 5000 }"#,
        );
        assert_eq!(
            (s.hover_animation, s.entrance_animation, s.entrance_ms),
            (0, 3, 450)
        );
        assert_eq!(parse("{}").entrance_ms, 200);
        assert_eq!(s.style, 5);
        assert_eq!(s.maximized_style, 5);
        assert_eq!(s.keep_pinned, 5);
        assert_eq!(s.right_modes, [3, 0, 2, 3]);
    }

    #[test]
    fn signed_color_and_bom_are_read() {
        let s = parse("\u{FEFF}{ \"Color\": -1607843750 }");
        assert_eq!(s.color, 0xA02A405A);
    }

    #[test]
    fn invalid_json_is_rejected() {
        assert!(parse_document("{ not json").is_none());
        assert!(parse_document("[1]").is_none());
    }

    #[test]
    fn legacy_tray_flags_map_to_modes() {
        assert_eq!(parse(r#"{ "TrayHide": 16 }"#).right_modes, [OFF; 4]);
        assert_eq!(
            parse(r#"{ "TrayHide": 5, "TrayOnDemand": true }"#).right_modes,
            [OFF, ALWAYS, PEEK, ALWAYS]
        );
    }

    #[test]
    fn app_accent_colors_keep_only_full_paths() {
        let s =
            parse(r#"{ "AppAccentColors": { "relative.exe": 1, "C:\\Apps\\a.exe": 4294967295 } }"#);
        assert_eq!(
            s.app_accent_colors,
            [("C:\\Apps\\a.exe".to_string(), 0xFF_FFFF)]
        );
        assert_eq!(s.accent_color_for("c:\\apps\\A.EXE"), Some(0xFF_FFFF));
    }

    #[test]
    fn duplicate_layouts_are_ambiguous() {
        let s = parse(
            r#"{ "MonitorLayouts": [ { "DeviceName": "\\\\.\\DISPLAY1" }, { "DeviceName": "\\\\.\\display1" } ] }"#,
        );
        assert!(s.layout_for("\\\\.\\DISPLAY1").is_none());
    }

    #[test]
    fn hidden_mask_matches_right_area_modes() {
        assert_eq!(hidden_mask(&[OFF; 4], false, false), 31);
        assert_eq!(hidden_mask(&[PEEK, 0, 0, 0], false, false), 1);
        assert_eq!(hidden_mask(&[PEEK, 0, 0, 0], true, false), 0);
        assert_eq!(hidden_mask(&[PEEK, 0, 0, 0], false, true), 0);
        assert_eq!(hidden_mask(&[0, ALT_ONLY, 0, 0], false, true), 2);
        assert_eq!(hidden_mask(&[0, ALT_ONLY, 0, 0], true, false), 0);
    }

    /// Settings created by a legacy C# release still survive a Rust theme change.
    #[test]
    fn csharp_settings_survive_a_rust_save() {
        let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tests/fixtures");
        let dir = std::env::temp_dir().join(format!("winbar-compat-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("settings.json");
        std::fs::copy(fixtures.join("csharp-settings.json"), &path).unwrap();
        let mut store = Store::load(&path);
        assert!(!store.invalid);
        store.apply_theme(find_theme("glass").unwrap());
        store.save().unwrap();
        let saved = std::fs::read_to_string(&path).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        if std::env::var("WINBAR_BLESS_FIXTURES").is_ok_and(|v| v == "1") {
            std::fs::write(fixtures.join("rust-saved.json"), &saved).unwrap();
        }
        let expected = std::fs::read_to_string(fixtures.join("rust-saved.json")).unwrap();
        assert_eq!(
            serde_json::from_str::<Value>(&saved).unwrap(),
            serde_json::from_str::<Value>(&expected).unwrap()
        );
    }

    /// fixtures/rust-profile.json: the C# defaults saved as the work profile and applied again.
    /// Preserve the serialized profile form used by legacy C# releases.
    #[test]
    fn rust_profile_matches_legacy_fixture() {
        let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tests/fixtures");
        let dir =
            std::env::temp_dir().join(format!("winbar-profile-compat-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("settings.json");
        std::fs::copy(fixtures.join("csharp-settings.json"), &path).unwrap();
        let mut store = Store::load(&path);
        store.save_profile(0, &[("TaskbarAl", 0), ("TaskbarDa", 1)], false);
        store.apply_profile(0).unwrap();
        store.save().unwrap();
        let saved = std::fs::read_to_string(&path).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        if std::env::var("WINBAR_BLESS_FIXTURES").is_ok_and(|v| v == "1") {
            std::fs::write(fixtures.join("rust-profile.json"), &saved).unwrap();
        }
        let expected = std::fs::read_to_string(fixtures.join("rust-profile.json")).unwrap();
        assert_eq!(
            serde_json::from_str::<Value>(&saved).unwrap(),
            serde_json::from_str::<Value>(&expected).unwrap()
        );
    }

    #[test]
    fn save_keeps_unknown_fields_and_backs_up_invalid_files() {
        let dir = std::env::temp_dir().join(format!("winbar-settings-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("settings.json");
        let original = r#"{"AppStacks":{"Groups":[{"Name":"x"}]},"Style":1,"Language":"Deutsch","Unknown":[1,2]}"#;
        std::fs::write(&path, original).unwrap();
        let mut store = Store::load(&path);
        store.apply_theme(find_theme("glass").unwrap());
        store.save().unwrap();
        let saved: Map<String, Value> =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        let before: Map<String, Value> = serde_json::from_str(original).unwrap();
        for key in ["AppStacks", "Language", "Unknown"] {
            assert_eq!(saved[key], before[key], "{key}");
        }
        assert_eq!(saved["Color"], -1607843750);
        assert_eq!(
            Store::load(&path).theme_match().map(|t| t.id),
            Some("glass")
        );

        std::fs::write(&path, "{ broken").unwrap();
        let mut store = Store::load(&path);
        assert_eq!(store.settings, parse("{}"));
        store.save().unwrap();
        let backups = std::fs::read_dir(&dir)
            .unwrap()
            .filter(|e| {
                e.as_ref()
                    .unwrap()
                    .file_name()
                    .to_string_lossy()
                    .contains("invalid")
            })
            .count();
        assert_eq!(backups, 1);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn theme_packages_round_trip_with_the_csharp_id() {
        let json = r#"{"Version":1,"Name":"Glass","Description":"Shared","Style":4,"Color":-1607843750,"AutoContrast":false,"ContextStyle":true,"MaximizedStyle":2}"#;
        let theme = ThemePackage::import(json).unwrap();
        assert_eq!(theme.color, 0xA02A405A);
        assert_eq!(theme.id(), "shared-c64f55b1cec2");
        assert_eq!(theme.dock_shape, 0);
        assert_eq!(ThemePackage::import(&theme.export()), Some(theme.clone()));
        let islands = ThemePackage {
            dock_shape: 1,
            ..ThemePackage::import(json).unwrap()
        };
        let exported = islands.export();
        assert!(exported.contains("\"Version\": 2"));
        assert!(exported.contains("\"DockShape\": 1"));
        assert_eq!(ThemePackage::import(&exported), Some(islands.clone()));
        assert_ne!(islands.id(), theme.id());
        assert!(
            ThemePackage::import(&exported.replace("\"DockShape\": 1", "\"DockShape\": 9"))
                .is_none()
        );
        // Unknown fields, a wrong version or an empty name are refused.
        assert!(ThemePackage::import(&json.replace("}", r#","Path":"x"}"#)).is_none());
        assert!(ThemePackage::import(&json.replace(r#""Version":1"#, r#""Version":2"#)).is_none());
        assert!(ThemePackage::import(&json.replace("Glass", " ")).is_none());
    }

    #[test]
    fn reads_utf16_and_ansi_settings() {
        let text = r#"{"Style":4}"#;
        let le: Vec<u8> = [0xFF, 0xFE]
            .into_iter()
            .chain(text.encode_utf16().flat_map(u16::to_le_bytes))
            .collect();
        let be: Vec<u8> = [0xFE, 0xFF]
            .into_iter()
            .chain(text.encode_utf16().flat_map(u16::to_be_bytes))
            .collect();
        assert_eq!(decode_text(&le), text);
        assert_eq!(decode_text(&be), text);
        // An ANSI byte from Set-Content does not make the whole file unreadable.
        let ansi = b"{\"Style\":4,\"X\":\"\xE4\"}";
        assert!(parse_document(&decode_text(ansi)).is_some());
    }

    #[test]
    fn full_config_round_trip_preserves_unknown_fields_and_backs_up_current_settings() {
        let dir = std::env::temp_dir().join(format!(
            "winbar-config-roundtrip-{}-{}",
            std::process::id(),
            file_stamp()
        ));
        std::fs::create_dir(&dir).unwrap();
        let source = dir.join("source.json");
        let export = dir.join("winBar-config.json");
        let current = dir.join("settings.json");
        let original = r#"{"Style":99,"Language":"简体中文","SearchOnlyWithAlt":true,"Unknown":{"Future":[1,2]},"Profiles":[{"Version":1,"Name":"Work"}]}"#;
        let previous = r#"{"Style":1,"Language":"Deutsch"}"#;
        std::fs::write(&source, original).unwrap();
        std::fs::write(&current, previous).unwrap();
        assert_eq!(
            Store::load(&source)
                .export_config(&source, true)
                .unwrap_err()
                .kind(),
            io::ErrorKind::InvalidData
        );
        assert_eq!(std::fs::read_to_string(&source).unwrap(), original);
        Store::load(&source).export_config(&export, false).unwrap();
        assert_eq!(
            Store::load(&source)
                .export_config(&export, false)
                .unwrap_err()
                .kind(),
            io::ErrorKind::AlreadyExists
        );
        Store::load(&source).export_config(&export, true).unwrap();
        let exported: Value = serde_json::from_slice(&std::fs::read(&export).unwrap()).unwrap();
        assert_eq!(exported["format"], CONFIG_FORMAT);
        assert_eq!(exported["version"], CONFIG_VERSION);
        assert_eq!(
            exported["settings"]["Unknown"]["Future"],
            serde_json::json!([1, 2])
        );
        let imported = Store::read_config(&export).unwrap();
        assert_eq!(imported.app_version(), env!("CARGO_PKG_VERSION"));
        assert_eq!(imported.settings().style, 5); // validated and clamped on import
        assert_eq!(imported.key_count(), 5);
        assert!(imported.settings().search_only_with_alt);
        let mut store = Store::load(&current);
        let backup = store.apply_config(imported).unwrap().unwrap();
        assert_eq!(std::fs::read_to_string(&backup).unwrap(), previous);
        assert_eq!(store.settings.style, 5);
        assert_eq!(Store::load(&current).settings.style, 5);
        assert!(Store::load(&current).settings.search_only_with_alt);
        assert_eq!(
            store.value("Unknown"),
            Some(&serde_json::json!({"Future":[1,2]}))
        );
        assert_eq!(store.value("Profiles").unwrap()[0]["Name"], "Work");
        for path in [source, export, current, backup] {
            std::fs::remove_file(path).unwrap();
        }
        std::fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn full_config_rejects_profile_and_unknown_versions_without_touching_settings() {
        let dir = std::env::temp_dir().join(format!(
            "winbar-config-invalid-{}-{}",
            std::process::id(),
            file_stamp()
        ));
        std::fs::create_dir(&dir).unwrap();
        let path = dir.join("candidate.json");
        let current = dir.join("settings.json");
        let previous = r#"{"Style":3,"Unknown":true}"#;
        std::fs::write(&current, previous).unwrap();
        for contents in [
            r#"{"Version":1,"Name":"Work","Style":2}"#,
            r#"{"format":"winbar-full-config","version":2,"settings":{"Style":2}}"#,
            r#"{"format":"winbar-full-config","version":1,"settings":[]}"#,
        ] {
            std::fs::write(&path, contents).unwrap();
            assert_eq!(
                Store::read_config(&path).err().unwrap().kind(),
                io::ErrorKind::InvalidData
            );
            assert_eq!(std::fs::read_to_string(&current).unwrap(), previous);
        }
        std::fs::remove_file(path).unwrap();
        std::fs::remove_file(current).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn config_import_limits_untrusted_version_label() {
        let path = std::env::temp_dir().join(format!(
            "winbar-config-version-{}-{}.json",
            std::process::id(),
            file_stamp()
        ));
        let version = format!("v1\r\nScenes: 999\u{202e}{}", "x".repeat(200));
        let config = serde_json::json!({
            "format": CONFIG_FORMAT,
            "version": CONFIG_VERSION,
            "appVersion": version,
            "settings": {}
        });
        std::fs::write(&path, serde_json::to_vec(&config).unwrap()).unwrap();
        let label = Store::read_config(&path).unwrap().app_version().to_string();
        assert!(label.starts_with("v1Scenes999"));
        assert_eq!(label.len(), 64);
        assert!(label.chars().all(|c| c.is_ascii_alphanumeric()));
        std::fs::remove_file(path).unwrap();
    }
}
