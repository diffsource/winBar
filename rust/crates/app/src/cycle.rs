//! Scroll over a taskbar app icon to cycle its windows (WindowCycle.cs).
//!
//! The helper in Explorer sends one bounded `WBC1` event per wheel notch with the icon's AppId.
//! Window discovery happens only then: no hook, process scan or timer for this feature.

use crate::bindings::*;
use crate::win;
use std::collections::HashMap;
use windows_core::PWSTR;

pub struct AppWindow {
    pub handle: HWND,
    pub path: String,
    pub title: String,
    /// Queried only by `app_windows_with_ids`, for an opened app folder.
    pub app_id: Option<String>,
}

/// AppId to EXE path, resolved once through UI Automation.
#[derive(Default)]
pub struct WindowCycle {
    paths: HashMap<String, String>,
}

/// Hosts that are never the app itself (TaskbarAppDiscovery.ExcludedHosts).
const EXCLUDED_HOSTS: [&str; 6] = [
    "ApplicationFrameHost.exe",
    "RuntimeBroker.exe",
    "ShellExperienceHost.exe",
    "StartMenuExperienceHost.exe",
    "SearchHost.exe",
    "dllhost.exe",
];

fn file_name(path: &str) -> &str {
    path.rsplit(['\\', '/']).next().unwrap_or(path)
}

fn launchable(path: &str) -> bool {
    let name = file_name(path);
    !EXCLUDED_HOSTS
        .iter()
        .any(|host| host.eq_ignore_ascii_case(name))
}

impl WindowCycle {
    pub fn activate(&mut self, bar: HWND, app_id: &str, step: i32) {
        if bar.is_null() || app_id.trim().is_empty() {
            return;
        }
        let windows = app_windows();
        if windows.len() < 2 {
            return;
        }
        let key = app_id.to_lowercase();
        let known = self
            .paths
            .get(&key)
            .filter(|path| windows.iter().any(|w| w.path.eq_ignore_ascii_case(path)))
            .cloned();
        let path = match known {
            Some(path) => path,
            None => {
                let Some(path) = discover(bar, app_id, &windows) else {
                    return;
                };
                if self.paths.len() >= 100 {
                    self.paths.clear();
                }
                self.paths.insert(key, path.clone());
                path
            }
        };
        let matching: Vec<isize> = windows
            .iter()
            .filter(|w| w.path.eq_ignore_ascii_case(&path))
            .map(|w| w.handle as isize)
            .collect();
        let foreground = unsafe { GetForegroundWindow() } as isize;
        if let Some(target) = select(&matching, foreground, step) {
            bring(target as HWND);
        }
    }
}

/// WindowCycle.Select: the next window in stable handle order.
pub fn select(windows: &[isize], foreground: isize, step: i32) -> Option<isize> {
    let mut ordered = windows.to_vec();
    ordered.sort_unstable();
    ordered.dedup();
    if ordered.len() < 2 || !matches!(step, 1 | -1) {
        return None;
    }
    let count = ordered.len() as isize;
    let next = match ordered.iter().position(|&w| w == foreground) {
        None if step > 0 => 0,
        None => count - 1,
        Some(index) => (index as isize + step as isize + count) % count,
    };
    ordered.get(next as usize).copied()
}

/// SW_RESTORE would also un-maximize a maximized window, so only minimized windows are restored.
pub fn bring(window: HWND) {
    unsafe {
        if IsIconic(window).as_bool() {
            let _ = ShowWindowAsync(window, 9); // SW_RESTORE
        }
        let _ = SetForegroundWindow(window);
    }
}

/// AppWindows.List: visible top-level app windows of other processes, with EXE path and title.
pub fn app_windows() -> Vec<AppWindow> {
    app_windows_impl(false)
}

/// A folder needs packaged app identities, which cannot safely be inferred from EXE paths.
/// Query each visible process once when the folder opens; regular window scans remain unchanged.
pub fn app_windows_with_ids() -> Vec<AppWindow> {
    app_windows_impl(true)
}

fn app_windows_impl(include_ids: bool) -> Vec<AppWindow> {
    struct Scan {
        windows: Vec<AppWindow>,
        paths: HashMap<u32, Option<String>>,
        ids: HashMap<u32, Option<String>>,
        include_ids: bool,
    }
    unsafe extern "system" fn visit(window: HWND, data: LPARAM) -> windows_core::BOOL {
        let scan = unsafe { &mut *(data as *mut Scan) };
        unsafe {
            if !IsWindowVisible(window).as_bool() {
                return true.into();
            }
            let ex = GetWindowLongPtrW(window, -20) as u32; // GWL_EXSTYLE
            let app_window = ex & 0x40000 != 0; // WS_EX_APPWINDOW
            if (ex & 0x80 != 0 || !GetWindow(window, 4).is_null()) && !app_window {
                return true.into(); // tool or owned window
            }
            let mut cloaked = 0u32;
            if DwmGetWindowAttribute(window, 14, (&mut cloaked as *mut u32).cast(), 4).is_ok()
                && cloaked != 0
            {
                return true.into();
            }
        }
        let pid = win::window_process(window);
        if pid == 0 || pid == std::process::id() {
            return true.into();
        }
        let path = scan
            .paths
            .entry(pid)
            .or_insert_with(|| win::process_path(pid))
            .clone();
        let Some(path) = path.filter(|p| !file_name(p).eq_ignore_ascii_case("explorer.exe")) else {
            return true.into();
        };
        let mut title = [0u16; 512];
        let length =
            unsafe { GetWindowTextW(window, PWSTR(title.as_mut_ptr()), title.len() as i32) };
        if length > 0 {
            let app_id = if scan.include_ids {
                scan.ids
                    .entry(pid)
                    .or_insert_with(|| win::process_app_id(pid))
                    .clone()
            } else {
                None
            };
            scan.windows.push(AppWindow {
                handle: window,
                path,
                title: String::from_utf16_lossy(&title[..(length as usize).min(title.len())]),
                app_id,
            });
        }
        true.into()
    }
    let mut scan = Scan {
        windows: Vec::new(),
        paths: HashMap::new(),
        ids: HashMap::new(),
        include_ids,
    };
    let _ = unsafe { EnumWindows(Some(visit), &mut scan as *mut Scan as LPARAM) };
    scan.windows
}

/// Removes Explorer's "- 2 running windows" suffix from a taskbar button name
/// (TaskbarAppDiscovery.RunningSuffix, English and German).
pub fn strip_running_suffix(name: &str) -> &str {
    let Some(at) = name.rfind(" - ") else {
        return name;
    };
    let rest = name[at + 3..].trim_start();
    let digits = rest.chars().take_while(char::is_ascii_digit).count();
    if digits == 0 {
        return name;
    }
    let words = rest[digits..].trim().to_lowercase();
    let words: Vec<&str> = words.split_whitespace().collect();
    let running = matches!(
        words.as_slice(),
        ["running", "window" | "windows"]
            | ["running", "window" | "windows", "pinned"]
            | ["ausgeführte" | "ausgeführtes" | "ausgeführten", "fenster"]
            | [
                "ausgeführte" | "ausgeführtes" | "ausgeführten",
                "fenster",
                "angeheftet"
            ]
    );
    if running { name[..at].trim_end() } else { name }
}

/// The EXE behind a taskbar button name (TaskbarAppDiscovery.MatchPath).
/// shortcut: matches by window title and EXE name only, not by the file description
/// (RunningAppPickerDialog.DisplayName); add it if an app's button name matches neither.
pub fn match_path<'a>(name: &str, windows: &'a [AppWindow]) -> Option<&'a str> {
    let suffix = format!(" - {}", name.to_lowercase());
    let by_title = windows.iter().find(|w| {
        launchable(&w.path)
            && (w.title.eq_ignore_ascii_case(name) || w.title.to_lowercase().ends_with(&suffix))
    });
    by_title
        .or_else(|| {
            windows.iter().find(|w| {
                let stem = file_name(&w.path);
                let stem = stem.rsplit_once('.').map_or(stem, |(stem, _)| stem);
                launchable(&w.path) && stem.eq_ignore_ascii_case(name)
            })
        })
        .map(|w| w.path.as_str())
}

/// TaskbarAppDiscovery.List for one AppId. Packaged apps (`!` in the AppId) have no EXE to match.
fn discover(bar: HWND, app_id: &str, windows: &[AppWindow]) -> Option<String> {
    if app_id.contains('!') {
        return None;
    }
    taskbar_apps(bar, windows)
        .into_iter()
        .find(|app| app.app_id.eq_ignore_ascii_case(app_id))?
        .launch_path
}

/// A taskbar app button, from UI Automation (`TaskbarApp`).
pub struct TaskbarApp {
    pub app_id: String,
    pub name: String,
    pub launch_path: Option<String>,
    pub bounds: win::Rect,
}

/// TaskbarAppDiscovery.List: the app buttons of one taskbar, with the EXE matched by button name.
pub fn taskbar_apps(bar: HWND, windows: &[AppWindow]) -> Vec<TaskbarApp> {
    let mut apps: Vec<TaskbarApp> = Vec::new();
    let Some(automation) = crate::colors::create::<IUIAutomation>(&CUIAutomation) else {
        return apps;
    };
    let Ok(condition) = (unsafe { automation.CreateTrueCondition() }) else {
        return apps;
    };
    let read = |value: windows_core::Result<windows_core::BSTR>| {
        value
            .map(|s| String::from_utf16_lossy(&s))
            .unwrap_or_default()
    };
    for host in xaml_hosts(bar) {
        let Ok(root) = (unsafe { automation.ElementFromHandle(host.cast()) }) else {
            continue;
        };
        let Ok(all) = (unsafe { root.FindAll(4, &condition) }) else {
            continue; // TreeScope_Descendants; Explorer can rebuild its tree meanwhile
        };
        let count = unsafe { all.Length() }.unwrap_or(0);
        for index in 0..count {
            // One disappearing button must not end the search.
            let Ok(element) = (unsafe { all.GetElement(index) }) else {
                continue;
            };
            let class = read(unsafe { element.CurrentClassName() });
            if !matches!(
                class.as_str(),
                "Taskbar.TaskListButtonAutomationPeer"
                    | "Taskbar.TaskListLabeledButtonAutomationPeer"
            ) {
                continue;
            }
            let id = read(unsafe { element.CurrentAutomationId() });
            let Some(id) = id
                .get(..7)
                .filter(|p| p.eq_ignore_ascii_case("Appid: "))
                .map(|_| id[7..].trim().to_string())
                .filter(|id| !id.is_empty())
            else {
                continue;
            };
            if apps.iter().any(|a| a.app_id.eq_ignore_ascii_case(&id)) {
                continue;
            }
            let full = read(unsafe { element.CurrentName() });
            let name = match strip_running_suffix(full.trim()) {
                "" => id.clone(),
                name => name.to_string(),
            };
            let launch_path = if id.contains('!') {
                None
            } else {
                match_path(&name, windows).map(str::to_string)
            };
            let r = unsafe { element.CurrentBoundingRectangle() }.unwrap_or_default();
            apps.push(TaskbarApp {
                app_id: id,
                name,
                launch_path,
                bounds: win::Rect {
                    left: r.left,
                    top: r.top,
                    right: r.right,
                    bottom: r.bottom,
                },
            });
        }
    }
    apps
}

/// The XAML island windows of a taskbar, where its UI Automation tree starts.
fn xaml_hosts(bar: HWND) -> Vec<HWND> {
    unsafe extern "system" fn visit(child: HWND, data: LPARAM) -> windows_core::BOOL {
        let hosts = unsafe { &mut *(data as *mut Vec<HWND>) };
        let class = win::class_name(child);
        if class == "Windows.UI.Composition.DesktopWindowContentBridge"
            || class == "Windows.UI.Input.InputSite.WindowClass"
        {
            hosts.push(child);
        }
        true.into()
    }
    let mut hosts: Vec<HWND> = Vec::new();
    let _ = unsafe { EnumChildWindows(bar, Some(visit), &mut hosts as *mut Vec<HWND> as LPARAM) };
    hosts.dedup();
    hosts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cycles_in_stable_handle_order() {
        let windows = [0x30, 0x10, 0x20];
        assert_eq!(select(&windows, 0x20, 1), Some(0x30));
        assert_eq!(select(&windows, 0x20, -1), Some(0x10));
        assert_eq!(select(&windows, 0x30, 1), Some(0x10));
        assert_eq!(select(&windows, 0x10, -1), Some(0x30));
        assert_eq!(select(&windows, 0x99, 1), Some(0x10));
        assert_eq!(select(&windows, 0x99, -1), Some(0x30));
        assert_eq!(select(&[0x10, 0x10], 0x10, 1), None);
    }

    #[test]
    fn running_suffix_is_removed_in_english_and_german() {
        assert_eq!(
            strip_running_suffix("Google Chrome - 2 running windows"),
            "Google Chrome"
        );
        assert_eq!(
            strip_running_suffix("Notes - 1 running window pinned"),
            "Notes"
        );
        assert_eq!(
            strip_running_suffix("Firefox - 3 ausgeführte Fenster angeheftet"),
            "Firefox"
        );
        assert_eq!(strip_running_suffix("Report - 2024"), "Report - 2024");
        assert_eq!(strip_running_suffix("Plain"), "Plain");
    }

    #[test]
    fn button_name_matches_title_then_exe_name() {
        let window = |path: &str, title: &str| AppWindow {
            handle: core::ptr::null_mut(),
            path: path.into(),
            title: title.into(),
            app_id: None,
        };
        let windows = [
            window(
                r"C:\Windows\System32\ApplicationFrameHost.exe",
                "Google Chrome",
            ),
            window(r"C:\Apps\chrome.exe", "Inbox - Google Chrome"),
            window(r"C:\Apps\firefox.exe", "News — Mozilla Firefox"),
        ];
        assert_eq!(
            match_path("Google Chrome", &windows),
            Some(r"C:\Apps\chrome.exe")
        );
        assert_eq!(
            match_path("Firefox", &windows),
            Some(r"C:\Apps\firefox.exe")
        );
        assert_eq!(match_path("Paint", &windows), None);
    }
}
