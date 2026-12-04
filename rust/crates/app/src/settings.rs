//! `%AppData%\TaskbarTweaker\settings.json`, shared with the C# build.
//!
//! The file stays a JSON document: the typed view below covers only the fields the Rust build
//! uses, and saving writes back the whole document with just the changed keys replaced. Fields
//! the Rust build does not know yet survive untouched. Defaults and clamps follow
//! `Settings.Parse` in Program.cs.

use serde_json::{Map, Value};
use std::path::{Path, PathBuf};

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
    },
];

pub fn find_theme(id: &str) -> Option<&'static Theme> {
    THEMES.iter().find(|t| t.id.eq_ignore_ascii_case(id))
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
}

/// What the Rust core reads from settings.json.
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub style: u32,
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
    pub keep_pinned: u32,
    pub monitor_layouts: Vec<MonitorLayout>,
    pub language: String,
    /// Click-through cue at the screen edge while auto-hide hides the bar.
    pub edge_handle: bool,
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
}

/// The settings document plus its typed view.
pub struct Store {
    path: PathBuf,
    doc: Map<String, Value>,
    /// The file existed but did not parse. It is moved aside before the first save.
    invalid: bool,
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
        let (doc, invalid) = match std::fs::read_to_string(path) {
            Ok(text) => match parse_document(&text) {
                Some(doc) => (doc, false),
                None => (Map::new(), true),
            },
            Err(_) => (Map::new(), false),
        };
        let settings = Settings::from_document(&doc);
        Self {
            path: path.to_path_buf(),
            doc,
            invalid,
            settings,
        }
    }

    /// Changes one top-level field in the document (and nothing else).
    pub fn set(&mut self, key: &str, value: Value) {
        self.doc.insert(key.to_string(), value);
        self.settings = Settings::from_document(&self.doc);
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
        std::fs::write(&temp, text)?;
        std::fs::rename(&temp, &self.path)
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
        let s = &self.settings;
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
                    })
                    .collect()
            })
            .unwrap_or_default();
        Self {
            style: clamp(doc, "Style", 0, 0, 5),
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
            keep_pinned: clamp(doc, "KeepPinnedCount", 0, 0, 5),
            monitor_layouts,
            language: text(doc, "Language", "English"),
            edge_handle: flag(doc, "EdgeHandle"),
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

    /// Counterpart of tests/RustCompatTests.cs: a file written by the C# build, after a Rust theme change.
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
    /// RustCompatTests checks that the C# build reads it back unchanged.
    #[test]
    fn csharp_loads_a_rust_profile() {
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
}
