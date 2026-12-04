//! Workspaces and window pairs (WorkspaceScenes.cs `WorkspaceController`, WindowPairDialog.cs).
//!
//! Both run only on an explicit request (tray, Alt capsule, `--workspace`, a monitor being
//! connected): no window watcher or background scan. A restore runs on its own thread, so
//! a slow app start never blocks the taskbar work.

use crate::bindings::*;
use crate::cycle;
use crate::settings::{Moment, Placement, Workspace};
use crate::win::{self, Rect, Screen};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

/// The local weekday and time, for scene rules.
pub fn now() -> Moment {
    let mut time = SYSTEMTIME::default();
    unsafe { GetLocalTime(&mut time) };
    Moment {
        weekday: u32::from(time.wDayOfWeek),
        seconds: u32::from(time.wHour) * 3600
            + u32::from(time.wMinute) * 60
            + u32::from(time.wSecond),
    }
}

/// `WorkspaceController.TargetBounds`: a saved placement inside a working area.
pub fn target_bounds(saved: &Placement, work: Rect) -> Option<Rect> {
    let (w, h) = (work.width(), work.height());
    let finite = [saved.x, saved.y, saved.width, saved.height]
        .iter()
        .all(|v| v.is_finite());
    if w < 180 || h < 120 || !finite {
        return None;
    }
    let width = ((f64::from(w) * saved.width.clamp(0.1, 1.5)) as i32).clamp(180, w);
    let height = ((f64::from(h) * saved.height.clamp(0.1, 1.5)) as i32).clamp(120, h);
    let x = (work.left + (f64::from(w) * saved.x.clamp(-1.0, 2.0)) as i32)
        .clamp(work.left, work.right - width);
    let y = (work.top + (f64::from(h) * saved.y.clamp(-1.0, 2.0)) as i32)
        .clamp(work.top, work.bottom - height);
    Some(Rect {
        left: x,
        top: y,
        right: x + width,
        bottom: y + height,
    })
}

const MOVE_FLAGS: u32 = 0x0004 | 0x0010 | 0x4000; // NOZORDER | NOACTIVATE | ASYNCWINDOWPOS

fn place(window: HWND, saved: &Placement, screens: &[Screen]) -> bool {
    let Some(screen) = screens
        .iter()
        .find(|s| s.device.eq_ignore_ascii_case(&saved.monitor))
        .or_else(|| screens.iter().find(|s| s.primary))
    else {
        return false;
    };
    let Some(r) = target_bounds(saved, screen.work) else {
        return false;
    };
    unsafe {
        let _ = ShowWindowAsync(window, 9); // SW_RESTORE before moving a maximized window
        if !SetWindowPos(
            window,
            core::ptr::null_mut(),
            r.left,
            r.top,
            r.width(),
            r.height(),
            MOVE_FLAGS,
        )
        .as_bool()
        {
            return false;
        }
        if saved.maximized {
            let _ = ShowWindowAsync(window, 3); // SW_MAXIMIZE
        }
    }
    true
}

/// `WorkspaceController.RestoreAsync`: starts the apps that are not running, then places their
/// windows, retrying every 500 ms for up to 10 s while they appear. Returns (launched, placed).
pub fn restore(workspace: &Workspace, stop: &AtomicBool) -> (usize, usize) {
    let mut apps: Vec<&String> = Vec::new();
    for path in &workspace.apps {
        if apps.len() < 20 && !apps.iter().any(|p| p.eq_ignore_ascii_case(path)) {
            apps.push(path);
        }
    }
    let current = cycle::app_windows();
    let mut launched = 0;
    for path in &apps {
        if stop.load(Ordering::Relaxed) {
            break;
        }
        let running = current.iter().any(|w| w.path.eq_ignore_ascii_case(path));
        if !running && std::path::Path::new(path).is_file() && open(path) {
            launched += 1;
        }
    }
    let placements: Vec<&Placement> = workspace
        .windows
        .iter()
        .filter(|p| apps.iter().any(|a| a.eq_ignore_ascii_case(&p.app_path)))
        .take(40)
        .collect();
    let mut placed = vec![false; placements.len()];
    let mut assigned: Vec<isize> = Vec::new();
    for attempt in 0..20 {
        if stop.load(Ordering::Relaxed) {
            break;
        }
        let windows = cycle::app_windows();
        let screens = win::screens();
        for (i, target) in placements.iter().enumerate() {
            if placed[i] {
                continue;
            }
            let candidates: Vec<_> = windows
                .iter()
                .filter(|w| {
                    !assigned.contains(&(w.handle as isize))
                        && w.path.eq_ignore_ascii_case(&target.app_path)
                })
                .collect();
            let Some(window) = candidates
                .iter()
                .find(|w| w.title == target.title)
                .or(candidates.first())
            else {
                continue;
            };
            assigned.push(window.handle as isize);
            placed[i] = place(window.handle, target, &screens);
        }
        if placed.iter().all(|&p| p) || attempt == 19 {
            break;
        }
        std::thread::sleep(Duration::from_millis(500));
    }
    (launched, placed.iter().filter(|&&p| p).count())
}

/// Restores on a worker thread; a second request while one runs is ignored.
pub fn restore_in_background(workspace: Workspace, busy: Arc<AtomicBool>, stop: Arc<AtomicBool>) {
    if busy.swap(true, Ordering::AcqRel) {
        return;
    }
    std::thread::spawn(move || {
        // ShellExecute may run shell extensions, which need COM on the calling thread.
        let _ = unsafe { CoInitializeEx(core::ptr::null_mut(), 0x2 | 0x4) }; // APARTMENTTHREADED | DISABLE_OLE1DDE
        restore(&workspace, &stop);
        busy.store(false, Ordering::Release);
    });
}

fn open(path: &str) -> bool {
    let (verb, file) = (win::wide("open"), win::wide(path));
    let result = unsafe {
        ShellExecuteW(
            core::ptr::null_mut(),
            windows_core::PCWSTR(verb.as_ptr()),
            windows_core::PCWSTR(file.as_ptr()),
            windows_core::PCWSTR::null(),
            windows_core::PCWSTR::null(),
            1, // SW_SHOWNORMAL
        )
    };
    result as isize > 32
}

/// `WorkspaceCaptureDialog`: the open app windows as a new workspace, positions as fractions of
/// their monitor's working area. Minimized windows and winBar itself are left out.
pub fn capture(name: &str) -> serde_json::Value {
    let own = std::env::current_exe()
        .map(|p| p.display().to_string())
        .unwrap_or_default();
    let mut apps: Vec<String> = Vec::new();
    let mut windows = Vec::new();
    for w in cycle::app_windows() {
        if windows.len() >= 40 || w.path.is_empty() || w.path.eq_ignore_ascii_case(&own) {
            continue;
        }
        if unsafe { IsIconic(w.handle) }.as_bool() {
            continue;
        }
        let (Some(screen), Some(r)) = (win::screen_of(w.handle), win::window_rect(w.handle)) else {
            continue;
        };
        if !apps.iter().any(|a| a.eq_ignore_ascii_case(&w.path)) {
            if apps.len() >= 20 {
                continue;
            }
            apps.push(w.path.clone());
        }
        let maximized = unsafe { IsZoomed(w.handle) }.as_bool();
        let work = screen.work;
        let (ww, wh) = (
            f64::from(work.width().max(1)),
            f64::from(work.height().max(1)),
        );
        let round = |v: f64| (v * 10_000.0).round() / 10_000.0;
        let (x, y, width, height) = if maximized {
            (0.0, 0.0, 1.0, 1.0)
        } else {
            (
                f64::from(r.left - work.left) / ww,
                f64::from(r.top - work.top) / wh,
                f64::from(r.width()) / ww,
                f64::from(r.height()) / wh,
            )
        };
        windows.push(serde_json::json!({
            "AppPath": w.path,
            "Title": w.title,
            "Monitor": screen.device,
            "X": round(x),
            "Y": round(y),
            "Width": round(width),
            "Height": round(height),
            "Maximized": maximized,
        }));
    }
    serde_json::json!({
        "Id": crate::settings::new_guid(),
        "Name": name,
        "RestoreOnMonitorConnect": false,
        "Apps": apps,
        "Windows": windows,
    })
}

/// Two windows side by side, with undo (`WindowPairDialog`).
#[derive(Default)]
pub struct Pairing {
    /// Placements before the first pairing: pairing again keeps the original layout for undo.
    previous: Vec<(isize, WINDOWPLACEMENT)>,
}

/// The left and right halves of a working area with a gap that grows with the screen width.
pub fn halves(screen: Rect, work: Rect) -> Option<(Rect, Rect)> {
    let gap = (screen.width() / 160).clamp(8, 24);
    let width = (work.width() - gap * 3) / 2;
    let height = work.height() - gap * 2;
    if width < 180 || height < 120 {
        return None;
    }
    let left = Rect {
        left: work.left + gap,
        top: work.top + gap,
        right: work.left + gap + width,
        bottom: work.top + gap + height,
    };
    let right = Rect {
        left: left.right + gap,
        right: left.right + gap + width,
        ..left
    };
    Some((left, right))
}

impl Pairing {
    pub fn can_undo(&self) -> bool {
        !self.previous.is_empty()
    }

    /// Places `left` and `right` on `screen`. On failure the old positions come back.
    pub fn pair(&mut self, left: HWND, right: HWND, screen: &Screen) -> bool {
        let Some((a, b)) = halves(screen.bounds, screen.work) else {
            return false;
        };
        if left == right || !(self.remember_and_move(left, a) && self.remember_and_move(right, b)) {
            self.undo();
            return false;
        }
        true
    }

    fn remember_and_move(&mut self, window: HWND, r: Rect) -> bool {
        let mut placement = WINDOWPLACEMENT {
            length: size_of::<WINDOWPLACEMENT>() as u32,
            ..Default::default()
        };
        unsafe {
            if !IsWindow(window).as_bool() || !GetWindowPlacement(window, &mut placement).as_bool()
            {
                return false;
            }
            if !self.previous.iter().any(|(w, _)| *w == window as isize) {
                self.previous.push((window as isize, placement));
            }
            let _ = ShowWindowAsync(window, 9); // SW_RESTORE
            SetWindowPos(
                window,
                core::ptr::null_mut(),
                r.left,
                r.top,
                r.width(),
                r.height(),
                MOVE_FLAGS,
            )
            .as_bool()
        }
    }

    pub fn undo(&mut self) {
        for (window, mut placement) in self.previous.drain(..) {
            let window = window as HWND;
            placement.length = size_of::<WINDOWPLACEMENT>() as u32;
            unsafe {
                if IsWindow(window).as_bool() {
                    let _ = SetWindowPlacement(window, &placement);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(left: i32, top: i32, right: i32, bottom: i32) -> Rect {
        Rect {
            left,
            top,
            right,
            bottom,
        }
    }

    #[test]
    fn saved_placements_stay_inside_the_working_area() {
        let work = rect(0, 0, 1920, 1032);
        let saved = |x, y, width, height| Placement {
            app_path: String::new(),
            title: String::new(),
            monitor: String::new(),
            x,
            y,
            width,
            height,
            maximized: false,
        };
        assert_eq!(
            target_bounds(&saved(0.5, 0.0, 0.5, 1.0), work),
            Some(rect(960, 0, 1920, 1032))
        );
        // Too far right and too small: clamped into the area and to the minimum size.
        assert_eq!(
            target_bounds(&saved(1.9, 0.5, 0.01, 0.01), work),
            Some(rect(1728, 516, 1920, 636))
        );
        assert_eq!(target_bounds(&saved(f64::NAN, 0.0, 1.0, 1.0), work), None);
        assert_eq!(
            target_bounds(&saved(0.0, 0.0, 1.0, 1.0), rect(0, 0, 100, 100)),
            None
        );
    }

    #[test]
    fn pair_halves_share_the_screen_with_a_gap() {
        let (left, right) = halves(rect(0, 0, 1920, 1080), rect(0, 0, 1920, 1032)).unwrap();
        assert_eq!(left, rect(12, 12, 954, 1020));
        assert_eq!(right, rect(966, 12, 1908, 1020));
        assert!(halves(rect(0, 0, 300, 200), rect(0, 0, 300, 200)).is_none());
    }
}
