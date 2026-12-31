//! Media rail: a 3 px progress line on the primary taskbar, with a card for title, source,
//! play/pause and seeking on hover (MediaRail.cs).
//!
//! The Windows media session API runs on its own MTA thread, started only while the rail is on.
//! Its events post `WM_MEDIA` to the shell with a fresh snapshot; the shell thread only draws.
//! shortcut: no cover art (the card shows a note symbol) and seeking is by click, not drag.

use crate::Language;
use crate::bindings::*;
use crate::gfx::{Align, Surface, dpi_scale};
use crate::win::{Rect, Taskbar};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub const WM_MEDIA: u32 = 0x8000 + 51;
const CARD_W: f32 = 340.0;
const CARD_H: f32 = 130.0;

#[derive(Clone, Debug, PartialEq)]
pub struct Snapshot {
    pub title: String,
    pub artist: String,
    pub source: String,
    pub sessions: u32,
    pub playing: bool,
    /// Seconds into the track at `taken`.
    pub position: f64,
    pub duration: f64,
    pub taken: Instant,
}

impl Snapshot {
    pub fn progress(&self) -> f64 {
        let mut position = self.position;
        if self.playing {
            position += self.taken.elapsed().as_secs_f64();
        }
        (position / self.duration).clamp(0.0, 1.0)
    }
}

enum Command {
    Refresh,
    Toggle,
    Seek(f64),
    Cycle,
    Quit,
}

struct Worker {
    commands: Sender<Command>,
    snapshot: Arc<Mutex<Option<Snapshot>>>,
}

#[derive(Default)]
pub struct Media {
    worker: Option<Worker>,
    rail: Option<Surface>,
    card: Option<Surface>,
    card_scale: f32,
    drawn: Option<(Rect, u32, bool)>,
    card_drawn: Option<(Rect, String, String, String, bool, u32)>,
    language: Language,
    islands: bool,
}

/// MediaRail's source label: the package name or the EXE name without extension.
pub fn source_label(id: &str) -> String {
    let display = if id.contains('!') {
        id.split('!')
            .next()
            .unwrap_or("")
            .split('_')
            .next()
            .unwrap_or("")
    } else {
        let name = id.rsplit(['\\', '/']).next().unwrap_or(id);
        name.rsplit_once('.').map_or(name, |(stem, _)| stem)
    };
    if display.trim().is_empty() {
        id
    } else {
        display
    }
    .to_string()
}

impl Media {
    /// Change only the paint treatment; the media worker and its event schedule stay unchanged.
    pub fn set_islands(&mut self, islands: bool) {
        if self.islands != islands {
            self.islands = islands;
            self.drawn = None;
            self.card_drawn = None;
        }
    }

    /// Rail shown: the shell polls the pointer for the card and ticks the progress while playing.
    pub fn shown(&self) -> bool {
        self.rail.as_ref().is_some_and(|r| r.visible)
    }

    pub fn playing(&self) -> bool {
        self.shown() && self.snapshot().is_some_and(|s| s.playing)
    }

    fn snapshot(&self) -> Option<Snapshot> {
        let worker = self.worker.as_ref()?;
        worker.snapshot.lock().ok()?.clone()
    }

    pub fn card_window(&self) -> Option<HWND> {
        self.card.as_ref().map(|c| c.window)
    }

    /// Starts or stops the session reader.
    pub fn enable(&mut self, on: bool, shell: HWND) {
        match (on, self.worker.is_some()) {
            (true, false) => self.worker = start(shell),
            (false, true) => {
                if let Some(worker) = self.worker.take() {
                    let _ = worker.commands.send(Command::Quit);
                }
                self.hide();
            }
            _ => {}
        }
    }

    pub fn hide(&mut self) {
        for surface in [self.rail.as_mut(), self.card.as_mut()]
            .into_iter()
            .flatten()
        {
            surface.hide();
        }
        self.drawn = None;
        self.card_drawn = None;
    }

    /// Places and paints the rail on the primary horizontal taskbar; `pointer` drives the card.
    pub fn update(&mut self, bars: &[Taskbar], pointer: (i32, i32), language: Language) {
        if self.language != language {
            self.card_drawn = None;
        }
        self.language = language;
        let Some(snapshot) = self
            .snapshot()
            .filter(|s| s.duration > 0.0 && s.duration <= 86_400.0)
        else {
            self.hide();
            return;
        };
        let bar = bars.iter().find(|b| {
            b.screen.primary
                && b.bounds.width() > b.bounds.height() * 3
                && crate::clock::visible_bar(b.bounds, b.screen.bounds).is_some()
                && !crate::win::covered_by_fullscreen(b.screen.bounds)
        });
        let Some(bar) = bar else {
            self.hide();
            return;
        };
        let screen = bar.screen.bounds;
        let b = bar.bounds;
        let width = (b.width() / 4).min(180);
        let x = b.left + (b.width() - width) / 2;
        let lower = b.top >= screen.top + screen.height() / 2;
        let y = if lower { b.top + 2 } else { b.bottom - 5 };
        let rail = Rect {
            left: x,
            top: y,
            right: x + width,
            bottom: y + 3,
        };
        let progress = snapshot.progress();
        let filled = (f64::from(width) * progress).round() as u32;
        if self.rail.is_none() {
            self.rail = Surface::new(true);
        }
        if let Some(surface) = self.rail.as_mut()
            && (self.drawn != Some((rail, filled, snapshot.playing)) || !surface.visible)
        {
            let islands = self.islands;
            let color = if islands {
                if snapshot.playing { 0x0A84FF } else { 0xA6A6A6 }
            } else if snapshot.playing {
                0x94C3FF
            } else {
                0x7C8EA9
            };
            surface.draw(rail, 1.0, 255, |c| {
                c.fill_round(
                    (0.0, 0.0, width as f32, 3.0),
                    1.5,
                    if islands { 0x333333 } else { 0x35455D },
                );
                if filled > 0 {
                    c.fill_round((0.0, 0.0, filled as f32, 3.0), 1.5, color);
                }
            });
            self.drawn = Some((rail, filled, snapshot.playing));
        }

        let zone = Rect {
            left: rail.left - 14,
            top: rail.top - 16,
            right: rail.right + 14,
            bottom: rail.bottom + 16,
        };
        let on_card = self.card.as_ref().is_some_and(|c| c.contains(pointer));
        if !zone.contains(pointer.0, pointer.1) && !on_card {
            if let Some(card) = self.card.as_mut() {
                card.hide();
            }
            self.card_drawn = None;
            return;
        }
        let scale = dpi_scale(b);
        let (w, h) = (
            (CARD_W * scale).round() as i32,
            (CARD_H * scale).round() as i32,
        );
        let cx = (x + (width - w) / 2)
            .clamp(screen.left + 8, (screen.right - w - 8).max(screen.left + 8));
        let cy = if lower { b.top - h - 8 } else { b.bottom + 8 };
        let bounds = Rect {
            left: cx,
            top: cy,
            right: cx + w,
            bottom: cy + h,
        };
        let seek = (308.0 * progress).round() as u32;
        let key = (
            bounds,
            snapshot.title.clone(),
            snapshot.artist.clone(),
            snapshot.source.clone(),
            snapshot.playing,
            seek,
        );
        if self.card_drawn.as_ref() == Some(&key) && self.card.as_ref().is_some_and(|c| c.visible) {
            return;
        }
        if self.card.is_none() {
            self.card = Surface::new(false);
        }
        self.card_scale = scale;
        let Some(card) = self.card.as_mut() else {
            return;
        };
        let title = if snapshot.title.trim().is_empty() {
            match language {
                Language::German | Language::Swiss => "Wiedergabe",
                Language::Chinese => "正在播放",
                Language::English => "Now playing",
            }
            .to_string()
        } else {
            snapshot.title.clone()
        };
        let source = if snapshot.sessions > 1 {
            format!("{}  ▾", snapshot.source)
        } else {
            snapshot.source.clone()
        };
        let islands = self.islands;
        card.draw(bounds, scale, if islands { 255 } else { 250 }, |c| {
            if islands {
                c.fill_round((0.0, 0.0, CARD_W, CARD_H), 24.0, 0x000000);
            } else {
                c.panel((CARD_W, CARD_H), 8.0, 0x1B2536, 0x5E779A);
            }
            c.fill_round(
                (16.0, 19.0, 62.0, 62.0),
                if islands { 16.0 } else { 10.0 },
                if islands { 0x1C1C1E } else { 0x2B405A },
            );
            c.text(
                "♫",
                (16.0, 19.0, 62.0, 62.0),
                26.0,
                400,
                Align::Center,
                if islands { 0xFFFFFF } else { 0x94C3FF },
            );
            c.text(
                &title,
                (91.0, 17.0, 183.0, 26.0),
                13.3,
                600,
                Align::Left,
                0xFFFFFF,
            );
            c.text(
                &snapshot.artist,
                (91.0, 43.0, 183.0, 21.0),
                11.3,
                400,
                Align::Left,
                if islands { 0xA6A6A6 } else { 0xABC1E1 },
            );
            c.fill_round(
                (91.0, 77.0, 188.0, 23.0),
                11.5,
                if islands { 0x1C1C1E } else { 0x2B405A },
            );
            c.text(
                &source,
                (101.0, 77.0, 170.0, 23.0),
                11.0,
                600,
                Align::Left,
                if islands { 0xA6A6A6 } else { 0xD0E0F5 },
            );
            c.ellipse(
                (303.0, 47.0),
                20.0,
                if islands { 0x262626 } else { 0x395377 },
            );
            if snapshot.playing {
                c.fill_rect((296.0, 39.0, 5.0, 16.0), 0xFFFFFF);
                c.fill_rect((305.0, 39.0, 5.0, 16.0), 0xFFFFFF);
            } else {
                c.triangle([(298.0, 38.0), (298.0, 56.0), (313.0, 47.0)], 0xFFFFFF);
            }
            c.fill_round(
                (16.0, 115.0, 308.0, 4.0),
                2.0,
                if islands { 0x333333 } else { 0x40526D },
            );
            if seek > 0 {
                c.fill_round(
                    (16.0, 115.0, seek as f32, 4.0),
                    2.0,
                    if islands { 0x0A84FF } else { 0x94C3FF },
                );
            }
        });
        self.card_drawn = Some(key);
    }

    /// A click on the card: source pill, play button or seek bar.
    pub fn click(&mut self, x: i32, y: i32) {
        let scale = if self.card_scale > 0.0 {
            self.card_scale
        } else {
            1.0
        };
        let (x, y) = (x as f32 / scale, y as f32 / scale);
        let Some(worker) = self.worker.as_ref() else {
            return;
        };
        let command = if (283.0..=323.0).contains(&x) && (27.0..=67.0).contains(&y) {
            Command::Toggle
        } else if (91.0..=279.0).contains(&x) && (77.0..=100.0).contains(&y) {
            Command::Cycle
        } else if (16.0..=324.0).contains(&x) && (108.0..=126.0).contains(&y) {
            Command::Seek(f64::from((x - 16.0) / 308.0))
        } else {
            return;
        };
        let _ = worker.commands.send(command);
    }
}

fn start(shell: HWND) -> Option<Worker> {
    let (commands, receiver) = mpsc::channel();
    let snapshot = Arc::new(Mutex::new(None));
    let (events, shared, shell) = (commands.clone(), snapshot.clone(), shell as usize);
    std::thread::Builder::new()
        .name("media".into())
        .spawn(move || {
            let _ = unsafe { CoInitializeEx(core::ptr::null_mut(), 0) }; // MTA
            run(&receiver, &events, &shared, shell);
        })
        .ok()?;
    Some(Worker { commands, snapshot })
}

type Manager = GlobalSystemMediaTransportControlsSessionManager;
type Session = GlobalSystemMediaTransportControlsSession;

fn run(
    receiver: &mpsc::Receiver<Command>,
    events: &Sender<Command>,
    shared: &Mutex<Option<Snapshot>>,
    shell: usize,
) {
    // RequestAsync can fail (policy, service missing): retry after a minute, like the C# build.
    let manager = loop {
        if let Ok(manager) = Manager::RequestAsync().and_then(|op| op.join()) {
            break manager;
        }
        match receiver.recv_timeout(Duration::from_secs(60)) {
            Ok(Command::Quit) | Err(RecvTimeoutError::Disconnected) => return,
            _ => {}
        }
    };
    // Every event only asks for a new read; the handler types differ, so a macro builds each.
    macro_rules! notify {
        () => {{
            let events = events.clone();
            move |_, _| {
                let _ = events.send(Command::Refresh);
            }
        }};
    }
    let _manager_events = (
        manager.CurrentSessionChanged(notify!()).ok(),
        manager.SessionsChanged(notify!()).ok(),
    );
    let mut selected: Option<String> = None;
    let mut session: Option<Session> = None;
    let mut session_events = Vec::new();
    let mut command = Command::Refresh;
    loop {
        match command {
            Command::Quit => return,
            Command::Toggle => {
                if let Some(s) = &session {
                    let _ = s.TryTogglePlayPauseAsync().and_then(|op| op.join());
                }
            }
            Command::Seek(fraction) => {
                if let Some(timeline) = session
                    .as_ref()
                    .and_then(|s| s.GetTimelineProperties().ok())
                    && let (Ok(start), Ok(end)) = (timeline.StartTime(), timeline.EndTime())
                {
                    let span = end.duration - start.duration;
                    if span > 0 {
                        let target =
                            start.duration + (span as f64 * fraction.clamp(0.0, 1.0)) as i64;
                        if let Some(s) = &session {
                            let _ = s
                                .TryChangePlaybackPositionAsync(target)
                                .and_then(|op| op.join());
                        }
                    }
                }
            }
            Command::Cycle => {
                let ids = source_ids(&manager);
                if ids.len() > 1 {
                    let current = session.as_ref().and_then(|s| s.SourceAppUserModelId().ok());
                    let index = current
                        .and_then(|c| ids.iter().position(|id| *id == c))
                        .map_or(0, |i| (i + 1) % ids.len());
                    selected = ids.get(index).cloned();
                }
            }
            Command::Refresh => {}
        }
        // Reconnect: the chosen source if it still plays, else Windows' current session.
        let next = selected
            .as_ref()
            .and_then(|id| find_session(&manager, id))
            .or_else(|| manager.GetCurrentSession().ok());
        if next != session {
            session_events.clear();
            if let Some(s) = &next {
                session_events.extend(
                    [
                        s.MediaPropertiesChanged(notify!()).ok(),
                        s.PlaybackInfoChanged(notify!()).ok(),
                        s.TimelinePropertiesChanged(notify!()).ok(),
                    ]
                    .into_iter()
                    .flatten(),
                );
            }
            session = next;
        }
        let snapshot = session.as_ref().and_then(|s| read(&manager, s));
        if let Ok(mut slot) = shared.lock() {
            *slot = snapshot;
        }
        let _ = unsafe { PostMessageW(shell as HWND, WM_MEDIA, 0, 0) };
        command = match receiver.recv() {
            Ok(command) => command,
            Err(_) => return,
        };
        // A burst of events needs one read.
        while let Ok(next) = receiver.try_recv() {
            if !matches!(next, Command::Refresh) {
                command = next;
                break;
            }
        }
    }
}

fn sessions(manager: &Manager) -> Vec<Session> {
    let Ok(list) = manager.GetSessions() else {
        return Vec::new();
    };
    let count = list.Size().unwrap_or(0);
    (0..count).filter_map(|i| list.GetAt(i).ok()).collect()
}

fn source_ids(manager: &Manager) -> Vec<String> {
    let mut ids: Vec<String> = Vec::new();
    for id in sessions(manager)
        .iter()
        .filter_map(|s| s.SourceAppUserModelId().ok())
    {
        if !id.trim().is_empty() && !ids.iter().any(|known| known.eq_ignore_ascii_case(&id)) {
            ids.push(id);
        }
    }
    ids
}

fn find_session(manager: &Manager, id: &str) -> Option<Session> {
    sessions(manager)
        .into_iter()
        .find(|s| s.SourceAppUserModelId().is_ok_and(|s| s == id))
}

/// 100 ns ticks since 1601, the clock of `LastUpdatedTime`.
fn now_ticks() -> i64 {
    let unix = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos() / 100) as i64;
    unix + 116_444_736_000_000_000
}

fn read(manager: &Manager, session: &Session) -> Option<Snapshot> {
    let timeline = session.GetTimelineProperties().ok()?;
    let start = timeline.StartTime().ok()?.duration;
    let duration = timeline.EndTime().ok()?.duration - start;
    let playing = session
        .GetPlaybackInfo()
        .and_then(|p| p.PlaybackStatus())
        .is_ok_and(|s| s == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing);
    let mut position = timeline.Position().ok()?.duration - start;
    if playing && let Ok(updated) = timeline.LastUpdatedTime() {
        position += (now_ticks() - updated.universal_time).max(0);
    }
    let properties = session
        .TryGetMediaPropertiesAsync()
        .and_then(|op| op.join())
        .ok();
    let (title, artist) = properties.map_or_else(Default::default, |p| {
        (
            p.Title().unwrap_or_default(),
            p.Artist().unwrap_or_default(),
        )
    });
    let id = session.SourceAppUserModelId().unwrap_or_default();
    Some(Snapshot {
        title,
        artist,
        source: source_label(&id),
        sessions: sessions(manager).len() as u32,
        playing,
        position: position as f64 / 1e7,
        duration: duration as f64 / 1e7,
        taken: Instant::now(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_label_is_short() {
        assert_eq!(source_label("Spotify.exe"), "Spotify");
        assert_eq!(
            source_label("Microsoft.ZuneMusic_8wekyb3d8bbwe!Microsoft.ZuneMusic"),
            "Microsoft.ZuneMusic"
        );
        assert_eq!(source_label(r"C:\Apps\vlc.exe"), "vlc");
    }

    #[test]
    fn progress_runs_only_while_playing() {
        let mut s = Snapshot {
            title: String::new(),
            artist: String::new(),
            source: String::new(),
            sessions: 1,
            playing: false,
            position: 30.0,
            duration: 120.0,
            taken: Instant::now(),
        };
        assert!((s.progress() - 0.25).abs() < 1e-9);
        s.position = 500.0;
        assert_eq!(s.progress(), 1.0);
        s.playing = true;
        assert!(s.progress() >= 1.0 - 1e-9);
    }
}
