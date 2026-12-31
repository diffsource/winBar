//! A second, elevated Edge Islands surface for the native Windows shortcuts hidden from the
//! crowded taskbar row. Search hands off to Windows Search; it is deliberately not a fake edit box.

use crate::Language;
use crate::bindings::HWND;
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

pub struct AltShelf {
    surface: Option<Surface>,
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
        self.animation.is_some()
    }

    pub fn hide(&mut self) {
        if let Some(surface) = self.surface.as_mut() {
            surface.hide();
        }
        self.animation = None;
        self.progress = 0.0;
        self.hover = None;
        self.pressed = None;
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
                self.hide();
                Some(clicked)
            }
            _ => None,
        }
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
}
