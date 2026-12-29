//! Extras for an auto-hidden taskbar: entrance motion, the fullscreen reveal fix and the edge
//! handle. Ports of Taskbar.ObserveEntrance (Program.cs), FullscreenTaskbarReveal.cs and
//! TaskbarEdgeHandle.cs.
//!
//! Entrance and edge handle react to Explorer moving its taskbar windows (a location WinEvent on
//! Explorer). The fullscreen fix needs the pointer position, so it runs on the pointer timer, and
//! only while a fullscreen-looking window is in front.

use crate::bindings::*;
use crate::win::{self, Rect, Taskbar};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};
use windows_core::PCWSTR;

const NON_RUDE: &str = "NonRudeHWND";
const HWND_TOPMOST: HWND = -1isize as HWND;
/// SWP_NOSIZE | SWP_NOMOVE | SWP_NOACTIVATE
const SWP_KEEP: u32 = 0x0001 | 0x0002 | 0x0010;

#[derive(Default)]
pub struct AutoHide {
    /// ABM_GETSTATE, re-read at most once a second.
    cached: Option<(bool, Instant)>,
    /// Entrance: whether each bar was hidden at its last location event.
    was_hidden: HashMap<isize, bool>,
    // Fullscreen reveal
    edge: Option<(isize, Instant)>,
    next_raise: Option<Instant>,
    /// Window we marked as not fullscreen: handle, process, and whether we set the property.
    marked: Option<(isize, u32, bool)>,
    taskbar_list: Option<ITaskbarList2>,
    /// Edge handle windows by taskbar.
    pills: HashMap<isize, HWND>,
}

/// FullscreenTaskbarReveal.AtHiddenEdge: the pointer rests on the 2 px edge of a hidden horizontal bar.
pub fn at_hidden_edge((x, y): (i32, i32), screen: Rect, bar: Rect) -> bool {
    if bar.width() < bar.height() * 3
        || bar.intersect(&screen).height() > 3
        || x < screen.left.max(bar.left)
        || x >= screen.right.min(bar.right)
    {
        return false;
    }
    let bottom = (bar.top - screen.bottom).abs() < (bar.bottom - screen.top).abs();
    if bottom {
        y >= screen.bottom - 2 && y < screen.bottom
    } else {
        y >= screen.top && y < screen.top + 2
    }
}

fn hidden(bar: &Taskbar) -> bool {
    bar.bounds.intersect(&bar.screen.bounds).height() <= 3
}

impl AutoHide {
    /// Remember the current positions before listening for Explorer's next location event.
    /// Otherwise the first reveal after startup has no preceding hidden event to compare with.
    pub fn seed_entrance(&mut self, bars: &[Taskbar]) {
        for bar in bars {
            self.was_hidden
                .entry(bar.handle as isize)
                .or_insert_with(|| {
                    let visible = bar.bounds.intersect(&bar.screen.bounds);
                    visible.height() <= 2 || visible.width() <= 2
                });
        }
    }

    pub fn enabled(&mut self) -> bool {
        let now = Instant::now();
        match self.cached {
            Some((on, at)) if now - at < Duration::from_secs(1) => on,
            _ => {
                let on = win::taskbar_auto_hides();
                self.cached = Some((on, now));
                on
            }
        }
    }

    /// A taskbar moved. Returns true when its native auto-hide reveal just began, the moment
    /// the entrance motion starts (Taskbar.ObserveEntrance).
    pub fn reveal_started(&mut self, bar: HWND) -> bool {
        if !unsafe { IsWindowVisible(bar) }.as_bool() {
            return false;
        }
        let (Some(rect), Some(screen)) = (win::window_rect(bar), win::screen_of(bar)) else {
            return false;
        };
        let visible = rect.intersect(&screen.bounds);
        let hidden = visible.height() <= 2 || visible.width() <= 2;
        let was_hidden = self.was_hidden.insert(bar as isize, hidden);
        was_hidden == Some(true) && !hidden
    }

    pub fn forget_entrance(&mut self) {
        self.was_hidden.clear();
    }

    /// Needed on the pointer timer: a fullscreen-looking maximized window is in front, or a
    /// window is still marked.
    pub fn fullscreen_watch(&mut self, hide_taskbar: bool, bars: &[Taskbar]) -> bool {
        if self.marked.is_some() {
            return true;
        }
        let foreground = unsafe { GetForegroundWindow() };
        !hide_taskbar
            && !foreground.is_null()
            && unsafe { IsZoomed(foreground) }.as_bool()
            && self.enabled()
            && bars
                .iter()
                .any(|bar| win::covered_by_fullscreen(bar.screen.bounds))
    }

    /// FullscreenTaskbarReveal.Poll. Borderless maximized windows can be taken for fullscreen
    /// by Explorer and cover even the last taskbar pixel: after the pointer rests 220 ms on the
    /// hidden edge, mark the window as not fullscreen and raise the bar again.
    pub fn poll_fullscreen(&mut self, hide_taskbar: bool) {
        let now = Instant::now();
        let foreground = unsafe { GetForegroundWindow() };
        if let Some((window, _, _)) = self.marked
            && (window != foreground as isize || !unsafe { IsZoomed(foreground) }.as_bool())
        {
            self.release_marked();
        }
        if hide_taskbar || !self.enabled() {
            self.release_marked();
            self.edge = None;
            return;
        }
        let pointer = win::cursor();
        let Some(screen) = win::screens()
            .into_iter()
            .find(|s| s.bounds.contains(pointer.0, pointer.1))
        else {
            self.edge = None;
            return;
        };
        if pointer.1 > screen.bounds.top + 1 && pointer.1 < screen.bounds.bottom - 2 {
            self.edge = None;
            return;
        }
        let Some(bar) = win::taskbars()
            .into_iter()
            .find(|bar| at_hidden_edge(pointer, bar.screen.bounds, bar.bounds))
        else {
            self.edge = None;
            return;
        };
        if !win::covered_by_fullscreen(bar.screen.bounds)
            || !unsafe { IsZoomed(foreground) }.as_bool()
        {
            if self
                .marked
                .is_some_and(|(w, _, _)| w == foreground as isize)
            {
                self.release_marked();
            }
            self.edge = None;
            return;
        }
        let since = match self.edge {
            Some((handle, since)) if handle == bar.handle as isize => since,
            _ => {
                self.edge = Some((bar.handle as isize, now));
                self.next_raise = None;
                now
            }
        };
        if now - since < Duration::from_millis(220) || self.next_raise.is_some_and(|at| now < at) {
            return;
        }
        if self.marked.is_none_or(|(w, _, _)| w != foreground as isize) {
            self.mark_not_fullscreen(foreground);
        }
        // Explorer's fullscreen bookkeeping can lower the bar again at once: restore its
        // normal topmost layer after correcting the window.
        let _ = unsafe { SetWindowPos(bar.handle, HWND_TOPMOST, 0, 0, 0, 0, SWP_KEEP) };
        self.next_raise = Some(now + Duration::from_secs(1));
    }

    fn mark_not_fullscreen(&mut self, window: HWND) {
        let pid = win::window_process(window);
        if pid == 0 {
            return;
        }
        let name = win::wide(NON_RUDE);
        let owns = unsafe {
            GetPropW(window, PCWSTR(name.as_ptr())).is_null()
                && SetPropW(window, PCWSTR(name.as_ptr()), 1 as HANDLE).as_bool()
        };
        self.marked = Some((window as isize, pid, owns));
        if self.taskbar_list.is_none() {
            self.taskbar_list = crate::colors::create(&TaskbarList);
        }
        if let Some(list) = &self.taskbar_list {
            // On failure the property still keeps Windows from detecting fullscreen.
            unsafe {
                let _ = list.HrInit();
                let _ = list.MarkFullscreenWindow(window, false);
            }
        }
    }

    fn release_marked(&mut self) {
        let Some((window, pid, owns)) = self.marked.take() else {
            return;
        };
        let window = window as HWND;
        let name = win::wide(NON_RUDE);
        // Only remove a property we set, on the same window of the same process.
        if owns
            && win::window_process(window) == pid
            && unsafe { GetPropW(window, PCWSTR(name.as_ptr())) } == 1 as HANDLE
        {
            unsafe { RemovePropW(window, PCWSTR(name.as_ptr())) };
        }
    }

    /// TaskbarEdgeHandle.Update: a thin click-through pill on the edge of each hidden bar.
    pub fn update_pills(&mut self, enabled: bool, bars: &[Taskbar], accent_rgb: u32) {
        let enabled = enabled && self.enabled();
        PILL_COLOR.store(colorref(accent_rgb), Ordering::Relaxed);
        for bar in bars {
            let key = bar.handle as isize;
            // Wait until Windows finished its slide; showing during it would flash over the bar.
            let show = enabled
                && bar.bounds.width() > bar.bounds.height() * 3
                && hidden(bar)
                && !win::covered_by_fullscreen(bar.screen.bounds);
            if !show {
                if let Some(&pill) = self.pills.get(&key) {
                    let _ = unsafe { ShowWindow(pill, 0) }; // SW_HIDE
                }
                continue;
            }
            let pill = match self.pills.get(&key) {
                Some(&pill) => pill,
                None => match create_pill() {
                    Some(pill) => *self.pills.entry(key).or_insert(pill),
                    None => continue,
                },
            };
            let screen = bar.screen.bounds;
            let bottom =
                (bar.bounds.top - screen.bottom).abs() < (bar.bounds.bottom - screen.top).abs();
            let width = (screen.width() / 24).clamp(54, 80);
            let height = 4;
            let x = screen.left + (screen.width() - width) / 2;
            let y = if bottom {
                screen.bottom - height - 2
            } else {
                screen.top + 2
            };
            unsafe {
                let region = CreateRoundRectRgn(0, 0, width + 1, height + 1, 4, 4);
                let _ = SetWindowPos(pill, HWND_TOPMOST, x, y, width, height, 0x0010 | 0x0040); // NOACTIVATE | SHOWWINDOW
                SetWindowRgn(pill, region, true.into()); // the window owns the region now
                let _ = InvalidateRect(pill, core::ptr::null(), false.into());
            }
        }
        self.pills.retain(|&key, pill| {
            let alive = bars.iter().any(|bar| bar.handle as isize == key);
            if !alive {
                let _ = unsafe { DestroyWindow(*pill) };
            }
            alive
        });
    }

    /// Exit: release a marked window and remove the edge handles.
    pub fn release(&mut self) {
        self.release_marked();
        for (_, pill) in self.pills.drain() {
            let _ = unsafe { DestroyWindow(pill) };
        }
    }
}

/// RGB to GDI's 0x00BBGGRR.
fn colorref(rgb: u32) -> u32 {
    ((rgb & 0xFF) << 16) | (rgb & 0xFF00) | ((rgb >> 16) & 0xFF)
}

/// One color for all pills; `SetWindowLongPtrW` is avoided because its generated binding is 32-bit.
static PILL_COLOR: AtomicU32 = AtomicU32::new(0xE8B88B);

fn create_pill() -> Option<HWND> {
    let class = win::wide("winBar.EdgeHandle");
    unsafe {
        let instance = GetModuleHandleW(PCWSTR::null());
        let wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(pill_proc),
            hInstance: instance,
            lpszClassName: PCWSTR(class.as_ptr()),
            ..Default::default()
        };
        RegisterClassExW(&wc); // fails harmlessly when already registered
        let pill = CreateWindowExW(
            0x0008_0000 | 0x20 | 0x80 | 0x0800_0000 | 0x8, // LAYERED | TRANSPARENT | TOOLWINDOW | NOACTIVATE | TOPMOST
            PCWSTR(class.as_ptr()),
            PCWSTR::null(),
            0x8000_0000, // WS_POPUP
            0,
            0,
            0,
            0,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            instance,
            core::ptr::null_mut(),
        );
        if pill.is_null() {
            return None;
        }
        let _ = SetLayeredWindowAttributes(pill, 0, 199, 2); // 78 % opacity, LWA_ALPHA
        Some(pill)
    }
}

unsafe extern "system" fn pill_proc(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match message {
        0x0084 => -1, // WM_NCHITTEST: HTTRANSPARENT, clicks reach the taskbar below
        0x000F => {
            // WM_PAINT
            let mut paint = PAINTSTRUCT::default();
            unsafe {
                let dc = BeginPaint(window, &mut paint);
                let brush = CreateSolidBrush(PILL_COLOR.load(Ordering::Relaxed));
                FillRect(dc, &paint.rcPaint, brush);
                let _ = DeleteObject(brush as HGDIOBJ);
                let _ = EndPaint(window, &paint);
            }
            0
        }
        _ => unsafe { DefWindowProcW(window, message, w, l) },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: Rect = Rect {
        left: 0,
        top: 0,
        right: 1280,
        bottom: 720,
    };

    fn r(left: i32, top: i32, right: i32, bottom: i32) -> Rect {
        Rect {
            left,
            top,
            right,
            bottom,
        }
    }

    #[test]
    fn hidden_edge_only_on_the_last_pixels_of_a_hidden_bar() {
        let hidden_bottom = r(0, 719, 1280, 767);
        assert!(at_hidden_edge((640, 719), SCREEN, hidden_bottom));
        assert!(!at_hidden_edge((640, 716), SCREEN, hidden_bottom));
        assert!(!at_hidden_edge((640, 719), SCREEN, r(0, 672, 1280, 720)));
        assert!(at_hidden_edge((640, 0), SCREEN, r(0, -47, 1280, 1)));
    }

    #[test]
    fn maximized_window_with_frame_is_not_fullscreen() {
        assert!(!win::looks_fullscreen(
            r(-7, -7, 1288, 728),
            SCREEN,
            true,
            0x17cf_0000
        ));
        assert!(win::looks_fullscreen(SCREEN, SCREEN, false, 0x9000_0000));
        assert!(win::looks_fullscreen(SCREEN, SCREEN, true, 0x9000_0000));
        assert!(!win::looks_fullscreen(
            r(0, 0, 1200, 700),
            SCREEN,
            false,
            0x9000_0000
        ));
    }

    #[test]
    fn colorref_swaps_red_and_blue() {
        assert_eq!(colorref(0x8BB8E8), 0xE8B88B);
    }

    #[test]
    fn seeds_a_hidden_bar_without_overwriting_its_next_transition() {
        let screen = Rect {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1080,
        };
        let bar = Taskbar {
            handle: 1 as HWND,
            bounds: Rect {
                left: 0,
                top: 1078,
                right: 1920,
                bottom: 1150,
            },
            screen: crate::win::Screen {
                handle: core::ptr::null_mut(),
                device: String::new(),
                bounds: screen,
                work: screen,
                primary: true,
            },
        };
        let mut state = AutoHide::default();
        state.seed_entrance(std::slice::from_ref(&bar));
        assert_eq!(state.was_hidden.get(&1), Some(&true));
        // A later refresh must not make the first location event lose the hidden state.
        let visible = Taskbar {
            handle: 1 as HWND,
            bounds: Rect {
                top: 1008,
                bottom: 1080,
                ..bar.bounds
            },
            screen: bar.screen,
        };
        state.seed_entrance(std::slice::from_ref(&visible));
        assert_eq!(state.was_hidden.get(&1), Some(&true));
    }
}
