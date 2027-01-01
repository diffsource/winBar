//! A second, elevated Edge Islands surface for the native Windows shortcuts hidden from the
//! crowded taskbar row. Search hands off to Windows Search; it is deliberately not a fake edit box.

use crate::Language;
use crate::bindings::{GetForegroundWindow, HWND, SetWindowPos};
use crate::gfx::{Align, Surface};
use crate::win::{self, Rect};
use std::time::{Duration, Instant};

const WIDTH: f32 = 312.0;
const HEIGHT: f32 = 48.0;
const SEARCH_LEFT: f32 = 6.0;
const SEARCH_RIGHT: f32 = 260.0;
const TASK_LEFT: f32 = 266.0;
const SHOW_TIME: Duration = Duration::from_millis(210);
const HIDE_TIME: Duration = Duration::from_millis(135);
const HANDOFF_TIME: Duration = Duration::from_millis(260);
const HANDOFF_TIMEOUT: Duration = Duration::from_millis(550);
const FINAL_FADE: Duration = Duration::from_millis(40);
const LANDING_TIME: Duration = Duration::from_millis(165);
const SEARCH_WATCH_TIME: Duration = Duration::from_secs(2);
const SEARCH_EDGE: f32 = 16.0;
const SEARCH_INPUT_INSET: f32 = 12.0;
const LANDING_EDGE: f32 = 10.0;
const LANDING_WIDTH: f32 = 255.0;
const LANDING_HEIGHT: f32 = 48.0;
const LANDING_SIDE: f32 = 14.0;
const LANDING_BAND: f32 = 5.0;
const SWP_MOVE_ASYNC: u32 = 0x0001 | 0x0004 | 0x0010 | 0x4000;
const SEARCH_HEIGHT: f32 = 38.0;
const SEARCH_WIDTH: f32 = SEARCH_RIGHT - SEARCH_LEFT;

fn logical_width(show_task_view: bool) -> f32 {
    if show_task_view { WIDTH } else { TASK_LEFT }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Action {
    Search,
    TaskView,
}

#[derive(Clone, Copy)]
struct Animation {
    started: Instant,
    from: f32,
    to: f32,
    duration: Duration,
}

#[derive(Clone, Copy)]
struct SearchHandoff {
    started: Instant,
    from: Rect,
    to: Rect,
    landing: Rect,
    landing_bottom: bool,
    launch_requested: bool,
    launch_dispatched: bool,
    host_seen_at: Option<Instant>,
}

#[derive(Clone, Copy)]
struct SearchShift {
    window: HWND,
    original: Rect,
    shifted: Rect,
}

pub struct AltShelf {
    surface: Option<Surface>,
    handoff_surface: Option<Surface>,
    landing_surface: Option<Surface>,
    active_landing: Option<(Rect, bool)>,
    landing_framed: bool,
    handoff: Option<SearchHandoff>,
    search_shift: Option<SearchShift>,
    search_watch_until: Option<Instant>,
    launch_pending: bool,
    suppress_until_alt_release: bool,
    target: Option<Rect>,
    scale: f32,
    paint_scale: f32,
    progress: f32,
    animation: Option<Animation>,
    hover: Option<Action>,
    pressed: Option<Action>,
    language: Language,
    reduced_motion: bool,
    show_task_view: bool,
}

impl Default for AltShelf {
    fn default() -> Self {
        Self {
            surface: None,
            handoff_surface: None,
            landing_surface: None,
            active_landing: None,
            landing_framed: false,
            handoff: None,
            search_shift: None,
            search_watch_until: None,
            launch_pending: false,
            suppress_until_alt_release: false,
            target: None,
            scale: 1.0,
            paint_scale: 1.0,
            progress: 0.0,
            animation: None,
            hover: None,
            pressed: None,
            language: Language::default(),
            reduced_motion: false,
            show_task_view: true,
        }
    }
}

fn bounds_for(bar: Rect, screen: Rect, scale: f32, show_task_view: bool) -> Option<Rect> {
    if bar.width() < bar.height() * 3 || screen.width() < 200 || screen.height() < 180 {
        return None;
    }
    let width = (logical_width(show_task_view) * scale).round() as i32;
    let height = (HEIGHT * scale).round() as i32;
    if width + 16 > screen.width() || height + 24 > screen.height() {
        return None;
    }
    let gap = (10.0 * scale).round() as i32;
    let left = (screen.left + (screen.width() - width) / 2)
        .clamp(screen.left + 8, screen.right - width - 8);
    let above = bar.top >= screen.top + screen.height() / 2;
    let top = if above {
        bar.top - height - gap
    } else {
        bar.bottom + gap
    };
    if top < screen.top + 4 || top + height > screen.bottom - 4 {
        return None;
    }
    Some(Rect {
        left,
        top,
        right: left + width,
        bottom: top + height,
    })
}

fn action_at(x: f32, y: f32, show_task_view: bool) -> Option<Action> {
    if !(0.0..HEIGHT).contains(&y) {
        return None;
    }
    if (SEARCH_LEFT..SEARCH_RIGHT).contains(&x) {
        Some(Action::Search)
    } else if show_task_view && (TASK_LEFT..WIDTH).contains(&x) {
        Some(Action::TaskView)
    } else {
        None
    }
}

fn near_bottom(reference: Rect, screen: Rect) -> bool {
    reference.top + reference.height() / 2 >= screen.top + screen.height() / 2
}

/// A directional bridge to the native Search input at the left edge of its display.
fn handoff_target(from: Rect, screen: Rect, scale: f32) -> Rect {
    let margin = (8.0 * scale).round() as i32;
    let width = ((218.0 * scale).round() as i32).min((screen.width() - 2 * margin).max(1));
    let height = (SEARCH_HEIGHT * width as f32 / SEARCH_WIDTH).round() as i32;
    let desired_left = screen.left + ((SEARCH_EDGE + SEARCH_INPUT_INSET) * scale).round() as i32;
    let max_left = (screen.right - width - margin).max(screen.left + margin);
    let left = desired_left.clamp(screen.left + margin, max_left);
    let top = if near_bottom(from, screen) {
        screen.bottom - (6.0 * scale).round() as i32 - height
    } else {
        screen.top + margin
    };
    Rect {
        left,
        top,
        right: left + width,
        bottom: top + height,
    }
}

fn landing_bounds(screen: Rect, scale: f32, at_bottom: bool) -> Rect {
    let margin = (8.0 * scale).round() as i32;
    let width = ((LANDING_WIDTH * scale).round() as i32).min((screen.width() - 2 * margin).max(1));
    let height = (LANDING_HEIGHT * scale).round() as i32;
    let max_left = (screen.right - width - margin).max(screen.left + margin);
    let left =
        (screen.left + (LANDING_EDGE * scale).round() as i32).clamp(screen.left + margin, max_left);
    let top = if at_bottom {
        screen.bottom - height
    } else {
        screen.top
    };
    Rect {
        left,
        top,
        right: left + width,
        bottom: top + height,
    }
}

fn lerp_i32(from: i32, to: i32, amount: f32) -> i32 {
    from + ((to - from) as f32 * amount).round() as i32
}

fn shifted_search_rect(original: Rect, screen: Rect, scale: f32) -> Option<Rect> {
    let margin = (8.0 * scale).round() as i32;
    let max_left = screen.right - original.width() - margin;
    if max_left < screen.left + margin {
        return None;
    }
    let desired_left =
        (screen.left + (SEARCH_EDGE * scale).round() as i32).clamp(screen.left + margin, max_left);
    let left = original.left.min(desired_left);
    let shift = original.left - left;
    (shift > 0).then_some(Rect {
        left,
        top: original.top,
        right: original.right - shift,
        bottom: original.bottom,
    })
}

fn search_host_foreground() -> Option<HWND> {
    let window = unsafe { GetForegroundWindow() };
    if window.is_null() || win::class_name(window) != "Windows.UI.Core.CoreWindow" {
        return None;
    }
    let is_search = win::process_path(win::window_process(window)).is_some_and(|path| {
        path.rsplit('\\')
            .next()
            .is_some_and(|name| name.eq_ignore_ascii_case("SearchHost.exe"))
    });
    is_search.then_some(window)
}

fn ease_out_cubic(t: f32) -> f32 {
    1.0 - (1.0 - t).powi(3)
}

/// A restrained overshoot gives the black pill a small spring without making the icons bounce.
fn ease_out_back(t: f32) -> f32 {
    let x = t - 1.0;
    1.0 + 2.5 * x.powi(3) + 1.5 * x.powi(2)
}

impl AltShelf {
    pub fn visible(&self) -> bool {
        self.surface.as_ref().is_some_and(|s| s.visible)
    }

    pub fn window(&self) -> Option<HWND> {
        self.surface.as_ref().map(|s| s.window)
    }

    pub fn bounds(&self) -> Option<Rect> {
        (self.progress > 0.0 || self.animation.is_some())
            .then_some(self.target)
            .flatten()
    }

    pub fn animating(&self) -> bool {
        self.animation.is_some() || self.handoff.is_some()
    }

    pub fn watching_search(&self) -> bool {
        self.search_watch_until.is_some()
    }

    pub fn search_shift_active(&self) -> bool {
        self.search_shift.is_some()
    }

    fn clear_landing(&mut self) {
        if let Some(surface) = self.landing_surface.as_mut() {
            surface.hide();
        }
        self.active_landing = None;
        self.landing_framed = false;
    }

    fn restore_search_position(&mut self) {
        let Some(shift) = self.search_shift.take() else {
            return;
        };
        self.clear_landing();
        // SearchHost keeps its HWND and position after closing. Do not undo a separate move by
        // Windows (for example after a display change), but queue the original position even if
        // our asynchronous move has not reached SearchHost's UI thread yet.
        let Some(current) = win::window_rect(shift.window) else {
            return;
        };
        if current.left.abs_diff(shift.original.left) > 2
            && current.left.abs_diff(shift.shifted.left) > 2
        {
            return;
        }
        let _ = unsafe {
            SetWindowPos(
                shift.window,
                core::ptr::null_mut(),
                shift.original.left,
                current.top,
                0,
                0,
                SWP_MOVE_ASYNC,
            )
        };
    }

    fn move_search_window(&mut self, window: HWND) {
        if self
            .search_shift
            .is_some_and(|shift| shift.window == window)
        {
            return;
        }
        self.restore_search_position();
        let (Some(original), Some(screen)) = (win::window_rect(window), win::screen_of(window))
        else {
            return;
        };
        let scale = crate::gfx::dpi_scale(original);
        let Some(shifted) = shifted_search_rect(original, screen.bounds, scale) else {
            return;
        };
        if unsafe {
            SetWindowPos(
                window,
                core::ptr::null_mut(),
                shifted.left,
                shifted.top,
                0,
                0,
                SWP_MOVE_ASYNC,
            )
        }
        .as_bool()
        {
            if let Some((_, at_bottom)) = self.active_landing {
                self.active_landing =
                    Some((landing_bounds(screen.bounds, scale, at_bottom), at_bottom));
            }
            self.search_shift = Some(SearchShift {
                window,
                original,
                shifted,
            });
        }
    }

    fn sync_search_position(&mut self) {
        if self
            .search_shift
            .is_some_and(|shift| unsafe { GetForegroundWindow() } != shift.window)
        {
            self.restore_search_position();
        }
    }

    /// The shell takes the handoff once, after the departing field is nearly transparent.
    pub fn take_search_launch(&mut self) -> bool {
        let launch = std::mem::take(&mut self.launch_pending);
        if launch {
            self.search_watch_until = Some(Instant::now() + SEARCH_WATCH_TIME);
        }
        if launch && let Some(handoff) = self.handoff.as_mut() {
            handoff.launch_dispatched = true;
        }
        launch
    }

    fn hide_main(&mut self) {
        if let Some(surface) = self.surface.as_mut() {
            surface.hide();
        }
        self.animation = None;
        self.progress = 0.0;
        self.hover = None;
        self.pressed = None;
    }

    pub fn hide(&mut self) {
        self.restore_search_position();
        self.hide_main();
        if let Some(surface) = self.handoff_surface.as_mut() {
            surface.hide();
        }
        self.clear_landing();
        self.handoff = None;
        self.search_watch_until = None;
        self.launch_pending = false;
        self.suppress_until_alt_release = false;
    }

    fn begin_search_handoff(&mut self) {
        let Some(surface) = self.surface.as_ref().filter(|surface| surface.visible) else {
            self.hide_main();
            self.launch_pending = true;
            self.search_watch_until = Some(Instant::now() + HANDOFF_TIMEOUT);
            return;
        };
        let scale = self.paint_scale;
        let from = Rect {
            left: surface.bounds.left + (SEARCH_LEFT * scale).round() as i32,
            top: surface.bounds.top + (5.0 * scale).round() as i32,
            right: surface.bounds.left + (SEARCH_RIGHT * scale).round() as i32,
            bottom: surface.bounds.top + ((5.0 + SEARCH_HEIGHT) * scale).round() as i32,
        };
        let center = (from.left + from.width() / 2, from.top + from.height() / 2);
        let screen = win::screens()
            .into_iter()
            .map(|screen| screen.bounds)
            .find(|screen| screen.contains(center.0, center.1));
        if let Some(screen) = screen {
            if self.handoff_surface.is_none() {
                self.handoff_surface = Surface::new(true);
            }
            if self.handoff_surface.is_some() {
                if self.landing_surface.is_none() {
                    self.landing_surface = Surface::new(true);
                }
                let landing_bottom = near_bottom(from, screen);
                let landing = landing_bounds(screen, scale, landing_bottom);
                self.active_landing = Some((landing, landing_bottom));
                self.landing_framed = false;
                self.handoff = Some(SearchHandoff {
                    started: Instant::now(),
                    from,
                    to: handoff_target(from, screen, scale),
                    landing,
                    landing_bottom,
                    launch_requested: false,
                    launch_dispatched: false,
                    host_seen_at: None,
                });
            }
        }
        if self.handoff.is_none() {
            self.launch_pending = true;
            self.search_watch_until = Some(Instant::now() + HANDOFF_TIMEOUT);
        }
        self.hide_main();
    }

    fn draw_landing(&mut self, landing: Rect, at_bottom: bool, elapsed: Duration) {
        let Some(surface) = self.landing_surface.as_mut() else {
            return;
        };
        let fraction = (elapsed.as_secs_f32() / LANDING_TIME.as_secs_f32()).clamp(0.0, 1.0);
        let growth = 0.28 + 0.72 * ease_out_back(fraction).clamp(0.0, 1.08);
        let scale = landing.width() as f32 / LANDING_WIDTH * growth;
        let width = (LANDING_WIDTH * scale).round() as i32;
        let height = (LANDING_HEIGHT * scale).round() as i32;
        let left = landing.left + (landing.width() - width) / 2;
        let top = if at_bottom {
            landing.bottom - height
        } else {
            landing.top
        };
        let opacity = (ease_out_cubic((fraction * 2.2).min(1.0)) * 255.0).round() as u8;
        surface.draw(
            Rect {
                left,
                top,
                right: left + width,
                bottom: top + height,
            },
            scale,
            opacity,
            |c| {
                c.fill_round((0.0, 0.0, LANDING_WIDTH, LANDING_HEIGHT), 23.0, 0x000000);
                let square_half = if at_bottom { LANDING_HEIGHT / 2.0 } else { 0.0 };
                c.fill_rect(
                    (0.0, square_half, LANDING_WIDTH, LANDING_HEIGHT / 2.0),
                    0x000000,
                );
            },
        );
    }

    /// Only the black rim remains once the native field reaches the island. Its center stays
    /// transparent, so the real Search input remains visible and receives every click.
    fn draw_landing_frame(&mut self, landing: Rect, at_bottom: bool) {
        let Some(surface) = self.landing_surface.as_mut() else {
            return;
        };
        let scale = landing.width() as f32 / LANDING_WIDTH;
        surface.draw(landing, scale, 255, |c| {
            c.outline_round(
                (3.0, 3.0, LANDING_WIDTH - 6.0, LANDING_HEIGHT - 6.0),
                22.0,
                6.0,
                0x000000,
            );
            c.fill_rect((0.0, 8.0, LANDING_SIDE, LANDING_HEIGHT - 8.0), 0x000000);
            c.fill_rect(
                (
                    LANDING_WIDTH - LANDING_SIDE,
                    8.0,
                    LANDING_SIDE,
                    LANDING_HEIGHT - 8.0,
                ),
                0x000000,
            );
            let band_top = if at_bottom {
                LANDING_HEIGHT - LANDING_BAND
            } else {
                0.0
            };
            c.fill_rect((0.0, band_top, LANDING_WIDTH, LANDING_BAND), 0x000000);
        });
    }

    fn show_landing_frame(&mut self) {
        if self.search_shift.is_none() {
            return;
        }
        let already_visible = self
            .landing_surface
            .as_ref()
            .is_some_and(|surface| surface.visible);
        if self.landing_framed && already_visible {
            return;
        }
        let Some((landing, at_bottom)) = self.active_landing else {
            return;
        };
        self.draw_landing_frame(landing, at_bottom);
        self.landing_framed = self.landing_surface.as_ref().is_some_and(|s| s.visible);
    }

    fn show_landing_without_motion(&mut self) {
        let Some(reference) = self.target else {
            return;
        };
        let center = (
            reference.left + reference.width() / 2,
            reference.top + reference.height() / 2,
        );
        let Some(screen) = win::screens()
            .into_iter()
            .map(|screen| screen.bounds)
            .find(|screen| screen.contains(center.0, center.1))
        else {
            return;
        };
        if self.landing_surface.is_none() {
            self.landing_surface = Surface::new(true);
        }
        let at_bottom = near_bottom(reference, screen);
        let landing = landing_bounds(screen, self.scale, at_bottom);
        self.active_landing = Some((landing, at_bottom));
        self.landing_framed = false;
        self.draw_landing(landing, at_bottom, LANDING_TIME);
    }

    fn advance_handoff(&mut self, now: Instant) {
        let Some(mut handoff) = self.handoff else {
            return;
        };
        let elapsed = now.saturating_duration_since(handoff.started);
        let t = (elapsed.as_secs_f32() / HANDOFF_TIME.as_secs_f32()).clamp(0.0, 1.0);
        if t >= 0.52 && !handoff.launch_requested {
            self.launch_pending = true;
            handoff.launch_requested = true;
        }
        if handoff.launch_dispatched
            && handoff.host_seen_at.is_none()
            && let Some(window) = search_host_foreground()
        {
            if !self.landing_framed
                && let Some(surface) = self.landing_surface.as_mut()
            {
                surface.hide();
            }
            self.move_search_window(window);
            if self.search_shift.is_none() {
                self.clear_landing();
            }
            self.search_watch_until = None;
            handoff.host_seen_at = Some(now);
            self.show_landing_frame();
        }
        let host_fade = handoff
            .host_seen_at
            .map(|seen| {
                now.saturating_duration_since(seen).as_secs_f32() / FINAL_FADE.as_secs_f32()
            })
            .unwrap_or(0.0)
            .clamp(0.0, 1.0);
        if elapsed >= HANDOFF_TIMEOUT || host_fade >= 1.0 {
            if let Some(surface) = self.handoff_surface.as_mut() {
                surface.hide();
            }
            if handoff.host_seen_at.is_some() {
                self.show_landing_frame();
            } else {
                self.clear_landing();
            }
            self.handoff = None;
            return;
        }
        if handoff.host_seen_at.is_none() {
            self.draw_landing(handoff.landing, handoff.landing_bottom, elapsed);
        } else {
            self.show_landing_frame();
        }
        let Some(surface) = self.handoff_surface.as_mut() else {
            self.handoff = None;
            if handoff.host_seen_at.is_none() {
                self.clear_landing();
            }
            if !handoff.launch_dispatched {
                self.launch_pending = true;
            }
            return;
        };
        self.handoff = Some(handoff);
        let travel = ease_out_cubic(t);
        let width = lerp_i32(handoff.from.width(), handoff.to.width(), travel);
        let scale = width as f32 / SEARCH_WIDTH;
        let height = (SEARCH_HEIGHT * scale).round() as i32;
        let left = lerp_i32(handoff.from.left, handoff.to.left, travel);
        let top = lerp_i32(handoff.from.top, handoff.to.top, travel);
        let fade = ease_out_cubic(((t - 0.32) / 0.68).clamp(0.0, 1.0));
        let opacity = ((1.0 - 0.88 * fade) * (1.0 - host_fade) * 255.0).round() as u8;
        let label = crate::t(self.language, "Search", "Suche", "Suechi");
        surface.draw(
            Rect {
                left,
                top,
                right: left + width,
                bottom: top + height,
            },
            scale,
            opacity,
            |c| {
                c.fill_round((0.0, 0.0, SEARCH_WIDTH, SEARCH_HEIGHT), 18.0, 0x1B1B1B);
                c.outline_round_alpha(
                    (0.5, 0.5, SEARCH_WIDTH - 1.0, SEARCH_HEIGHT - 1.0),
                    17.5,
                    1.0,
                    0xFFFFFF,
                    0.15,
                );
                c.outline_round((14.0, 12.0, 11.0, 11.0), 5.5, 1.6, 0xDDDDDD);
                c.line((24.0, 22.0), (29.0, 27.0), 0xDDDDDD);
                c.text(
                    label,
                    (38.0, 1.0, 199.0, 36.0),
                    14.0,
                    450,
                    Align::Left,
                    0xD6D6D6,
                );
            },
        );
    }

    /// `bars` contains only visible taskbars, so Alt in another app never flashes this surface.
    /// Keep a shown island reachable while the pointer crosses the small gap above the bar.
    #[allow(clippy::too_many_arguments)]
    pub fn update(
        &mut self,
        enabled: bool,
        alt: bool,
        bars: &[Rect],
        pointer: (i32, i32),
        language: Language,
        show_task_view: bool,
        reduced_motion: bool,
    ) {
        if !enabled {
            self.hide();
            return;
        }
        let now = Instant::now();
        self.sync_search_position();
        if let Some(deadline) = self.search_watch_until {
            if now >= deadline {
                self.search_watch_until = None;
                self.clear_landing();
            } else if !self.launch_pending
                && let Some(window) = search_host_foreground()
            {
                if let Some(surface) = self.landing_surface.as_mut() {
                    surface.hide();
                }
                self.move_search_window(window);
                if self.search_shift.is_none() {
                    self.clear_landing();
                }
                self.search_watch_until = None;
                self.show_landing_frame();
            }
        }
        self.show_landing_frame();
        if self.handoff.is_some() {
            self.advance_handoff(now);
            self.hide_main();
            return;
        }
        if self.suppress_until_alt_release {
            if !alt {
                self.suppress_until_alt_release = false;
            }
            self.hide_main();
            return;
        }
        let before = self.progress;
        self.advance(now);
        let mut changed = self.language != language
            || self.reduced_motion != reduced_motion
            || self.show_task_view != show_task_view
            || (self.progress - before).abs() > f32::EPSILON;
        self.language = language;
        self.reduced_motion = reduced_motion;
        self.show_task_view = show_task_view;
        if !show_task_view {
            self.hover = self.hover.filter(|action| *action != Action::TaskView);
            self.pressed = self.pressed.filter(|action| *action != Action::TaskView);
        }

        let bar = bars
            .iter()
            .copied()
            .find(|b| b.contains(pointer.0, pointer.1));
        if let Some(bar) = bar
            && alt
            && let Some(screen) = win::screens()
                .into_iter()
                .map(|s| s.bounds)
                .find(|s| s.contains(pointer.0, pointer.1))
        {
            let scale = crate::gfx::dpi_scale(bar);
            if let Some(target) = bounds_for(bar, screen, scale, show_task_view) {
                if self.target != Some(target) || (self.scale - scale).abs() > f32::EPSILON {
                    self.target = Some(target);
                    self.scale = scale;
                    changed = true;
                }
            } else {
                self.target = None;
            }
        }

        let over_surface = self
            .surface
            .as_ref()
            .is_some_and(|surface| surface.contains(pointer));
        let over_bridge = self.target.is_some_and(|target| {
            if self.progress <= 0.0 || !alt {
                return false;
            }
            bars.iter().any(|bar| {
                let top = bar.top.min(target.top);
                let bottom = bar.bottom.max(target.bottom);
                pointer.0 >= target.left - 10
                    && pointer.0 < target.right + 10
                    && pointer.1 >= top
                    && pointer.1 < bottom
            })
        });
        let wanted =
            self.target.is_some() && ((alt && (bar.is_some() || over_bridge)) || over_surface);
        let destination = if wanted { 1.0 } else { 0.0 };
        if reduced_motion && self.animation.is_some() {
            self.animation = None;
            self.progress = destination;
            changed = true;
        } else if self.animation.map(|a| a.to) != Some(destination)
            && (self.progress - destination).abs() > f32::EPSILON
        {
            if reduced_motion {
                self.animation = None;
                self.progress = destination;
                changed = true;
            } else {
                self.animation = Some(Animation {
                    started: now,
                    from: self.progress,
                    to: destination,
                    duration: if wanted { SHOW_TIME } else { HIDE_TIME },
                });
            }
        }
        if self.progress > 0.0 || self.animation.is_some() {
            if self.surface.is_none() {
                self.surface = Surface::new(false);
            }
            if changed || !self.visible() {
                self.repaint();
            }
        } else if let Some(surface) = self.surface.as_mut() {
            surface.hide();
        }
    }

    fn advance(&mut self, now: Instant) {
        let Some(animation) = self.animation else {
            return;
        };
        let fraction = now
            .saturating_duration_since(animation.started)
            .as_secs_f32()
            / animation.duration.as_secs_f32();
        if fraction >= 1.0 {
            self.progress = animation.to;
            self.animation = None;
        } else {
            let ease = if animation.to > animation.from {
                ease_out_back(fraction)
            } else {
                ease_out_cubic(fraction)
            };
            self.progress =
                (animation.from + (animation.to - animation.from) * ease).clamp(0.0, 1.06);
        }
    }

    fn repaint(&mut self) {
        let Some(target) = self.target else {
            return;
        };
        let show_task_view = self.show_task_view;
        let Some(surface) = self.surface.as_mut() else {
            return;
        };
        let progress = self.progress.clamp(0.0, 1.06);
        if progress <= 0.0 {
            surface.hide();
            return;
        }
        let visual = 0.90 + 0.10 * progress;
        let paint_scale = self.scale * visual;
        let logical_width = logical_width(show_task_view);
        let (width, height) = (
            (logical_width * paint_scale).round() as i32,
            (HEIGHT * paint_scale).round() as i32,
        );
        let center = target.left + target.width() / 2;
        let lift = ((1.0 - progress.min(1.0)) * 8.0 * self.scale).round() as i32;
        let left = center - width / 2;
        let top = target.top + (target.height() - height) / 2 + lift;
        let opacity = (progress.min(1.0) * 255.0).round() as u8;
        let hover = self.hover;
        let label = crate::t(self.language, "Search", "Suche", "Suechi");
        self.paint_scale = paint_scale;
        surface.draw(
            Rect {
                left,
                top,
                right: left + width,
                bottom: top + height,
            },
            paint_scale,
            opacity,
            |c| {
                c.fill_round((0.0, 0.0, logical_width, HEIGHT), 23.0, 0x000000);
                if show_task_view && hover == Some(Action::TaskView) {
                    c.fill_round_alpha((TASK_LEFT, 5.0, 40.0, 38.0), 15.0, 0xFFFFFF, 0.12);
                }
                c.fill_round(
                    (SEARCH_LEFT, 5.0, SEARCH_RIGHT - SEARCH_LEFT, 38.0),
                    18.0,
                    if hover == Some(Action::Search) {
                        0x292929
                    } else {
                        0x1B1B1B
                    },
                );
                c.outline_round_alpha(
                    (
                        SEARCH_LEFT + 0.5,
                        5.5,
                        SEARCH_RIGHT - SEARCH_LEFT - 1.0,
                        37.0,
                    ),
                    17.5,
                    1.0,
                    0xFFFFFF,
                    0.15,
                );
                c.outline_round((20.0, 17.0, 11.0, 11.0), 5.5, 1.6, 0xDDDDDD);
                c.line((30.0, 27.0), (35.0, 32.0), 0xDDDDDD);
                c.text(
                    label,
                    (44.0, 6.0, 199.0, 36.0),
                    14.0,
                    450,
                    Align::Left,
                    0xD6D6D6,
                );
                if show_task_view {
                    // Two small windows, the same visual language as the native Task View icon.
                    c.outline_round((TASK_LEFT + 10.0, 14.0, 16.0, 15.0), 2.0, 1.4, 0xEAEAEA);
                    c.outline_round((TASK_LEFT + 16.0, 18.0, 16.0, 15.0), 2.0, 1.4, 0xEAEAEA);
                }
            },
        );
    }

    pub fn mouse(&mut self, message: u32, x: i32, y: i32) -> Option<Action> {
        let scale = self.paint_scale.max(0.1);
        let hit = action_at(x as f32 / scale, y as f32 / scale, self.show_task_view);
        match message {
            0x0200 => {
                if hit != self.hover {
                    self.hover = hit;
                    self.repaint();
                }
                None
            }
            0x02A3 => {
                self.hover = None;
                self.repaint();
                None
            }
            0x0201 => {
                self.pressed = hit;
                None
            }
            0x0202 => {
                let clicked = self
                    .pressed
                    .take()
                    .filter(|pressed| Some(*pressed) == hit)?;
                if clicked == Action::Search {
                    if self.reduced_motion {
                        self.hide_main();
                        self.show_landing_without_motion();
                        self.launch_pending = true;
                        self.search_watch_until = Some(Instant::now() + HANDOFF_TIMEOUT);
                    } else {
                        self.begin_search_handoff();
                    }
                    self.suppress_until_alt_release = true;
                } else {
                    self.hide();
                }
                Some(clicked)
            }
            _ => None,
        }
    }
}

impl Drop for AltShelf {
    fn drop(&mut self) {
        self.restore_search_position();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn popup_sits_above_bottom_taskbar_without_overlap() {
        let screen = Rect {
            left: 100,
            top: 50,
            right: 2020,
            bottom: 1130,
        };
        let bar = Rect {
            left: 100,
            top: 1080,
            right: 2020,
            bottom: 1130,
        };
        let popup = bounds_for(bar, screen, 1.25, true).unwrap();
        assert_eq!(
            popup.left + popup.width() / 2,
            screen.left + screen.width() / 2
        );
        assert!(popup.bottom < bar.top);
    }

    #[test]
    fn search_and_task_view_have_separate_targets() {
        assert_eq!(action_at(70.0, 24.0, true), Some(Action::Search));
        assert_eq!(action_at(285.0, 24.0, true), Some(Action::TaskView));
        assert_eq!(action_at(285.0, 24.0, false), None);
        assert_eq!(action_at(262.0, 24.0, true), None);
    }

    #[test]
    fn hiding_task_view_shortens_the_pill() {
        let screen = Rect {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1080,
        };
        let bar = Rect {
            left: 0,
            top: 1030,
            right: 1920,
            bottom: 1080,
        };
        let full = bounds_for(bar, screen, 1.0, true).unwrap();
        let search = bounds_for(bar, screen, 1.0, false).unwrap();
        assert_eq!(full.width(), WIDTH as i32);
        assert_eq!(search.width(), TASK_LEFT as i32);
        assert_eq!(
            full.left + full.width() / 2,
            search.left + search.width() / 2
        );
    }

    #[test]
    fn opening_curve_starts_closed_and_settles() {
        assert_eq!(ease_out_back(0.0), 0.0);
        assert_eq!(ease_out_back(1.0), 1.0);
        assert!(ease_out_back(0.8) > 1.0);
    }

    #[test]
    fn search_handoff_stays_on_its_display_and_reaches_the_lower_left() {
        let screen = Rect {
            left: 1920,
            top: 100,
            right: 3840,
            bottom: 1180,
        };
        let from = Rect {
            left: 2657,
            top: 1029,
            right: 3036,
            bottom: 1086,
        };
        let to = handoff_target(from, screen, 1.5);
        assert_eq!(
            to.left,
            screen.left + ((SEARCH_EDGE + SEARCH_INPUT_INSET) * 1.5).round() as i32
        );
        assert!(to.left < from.left && to.top > from.top);
        assert!(to.left >= screen.left && to.right <= screen.right);
        assert!(to.top >= screen.top && to.bottom <= screen.bottom);
        let landing = landing_bounds(screen, 1.5, true);
        assert_eq!(landing.left, screen.left + 15);
        assert!(landing.left < to.left && landing.right > to.right);
        assert!(landing.top < to.top && landing.bottom > to.bottom);
        let top_from = Rect {
            top: 112,
            bottom: 169,
            ..from
        };
        let top_landing = landing_bounds(screen, 1.5, false);
        assert_eq!(top_landing.top, screen.top);
        assert!(top_landing.bottom > handoff_target(top_from, screen, 1.5).bottom);
    }

    #[test]
    fn search_handoff_without_a_surface_requests_one_launch() {
        let mut shelf = AltShelf::default();
        shelf.begin_search_handoff();
        assert!(shelf.take_search_launch());
        assert!(!shelf.take_search_launch());
        assert!(shelf.watching_search()); // bounded SearchHost watch, even with no visual handoff
    }

    #[test]
    fn search_window_shift_preserves_size_and_screen_margin() {
        let screen = Rect {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1080,
        };
        let original = Rect {
            left: 383,
            top: 54,
            right: 1583,
            bottom: 1080,
        };
        let shifted = shifted_search_rect(original, screen, 1.5).unwrap();
        assert_eq!(shifted.left, 24);
        assert_eq!(shifted.width(), original.width());
        assert_eq!(shifted.height(), original.height());

        let near_edge = Rect {
            left: 40,
            right: 1240,
            ..original
        };
        assert_eq!(
            shifted_search_rect(near_edge, screen, 1.5).unwrap().left,
            24
        );
        let already_left = Rect {
            left: 20,
            right: 1220,
            ..original
        };
        assert!(shifted_search_rect(already_left, screen, 1.5).is_none());
        let narrow_screen = Rect {
            right: 1100,
            ..screen
        };
        assert!(shifted_search_rect(original, narrow_screen, 1.5).is_none());
    }
}
