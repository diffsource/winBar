//! Small Win32 helpers shared by the engine and the shell.

use crate::bindings::*;
use windows_core::{PCWSTR, PWSTR};

pub const HWND_MESSAGE: HWND = -3isize as HWND;
pub const HWND_BROADCAST: HWND = 0xFFFF as HWND;

pub fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}

/// Copies a NUL-terminated UTF-16 buffer into a `String`.
pub fn from_wide(buffer: &[u16]) -> String {
    let end = buffer.iter().position(|&c| c == 0).unwrap_or(buffer.len());
    String::from_utf16_lossy(&buffer[..end])
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl Rect {
    pub fn width(&self) -> i32 {
        self.right - self.left
    }
    pub fn height(&self) -> i32 {
        self.bottom - self.top
    }
    pub fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.left && x < self.right && y >= self.top && y < self.bottom
    }
    /// The overlap; width or height is 0 when there is none.
    pub fn intersect(&self, other: &Rect) -> Rect {
        let left = self.left.max(other.left);
        let top = self.top.max(other.top);
        Rect {
            left,
            top,
            right: self.right.min(other.right).max(left),
            bottom: self.bottom.min(other.bottom).max(top),
        }
    }
}

impl From<RECT> for Rect {
    fn from(r: RECT) -> Self {
        Self {
            left: r.left,
            top: r.top,
            right: r.right,
            bottom: r.bottom,
        }
    }
}

pub fn window_rect(window: HWND) -> Option<Rect> {
    let mut rect = RECT::default();
    unsafe { GetWindowRect(window, &mut rect) }
        .as_bool()
        .then(|| rect.into())
}

pub fn find_window(class: &str) -> HWND {
    let class = wide(class);
    unsafe { FindWindowW(PCWSTR(class.as_ptr()), PCWSTR::null()) }
}

pub fn find_message_window(class: &str) -> HWND {
    let class = wide(class);
    unsafe {
        FindWindowExW(
            HWND_MESSAGE,
            core::ptr::null_mut(),
            PCWSTR(class.as_ptr()),
            PCWSTR::null(),
        )
    }
}

/// The primary taskbar first, then the secondary ones.
pub fn taskbar_windows() -> Vec<HWND> {
    let mut bars = Vec::new();
    let main = find_window("Shell_TrayWnd");
    if !main.is_null() {
        bars.push(main);
    }
    let class = wide("Shell_SecondaryTrayWnd");
    let mut next: HWND = core::ptr::null_mut();
    loop {
        next = unsafe {
            FindWindowExW(
                core::ptr::null_mut(),
                next,
                PCWSTR(class.as_ptr()),
                PCWSTR::null(),
            )
        };
        if next.is_null() {
            return bars;
        }
        bars.push(next);
    }
}

pub fn class_name(window: HWND) -> String {
    let mut name = [0u16; 64];
    let length = unsafe { GetClassNameW(window, PWSTR(name.as_mut_ptr()), 64) };
    String::from_utf16_lossy(&name[..length.clamp(0, 64) as usize])
}

pub fn window_process(window: HWND) -> u32 {
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(window, &mut pid) };
    pid
}

#[derive(Clone, Debug, PartialEq)]
pub struct Screen {
    pub handle: HMONITOR,
    /// `\\.\DISPLAY1`, the name MonitorLayout.DeviceName stores.
    pub device: String,
    pub bounds: Rect,
    /// Working area: the bounds without taskbars and docked app bars.
    pub work: Rect,
    pub primary: bool,
}

fn screen_info(monitor: HMONITOR) -> Option<Screen> {
    let mut info = MONITORINFOEXW::default();
    info.base.cbSize = size_of::<MONITORINFOEXW>() as u32;
    unsafe { GetMonitorInfoW(monitor, &mut info as *mut MONITORINFOEXW as LPMONITORINFO) }
        .as_bool()
        .then(|| Screen {
            handle: monitor,
            device: from_wide(&info.szDevice),
            bounds: info.base.rcMonitor.into(),
            work: info.base.rcWork.into(),
            primary: info.base.dwFlags & 1 != 0, // MONITORINFOF_PRIMARY
        })
}

pub fn screens() -> Vec<Screen> {
    unsafe extern "system" fn collect(
        monitor: HMONITOR,
        _: HDC,
        _: LPRECT,
        data: LPARAM,
    ) -> windows_core::BOOL {
        let list = unsafe { &mut *(data as *mut Vec<Screen>) };
        list.extend(screen_info(monitor));
        true.into()
    }
    let mut list: Vec<Screen> = Vec::new();
    let _ = unsafe {
        EnumDisplayMonitors(
            core::ptr::null_mut(),
            core::ptr::null(),
            Some(collect),
            &mut list as *mut _ as LPARAM,
        )
    };
    list
}

/// `Screen.FromHandle`: the monitor nearest to the window.
pub fn screen_of(window: HWND) -> Option<Screen> {
    if window.is_null() {
        return None;
    }
    screen_info(unsafe { MonitorFromWindow(window, 2) }) // MONITOR_DEFAULTTONEAREST
}

/// MonitorTaskbars.ScreenIndex: auto-hidden taskbars sit mostly outside their monitor, so match
/// the screen edge the bar rests on, including the one-pixel edge used while hidden.
pub fn screen_index(bar: Rect, screens: &[Rect]) -> Option<usize> {
    let horizontal = bar.width() >= bar.height();
    let mut best = None;
    let (mut best_distance, mut best_overlap) = (i32::MAX, 0);
    for (i, screen) in screens.iter().enumerate() {
        let overlap = if horizontal {
            (bar.right.min(screen.right) - bar.left.max(screen.left)).max(0)
        } else {
            (bar.bottom.min(screen.bottom) - bar.top.max(screen.top)).max(0)
        };
        if overlap == 0 {
            continue;
        }
        let distance = if horizontal {
            (bar.top - screen.top)
                .abs()
                .min((bar.bottom - screen.bottom).abs())
                .min(
                    (bar.bottom - screen.top - 1)
                        .abs()
                        .min((bar.top - screen.bottom + 1).abs()),
                )
        } else {
            (bar.left - screen.left)
                .abs()
                .min((bar.right - screen.right).abs())
                .min(
                    (bar.right - screen.left - 1)
                        .abs()
                        .min((bar.left - screen.right + 1).abs()),
                )
        };
        if distance < best_distance || (distance == best_distance && overlap > best_overlap) {
            best = Some(i);
            best_distance = distance;
            best_overlap = overlap;
        }
    }
    best
}

pub struct Taskbar {
    pub handle: HWND,
    pub bounds: Rect,
    pub screen: Screen,
}

/// MonitorTaskbars.Enumerate.
pub fn taskbars() -> Vec<Taskbar> {
    let screens = screens();
    let rects: Vec<Rect> = screens.iter().map(|s| s.bounds).collect();
    taskbar_windows()
        .into_iter()
        .filter_map(|handle| {
            let bounds = window_rect(handle).filter(|r| r.width() > 0 && r.height() > 0)?;
            let screen = screens.get(screen_index(bounds, &rects)?)?.clone();
            Some(Taskbar {
                handle,
                bounds,
                screen,
            })
        })
        .collect()
}

pub fn cursor() -> (i32, i32) {
    let mut point = POINT::default();
    let _ = unsafe { GetCursorPos(&mut point) };
    (point.x, point.y)
}

pub fn alt_down() -> bool {
    let state = unsafe { GetAsyncKeyState(0x12) }; // VK_MENU
    state < 0
}

/// A DWORD under HKEY_CURRENT_USER.
pub fn user_dword(key: &str, value: &str) -> Option<u32> {
    let (key, value) = (wide(key), wide(value));
    let mut data = 0u32;
    let mut size = 4u32;
    let status = unsafe {
        RegGetValueW(
            0x8000_0001usize as HKEY, // HKEY_CURRENT_USER
            PCWSTR(key.as_ptr()),
            PCWSTR(value.as_ptr()),
            0x10, // RRF_RT_REG_DWORD
            core::ptr::null_mut(),
            &mut data as *mut u32 as PVOID,
            &mut size,
        )
    };
    (status == 0).then_some(data)
}

const HKEY_CURRENT_USER: HKEY = 0x8000_0001usize as HKEY;

/// Whether a value of any type exists under HKEY_CURRENT_USER.
pub fn user_value_exists(key: &str, value: &str) -> bool {
    let (key, value) = (wide(key), wide(value));
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            PCWSTR(key.as_ptr()),
            PCWSTR(value.as_ptr()),
            0xFFFF, // RRF_RT_ANY
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
        )
    };
    status == 0
}

/// Writes a REG_SZ under HKEY_CURRENT_USER, or deletes the value when `data` is `None`.
pub fn set_user_string(key: &str, value: &str, data: Option<&str>) -> bool {
    let (key, value) = (wide(key), wide(value));
    let status = unsafe {
        match data {
            Some(data) => {
                let data = wide(data);
                RegSetKeyValueW(
                    HKEY_CURRENT_USER,
                    PCWSTR(key.as_ptr()),
                    PCWSTR(value.as_ptr()),
                    1, // REG_SZ
                    data.as_ptr().cast(),
                    (data.len() * 2) as u32,
                )
            }
            None => RegDeleteKeyValueW(
                HKEY_CURRENT_USER,
                PCWSTR(key.as_ptr()),
                PCWSTR(value.as_ptr()),
            ),
        }
    };
    status == 0 || (data.is_none() && status == 2) // ERROR_FILE_NOT_FOUND: already gone
}

/// Writes a REG_DWORD under HKEY_CURRENT_USER, creating the key if needed.
pub fn set_user_dword(key: &str, value: &str, data: u32) -> bool {
    let (key, value) = (wide(key), wide(value));
    let status = unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            PCWSTR(key.as_ptr()),
            PCWSTR(value.as_ptr()),
            4, // REG_DWORD
            (&data as *const u32).cast(),
            4,
        )
    };
    status == 0
}

/// Taskbar.Notify: Explorer re-reads its taskbar options.
pub fn notify_tray_settings() {
    let area = wide("TraySettings");
    let mut result = 0;
    let _ = unsafe {
        SendMessageTimeoutW(
            0xFFFF as HWND, // HWND_BROADCAST
            0x001A,         // WM_SETTINGCHANGE
            0,
            area.as_ptr() as LPARAM,
            2, // SMTO_ABORTIFHUNG
            1000,
            &mut result,
        )
    };
}

/// Turns Windows auto-hide on or off (ABM_SETSTATE).
pub fn set_taskbar_auto_hide(on: bool) {
    let mut data = APPBARDATA {
        cbSize: size_of::<APPBARDATA>() as u32,
        hWnd: find_window("Shell_TrayWnd"),
        lParam: if on { 1 } else { 2 }, // ABS_AUTOHIDE : ABS_ALWAYSONTOP
        ..Default::default()
    };
    let _ = unsafe { SHAppBarMessage(10, &mut data) };
}

/// Windows auto-hides the taskbar (ABM_GETSTATE).
pub fn taskbar_auto_hides() -> bool {
    let mut data = APPBARDATA {
        cbSize: size_of::<APPBARDATA>() as u32,
        hWnd: find_window("Shell_TrayWnd"),
        ..Default::default()
    };
    let state = unsafe { SHAppBarMessage(4, &mut data) }; // ABM_GETSTATE
    state & 1 != 0 // ABS_AUTOHIDE
}

/// Taskbar.LooksFullscreen: covers the screen without the frame of an ordinary maximized window.
pub fn looks_fullscreen(window: Rect, screen: Rect, maximized: bool, style: u32) -> bool {
    if window.left > screen.left + 2
        || window.top > screen.top + 2
        || window.right < screen.right - 2
        || window.bottom < screen.bottom - 2
    {
        return false;
    }
    const WS_CAPTION: u32 = 0x00C0_0000;
    // A normal maximized window extends its resize frame just past the monitor edge or keeps a
    // caption. F11 and borderless games usually remove that frame, even when reported maximized.
    let ordinary_maximized = maximized
        && (style & WS_CAPTION == WS_CAPTION
            || window.left < screen.left - 2
            || window.top < screen.top - 2
            || window.right > screen.right + 2
            || window.bottom > screen.bottom + 2);
    !ordinary_maximized
}

/// Taskbar.CoveredByFullscreenWindow: the foreground window looks fullscreen on this bar's screen.
pub fn covered_by_fullscreen(screen: Rect) -> bool {
    let foreground = unsafe { GetForegroundWindow() };
    if foreground.is_null() || foreground == find_window("Shell_TrayWnd") {
        return false;
    }
    let Some(rect) = window_rect(foreground) else {
        return false;
    };
    let maximized = unsafe { IsZoomed(foreground) }.as_bool();
    let style = unsafe { GetWindowLongPtrW(foreground, -16) } as u32; // GWL_STYLE
    looks_fullscreen(rect, screen, maximized, style)
}

pub fn system_uses_light_theme() -> bool {
    user_dword(
        r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
        "SystemUsesLightTheme",
    )
    .is_some_and(|v| v != 0)
}

/// Full image path of a process, `None` when it cannot be opened (for example elevated).
pub fn process_path(pid: u32) -> Option<String> {
    unsafe {
        let process = OpenProcess(0x1000, false.into(), pid); // PROCESS_QUERY_LIMITED_INFORMATION
        if process.is_null() {
            return None;
        }
        let mut buffer = [0u16; 1024];
        let mut size = buffer.len() as u32;
        let ok =
            QueryFullProcessImageNameW(process, 0, PWSTR(buffer.as_mut_ptr()), &mut size).as_bool();
        let _ = CloseHandle(process);
        ok.then(|| String::from_utf16_lossy(&buffer[..size as usize]))
    }
}

/// A packaged process's exact AppUserModelId. Resolve this only for an opened app folder:
/// ordinary taskbar refreshes and window discovery continue to use the cheap path scan.
pub fn process_app_id(pid: u32) -> Option<String> {
    unsafe {
        let process = OpenProcess(0x1000, false.into(), pid); // PROCESS_QUERY_LIMITED_INFORMATION
        if process.is_null() {
            return None;
        }
        let mut buffer = [0u16; 512];
        let mut length = buffer.len() as u32;
        let status = GetApplicationUserModelId(process, &mut length, PWSTR(buffer.as_mut_ptr()));
        let _ = CloseHandle(process);
        if status != 0 || length <= 1 || length as usize > buffer.len() {
            return None;
        }
        String::from_utf16(&buffer[..length as usize - 1]).ok()
    }
}

pub fn exe_dir() -> std::path::PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|p| p.to_path_buf()))
        .unwrap_or_default()
}

/// SetWindowCompositionAttribute is undocumented (TranslucentTB uses it too); not in Windows metadata.
mod composition {
    #[repr(C)]
    pub struct AccentPolicy {
        pub state: i32,
        pub flags: i32,
        pub color: u32,
        pub animation: i32,
    }
    #[repr(C)]
    pub struct Data {
        pub attribute: i32,
        pub data: *mut core::ffi::c_void,
        pub size: u32,
    }
    windows_core::link!("user32.dll" "system" fn SetWindowCompositionAttribute(window: *mut core::ffi::c_void, data: *mut Data) -> i32);
}

/// Accent state 0 off, 2 transparent gradient, 3 blur, 4 acrylic; `abgr` is the tint.
pub fn set_accent(window: HWND, state: i32, abgr: u32) -> bool {
    let mut policy = composition::AccentPolicy {
        state,
        flags: if state == 4 { 0 } else { 2 },
        color: abgr,
        animation: 0,
    };
    let mut data = composition::Data {
        attribute: 19, // WCA_ACCENT_POLICY
        data: &mut policy as *mut _ as *mut core::ffi::c_void,
        size: size_of::<composition::AccentPolicy>() as u32,
    };
    unsafe { composition::SetWindowCompositionAttribute(window.cast(), &mut data) != 0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(left: i32, top: i32, right: i32, bottom: i32) -> Rect {
        Rect {
            left,
            top,
            right,
            bottom,
        }
    }

    #[test]
    fn screen_index_matches_the_edge_an_auto_hidden_bar_rests_on() {
        let screens = [r(0, 0, 1920, 1080), r(1920, 0, 3840, 1080)];
        assert_eq!(screen_index(r(0, 1032, 1920, 1080), &screens), Some(0));
        assert_eq!(screen_index(r(1920, 1078, 3840, 1126), &screens), Some(1)); // hidden, 2 px visible
        assert_eq!(screen_index(r(5000, 0, 5100, 48), &screens), None);
    }
}
