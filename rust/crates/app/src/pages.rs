//! The settings pages (Program.cs `BuildPages`, the welcome tour, the theme picker and the
//! dialogs for stacks, scenes, monitors, workspaces and shortcuts) as rows for `ui`.
//!
//! Every change goes straight to settings.json and the engine, as in the C# build: there is no
//! OK button. Pages read the live settings each time they are built.

use crate::bindings::*;
use crate::companion::{Companion, HOLM};
use crate::engine::{self, Engine};
use crate::settings::{self, Chord, StackGroup, THEMES, ThemePackage};
use crate::ui::{self, Act, Row, act, choice, slider};
use crate::{ENGINE, Language, win};
use serde_json::{Map, Value, json};
use std::cell::Cell;
use windows_core::PCWSTR;

pub fn text(lang: Language, en: &str, de: &str, ch: &str) -> String {
    tr(lang, en, de, ch)
}

/// Dynamic text cannot be looked up after its values have been inserted into the English key.
pub fn text_dynamic(lang: Language, en: &str, de: &str, ch: &str, zh: &str) -> String {
    if lang == Language::Chinese {
        zh.to_string()
    } else {
        tr(lang, en, de, ch)
    }
}

fn tr(lang: Language, en: &str, de: &str, ch: &str) -> String {
    match lang {
        Language::English => en,
        Language::German => de,
        Language::Swiss => ch,
        Language::Chinese => crate::zh_cn::text(en),
    }
    .to_string()
}

pub fn title(lang: Language) -> String {
    tr(
        lang,
        "winBar · Settings",
        "winBar · Einstellungen",
        "winBar · Iistellige",
    )
}

const PAGES: [(&str, &str, &str); 15] = [
    ("Welcome", "Willkommen", "Willkomme"),
    ("Appearance", "Aussehen", "Uussehe"),
    ("Behavior", "Verhalten", "Verhalte"),
    ("Animations", "Animationen", "Animatione"),
    ("Clock and media", "Uhr und Medien", "Uhr und Medie"),
    ("Apps", "Apps", "Apps"),
    ("App folders", "App-Ordner", "App-Ordner"),
    ("Taskbar items", "Elemente", "Elemänt"),
    ("Right area", "Rechter Bereich", "Rächte Bereich"),
    ("Profiles", "Profile", "Profil"),
    ("Scenes", "Szenen", "Szene"),
    ("Monitors", "Monitore", "Monitore"),
    ("Workspaces", "Arbeitsbereiche", "Arbetsbriich"),
    ("Actions", "Aktionen", "Aktione"),
    ("Updates", "Updates", "Updates"),
];

pub const APPEARANCE: usize = 1;

pub fn count() -> usize {
    PAGES.len()
}

pub fn names(lang: Language) -> Vec<String> {
    PAGES
        .iter()
        .map(|&(en, de, ch)| tr(lang, en, de, ch))
        .collect()
}

pub fn build(page: usize, lang: Language) -> Vec<Row> {
    build_with_mode(page, lang, false)
}

fn build_with_mode(page: usize, lang: Language, search_mode: bool) -> Vec<Row> {
    ENGINE.with_borrow(|e| {
        let Some(e) = e.as_ref() else {
            return Vec::new();
        };
        let mut rows = vec![Row::Header(
            PAGES
                .get(page)
                .map(|&(en, de, ch)| tr(lang, en, de, ch))
                .unwrap_or_default(),
        )];
        let p = Page {
            e,
            lang,
            search_mode,
        };
        rows.extend(match page {
            0 => p.welcome(),
            1 => p.appearance(),
            2 => p.behavior(),
            3 => p.animations(),
            4 => p.clock(),
            5 => p.apps(),
            6 => p.folders(),
            7 => p.items(),
            8 => p.right_area(),
            9 => p.profiles(),
            10 => p.scenes(),
            11 => p.monitors(),
            12 => p.workspaces(),
            13 => p.actions(),
            _ => p.updates(),
        });
        rows
    })
}

/// A lazy search index of labels and help text, built only when the user searches.
pub fn search_text(page: usize, lang: Language) -> String {
    let mut parts = Vec::new();
    for row in build_with_mode(page, lang, true) {
        match row {
            Row::Header(text) | Row::Section(text) | Row::Hint(text) | Row::ChoiceHint(text) => {
                parts.push(text)
            }
            Row::TaskbarPreview { .. } => {}
            Row::Check { label, .. } | Row::Field { label, .. } | Row::Slider { label, .. } => {
                parts.push(label)
            }
            Row::Choice { label, lists, .. } => {
                parts.push(label);
                for (options, _, _) in lists {
                    parts.extend(options);
                }
            }
            Row::Buttons(buttons) => parts.extend(buttons.into_iter().map(|(label, _)| label)),
            Row::Item { label, buttons } => {
                parts.push(label);
                parts.extend(buttons.into_iter().map(|(label, _)| label));
            }
        }
    }
    // Include only names already stored by winBar. Enumerating all Windows time zones or
    // connected displays here would make the first search keystroke block the UI thread.
    ENGINE.with_borrow(|engine| {
        if let Some(engine) = engine.as_ref() {
            let settings = &engine.store.settings;
            match page {
                4 => {
                    parts.extend(settings.secondary_time_zone.iter().cloned());
                    parts.extend(settings.world_time_zones.iter().cloned());
                    parts.extend(
                        settings
                            .monitor_layouts
                            .iter()
                            .filter_map(|layout| layout.secondary_time_zone.clone()),
                    );
                }
                11 => parts.extend(
                    settings
                        .monitor_layouts
                        .iter()
                        .map(|layout| layout.device_name.clone()),
                ),
                _ => {}
            }
        }
    });
    parts.join(" ").to_lowercase()
}

/// Changes settings, saves and lets the engine apply them.
fn save(shell: HWND, change: impl FnOnce(&mut Engine)) {
    crate::change_settings(shell, |e| {
        change(e);
        let _ = e.store.save();
    });
}

fn set(key: &'static str) -> Act {
    act(move |shell, v| save(shell, |e| e.store.set(key, Value::from(v))))
}

fn set_flag(key: &'static str) -> Act {
    act(move |shell, v| save(shell, |e| e.store.set(key, Value::from(v != 0))))
}

fn check(label: String, on: bool, act: Act) -> Row {
    Row::Check {
        label,
        on,
        enabled: true,
        act,
    }
}

fn check_if(label: String, on: bool, enabled: bool, act: Act) -> Row {
    Row::Check {
        label,
        on,
        enabled,
        act,
    }
}

fn button(label: String, act: Act) -> Row {
    Row::Buttons(vec![(label, act)])
}

// ---- dialogs ----

fn message(text: &str, flags: u32) -> i32 {
    let (text, caption) = (win::wide(text), win::wide("winBar"));
    unsafe {
        MessageBoxW(
            ui::owner(),
            PCWSTR(text.as_ptr()),
            PCWSTR(caption.as_ptr()),
            flags,
        )
    }
}

fn confirm(text: &str) -> bool {
    message(text, 0x4 | 0x20) == 6 // MB_YESNO | MB_ICONQUESTION, IDYES
}

fn inform(text: &str) {
    message(text, 0x40); // MB_ICONINFORMATION
}

fn filter(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0, 0]).collect()
}

fn file_dialog(save: bool, filter_text: &str, extension: &str, name: &str) -> Option<String> {
    let filter = filter(filter_text);
    let ext = win::wide(extension);
    let mut file = [0u16; 520];
    for (slot, c) in file.iter_mut().zip(name.encode_utf16().take(200)) {
        *slot = c;
    }
    let mut dialog = OPENFILENAMEW {
        lStructSize: size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: ui::owner(),
        lpstrFilter: PCWSTR(filter.as_ptr()),
        lpstrFile: windows_core::PWSTR(file.as_mut_ptr()),
        nMaxFile: file.len() as u32,
        lpstrDefExt: PCWSTR(ext.as_ptr()),
        // OFN_OVERWRITEPROMPT | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR, or OFN_FILEMUSTEXIST to open
        Flags: if save {
            0x2 | 0x800 | 0x8
        } else {
            0x1000 | 0x800 | 0x8
        },
        ..Default::default()
    };
    let chosen = unsafe {
        if save {
            GetSaveFileNameW(&mut dialog)
        } else {
            GetOpenFileNameW(&mut dialog)
        }
    };
    chosen.as_bool().then(|| win::from_wide(&file))
}

fn read_small(path: &str, limit: u64) -> Option<String> {
    let size = std::fs::metadata(path).ok()?.len();
    (size <= limit)
        .then(|| std::fs::read_to_string(path).ok())
        .flatten()
}

fn pick_color(argb: u32) -> Option<u32> {
    let rgb = |c: u32| ((c & 0xFF) << 16) | (c & 0xFF00) | ((c >> 16) & 0xFF);
    let mut custom = [0u32; 16];
    let mut dialog = CHOOSECOLORW {
        lStructSize: size_of::<CHOOSECOLORW>() as u32,
        hwndOwner: ui::owner(),
        rgbResult: rgb(argb),
        lpCustColors: custom.as_mut_ptr(),
        Flags: 0x1 | 0x2, // CC_RGBINIT | CC_FULLOPEN
        ..Default::default()
    };
    // COLORREF is 0x00BBGGRR; the alpha byte stays as it was.
    unsafe { ChooseColorW(&mut dialog) }
        .as_bool()
        .then(|| (argb & 0xFF00_0000) | rgb(dialog.rgbResult))
}

fn pick_folder(title: &str) -> Option<String> {
    let title = win::wide(title);
    let mut info = BROWSEINFOW {
        hwndOwner: ui::owner(),
        lpszTitle: PCWSTR(title.as_ptr()),
        ulFlags: 0x1 | 0x40, // BIF_RETURNONLYFSDIRS | BIF_NEWDIALOGSTYLE
        ..Default::default()
    };
    unsafe {
        let list = SHBrowseForFolderW(&mut info);
        if list.is_null() {
            return None;
        }
        let mut path = [0u16; 260];
        let ok = SHGetPathFromIDListW(list, windows_core::PWSTR(path.as_mut_ptr())).as_bool();
        CoTaskMemFree(list as *mut core::ffi::c_void);
        ok.then(|| win::from_wide(&path))
    }
}

fn shell_open(target: &str) {
    let (verb, target) = (win::wide("open"), win::wide(target));
    unsafe {
        let _ = ShellExecuteW(
            core::ptr::null_mut(),
            PCWSTR(verb.as_ptr()),
            PCWSTR(target.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            1,
        );
    }
}

fn restart_explorer(lang: Language) {
    if !confirm(&tr(
        lang,
        "Restart Explorer now? All File Explorer windows close.",
        "Explorer jetzt neu starten? Alle Datei-Explorer-Fenster werden geschlossen.",
        "Explorer jetzt neu starte? Alli Datei-Explorer-Fänschter gönd zue.",
    )) {
        return;
    }
    use std::os::windows::process::CommandExt;
    const NO_WINDOW: u32 = 0x0800_0000;
    let _ = std::process::Command::new("taskkill")
        .args(["/f", "/im", "explorer.exe"])
        .creation_flags(NO_WINDOW)
        .status();
    let windows = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
    let _ = std::process::Command::new(format!(r"{windows}\explorer.exe")).spawn();
}

// ---- shared texts ----

fn style_names(lang: Language) -> Vec<String> {
    vec![
        tr(lang, "Windows default", "Standard", "Standard"),
        tr(
            lang,
            "Fully transparent",
            "Komplett transparent",
            "Komplett transparänt",
        ),
        tr(lang, "Tinted color", "Farbe (getönt)", "Farb (tönt)"),
        tr(lang, "Blur", "Blur", "Blur"),
        tr(lang, "Acrylic", "Acrylic", "Acrylic"),
        tr(
            lang,
            "Clarity (adapts to contrast)",
            "Kontrast-Transparent",
            "Kontrascht-Transparänt",
        ),
    ]
}

fn modifier_text(modifiers: u32, lang: Language) -> String {
    match modifiers {
        5 => tr(lang, "Ctrl+Shift", "Strg+Umschalt", "Strg+Umschalt"),
        6 => tr(lang, "Alt+Shift", "Alt+Umschalt", "Alt+Umschalt"),
        _ => tr(lang, "Ctrl+Alt", "Strg+Alt", "Strg+Alt"),
    }
}

fn chord_text(chord: Chord, lang: Language) -> String {
    format!(
        "{}+{}",
        modifier_text(chord.modifiers, lang),
        key_name(chord.key)
    )
}

/// A–Z, 0–9, F1–F12: the keys a winBar shortcut may use.
const SHORTCUT_KEYS: [u32; 48] = {
    let mut keys = [0u32; 48];
    let mut i = 0;
    while i < 26 {
        keys[i] = 0x41 + i as u32;
        i += 1;
    }
    while i < 36 {
        keys[i] = 0x30 + (i - 26) as u32;
        i += 1;
    }
    while i < 48 {
        keys[i] = 0x70 + (i - 36) as u32;
        i += 1;
    }
    keys
};

fn key_name(key: u32) -> String {
    match key {
        0x70..=0x7B => format!("F{}", key - 0x6F),
        _ => char::from_u32(key).map(String::from).unwrap_or_default(),
    }
}

fn shared_themes(e: &Engine) -> Vec<ThemePackage> {
    e.store
        .value("SharedThemes")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .filter_map(ThemePackage::import)
        .take(16)
        .collect()
}

fn apply_package(e: &mut Engine, p: &ThemePackage) {
    let store = &mut e.store;
    store.set("Style", p.style.into());
    store.set("DockShape", p.dock_shape.into());
    store.set("Color", (p.color as i32).into());
    store.set("AutoContrast", p.auto_contrast.into());
    store.set("AppAccent", false.into());
    store.set("WallpaperAccent", false.into());
    store.set("ContextStyle", p.context_style.into());
    store.set("MaximizedStyle", p.maximized_style.into());
    store.set("FollowWindowsTheme", false.into());
}

fn set_color(e: &mut Engine, argb: u32) {
    let color = if e.store.settings.style == 4 {
        engine::ensure_acrylic_color(argb)
    } else {
        argb
    };
    e.store.set("Color", (color as i32).into());
}

fn opacity_color(color: u32, percent: i64) -> u32 {
    let alpha = (percent.clamp(0, 100) as u32 * 255 + 50) / 100;
    (alpha << 24) | (color & 0xFF_FFFF)
}

fn clear_accents(e: &mut Engine) {
    for key in [
        "AutoContrast",
        "WallpaperAccent",
        "AppAccent",
        "FollowWindowsTheme",
    ] {
        e.store.set(key, false.into());
    }
}

/// Full EXE paths of open apps and of every app already on a list, by file name.
fn app_paths(e: &Engine) -> Vec<String> {
    let own = std::env::current_exe()
        .map(|p| p.display().to_string())
        .unwrap_or_default();
    let s = &e.store.settings;
    let mut paths: Vec<String> = Vec::new();
    let candidates = crate::cycle::app_windows()
        .into_iter()
        .map(|w| w.path)
        .chain(s.hidden_programs.iter().cloned())
        .chain(s.presentation_hidden_programs.iter().cloned());
    for path in candidates {
        if !path.is_empty()
            && !path.eq_ignore_ascii_case(&own)
            && !paths.iter().any(|p| p.eq_ignore_ascii_case(&path))
        {
            paths.push(path);
        }
    }
    paths.sort_by_key(|p| file_name(p).to_lowercase());
    paths
}

fn file_name(path: &str) -> &str {
    path.rsplit('\\').next().unwrap_or(path)
}

fn toggle_path(key: &'static str, path: String) -> Act {
    act(move |shell, on| {
        save(shell, |e| {
            let s = &e.store.settings;
            let mut list = if key == "HiddenPrograms" {
                s.hidden_programs.clone()
            } else {
                s.presentation_hidden_programs.clone()
            };
            list.retain(|p| !p.eq_ignore_ascii_case(&path));
            if on != 0 {
                list.push(path.clone());
            }
            e.store.set(key, list.into());
        })
    })
}

fn edit_group(id: String, change: impl Fn(&mut StackGroup) + 'static) -> Act {
    act(move |shell, _| {
        save(shell, |e| {
            let mut stacks = e.store.settings.app_stacks.clone();
            if let Some(group) = stacks.groups.iter_mut().find(|g| g.id == id) {
                change(group);
                e.store.set_stacks(&stacks, None);
            }
        })
    })
}

/// Changes one display's layout, creating it from the current settings like `MonitorLayout.Capture`.
fn edit_layout(device: String, change: impl Fn(&mut Map<String, Value>, i64) + 'static) -> Act {
    act(move |shell, v| {
        save(shell, |e| {
            let s = &e.store.settings;
            let mut layouts: Vec<Value> = e
                .store
                .value("MonitorLayouts")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            let found = layouts.iter().position(|l| {
                l.get("DeviceName")
                    .and_then(Value::as_str)
                    .is_some_and(|d| d.eq_ignore_ascii_case(&device))
            });
            let index = found.unwrap_or_else(|| {
                let groups: Vec<String> = s.app_stacks.groups.iter().map(|g| g.key()).collect();
                layouts.push(json!({
                    "Version": 1,
                    "DeviceName": device,
                    "AppearanceEnabled": false,
                    "Style": s.style,
                    "Color": s.color as i32,
                    "AutoContrast": s.auto_contrast,
                    "AppAccent": s.app_accent,
                    "ContextStyle": s.context_style,
                    "MaximizedStyle": s.maximized_style,
                    "ClockEnabled": false,
                    "ClockLayout": s.clock_layout,
                    "SecondaryTimeZoneId": s.secondary_time_zone,
                    "NativeVisibilityEnabled": false,
                    "RightModes": s.right_modes,
                    "NativeStacksEnabled": false,
                    "VisibleStackIds": groups,
                    "NativePinnedEnabled": false,
                    "HidePinnedUntilAlt": s.hide_pinned_until_alt,
                    "KeepPinnedCount": s.keep_pinned,
                }));
                layouts.len() - 1
            });
            if let Some(layout) = layouts.get_mut(index).and_then(Value::as_object_mut) {
                change(layout, v);
            }
            e.store.set("MonitorLayouts", layouts.into());
        })
    })
}

/// Right-area option order in the dropdown, as mode values: always, Alt or pointer, Alt only, off.
const RIGHT_ORDER: [u32; 4] = [0, 1, 3, 2];

fn right_options(lang: Language) -> Vec<String> {
    vec![
        tr(lang, "Always visible", "Immer sichtbar", "Immer sichtbar"),
        tr(
            lang,
            "With Alt or a nearby pointer",
            "Bei Alt oder Mausnähe",
            "Bi Alt oder Muus i de Nöchi",
        ),
        tr(lang, "Only with Alt", "Nur mit Alt", "Nur mit Alt"),
        tr(lang, "Off", "Aus", "Us"),
    ]
}

fn right_parts(lang: Language) -> [String; 4] {
    [
        tr(lang, "Clock", "Uhr", "Uhr"),
        tr(
            lang,
            "Quick Settings (network, sound, battery)",
            "Schnelleinstellungen (Netz, Ton, Akku)",
            "Schnelliistellige (Netz, Ton, Akku)",
        ),
        tr(lang, "Tray icons", "Tray-Symbole", "Tray-Symbol"),
        tr(lang, "Language indicator", "Sprachanzeige", "Spraachaazeig"),
    ]
}

fn clock_options(lang: Language) -> Vec<String> {
    vec![
        tr(lang, "Off", "Aus", "Us"),
        tr(lang, "Time only", "Nur Uhrzeit", "Nur Ziit"),
        tr(lang, "Time and date", "Uhrzeit und Datum", "Ziit und Datum"),
    ]
}

fn pinned_options(lang: Language) -> Vec<String> {
    let mut options = vec![tr(lang, "None", "Keine", "Keini")];
    for n in 1..=5 {
        options.push(match (lang, n) {
            (Language::English, 1) => "First icon".into(),
            (Language::English, _) => format!("First {n} icons"),
            (Language::German, 1) => "Erstes Symbol".into(),
            (Language::German, _) => format!("Erste {n} Symbole"),
            (Language::Swiss, 1) => "Erschts Symbol".into(),
            (Language::Swiss, _) => format!("Erschti {n} Symbol"),
            (Language::Chinese, _) => format!("前 {n} 个图标"),
        });
    }
    options
}

const SPEEDS: [u32; 9] = [450, 400, 350, 300, 250, 200, 160, 120, 80];
const DAYS: [(&str, &str, &str); 7] = [
    ("Sun", "So", "Sunntig"),
    ("Mon", "Mo", "Mäntig"),
    ("Tue", "Di", "Ziistig"),
    ("Wed", "Mi", "Mittwuch"),
    ("Thu", "Do", "Dunschtig"),
    ("Fri", "Fr", "Friitig"),
    ("Sat", "Sa", "Samschtig"),
];

thread_local! {
    /// The new scene rule being put together: scene and day choice.
    static DRAFT: Cell<(usize, usize)> = const { Cell::new((0, 0)) };
}

struct Page<'a> {
    e: &'a Engine,
    lang: Language,
    /// Search reads settings and labels only; it must not enumerate windows or the time-zone catalog.
    search_mode: bool,
}

/// A search result needs its setting label, not a live system value. Keep external reads out of
/// the first keystroke, which builds the index on the settings window's UI thread.
fn live_value<T>(search_mode: bool, search_value: T, read: impl FnOnce() -> T) -> T {
    if search_mode { search_value } else { read() }
}

fn language_option_index(setting: &str) -> usize {
    match setting.trim() {
        "Deutsch" | "German" => 1,
        "Schwiizerdütsch" | "Swiss German" => 2,
        "简体中文" | "Chinese (Simplified)" | "zh-CN" => 3,
        "System" => 4,
        _ => 0,
    }
}

impl Page<'_> {
    fn l(&self, en: &str, de: &str, ch: &str) -> String {
        tr(self.lang, en, de, ch)
    }

    fn standard_style_hint(&self) -> String {
        self.l(
            "Colors and glass effects are saved for Standard. Switch Shape to Standard to edit them.",
            "Farben und Glaseffekte bleiben für Standard gespeichert. Wähle unter Form Standard, um sie zu ändern.",
            "Farbe und Glas-Effäkt bliibed für Standard gspeicheret. Wähl under Form Standard zum Ändere.",
        )
    }

    fn l_dynamic(&self, en: &str, de: &str, ch: &str, zh: &str) -> String {
        text_dynamic(self.lang, en, de, ch, zh)
    }

    fn theme_choice(&self, enabled: bool) -> Row {
        let s = &self.e.store.settings;
        let shared = shared_themes(self.e);
        let mut options: Vec<String> = THEMES.iter().map(|t| t.name.to_string()).collect();
        options.extend(shared.iter().map(|t| t.name.clone()));
        let built_in = s
            .theme()
            .and_then(|t| THEMES.iter().position(|x| x.id == t.id));
        let imported = shared
            .iter()
            .position(|t| t.matches(s))
            .map(|i| i + THEMES.len());
        let current = if s.dock_shape == 0 {
            built_in.or(imported)
        } else {
            imported.or(built_in)
        };
        let index = current.unwrap_or_else(|| {
            options.push(self.l("Custom", "Eigenes", "Eigets"));
            options.len() - 1
        });
        choice(
            self.l("Theme", "Design", "Design"),
            options,
            index,
            enabled,
            act(move |shell, i| {
                let i = i as usize;
                save(shell, |e| {
                    if let Some(theme) = THEMES.get(i) {
                        e.store.apply_theme(theme);
                        e.store.set("FollowWindowsTheme", false.into());
                    } else if let Some(p) = shared.get(i - THEMES.len()) {
                        apply_package(e, p);
                    }
                })
            }),
        )
    }

    fn welcome(&self) -> Vec<Row> {
        let s = &self.e.store.settings;
        let lang = self.lang;
        vec![
            Row::Hint(self.l(
                "winBar styles the Windows taskbar and adds small tools around it. Every change here applies at once and is saved automatically.",
                "winBar gestaltet die Windows-Taskleiste und ergänzt kleine Werkzeuge. Jede Änderung hier wirkt sofort und wird automatisch gespeichert.",
                "winBar gstaltet d Windows-Taskleischte und ergänzt chlini Wärchzüüg. Jedi Änderig da wirkt sofort und wird automatisch gspeicheret.",
            )),
            Row::Section(self.l("1. Pick a look", "1. Look auswählen", "1. Look uswähle")),
            if s.dock_shape == 0 {
                self.theme_choice(true)
            } else {
                Row::Hint(self.standard_style_hint())
            },
            Row::Section(self.l("2. Tidy the right side", "2. Rechte Seite aufräumen", "2. Rächti Siite ufruume")),
            Row::Hint(self.l(
                "Hide the clock, tray icons or Quick Settings until you hold Alt. Choose this on the Right area page.",
                "Blende Uhr, Tray-Symbole oder Schnelleinstellungen aus, bis du Alt hältst. Das wählst du auf der Seite Rechter Bereich.",
                "Blend Uhr, Tray-Symbol oder Schnelliistellige us, bis du Alt hebsch. Das wählsch uf de Siite Rächte Bereich.",
            )),
            Row::Section(self.l("3. Keyboard shortcuts", "3. Tastenkürzel", "3. Taschtekürzel")),
            Row::Hint(format!(
                "{}: {}\n{}: {}\n{}: {}",
                chord_text(s.shortcuts[0], lang),
                self.l("these settings", "diese Einstellungen", "die Iistellige"),
                chord_text(s.shortcuts[1], lang),
                self.l("folder shelf", "Ordnerstapel", "Ordnerstapel"),
                chord_text(s.shortcuts[2], lang),
                self.l("presentation mode", "Präsentationsmodus", "Präsentationsmodus"),
            )),
            Row::Section(self.l("4. winBar stays in the tray", "4. winBar bleibt im Tray", "4. winBar blibt im Tray")),
            Row::Hint(self.l(
                "Close this window at any time. winBar keeps running in the notification area: right-click its icon for themes, scenes and workspaces, or click it to come back here.",
                "Schließe dieses Fenster jederzeit. winBar läuft im Infobereich weiter: Rechtsklick auf das Symbol für Designs, Szenen und Arbeitsbereiche, Klick führt hierher zurück.",
                "Mach das Fänschter jederziit zue. winBar lauft im Infobereich wiiter: Rächtsklick ufs Symbol für Designs, Szene und Arbetsbriich, Klick bringt di wieder do here.",
            )),
            button(
                self.l("Get started", "Loslegen", "Los gahts"),
                act(|shell, _| {
                    save(shell, |e| e.store.set("WelcomeSeen", true.into()));
                    ui::show_page(APPEARANCE);
                }),
            ),
        ]
    }

    fn appearance(&self) -> Vec<Row> {
        let s = &self.e.store.settings;
        let lang = self.lang;
        let follow = s.follow_windows_theme;
        let standard = s.dock_shape == 0;
        let theme_ids = |id: &str| THEMES.iter().position(|t| t.id.eq_ignore_ascii_case(id));
        let names: Vec<String> = THEMES.iter().map(|t| t.name.to_string()).collect();
        let pick = |key: &'static str| {
            act(move |shell, i| {
                if let Some(theme) = THEMES.get(i as usize) {
                    save(shell, |e| {
                        e.store.set(key, theme.id.into());
                        e.sync_windows_theme(true);
                    });
                }
            })
        };
        let mut rows = vec![
            Row::Section(self.l("Taskbar shape", "Taskleistenform", "Taskleischteform")),
            Row::TaskbarPreview {
                dock_shape: s.dock_shape,
            },
            choice(
                self.l("Shape", "Form", "Form"),
                vec![
                    self.l(
                        "Standard taskbar",
                        "Standard-Taskleiste",
                        "Standard-Taskleischte",
                    ),
                    self.l("Edge Islands", "Randinseln", "Randinslä"),
                ],
                s.dock_shape as usize,
                true,
                act(|shell, shape| save(shell, |e| e.store.set("DockShape", shape.into()))),
            ),
            Row::ChoiceHint(if s.dock_shape == 1 {
                self.l(
                    "Apps and system icons sit in separate black islands at the bottom edge. Your Standard colors stay saved.",
                    "Apps und Systemsymbole liegen in getrennten schwarzen Inseln am unteren Rand. Deine Farben für Standard bleiben gespeichert.",
                    "Apps und Systemsymbol ligged in trenntne schwarze Inslä am untere Rand. Dini Farbe für Standard bliibed gspeicheret.",
                )
            } else {
                self.l(
                    "Standard uses your chosen theme, color and opacity.",
                    "Standard nutzt dein gewähltes Design, deine Farbe und Deckkraft.",
                    "Standard brucht dis gwählts Design, dini Farb und Deckchraft.",
                )
            }),
            check(
                self.l(
                    "Keep the Windows logo readable",
                    "Windows-Logo gut lesbar halten",
                    "Windows-Logo guet läsbar bhalte",
                ),
                s.match_start_logo,
                set_flag("MatchStartLogo"),
            ),
        ];
        if standard || self.search_mode {
            rows.extend([
                Row::Section(self.l("Themes", "Designs", "Designs")),
                self.theme_choice(standard),
                check_if(
                    self.l(
                        "Follow Windows light and dark mode",
                        "Hellen und dunklen Windows-Modus übernehmen",
                        "Hälle und dunkle Windows-Modus übernäh",
                    ),
                    follow,
                    standard,
                    act(|shell, on| {
                        save(shell, |e| {
                            e.store.set("FollowWindowsTheme", (on != 0).into());
                            e.sync_windows_theme(true);
                        })
                    }),
                ),
            ]);
            if follow || self.search_mode {
                rows.extend([
                    choice(
                        self.l(
                            "Theme in light mode",
                            "Design im hellen Modus",
                            "Design im hälle Modus",
                        ),
                        names.clone(),
                        theme_ids(&s.light_theme_id).unwrap_or(0),
                        follow && standard,
                        pick("LightThemeId"),
                    ),
                    choice(
                        self.l(
                            "Theme in dark mode",
                            "Design im dunklen Modus",
                            "Design im dunkle Modus",
                        ),
                        names,
                        theme_ids(&s.dark_theme_id).unwrap_or(1),
                        follow && standard,
                        pick("DarkThemeId"),
                    ),
                ]);
            }
        }
        if standard {
            rows.extend([
                Row::Section(self.l("Style and color", "Stil und Farbe", "Stil und Farb")),
                choice(
                    self.l("Taskbar style", "Taskleisten-Stil", "Taskleischte-Stil"),
                    style_names(lang),
                    s.style as usize,
                    true,
                    act(|shell, v| {
                        save(shell, |e| {
                            e.store.set("Style", v.into());
                            let color = e.store.settings.color;
                            set_color(e, color);
                        })
                    }),
                ),
                Row::ChoiceHint(match s.style {
                    0 => self.l("The taskbar looks as Windows draws it.", "Die Taskleiste sieht aus, wie Windows sie zeichnet.", "D Taskleischte gseht us, wie Windows sie zeichnet."),
                    1 => self.l("No background at all: the wallpaper shows through.", "Kein Hintergrund: das Hintergrundbild scheint durch.", "Kei Hintergrund: s Hintergrundbild schiint dure."),
                    2 => self.l("A flat color with your opacity.", "Eine flache Farbe mit deiner Deckkraft.", "E flachi Farb mit dinere Deckchraft."),
                    3 => self.l("Blurs what is behind the taskbar, tinted with your color.", "Verwischt, was hinter der Taskleiste liegt, mit deiner Farbe getönt.", "Verwüscht, was hinder de Taskleischte isch, mit dinere Farb tönt."),
                    4 => self.l("Frosted glass like Windows menus, tinted with your color.", "Milchglas wie in Windows-Menüs, mit deiner Farbe getönt.", "Milchglas wie i de Windows-Menüs, mit dinere Farb tönt."),
                    _ => self.l("Transparent, with a contrast layer that follows the wallpaper so icons stay readable.", "Transparent, mit einer Kontrastschicht nach dem Hintergrundbild, damit Symbole lesbar bleiben.", "Transparänt, mit ere Kontrascht-Schicht nach em Hintergrundbild, damit d Symbol läsbar bliibet."),
                }),
            ]);
            let main_tinted = (2..=4).contains(&s.style);
            let tinted = main_tinted || (s.context_style && (2..=4).contains(&s.maximized_style));
            if tinted && !main_tinted {
                rows.push(Row::Hint(self.l(
                    "These color controls apply while a window is maximized.",
                    "Diese Farbregler gelten, solange ein Fenster maximiert ist.",
                    "Die Farbregler gälted, solang es Fänschter maximiert isch.",
                )));
            }
            let automatic = s.auto_contrast || s.wallpaper_accent || s.app_accent;
            if tinted && !automatic {
                rows.push(Row::Item {
                    label: self.l("Color", "Farbe", "Farb"),
                    buttons: vec![(
                        format!(
                            "#{:06X} · {}",
                            s.color & 0xFF_FFFF,
                            self.l("change…", "ändern…", "ändere…")
                        ),
                        act(|shell, _| {
                            let current =
                                ENGINE.with_borrow(|e| e.as_ref().map(|e| e.store.settings.color));
                            if let Some(color) = current.and_then(pick_color) {
                                save(shell, |e| set_color(e, color));
                            }
                        }),
                    )],
                });
            } else if tinted {
                rows.push(Row::Hint(self.l(
                    "The color is chosen automatically while a tint below is on.",
                    "Die Farbe wird automatisch gewählt, solange unten eine Tönung aktiv ist.",
                    "D Farb wird automatisch gwählt, solang unde e Tönig aa isch.",
                )));
            }
            if !tinted {
                rows.push(Row::Hint(self.l(
                    "Color and tint controls appear with Tinted color, Blur or Acrylic, including when used for maximized windows.",
                    "Farbe und Tönung erscheinen bei Farbe (getönt), Blur oder Acrylic, auch als Stil für maximierte Fenster.",
                    "Farb und Tönig erschiined bi Farb (tönt), Blur oder Acrylic, au als Stil für maximierti Fänschter.",
                )));
            }
            let alpha = s.color >> 24;
            if tinted || self.search_mode {
                rows.extend([
                    slider(
                        self.l("Opacity", "Deckkraft", "Deckchraft"),
                        ((alpha * 100 + 127) / 255) as i32,
                        (0, 100),
                        "%",
                        tinted,
                        act(|shell, percent| {
                            crate::preview_settings(shell, |e| {
                                let color = opacity_color(e.store.settings.color, percent);
                                set_color(e, color);
                            });
                        }),
                        act(|shell, percent| {
                            save(shell, |e| {
                                let color = opacity_color(e.store.settings.color, percent);
                                set_color(e, color);
                            });
                        }),
                    ),
                    Row::Section(self.l(
                        "Automatic tint",
                        "Automatische Tönung",
                        "Automatischi Tönig",
                    )),
                    check(
                        self.l(
                            "Adapt to the Windows accent color and light or dark mode",
                            "An Windows-Akzentfarbe und hellen oder dunklen Modus anpassen",
                            "A d Windows-Akzäntfarb und de hälle oder dunkle Modus aapasse",
                        ),
                        s.auto_contrast,
                        act(|shell, on| {
                            save(shell, |e| {
                                e.store.set("AutoContrast", (on != 0).into());
                                if on != 0 {
                                    e.store.set("WallpaperAccent", false.into());
                                }
                            })
                        }),
                    ),
                    check(
                        self.l(
                            "Take a calm tint from the wallpaper of each monitor",
                            "Ruhige Tönung aus dem Hintergrundbild jedes Monitors",
                            "Ruhigi Tönig us em Hintergrundbild vo jedem Monitor",
                        ),
                        s.wallpaper_accent,
                        act(|shell, on| {
                            save(shell, |e| {
                                e.store.set("WallpaperAccent", (on != 0).into());
                                if on != 0 {
                                    e.store.set("AutoContrast", false.into());
                                    e.store.set("AppAccent", false.into());
                                }
                            })
                        }),
                    ),
                    check(
                        self.l(
                            "Take a subtle tint from the active app's icon",
                            "Dezente Tönung aus dem Symbol der aktiven App",
                            "Dezänti Tönig us em Symbol vo de aktive App",
                        ),
                        s.app_accent,
                        act(|shell, on| {
                            save(shell, |e| {
                                e.store.set("AppAccent", (on != 0).into());
                                if on != 0 {
                                    e.store.set("WallpaperAccent", false.into());
                                }
                            })
                        }),
                    ),
                ]);
            }
            rows.extend([
                Row::Section(self.l("Quick looks", "Schnelle Looks", "Schnälli Looks")),
                Row::Buttons(
                    [
                        (self.l("Clear", "Klar", "Klar"), 1, 0u32),
                        (self.l("Frost", "Frost", "Frost"), 3, 0xA01B2940),
                        (self.l("Solid", "Deckend", "Deckend"), 2, 0xE0222936),
                    ]
                    .into_iter()
                    .map(|(label, style, color)| {
                        (
                            label,
                            act(move |shell, _| {
                                save(shell, |e| {
                                    clear_accents(e);
                                    e.store.set("Style", style.into());
                                    e.store.set("Color", (color as i32).into());
                                })
                            }),
                        )
                    })
                    .collect(),
                ),
                Row::Section(self.l(
                    "Maximized windows",
                    "Maximierte Fenster",
                    "Maximierti Fänschter",
                )),
                check(
                    self.l(
                        "Use a different style while a window is maximized",
                        "Anderen Stil verwenden, solange ein Fenster maximiert ist",
                        "En andere Stil bruuche, solang es Fänschter maximiert isch",
                    ),
                    s.context_style,
                    set_flag("ContextStyle"),
                ),
            ]);
            if s.context_style || self.search_mode {
                rows.push(choice(
                    self.l(
                        "Style with a maximized window",
                        "Stil bei maximiertem Fenster",
                        "Stil bim maximierte Fänschter",
                    ),
                    style_names(lang),
                    s.maximized_style as usize,
                    s.context_style,
                    set("MaximizedStyle"),
                ));
            }
        }
        rows.extend([
            Row::Section(self.l(
                "Share and import",
                "Teilen und importieren",
                "Teile und importiere",
            )),
            Row::Buttons(vec![
                (
                    self.l("Share design…", "Design teilen…", "Design teile…"),
                    act(move |_, _| share_design(lang)),
                ),
                (
                    self.l("Load design…", "Design laden…", "Design lade…"),
                    act(move |shell, _| load_design(shell, lang)),
                ),
            ]),
            Row::Hint(self.l(
                "Design files contain only appearance settings. Apps and profiles stay on this PC.",
                "Design-Dateien enthalten nur Einstellungen fürs Aussehen. Apps und Profile bleiben auf diesem PC.",
                "Design-Dateie enthalte nume Iistellige fürs Uussehe. Apps und Profil bliibed uf dem PC.",
            )),
        ]);
        rows
    }

    fn behavior(&self) -> Vec<Row> {
        let s = &self.e.store.settings;
        let index = language_option_index(&s.language);
        let languages = [
            "English",
            "Deutsch",
            "Schwiizerdütsch",
            "简体中文",
            "System",
        ];
        vec![
            choice(
                self.l("Language", "Sprache", "Spraach"),
                vec![
                    "English".into(),
                    "Deutsch".into(),
                    "Schwiizerdütsch".into(),
                    "简体中文".into(),
                    self.l("Same as Windows", "Wie Windows", "Wie Windows"),
                ],
                index,
                true,
                act(move |shell, i| {
                    if let Some(language) = languages.get(i as usize) {
                        save(shell, |e| e.store.set("Language", (*language).into()));
                        ui::rebuild_all();
                    }
                }),
            ),
            Row::Section(self.l("Visibility", "Sichtbarkeit", "Sichtbarkeit")),
            check(
                self.l("Automatically hide the taskbar", "Taskleiste automatisch ausblenden", "Taskleischte automatisch usblände"),
                live_value(self.search_mode, false, win::taskbar_auto_hides),
                act(|shell, on| {
                    win::set_taskbar_auto_hide(on != 0);
                    crate::change_settings(shell, |_| {});
                }),
            ),
            Row::Hint(self.l(
                "Windows hides the taskbar until you move the pointer to the screen edge.",
                "Windows blendet die Taskleiste aus, bis du die Maus an den Bildschirmrand bewegst.",
                "Windows blendet d Taskleischte us, bis d Muus a de Bildschirmrand gaht.",
            )),
            choice(
                self.l("Edge indicator", "Anzeige am Bildschirmrand", "Aazeig am Bildschirmrand"),
                vec![
                    self.l("Off", "Aus", "Us"),
                    self.l("Accent line", "Akzentlinie", "Akzentlinie"),
                    self.l("Home indicator", "Home-Indikator", "Home-Indikator"),
                ],
                if s.edge_handle { 1 + s.edge_handle_style as usize } else { 0 },
                true,
                act(|shell, selected| {
                    save(shell, |e| {
                        e.store.set("EdgeHandle", (selected != 0).into());
                        e.store.set("EdgeHandleStyle", u32::from(selected == 2).into());
                    });
                }),
            ),
            Row::ChoiceHint(self.l(
                "Appears only while Windows auto-hide hides the taskbar. The indicator never blocks the screen edge.",
                "Erscheint nur, während Windows die Taskleiste automatisch ausblendet. Die Anzeige blockiert den Bildschirmrand nicht.",
                "Erschiint nur, wänn Windows d Taskleischte automatisch usbländet. D Aazeig blockiert de Bildschirmrand nöd.",
            )),
            check(
                self.l("Hide the taskbar completely while winBar runs", "Taskleiste komplett verstecken (solange winBar läuft)", "Taskleischte ganz verstecke (solang winBar lauft)"),
                s.hide_taskbar,
                set_flag("HideTaskbar"),
            ),
            Row::Hint(self.l(
                "The taskbar stays hidden, even at the screen edge. Turn this off or quit winBar to bring it back.",
                "Die Taskleiste bleibt verborgen, auch am Bildschirmrand. Schalte dies aus oder beende winBar, um sie zurückzuholen.",
                "D Taskleischte blibt versteckt, au am Bildschirmrand. Schalt das us oder beänd winBar, zum sie zruggzhole.",
            )),
            check(
                self.l("Start with Windows (in the tray)", "Mit Windows starten (im Tray)", "Mit Windows starte (im Tray)"),
                live_value(self.search_mode, false, || {
                    win::user_value_exists(crate::RUN_KEY, crate::RUN_VALUE)
                }),
                act(|shell, _| crate::run_command(shell, crate::MENU_AUTOSTART)),
            ),
            Row::Hint(self.l(
                "winBar starts hidden in the notification area when you sign in, so your settings apply right away.",
                "winBar startet bei der Anmeldung versteckt im Infobereich, damit deine Einstellungen sofort gelten.",
                "winBar startet bim Aamälde versteckt im Infobereich, damit dini Iistellige grad gältet.",
            )),
        ]
    }

    fn animations(&self) -> Vec<Row> {
        let s = &self.e.store.settings;
        let speed = SPEEDS
            .iter()
            .enumerate()
            .min_by_key(|&(_, &ms)| ms.abs_diff(s.entrance_ms))
            .map_or(5, |(i, _)| i);
        vec![
            Row::Section(self.l("Taskbar entrance", "Taskleisten-Einblendung", "Taskleischte-Iiblände")),
            choice(
                self.l("Entrance animation", "Einblend-Animation", "Iiblend-Animation"),
                vec![
                    self.l("Windows default", "Windows-Standard", "Windows-Standard"),
                    self.l("Rise", "Aufsteigen", "Ufstiige"),
                    self.l("Fade", "Einblenden", "Iiblände"),
                    self.l("Glide and fade", "Gleiten und einblenden", "Gliite und iiblände"),
                ],
                s.entrance_animation as usize,
                true,
                set("EntranceAnimation"),
            ),
            choice(
                self.l("Entrance speed", "Einblend-Tempo", "Iiblend-Tempo"),
                SPEEDS.iter().map(|ms| format!("{ms} ms")).collect(),
                speed,
                s.entrance_animation != 0,
                act(|shell, i| {
                    if let Some(&ms) = SPEEDS.get(i as usize) {
                        save(shell, |e| e.store.set("EntranceDurationMs", ms.into()));
                    }
                }),
            ),
            Row::Hint(self.l(
                "Plays when an auto-hidden taskbar appears. Off when Windows reduces motion; Windows keeps its own auto-hide timing.",
                "Läuft, wenn eine automatisch ausgeblendete Taskleiste erscheint. Aus, wenn Windows Bewegungen reduziert; Windows behält sein eigenes Timing.",
                "Lauft, wänn e automatisch usblendeti Taskleischte erschiint. Us, wänn Windows Bewegige reduziert; Windows bhaltet sis eigete Timing.",
            )),
            Row::Section(self.l("Icon hover", "Icon-Hover", "Icon-Hover")),
            choice(
                self.l("Hover animation", "Hover-Animation", "Hover-Animation"),
                vec![
                    self.l("Off", "Aus", "Us"),
                    self.l("Magnify", "Vergrößern", "Vergrössere"),
                    self.l("Lift", "Anheben", "Aahebe"),
                    self.l("Quick pop", "Kurzer Puls", "Churze Puls"),
                ],
                s.hover_animation as usize,
                true,
                set("HoverAnimation"),
            ),
            Row::Hint(self.l(
                "The effect runs only while an app icon is hovered and follows Windows reduced-motion settings.",
                "Der Effekt läuft nur, solange ein App-Symbol berührt wird, und folgt den Windows-Einstellungen für reduzierte Bewegung.",
                "De Effekt lauft nur, solang d Muus uf eme App-Symbol isch, und folgt de Windows-Iistellige für weniger Bewegig.",
            )),
        ]
    }

    fn clock(&self) -> Vec<Row> {
        let s = &self.e.store.settings;
        let zones = if self.search_mode {
            Vec::new()
        } else {
            crate::clock::zone_ids()
        };
        let mut options = vec![self.l("None", "Keine", "Keini")];
        options.extend(zones.iter().cloned());
        let zone_index = |id: Option<&str>| {
            id.and_then(|id| zones.iter().position(|z| z.eq_ignore_ascii_case(id)))
                .map_or(0, |i| i + 1)
        };
        let world: Vec<String> = self
            .e
            .store
            .value("WorldTimeZoneIds")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .map(|v| v.as_str().unwrap_or_default().to_string())
            .take(2)
            .collect();
        let mut rows = vec![
            Row::Section(self.l("Clock", "Uhr", "Uhr")),
            choice(
                self.l("Styled clock", "Design-Uhr", "Design-Uhr"),
                clock_options(self.lang),
                s.clock_layout as usize,
                true,
                act(|shell, v| {
                    save(shell, |e| {
                        e.store.set("ClockLayout", v.into());
                        e.store.set("ShowDesignClock", (v != 0).into());
                    })
                }),
            ),
            check_if(
                self.l(
                    "Styled clock on the main monitor only",
                    "Design-Uhr nur auf dem Hauptmonitor",
                    "Design-Uhr nur ufem Hauptmonitor",
                ),
                s.clock_on_primary_only,
                s.clock_layout != 0,
                set_flag("ClockOnPrimaryOnly"),
            ),
            Row::Hint(self.l(
                "The clock sits on top of the Windows clock. Clicks still go to Windows.",
                "Die Uhr liegt über der Windows-Uhr. Klicks gehen weiterhin an Windows.",
                "D Uhr lit über de Windows-Uhr. Klicks gönd wiiterhin a Windows.",
            )),
            choice(
                self.l(
                    "Second time zone on hover",
                    "Zweite Zeitzone bei Hover",
                    "Zweiti Ziitzone bim Hover",
                ),
                options.clone(),
                zone_index(s.secondary_time_zone.as_deref()),
                true,
                {
                    let zones = zones.clone();
                    act(move |shell, i| {
                        let id = (i as usize)
                            .checked_sub(1)
                            .and_then(|i| zones.get(i).cloned());
                        save(shell, |e| e.store.set("SecondaryTimeZoneId", id.into()));
                    })
                },
            ),
        ];
        for slot in 0..2 {
            let zones = zones.clone();
            let world = world.clone();
            rows.push(choice(
                format!(
                    "{} {}",
                    self.l("World time", "Weltzeit", "Wältziit"),
                    slot + 1
                ),
                options.clone(),
                zone_index(
                    world
                        .get(slot)
                        .map(String::as_str)
                        .filter(|z| !z.is_empty()),
                ),
                true,
                act(move |shell, i| {
                    let mut ids = world.clone();
                    ids.resize(2, String::new());
                    ids[slot] = (i as usize)
                        .checked_sub(1)
                        .and_then(|i| zones.get(i).cloned())
                        .unwrap_or_default();
                    while ids.last().is_some_and(String::is_empty) {
                        ids.pop();
                    }
                    save(shell, |e| e.store.set("WorldTimeZoneIds", ids.into()));
                }),
            ));
        }
        rows.extend([
            Row::Hint(self.l(
                "Hover over the clock for world times and battery status.",
                "Fahre über die Uhr für Weltzeiten und Akkustand.",
                "Fahr über d Uhr für Wältziite und Akkustand.",
            )),
            Row::Section(self.l("Media", "Medien", "Medie")),
            check(
                self.l("Show a slim music line while something plays", "Schmale Musik-Leiste bei Wiedergabe zeigen", "Schmali Musig-Leischte bim Abspile zeige"),
                s.show_media_rail,
                set_flag("ShowMediaRail"),
            ),
            Row::Hint(self.l(
                "While music or video plays, a thin progress line sits on the taskbar. Point at it for playback controls.",
                "Während Musik oder Video läuft, liegt eine dünne Fortschrittslinie auf der Taskleiste. Zeige darauf für die Steuerung.",
                "Während Musig oder Video lauft, lit e dünni Fortschrittslinie uf de Taskleischte. Zeig druf für d Stüürig.",
            )),
        ]);
        rows
    }

    fn apps(&self) -> Vec<Row> {
        let s = &self.e.store.settings;
        let lang = self.lang;
        let stacks = &s.app_stacks;
        let mut rows = vec![
            Row::Section(self.l("Pinned apps", "Angeheftete Apps", "Aagheftete Apps")),
            check(
                self.l("Show pinned apps only while Alt is held (experimental)", "Angeheftete Apps erst mit Alt zeigen (experimentell)", "Aagheftete Apps erscht mit Alt zeige (experimentell)"),
                s.hide_pinned_until_alt,
                set_flag("HidePinnedUntilAlt"),
            ),
            choice(
                self.l("Always visible", "Immer sichtbar", "Immer sichtbar"),
                pinned_options(lang),
                s.keep_pinned as usize,
                s.hide_pinned_until_alt && !stacks.enabled,
                set("KeepPinnedCount"),
            ),
            Row::Hint(self.l(
                "Put your favorites first among the pinned apps. Running apps stay visible; Alt shows the rest until the pointer leaves the taskbar.",
                "Ordne deine Favoriten an den Anfang der angehefteten Apps. Laufende Apps bleiben sichtbar; Alt zeigt die übrigen, bis die Maus die Taskleiste verlässt.",
                "Tue dini Favorite a de Aafang vo de aagheftete Apps. Laufendi Apps bliibet sichtbar; Alt zeigt de Räscht, bis d Muus d Taskleischte verlaat.",
            )),
            check(
                self.l("Scroll over an app icon to switch its windows", "Mit dem Mausrad über einem App-Symbol durch dessen Fenster wechseln", "Mit em Muusrad über eme App-Symbol dur sini Fänschter wächsle"),
                s.wheel_cycle,
                set_flag("WheelCycleWindows"),
            ),
            Row::Section(self.l("Focus and privacy", "Fokus und Privatsphäre", "Fokus und Privatsphäre")),
            check(
                self.l("Focus lens: show only the active app and pinned favorites", "Fokus-Linse: Nur aktive App und angeheftete Favoriten zeigen", "Fokus-Linse: Nur aktivi App und aagheftete Favorite zeige"),
                s.focus_lens,
                set_flag("FocusLens"),
            ),
            Row::Hint(self.l(
                "Alt shows all running apps. When no app window is active, all stay reachable.",
                "Alt zeigt alle laufenden Apps. Wenn kein App-Fenster aktiv ist, bleiben alle erreichbar.",
                "Alt zeigt alli laufende Apps. Wänn kei App-Fänschter aktiv isch, bliibet alli erreichbar.",
            )),
        ];
        let mut focus: Vec<(String, Act)> = crate::FOCUS_MINUTES
            .iter()
            .enumerate()
            .map(|(i, minutes)| {
                (
                    format!(
                        "{} {}",
                        self.l("Focus", "Fokus", "Fokus"),
                        crate::focus_minutes_label(lang, *minutes)
                    ),
                    act(move |shell, _| crate::run_command(shell, crate::MENU_FOCUS + i)),
                )
            })
            .collect();
        if self.e.focus_until.is_some() {
            focus.push((
                self.l("End focus session", "Fokuszeit beenden", "Fokusziit beände"),
                act(|shell, _| crate::run_command(shell, crate::MENU_FOCUS_END)),
            ));
        }
        rows.push(Row::Section(self.l(
            "Focus sessions",
            "Fokuszeiten",
            "Fokusziite",
        )));
        rows.push(Row::Buttons(focus));
        rows.push(Row::Section(self.l(
            "Screen sharing",
            "Bildschirmfreigabe",
            "Bildschirmfreigab",
        )));
        rows.push(check(
            format!(
                "{} ({})",
                self.l(
                    "Presentation mode: hide the right area and private apps",
                    "Bildschirmfreigabe-Modus: rechten Bereich und private Apps verbergen",
                    "Bildschirmfreigab-Modus: rächte Bereich und privati Apps verstecke"
                ),
                chord_text(s.shortcuts[2], lang)
            ),
            self.e.presentation,
            act(|shell, _| crate::toggle_presentation(shell)),
        ));
        let paths = if self.search_mode {
            s.hidden_programs
                .iter()
                .chain(&s.presentation_hidden_programs)
                .cloned()
                .collect()
        } else {
            app_paths(self.e)
        };
        let listed =
            |list: &[String], path: &str| list.iter().any(|p| p.eq_ignore_ascii_case(path));
        rows.push(Row::Section(self.l(
            "Private apps in presentation mode",
            "Private Apps im Präsentationsmodus",
            "Privati Apps im Präsentationsmodus",
        )));
        rows.extend(paths.iter().map(|path| {
            check(
                format!("{}  ({path})", file_name(path)),
                listed(&s.presentation_hidden_programs, path),
                toggle_path("PresentationHiddenPrograms", path.clone()),
            )
        }));
        rows.push(Row::Hint(self.l(
            "Lists open apps and apps already chosen. Private apps stay open; turn presentation mode off to restore their buttons.",
            "Zeigt offene und bereits gewählte Apps. Private Apps bleiben geöffnet; schalte den Modus aus, um ihre Buttons wieder zu sehen.",
            "Zeigt offeni und scho gwählti Apps. Privati Apps bliibed offe; schalt de Modus uus, demit ihri Chnöpf wieder sichtbar sind.",
        )));

        rows.push(Row::Section(self.l(
            "Hidden app buttons",
            "Ausgeblendete App-Symbole",
            "Usblendeti App-Symbol",
        )));
        rows.extend(paths.iter().map(|path| {
            check(
                format!("{}  ({path})", file_name(path)),
                listed(&s.hidden_programs, path),
                toggle_path("HiddenPrograms", path.clone()),
            )
        }));
        rows.push(Row::Hint(self.l(
            "These apps keep running, but their taskbar buttons disappear. Uncheck an app here to restore its button.",
            "Diese Apps laufen weiter, aber ihre Taskleisten-Buttons verschwinden. Entferne hier das Häkchen, um einen Button zurückzubringen.",
            "Die Apps laufed wiiter, aber ihri Taskleischte-Chnöpf verschwindered. Nimm da s Häkli wäg, demit en Chnopf wieder chunnt.",
        )));
        rows
    }

    fn folders(&self) -> Vec<Row> {
        let s = &self.e.store.settings;
        let lang = self.lang;
        let stacks = &s.app_stacks;
        let mut rows = Vec::new();
        rows.push(Row::Hint(self.l(
            "To create a folder, drag an app to the center of another icon, pause briefly, then release. Up to 4 folders with 12 apps each.",
            "Für einen Ordner ziehe eine App in die Mitte eines anderen Symbols, halte dort kurz an und lasse los. Bis zu 4 Ordner mit je 12 Apps.",
            "Für en Ordner zieh e App i d Mitti vomene andere Symbol, halt det churz a und lah los. Bis zu 4 Ordner mit je 12 Apps.",
        )));
        rows.push(check(
            self.l(
                "Group taskbar apps into folders",
                "Taskleisten-Apps in Ordnern gruppieren",
                "Taskleischte-Apps in Ordner gruppiere",
            ),
            stacks.enabled,
            act(|shell, on| {
                save(shell, |e| {
                    let mut stacks = e.store.settings.app_stacks.clone();
                    stacks.enabled = on != 0;
                    e.store.set_stacks(&stacks, None);
                })
            }),
        ));
        let keys: Vec<String> = std::iter::once(self.l("No shortcut", "Kein Kürzel", "Kei Kürzel"))
            .chain((1..=12).map(|n| format!("{}+F{n}", modifier_text(3, lang))))
            .collect();
        for group in &stacks.groups {
            let id = group.id.clone();
            rows.push(Row::Section(group.name.clone()));
            rows.push(Row::Item {
                label: format!(
                    "{} {}",
                    group.members.len().max(group.count.max(0) as usize),
                    self.l("apps", "Apps", "Apps")
                ),
                buttons: vec![(
                    self.l("Remove folder", "Ordner entfernen", "Ordner entferne"),
                    act({
                        let id = id.clone();
                        move |shell, _| {
                            save(shell, |e| {
                                let mut stacks = e.store.settings.app_stacks.clone();
                                stacks.groups.retain(|g| g.id != id);
                                e.store.set_stacks(&stacks, None);
                            })
                        }
                    }),
                )],
            });
            let options = |items: &[(&str, &str, &str)]| -> Vec<String> {
                items
                    .iter()
                    .map(|&(en, de, ch)| tr(lang, en, de, ch))
                    .collect()
            };
            rows.push(choice(
                self.l("Content", "Inhalt", "Inhalt"),
                options(&[
                    ("All favorites", "Favoriten", "Favorite"),
                    ("Running apps only", "Nur laufende", "Nur laufendi"),
                    ("Running first", "Laufende zuerst", "Laufendi zerscht"),
                ]),
                group.content_mode as usize,
                true,
                act({
                    let id = id.clone();
                    move |shell, v| {
                        edit_group(id.clone(), move |g| g.content_mode = v as u32)(shell, v)
                    }
                }),
            ));
            rows.push(Row::ChoiceHint(self.l(
                "All favorites shows every saved app. Running apps only hides closed apps; Running first moves open apps to the front.",
                "Favoriten zeigt alle gespeicherten Apps. Nur laufende blendet geschlossene Apps aus; Laufende zuerst sortiert offene Apps nach vorn.",
                "Favorite zeigt alli gspeicherte Apps. Nur laufendi blendet gschlosseni Apps us; Laufendi zerscht bringt offeni Apps nach vorn.",
            )));
            rows.push(choice(
                self.l(
                    "Click on an app",
                    "Klick auf App-Kachel",
                    "Klick uf d App-Kachle",
                ),
                options(&[
                    (
                        "Most recent window",
                        "Letztes Fenster",
                        "Letschts Fänschter",
                    ),
                    ("Window overview", "Fensterübersicht", "Fänschterübersicht"),
                ]),
                group.app_click_mode as usize,
                true,
                act({
                    let id = id.clone();
                    move |shell, v| {
                        edit_group(id.clone(), move |g| g.app_click_mode = v as u32)(shell, v)
                    }
                }),
            ));
            rows.push(Row::ChoiceHint(self.l(
                "Most recent window opens it directly. Window overview lets you choose between an app's open windows.",
                "Letztes Fenster öffnet es direkt. Die Fensterübersicht lässt dich zwischen den offenen Fenstern einer App wählen.",
                "Letschts Fänschter öffnet s grad. I de Fänschterübersicht chasch zwüsche de offene Fänschter vonere App wähle.",
            )));
            rows.push(choice(
                self.l(
                    "Mark running apps",
                    "Markierung laufender Apps",
                    "Markierig vo laufende Apps",
                ),
                options(&[
                    ("● Dot", "● Punkt", "● Punkt"),
                    ("▬ Pill", "▬ Kapsel", "▬ Kapsle"),
                    ("◯ Halo", "◯ Ring", "◯ Ring"),
                    ("No mark", "Keine Markierung", "Kei Markierig"),
                ]),
                group.running_mark as usize,
                true,
                act({
                    let id = id.clone();
                    move |shell, v| {
                        edit_group(id.clone(), move |g| g.running_mark = v as u32)(shell, v)
                    }
                }),
            ));
            rows.push(check(
                self.l(
                    "Open on click instead of hover",
                    "Per Klick statt Hover öffnen",
                    "Per Klick statt Hover öffne",
                ),
                group.open_on_click,
                act({
                    let id = id.clone();
                    move |shell, v| {
                        edit_group(id.clone(), move |g| g.open_on_click = v != 0)(shell, v)
                    }
                }),
            ));
            rows.push(choice(
                self.l("Shortcut", "Tastenkürzel", "Taschtekürzel"),
                keys.clone(),
                group.shortcut_key as usize,
                true,
                act({
                    let id = id.clone();
                    move |shell, v| {
                        // One folder per key: another folder with this key gives it up.
                        save(shell, |e| {
                            let mut stacks = e.store.settings.app_stacks.clone();
                            for g in &mut stacks.groups {
                                if g.id == id {
                                    g.shortcut_key = v as u32;
                                } else if v != 0 && g.shortcut_key == v as u32 {
                                    g.shortcut_key = 0;
                                }
                            }
                            e.store.set_stacks(&stacks, None);
                        })
                    }
                }),
            ));
        }

        rows.push(Row::Section(self.l(
            "Folder shelf",
            "Ordnerstapel",
            "Ordnerstapel",
        )));
        for path in &s.folder_paths {
            let path = path.clone();
            rows.push(Row::Item {
                label: path.clone(),
                buttons: vec![(
                    self.l("Remove", "Entfernen", "Entferne"),
                    act(move |shell, _| {
                        save(shell, |e| {
                            let mut paths = e.store.settings.folder_paths.clone();
                            paths.retain(|p| !p.eq_ignore_ascii_case(&path));
                            e.store.set("FolderStackPaths", paths.into());
                        })
                    }),
                )],
            });
        }
        rows.push(Row::Buttons(vec![
            (
                self.l("Add folder…", "Ordner hinzufügen…", "Ordner hinzuefüege…"),
                act(move |shell, _| {
                    let Some(folder) = pick_folder(&tr(
                        lang,
                        "Folder for the shelf",
                        "Ordner für den Ordnerstapel",
                        "Ordner für de Ordnerstapel",
                    )) else {
                        return;
                    };
                    save(shell, |e| {
                        let mut paths = e.store.settings.folder_paths.clone();
                        if paths.len() < 20
                            && !paths.iter().any(|p| p.eq_ignore_ascii_case(&folder))
                        {
                            paths.push(folder);
                        }
                        e.store.set("FolderStackPaths", paths.into());
                    })
                }),
            ),
            (
                self.l(
                    "Open folder shelf",
                    "Ordnerstapel öffnen",
                    "Ordnerstapel öffne",
                ),
                act(|shell, _| {
                    ENGINE.with_borrow_mut(|e| e.as_mut().map(Engine::toggle_shelf));
                    crate::poll_overlays(shell);
                }),
            ),
        ]));
        rows.push(Row::Hint(format!(
            "{} {}",
            self.l(
                "A small shelf for up to 20 folders.",
                "Ein kleines Fach für bis zu 20 Ordner.",
                "Es chliises Fach für bis zu 20 Ordner."
            ),
            chord_text(s.shortcuts[1], lang)
        )));

        rows
    }

    fn items(&self) -> Vec<Row> {
        let lang = self.lang;
        let s = &self.e.store.settings;
        let labels: [(&str, &str, &str); 13] = [
            ("Alignment", "Ausrichtung", "Usrichtig"),
            ("Search", "Suche", "Suechi"),
            (
                "Combine buttons and labels",
                "Gruppieren / Beschriftung",
                "Gruppiere / Bschriftig",
            ),
            (
                "Task View button",
                "Aufgabenansicht-Button",
                "Ufgabeaasicht-Button",
            ),
            ("Widgets", "Widgets", "Widgets"),
            ("Copilot button", "Copilot-Button", "Copilot-Button"),
            (
                "Chat/Teams button",
                "Chat/Teams-Button",
                "Chat/Teams-Button",
            ),
            (
                "Badges (counters on icons)",
                "Badges (Zähler auf Icons)",
                "Badges (Zähler uf Icons)",
            ),
            ("Flashing apps", "Blinkende Apps", "Blinkendi Apps"),
            (
                "Seconds in the clock",
                "Sekunden in der Uhr",
                "Sekunde i de Uhr",
            ),
            (
                "Show-desktop corner on the far right",
                "Desktop-anzeigen-Ecke ganz rechts",
                "Desktop-aazeige-Egge ganz rächts",
            ),
            (
                "Taskbar on all monitors",
                "Taskleiste auf allen Monitoren",
                "Taskleischte uf allne Monitore",
            ),
            (
                "\"End task\" in the right-click menu",
                "\"Task beenden\" im Rechtsklickmenü",
                "\"Task beände\" im Rächtsklickmenü",
            ),
        ];
        let options: [Vec<String>; 3] = [
            vec![
                tr(lang, "Left", "Links", "Links"),
                tr(lang, "Center", "Mitte", "Mitti"),
            ],
            vec![
                tr(lang, "Hidden", "Ausgeblendet", "Usblendet"),
                tr(lang, "Icon only", "Nur Symbol", "Nur Symbol"),
                tr(lang, "Search box", "Suchfeld", "Suechfeld"),
                tr(lang, "Button", "Schaltfläche", "Button"),
            ],
            vec![
                tr(
                    lang,
                    "Always combine, hide labels",
                    "Immer gruppieren, keine Beschriftung",
                    "Immer gruppiere, kei Bschriftig",
                ),
                tr(
                    lang,
                    "When the taskbar is full",
                    "Wenn Taskleiste voll",
                    "Wänn d Taskleischte voll isch",
                ),
                tr(lang, "Never combine", "Nie gruppieren", "Nie gruppiere"),
            ],
        ];
        let mut rows = Vec::new();
        for (i, &(name, key, default, count)) in settings::TWEAKS.iter().enumerate() {
            let section = match i {
                0 => Some(self.l("Layout and search", "Layout und Suche", "Layout und Suechi")),
                3 => Some(self.l(
                    "System buttons",
                    "Systemschaltflächen",
                    "Systemschaltfläche",
                )),
                7 => Some(self.l(
                    "Status and alerts",
                    "Status und Hinweise",
                    "Status und Hiwiis",
                )),
                10 => Some(self.l(
                    "More Windows controls",
                    "Weitere Windows-Funktionen",
                    "Wiiteri Windows-Funktione",
                )),
                _ => None,
            };
            if let Some(section) = section {
                rows.push(Row::Section(section));
            }
            let (en, de, ch) = labels.get(i).copied().unwrap_or((name, name, name));
            let label = tr(lang, en, de, ch);
            let value = live_value(self.search_mode, default, || {
                win::user_dword(key, name).unwrap_or(default)
            });
            let write = act(move |shell, v| {
                win::set_user_dword(key, name, v as u32);
                win::notify_tray_settings();
                crate::change_settings(shell, |_| {});
            });
            match options.get(i) {
                Some(list) if count > 0 => rows.push(choice(
                    label,
                    list.clone(),
                    (value as usize).min(list.len() - 1),
                    true,
                    write,
                )),
                _ => rows.push(check(label, value != 0, write)),
            }
            if i == 1 {
                rows.push(check(
                    self.l(
                        "Show Search only while holding Alt",
                        "Suche nur bei gedrückter Alt-Taste zeigen",
                        "Suechi nume bi drückter Alt-Taschte zeige",
                    ),
                    s.search_only_with_alt,
                    set_flag("SearchOnlyWithAlt"),
                ));
                rows.push(Row::Hint(if s.dock_shape == 1 {
                    self.l(
                        "In Edge Islands, Alt opens Search and Task View above the taskbar. Search opens Windows Search.",
                        "Bei Edge Islands zeigt Alt Suche und Aufgabenansicht über der Taskleiste. Die Suche öffnet die Windows-Suche.",
                        "Bi Edge Islands zeigt Alt Suechi und Ufgabeaasicht über dr Taskleischte. D Suechi öffnet d Windows-Suechi.",
                    )
                } else {
                    self.l(
                        "Hides the whole Search box or icon and frees its space until Alt is held.",
                        "Blendet das ganze Suchfeld oder Symbol aus und gibt den Platz frei, bis Alt gedrückt wird.",
                        "Bländet s ganze Suechfeld oder Symbol us und git de Platz frei, bis Alt drückt wird.",
                    )
                }));
            }
        }
        rows.push(Row::Hint(self.l(
            "Windows reads these options itself. Some only change after Explorer restarts.",
            "Windows liest diese Optionen selbst. Manche ändern sich erst nach einem Explorer-Neustart.",
            "Windows liest die Optione sälber. Es paar ändered sich erscht nach emne Explorer-Neustart.",
        )));
        rows.push(button(
            self.l(
                "Restart Explorer",
                "Explorer neu starten",
                "Explorer neu starte",
            ),
            act(move |_, _| restart_explorer(lang)),
        ));
        rows
    }

    fn right_area(&self) -> Vec<Row> {
        let s = &self.e.store.settings;
        let lang = self.lang;
        let mut rows = vec![Row::Section(self.l(
            "Choose what stays visible",
            "Sichtbare Elemente wählen",
            "Sichtbari Elemänt uswähle",
        ))];
        for (part, label) in right_parts(lang).into_iter().enumerate() {
            let mode = s.right_modes[part];
            rows.push(choice(
                label,
                right_options(lang),
                RIGHT_ORDER.iter().position(|&m| m == mode).unwrap_or(0),
                true,
                act(move |shell, i| {
                    save(shell, |e| {
                        let mut modes = e.store.settings.right_modes;
                        modes[part] = RIGHT_ORDER[(i as usize).min(3)];
                        e.store.set("RightModes", modes.to_vec().into());
                    })
                }),
            ));
        }
        rows.push(Row::Hint(self.l(
            "\"With Alt or a nearby pointer\" shows a part while Alt is held or the pointer comes close to it.",
            "\"Bei Alt oder Mausnähe\" zeigt einen Teil, solange Alt gedrückt ist oder die Maus in die Nähe kommt.",
            "\"Bi Alt oder Muus i de Nöchi\" zeigt en Teil, solang Alt drückt isch oder d Muus nöch chunnt.",
        )));
        rows
    }

    fn profiles(&self) -> Vec<Row> {
        let s = &self.e.store.settings;
        let lang = self.lang;
        let mut rows = Vec::new();
        for (slot, (en, de, ch)) in [
            ("Work", "Arbeit", "Arbet"),
            ("Personal", "Privat", "Privat"),
        ]
        .into_iter()
        .enumerate()
        {
            rows.push(Row::Section(format!(
                "{} ({})",
                tr(lang, en, de, ch),
                chord_text(s.shortcuts[3 + slot], lang)
            )));
            rows.push(Row::Hint(if self.e.store.profile(slot).is_some() {
                self.l(
                    "Saved. Apply brings back this look and these options.",
                    "Gespeichert. Anwenden holt diesen Look und diese Optionen zurück.",
                    "Gspeicheret. Aawände holt dä Look und die Optione zrugg.",
                )
            } else {
                self.l(
                    "Empty. Save the current view to fill it.",
                    "Leer. Speichere die aktuelle Ansicht, um es zu füllen.",
                    "Leer. Speicher di aktuelli Aasicht, zum s z fülle.",
                )
            }));
            rows.push(Row::Buttons(vec![
                (
                    self.l(
                        "Save current view",
                        "Aktuelle Ansicht speichern",
                        "Aktuelli Aasicht speichere",
                    ),
                    act(move |_, _| {
                        ENGINE.with_borrow_mut(|e| e.as_mut().map(|e| e.save_profile(slot)));
                    }),
                ),
                (
                    self.l("Apply", "Anwenden", "Aawände"),
                    act(move |shell, _| crate::apply_profile(shell, slot)),
                ),
                (
                    self.l("Export…", "Exportieren…", "Exportiere…"),
                    act(move |_, _| export_profile(slot, lang)),
                ),
                (
                    self.l("Import…", "Importieren…", "Importiere…"),
                    act(move |shell, _| import_profile(shell, slot, lang)),
                ),
            ]));
        }
        rows
    }

    fn scenes(&self) -> Vec<Row> {
        let s = &self.e.store.settings;
        let lang = self.lang;
        let mut rows = vec![Row::Section(self.l(
            "Saved scenes",
            "Gespeicherte Szenen",
            "Gspeicherti Szene",
        ))];
        if s.scenes.is_empty() {
            rows.push(Row::Hint(self.l(
                "A scene remembers the look and the visible parts of the taskbar, so you can switch back in one click.",
                "Eine Szene merkt sich den Look und die sichtbaren Teile der Taskleiste, damit du mit einem Klick zurückwechseln kannst.",
                "E Szene merkt sich de Look und di sichtbare Teil vo de Taskleischte, damit du mit eim Klick zruggwächsle chasch.",
            )));
        }
        for (id, name) in &s.scenes {
            let (apply, delete) = (id.clone(), id.clone());
            rows.push(Row::Item {
                label: name.clone(),
                buttons: vec![
                    (
                        self.l("Apply", "Anwenden", "Aawände"),
                        act(move |shell, _| {
                            crate::change_settings(shell, |e| {
                                e.apply_scene(&apply);
                            });
                            win::notify_tray_settings();
                        }),
                    ),
                    (
                        self.l("Delete", "Löschen", "Lösche"),
                        act(move |shell, _| {
                            save(shell, |e| {
                                let keep = |key: &str, field: &str, e: &mut Engine| {
                                    let list: Vec<Value> = e
                                        .store
                                        .value(key)
                                        .and_then(Value::as_array)
                                        .into_iter()
                                        .flatten()
                                        .filter(|v| {
                                            v.get(field).and_then(Value::as_str)
                                                != Some(delete.as_str())
                                        })
                                        .cloned()
                                        .collect();
                                    e.store.set(key, list.into());
                                };
                                keep("Scenes", "Id", e);
                                keep("SceneRules", "SceneId", e);
                            });
                            crate::check_scenes(shell);
                        }),
                    ),
                ],
            });
        }
        rows.push(Row::Field {
            key: "scene-name",
            label: self.l(
                "Name for a new scene",
                "Name für eine neue Szene",
                "Name für e neui Szene",
            ),
        });
        rows.push(button(
            self.l(
                "Save current view as scene",
                "Aktuelle Ansicht als Szene speichern",
                "Aktuelli Aasicht als Szene speichere",
            ),
            act(move |shell, _| {
                let name = ui::field("scene-name").trim().to_string();
                let name = if name.is_empty() {
                    tr(lang, "New scene", "Neue Szene", "Neui Szene")
                } else {
                    name
                };
                save(shell, |e| {
                    let scene = e.store.capture_scene(&name, win::taskbar_auto_hides());
                    let mut scenes: Vec<Value> = e
                        .store
                        .value("Scenes")
                        .and_then(Value::as_array)
                        .cloned()
                        .unwrap_or_default();
                    if scenes.len() < 20 {
                        scenes.push(Value::Object(scene));
                    }
                    e.store.set("Scenes", scenes.into());
                });
                ui::clear_field("scene-name");
            }),
        ));

        rows.push(Row::Section(self.l(
            "Automatic rules",
            "Automatische Regeln",
            "Automatischi Regle",
        )));
        let rules: Vec<Value> = self
            .e
            .store
            .value("SceneRules")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        for (index, rule) in rules.iter().enumerate() {
            let scene = rule
                .get("SceneId")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let name = s
                .scenes
                .iter()
                .find(|(id, _)| id == scene)
                .map_or("?", |(_, n)| n.as_str());
            let enabled = rule.get("Enabled").and_then(Value::as_bool).unwrap_or(true);
            let days: Vec<u64> = rule
                .get("DaysOfWeek")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(Value::as_u64)
                .collect();
            let time = |key: &str| {
                rule.get(key)
                    .and_then(Value::as_str)
                    .map(|t| t.chars().take(5).collect::<String>())
            };
            let when = match (time("StartLocalTime"), time("EndLocalTime")) {
                (Some(a), Some(b)) => format!("{a}–{b}"),
                _ => self.l("all day", "ganztägig", "dä ganz Tag"),
            };
            let label = format!(
                "{name} · {} · {when}{}",
                days_text(&days, lang),
                if enabled {
                    String::new()
                } else {
                    format!(" · {}", self.l("off", "aus", "us"))
                }
            );
            let edit = move |change: fn(&mut Vec<Value>, usize)| {
                act(move |shell, _| {
                    save(shell, |e| {
                        let mut rules: Vec<Value> = e
                            .store
                            .value("SceneRules")
                            .and_then(Value::as_array)
                            .cloned()
                            .unwrap_or_default();
                        if index < rules.len() {
                            change(&mut rules, index);
                        }
                        e.store.set("SceneRules", rules.into());
                    });
                    crate::check_scenes(shell);
                })
            };
            rows.push(Row::Item {
                label,
                buttons: vec![
                    (
                        if enabled {
                            self.l("Turn off", "Ausschalten", "Usschalte")
                        } else {
                            self.l("Turn on", "Einschalten", "Iischalte")
                        },
                        edit(|rules, i| {
                            if let Some(rule) = rules[i].as_object_mut() {
                                let on =
                                    rule.get("Enabled").and_then(Value::as_bool).unwrap_or(true);
                                rule.insert("Enabled".into(), (!on).into());
                            }
                        }),
                    ),
                    (
                        self.l("Delete", "Löschen", "Lösche"),
                        edit(|rules, i| {
                            rules.remove(i);
                        }),
                    ),
                ],
            });
        }
        if s.scenes.is_empty() {
            rows.push(Row::Hint(self.l(
                "Save a scene first. A rule then switches to it on set days and times.",
                "Speichere zuerst eine Szene. Eine Regel wechselt dann an festen Tagen und Zeiten zu ihr.",
                "Speicher zersch e Szene. E Regle wächslet dänn a feschte Täg und Ziite zu ihre.",
            )));
            return rows;
        }
        let (scene, days) = DRAFT.get();
        rows.push(choice(
            self.l("New rule: scene", "Neue Regel: Szene", "Neui Regle: Szene"),
            s.scenes.iter().map(|(_, n)| n.clone()).collect(),
            scene.min(s.scenes.len() - 1),
            true,
            act(|_, v| DRAFT.set((v as usize, DRAFT.get().1))),
        ));
        rows.push(choice(
            self.l("Days", "Tage", "Täg"),
            vec![
                self.l("Every day", "Jeden Tag", "Jede Tag"),
                self.l(
                    "Monday to Friday",
                    "Montag bis Freitag",
                    "Mäntig bis Friitig",
                ),
                self.l("Weekend", "Wochenende", "Wuchenänd"),
            ],
            days,
            true,
            act(|_, v| DRAFT.set((DRAFT.get().0, v as usize))),
        ));
        rows.push(Row::Field {
            key: "rule-start",
            label: self.l(
                "From (HH:MM, empty for all day)",
                "Von (HH:MM, leer für ganztägig)",
                "Vo (HH:MM, leer für dä ganz Tag)",
            ),
        });
        rows.push(Row::Field {
            key: "rule-end",
            label: self.l("Until (HH:MM)", "Bis (HH:MM)", "Bis (HH:MM)"),
        });
        let ids: Vec<String> = s.scenes.iter().map(|(id, _)| id.clone()).collect();
        rows.push(button(
            self.l("Add rule", "Regel hinzufügen", "Regle hinzuefüege"),
            act(move |shell, _| {
                let (scene, days) = DRAFT.get();
                // The dropdown shows the last scene when the draft points past the end.
                let Some(id) = ids.get(scene.min(ids.len().saturating_sub(1))) else { return };
                let (start, end) = (ui::field("rule-start"), ui::field("rule-end"));
                let (start, end) = (start.trim(), end.trim());
                let times = match (start.is_empty(), end.is_empty()) {
                    (true, true) => None,
                    _ => match (settings::time_of_day(start), settings::time_of_day(end)) {
                        (Some(a), Some(b)) => Some((a, b)),
                        _ => {
                            inform(&tr(lang, "Enter both times as HH:MM, for example 09:00 and 17:30.", "Gib beide Zeiten als HH:MM ein, zum Beispiel 09:00 und 17:30.", "Gib beidi Ziite als HH:MM ii, zum Bispiel 09:00 und 17:30."));
                            return;
                        }
                    },
                };
                let mut rule = json!({ "Version": 1, "SceneId": id, "Enabled": true, "Priority": 0, "MinMonitorCount": 1 });
                if let Some((a, b)) = times {
                    let text = |t: u32| format!("{:02}:{:02}:00", t / 3600, t / 60 % 60);
                    rule["StartLocalTime"] = text(a).into();
                    rule["EndLocalTime"] = text(b).into();
                }
                match days {
                    1 => rule["DaysOfWeek"] = json!([1, 2, 3, 4, 5]),
                    2 => rule["DaysOfWeek"] = json!([0, 6]),
                    _ => {}
                }
                save(shell, |e| {
                    let mut rules: Vec<Value> = e.store.value("SceneRules").and_then(Value::as_array).cloned().unwrap_or_default();
                    rules.push(rule);
                    e.store.set("SceneRules", rules.into());
                });
                ui::clear_field("rule-start");
                ui::clear_field("rule-end");
                crate::check_scenes(shell);
            }),
        ));
        rows.push(Row::Hint(self.l(
            "Rules switch scenes by time and day. When no rule matches anymore, the view from before comes back.",
            "Regeln wechseln Szenen nach Zeit und Tag. Passt keine Regel mehr, kommt die Ansicht von vorher zurück.",
            "Regle wächsled Szene nach Ziit und Tag. Passt kei Regle meh, chunnt d Aasicht vo vorher zrugg.",
        )));
        rows
    }

    fn monitors(&self) -> Vec<Row> {
        if self.search_mode {
            return vec![
                Row::Hint(self.l(
                    "Give a display its own look, clock, right area, pinned apps or app folders. Everything not turned on here follows the main settings.",
                    "Gib einem Bildschirm einen eigenen Look, eine eigene Uhr, rechten Bereich, angeheftete Apps oder App-Ordner. Alles andere folgt den Haupteinstellungen.",
                    "Gib eme Bildschirm en eigete Look, en eigeti Uhr, rächte Bereich, aagheftete Apps oder App-Ordner. Alles anderi folgt de Hauptiistellige.",
                )),
                Row::Hint(self.l(
                    "Own look on this display",
                    "Eigener Look auf diesem Bildschirm",
                    "Eigete Look uf dem Bildschirm",
                )),
                Row::Hint(self.l("Own clock", "Eigene Uhr", "Eigeti Uhr")),
                Row::Hint(self.l(
                    "Own right area",
                    "Eigener rechter Bereich",
                    "Eigete rächte Bereich",
                )),
                Row::Hint(self.l(
                    "Own rule for pinned apps",
                    "Eigene Regel für angeheftete Apps",
                    "Eigeti Regle für aagheftete Apps",
                )),
                Row::Hint(self.l(
                    "Choose the app folders on this display",
                    "App-Ordner für diesen Bildschirm wählen",
                    "App-Ordner für dä Bildschirm uswähle",
                )),
            ];
        }
        let s = &self.e.store.settings;
        let lang = self.lang;
        let mut rows = vec![Row::Hint(self.l(
            "Give a display its own look, clock, right area, pinned apps or app folders. Everything not turned on here follows the main settings.",
            "Gib einem Bildschirm einen eigenen Look, eine eigene Uhr, rechten Bereich, angeheftete Apps oder App-Ordner. Alles andere folgt den Haupteinstellungen.",
            "Gib eme Bildschirm en eigete Look, en eigeti Uhr, rächte Bereich, aagheftete Apps oder App-Ordner. Alles anderi folgt de Hauptiistellige.",
        ))];
        for (number, screen) in win::screens().into_iter().enumerate() {
            let device = screen.device.clone();
            let layout = s.layout_for(&device).cloned().unwrap_or_default();
            let main = if screen.primary {
                self.l(" (main)", " (Haupt)", " (Haupt)")
            } else {
                String::new()
            };
            rows.push(Row::Section(format!(
                "{} {}{main} · {} × {}",
                self.l("Display", "Bildschirm", "Bildschirm"),
                number + 1,
                screen.bounds.width(),
                screen.bounds.height()
            )));
            let flag = |key: &'static str| {
                edit_layout(device.clone(), move |l, v| {
                    l.insert(key.into(), (v != 0).into());
                })
            };
            let number_field = |key: &'static str| {
                edit_layout(device.clone(), move |l, v| {
                    l.insert(key.into(), v.into());
                })
            };
            rows.push(check(
                self.l(
                    "Own look on this display",
                    "Eigener Look auf diesem Bildschirm",
                    "Eigete Look uf dem Bildschirm",
                ),
                layout.appearance,
                flag("AppearanceEnabled"),
            ));
            if layout.appearance {
                rows.push(choice(
                    self.l("Style", "Stil", "Stil"),
                    style_names(lang),
                    layout.style as usize,
                    true,
                    number_field("Style"),
                ));
            }
            rows.push(check(
                self.l("Own clock", "Eigene Uhr", "Eigeti Uhr"),
                layout.clock_enabled,
                flag("ClockEnabled"),
            ));
            if layout.clock_enabled {
                rows.push(choice(
                    self.l("Styled clock", "Design-Uhr", "Design-Uhr"),
                    clock_options(lang),
                    layout.clock_layout as usize,
                    true,
                    number_field("ClockLayout"),
                ));
            }
            rows.push(check(
                self.l(
                    "Own right area",
                    "Eigener rechter Bereich",
                    "Eigete rächte Bereich",
                ),
                layout.native_visibility,
                flag("NativeVisibilityEnabled"),
            ));
            if layout.native_visibility {
                let modes = layout.right_modes.unwrap_or(s.right_modes);
                for (part, label) in right_parts(lang).into_iter().enumerate() {
                    rows.push(choice(
                        label,
                        right_options(lang),
                        RIGHT_ORDER
                            .iter()
                            .position(|&m| m == modes[part])
                            .unwrap_or(0),
                        true,
                        edit_layout(device.clone(), move |l, i| {
                            // Without saved modes the dropdowns show the global ones: start there.
                            let mut modes = modes;
                            if let Some(saved) = l.get("RightModes").and_then(Value::as_array) {
                                for (m, v) in modes.iter_mut().zip(saved) {
                                    *m = v.as_u64().unwrap_or(0).min(3) as u32;
                                }
                            }
                            modes[part] = RIGHT_ORDER[(i as usize).min(3)];
                            l.insert("RightModes".into(), modes.to_vec().into());
                        }),
                    ));
                }
            }
            rows.push(check(
                self.l(
                    "Own rule for pinned apps",
                    "Eigene Regel für angeheftete Apps",
                    "Eigeti Regle für aagheftete Apps",
                ),
                layout.native_pinned,
                flag("NativePinnedEnabled"),
            ));
            if layout.native_pinned {
                rows.push(check(
                    self.l(
                        "Show pinned apps only while Alt is held",
                        "Angeheftete Apps erst mit Alt zeigen",
                        "Aagheftete Apps erscht mit Alt zeige",
                    ),
                    layout.hide_pinned_until_alt,
                    flag("HidePinnedUntilAlt"),
                ));
                rows.push(choice(
                    self.l("Always visible", "Immer sichtbar", "Immer sichtbar"),
                    pinned_options(lang),
                    layout.keep_pinned as usize,
                    layout.hide_pinned_until_alt,
                    number_field("KeepPinnedCount"),
                ));
            }
            if !s.app_stacks.groups.is_empty() {
                rows.push(check(
                    self.l(
                        "Choose the app folders on this display",
                        "App-Ordner für diesen Bildschirm wählen",
                        "App-Ordner für dä Bildschirm uswähle",
                    ),
                    layout.native_stacks,
                    flag("NativeStacksEnabled"),
                ));
                if layout.native_stacks {
                    for group in &s.app_stacks.groups {
                        let key = group.key();
                        rows.push(check(
                            format!("{} {}", self.l("Show", "Zeigen:", "Zeige:"), group.name),
                            layout.visible_stacks.contains(&key),
                            edit_layout(device.clone(), move |l, on| {
                                let mut ids: Vec<String> = l
                                    .get("VisibleStackIds")
                                    .and_then(Value::as_array)
                                    .into_iter()
                                    .flatten()
                                    .filter_map(Value::as_str)
                                    .filter(|id| settings::guid_key(id) != key)
                                    .map(str::to_string)
                                    .collect();
                                if on != 0 {
                                    ids.push(key.clone());
                                }
                                l.insert("VisibleStackIds".into(), ids.into());
                            }),
                        ));
                    }
                }
            }
        }
        rows
    }

    fn workspaces(&self) -> Vec<Row> {
        let s = &self.e.store.settings;
        let lang = self.lang;
        let mut rows = vec![Row::Hint(self.l(
            "A workspace remembers which apps are open and where their windows sit, and brings them back in one step.",
            "Ein Arbeitsbereich merkt sich, welche Apps offen sind und wo ihre Fenster liegen, und stellt sie in einem Schritt wieder her.",
            "En Arbetsbriich merkt sich, weli Apps offe sind und wo ihri Fänschter sind, und stellt sie in eim Schritt wieder här.",
        ))];
        for (index, workspace) in s.workspaces.iter().enumerate() {
            let id = workspace.id.clone();
            rows.push(Row::Item {
                label: format!(
                    "{} · {} {}",
                    workspace.name,
                    workspace.apps.len(),
                    self.l("apps", "Apps", "Apps")
                ),
                buttons: vec![
                    (
                        self.l("Open", "Öffnen", "Öffne"),
                        act(move |_, _| {
                            ENGINE.with_borrow_mut(|e| e.as_mut().map(|e| e.open_workspace(index)));
                        }),
                    ),
                    (
                        self.l("Delete", "Löschen", "Lösche"),
                        act({
                            let id = id.clone();
                            move |shell, _| {
                                edit_workspaces(shell, &id, |list, i| {
                                    list.remove(i);
                                })
                            }
                        }),
                    ),
                ],
            });
            rows.push(check(
                self.l(
                    "Restore when a monitor connects",
                    "Beim Anschließen eines Monitors wiederherstellen",
                    "Bim Aaschlüsse vomne Monitor wiederherstelle",
                ),
                workspace.restore_on_connect,
                act(move |shell, on| {
                    edit_workspaces(shell, &id, move |list, i| {
                        if let Some(w) = list[i].as_object_mut() {
                            w.insert("RestoreOnMonitorConnect".into(), (on != 0).into());
                        }
                    })
                }),
            ));
        }
        rows.push(Row::Field {
            key: "workspace-name",
            label: self.l(
                "Name for a new workspace",
                "Name für einen neuen Arbeitsbereich",
                "Name für en neue Arbetsbriich",
            ),
        });
        rows.push(button(
            self.l(
                "Save open windows as workspace",
                "Offene Fenster als Arbeitsbereich speichern",
                "Offeni Fänschter als Arbetsbriich speichere",
            ),
            act(move |shell, _| {
                let name = ui::field("workspace-name").trim().to_string();
                let name = if name.is_empty() {
                    tr(lang, "Workspace", "Arbeitsbereich", "Arbetsbriich")
                } else {
                    name
                };
                let workspace = crate::workspace::capture(&name);
                save(shell, |e| {
                    let mut list: Vec<Value> = e
                        .store
                        .value("Workspaces")
                        .and_then(Value::as_array)
                        .cloned()
                        .unwrap_or_default();
                    if list.len() < 12 {
                        list.push(workspace);
                    }
                    e.store.set("Workspaces", list.into());
                });
                ui::clear_field("workspace-name");
            }),
        ));
        rows.push(Row::Section(self.l(
            "Window pairs",
            "Fensterpaare",
            "Fänschterpäärli",
        )));
        let mut pair = vec![(
            self.l(
                "Pair two open windows…",
                "Zwei offene Fenster anordnen…",
                "Zwei offeni Fänschter aaordne…",
            ),
            act(|shell, _| crate::pair_windows(shell)),
        )];
        if self.e.pairing.can_undo() {
            pair.push((
                self.l(
                    "Undo pairing",
                    "Anordnung rückgängig",
                    "Aaordnig rückgängig",
                ),
                act(|_, _| {
                    ENGINE.with_borrow_mut(|e| e.as_mut().map(|e| e.pairing.undo()));
                }),
            ));
        }
        rows.push(Row::Buttons(pair));
        rows.push(Row::Hint(self.l(
            "Puts two windows side by side on one monitor. Undo brings back where they were.",
            "Legt zwei Fenster nebeneinander auf einen Monitor. Rückgängig stellt die alten Positionen wieder her.",
            "Leit zwei Fänschter näbenand uf ein Monitor. Rückgängig stellt di alte Positione wieder här.",
        )));
        rows
    }

    fn actions(&self) -> Vec<Row> {
        let s = &self.e.store.settings;
        let lang = self.lang;
        let names = [
            ("Open settings", "Einstellungen öffnen", "Iistellige öffne"),
            ("Folder shelf", "Ordnerstapel", "Ordnerstapel"),
            (
                "Presentation mode",
                "Präsentationsmodus",
                "Präsentationsmodus",
            ),
            ("Work profile", "Profil Arbeit", "Profil Arbet"),
            ("Personal profile", "Profil Privat", "Profil Privat"),
        ];
        let modifiers = [3u32, 5, 6];
        let modifier_names: Vec<String> =
            modifiers.iter().map(|&m| modifier_text(m, lang)).collect();
        let keys: Vec<String> = SHORTCUT_KEYS.iter().map(|&k| key_name(k)).collect();
        let mut rows = vec![Row::Section(self.l(
            "Keyboard shortcuts",
            "Tastenkürzel",
            "Taschtekürzel",
        ))];
        let change = move |slot: usize, part: usize| {
            act(move |shell, v| {
                let current =
                    ENGINE.with_borrow(|e| e.as_ref().map(|e| e.store.settings.shortcuts));
                let Some(mut chords) = current else { return };
                if part == 0 {
                    chords[slot].modifiers = modifiers[(v as usize).min(2)];
                } else if let Some(&key) = SHORTCUT_KEYS.get(v as usize) {
                    chords[slot].key = key;
                }
                let reserved = chords
                    .iter()
                    .any(|c| c.modifiers == 3 && (0x70..=0x7B).contains(&c.key));
                let distinct = chords
                    .iter()
                    .enumerate()
                    .all(|(i, a)| chords[..i].iter().all(|b| b != a));
                if reserved || !distinct {
                    inform(&tr(
                        lang,
                        "This combination is taken. Every action needs its own shortcut, and Ctrl+Alt+F1–F12 belong to the app folders.",
                        "Diese Kombination ist schon vergeben. Jede Aktion braucht ein eigenes Kürzel, und Strg+Alt+F1–F12 gehören den App-Ordnern.",
                        "Die Kombination isch scho vergä. Jedi Aktion bruucht es eigets Kürzel, und Strg+Alt+F1–F12 ghöred de App-Ordner.",
                    ));
                    return;
                }
                let mut map = Map::new();
                for (chord, name) in chords.iter().zip(settings::SHORTCUT_NAMES) {
                    map.insert(
                        name.into(),
                        json!({ "Modifiers": chord.modifiers, "Key": chord.key }),
                    );
                }
                save(shell, |e| e.store.set("Shortcuts", Value::Object(map)));
            })
        };
        for (slot, &(en, de, ch)) in names.iter().enumerate() {
            let chord = s.shortcuts[slot];
            rows.push(Row::Choice {
                label: tr(lang, en, de, ch),
                lists: vec![
                    (
                        modifier_names.clone(),
                        modifiers
                            .iter()
                            .position(|&m| m == chord.modifiers)
                            .unwrap_or(0),
                        change(slot, 0),
                    ),
                    (
                        keys.clone(),
                        SHORTCUT_KEYS
                            .iter()
                            .position(|&k| k == chord.key)
                            .unwrap_or(0),
                        change(slot, 1),
                    ),
                ],
                enabled: true,
            });
        }
        rows.push(Row::Buttons(vec![(
            self.l(
                "Reset shortcuts",
                "Kürzel zurücksetzen",
                "Kürzel zruggsetze",
            ),
            act(|shell, _| {
                save(shell, |e| {
                    e.store.set("Shortcuts", Value::Object(Map::new()))
                })
            }),
        )]));
        rows.push(Row::Hint(self.l(
            "Ctrl+Alt+F1–F12 open app folders. winBar only listens: other apps keep their own shortcuts.",
            "Strg+Alt+F1–F12 öffnen App-Ordner. winBar hört nur mit: andere Apps behalten ihre Kürzel.",
            "Strg+Alt+F1–F12 öffned App-Ordner. winBar lost nur mit: anderi Apps bhaltet ihri Kürzel.",
        )));
        rows.push(Row::Section(self.l("Help", "Hilfe", "Hilf")));
        rows.push(button(
            self.l(
                "Show the welcome tour",
                "Kurzanleitung anzeigen",
                "Churzaaleitig zeige",
            ),
            act(|_, _| ui::show_page(0)),
        ));
        rows.push(Row::Section(self.l("Maintenance", "Wartung", "Wartig")));
        rows.push(Row::Buttons(vec![
            (
                self.l(
                    "Open settings.json",
                    "settings.json öffnen",
                    "settings.json öffne",
                ),
                act(|_, _| shell_open(&settings::Store::default_path().display().to_string())),
            ),
            (
                self.l(
                    "Restart Explorer",
                    "Explorer neu starten",
                    "Explorer neu starte",
                ),
                act(move |_, _| restart_explorer(lang)),
            ),
            (
                self.l(
                    "Reset everything…",
                    "Alles zurücksetzen…",
                    "Alles zruggsetze…",
                ),
                act(move |shell, _| reset_all(shell, lang)),
            ),
        ]));
        rows.push(Row::Hint(self.l(
            "Reset keeps your language and shortcuts and leaves a copy as settings.json.bak.",
            "Zurücksetzen behält Sprache und Kürzel und legt eine Kopie als settings.json.bak ab.",
            "Zruggsetze bhaltet Spraach und Kürzel und leit e Kopie als settings.json.bak ab.",
        )));
        rows
    }

    fn updates(&self) -> Vec<Row> {
        let lang = self.lang;
        let auto = self
            .e
            .store
            .value("AutoUpdates")
            .and_then(Value::as_bool)
            .unwrap_or(true);
        let status = live_value(self.search_mode, String::new(), || {
            crate::update::status(lang)
        });
        let mut rows = vec![
            Row::Hint(format!(
                "winBar {} · {}",
                env!("CARGO_PKG_VERSION"),
                if status.is_empty() {
                    self.l(
                        "Updates come from the stable GitHub releases, checked against GitHub's SHA-256 checksum.",
                        "Updates kommen aus den stabilen GitHub-Releases und werden mit der SHA-256-Prüfsumme von GitHub geprüft.",
                        "Updates chömed us de stabile GitHub-Releases und wärdet mit de SHA-256-Prüefsumme vo GitHub prüeft.",
                    )
                } else {
                    status
                }
            )),
            check(
                self.l("Install updates automatically", "Updates automatisch installieren", "Updates automatisch installiere"),
                auto,
                act(move |shell, on| {
                    save(shell, |e| e.store.set("AutoUpdates", (on != 0).into()));
                    if on != 0 {
                        crate::update::check(false, lang);
                    } else {
                        crate::update::discard_ready();
                    }
                }),
            ),
            Row::Hint(self.l(
                "A downloaded update starts the next time winBar starts, or right away while winBar sits in the tray.",
                "Ein geladenes Update startet beim nächsten Start von winBar, oder sofort, solange winBar im Tray liegt.",
                "Es glades Update startet bim nächschte Start vo winBar, oder grad, solang winBar im Tray lit.",
            )),
        ];
        let mut buttons = vec![(
            self.l(
                "Check for updates now",
                "Jetzt nach Updates suchen",
                "Jetzt nach Updates sueche",
            ),
            act(move |_, _| crate::update::check(true, lang)),
        )];
        if let Some(version) = live_value(self.search_mode, None, crate::update::ready) {
            buttons.insert(
                0,
                (
                    format!(
                        "{} ({version})",
                        self.l(
                            "Restart and update now",
                            "Jetzt neu starten und aktualisieren",
                            "Jetzt neu starte und aktualisiere"
                        )
                    ),
                    act(|shell, _| crate::install_update(shell)),
                ),
            );
        }
        buttons.push((
            self.l(
                "Open the releases page",
                "Release-Seite öffnen",
                "Release-Siite öffne",
            ),
            act(|_, _| shell_open("https://github.com/diffsource/winBar/releases")),
        ));
        rows.push(Row::Buttons(buttons));

        rows.push(Row::Section(self.l(
            "Configuration",
            "Konfiguration",
            "Konfiguration",
        )));
        rows.push(Row::Hint(self.l(
            "Save or load winBar's settings in one file, including app paths, folders, profiles, scenes and workspaces. Windows taskbar switches stay with Windows.",
            "winBar-Einstellungen in einer Datei speichern oder laden, samt App-Pfaden, Ordnern, Profilen, Szenen und Arbeitsbereichen. Windows-Taskleistenoptionen bleiben bei Windows.",
            "winBar-Iistellige i einere Datei speichere oder lade, samt App-Pfad, Ordner, Profil, Szene und Arbetsbriich. Windows-Taskleischteoptione blibed bi Windows.",
        )));
        rows.push(Row::Buttons(vec![
            (
                self.l(
                    "Export config…",
                    "Konfiguration exportieren…",
                    "Konfiguration exportiere…",
                ),
                act(move |_, _| export_config(lang)),
            ),
            (
                self.l(
                    "Import config…",
                    "Konfiguration importieren…",
                    "Konfiguration importiere…",
                ),
                act(move |shell, _| import_config(shell, lang)),
            ),
        ]));

        rows.push(Row::Section(self.l(
            "Holm notch",
            "Holm-Notch",
            "Holm-Notch",
        )));
        rows.push(Row::Hint(self.l(
            "Holm Local is a separate notch app maintained by mschr703. winBar installs it from that fork's stable GitHub release and can check for updates here.",
            "Holm Local ist eine eigene Notch-App von mschr703. winBar installiert sie aus einem stabilen GitHub-Release dieses Forks und kann hier nach Updates suchen.",
            "Holm Local isch e eigeti Notch-App vo mschr703. winBar installiert sie us eme stabile GitHub-Release vo dem Fork und chan da nach Updates sueche.",
        )));
        self.companion_rows(&mut rows, &HOLM);

        rows.push(Row::Section(self.l(
            "Spotlite search",
            "Spotlite-Suche",
            "Spotlite-Suechi",
        )));
        rows.push(Row::Hint(self.l(
            "Spotlite is a Spotlight-style search from the winBar team: Alt+Space finds apps, files and folders and runs quick commands. winBar can install it for you.",
            "Spotlite ist eine Suche im Stil von Spotlight vom winBar-Team: Alt+Leertaste findet Apps, Dateien und Ordner und führt kurze Befehle aus. winBar kann sie für dich installieren.",
            "Spotlite isch e Suechi im Stil vo Spotlight vom winBar-Team: Alt+Leertaste findet Apps, Dateie und Ordner und füehrt churzi Befehl us. winBar chan sie für dich installiere.",
        )));
        self.companion_rows(&mut rows, &crate::companion::SPOTLITE);
        rows
    }

    /// Status line and buttons of an optional companion app.
    fn companion_rows(&self, rows: &mut Vec<Row>, app: &'static Companion) {
        let lang = self.lang;
        let name = app.name;
        if self.search_mode {
            // Index both possible actions without probing the install directory or status locks.
            rows.push(Row::Hint(self.l_dynamic(
                &format!("Install {name}…"),
                &format!("{name} installieren…"),
                &format!("{name} installiere…"),
                &format!("安装 {name}…"),
            )));
            rows.push(Row::Hint(self.l_dynamic(
                &format!("Open {name}"),
                &format!("{name} öffnen"),
                &format!("{name} öffne"),
                &format!("打开 {name}"),
            )));
            if !app.self_updating {
                rows.push(Row::Hint(self.l(
                    "Check for update…",
                    "Nach Update suchen…",
                    "Nach Update sueche…",
                )));
            }
            rows.push(Row::Hint(self.l(
                "View on GitHub",
                "Auf GitHub ansehen",
                "Uf GitHub aaluege",
            )));
            return;
        }
        let installed = app.is_installed();
        let status = app.status(lang);
        let dir = app.install_directory().display().to_string();
        rows.push(Row::Hint(if !status.is_empty() {
            status
        } else if installed && app.self_updating {
            self.l_dynamic(
                &format!("Installed in {dir}. {name} keeps itself up to date."),
                &format!("Installiert in {dir}. {name} hält sich selbst aktuell."),
                &format!("Installiert in {dir}. {name} haltet sich sälber aktuell."),
                &format!("已安装至 {dir}。{name} 会自行更新。"),
            )
        } else if installed {
            self.l_dynamic(
                &format!("Installed in {dir}."),
                &format!("Installiert in {dir}."),
                &format!("Installiert in {dir}."),
                &format!("已安装至 {dir}。"),
            )
        } else {
            self.l(
                "Not installed by winBar.",
                "Nicht über winBar installiert.",
                "Nöd über winBar installiert.",
            )
        }));
        let mut buttons = Vec::new();
        if !app.busy() {
            buttons.push((
                if installed {
                    self.l_dynamic(
                        &format!("Open {name}"),
                        &format!("{name} öffnen"),
                        &format!("{name} öffne"),
                        &format!("打开 {name}"),
                    )
                } else {
                    self.l_dynamic(
                        &format!("Install {name}…"),
                        &format!("{name} installieren…"),
                        &format!("{name} installiere…"),
                        &format!("安装 {name}…"),
                    )
                },
                act(move |_, _| start_companion(app, lang)),
            ));
            if installed && !app.self_updating {
                buttons.push((
                    self.l(
                        "Check for update…",
                        "Nach Update suchen…",
                        "Nach Update sueche…",
                    ),
                    act(move |_, _| app.find_latest(lang)),
                ));
            }
        }
        buttons.push((
            self.l("View on GitHub", "Auf GitHub ansehen", "Uf GitHub aaluege"),
            act(move |_, _| shell_open(app.repository)),
        ));
        rows.push(Row::Buttons(buttons));
    }
}

fn start_companion(app: &'static Companion, lang: Language) {
    let name = app.name;
    if app.is_installed() {
        if !app.launch() {
            app.set_status(
                lang,
                text_dynamic(
                    lang,
                    &format!("{name} could not be started."),
                    &format!("{name} konnte nicht gestartet werden."),
                    &format!("{name} het nöd chöne gstartet wärde."),
                    &format!("无法启动 {name}。"),
                ),
            );
        }
    } else if app.any_running() {
        app.set_status(
            lang,
            text_dynamic(
                lang,
                &format!("{name} is already running on this PC, for example from another download. Use that copy."),
                &format!("{name} läuft bereits auf diesem PC, zum Beispiel aus einem anderen Download. Nutze diese Installation."),
                &format!("{name} lauft scho uf dem PC, zum Bispiel us emne andere Download. Nimm die Installation."),
                &format!("{name} 已在此电脑上运行，例如来自其他下载。请使用该副本。"),
            ),
        );
    } else {
        app.find_latest(lang);
    }
}

/// The user's yes before winBar downloads and runs another app.
pub fn confirm_companion(
    app: &'static Companion,
    release: crate::companion::Release,
    lang: Language,
) {
    let size = release
        .size
        .map(|bytes| format!(" ({:.0} MB)", bytes as f64 / 1_048_576.0))
        .unwrap_or_default();
    let (name, label, asset, url, dir) = (
        app.name,
        release.label(),
        app.release_asset(),
        app.repository,
        app.install_directory().display().to_string(),
    );
    let (origin_en, origin_de, origin_ch, origin_zh, after_en, after_de, after_ch, after_zh) =
        if std::ptr::eq(app, &HOLM) {
            (
                format!("{name} Local is a separate fork maintained by mschr703."),
                format!("{name} Local ist ein eigener Fork von mschr703."),
                format!("{name} Local isch en eigete Fork vo mschr703."),
                format!("{name} Local 是 mschr703 维护的独立派生项目。"),
                " You can check for updates here later.".to_string(),
                " Später kannst du hier nach Updates suchen.".to_string(),
                " Spöter chasch da nach Updates sueche.".to_string(),
                "之后可在此检查更新。".to_string(),
            )
        } else {
            (
                format!("{name} is a separate app from the winBar team."),
                format!("{name} ist eine eigene App vom winBar-Team."),
                format!("{name} isch e eigeti App vom winBar-Team."),
                format!("{name} 是 winBar 团队制作的独立应用。"),
                String::new(),
                String::new(),
                String::new(),
                String::new(),
            )
        };
    let question = text_dynamic(
        lang,
        &format!(
            "Install {name} {label}{size}?\n\n{origin_en} winBar downloads {asset} from {url}, checks it against GitHub's SHA-256 checksum, installs it to\n{dir}\nand starts it.{after_en}"
        ),
        &format!(
            "{name} {label}{size} installieren?\n\n{origin_de} winBar lädt {asset} von {url}, prüft die Datei mit der SHA-256-Prüfsumme von GitHub, installiert sie nach\n{dir}\nund startet sie.{after_de}"
        ),
        &format!(
            "{name} {label}{size} installiere?\n\n{origin_ch} winBar ladet {asset} vo {url}, prüeft d Datei mit de SHA-256-Prüefsumme vo GitHub, installiert sie nach\n{dir}\nund startet sie.{after_ch}"
        ),
        &format!(
            "安装 {name} {label}{size}？\n\n{origin_zh}winBar 将从 {url} 下载 {asset}，使用 GitHub 提供的 SHA-256 校验值验证文件，安装到\n{dir}\n并启动。{after_zh}"
        ),
    );
    if message(&question, 0x1 | 0x20) == 1 {
        // MB_OKCANCEL | MB_ICONQUESTION, IDOK
        app.install(release, lang);
    } else {
        app.set_status(lang, String::new());
    }
}

pub fn companion_installed(app: &'static Companion, lang: Language) {
    if !app.is_installed() {
        app.set_status(
            lang,
            tr(
                lang,
                "The app could not be moved into place.",
                "Die App konnte nicht am Installationsort abgelegt werden.",
                "D App het nöd am Installationsort chöne abgleit werde.",
            ),
        );
        return;
    }
    if !app.launch() {
        let name = app.name;
        app.set_status(
            lang,
            text_dynamic(
                lang,
                &format!("{name} was installed, but Windows could not start it."),
                &format!(
                    "{name} wurde installiert, konnte von Windows aber nicht gestartet werden."
                ),
                &format!("{name} isch installiert, aber Windows het s nöd chöne starte."),
                &format!("{name} 已安装，但 Windows 无法启动它。"),
            ),
        );
        return;
    }
    let text = if std::ptr::eq(app, &HOLM) {
        tr(
            lang,
            "Holm installed. Launch requested. If it stays hidden, check Windows Security.",
            "Holm installiert. Start angefragt. Falls es verborgen bleibt, prüfe Windows-Sicherheit.",
            "Holm installiert. Start agfragt. Falls es verborgä bliibt, prüef Windows-Sicherheit.",
        )
    } else {
        tr(
            lang,
            "Spotlite installed. Launch requested. If it stays hidden, check Windows Security.",
            "Spotlite installiert. Start angefragt. Falls es verborgen bleibt, prüfe Windows-Sicherheit.",
            "Spotlite installiert. Start agfragt. Falls es verborgä bliibt, prüef Windows-Sicherheit.",
        )
    };
    app.set_status(lang, text);
}

fn days_text(days: &[u64], lang: Language) -> String {
    let mut sorted: Vec<u64> = days.iter().copied().filter(|d| *d < 7).collect();
    sorted.sort_unstable();
    sorted.dedup();
    match sorted.as_slice() {
        [] | [0, 1, 2, 3, 4, 5, 6] => tr(lang, "every day", "jeden Tag", "jede Tag"),
        [1, 2, 3, 4, 5] => tr(
            lang,
            "Monday to Friday",
            "Montag bis Freitag",
            "Mäntig bis Friitig",
        ),
        [0, 6] => tr(lang, "weekend", "Wochenende", "Wuchenänd"),
        list => list
            .iter()
            .map(|&d| {
                let (en, de, ch) = DAYS[d as usize];
                tr(lang, en, de, ch)
            })
            .collect::<Vec<_>>()
            .join(", "),
    }
}

fn edit_workspaces(shell: HWND, id: &str, change: impl FnOnce(&mut Vec<Value>, usize)) {
    save(shell, |e| {
        let mut list: Vec<Value> = e
            .store
            .value("Workspaces")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let key = settings::guid_key(id);
        let found = list.iter().position(|w| {
            w.get("Id")
                .and_then(Value::as_str)
                .is_some_and(|i| settings::guid_key(i) == key)
        });
        if let Some(index) = found {
            change(&mut list, index);
        }
        e.store.set("Workspaces", list.into());
    });
}

fn config_filter(lang: Language) -> String {
    tr(
        lang,
        "winBar configuration (*.json)\0*.json",
        "winBar-Konfiguration (*.json)\0*.json",
        "winBar-Konfiguration (*.json)\0*.json",
    )
}

fn export_config(lang: Language) {
    let Some(path) = file_dialog(true, &config_filter(lang), "json", "winBar-config.json") else {
        return;
    };
    let result = ENGINE.with_borrow(|engine| {
        engine.as_ref().map(|engine| {
            engine
                .store
                .export_config(std::path::Path::new(&path), true)
        })
    });
    match result {
        Some(Ok(())) => inform(&tr(
            lang,
            "Configuration exported.",
            "Konfiguration exportiert.",
            "Konfiguration exportiert.",
        )),
        _ => inform(&tr(
            lang,
            "The configuration could not be saved. Check the file name and destination.",
            "Die Konfiguration konnte nicht gespeichert werden. Prüfe Dateiname und Speicherort.",
            "D Konfiguration het nöd chöne gspeicheret wärde. Prüef Dateiname und Speicherort.",
        )),
    }
}

fn import_config(shell: HWND, lang: Language) {
    let Some(path) = file_dialog(false, &config_filter(lang), "json", "") else {
        return;
    };
    let imported = match settings::Store::read_config(std::path::Path::new(&path)) {
        Ok(imported) => imported,
        Err(_) => {
            inform(&tr(
                lang,
                "This file is not a readable full winBar configuration.",
                "Diese Datei ist keine lesbare vollständige winBar-Konfiguration.",
                "Die Datei isch kei läsbari vollständigi winBar-Konfiguration.",
            ));
            return;
        }
    };
    let preview = format!(
        "{}\n\n{} {}\n{} {}\n{} {}\n{} {}\n\n{}",
        tr(
            lang,
            "Replace all current winBar settings with this file?",
            "Alle aktuellen winBar-Einstellungen durch diese Datei ersetzen?",
            "Alli aktuelle winBar-Iistellige mit dere Datei ersetze?",
        ),
        tr(
            lang,
            "Saved with winBar:",
            "Gespeichert mit winBar:",
            "Gspeicheret mit winBar:"
        ),
        imported.app_version(),
        tr(
            lang,
            "Settings entries:",
            "Einstellungseinträge:",
            "Iistelligsiiträg:"
        ),
        imported.key_count(),
        tr(lang, "App folders:", "App-Ordner:", "App-Ordner:"),
        imported.settings().app_stacks.groups.len(),
        tr(lang, "Scenes:", "Szenen:", "Szene:"),
        imported.settings().scenes.len(),
        tr(
            lang,
            "Your current settings will be backed up before import.",
            "Deine aktuellen Einstellungen werden vor dem Import gesichert.",
            "Dini aktuelle Iistellige wärdet vor em Import gsicheret.",
        ),
    );
    if !confirm(&preview) {
        return;
    }
    let result = ENGINE.with_borrow_mut(|engine| {
        engine
            .as_mut()
            .map(|engine| engine.store.apply_config(imported))
    });
    match result {
        Some(Ok(backup)) => {
            crate::change_settings(shell, |_| {});
            ui::rebuild_all();
            let mut message = tr(
                lang,
                "Configuration imported.",
                "Konfiguration importiert.",
                "Konfiguration importiert.",
            );
            if let Some(backup) = backup {
                message.push_str("\n\n");
                message.push_str(&tr(
                    lang,
                    "Previous settings backup:",
                    "Sicherung der vorherigen Einstellungen:",
                    "Sicherig vo de vorherige Iistellige:",
                ));
                message.push('\n');
                message.push_str(&backup.display().to_string());
            }
            inform(&message);
        }
        _ => inform(&tr(
            lang,
            "The configuration could not be imported. Your current settings were kept.",
            "Die Konfiguration konnte nicht importiert werden. Deine aktuellen Einstellungen blieben erhalten.",
            "D Konfiguration het nöd chöne importiert wärde. Dini aktuelle Iistellige sind blibe.",
        )),
    }
}

fn share_design(lang: Language) {
    let package = ENGINE.with_borrow(|e| {
        let s = &e.as_ref()?.store.settings;
        let name = s
            .theme()
            .map(|t| t.name.to_string())
            .unwrap_or_else(|| tr(lang, "My design", "Mein Design", "Mis Design"));
        Some(ThemePackage {
            name,
            description: tr(
                lang,
                "Own winBar design",
                "Eigenes winBar-Design",
                "Eigets winBar-Design",
            ),
            style: s.style,
            color: s.color,
            auto_contrast: s.auto_contrast,
            context_style: s.context_style,
            maximized_style: s.maximized_style,
            dock_shape: s.dock_shape,
        })
    });
    let Some(package) = package else { return };
    let filter_text = tr(
        lang,
        "winBar design (*.json)\0*.json",
        "winBar-Design (*.json)\0*.json",
        "winBar-Design (*.json)\0*.json",
    );
    let Some(path) = file_dialog(
        true,
        &filter_text,
        "json",
        &format!("{}.json", package.name),
    ) else {
        return;
    };
    if let Err(error) = std::fs::write(&path, package.export()) {
        inform(&format!(
            "{}\n{error}",
            tr(
                lang,
                "The design could not be saved.",
                "Design konnte nicht gespeichert werden.",
                "S Design het nöd chöne gspeicheret wärde."
            )
        ));
    }
}

fn load_design(shell: HWND, lang: Language) {
    let filter_text = tr(
        lang,
        "winBar design (*.json)\0*.json",
        "winBar-Design (*.json)\0*.json",
        "winBar-Design (*.json)\0*.json",
    );
    let Some(path) = file_dialog(false, &filter_text, "json", "") else {
        return;
    };
    let Some(theme) = read_small(&path, 16 * 1024)
        .as_deref()
        .and_then(ThemePackage::import)
    else {
        inform(&tr(
            lang,
            "This file is not a valid winBar design.",
            "Diese Datei ist kein gültiges winBar-Design.",
            "Die Datei isch kei gültigs winBar-Design.",
        ));
        return;
    };
    let id = theme.id();
    let mut full = false;
    save(shell, |e| {
        let mut saved: Vec<Value> = e
            .store
            .value("SharedThemes")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        saved.retain(|v| {
            v.as_str()
                .and_then(ThemePackage::import)
                .is_none_or(|t| t.id() != id)
        });
        if saved.len() >= 16 {
            full = true;
            return;
        }
        saved.push(theme.export().into());
        e.store.set("SharedThemes", saved.into());
        apply_package(e, &theme);
    });
    if full {
        inform(&tr(
            lang,
            "Too many designs saved (16 at most).",
            "Zu viele Designs gespeichert (höchstens 16).",
            "Z vill Designs gspeicheret (höchschtens 16).",
        ));
    }
}

fn export_profile(slot: usize, lang: Language) {
    let profile = ENGINE.with_borrow(|e| e.as_ref()?.store.profile(slot).cloned());
    let Some(profile) = profile else {
        inform(&tr(
            lang,
            "Save the current view first.",
            "Speichere zuerst die aktuelle Ansicht.",
            "Speicher zerscht di aktuelli Aasicht.",
        ));
        return;
    };
    let filter_text = tr(
        lang,
        "winBar profile (*.json)\0*.json",
        "winBar-Profil (*.json)\0*.json",
        "winBar-Profil (*.json)\0*.json",
    );
    let Some(path) = file_dialog(true, &filter_text, "json", "winBar-profile.json") else {
        return;
    };
    let text = serde_json::to_string_pretty(&Value::Object(profile)).unwrap_or_default();
    if let Err(error) = std::fs::write(&path, text) {
        inform(&format!(
            "{}\n{error}",
            tr(
                lang,
                "The profile could not be saved.",
                "Profil konnte nicht gespeichert werden.",
                "S Profil het nöd chöne gspeicheret wärde."
            )
        ));
    }
}

fn import_profile(shell: HWND, slot: usize, lang: Language) {
    let filter_text = tr(
        lang,
        "winBar profile (*.json)\0*.json",
        "winBar-Profil (*.json)\0*.json",
        "winBar-Profil (*.json)\0*.json",
    );
    let Some(path) = file_dialog(false, &filter_text, "json", "") else {
        return;
    };
    let parsed = read_small(&path, 256 * 1024)
        .and_then(|t| serde_json::from_str::<Value>(t.trim_start_matches('\u{FEFF}')).ok());
    // Version 1 only, as the C# build: applying any other JSON would reset fields to defaults.
    let profile = parsed.and_then(|v| match v {
        Value::Object(p) if p.get("Version").and_then(Value::as_u64) == Some(1) => Some(p),
        _ => None,
    });
    let Some(profile) = profile else {
        inform(&tr(
            lang,
            "This file is not a valid winBar profile.",
            "Diese Datei ist kein gültiges winBar-Profil.",
            "Die Datei isch kei gültigs winBar-Profil.",
        ));
        return;
    };
    save(shell, |e| {
        let mut profiles: Vec<Value> = e
            .store
            .value("Profiles")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        profiles.resize(2, Value::Null);
        profiles[slot] = Value::Object(profile);
        e.store.set("Profiles", profiles.into());
    });
}

fn reset_all(shell: HWND, lang: Language) {
    if !confirm(&tr(
        lang,
        "Reset every winBar setting? Language and shortcuts stay. A copy is kept as settings.json.bak.",
        "Alle winBar-Einstellungen zurücksetzen? Sprache und Kürzel bleiben. Eine Kopie bleibt als settings.json.bak.",
        "Alli winBar-Iistellige zruggsetze? Spraach und Kürzel bliibet. E Kopie blibt als settings.json.bak.",
    )) {
        return;
    }
    let path = settings::Store::default_path();
    if path.exists() && std::fs::copy(&path, path.with_extension("json.bak")).is_err() {
        inform(&tr(
            lang,
            "Could not make the backup copy, so nothing was reset.",
            "Die Sicherungskopie ging nicht, darum wurde nichts zurückgesetzt.",
            "D Sicherigskopie het nöd klappt, drum isch nüt zruggsetzt worde.",
        ));
        return;
    }
    let kept = ENGINE.with_borrow(|e| {
        let store = &e.as_ref()?.store;
        let mut map = Map::new();
        for key in ["Language", "Shortcuts"] {
            if let Some(value) = store.value(key) {
                map.insert(key.into(), value.clone());
            }
        }
        map.insert("WelcomeSeen".into(), true.into());
        Some(map)
    });
    let Some(kept) = kept else { return };
    if std::fs::write(&path, Value::Object(kept).to_string()).is_ok() {
        crate::run_command(shell, crate::MENU_RELOAD);
    }
}

#[cfg(test)]
mod search_mode_tests {
    use super::{language_option_index, live_value, opacity_color};
    use std::cell::Cell;

    #[test]
    fn search_index_skips_live_reads() {
        let calls = Cell::new(0);
        let read = || {
            calls.set(calls.get() + 1);
            42
        };
        assert_eq!(live_value(true, 7, read), 7);
        assert_eq!(calls.get(), 0);
        assert_eq!(live_value(false, 7, read), 42);
        assert_eq!(calls.get(), 1);
    }

    #[test]
    fn language_picker_marks_legacy_aliases_correctly() {
        for value in ["Deutsch", "German"] {
            assert_eq!(language_option_index(value), 1);
        }
        for value in ["Schwiizerdütsch", "Swiss German"] {
            assert_eq!(language_option_index(value), 2);
        }
        for value in ["简体中文", "Chinese (Simplified)", "zh-CN"] {
            assert_eq!(language_option_index(value), 3);
        }
        assert_eq!(language_option_index("System"), 4);
        assert_eq!(language_option_index("unknown"), 0);
    }

    #[test]
    fn opacity_slider_keeps_the_tint_and_supports_single_percent_steps() {
        assert_eq!(opacity_color(0xAA12_3456, 0), 0x0012_3456);
        assert_eq!(opacity_color(0xAA12_3456, 1), 0x0312_3456);
        assert_eq!(opacity_color(0xAA12_3456, 50), 0x8012_3456);
        assert_eq!(opacity_color(0xAA12_3456, 100), 0xFF12_3456);
    }
}
