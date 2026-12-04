//! The settings window (Program.cs settings pages, SettingsShell.cs): a page list on the left and
//! native controls on the right, so keyboard navigation and screen readers work as in any Windows
//! dialog. They are painted in the C# build's look (Ui.cs): a navy sidebar, white section cards,
//! switches for checkboxes and rounded buttons. A page is rebuilt from `pages::build` after every change, which keeps enabled states,
//! lists and texts current without per-control bookkeeping. Nothing here runs while it is closed.

use crate::bindings::*;
use crate::gfx::{self, Align};
use crate::pages;
use crate::win;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use windows_core::PCWSTR;

/// Runs a control's change on the main thread: (winBar's hidden window, value). The value is the
/// checkbox state (0 or 1), the selected option, or 0 for a button.
pub type Act = Rc<dyn Fn(HWND, i64)>;

pub fn act(f: impl Fn(HWND, i64) + 'static) -> Act {
    Rc::new(f)
}

pub enum Row {
    Header(String),
    Section(String),
    Hint(String),
    /// Helper text aligned under the dropdown it explains.
    ChoiceHint(String),
    Check {
        label: String,
        on: bool,
        enabled: bool,
        act: Act,
    },
    /// A label with one or more dropdowns side by side (one for most settings, two for a shortcut).
    Choice {
        label: String,
        lists: Vec<(Vec<String>, usize, Act)>,
        enabled: bool,
    },
    Buttons(Vec<(String, Act)>),
    /// Text with buttons on the right, for list entries such as a scene or a folder.
    Item {
        label: String,
        buttons: Vec<(String, Act)>,
    },
    /// One line of text input, read with `field` when a button acts on it.
    Field {
        key: &'static str,
        label: String,
    },
}

pub fn choice(label: String, options: Vec<String>, index: usize, enabled: bool, act: Act) -> Row {
    Row::Choice {
        label,
        lists: vec![(options, index, act)],
        enabled,
    }
}

const WM_ACT: u32 = 0x8000 + 60;
const WM_REBUILD: u32 = 0x8000 + 61;
const ID_LIST: usize = 10;
const FIRST_ID: usize = 1000;
const MAIN_CLASS: &str = "winBar.Settings";
const HOST_CLASS: &str = "winBar.SettingsPage";

const WS_CHILD: u32 = 0x4000_0000;
const WS_VISIBLE: u32 = 0x1000_0000;
const WS_TABSTOP: u32 = 0x0001_0000;
const WS_DISABLED: u32 = 0x0800_0000;
const WS_VSCROLL: u32 = 0x0020_0000;
const WS_CLIPCHILDREN: u32 = 0x0200_0000;
const SWP_MOVE_ONLY: u32 = 0x0004 | 0x0010; // NOZORDER | NOACTIVATE

// The C# palette (Ui.cs), as 0xRRGGBB.
const SIDEBAR: u32 = 0x0E1628;
const SIDEBAR_ACTIVE: u32 = 0x223358;
const SIDEBAR_TEXT: u32 = 0xA8B6CF;
const SIDEBAR_ACCENT: u32 = 0x76A0FF;
const BACKGROUND: u32 = 0xF3F5FA;
const CARD: u32 = 0xFFFFFF;
const CARD_BORDER: u32 = 0xE2E7F0;
const INK: u32 = 0x162033;
const MUTED: u32 = 0x68748A;
const ACCENT: u32 = 0x3468F0;
const CONTROL: u32 = 0xF1F4F9;
const CONTROL_BORDER: u32 = 0xD6DDE9;
const TRACK_OFF: u32 = 0xCBD3E1;
const DISABLED: u32 = 0xACB5C4;

/// Sidebar width and the logo area above the page list, in logical pixels.
const SIDE: i32 = 248;
const BRAND: i32 = 96;

/// Segoe Fluent Icons glyph for each page, in `pages::names` order.
const GLYPHS: [char; 14] = [
    '\u{E80F}', // Welcome: home
    '\u{E790}', // Appearance: color
    '\u{E713}', // Behavior: settings
    '\u{E895}', // Animations
    '\u{E823}', // Clock and media
    '\u{E71D}', // Apps
    '\u{E7C4}', // Taskbar items
    '\u{E701}', // Right area
    '\u{E77B}', // Profiles
    '\u{E81E}', // Scenes
    '\u{E7F4}', // Monitors
    '\u{E8A9}', // Workspaces
    '\u{E897}', // Actions
    '\u{E896}', // Updates
];

fn blend(from: u32, to: u32, amount: f32) -> u32 {
    let mix = |shift: u32| {
        let (a, b) = (
            ((from >> shift) & 0xFF) as f32,
            ((to >> shift) & 0xFF) as f32,
        );
        ((a + (b - a) * amount).round() as u32) << shift
    };
    mix(16) | mix(8) | mix(0)
}

/// GDI colors are 0x00BBGGRR.
fn colorref(rgb: u32) -> u32 {
    ((rgb & 0xFF) << 16) | (rgb & 0xFF00) | ((rgb >> 16) & 0xFF)
}

/// Solid brushes for the few window colors, made once and kept for the process.
fn brush(rgb: u32) -> HBRUSH {
    thread_local! {
        static BRUSHES: RefCell<Vec<(u32, usize)>> = const { RefCell::new(Vec::new()) };
    }
    BRUSHES.with_borrow_mut(|brushes| {
        if let Some(&(_, made)) = brushes.iter().find(|(c, _)| *c == rgb) {
            return made as HBRUSH;
        }
        let made = unsafe { CreateSolidBrush(colorref(rgb)) };
        brushes.push((rgb, made as usize));
        made
    })
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Check,
    Button,
    Combo,
    Edit,
}

struct Control {
    window: HWND,
    kind: Kind,
    act: Option<Act>,
    /// The option shown, so a closed dropdown that ends where it started changes nothing.
    index: usize,
    /// Position in the page content, for scrolling a focused control into view.
    top: i32,
    height: i32,
}

enum Shape {
    Header,
    Section,
    Hint,
    ChoiceHint,
    Check,
    Choice,
    Buttons,
    Item,
}

/// One row's windows: its text (static or checkbox) and its controls with their natural widths.
struct Placed {
    shape: Shape,
    label: HWND,
    controls: Vec<(usize, i32)>,
    /// Sits on a white section card, not on the page background.
    card: bool,
}

struct Ui {
    window: HWND,
    list: HWND,
    host: HWND,
    page: usize,
    scroll: i32,
    content: i32,
    dpi: i32,
    /// Normal, section and header text.
    fonts: [HFONT; 3],
    rows: Vec<Placed>,
    controls: Vec<Control>,
    hints: Vec<HWND>,
    /// Titles and the page description, which sit on the page background.
    outside: Vec<HWND>,
    /// Section cards as (left, top, width, bottom) in page pixels, scroll not applied.
    cards: Vec<(i32, i32, i32, i32)>,
    fields: Vec<(&'static str, HWND)>,
    /// Text typed into fields, kept across rebuilds.
    kept: Vec<(&'static str, String)>,
    /// Bumped on every rebuild, so a queued change never reaches a newer control with the same id.
    generation: usize,
    /// The page the controls belong to, so focus is kept by position only on the same page.
    shown: usize,
}

thread_local! {
    static UI: RefCell<Option<Ui>> = const { RefCell::new(None) };
    static WINDOW: Cell<HWND> = const { Cell::new(core::ptr::null_mut()) };
    static REGISTERED: Cell<bool> = const { Cell::new(false) };
}

/// Runs `f` with the window state, or not at all when it is closed or already in use further up
/// the stack (Win32 sends some messages synchronously while a layout runs).
fn with_ui<R>(f: impl FnOnce(&mut Ui) -> R) -> Option<R> {
    UI.with(|ui| ui.try_borrow_mut().ok()?.as_mut().map(f))
}

/// The open settings window, for dialog keyboard handling in the message loop.
pub fn window() -> HWND {
    WINDOW.get()
}

/// Rebuilds the open page after a change made elsewhere (tray menu, hotkey, scene).
pub fn sync() {
    let window = WINDOW.get();
    if !window.is_null() {
        // The page as it is now: skipped when it is rebuilt anyway before this arrives (WM_ACT).
        let generation = with_ui(|ui| ui.generation).unwrap_or(usize::MAX);
        let _ = unsafe { PostMessageW(window, WM_REBUILD, generation, 0) };
    }
}

/// The text of a field on the open page.
pub fn field(key: &str) -> String {
    let window = with_ui(|ui| ui.fields.iter().find(|(k, _)| *k == key).map(|f| f.1)).flatten();
    window.map(text_of).unwrap_or_default()
}

pub fn clear_field(key: &str) {
    let window = with_ui(|ui| {
        ui.kept.retain(|(k, _)| *k != key);
        ui.fields.iter().find(|(k, _)| *k == key).map(|f| f.1)
    })
    .flatten();
    if let Some(window) = window {
        set_text(window, "");
    }
}

/// Shows another page of the open window.
pub fn show_page(page: usize) {
    let list = with_ui(|ui| {
        ui.page = page;
        ui.scroll = 0;
        ui.list
    });
    if let Some(list) = list {
        unsafe { SendMessageW(list, 0x0186, page, 0) }; // LB_SETCURSEL
        rebuild();
    }
}

/// Owner for message boxes and file dialogs: the settings window when it is open.
pub fn owner() -> HWND {
    WINDOW.get()
}

fn text_of(window: HWND) -> String {
    let length = unsafe { GetWindowTextLengthW(window) }.max(0) as usize;
    let mut buffer = vec![0u16; length + 1];
    let read = unsafe {
        GetWindowTextW(
            window,
            windows_core::PWSTR(buffer.as_mut_ptr()),
            buffer.len() as i32,
        )
    };
    String::from_utf16_lossy(&buffer[..read.max(0) as usize])
}

fn set_text(window: HWND, text: &str) {
    let text = win::wide(text);
    let _ = unsafe { SetWindowTextW(window, PCWSTR(text.as_ptr())) };
}

fn instance() -> HINSTANCE {
    unsafe { GetModuleHandleW(PCWSTR::null()) }
}

fn register() {
    if REGISTERED.replace(true) {
        return;
    }
    let (main, host) = (win::wide(MAIN_CLASS), win::wide(HOST_CLASS));
    unsafe {
        let cursor = LoadCursorW(core::ptr::null_mut(), PCWSTR(32512 as *const u16)); // IDC_ARROW
        let icon = LoadImageW(
            instance(),
            PCWSTR(std::ptr::without_provenance::<u16>(1)), // the icon from the resource file
            1,
            0,
            0,
            0x40, // LR_DEFAULTSIZE
        ) as HICON;
        // The host paints its own background with the cards in WM_PAINT.
        let classes: [(&Vec<u16>, WNDPROC, HBRUSH); 2] = [
            (&main, Some(main_proc), brush(SIDEBAR)),
            (&host, Some(host_proc), core::ptr::null_mut()),
        ];
        for (class, proc, background) in classes {
            let wc = WNDCLASSEXW {
                cbSize: size_of::<WNDCLASSEXW>() as u32,
                lpfnWndProc: proc,
                hInstance: instance(),
                hIcon: icon,
                hCursor: cursor,
                hbrBackground: background,
                lpszClassName: PCWSTR(class.as_ptr()),
                ..Default::default()
            };
            let _ = RegisterClassExW(&wc);
        }
    }
}

/// Opens the settings window, or brings it forward. `page` picks a page (0 is the welcome tour).
pub fn open(page: Option<usize>) {
    let existing = WINDOW.get();
    if !existing.is_null() {
        if let Some(page) = page {
            show_page(page);
        }
        unsafe {
            if IsIconic(existing).as_bool() {
                let _ = ShowWindow(existing, 9); // SW_RESTORE
            }
            let _ = SetForegroundWindow(existing);
        }
        return;
    }
    register();
    let lang = crate::current_language();
    let (main, host_class) = (win::wide(MAIN_CLASS), win::wide(HOST_CLASS));
    let title = win::wide(&pages::title(lang));
    let empty = win::wide("");
    let listbox = win::wide("LISTBOX");
    let default = 0x8000_0000_u32 as i32; // CW_USEDEFAULT
    unsafe {
        let window = CreateWindowExW(
            0x0001_0000, // WS_EX_CONTROLPARENT
            PCWSTR(main.as_ptr()),
            PCWSTR(title.as_ptr()),
            0x00CF_0000 | WS_CLIPCHILDREN, // WS_OVERLAPPEDWINDOW
            default,
            default,
            default,
            default,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            instance(),
            core::ptr::null_mut(),
        );
        if window.is_null() {
            return;
        }
        let dpi = GetDpiForWindow(window).max(96) as i32;
        // Title bar in the sidebar color, as the C# window (Windows 11; older builds ignore it).
        for (attribute, rgb) in [(35u32, SIDEBAR), (34, SIDEBAR), (36, 0xFFFFFF)] {
            let value = colorref(rgb);
            let _ = DwmSetWindowAttribute(window, attribute, &value as *const u32 as LPCVOID, 4);
        }
        let list = CreateWindowExW(
            0,
            PCWSTR(listbox.as_ptr()),
            PCWSTR(empty.as_ptr()),
            // LBS_NOTIFY | LBS_OWNERDRAWFIXED | LBS_HASSTRINGS | LBS_NOINTEGRALHEIGHT: drawn in
            // WM_DRAWITEM, while screen readers still read the page names.
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | WS_VSCROLL | 0x1 | 0x10 | 0x40 | 0x100,
            0,
            0,
            0,
            0,
            window,
            ID_LIST as HMENU,
            instance(),
            core::ptr::null_mut(),
        );
        let host = CreateWindowExW(
            0x0001_0000, // WS_EX_CONTROLPARENT: Tab moves into the page
            PCWSTR(host_class.as_ptr()),
            PCWSTR(empty.as_ptr()),
            WS_CHILD | WS_VISIBLE | WS_VSCROLL | WS_CLIPCHILDREN,
            0,
            0,
            0,
            0,
            window,
            core::ptr::null_mut(),
            instance(),
            core::ptr::null_mut(),
        );
        let dark = win::wide("DarkMode_Explorer");
        let _ = SetWindowTheme(list, PCWSTR(dark.as_ptr()), PCWSTR::null()); // dark scroll bar
        let page = page.unwrap_or(1);
        let state = Ui {
            window,
            list,
            host,
            page,
            scroll: 0,
            content: 0,
            dpi,
            fonts: fonts(dpi),
            rows: Vec::new(),
            controls: Vec::new(),
            hints: Vec::new(),
            outside: Vec::new(),
            cards: Vec::new(),
            fields: Vec::new(),
            kept: Vec::new(),
            generation: 0,
            shown: usize::MAX,
        };
        UI.with(|ui| *ui.borrow_mut() = Some(state));
        WINDOW.set(window);
        fill_list();
        let scale = |v: i32| v * dpi / 96;
        let _ = SetWindowPos(
            window,
            core::ptr::null_mut(),
            0,
            0,
            scale(960),
            scale(700),
            0x0002 | 0x0004, // SWP_NOMOVE | SWP_NOZORDER
        );
        resize_children(window);
        rebuild();
        let _ = ShowWindow(window, 5); // SW_SHOW
        let _ = SetForegroundWindow(window);
        SetFocus(list);
    }
}

fn fonts(dpi: i32) -> [HFONT; 3] {
    let face = win::wide("Segoe UI");
    let font = |tenths: i32, weight: i32| unsafe {
        CreateFontW(
            -(tenths * dpi / 720),
            0,
            0,
            0,
            weight,
            0,
            0,
            0,
            1, // DEFAULT_CHARSET
            0,
            0,
            5, // CLEARTYPE_QUALITY
            0,
            PCWSTR(face.as_ptr()),
        )
    };
    // Body, section title and page title sizes of the C# window.
    [font(90, 400), font(115, 700), font(200, 700)]
}

fn set_font(window: HWND, font: HFONT) {
    unsafe { SendMessageW(window, 0x0030, font as WPARAM, 0) }; // WM_SETFONT
}

/// Page names and window title in the current language.
fn fill_list() {
    let Some((window, list, page, font, dpi)) =
        with_ui(|ui| (ui.window, ui.list, ui.page, ui.fonts[0], ui.dpi))
    else {
        return;
    };
    let lang = crate::current_language();
    set_text(window, &pages::title(lang));
    set_font(list, font);
    unsafe {
        let _ = InvalidateRect(window, core::ptr::null(), true.into()); // the tagline under the logo
        SendMessageW(list, 0x0184, 0, 0); // LB_RESETCONTENT
        // 38 px instead of the C# 45: winBar now has 14 pages, and they should fit without scrolling.
        SendMessageW(list, 0x01A0, 0, (38 * dpi / 96) as LPARAM); // LB_SETITEMHEIGHT
        for name in pages::names(lang) {
            let name = win::wide(&name);
            SendMessageW(list, 0x0180, 0, name.as_ptr() as LPARAM); // LB_ADDSTRING
        }
        SendMessageW(list, 0x0186, page, 0); // LB_SETCURSEL
    }
}

/// Rebuilds the page and the page list, after a language change.
pub fn rebuild_all() {
    fill_list();
    rebuild();
}

fn resize_children(window: HWND) {
    let Some((list, host, dpi)) = with_ui(|ui| (ui.list, ui.host, ui.dpi)) else {
        return;
    };
    let mut client = RECT::default();
    unsafe {
        let _ = GetClientRect(window, &mut client);
        let side = SIDE * dpi / 96;
        let (inset, brand) = (12 * dpi / 96, BRAND * dpi / 96);
        let _ = SetWindowPos(
            list,
            core::ptr::null_mut(),
            inset,
            brand,
            side - 2 * inset,
            (client.bottom - brand - inset).max(0),
            SWP_MOVE_ONLY,
        );
        // From the top again after a resize, but keep the current page in view.
        let selected = SendMessageW(list, 0x0188, 0, 0); // LB_GETCURSEL
        SendMessageW(list, 0x0197, 0, 0); // LB_SETTOPINDEX
        SendMessageW(list, 0x0186, selected as usize, 0); // LB_SETCURSEL
        let _ = SetWindowPos(
            host,
            core::ptr::null_mut(),
            side,
            0,
            (client.right - side).max(0),
            client.bottom,
            SWP_MOVE_ONLY,
        );
    }
}

/// Builds the current page again from the settings.
fn rebuild() {
    let Some(page) = with_ui(|ui| ui.page) else {
        return;
    };
    let rows = pages::build(page, crate::current_language());
    with_ui(|ui| ui.replace(rows));
}

impl Ui {
    fn px(&self, v: i32) -> i32 {
        v * self.dpi / 96
    }

    fn create(&self, class: &str, text: &str, style: u32, ex: u32, id: usize) -> HWND {
        let (class, text) = (win::wide(class), win::wide(text));
        unsafe {
            CreateWindowExW(
                ex,
                PCWSTR(class.as_ptr()),
                PCWSTR(text.as_ptr()),
                WS_CHILD | WS_VISIBLE | style,
                0,
                0,
                0,
                0,
                self.host,
                id as HMENU,
                instance(),
                core::ptr::null_mut(),
            )
        }
    }

    fn add(&mut self, window: HWND, kind: Kind, act: Option<Act>, index: usize) -> usize {
        set_font(window, self.fonts[0]);
        self.controls.push(Control {
            window,
            kind,
            act,
            index,
            top: 0,
            height: 0,
        });
        self.controls.len() - 1
    }

    fn label(&self, text: &str, font: usize) -> HWND {
        let label = self.create("STATIC", text, 0x80, 0, 0); // SS_NOPREFIX
        set_font(label, self.fonts[font]);
        label
    }

    fn button(&mut self, text: &str, act: Act) -> (usize, i32) {
        let id = FIRST_ID + self.controls.len();
        let window = self.create("BUTTON", text, WS_TABSTOP | 0x4000, 0, id); // BS_NOTIFY
        let index = self.add(window, Kind::Button, Some(act), 0);
        let width = (self.text_width(text) + self.px(32)).max(self.px(88));
        (index, width)
    }

    fn replace(&mut self, rows: Vec<Row>) {
        let focus = unsafe { GetFocus() };
        let focused = self.controls.iter().position(|c| c.window == focus);
        let same_page = std::mem::replace(&mut self.shown, self.page) == self.page;
        for &(key, window) in &self.fields {
            let text = text_of(window);
            self.kept.retain(|(k, _)| *k != key);
            if !text.is_empty() {
                self.kept.push((key, text));
            }
        }
        unsafe { SendMessageW(self.host, 0x000B, 0, 0) }; // WM_SETREDRAW off
        for row in self.rows.drain(..) {
            if !row.label.is_null() {
                let _ = unsafe { DestroyWindow(row.label) };
            }
        }
        for control in self.controls.drain(..) {
            let _ = unsafe { DestroyWindow(control.window) };
        }
        self.hints.clear();
        self.outside.clear();
        self.fields.clear();
        self.generation = self.generation.wrapping_add(1);
        // Titles and the description right under the page title sit on the background; every
        // other run of rows between two titles shares one card, as in the C# window.
        let mut lead = false;
        for row in rows {
            let card = match &row {
                Row::Header(_) => {
                    lead = true;
                    false
                }
                Row::Section(_) => {
                    lead = false;
                    false
                }
                Row::Hint(_) if lead => false,
                _ => {
                    lead = false;
                    true
                }
            };
            let choice_hint = matches!(&row, Row::ChoiceHint(_));
            let placed = match row {
                Row::Header(text) => Placed {
                    shape: Shape::Header,
                    label: self.label(&text, 2),
                    controls: Vec::new(),
                    card,
                },
                Row::Section(text) => Placed {
                    shape: Shape::Section,
                    label: self.label(&text, 1),
                    controls: Vec::new(),
                    card,
                },
                Row::Hint(text) | Row::ChoiceHint(text) => {
                    let label = self.label(&text, 0);
                    self.hints.push(label);
                    Placed {
                        shape: if choice_hint {
                            Shape::ChoiceHint
                        } else {
                            Shape::Hint
                        },
                        label,
                        controls: Vec::new(),
                        card,
                    }
                }
                Row::Check {
                    label,
                    on,
                    enabled,
                    act,
                } => {
                    let id = FIRST_ID + self.controls.len();
                    let disabled = if enabled { 0 } else { WS_DISABLED };
                    // BS_AUTOCHECKBOX | BS_MULTILINE | BS_NOTIFY
                    let window = self.create(
                        "BUTTON",
                        &label,
                        WS_TABSTOP | 0x3 | 0x2000 | 0x4000 | disabled,
                        0,
                        id,
                    );
                    unsafe { SendMessageW(window, 0x00F1, usize::from(on), 0) }; // BM_SETCHECK
                    let index = self.add(window, Kind::Check, Some(act), usize::from(on));
                    Placed {
                        shape: Shape::Check,
                        label: core::ptr::null_mut(),
                        controls: vec![(index, 0)],
                        card,
                    }
                }
                Row::Choice {
                    label,
                    lists,
                    enabled,
                } => {
                    let text = self.label(&label, 0);
                    let disabled = if enabled { 0 } else { WS_DISABLED };
                    if !enabled {
                        let _ = unsafe { EnableWindow(text, false.into()) };
                    }
                    let mut controls = Vec::new();
                    for (options, selected, act) in lists {
                        let id = FIRST_ID + self.controls.len();
                        // CBS_DROPDOWNLIST | WS_VSCROLL
                        let combo = self.create(
                            "COMBOBOX",
                            "",
                            WS_TABSTOP | WS_VSCROLL | 0x3 | disabled,
                            0,
                            id,
                        );
                        for option in &options {
                            let option = win::wide(option);
                            unsafe { SendMessageW(combo, 0x0143, 0, option.as_ptr() as LPARAM) }; // CB_ADDSTRING
                        }
                        unsafe {
                            SendMessageW(combo, 0x014E, selected, 0); // CB_SETCURSEL
                            SendMessageW(combo, 0x1701, 14, 0); // CB_SETMINVISIBLE
                            // CB_SETITEMHEIGHT of the closed field: as tall as the C# fields
                            SendMessageW(combo, 0x0153, usize::MAX, self.px(26) as LPARAM);
                        }
                        controls.push((self.add(combo, Kind::Combo, Some(act), selected), 0));
                    }
                    Placed {
                        shape: Shape::Choice,
                        label: text,
                        controls,
                        card,
                    }
                }
                Row::Buttons(buttons) => Placed {
                    shape: Shape::Buttons,
                    label: core::ptr::null_mut(),
                    controls: buttons
                        .into_iter()
                        .map(|(text, act)| self.button(&text, act))
                        .collect(),
                    card,
                },
                Row::Item { label, buttons } => {
                    let text = self.label(&label, 0);
                    Placed {
                        shape: Shape::Item,
                        label: text,
                        controls: buttons
                            .into_iter()
                            .map(|(text, act)| self.button(&text, act))
                            .collect(),
                        card,
                    }
                }
                Row::Field { key, label } => {
                    let text = self.label(&label, 0);
                    let id = FIRST_ID + self.controls.len();
                    let kept = self
                        .kept
                        .iter()
                        .find(|(k, _)| *k == key)
                        .map(|k| k.1.clone())
                        .unwrap_or_default();
                    // ES_AUTOHSCROLL | WS_BORDER: a flat outline, as the C# fields
                    let edit = self.create("EDIT", &kept, WS_TABSTOP | 0x80 | 0x0080_0000, 0, id);
                    unsafe { SendMessageW(edit, 0x00C5, 64, 0) }; // EM_LIMITTEXT
                    self.fields.push((key, edit));
                    Placed {
                        shape: Shape::Choice,
                        label: text,
                        controls: vec![(self.add(edit, Kind::Edit, None, 0), 0)],
                        card,
                    }
                }
            };
            if !placed.card && !placed.label.is_null() {
                self.outside.push(placed.label);
            }
            self.rows.push(placed);
        }
        self.layout();
        if let Some(i) = focused {
            // Same page: the same control again. Another page (a button that opens one): its first.
            let target = match self.controls.get(i) {
                Some(c) if same_page && unsafe { IsWindowEnabled(c.window) }.as_bool() => Some(i),
                _ => (!self.controls.is_empty()).then_some(0),
            };
            if let Some(t) = target {
                unsafe { SetFocus(self.controls[t].window) };
                self.ensure_visible(t);
            }
        }
        unsafe {
            SendMessageW(self.host, 0x000B, 1, 0); // WM_SETREDRAW on
            // RDW_INVALIDATE | RDW_ERASE | RDW_ALLCHILDREN | RDW_FRAME
            let _ = RedrawWindow(
                self.host,
                core::ptr::null(),
                core::ptr::null_mut(),
                0x1 | 0x4 | 0x80 | 0x400,
            );
        }
    }

    fn measure(&self, f: impl FnOnce(HDC) -> i32, font: usize) -> i32 {
        unsafe {
            let dc = GetDC(self.host);
            let old = SelectObject(dc, self.fonts[font] as HGDIOBJ);
            let result = f(dc);
            let _ = SelectObject(dc, old);
            let _ = ReleaseDC(self.host, dc);
            result
        }
    }

    fn text_width(&self, text: &str) -> i32 {
        let text = win::wide(text);
        self.measure(
            |dc| {
                let mut size = SIZE::default();
                unsafe {
                    let _ = GetTextExtentPoint32W(
                        dc,
                        PCWSTR(text.as_ptr()),
                        (text.len() - 1) as i32,
                        &mut size,
                    );
                }
                size.cx
            },
            0,
        )
    }

    fn text_height(&self, window: HWND, width: i32, font: usize) -> i32 {
        let text = win::wide(&text_of(window));
        self.measure(
            |dc| {
                let mut r = RECT {
                    right: width.max(1),
                    ..Default::default()
                };
                // DT_CALCRECT | DT_WORDBREAK | DT_NOPREFIX
                let _ = unsafe {
                    DrawTextW(dc, PCWSTR(text.as_ptr()), -1, &mut r, 0x400 | 0x10 | 0x800)
                };
                r.bottom
            },
            font,
        )
    }

    fn place(&self, window: HWND, x: i32, y: i32, w: i32, h: i32) {
        let _ = unsafe { SetWindowPos(window, core::ptr::null_mut(), x, y, w, h, SWP_MOVE_ONLY) };
    }

    /// Positions every row for the current width and scroll position.
    fn layout(&mut self) {
        // Twice when the scroll bar appears or goes, since that changes the width.
        for _ in 0..2 {
            let mut client = RECT::default();
            let _ = unsafe { GetClientRect(self.host, &mut client) };
            let (outer, pad) = (self.px(20), self.px(20));
            let card_width = (client.right - 2 * outer).max(self.px(240));
            let mut y = self.px(16);
            let mut spots: Vec<(usize, i32, i32)> = Vec::new();
            let mut cards = Vec::new();
            let mut open: Option<i32> = None;
            for row in &self.rows {
                if row.card && open.is_none() {
                    open = Some(y);
                    y += self.px(14);
                } else if !row.card
                    && let Some(top) = open.take()
                {
                    y += self.px(10);
                    cards.push((outer, top, card_width, y));
                    y += self.px(4);
                }
                let (margin, width) = if row.card {
                    (outer + pad, card_width - 2 * pad)
                } else {
                    (outer + self.px(3), card_width - self.px(6))
                };
                let column = self.px(300).min(width / 2);
                match row.shape {
                    Shape::Header | Shape::Section | Shape::Hint | Shape::ChoiceHint => {
                        let (font, before, after) = match row.shape {
                            Shape::Header => (2, 0, self.px(6)),
                            Shape::Section => (1, self.px(22), self.px(12)),
                            _ if row.card => (0, 0, self.px(8)),
                            _ => (0, 0, self.px(10)),
                        };
                        y += before;
                        let (x, text_width) = if matches!(&row.shape, Shape::ChoiceHint) {
                            (margin + width - column, column)
                        } else {
                            (margin, width)
                        };
                        let h = self.text_height(row.label, text_width, font);
                        self.place(row.label, x, y - self.scroll, text_width, h);
                        y += h + after;
                    }
                    Shape::Check => {
                        let Some(&(index, _)) = row.controls.first() else {
                            continue;
                        };
                        // The switch takes 44 px on the right with 20 px of space before it.
                        let window = self.controls[index].window;
                        let h = (self.text_height(window, width - self.px(64), 0) + self.px(14))
                            .max(self.px(38));
                        self.place(window, margin, y - self.scroll, width, h);
                        spots.push((index, y, h));
                        y += h;
                    }
                    Shape::Choice => {
                        let count = row.controls.len().max(1) as i32;
                        let gap = self.px(8);
                        let each = (column - gap * (count - 1)) / count;
                        let label_width = width - column - self.px(16);
                        let lh = self.text_height(row.label, label_width, 0);
                        let field = self.px(32);
                        let h = lh.max(field) + self.px(10);
                        self.place(
                            row.label,
                            margin,
                            y - self.scroll + (h - lh) / 2,
                            label_width,
                            lh,
                        );
                        let mut x = margin + width - column;
                        for &(index, _) in &row.controls {
                            let control = &self.controls[index];
                            // A dropdown's height includes its open list; its field sizes itself.
                            let (top, height) = if control.kind == Kind::Combo {
                                ((h - field) / 2, self.px(320))
                            } else {
                                ((h - self.px(28)) / 2, self.px(28))
                            };
                            self.place(control.window, x, y - self.scroll + top, each, height);
                            spots.push((index, y, h));
                            x += each + gap;
                        }
                        y += h;
                    }
                    Shape::Buttons => {
                        let mut x = margin;
                        let h = self.px(34);
                        y += self.px(4);
                        for &(index, w) in &row.controls {
                            if x > margin && x + w > margin + width {
                                x = margin;
                                y += h + self.px(8);
                            }
                            self.place(self.controls[index].window, x, y - self.scroll, w, h);
                            spots.push((index, y, h));
                            x += w + self.px(8);
                        }
                        y += h + self.px(8);
                    }
                    Shape::Item => {
                        let gap = self.px(8);
                        let buttons: i32 = row.controls.iter().map(|&(_, w)| w + gap).sum();
                        let label_width = (width - buttons - self.px(8)).max(self.px(80));
                        let lh = self.text_height(row.label, label_width, 0);
                        let bh = self.px(34);
                        let h = lh.max(bh) + self.px(6);
                        self.place(
                            row.label,
                            margin,
                            y - self.scroll + (h - lh) / 2,
                            label_width,
                            lh,
                        );
                        let mut x = margin + width - buttons + gap;
                        for &(index, w) in &row.controls {
                            self.place(
                                self.controls[index].window,
                                x,
                                y - self.scroll + (h - bh) / 2,
                                w,
                                bh,
                            );
                            spots.push((index, y, h));
                            x += w + gap;
                        }
                        y += h;
                    }
                }
            }
            if let Some(top) = open.take() {
                y += self.px(10);
                cards.push((outer, top, card_width, y));
            }
            self.cards = cards;
            for (index, top, height) in spots {
                self.controls[index].top = top;
                self.controls[index].height = height;
            }
            self.content = y + self.px(30);
            let page = client.bottom.max(1);
            self.scroll = self.scroll.clamp(0, (self.content - page).max(0));
            let info = SCROLLINFO {
                cbSize: size_of::<SCROLLINFO>() as u32,
                fMask: 0x1 | 0x2 | 0x4, // SIF_RANGE | SIF_PAGE | SIF_POS
                nMin: 0,
                nMax: self.content - 1,
                nPage: page as u32,
                nPos: self.scroll,
                nTrackPos: 0,
            };
            let _ = unsafe { SetScrollInfo(self.host, 1, &info, true.into()) }; // SB_VERT
            let mut after = RECT::default();
            let _ = unsafe { GetClientRect(self.host, &mut after) };
            if after.right == client.right {
                break;
            }
        }
    }

    fn scroll_to(&mut self, position: i32) {
        if position != self.scroll {
            self.scroll = position;
            self.layout();
            unsafe {
                let _ = RedrawWindow(
                    self.host,
                    core::ptr::null(),
                    core::ptr::null_mut(),
                    0x1 | 0x4 | 0x80,
                );
            }
        }
    }

    fn page_height(&self) -> i32 {
        let mut client = RECT::default();
        let _ = unsafe { GetClientRect(self.host, &mut client) };
        client.bottom
    }

    fn ensure_visible(&mut self, index: usize) {
        let Some(c) = self.controls.get(index) else {
            return;
        };
        let (top, bottom, page, pad) = (c.top, c.top + c.height, self.page_height(), self.px(12));
        if top - pad < self.scroll {
            self.scroll_to((top - pad).max(0));
        } else if bottom + pad > self.scroll + page {
            self.scroll_to(bottom + pad - page);
        }
    }
}

fn guarded(f: impl FnOnce() -> Option<LRESULT>) -> Option<LRESULT> {
    // A bug in a page must not take the taskbar work down with it.
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f))
        .ok()
        .flatten()
}

unsafe extern "system" fn main_proc(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    guarded(|| main_message(window, message, w, l))
        .unwrap_or_else(|| unsafe { DefWindowProcW(window, message, w, l) })
}

fn main_message(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> Option<LRESULT> {
    match message {
        0x0005 => resize_children(window), // WM_SIZE
        0x000F => {
            paint_brand(window); // WM_PAINT
            return Some(0);
        }
        0x002B => {
            // WM_DRAWITEM
            if let Some(item) = unsafe { (l as *const DRAWITEMSTRUCT).as_ref() }
                && item.CtlID as usize == ID_LIST
            {
                draw_nav(item);
                return Some(1);
            }
        }
        0x0134 => return Some(brush(SIDEBAR) as LRESULT), // WM_CTLCOLORLISTBOX: below the entries
        0x0024 => {
            // WM_GETMINMAXINFO
            let dpi = unsafe { GetDpiForWindow(window) }.max(96) as i32;
            if let Some(info) = unsafe { (l as *mut MINMAXINFO).as_mut() } {
                info.ptMinTrackSize.x = 740 * dpi / 96;
                info.ptMinTrackSize.y = 500 * dpi / 96;
            }
            return Some(0);
        }
        0x02E0 => {
            // WM_DPICHANGED: new fonts, the suggested size, then a fresh page.
            let dpi = (w & 0xFFFF) as i32;
            let old = with_ui(|ui| {
                ui.dpi = dpi;
                std::mem::replace(&mut ui.fonts, fonts(dpi))
            });
            if let Some(r) = unsafe { (l as *const RECT).as_ref() } {
                unsafe {
                    let _ = SetWindowPos(
                        window,
                        core::ptr::null_mut(),
                        r.left,
                        r.top,
                        r.right - r.left,
                        r.bottom - r.top,
                        0x0004 | 0x0010,
                    );
                }
            }
            rebuild_all();
            // Only now: the old page used these fonts until it was replaced.
            for font in old.into_iter().flatten() {
                let _ = unsafe { DeleteObject(font as HGDIOBJ) };
            }
            return Some(0);
        }
        0x0111 => {
            // WM_COMMAND
            let (id, code) = (w & 0xFFFF, (w >> 16) & 0xFFFF);
            if id == ID_LIST && code == 1 {
                // LBN_SELCHANGE
                let list = with_ui(|ui| ui.list);
                if let Some(list) = list {
                    let page = unsafe { SendMessageW(list, 0x0188, 0, 0) }; // LB_GETCURSEL
                    if page >= 0 {
                        with_ui(|ui| {
                            ui.page = page as usize;
                            ui.scroll = 0;
                        });
                        rebuild();
                    }
                }
            } else if id == 2 {
                // IDCANCEL: Esc
                let _ = unsafe { DestroyWindow(window) };
            } else if id >= FIRST_ID {
                // Enter on a focused button: the dialog keys report it here, the page acts on it.
                if let Some(host) = with_ui(|ui| ui.host) {
                    unsafe { SendMessageW(host, message, w, l) };
                }
            }
            return Some(0);
        }
        WM_ACT => {
            let id = w & 0xFFFF;
            let generation = w >> 16;
            let act = with_ui(|ui| {
                (ui.generation & 0xFFFF == generation)
                    .then(|| ui.controls.get(id.wrapping_sub(FIRST_ID)))
                    .flatten()
                    .and_then(|c| c.act.clone())
            })
            .flatten();
            if let Some(act) = act {
                act(
                    crate::SHELL.load(std::sync::atomic::Ordering::Acquire),
                    l as i64,
                );
                rebuild();
            }
            return Some(0);
        }
        WM_REBUILD => {
            if w == usize::MAX || with_ui(|ui| ui.generation == w).unwrap_or(false) {
                rebuild();
            }
            return Some(0);
        }
        0x0010 => {
            // WM_CLOSE
            let _ = unsafe { DestroyWindow(window) };
            return Some(0);
        }
        0x0002 => {
            // WM_DESTROY
            WINDOW.set(core::ptr::null_mut());
            let ui = UI.with(|ui| ui.try_borrow_mut().ok().and_then(|mut u| u.take()));
            if let Some(ui) = ui {
                for font in ui.fonts {
                    let _ = unsafe { DeleteObject(font as HGDIOBJ) };
                }
            }
        }
        _ => {}
    }
    None
}

unsafe extern "system" fn host_proc(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    guarded(|| host_message(window, message, w, l))
        .unwrap_or_else(|| unsafe { DefWindowProcW(window, message, w, l) })
}

fn host_message(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> Option<LRESULT> {
    match message {
        0x0005 => {
            with_ui(Ui::layout); // WM_SIZE
        }
        0x0014 => return Some(1), // WM_ERASEBKGND: WM_PAINT covers the whole page
        0x000F => {
            paint_page(window); // WM_PAINT
            return Some(0);
        }
        0x0133 | 0x0138 => {
            // WM_CTLCOLOREDIT, WM_CTLCOLORSTATIC: card or page background, muted hints.
            let control = l as HWND;
            let (hint, outside) =
                with_ui(|ui| (ui.hints.contains(&control), ui.outside.contains(&control)))
                    .unwrap_or((false, false));
            let dc = w as HDC;
            unsafe {
                if message == 0x0138 {
                    let _ = SetBkMode(dc, 1); // TRANSPARENT
                }
                let _ = SetTextColor(dc, colorref(if hint { MUTED } else { INK }));
            }
            return Some(brush(if outside { BACKGROUND } else { CARD }) as LRESULT);
        }
        0x004E => {
            // WM_NOTIFY: NM_CUSTOMDRAW from a checkbox or button
            let header = unsafe { (l as *const NMHDR).as_ref() }?;
            if header.code == 0xFFFF_FFF4 {
                let draw = unsafe { &*(l as *const NMCUSTOMDRAW) };
                return Some(draw_control(draw));
            }
        }
        0x0115 => {
            // WM_VSCROLL
            with_ui(|ui| {
                let (line, page) = (ui.px(40), ui.page_height() * 9 / 10);
                let target = match w & 0xFFFF {
                    0 => ui.scroll - line,
                    1 => ui.scroll + line,
                    2 => ui.scroll - page,
                    3 => ui.scroll + page,
                    4 | 5 => ((w >> 16) & 0xFFFF) as i32,
                    6 => 0,
                    7 => ui.content,
                    _ => ui.scroll,
                };
                let max = (ui.content - ui.page_height()).max(0);
                ui.scroll_to(target.clamp(0, max));
            });
            return Some(0);
        }
        0x020A => {
            // WM_MOUSEWHEEL
            let delta = ((w >> 16) & 0xFFFF) as u16 as i16 as i32;
            with_ui(|ui| {
                let max = (ui.content - ui.page_height()).max(0);
                let target = ui.scroll - delta * ui.px(48) / 120;
                ui.scroll_to(target.clamp(0, max));
            });
            return Some(0);
        }
        0x0111 => {
            // WM_COMMAND from a control on the page.
            let (id, code) = (w & 0xFFFF, (w >> 16) & 0xFFFF);
            let value = with_ui(|ui| {
                let index = id.checked_sub(FIRST_ID)?;
                let control = ui.controls.get(index)?;
                let (window, kind) = (control.window, control.kind);
                let focus = match kind {
                    Kind::Check | Kind::Button => code == 6, // BN_SETFOCUS
                    Kind::Combo => code == 3,                // CBN_SETFOCUS
                    Kind::Edit => code == 0x100,             // EN_SETFOCUS
                };
                if focus {
                    ui.ensure_visible(index);
                    return None;
                }
                let value = match kind {
                    // BN_CLICKED, or BN_DOUBLECLICKED from a quick second click
                    Kind::Check if code == 0 || code == 5 => {
                        (unsafe { SendMessageW(window, 0x00F0, 0, 0) }) as i64 // BM_GETCHECK
                    }
                    Kind::Button if code == 0 => 0,
                    // CBN_SELCHANGE while closed (arrow keys), or CBN_CLOSEUP
                    Kind::Combo
                        if code == 8
                            || (code == 1
                                && unsafe { SendMessageW(window, 0x0157, 0, 0) } == 0) =>
                    {
                        let selected = unsafe { SendMessageW(window, 0x0147, 0, 0) }; // CB_GETCURSEL
                        if selected < 0 || selected as usize == ui.controls[index].index {
                            return None;
                        }
                        ui.controls[index].index = selected as usize;
                        selected as i64
                    }
                    _ => return None,
                };
                Some((ui.window, id | (ui.generation & 0xFFFF) << 16, value))
            })
            .flatten();
            // Runs after this notification returns: a change rebuilds the page, which must not
            // destroy a control while it is still sending.
            if let Some((window, packed, value)) = value {
                let _ = unsafe { PostMessageW(window, WM_ACT, packed, value as LPARAM) };
            }
            return Some(0);
        }
        _ => {}
    }
    None
}

fn scale_of(window: HWND) -> f32 {
    unsafe { GetDpiForWindow(window) }.max(96) as f32 / 96.0
}

/// The logo above the page list (SettingsShell.PaintBrand): a rounded mark holding a tiny frosted
/// taskbar, the name and the tagline.
fn paint_brand(window: HWND) {
    let mut paint = PAINTSTRUCT::default();
    let dc = unsafe { BeginPaint(window, &mut paint) };
    let s = scale_of(window);
    let area = RECT {
        left: 0,
        top: 0,
        right: (SIDE as f32 * s) as i32,
        bottom: (BRAND as f32 * s) as i32,
    };
    let tagline = pages::text(
        crate::current_language(),
        "A quieter taskbar",
        "Mehr Ruhe",
        "Meh Rueh",
    );
    gfx::paint_dc(dc, area, s, |c| {
        c.fill_rect((0.0, 0.0, SIDE as f32, BRAND as f32), SIDEBAR);
        let (x, y, size) = (22.0, 28.0, 40.0);
        // shortcut: one color between the C# gradient's ends (84,132,255 and 139,92,246).
        c.fill_round((x, y, size, size), 11.0, 0x6E70FA);
        let (bx, by) = (x + 7.0, y + size - 15.0);
        c.fill_round((bx, by, size - 14.0, 8.0), 4.0, 0xE6E7FE);
        for i in 0..3 {
            c.ellipse((bx + 7.0 + i as f32 * 6.0, by + 4.0), 2.0, 0x6070FF);
        }
        let name = (x + size + 10.0, y - 6.0, 170.0, 28.0);
        c.text("winBar", name, 20.0, 700, Align::Left, 0xFFFFFF);
        let line = (x + size + 11.0, y + 20.0, 170.0, 18.0);
        c.text(&tagline, line, 12.0, 400, Align::Left, SIDEBAR_TEXT);
    });
    let _ = unsafe { EndPaint(window, &paint) };
}

/// A page list entry (NavButton): icon and name, with a pill and an accent bar when active.
fn draw_nav(item: &DRAWITEMSTRUCT) {
    let s = scale_of(item.hwndItem);
    let r = item.rcItem;
    let (w, h) = ((r.right - r.left) as f32 / s, (r.bottom - r.top) as f32 / s);
    let index = item.itemID as usize;
    let name = pages::names(crate::current_language())
        .into_iter()
        .nth(index);
    let selected = item.itemState & 0x1 != 0; // ODS_SELECTED
    // ODS_FOCUS without ODS_NOFOCUSRECT: a ring only while keyboard cues show.
    let focus = item.itemState & 0x10 != 0 && item.itemState & 0x200 == 0;
    gfx::paint_dc(item.hDC, r, s, |c| {
        c.fill_rect((0.0, 0.0, w, h), SIDEBAR);
        let Some(name) = name else { return };
        let pill = h - 3.0;
        if selected {
            c.fill_round((0.0, 0.0, w, pill), 8.0, SIDEBAR_ACTIVE);
            c.fill_round((0.0, (pill - 16.0) / 2.0, 3.0, 16.0), 1.5, SIDEBAR_ACCENT);
        }
        let color = if selected { 0xFFFFFF } else { SIDEBAR_TEXT };
        if let Some(&glyph) = GLYPHS.get(index) {
            let tint = if selected { SIDEBAR_ACCENT } else { color };
            c.glyph(glyph, (4.0, 0.0, 46.0, pill), 15.0, tint);
        }
        let weight = if selected { 700 } else { 400 };
        c.text(
            &name,
            (54.0, 0.0, w - 58.0, pill),
            12.0,
            weight,
            Align::Left,
            color,
        );
        if focus {
            c.outline_round((1.0, 1.0, w - 2.0, pill - 2.0), 8.0, 1.5, SIDEBAR_ACCENT);
        }
    });
}

/// The page background with a white card behind each section (SettingsShell.PaintCards).
fn paint_page(window: HWND) {
    let mut paint = PAINTSTRUCT::default();
    let dc = unsafe { BeginPaint(window, &mut paint) };
    let mut client = RECT::default();
    let _ = unsafe { GetClientRect(window, &mut client) };
    let s = scale_of(window);
    let (cards, scroll) = with_ui(|ui| (ui.cards.clone(), ui.scroll)).unwrap_or_default();
    let px = |v: i32| v as f32 / s;
    let (w, h) = (px(client.right), px(client.bottom));
    gfx::paint_dc(dc, client, s, |c| {
        c.fill_rect((0.0, 0.0, w, h), BACKGROUND);
        for (left, top, width, bottom) in cards {
            let (x, y, cw, ch) = (px(left), px(top - scroll), px(width), px(bottom - top));
            if y > h || y + ch < 0.0 {
                continue;
            }
            // Two faint offset copies read as a soft shadow, as in the C# window.
            c.fill_round((x, y + 2.0, cw, ch), 10.0, blend(BACKGROUND, INK, 0.03));
            c.fill_round((x, y + 1.0, cw, ch), 10.0, blend(BACKGROUND, INK, 0.05));
            c.fill_round((x, y, cw, ch), 10.0, CARD);
            let half = 0.5 / s;
            c.outline_round(
                (x + half, y + half, cw - 2.0 * half, ch - 2.0 * half),
                10.0,
                1.0 / s,
                CARD_BORDER,
            );
        }
    });
    let _ = unsafe { EndPaint(window, &paint) };
}

/// Custom draw of the page's native checkboxes as switches (ToggleSwitch in Ui.cs) and of its
/// buttons as rounded ones (ModernButton). The controls stay real checkboxes and buttons for the
/// keyboard and screen readers; only their look changes. All of them sit on a card.
fn draw_control(draw: &NMCUSTOMDRAW) -> LRESULT {
    if draw.dwDrawStage != 1 {
        return 0; // not CDDS_PREPAINT: CDRF_DODEFAULT
    }
    let window = draw.hdr.hwndFrom;
    let check = unsafe { GetWindowLongPtrW(window, -16) } & 0xF == 0x3; // GWL_STYLE: BS_AUTOCHECKBOX
    let state = draw.uItemState;
    // CDIS_HOT, CDIS_SELECTED (pressed), CDIS_FOCUS with CDIS_SHOWKEYBOARDCUES
    let (hot, pressed) = (state & 0x40 != 0, state & 0x1 != 0);
    let focus = state & 0x10 != 0 && state & 0x200 != 0;
    let enabled = unsafe { IsWindowEnabled(window) }.as_bool();
    let s = scale_of(window);
    let r = draw.rc;
    let (w, h) = ((r.right - r.left) as f32 / s, (r.bottom - r.top) as f32 / s);
    let mut text_box = r;
    let flags = if check {
        let on = unsafe { SendMessageW(window, 0x00F0, 0, 0) } == 1; // BM_GETCHECK
        let (tw, th) = (44.0, 22.0);
        let (tx, ty) = (w - tw - 2.0, (h - th) / 2.0);
        let fill = match (enabled, on) {
            (true, true) if hot => blend(ACCENT, 0, 0.1),
            (true, true) => ACCENT,
            (true, false) if hot => blend(TRACK_OFF, 0, 0.08),
            (true, false) => TRACK_OFF,
            (false, true) => DISABLED,
            (false, false) => CONTROL,
        };
        gfx::paint_dc(draw.hdc, r, s, |c| {
            c.fill_rect((0.0, 0.0, w, h), CARD);
            c.fill_round((tx, ty, tw, th), th / 2.0, fill);
            let (inset, knob) = (3.0, th - 6.0);
            let x = tx + inset + if on { tw - knob - 2.0 * inset } else { 0.0 };
            let center = (x + knob / 2.0, ty + inset + knob / 2.0);
            c.ellipse((center.0, center.1 + 1.0), knob / 2.0, blend(fill, 0, 0.16));
            c.ellipse(center, knob / 2.0, 0xFFFFFF);
            if focus {
                let ring = (tx - 3.0, ty - 3.0, tw + 6.0, th + 6.0);
                c.outline_round(ring, th / 2.0 + 3.0, 2.0, ACCENT);
            }
        });
        text_box.right = r.left + ((tx - 16.0) * s) as i32;
        0x10 | 0x800 // DT_WORDBREAK | DT_NOPREFIX
    } else {
        let surface = if !enabled {
            blend(CONTROL, CARD, 0.55)
        } else if pressed {
            blend(CONTROL, 0, 0.14)
        } else if hot {
            blend(CONTROL, 0, 0.06)
        } else {
            CONTROL
        };
        let border = if enabled && hot {
            blend(CONTROL_BORDER, ACCENT, 0.4)
        } else {
            CONTROL_BORDER
        };
        gfx::paint_dc(draw.hdc, r, s, |c| {
            c.fill_rect((0.0, 0.0, w, h), CARD);
            let half = 0.5 / s;
            let shape = (half, half, w - 2.0 * half, h - 2.0 * half);
            c.fill_round(shape, 8.0, surface);
            c.outline_round(shape, 8.0, 1.0 / s, border);
            if focus {
                c.outline_round((2.5, 2.5, w - 5.0, h - 5.0), 6.0, 2.0, ACCENT);
            }
        });
        // DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX
        0x1 | 0x4 | 0x20 | 0x8000 | 0x800
    };
    let text = win::wide(&text_of(window));
    unsafe {
        let dc = draw.hdc;
        let font = SendMessageW(window, 0x0031, 0, 0); // WM_GETFONT
        let old = SelectObject(dc, font as HGDIOBJ);
        let _ = SetBkMode(dc, 1); // TRANSPARENT
        let _ = SetTextColor(dc, colorref(if enabled { INK } else { DISABLED }));
        if check {
            // DT_VCENTER works on single lines only: measure, then center the wrapped block.
            let mut size = text_box;
            let _ = DrawTextW(dc, PCWSTR(text.as_ptr()), -1, &mut size, flags | 0x400);
            let height = size.bottom - size.top;
            text_box.top = r.top + (r.bottom - r.top - height) / 2;
            text_box.bottom = text_box.top + height;
        }
        let _ = DrawTextW(dc, PCWSTR(text.as_ptr()), -1, &mut text_box, flags);
        let _ = SelectObject(dc, old);
    }
    4 // CDRF_SKIPDEFAULT
}
