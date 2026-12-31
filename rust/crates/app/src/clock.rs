//! Styled clock pill on each horizontal taskbar and its world-time and battery hover card
//! (DesignClock and ClockHoverCard in TaskbarExtras.cs).
//!
//! The pill repaints only when the minute, its place or its layout change. The card needs the
//! pointer, so the shell polls it while a pill with card content is shown.

use crate::Language;
use crate::bindings::*;
use crate::gfx::{Align, Surface, dpi_scale};
use crate::win::{self, Rect, Taskbar};
use std::collections::HashMap;

/// What one taskbar's clock should show.
#[derive(Clone, PartialEq, Debug)]
pub struct Want {
    /// 0 off, 1 time, 2 time and date.
    pub layout: u32,
    pub second_zone: Option<String>,
}

struct Pill {
    surface: Surface,
    layout: u32,
    scale: f32,
    bottom: bool,
    zone: Option<String>,
    drawn: Option<(Rect, u32, u16)>,
}

#[derive(Default)]
pub struct Clock {
    pills: HashMap<isize, Pill>,
    card: Option<Surface>,
    card_drawn: Option<(Rect, Vec<(String, String)>)>,
    zones: Vec<(String, Option<DYNAMIC_TIME_ZONE_INFORMATION>)>,
    world: Vec<String>,
    language: Language,
    islands: bool,
}

/// DesignClock.VisibleBar: the part of a bar on its screen, or `None` while it is (partly)
/// auto-hidden or too short for the pill.
pub fn visible_bar(bar: Rect, screen: Rect) -> Option<Rect> {
    let visible = bar.intersect(&screen);
    let enough = visible.width() > 0
        && visible.width() * 10 >= bar.width() * 9
        && visible.height() >= 26
        && visible.height() >= bar.height() - (bar.height() / 8).max(4);
    enough.then_some(visible)
}

/// DesignClock.ClockBounds: pill size scaled by DPI and to fit the bar, at its right end.
pub fn clock_bounds(bar: Rect, screen: Rect, layout: u32, dpi: f32) -> (Rect, f32) {
    let (base_w, base_h) = if layout == 1 {
        (82.0, 36.0)
    } else {
        (108.0, 40.0)
    };
    let fit = ((bar.height() as f32 - 4.0) / base_h).max(0.4);
    let scale = dpi.min(fit);
    let (w, h) = (
        (base_w * scale).round() as i32,
        (base_h * scale).round() as i32,
    );
    let margin = ((9.0 * scale).round() as i32).max(3);
    let x = (bar.right - w - margin).clamp(screen.left, (screen.right - w).max(screen.left));
    let y = bar.top + (bar.height() - h) / 2;
    (
        Rect {
            left: x,
            top: y,
            right: x + w,
            bottom: y + h,
        },
        scale,
    )
}

const DAYS_EN: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
const DAYS_ZH: [&str; 7] = ["周日", "周一", "周二", "周三", "周四", "周五", "周六"];
const DAYS_DE: [&str; 7] = ["So", "Mo", "Di", "Mi", "Do", "Fr", "Sa"];

fn now() -> SYSTEMTIME {
    let mut time = SYSTEMTIME::default();
    unsafe { GetLocalTime(&mut time) };
    time
}

fn hhmm(t: &SYSTEMTIME) -> String {
    format!("{:02}:{:02}", t.wHour, t.wMinute)
}

/// "ddd, dd.MM." in German, "ddd M/d" in English.
pub fn date_text(t: &SYSTEMTIME, language: Language) -> String {
    let day = usize::from(t.wDayOfWeek) % 7;
    match language {
        Language::German | Language::Swiss => {
            format!("{}, {:02}.{:02}.", DAYS_DE[day], t.wDay, t.wMonth)
        }
        Language::Chinese => format!("{} {}月{}日", DAYS_ZH[day], t.wMonth, t.wDay),
        Language::English => format!("{} {}/{}", DAYS_EN[day], t.wMonth, t.wDay),
    }
}

/// Windows time zone ids (`TimeZoneKeyName`), sorted, for the settings dropdowns.
pub fn zone_ids() -> Vec<String> {
    let mut ids = Vec::new();
    for index in 0..1000 {
        let mut zone: DYNAMIC_TIME_ZONE_INFORMATION = unsafe { core::mem::zeroed() };
        if unsafe { EnumDynamicTimeZoneInformation(index, &mut zone) } != 0 {
            break; // ERROR_NO_MORE_ITEMS
        }
        ids.push(win::from_wide(&zone.TimeZoneKeyName));
    }
    ids.sort();
    ids
}

fn find_zone(id: &str) -> Option<DYNAMIC_TIME_ZONE_INFORMATION> {
    for index in 0.. {
        let mut zone: DYNAMIC_TIME_ZONE_INFORMATION = unsafe { core::mem::zeroed() };
        if unsafe { EnumDynamicTimeZoneInformation(index, &mut zone) } != 0 {
            return None; // ERROR_NO_MORE_ITEMS
        }
        if win::from_wide(&zone.TimeZoneKeyName).eq_ignore_ascii_case(id) {
            return Some(zone);
        }
    }
    None
}

fn zone_time(zone: &DYNAMIC_TIME_ZONE_INFORMATION) -> Option<SYSTEMTIME> {
    let mut utc = SYSTEMTIME::default();
    let mut local = SYSTEMTIME::default();
    unsafe {
        GetSystemTime(&mut utc);
        SystemTimeToTzSpecificLocalTimeEx(zone, &utc, &mut local)
    }
    .as_bool()
    .then_some(local)
}

/// Battery row: detail and percent, `None` without a system battery.
fn battery(language: Language) -> Option<(String, String)> {
    let mut status = SYSTEM_POWER_STATUS::default();
    if !unsafe { GetSystemPowerStatus(&mut status) }.as_bool() || status.BatteryFlag & 128 != 0 {
        return None;
    }
    let percent = u32::from(status.BatteryLifePercent).min(100);
    let detail = if status.ACLineStatus == 1 {
        match language {
            Language::German | Language::Swiss => "Lädt",
            Language::Chinese => "充电中",
            Language::English => "Charging",
        }
        .to_string()
    } else if status.BatteryLifeTime != u32::MAX && status.BatteryLifeTime > 0 {
        let seconds = status.BatteryLifeTime;
        match language {
            Language::Chinese => format!("{}小时{}分", seconds / 3600, (seconds / 60) % 60),
            _ => format!("{}h {}m", seconds / 3600, (seconds / 60) % 60),
        }
    } else {
        match language {
            Language::German | Language::Swiss => "Akku",
            Language::Chinese => "电池",
            Language::English => "Battery",
        }
        .to_string()
    };
    Some((detail, format!("{percent}%")))
}

impl Clock {
    pub fn any_shown(&self) -> bool {
        self.pills.values().any(|p| p.surface.visible)
    }

    /// True while hovering could show a card: world zones or a battery.
    pub fn card_possible(&self) -> bool {
        self.any_shown()
            && (!self.world.is_empty()
                || self
                    .pills
                    .values()
                    .any(|p| p.surface.visible && p.zone.is_some())
                || battery(Language::English).is_some())
    }

    /// Places, repaints or hides the pills. `want` gives each bar's clock.
    pub fn update(
        &mut self,
        bars: &[Taskbar],
        world: &[String],
        language: Language,
        islands: bool,
        want: impl Fn(&Taskbar) -> Want,
    ) {
        if self.language != language || self.islands != islands {
            self.card_drawn = None;
            for pill in self.pills.values_mut() {
                pill.drawn = None;
            }
        }
        self.language = language;
        self.islands = islands;
        if self.world != world {
            self.world = world.to_vec();
            self.zones.clear();
        }
        let minute = now().wMinute;
        for bar in bars {
            let key = bar.handle as isize;
            let wanted = want(bar);
            let place = (wanted.layout != 0
                && bar.bounds.width() > bar.bounds.height() * 3
                && !win::covered_by_fullscreen(bar.screen.bounds))
            .then(|| visible_bar(bar.bounds, bar.screen.bounds))
            .flatten();
            let Some(visible) = place else {
                if let Some(pill) = self.pills.get_mut(&key) {
                    pill.surface.hide();
                    pill.drawn = None;
                }
                continue;
            };
            let pill = match self.pills.entry(key) {
                std::collections::hash_map::Entry::Occupied(entry) => entry.into_mut(),
                std::collections::hash_map::Entry::Vacant(entry) => {
                    let Some(surface) = Surface::new(true) else {
                        continue;
                    };
                    entry.insert(Pill {
                        surface,
                        layout: 0,
                        scale: 1.0,
                        bottom: true,
                        zone: None,
                        drawn: None,
                    })
                }
            };
            let (mut bounds, scale) = clock_bounds(
                visible,
                bar.screen.bounds,
                wanted.layout,
                dpi_scale(bar.bounds),
            );
            let bottom = bar.bounds.top >= bar.screen.bounds.top + bar.screen.bounds.height() / 2;
            if islands {
                let height = bounds.height();
                bounds.top = if bottom {
                    visible.bottom - height
                } else {
                    visible.top
                };
                bounds.bottom = bounds.top + height;
            }
            pill.layout = wanted.layout;
            pill.scale = scale;
            pill.bottom = bottom;
            pill.zone = wanted.second_zone;
            if pill.drawn != Some((bounds, pill.layout, minute)) || !pill.surface.visible {
                paint_pill(pill, bounds, language, islands);
            }
        }
        self.pills
            .retain(|&key, _| bars.iter().any(|b| b.handle as isize == key));
        if !self.any_shown() {
            self.hide_card();
        }
    }

    /// Minute tick: repaint every shown pill.
    pub fn tick(&mut self) {
        let language = self.language;
        let islands = self.islands;
        for pill in self.pills.values_mut().filter(|p| p.surface.visible) {
            let bounds = pill.surface.bounds;
            paint_pill(pill, bounds, language, islands);
        }
        self.card_drawn = None;
    }

    pub fn hide_all(&mut self) {
        for pill in self.pills.values_mut() {
            pill.surface.hide();
            pill.drawn = None;
        }
        self.hide_card();
    }

    fn hide_card(&mut self) {
        if let Some(card) = self.card.as_mut() {
            card.hide();
        }
        self.card_drawn = None;
    }

    /// Pointer poll: shows the card over a pill, keeps it while the pointer is on it.
    pub fn hover(&mut self, pointer: (i32, i32), bars: &[Taskbar]) {
        let card_hit = self.card.as_ref().is_some_and(|c| c.contains(pointer));
        let hovered = self
            .pills
            .iter()
            .find(|(_, p)| p.surface.contains(pointer))
            .map(|(&key, p)| (key, p.surface.bounds, p.zone.clone()));
        let Some((key, pill, second)) = hovered.or_else(|| {
            // On the card: keep the rows of the pill it belongs to.
            card_hit
                .then(|| {
                    self.pills
                        .iter()
                        .filter(|(_, p)| p.surface.visible)
                        .min_by_key(|(_, p)| {
                            let card = self.card.as_ref().map_or(Rect::default(), |c| c.bounds);
                            (p.surface.bounds.right - card.right).abs()
                        })
                        .map(|(&key, p)| (key, p.surface.bounds, p.zone.clone()))
                })
                .flatten()
        }) else {
            self.hide_card();
            return;
        };
        let language = self.language;
        let mut rows: Vec<(String, String)> = Vec::new();
        let mut ids: Vec<String> = second.into_iter().collect();
        for id in &self.world {
            if !ids.iter().any(|known| known.eq_ignore_ascii_case(id)) {
                ids.push(id.clone());
            }
        }
        for id in ids {
            if !self.zones.iter().any(|(known, _)| *known == id) {
                let zone = find_zone(&id);
                self.zones.push((id.clone(), zone));
            }
            let zone = self.zones.iter().find(|(known, _)| *known == id);
            if let Some((_, Some(zone))) = zone
                && let Some(time) = zone_time(zone)
            {
                rows.push((win::from_wide(&zone.StandardName), hhmm(&time)));
            }
        }
        let battery = battery(language);
        if rows.is_empty() && battery.is_none() {
            self.hide_card();
            return;
        }
        rows.insert(
            0,
            (
                match language {
                    Language::German | Language::Swiss => "Hier",
                    Language::Chinese => "本地",
                    Language::English => "Here",
                }
                .to_string(),
                hhmm(&now()),
            ),
        );
        rows.extend(battery);
        let Some(bar) = bars.iter().find(|b| b.handle as isize == key) else {
            return;
        };
        let screen = bar.screen.bounds;
        let base_h = 50.0 + rows.len() as f32 * 43.0;
        let scale = dpi_scale(bar.bounds)
            .min((screen.width() as f32 - 16.0) / 250.0)
            .min((screen.height() as f32 - 16.0) / base_h);
        let (w, h) = (
            (250.0 * scale).round() as i32,
            (base_h * scale).round() as i32,
        );
        let x =
            (pill.right - w).clamp(screen.left + 8, (screen.right - w - 8).max(screen.left + 8));
        let y = if bar.bounds.top > screen.top + screen.height() / 2 {
            bar.bounds.top - h - 8
        } else {
            bar.bounds.bottom + 8
        }
        .clamp(screen.top + 8, (screen.bottom - h - 8).max(screen.top + 8));
        let bounds = Rect {
            left: x,
            top: y,
            right: x + w,
            bottom: y + h,
        };
        if self.card_drawn.as_ref() == Some(&(bounds, rows.clone())) {
            return;
        }
        if self.card.is_none() {
            self.card = Surface::new(true);
        }
        let Some(card) = self.card.as_mut() else {
            return;
        };
        let heading = match language {
            Language::German | Language::Swiss => "WELTZEIT",
            Language::Chinese => "世界时间",
            Language::English => "WORLD TIME",
        };
        let islands = self.islands;
        card.draw(bounds, scale, if islands { 255 } else { 250 }, |c| {
            if islands {
                c.fill_round((0.0, 0.0, 250.0, base_h), 20.0, 0x000000);
            } else {
                c.panel((250.0, base_h), 8.0, 0x1B2536, 0x5E779A);
            }
            c.text(
                heading,
                (17.0, 12.0, 216.0, 18.0),
                10.0,
                700,
                Align::Left,
                if islands { 0xA6A6A6 } else { 0x7DA2D3 },
            );
            for (row, (label, value)) in rows.iter().enumerate() {
                let y = 39.0 + row as f32 * 43.0;
                if row > 0 {
                    c.line(
                        (17.0, y - 4.0),
                        (233.0, y - 4.0),
                        if islands { 0x333333 } else { 0x3E526F },
                    );
                }
                c.text(
                    label,
                    (17.0, y, 150.0, 30.0),
                    12.0,
                    400,
                    Align::Left,
                    if islands { 0xA6A6A6 } else { 0xB1C9E7 },
                );
                c.text(
                    value,
                    (172.0, y, 60.0, 30.0),
                    17.3,
                    700,
                    Align::Right,
                    0xFFFFFF,
                );
            }
        });
        self.card_drawn = Some((bounds, rows));
    }
}

fn paint_pill(pill: &mut Pill, bounds: Rect, language: Language, islands: bool) {
    let time = now();
    let layout = pill.layout;
    let (w, h) = if layout == 1 {
        (82.0, 36.0)
    } else {
        (108.0, 40.0)
    };
    let clock = hhmm(&time);
    let date = date_text(&time, language);
    let bottom = pill.bottom;
    pill.surface.draw(bounds, pill.scale, 255, |c| {
        if islands {
            // The off-surface half of the rounded rectangle is clipped at the screen edge.
            let top = if bottom { 0.0 } else { -18.0 };
            c.fill_round((0.0, top, w, h + 18.0), 18.0, 0x000000);
        } else {
            c.panel((w, h), 6.0, 0x1A2233, 0x4B6A99);
        }
        let area = if layout == 1 {
            (4.0, 7.0, 74.0, 23.0)
        } else {
            (4.0, 2.0, 100.0, 23.0)
        };
        c.text(&clock, area, 17.3, 700, Align::Center, 0xFFFFFF);
        if layout == 2 {
            c.text(
                &date,
                (4.0, 24.0, 100.0, 13.0),
                10.0,
                400,
                Align::Center,
                if islands { 0xA6A6A6 } else { 0xA5C6F5 },
            );
        }
    });
    pill.drawn = Some((bounds, layout, time.wMinute));
}

/// Milliseconds until the next minute starts, for the one-shot repaint timer.
pub fn ms_to_next_minute() -> u32 {
    let t = now();
    60_000 - (u32::from(t.wSecond) * 1000 + u32::from(t.wMilliseconds)).min(59_999) + 50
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
    fn pill_sits_at_the_right_end_and_fits_the_bar() {
        let screen = r(0, 0, 1920, 1080);
        let bar = r(0, 1032, 1920, 1080);
        let (bounds, scale) = clock_bounds(bar, screen, 2, 1.0);
        assert!((scale - 1.0).abs() < 0.01 || scale < 1.0);
        assert_eq!(bounds.right, 1920 - 9);
        assert_eq!(bounds.top + bounds.height() / 2, 1032 + 24);
        // A 48 px bar at 150 %: the height fit wins.
        let (_, scale) = clock_bounds(bar, screen, 1, 1.5);
        assert!((scale - 44.0 / 36.0).abs() < 0.01);
    }

    #[test]
    fn hidden_or_short_bars_get_no_pill() {
        let screen = r(0, 0, 1920, 1080);
        assert!(visible_bar(r(0, 1032, 1920, 1080), screen).is_some());
        assert!(visible_bar(r(0, 1078, 1920, 1126), screen).is_none()); // auto-hidden
        assert!(visible_bar(r(0, 1060, 1920, 1080), screen).is_none()); // 20 px
    }

    #[test]
    fn date_follows_the_language() {
        let t = SYSTEMTIME {
            wYear: 2026,
            wMonth: 12,
            wDayOfWeek: 5,
            wDay: 4,
            ..Default::default()
        };
        assert_eq!(date_text(&t, Language::German), "Fr, 04.12.");
        assert_eq!(date_text(&t, Language::English), "Fri 12/4");
        assert_eq!(date_text(&t, Language::Chinese), "周五 12月4日");
    }
}
