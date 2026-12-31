//! The Alt capsule over the taskbar: settings, focus session, power mode, volume and microphone
//! (AltSettingsButton in TaskbarExtras.cs, AudioEndpointControl.cs, PowerMode.cs).
//!
//! It appears while Alt is held and the pointer is over a visible taskbar. Once open, it stays
//! reachable while Alt is held, or while the pointer is over the bar or capsule. Audio is read
//! when it opens and at most every 2 s.
//! shortcut: no tooltips.

use crate::Language;
use crate::bindings::*;
use crate::gfx::{Align, Surface};
use crate::win::{self, Rect};
use std::time::{Duration, Instant};
use windows_core::{GUID, PCSTR, PCWSTR};

/// Logical size; segments end at these x positions: settings, focus, power, volume, mic,
/// workspaces.
const WIDTH: f32 = 344.0;
const HEIGHT: f32 = 38.0;
const ENDS: [f32; 6] = [95.0, 146.0, 197.0, 246.0, 295.0, 344.0];

/// What a click asks the shell to do.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Action {
    Settings,
    Focus,
    Power,
    Sound,
    Workspaces,
}

#[derive(Default)]
pub struct Capsule {
    surface: Option<Surface>,
    scale: f32,
    hover: Option<usize>,
    volume: Option<u32>,
    muted: Option<bool>,
    next_audio_read: Option<Instant>,
    label: &'static str,
    language: Language,
    islands: bool,
}

fn segment(x: f32) -> usize {
    ENDS.iter()
        .position(|&end| x < end)
        .unwrap_or(ENDS.len() - 1)
}

fn clear_of(mut bounds: Rect, avoid: Rect, screen: Rect) -> Rect {
    let gap = Rect {
        left: avoid.left - 12,
        top: avoid.top - 12,
        right: avoid.right + 12,
        bottom: avoid.bottom + 12,
    };
    let overlaps = |rect: Rect| {
        let overlap = rect.intersect(&gap);
        overlap.width() > 0 && overlap.height() > 0
    };
    if overlaps(bounds) {
        let width = bounds.width();
        bounds.left = (screen.right - width - 12).max(screen.left + 8);
        bounds.right = bounds.left + width;
    }
    if overlaps(bounds) {
        let height = bounds.height();
        let higher = avoid.top - height - 12;
        if higher >= screen.top + 8 {
            bounds.top = higher;
            bounds.bottom = higher + height;
        }
    }
    bounds
}

impl Capsule {
    pub fn visible(&self) -> bool {
        self.surface.as_ref().is_some_and(|s| s.visible)
    }

    pub fn window(&self) -> Option<HWND> {
        self.surface.as_ref().map(|s| s.window)
    }

    /// `bars` are the visible taskbar rectangles; `enabled` is false while the taskbar is hidden.
    #[allow(clippy::too_many_arguments)]
    pub fn update(
        &mut self,
        enabled: bool,
        alt: bool,
        bars: &[Rect],
        label: &'static str,
        language: Language,
        islands: bool,
        avoid: Option<Rect>,
    ) {
        let changed = self.label != label || self.language != language || self.islands != islands;
        self.label = label;
        self.language = language;
        self.islands = islands;
        if changed {
            self.repaint();
        }
        let pointer = win::cursor();
        let over_bar = bars
            .iter()
            .copied()
            .find(|b| b.contains(pointer.0, pointer.1));
        if !enabled {
            self.hide();
            return;
        }
        if self.visible() {
            let mut bounds = self
                .surface
                .as_ref()
                .map_or_else(Rect::default, |s| s.bounds);
            if alt
                && over_bar.is_some()
                && win::screens()
                    .into_iter()
                    .map(|s| s.bounds)
                    .find(|screen| screen.contains(pointer.0, pointer.1))
                    .is_some_and(|screen| {
                        !screen.contains(
                            bounds.left + bounds.width() / 2,
                            bounds.top + bounds.height() / 2,
                        )
                    })
            {
                self.hide();
                return;
            }
            if islands
                && let Some(avoid) = avoid
                && let Some(screen) = win::screens().into_iter().map(|s| s.bounds).find(|screen| {
                    screen.contains(
                        avoid.left + avoid.width() / 2,
                        avoid.top + avoid.height() / 2,
                    )
                })
            {
                let moved = clear_of(bounds, avoid, screen);
                if moved != bounds {
                    self.paint(moved);
                    bounds = moved;
                }
            }
            let area = Rect {
                left: bounds.left - 12,
                top: bounds.top - 12,
                right: bounds.right + 12,
                bottom: bounds.bottom + 12,
            };
            if over_bar.is_none() && !area.contains(pointer.0, pointer.1) && !alt {
                self.hide();
            } else {
                self.read_audio(false);
            }
            return;
        }
        let (true, Some(bar)) = (alt, over_bar) else {
            return;
        };
        let Some(screen) = win::screens()
            .into_iter()
            .map(|s| s.bounds)
            .find(|s| s.contains(pointer.0, pointer.1))
        else {
            return;
        };
        let scale = crate::gfx::dpi_scale(bar);
        let (w, h) = (
            (WIDTH * scale).round() as i32,
            (HEIGHT * scale).round() as i32,
        );
        let x = if islands && avoid.is_some() {
            // The search island is centered. Keep quick actions at the tray end instead of
            // stacking two independent popups on the same pointer position.
            (screen.right - w - 12).max(screen.left + 8)
        } else {
            (pointer.0 - w / 2).clamp(screen.left + 8, (screen.right - w - 8).max(screen.left + 8))
        };
        let y = if bar.top >= screen.top + screen.height() / 2 {
            bar.top - h - 8
        } else {
            bar.bottom + 8
        };
        if self.surface.is_none() {
            self.surface = Surface::new(false);
        }
        self.scale = scale;
        self.hover = None;
        self.read_audio(true);
        let bounds = Rect {
            left: x,
            top: y,
            right: x + w,
            bottom: y + h,
        };
        self.paint(avoid.map_or(bounds, |avoid| clear_of(bounds, avoid, screen)));
    }

    pub fn hide(&mut self) {
        if let Some(surface) = self.surface.as_mut() {
            surface.hide();
        }
    }

    fn read_audio(&mut self, force: bool) {
        let now = Instant::now();
        if !force && self.next_audio_read.is_some_and(|at| now < at) {
            return;
        }
        self.next_audio_read = Some(now + Duration::from_secs(2));
        let (volume, muted) = (output_volume(), microphone_muted());
        if (volume, muted) != (self.volume, self.muted) {
            self.volume = volume;
            self.muted = muted;
            self.repaint();
        }
    }

    fn repaint(&mut self) {
        if let Some(bounds) = self
            .surface
            .as_ref()
            .filter(|s| s.visible)
            .map(|s| s.bounds)
        {
            self.paint(bounds);
        }
    }

    fn paint(&mut self, bounds: Rect) {
        let (hover, volume, muted, label, language, islands) = (
            self.hover,
            self.volume,
            self.muted,
            self.label,
            self.language,
            self.islands,
        );
        let Some(surface) = self.surface.as_mut() else {
            return;
        };
        surface.draw(bounds, self.scale, 255, |c| {
            if islands {
                c.fill_round((0.0, 0.0, WIDTH, HEIGHT), 19.0, 0x000000);
            } else {
                c.panel((WIDTH, HEIGHT), 7.0, 0x1F2739, 0x638ABB);
            }
            for end in &ENDS[..5] {
                c.line(
                    (end - 0.5, 8.0),
                    (end - 0.5, HEIGHT - 8.0),
                    if islands { 0x333333 } else { 0x485E7A },
                );
            }
            if let Some(index) = hover {
                let start = if index == 0 { 0.0 } else { ENDS[index - 1] };
                let end = ENDS[index];
                if islands {
                    c.fill_round_alpha(
                        (start + 3.0, 4.0, end - start - 7.0, 30.0),
                        15.0,
                        0xFFFFFF,
                        0.08,
                    );
                } else {
                    c.fill_round((start + 3.0, 4.0, end - start - 7.0, 30.0), 4.5, 0x365B83);
                }
            }
            let cell = |i: usize| {
                let start = if i == 0 { 0.0 } else { ENDS[i - 1] };
                (start + 3.0, 3.0, ENDS[i] - start - 6.0, 31.0)
            };
            let normal = 12.7; // 9.5 pt
            let small = 10.7; // 8 pt
            c.text(
                label,
                cell(0),
                normal,
                if islands { 600 } else { 700 },
                Align::Center,
                0xFFFFFF,
            );
            c.text("◉", cell(1), normal, 700, Align::Center, 0xFFFFFF);
            c.text("⚡", cell(2), normal, 700, Align::Center, 0xFFFFFF);
            let volume = volume.map_or_else(
                || crate::t(language, "VOL", "VOL", "VOL").to_string(),
                |v| format!("{v}%"),
            );
            c.text(&volume, cell(3), small, 700, Align::Center, 0xFFFFFF);
            c.text(
                crate::t(language, "MIC", "MIC", "MIC"),
                cell(4),
                small,
                700,
                Align::Center,
                0xFFFFFF,
            );
            if let Some(muted) = muted {
                let dot = if muted {
                    if islands { 0xFF453A } else { 0xF57479 }
                } else if islands {
                    0x30D158
                } else {
                    0x60DCAB
                };
                c.ellipse((ENDS[4] - 8.5, 8.5), 2.5, dot);
            }
            // Two overlapping windows.
            let icon = if islands { 0xFFFFFF } else { 0xE0EEFF };
            c.outline_round((310.0, 10.0, 17.0, 15.0), 2.0, 1.5, icon);
            c.outline_round((304.0, 14.0, 17.0, 15.0), 2.0, 1.5, icon);
        });
    }

    /// Mouse input on the capsule; returns an action for the shell.
    pub fn mouse(&mut self, message: u32, x: i32, y: i32) -> Option<Action> {
        let scale = if self.scale > 0.0 { self.scale } else { 1.0 };
        let logical = x as f32 / scale;
        match message {
            0x0200 => {
                let _ = y;
                let hover = Some(segment(logical));
                if hover != self.hover {
                    self.hover = hover;
                    self.repaint();
                }
                None
            }
            0x02A3 => {
                self.hover = None;
                self.repaint();
                None
            }
            0x020A => {
                // Wheel: x carries the delta. Only over the volume segment, which we track by hover.
                if self.hover == Some(3) {
                    self.volume = adjust_output(if x > 0 { 5 } else { -5 });
                    self.next_audio_read = Some(Instant::now() + Duration::from_secs(2));
                    self.repaint();
                }
                None
            }
            0x0202 => match segment(logical) {
                4 => {
                    self.muted = toggle_microphone();
                    self.next_audio_read = Some(Instant::now() + Duration::from_secs(2));
                    self.repaint();
                    None
                }
                index => {
                    self.hide();
                    Some(match index {
                        0 => Action::Settings,
                        1 => Action::Focus,
                        2 => Action::Power,
                        3 => Action::Sound,
                        _ => Action::Workspaces,
                    })
                }
            },
            _ => None,
        }
    }
}

/// Default render (0) or capture (1) endpoint volume control, released after each use.
fn endpoint(flow: i32) -> Option<IAudioEndpointVolume> {
    let enumerator: IMMDeviceEnumerator = crate::colors::create(&MMDeviceEnumerator)?;
    let mut device = None;
    unsafe { enumerator.GetDefaultAudioEndpoint(flow, 0, &mut device) }
        .ok()
        .ok()?;
    unsafe { device?.Activate::<IAudioEndpointVolume>(0x17, None) }.ok() // CLSCTX_ALL
}

pub fn output_volume() -> Option<u32> {
    let volume = endpoint(0)?;
    let mut level = 0.0f32;
    unsafe { volume.GetMasterVolumeLevelScalar(&mut level) }
        .ok()
        .ok()?;
    Some((level.clamp(0.0, 1.0) * 100.0).round() as u32)
}

fn adjust_output(delta: i32) -> Option<u32> {
    let current = output_volume()? as i32;
    let next = (current + delta).clamp(0, 100);
    let volume = endpoint(0)?;
    unsafe { volume.SetMasterVolumeLevelScalar(next as f32 / 100.0, core::ptr::null()) }
        .ok()
        .ok()?;
    Some(next as u32)
}

pub fn microphone_muted() -> Option<bool> {
    let volume = endpoint(1)?;
    let mut muted = windows_core::BOOL(0);
    unsafe { volume.GetMute(&mut muted) }.ok().ok()?;
    Some(muted.as_bool())
}

fn toggle_microphone() -> Option<bool> {
    let next = !microphone_muted()?;
    let volume = endpoint(1)?;
    unsafe { volume.SetMute(next, core::ptr::null()) }
        .ok()
        .ok()?;
    Some(next)
}

/// Windows power modes (overlay schemes): best efficiency, balanced, best performance.
pub const POWER_MODES: [GUID; 3] = [
    GUID::from_u128(0x961cc777_2547_4f9d_8174_7d86181b8a7a),
    GUID::zeroed(),
    GUID::from_u128(0xded574b5_45a0_4f42_8737_46345c09c238),
];

fn on_battery() -> bool {
    let mut status = SYSTEM_POWER_STATUS::default();
    unsafe { GetSystemPowerStatus(&mut status) }.as_bool() && status.ACLineStatus == 0
}

/// Calls one of the user-configured power mode functions in powrprof.dll. Not every Windows
/// version has them, and a static import would stop winBar from starting there at all.
fn power_mode_call(name: &core::ffi::CStr, mode: &mut GUID) -> bool {
    type Call = unsafe extern "system" fn(*mut GUID) -> u32;
    let library = win::wide("powrprof.dll");
    let module = unsafe { LoadLibraryW(PCWSTR(library.as_ptr())) };
    if module.is_null() {
        return false;
    }
    let Some(address) = (unsafe { GetProcAddress(module, PCSTR(name.as_ptr().cast())) }) else {
        return false;
    };
    let call: Call = unsafe { core::mem::transmute(address) };
    unsafe { call(mode) == 0 }
}

/// Index into `POWER_MODES` of the mode for the current power source.
pub fn power_mode() -> Option<usize> {
    let name = if on_battery() {
        c"PowerGetUserConfiguredDCPowerMode"
    } else {
        c"PowerGetUserConfiguredACPowerMode"
    };
    let mut mode = GUID::zeroed();
    power_mode_call(name, &mut mode)
        .then(|| POWER_MODES.iter().position(|m| *m == mode))
        .flatten()
}

/// shortcut: no Samsung Settings entry (PowerMode.SamsungAvailable); add it if asked.
pub fn set_power_mode(index: usize) -> bool {
    let Some(mut mode) = POWER_MODES.get(index).copied() else {
        return false;
    };
    let name = if on_battery() {
        c"PowerSetUserConfiguredDCPowerMode"
    } else {
        c"PowerSetUserConfiguredACPowerMode"
    };
    power_mode_call(name, &mut mode)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn segments_follow_the_csharp_layout() {
        assert_eq!(segment(0.0), 0);
        assert_eq!(segment(94.9), 0);
        assert_eq!(segment(95.0), 1);
        assert_eq!(segment(200.0), 3);
        assert_eq!(segment(260.0), 4);
        assert_eq!(segment(300.0), 5);
        assert_eq!(segment(400.0), 5);
    }

    #[test]
    fn missing_power_mode_function_only_fails_the_call() {
        let mut mode = GUID::zeroed();
        assert!(!power_mode_call(
            c"PowerModeFunctionWindowsLacks",
            &mut mode
        ));
    }

    #[test]
    fn power_mode_functions_are_not_static_imports() {
        assert!(!include_str!("bindings.rs").contains("UserConfigured"));
    }
}
