//! The settings window: a page list on the left and
//! native controls on the right, so keyboard navigation and screen readers work as in any Windows
//! dialog. A compact sidebar, section dividers, switches and restrained buttons give every page a
//! consistent hierarchy. A page is rebuilt from `pages::build` after every change, which keeps enabled states,
//! lists and texts current without per-control bookkeeping. Nothing here runs while it is closed.

use crate::bindings::*;
use crate::gfx::{self, Align};
use crate::pages;
use crate::win;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};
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
    /// Helper text below the dropdown it explains.
    ChoiceHint(String),
    /// Decorative silhouette; the adjacent Shape control remains the accessible setting.
    TaskbarPreview {
        dock_shape: u32,
    },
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
    /// A native, keyboard-accessible trackbar with a live value readout.
    Slider {
        label: String,
        value: i32,
        min: i32,
        max: i32,
        unit: &'static str,
        enabled: bool,
        preview: Act,
        commit: Act,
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

pub fn slider(
    label: String,
    value: i32,
    range: (i32, i32),
    unit: &'static str,
    enabled: bool,
    preview: Act,
    commit: Act,
) -> Row {
    Row::Slider {
        label,
        value: value.clamp(range.0, range.1),
        min: range.0,
        max: range.1,
        unit,
        enabled,
        preview,
        commit,
    }
}

const WM_ACT: u32 = 0x8000 + 60;
const WM_REBUILD: u32 = 0x8000 + 61;
const ID_LIST: usize = 10;
const ID_SEARCH: usize = 11;
const ID_SEARCH_CUE: usize = 12;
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

// Matte charcoal surfaces and a single blue accent. Values are 0xRRGGBB.
const SIDEBAR: u32 = 0x17181B;
const SIDEBAR_ACTIVE: u32 = 0x35373C;
const SIDEBAR_TEXT: u32 = 0xD5D8DE;
const SIDEBAR_ACCENT: u32 = 0x0A84FF;
const BACKGROUND: u32 = 0x202124;
const CARD: u32 = 0x2C2D31;
const CARD_BORDER: u32 = 0x414349;
const INK: u32 = 0xF5F6F7;
const MUTED: u32 = 0xA9AEB7;
const ACCENT: u32 = 0x0A84FF;
const SWITCH_ON: u32 = 0x30D158;
const CONTROL: u32 = 0x393B40;
const CONTROL_BORDER: u32 = 0x575A61;
const TRACK_OFF: u32 = 0x63666D;
const DISABLED: u32 = 0x92969E;

/// Sidebar width and the logo area above the page list, in logical pixels.
const SIDE: i32 = 216;
const BRAND: i32 = 56;

fn sidebar_width(client_width: i32, dpi: i32) -> i32 {
    (SIDE * dpi / 96).min(client_width.max(0) / 3)
}

/// Keep the entire frame on the selected display. Page content scrolls inside the frame.
fn fit_rect_to_work(rect: win::Rect, work: win::Rect) -> win::Rect {
    if work.width() <= 0 || work.height() <= 0 {
        return rect;
    }
    let width = rect.width().max(1).min(work.width());
    let height = rect.height().max(1).min(work.height());
    let left = rect.left.clamp(work.left, work.right - width);
    let top = rect.top.clamp(work.top, work.bottom - height);
    win::Rect {
        left,
        top,
        right: left + width,
        bottom: top + height,
    }
}

fn min_track_size(dpi: i32, work: Option<win::Rect>) -> (i32, i32) {
    let (width, height) = (740 * dpi / 96, 500 * dpi / 96);
    work.filter(|work| work.width() > 0 && work.height() > 0)
        .map_or((width, height), |work| {
            (width.min(work.width()), height.min(work.height()))
        })
}

/// The DPI message's suggested rectangle can already be on another display.
fn work_for_rect(window: HWND, rect: win::Rect) -> Option<win::Rect> {
    let target = win::screens()
        .into_iter()
        .map(|screen| {
            let overlap = rect.intersect(&screen.bounds);
            (screen.work, overlap.width() * overlap.height())
        })
        .max_by_key(|(_, area)| *area)
        .filter(|(_, area)| *area > 0)
        .map(|(work, _)| work);
    target.or_else(|| win::screen_of(window).map(|screen| screen.work))
}

/// Segoe Fluent Icons glyph for each page, in `pages::names` order.
const GLYPHS: [char; 15] = [
    '\u{E80F}', // Welcome: home
    '\u{E790}', // Appearance: color
    '\u{E713}', // Behavior: settings
    '\u{E895}', // Animations
    '\u{E823}', // Clock and media
    '\u{E71D}', // Apps
    '\u{E8B7}', // App folders
    '\u{E7C4}', // Taskbar items
    '\u{E701}', // Right area
    '\u{E77B}', // Profiles
    '\u{E81E}', // Scenes
    '\u{E7F4}', // Monitors
    '\u{E8A9}', // Workspaces
    '\u{E897}', // Actions
    '\u{E896}', // Updates
];

const NAV_GROUP_BASE: usize = 100;
const NAV_GROUP_TASKBAR: usize = NAV_GROUP_BASE + 1;
const NAV_GROUP_LAYOUTS: usize = NAV_GROUP_BASE + 2;
const NAV_GROUP_SYSTEM: usize = NAV_GROUP_BASE + 3;
const NAV_LAYOUT: [usize; 19] = [
    0,
    NAV_GROUP_BASE,
    1,
    3,
    4,
    NAV_GROUP_TASKBAR,
    2,
    5,
    6,
    7,
    8,
    NAV_GROUP_LAYOUTS,
    9,
    10,
    11,
    12,
    NAV_GROUP_SYSTEM,
    13,
    14,
];

fn nav_name(entry: usize, names: &[String], lang: crate::Language) -> Option<String> {
    match entry {
        NAV_GROUP_BASE => Some(pages::text(lang, "Look and feel", "Aussehen", "Uussehe")),
        NAV_GROUP_TASKBAR => Some(pages::text(lang, "Taskbar", "Taskleiste", "Taskleischte")),
        NAV_GROUP_LAYOUTS => Some(pages::text(lang, "Layouts", "Layouts", "Layouts")),
        NAV_GROUP_SYSTEM => Some(pages::text(lang, "System", "System", "System")),
        page => names.get(page).cloned(),
    }
}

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
    MenuChoice,
    Combo,
    Edit,
    Slider,
}

struct Control {
    window: HWND,
    kind: Kind,
    act: Option<Act>,
    preview: Option<Act>,
    /// The option shown, so a closed dropdown that ends where it started changes nothing.
    index: usize,
    saved: usize,
    applied: usize,
    readout: HWND,
    unit: &'static str,
    last_preview: Option<Instant>,
    /// Short choices use a native keyboard-accessible popup menu and a custom-painted field.
    menu_options: Option<Vec<String>>,
    /// Position in the page content, for scrolling a focused control into view.
    top: i32,
    height: i32,
}

#[derive(Clone, Copy)]
enum Shape {
    Header,
    Section,
    Hint,
    ChoiceHint(usize),
    Preview(u32),
    Check,
    Choice,
    Slider,
    Buttons,
    Item,
}

/// One row's windows: its text (static or checkbox) and its controls with their natural widths.
struct Placed {
    shape: Shape,
    label: HWND,
    controls: Vec<(usize, i32)>,
    /// Belongs to a section, rather than the page title area.
    card: bool,
}

struct Ui {
    window: HWND,
    list: HWND,
    search: HWND,
    search_cue: HWND,
    empty_search: HWND,
    host: HWND,
    page: usize,
    nav_pages: Vec<usize>,
    /// One expanded explanation, scoped to a page and its row position.
    expanded_help: Option<(usize, usize)>,
    search_index: Vec<String>,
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
    /// Section spans as (left, top, width, bottom) in page pixels, scroll not applied.
    cards: Vec<(i32, i32, i32, i32)>,
    /// Hairline dividers between controls in a section.
    dividers: Vec<(i32, i32, i32)>,
    /// Decorative taskbar previews as (left, top, width, height, shape) in page pixels.
    previews: Vec<(i32, i32, i32, i32, u32)>,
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
    let search = with_ui(|ui| {
        ui.page = page;
        ui.scroll = 0;
        ui.search
    });
    if let Some(search) = search {
        set_text(search, "");
        fill_list();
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

fn show_choice_menu(
    button: HWND,
    owner: HWND,
    options: &[String],
    selected: usize,
) -> Option<usize> {
    let menu = unsafe { CreatePopupMenu() };
    if menu.is_null() {
        return None;
    }
    for (index, option) in options.iter().enumerate() {
        let label = win::wide(&option.replace('&', "&&"));
        let flags = if index == selected { 0x8 } else { 0 }; // MF_CHECKED
        if !unsafe { AppendMenuW(menu, flags, index + 1, PCWSTR(label.as_ptr())) }.as_bool() {
            let _ = unsafe { DestroyMenu(menu) };
            return None;
        }
    }
    let mut bounds = RECT::default();
    if !unsafe { GetWindowRect(button, &mut bounds) }.as_bool() {
        let _ = unsafe { DestroyMenu(menu) };
        return None;
    }
    // The Windows menu supplies keyboard navigation, type-ahead, and a checked current value.
    let command = unsafe {
        TrackPopupMenu(
            menu,
            0x100,
            bounds.left,
            bounds.bottom,
            0,
            owner,
            core::ptr::null(),
        )
        .0
    }; // TPM_RETURNCMD
    let _ = unsafe { DestroyMenu(menu) };
    usize::try_from(command)
        .ok()?
        .checked_sub(1)
        .filter(|&index| index < options.len())
}

fn instance() -> HINSTANCE {
    unsafe { GetModuleHandleW(PCWSTR::null()) }
}

fn register() {
    if REGISTERED.replace(true) {
        return;
    }
    let common = INITCOMMONCONTROLSEX {
        dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32,
        dwICC: 0x4, // ICC_BAR_CLASSES registers the native trackbar.
    };
    let _ = unsafe { InitCommonControlsEx(&common) };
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
            } else if !IsWindowVisible(existing).as_bool() {
                // A launcher can hide the first ShowWindow call through STARTUPINFO. Reopening
                // that non-minimized window must show it, not just move focus to it.
                let _ = ShowWindow(existing, 5); // SW_SHOW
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
        // Keep the native caption buttons and menu surfaces in the same dark mode.
        let dark_mode = 1u32;
        let _ = DwmSetWindowAttribute(window, 20, &dark_mode as *const u32 as LPCVOID, 4);
        for (attribute, rgb) in [(35u32, SIDEBAR), (34, SIDEBAR), (36, INK)] {
            let value = colorref(rgb);
            let _ = DwmSetWindowAttribute(window, attribute, &value as *const u32 as LPCVOID, 4);
        }
        let edit_class = win::wide("EDIT");
        let search = CreateWindowExW(
            0,
            PCWSTR(edit_class.as_ptr()),
            PCWSTR(empty.as_ptr()),
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | 0x80, // ES_AUTOHSCROLL
            0,
            0,
            0,
            0,
            window,
            ID_SEARCH as HMENU,
            instance(),
            core::ptr::null_mut(),
        );
        let list = CreateWindowExW(
            0,
            PCWSTR(listbox.as_ptr()),
            PCWSTR(empty.as_ptr()),
            // LBS_NOTIFY | LBS_OWNERDRAWFIXED | LBS_HASSTRINGS | LBS_NOINTEGRALHEIGHT |
            // LBS_WANTKEYBOARDINPUT: drawn in WM_DRAWITEM, with Enter routed to the parent.
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | WS_VSCROLL | 0x1 | 0x10 | 0x40 | 0x100 | 0x400,
            0,
            0,
            0,
            0,
            window,
            ID_LIST as HMENU,
            instance(),
            core::ptr::null_mut(),
        );
        let static_class = win::wide("STATIC");
        let empty_search = CreateWindowExW(
            0,
            PCWSTR(static_class.as_ptr()),
            PCWSTR(empty.as_ptr()),
            WS_CHILD | 0x80, // SS_NOPREFIX; shown only when the search has no matches
            0,
            0,
            0,
            0,
            window,
            core::ptr::null_mut(),
            instance(),
            core::ptr::null_mut(),
        );
        let search_cue = CreateWindowExW(
            0,
            PCWSTR(static_class.as_ptr()),
            PCWSTR(empty.as_ptr()),
            WS_CHILD | 0x80 | 0x100, // SS_NOPREFIX | SS_NOTIFY; native, clickable placeholder
            0,
            0,
            0,
            0,
            window,
            ID_SEARCH_CUE as HMENU,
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
        let _ = SetWindowTheme(list, PCWSTR(dark.as_ptr()), PCWSTR::null());
        let _ = SetWindowTheme(search, PCWSTR(dark.as_ptr()), PCWSTR::null());
        let _ = SetWindowTheme(host, PCWSTR(dark.as_ptr()), PCWSTR::null());
        let page = page.unwrap_or(1);
        let state = Ui {
            window,
            list,
            search,
            search_cue,
            empty_search,
            host,
            page,
            nav_pages: Vec::new(),
            expanded_help: None,
            search_index: Vec::new(),
            scroll: 0,
            content: 0,
            dpi,
            fonts: fonts(dpi),
            rows: Vec::new(),
            controls: Vec::new(),
            hints: Vec::new(),
            outside: Vec::new(),
            cards: Vec::new(),
            dividers: Vec::new(),
            previews: Vec::new(),
            fields: Vec::new(),
            kept: Vec::new(),
            generation: 0,
            shown: usize::MAX,
        };
        UI.with(|ui| *ui.borrow_mut() = Some(state));
        WINDOW.set(window);
        fill_list();
        let scale = |v: i32| v * dpi / 96;
        let current = win::window_rect(window).unwrap_or_default();
        let desired = (scale(920), scale(700));
        let work = win::screen_of(window).map(|screen| screen.work);
        let rect = work.map(|work| {
            fit_rect_to_work(
                win::Rect {
                    left: current.left,
                    top: current.top,
                    right: current.left + desired.0,
                    bottom: current.top + desired.1,
                },
                work,
            )
        });
        let _ = SetWindowPos(
            window,
            core::ptr::null_mut(),
            rect.map_or(0, |rect| rect.left),
            rect.map_or(0, |rect| rect.top),
            rect.map_or(desired.0, |rect| rect.width()),
            rect.map_or(desired.1, |rect| rect.height()),
            if rect.is_some() {
                SWP_MOVE_ONLY
            } else {
                0x0002 | 0x0004 // SWP_NOMOVE | SWP_NOZORDER
            },
        );
        resize_children(window);
        rebuild();
        let _ = ShowWindow(window, 5); // SW_SHOW
        if !IsWindowVisible(window).as_bool() {
            // The first ShowWindow call can inherit SW_HIDE from the process launcher.
            let _ = ShowWindow(window, 5);
        }
        let _ = SetForegroundWindow(window);
        SetFocus(list);
        align_nav_to_selection();
    }
}

fn fonts(dpi: i32) -> [HFONT; 3] {
    let face = win::wide("Segoe UI Variable");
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
    // Body, section title and page title. Semibold headings read clearly without shouting.
    [font(100, 400), font(112, 600), font(190, 600)]
}

fn set_font(window: HWND, font: HFONT) {
    unsafe { SendMessageW(window, 0x0030, font as WPARAM, 0) }; // WM_SETFONT
}

/// Page names and window title in the current language.
fn fill_list() {
    let Some((window, list, search, search_cue, empty_search, page, font, dpi, mut index)) =
        with_ui(|ui| {
            (
                ui.window,
                ui.list,
                ui.search,
                ui.search_cue,
                ui.empty_search,
                ui.page,
                ui.fonts[0],
                ui.dpi,
                ui.search_index.clone(),
            )
        })
    else {
        return;
    };
    let lang = crate::current_language();
    let search_text = text_of(search);
    let query = search_text.trim();
    if !query.is_empty() && index.is_empty() {
        index = (0..pages::count())
            .map(|page| pages::search_text(page, lang))
            .collect();
        with_ui(|ui| ui.search_index.clone_from(&index));
    }
    let nav_pages = if query.is_empty() {
        NAV_LAYOUT.to_vec()
    } else {
        matching_pages(&index, query, pages::count())
    };
    with_ui(|ui| ui.nav_pages.clone_from(&nav_pages));
    set_text(window, &pages::title(lang));
    set_font(list, font);
    set_font(search, font);
    set_font(search_cue, font);
    set_font(empty_search, font);
    set_text(
        empty_search,
        &pages::text(
            lang,
            "No settings found",
            "Keine Einstellungen gefunden",
            "Kei Iistellige gfunde",
        ),
    );
    let cue = pages::text(
        lang,
        "Search settings",
        "Einstellungen suchen",
        "Iistellige sueche",
    );
    set_text(search_cue, &cue);
    unsafe {
        let _ = InvalidateRect(window, core::ptr::null(), true.into()); // the tagline under the logo
        SendMessageW(list, 0x0184, 0, 0); // LB_RESETCONTENT
        // Every page remains reachable by keyboard, even in a short window.
        SendMessageW(list, 0x01A0, 0, (33 * dpi / 96) as LPARAM); // LB_SETITEMHEIGHT
        let names = pages::names(lang);
        for &entry in &nav_pages {
            let Some(name) = nav_name(entry, &names, lang) else {
                continue;
            };
            let name = win::wide(&name);
            SendMessageW(list, 0x0180, 0, name.as_ptr() as LPARAM); // LB_ADDSTRING
        }
        let selected = selected_nav_index(&nav_pages, page);
        SendMessageW(list, 0x0186, selected.unwrap_or(usize::MAX), 0); // LB_SETCURSEL
        let _ = ShowWindow(
            empty_search,
            if !query.is_empty() && nav_pages.is_empty() {
                5
            } else {
                0
            },
        );
    }
    update_search_cue();
    align_nav_to_selection();
}

fn align_nav_to_selection() {
    if let Some((list, entries, page)) = with_ui(|ui| (ui.list, ui.nav_pages.clone(), ui.page)) {
        let top = selected_nav_index(&entries, page)
            .unwrap_or(0)
            .saturating_sub(2);
        unsafe { SendMessageW(list, 0x0197, top, 0) }; // LB_SETTOPINDEX
    }
}

fn update_search_cue() {
    if let Some((search, cue)) = with_ui(|ui| (ui.search, ui.search_cue)) {
        let show = text_of(search).is_empty() && unsafe { GetFocus() != search };
        let _ = unsafe { ShowWindow(cue, if show { 5 } else { 0 }) };
    }
}

fn selected_nav_index(nav_pages: &[usize], page: usize) -> Option<usize> {
    nav_pages.iter().position(|&shown| shown == page)
}

fn matching_pages(index: &[String], query: &str, count: usize) -> Vec<usize> {
    let lowercase = query.to_lowercase();
    let terms: Vec<&str> = lowercase.split_whitespace().collect();
    (0..count)
        .filter(|&page| {
            terms.is_empty()
                || index
                    .get(page)
                    .is_some_and(|text| terms.iter().all(|term| text.contains(term)))
        })
        .collect()
}

/// Rebuilds the page and the page list, after a language change.
pub fn rebuild_all() {
    if let Some(search) = with_ui(|ui| {
        ui.search_index.clear();
        ui.search
    }) {
        set_text(search, "");
    }
    fill_list();
    rebuild();
}

/// Refresh an open window when Windows changes the language used by "System".
pub fn sync_language() {
    let lang = crate::current_language();
    let changed = with_ui(|ui| text_of(ui.window) != pages::title(lang)).unwrap_or(false);
    if changed {
        rebuild_all();
    }
}

fn resize_children(window: HWND) {
    let Some((list, search, search_cue, empty_search, host, dpi)) = with_ui(|ui| {
        (
            ui.list,
            ui.search,
            ui.search_cue,
            ui.empty_search,
            ui.host,
            ui.dpi,
        )
    }) else {
        return;
    };
    let mut client = RECT::default();
    unsafe {
        let _ = GetClientRect(window, &mut client);
        let side = sidebar_width(client.right, dpi);
        let (inset, brand) = (12 * dpi / 96, (BRAND + 52) * dpi / 96);
        let _ = SetWindowPos(
            search,
            core::ptr::null_mut(),
            44 * dpi / 96,
            (BRAND + 13) * dpi / 96,
            (side - 60 * dpi / 96).max(0),
            23 * dpi / 96,
            SWP_MOVE_ONLY,
        );
        let _ = SetWindowPos(
            search_cue,
            core::ptr::null_mut(),
            55 * dpi / 96,
            (BRAND + 13) * dpi / 96,
            (side - 72 * dpi / 96).max(0),
            23 * dpi / 96,
            SWP_MOVE_ONLY,
        );
        let _ = SetWindowPos(
            list,
            core::ptr::null_mut(),
            inset,
            brand,
            side - 2 * inset,
            (client.bottom - brand - inset).max(0),
            SWP_MOVE_ONLY,
        );
        let _ = SetWindowPos(
            empty_search,
            core::ptr::null_mut(),
            inset + 14 * dpi / 96,
            brand + 14 * dpi / 96,
            (side - 2 * inset - 28 * dpi / 96).max(0),
            54 * dpi / 96,
            SWP_MOVE_ONLY,
        );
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
    let Some((page, search)) = with_ui(|ui| {
        ui.search_index.clear();
        (ui.page, ui.search)
    }) else {
        return;
    };
    let rows = pages::build(page, crate::current_language());
    with_ui(|ui| ui.replace(rows));
    if !text_of(search).trim().is_empty() {
        fill_list();
    }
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
            preview: None,
            index,
            saved: index,
            applied: index,
            readout: core::ptr::null_mut(),
            unit: "",
            last_preview: None,
            menu_options: None,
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
            if !control.readout.is_null() {
                let _ = unsafe { DestroyWindow(control.readout) };
            }
            let _ = unsafe { DestroyWindow(control.window) };
        }
        self.hints.clear();
        self.outside.clear();
        self.fields.clear();
        self.generation = self.generation.wrapping_add(1);
        // Titles and the description sit above the compact section rows.
        let mut lead = false;
        let mut previous_choice_label = String::new();
        for (row_index, row) in rows.into_iter().enumerate() {
            if let Row::Choice { label, .. } = &row {
                previous_choice_label.clone_from(label);
            }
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
                Row::TaskbarPreview { dock_shape } => Placed {
                    shape: Shape::Preview(dock_shape),
                    label: core::ptr::null_mut(),
                    controls: Vec::new(),
                    card,
                },
                Row::Hint(text) => {
                    let label = self.label(&text, 0);
                    self.hints.push(label);
                    Placed {
                        shape: Shape::Hint,
                        label,
                        controls: Vec::new(),
                        card,
                    }
                }
                Row::ChoiceHint(text) => {
                    let label = self.label(&text, 0);
                    self.hints.push(label);
                    let lang = crate::current_language();
                    let expanded = self.expanded_help == Some((self.page, row_index));
                    let verb = if expanded {
                        pages::text(
                            lang,
                            "Hide explanation for",
                            "Erklärung ausblenden für",
                            "Erklärig usblände für",
                        )
                    } else {
                        pages::text(
                            lang,
                            "Show explanation for",
                            "Erklärung anzeigen für",
                            "Erklärig aazeige für",
                        )
                    };
                    let accessible = format!("{verb} {previous_choice_label}");
                    let id = FIRST_ID + self.controls.len();
                    let button = self.create("BUTTON", &accessible, WS_TABSTOP | 0x4000, 0, id);
                    let _ = unsafe { SetWindowLongPtrW(button, -21, 2) }; // an accessible icon button
                    let page = self.page;
                    let info = act(move |_, _| {
                        with_ui(|ui| {
                            let key = (page, row_index);
                            ui.expanded_help = (ui.expanded_help != Some(key)).then_some(key);
                        });
                    });
                    let index = self.add(button, Kind::Button, Some(info), 0);
                    Placed {
                        shape: Shape::ChoiceHint(row_index),
                        label,
                        controls: vec![(index, self.px(32))],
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
                        if !options.is_empty() && options.len() <= 14 {
                            let selected_text =
                                options.get(selected).map(String::as_str).unwrap_or("");
                            let button = self.create(
                                "BUTTON",
                                selected_text,
                                WS_TABSTOP | 0x4000 | disabled, // BS_NOTIFY
                                0,
                                id,
                            );
                            // Custom draw may run while Ui::replace holds the UI borrow.
                            let _ = unsafe { SetWindowLongPtrW(button, -21, 1) }; // GWLP_USERDATA
                            let index = self.add(button, Kind::MenuChoice, Some(act), selected);
                            self.controls[index].menu_options = Some(options);
                            controls.push((index, 0));
                        } else {
                            // Long catalogs keep the native searchable dropdown.
                            let combo = self.create(
                                "COMBOBOX",
                                "",
                                WS_TABSTOP | WS_VSCROLL | 0x3 | disabled,
                                0,
                                id,
                            );
                            let theme = win::wide("DarkMode_Explorer");
                            let _ = unsafe {
                                SetWindowTheme(combo, PCWSTR(theme.as_ptr()), PCWSTR::null())
                            };
                            for option in &options {
                                let option = win::wide(option);
                                unsafe {
                                    SendMessageW(combo, 0x0143, 0, option.as_ptr() as LPARAM)
                                }; // CB_ADDSTRING
                            }
                            unsafe {
                                SendMessageW(combo, 0x014E, selected, 0); // CB_SETCURSEL
                                SendMessageW(combo, 0x1701, 14, 0); // CB_SETMINVISIBLE
                                SendMessageW(combo, 0x0153, usize::MAX, self.px(26) as LPARAM);
                            }
                            controls.push((self.add(combo, Kind::Combo, Some(act), selected), 0));
                        }
                    }
                    Placed {
                        shape: Shape::Choice,
                        label: text,
                        controls,
                        card,
                    }
                }
                Row::Slider {
                    label,
                    value,
                    min,
                    max,
                    unit,
                    enabled,
                    preview,
                    commit,
                } => {
                    let text = self.label(&label, 0);
                    let disabled = if enabled { 0 } else { WS_DISABLED };
                    if !enabled {
                        let _ = unsafe { EnableWindow(text, false.into()) };
                    }
                    let id = FIRST_ID + self.controls.len();
                    let track = self.create(
                        "msctls_trackbar32",
                        &label,
                        WS_TABSTOP | 0x10 | disabled, // TBS_NOTICKS
                        0,
                        id,
                    );
                    unsafe {
                        SendMessageW(track, 0x0406, 0, ((max << 16) | min) as LPARAM); // TBM_SETRANGE
                        SendMessageW(track, 0x0405, 1, value as LPARAM); // TBM_SETPOS
                        SendMessageW(track, 0x0415, 0, ((max - min) / 10).max(1) as LPARAM); // TBM_SETPAGESIZE
                    }
                    let theme = win::wide("DarkMode_Explorer");
                    let _ =
                        unsafe { SetWindowTheme(track, PCWSTR(theme.as_ptr()), PCWSTR::null()) };
                    let readout = self.label(&format!("{value}{unit}"), 0);
                    let index = self.add(track, Kind::Slider, Some(commit), value as usize);
                    self.controls[index].preview = Some(preview);
                    self.controls[index].readout = readout;
                    self.controls[index].unit = unit;
                    Placed {
                        shape: Shape::Slider,
                        label: text,
                        controls: vec![(index, 0)],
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
            let outer = self.px(24).min(client.right.max(0) / 10);
            let card_width = (client.right - 2 * outer).max(1);
            let pad = self.px(16).min(card_width / 8);
            let mut y = self.px(14);
            let mut spots: Vec<(usize, i32, i32)> = Vec::new();
            let mut cards = Vec::new();
            let mut dividers = Vec::new();
            let mut previews = Vec::new();
            let mut open: Option<i32> = None;
            let mut choice_help_anchor: Option<(i32, i32, i32)> = None;
            let mut divider_ready = false;
            for row in &self.rows {
                if row.card && open.is_none() {
                    open = Some(y);
                    y += self.px(12);
                } else if !row.card
                    && let Some(top) = open.take()
                {
                    y += self.px(12);
                    cards.push((outer, top, card_width, y));
                    y += self.px(10);
                }
                let (margin, width) = if row.card {
                    (outer + pad, (card_width - 2 * pad).max(1))
                } else {
                    (outer + self.px(3), (card_width - self.px(6)).max(1))
                };
                if !row.card {
                    divider_ready = false;
                } else if matches!(
                    row.shape,
                    Shape::Check | Shape::Choice | Shape::Slider | Shape::Buttons | Shape::Item
                ) {
                    if divider_ready {
                        dividers.push((margin, y + self.px(2), width));
                        y += self.px(10);
                    }
                    divider_ready = true;
                }
                let column = self.px(300).min(width / 2);
                match row.shape {
                    Shape::Preview(dock_shape) => {
                        let h = self.px(64);
                        previews.push((margin, y, width, h, dock_shape));
                        y += h + self.px(10);
                    }
                    Shape::Header | Shape::Section | Shape::Hint => {
                        let (font, before, after) = match row.shape {
                            Shape::Header => (2, 0, self.px(5)),
                            Shape::Section => (1, self.px(14), self.px(7)),
                            _ if row.card => (0, 0, self.px(6)),
                            _ => (0, 0, self.px(8)),
                        };
                        y += before;
                        let (x, text_width) = (margin, width);
                        let h = self.text_height(row.label, text_width, font);
                        self.place(row.label, x, y - self.scroll, text_width, h);
                        y += h + after;
                    }
                    Shape::ChoiceHint(row_index) => {
                        let mut info_button = None;
                        if let Some(&(index, _)) = row.controls.first() {
                            let (top, height, x) = choice_help_anchor.unwrap_or((
                                y,
                                self.px(32),
                                margin + width - self.px(32),
                            ));
                            let button_y = top + (height - self.px(32)).max(0) / 2;
                            self.place(
                                self.controls[index].window,
                                x,
                                button_y - self.scroll,
                                self.px(32),
                                self.px(32),
                            );
                            info_button = Some((index, button_y));
                        }
                        let expanded = self.expanded_help == Some((self.page, row_index));
                        let _ = unsafe { ShowWindow(row.label, if expanded { 5 } else { 0 }) };
                        if expanded {
                            let text_width = (width - self.px(30)).max(1);
                            let h = self.text_height(row.label, text_width, 0);
                            self.place(
                                row.label,
                                margin + self.px(30),
                                y - self.scroll + self.px(3),
                                text_width,
                                h,
                            );
                            y += h + self.px(12);
                        }
                        if let Some((index, button_y)) = info_button {
                            spots.push((index, button_y, (y - button_y).max(self.px(32))));
                        }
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
                        y += h + self.px(2);
                    }
                    Shape::Choice => {
                        let row_top = y;
                        let count = row.controls.len().max(1) as i32;
                        let gap = self.px(8);
                        let label_width = width - column - self.px(44);
                        let lh = self.text_height(row.label, label_width, 0);
                        let field = self.px(32);
                        if width < self.px(520) || lh > self.px(40) {
                            // At narrow widths, put the label above full-width controls.
                            let narrow_label_width = (width - self.px(38)).max(1);
                            let label_height = self
                                .text_height(row.label, narrow_label_width, 0)
                                .max(self.px(32));
                            self.place(
                                row.label,
                                margin,
                                y - self.scroll,
                                narrow_label_width,
                                label_height,
                            );
                            let control_y = y + label_height + self.px(6);
                            let each = (width - gap * (count - 1)) / count;
                            let mut x = margin;
                            for &(index, _) in &row.controls {
                                let control = &self.controls[index];
                                let height = match control.kind {
                                    Kind::Combo => self.px(320),
                                    Kind::MenuChoice => field,
                                    _ => self.px(28),
                                };
                                self.place(
                                    control.window,
                                    x,
                                    control_y - self.scroll,
                                    each,
                                    height,
                                );
                                spots.push((index, y, label_height + self.px(6) + field));
                                x += each + gap;
                            }
                            choice_help_anchor =
                                Some((row_top, label_height, margin + width - self.px(32)));
                            y = control_y + field + self.px(8);
                            continue;
                        }
                        let each = (column - gap * (count - 1)) / count;
                        let h = lh.max(field) + self.px(4);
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
                            let height = match control.kind {
                                Kind::Combo => self.px(320),
                                Kind::MenuChoice => field,
                                _ => self.px(28),
                            };
                            let top = (h - height.min(field)) / 2;
                            self.place(control.window, x, y - self.scroll + top, each, height);
                            spots.push((index, y, h));
                            x += each + gap;
                        }
                        choice_help_anchor = Some((row_top, h, margin + label_width + self.px(4)));
                        y += h + self.px(2);
                    }
                    Shape::Slider => {
                        let Some(&(index, _)) = row.controls.first() else {
                            continue;
                        };
                        let control = &self.controls[index];
                        let value_width = self.px(58);
                        let gap = self.px(6);
                        let track_height = self.px(34);
                        let label_width = width - column - self.px(16);
                        let lh = self.text_height(row.label, label_width, 0);
                        if width < self.px(520) || lh > self.px(40) {
                            let label_height = self.text_height(row.label, width, 0);
                            self.place(row.label, margin, y - self.scroll, width, label_height);
                            let top = y + label_height + self.px(4);
                            self.place(
                                control.window,
                                margin,
                                top - self.scroll,
                                (width - value_width - gap).max(1),
                                track_height,
                            );
                            self.place(
                                control.readout,
                                margin + width - value_width,
                                top - self.scroll + self.px(7),
                                value_width,
                                self.px(22),
                            );
                            spots.push((index, y, label_height + self.px(4) + track_height));
                            y = top + track_height + self.px(6);
                        } else {
                            let h = lh.max(track_height) + self.px(4);
                            self.place(
                                row.label,
                                margin,
                                y - self.scroll + (h - lh) / 2,
                                label_width,
                                lh,
                            );
                            let track_x = margin + width - column;
                            self.place(
                                control.window,
                                track_x,
                                y - self.scroll + (h - track_height) / 2,
                                (column - value_width - gap).max(1),
                                track_height,
                            );
                            self.place(
                                control.readout,
                                margin + width - value_width,
                                y - self.scroll + (h - self.px(22)) / 2,
                                value_width,
                                self.px(22),
                            );
                            spots.push((index, y, h));
                            y += h + self.px(2);
                        }
                    }
                    Shape::Buttons => {
                        let mut x = margin;
                        let h = self.px(34);
                        y += self.px(2);
                        for &(index, w) in &row.controls {
                            let w = w.min(width);
                            if x > margin && x + w > margin + width {
                                x = margin;
                                y += h + self.px(8);
                            }
                            self.place(self.controls[index].window, x, y - self.scroll, w, h);
                            spots.push((index, y, h));
                            x += w + self.px(8);
                        }
                        y += h + self.px(6);
                    }
                    Shape::Item => {
                        let gap = self.px(8);
                        let buttons: i32 = row.controls.iter().map(|&(_, w)| w + gap).sum();
                        if buttons + self.px(120) > width {
                            // Long action labels stay visible instead of colliding with the item.
                            let lh = self.text_height(row.label, width, 0);
                            self.place(row.label, margin, y - self.scroll, width, lh);
                            let bh = self.px(34);
                            let mut x = margin;
                            let mut button_y = y + lh + gap;
                            for &(index, w) in &row.controls {
                                if x > margin && x + w > margin + width {
                                    x = margin;
                                    button_y += bh + gap;
                                }
                                self.place(
                                    self.controls[index].window,
                                    x,
                                    button_y - self.scroll,
                                    w.min(width),
                                    bh,
                                );
                                spots.push((index, button_y, bh));
                                x += w + gap;
                            }
                            y = button_y + bh + self.px(10);
                            continue;
                        }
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
                        y += h + self.px(4);
                    }
                }
            }
            if let Some(top) = open.take() {
                y += self.px(12);
                cards.push((outer, top, card_width, y));
            }
            self.cards = cards;
            self.dividers = dividers;
            self.previews = previews;
            for (index, top, height) in spots {
                self.controls[index].top = top;
                self.controls[index].height = height;
            }
            self.content = y + self.px(20);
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

fn activate_selected_page() -> bool {
    let Some((list, nav_pages, active_page)) =
        with_ui(|ui| (ui.list, ui.nav_pages.clone(), ui.page))
    else {
        return false;
    };
    let item = unsafe { SendMessageW(list, 0x0188, 0, 0) }; // LB_GETCURSEL
    let selected = (item >= 0)
        .then(|| nav_pages.get(item as usize).copied())
        .flatten();
    let Some(page) = selected else {
        return false;
    };
    if page >= NAV_GROUP_BASE {
        if let Some(index) = selected_nav_index(&nav_pages, active_page) {
            unsafe { SendMessageW(list, 0x0186, index, 0) }; // LB_SETCURSEL
        }
        return false;
    }
    with_ui(|ui| {
        ui.page = page;
        ui.scroll = 0;
    });
    rebuild();
    true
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
        0x0133 => {
            // WM_CTLCOLOREDIT: keep the editable field on the search surface.
            let dc = w as HDC;
            unsafe {
                let _ = SetBkMode(dc, 1);
                let _ = SetTextColor(dc, colorref(INK));
            }
            return Some(brush(CONTROL) as LRESULT);
        }
        0x0138 => {
            // WM_CTLCOLORSTATIC: the custom search cue uses a readable muted tone.
            let dc = w as HDC;
            let cue = with_ui(|ui| ui.search_cue == l as HWND).unwrap_or(false);
            unsafe {
                let _ = SetBkMode(dc, 1);
                let _ = SetTextColor(dc, colorref(if cue { MUTED } else { SIDEBAR_TEXT }));
            }
            return Some(brush(if cue { CONTROL } else { SIDEBAR }) as LRESULT);
        }
        0x0024 => {
            // WM_GETMINMAXINFO
            let dpi = unsafe { GetDpiForWindow(window) }.max(96) as i32;
            if let Some(info) = unsafe { (l as *mut MINMAXINFO).as_mut() } {
                let work = win::screen_of(window).map(|screen| screen.work);
                let (width, height) = min_track_size(dpi, work);
                info.ptMinTrackSize.x = width;
                info.ptMinTrackSize.y = height;
            }
            return Some(0);
        }
        0x02E0 => {
            // WM_DPICHANGED: keep the current search while scaling the frame and controls.
            let dpi = (w & 0xFFFF) as i32;
            let old = with_ui(|ui| {
                ui.dpi = dpi;
                std::mem::replace(&mut ui.fonts, fonts(dpi))
            });
            if let Some(r) = unsafe { (l as *const RECT).as_ref() } {
                let suggested = win::Rect::from(*r);
                let fitted = work_for_rect(window, suggested)
                    .map(|work| fit_rect_to_work(suggested, work))
                    .unwrap_or(suggested);
                unsafe {
                    let _ = SetWindowPos(
                        window,
                        core::ptr::null_mut(),
                        fitted.left,
                        fitted.top,
                        fitted.width(),
                        fitted.height(),
                        SWP_MOVE_ONLY,
                    );
                }
            }
            rebuild();
            if with_ui(|ui| text_of(ui.search).trim().is_empty()).unwrap_or(false) {
                fill_list();
            }
            // Only now: the old page used these fonts until it was replaced.
            for font in old.into_iter().flatten() {
                let _ = unsafe { DeleteObject(font as HGDIOBJ) };
            }
            return Some(0);
        }
        0x002E => {
            // WM_VKEYTOITEM: skip noninteractive group headings with the arrow keys.
            if w & 0xFFFF == 0x0D && with_ui(|ui| ui.list == l as HWND).unwrap_or(false) {
                activate_selected_page();
                return Some(-2); // handled without moving the caret
            }
            if matches!(w & 0xFFFF, 0x26 | 0x28)
                && let Some((list, entries)) = with_ui(|ui| (ui.list, ui.nav_pages.clone()))
            {
                let current = unsafe { SendMessageW(list, 0x0188, 0, 0) };
                let step: isize = if w & 0xFFFF == 0x28 { 1 } else { -1 };
                let mut next = current as isize + step;
                while next >= 0 && (next as usize) < entries.len() {
                    if entries[next as usize] < NAV_GROUP_BASE {
                        unsafe { SendMessageW(list, 0x0186, next as usize, 0) };
                        activate_selected_page();
                        break;
                    }
                    next += step;
                }
                return Some(-2);
            }
            return Some(-1); // let the listbox handle navigation keys
        }
        0x0111 => {
            // WM_COMMAND
            let (id, code) = (w & 0xFFFF, (w >> 16) & 0xFFFF);
            if id == ID_SEARCH && code == 0x300 {
                // EN_CHANGE: filter the sidebar; the visible page stays put until one is selected.
                fill_list();
            } else if id == ID_SEARCH && matches!(code, 0x100 | 0x200) {
                update_search_cue();
            } else if id == ID_SEARCH_CUE && code == 0 {
                if let Some(search) = with_ui(|ui| ui.search) {
                    unsafe { SetFocus(search) };
                    update_search_cue();
                }
            } else if id == ID_LIST && code == 1 {
                // LBN_SELCHANGE
                activate_selected_page();
            } else if id == 1 && with_ui(|ui| unsafe { GetFocus() } == ui.list).unwrap_or(false) {
                // IsDialogMessageW may translate Enter on the list to IDOK first.
                activate_selected_page();
            } else if id == 2 {
                // IDCANCEL: Esc clears a search first; a second Esc closes Settings.
                let search = with_ui(|ui| ui.search);
                if let Some(search) = search.filter(|search| !text_of(*search).is_empty()) {
                    set_text(search, "");
                    unsafe { SetFocus(search) };
                } else {
                    let _ = unsafe { DestroyWindow(window) };
                }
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
                // Closing during mouse capture can discard a queued release notification.
                // Persist the last visible value before this window disappears.
                for control in &ui.controls {
                    if control.kind == Kind::Slider
                        && (control.saved != control.index || control.applied != control.index)
                        && let Some(act) = &control.act
                    {
                        act(
                            crate::SHELL.load(std::sync::atomic::Ordering::Acquire),
                            control.index as i64,
                        );
                    }
                }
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
            // WM_CTLCOLOREDIT, WM_CTLCOLORSTATIC: quiet page surface and readable fields.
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
            let surface = if message == 0x0133 {
                CONTROL
            } else if outside {
                BACKGROUND
            } else {
                CARD
            };
            return Some(brush(surface) as LRESULT);
        }
        0x004E => {
            // WM_NOTIFY: keep native trackbar painting and keyboard focus.
            let header = unsafe { (l as *const NMHDR).as_ref() }?;
            if header.code == 0xFFFF_FFF9 {
                with_ui(|ui| {
                    if let Some(index) = ui
                        .controls
                        .iter()
                        .position(|c| c.kind == Kind::Slider && c.window == header.hwndFrom)
                    {
                        ui.ensure_visible(index);
                    }
                });
                return Some(0);
            }
            if header.code == 0xFFFF_FFF4 {
                let button = with_ui(|ui| {
                    ui.controls.iter().any(|c| {
                        c.window == header.hwndFrom
                            && matches!(c.kind, Kind::Check | Kind::Button | Kind::MenuChoice)
                    })
                })
                .unwrap_or(false);
                if button {
                    let draw = unsafe { &*(l as *const NMCUSTOMDRAW) };
                    return Some(draw_control(draw));
                }
            }
        }
        0x0114 => {
            // WM_HSCROLL from the native trackbar. Track continuously but persist once at the
            // end of a thumb drag; discrete keyboard/channel moves commit immediately.
            let code = w & 0xFFFF;
            let event = with_ui(|ui| {
                let index = ui
                    .controls
                    .iter()
                    .position(|c| c.kind == Kind::Slider && c.window == l as HWND)?;
                let control = &mut ui.controls[index];
                let value = unsafe { SendMessageW(control.window, 0x0400, 0, 0) }.max(0) as usize; // TBM_GETPOS
                let changed = control.index != value;
                control.index = value;
                let preview = if code == 5 && changed {
                    let now = Instant::now();
                    if control
                        .last_preview
                        .is_none_or(|last| now.duration_since(last) >= Duration::from_millis(32))
                    {
                        control.last_preview = Some(now);
                        control.applied = value;
                        control.preview.clone()
                    } else {
                        None
                    }
                } else {
                    None
                };
                let commit = if code != 5
                    && code <= 8
                    && (control.saved != value || control.applied != value)
                {
                    Some((
                        ui.window,
                        (FIRST_ID + index) | ((ui.generation & 0xFFFF) << 16),
                    ))
                } else {
                    None
                };
                (changed || preview.is_some() || commit.is_some()).then(|| {
                    (
                        control.readout,
                        format!("{}{}", value, control.unit),
                        preview,
                        commit,
                        value as i64,
                    )
                })
            })
            .flatten();
            if let Some((readout, text, preview, commit, value)) = event {
                set_text(readout, &text);
                if let Some(preview) = preview {
                    preview(
                        crate::SHELL.load(std::sync::atomic::Ordering::Acquire),
                        value,
                    );
                }
                if let Some((window, packed)) = commit {
                    let _ = unsafe { PostMessageW(window, WM_ACT, packed, value as LPARAM) };
                }
            }
            return Some(0);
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
            let menu_choice = (code == 0)
                .then(|| {
                    with_ui(|ui| {
                        let control = ui.controls.get(id.checked_sub(FIRST_ID)?)?;
                        (control.kind == Kind::MenuChoice).then(|| {
                            (
                                ui.window,
                                control.window,
                                control.index,
                                control.menu_options.clone().unwrap_or_default(),
                                ui.generation,
                            )
                        })
                    })
                    .flatten()
                })
                .flatten();
            if let Some((owner, button, selected, options, generation)) = menu_choice {
                if let Some(chosen) = show_choice_menu(button, owner, &options, selected) {
                    let updated = with_ui(|ui| {
                        if ui.generation != generation {
                            return None;
                        }
                        let control = ui.controls.get_mut(id.checked_sub(FIRST_ID)?)?;
                        if control.window != button || control.index == chosen {
                            return None;
                        }
                        control.index = chosen;
                        Some((
                            ui.window,
                            id | (ui.generation & 0xFFFF) << 16,
                            options.get(chosen)?.clone(),
                        ))
                    })
                    .flatten();
                    if let Some((window, packed, label)) = updated {
                        set_text(button, &label);
                        let _ = unsafe { SetFocus(button) };
                        let _ = unsafe { PostMessageW(window, WM_ACT, packed, chosen as LPARAM) };
                    }
                }
                return Some(0);
            }
            let value = with_ui(|ui| {
                let index = id.checked_sub(FIRST_ID)?;
                let control = ui.controls.get(index)?;
                let (window, kind) = (control.window, control.kind);
                let focus = match kind {
                    Kind::Check | Kind::Button | Kind::MenuChoice => code == 6, // BN_SETFOCUS
                    Kind::Combo => code == 3,                                   // CBN_SETFOCUS
                    Kind::Edit => code == 0x100,                                // EN_SETFOCUS
                    Kind::Slider => false,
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
                    Kind::Button
                        if code == 0
                            || (code == 5 && unsafe { GetWindowLongPtrW(window, -21) } == 2) =>
                    {
                        0
                    }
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

/// A small taskbar mark and the search field share the same quiet sidebar surface.
fn paint_brand(window: HWND) {
    let mut paint = PAINTSTRUCT::default();
    let dc = unsafe { BeginPaint(window, &mut paint) };
    let s = scale_of(window);
    let mut client = RECT::default();
    let _ = unsafe { GetClientRect(window, &mut client) };
    let side = sidebar_width(client.right, (s * 96.0) as i32) as f32 / s;
    let area = RECT {
        left: 0,
        top: 0,
        right: (side * s) as i32,
        bottom: client.bottom,
    };
    gfx::paint_dc(dc, area, s, |c| {
        c.fill_rect((0.0, 0.0, side, client.bottom as f32 / s), SIDEBAR);
        c.fill_rect(
            (side - 1.0, 0.0, 1.0, client.bottom as f32 / s),
            CARD_BORDER,
        );
        c.text(
            "winBar",
            (18.0, 14.0, (side - 36.0).max(0.0), 29.0),
            17.0,
            600,
            Align::Left,
            INK,
        );
        c.fill_round(
            (12.0, (BRAND + 6) as f32, (side - 24.0).max(0.0), 36.0),
            9.0,
            CONTROL,
        );
        c.outline_round(
            (12.5, (BRAND + 6) as f32 + 0.5, (side - 25.0).max(0.0), 35.0),
            9.0,
            1.0 / s,
            CONTROL_BORDER,
        );
        c.glyph(
            '\u{E721}',
            (19.0, (BRAND + 8) as f32, 22.0, 30.0),
            14.0,
            MUTED,
        );
    });
    let _ = unsafe { EndPaint(window, &paint) };
}

/// A compact navigation row with one subtle marker for the active page.
fn draw_nav(item: &DRAWITEMSTRUCT) {
    let s = scale_of(item.hwndItem);
    let r = item.rcItem;
    let (w, h) = ((r.right - r.left) as f32 / s, (r.bottom - r.top) as f32 / s);
    let index = item.itemID as usize;
    let (page, active_page) =
        with_ui(|ui| (ui.nav_pages.get(index).copied(), ui.page)).unwrap_or((None, usize::MAX));
    let lang = crate::current_language();
    let name = page.and_then(|entry| nav_name(entry, &pages::names(lang), lang));
    let selected = item.itemState & 0x1 != 0; // ODS_SELECTED
    let active = page == Some(active_page);
    gfx::paint_dc(item.hDC, r, s, |c| {
        c.fill_rect((0.0, 0.0, w, h), SIDEBAR);
        let Some(name) = name else { return };
        if page.is_some_and(|entry| entry >= NAV_GROUP_BASE) {
            c.text_variable_ellipsis(
                &name,
                (7.0, 5.0, w - 14.0, h - 7.0),
                11.0,
                600,
                Align::Left,
                MUTED,
            );
            return;
        }
        let pill = h - 2.0;
        if active {
            c.fill_round((0.0, 1.0, w, pill), 7.0, SIDEBAR_ACTIVE);
            c.fill_round(
                (0.0, (pill - 14.0) / 2.0 + 1.0, 2.0, 14.0),
                1.0,
                SIDEBAR_ACCENT,
            );
        } else if selected {
            // A search result may be keyboard selected before it is opened.
            c.fill_round(
                (0.0, 1.0, w, pill),
                7.0,
                blend(SIDEBAR, SIDEBAR_ACTIVE, 0.55),
            );
        }
        let color = if active || selected {
            INK
        } else {
            SIDEBAR_TEXT
        };
        if let Some(&glyph) = page.and_then(|page| GLYPHS.get(page)) {
            let tint = if active { SIDEBAR_ACCENT } else { MUTED };
            c.glyph(glyph, (3.0, 1.0, 34.0, pill), 15.0, tint);
        }
        let weight = if active { 600 } else { 500 };
        c.text_variable_ellipsis(
            &name,
            (39.0, 1.0, w - 43.0, pill),
            14.0,
            weight,
            Align::Left,
            color,
        );
    });
}

/// A small, schematic preview makes the selected silhouette clear without loading any assets.
fn paint_taskbar_preview(c: &gfx::Canvas, (x, y, w, h): (f32, f32, f32, f32), shape: u32) {
    c.fill_round((x, y, w, h), 10.0, 0x45484F);
    c.outline_round((x + 0.5, y + 0.5, w - 1.0, h - 1.0), 10.0, 1.0, CARD_BORDER);

    let bar_y = y + h - 36.0;
    let (dock_x, dock_w, tray_x, tray_w) = if shape == 1 {
        let dock_w = (w * 0.49).min(300.0);
        let tray_w = (w * 0.22).min(150.0);
        let tray_x = x + w - tray_w - 10.0;
        let dock_x = (x + (w - dock_w) * 0.45).min(tray_x - dock_w - 12.0);
        c.fill_round((dock_x, bar_y, dock_w, 36.0), 17.0, 0x000000);
        c.fill_round((tray_x, bar_y, tray_w, 36.0), 17.0, 0x000000);
        c.fill_rect((dock_x, bar_y + 17.0, dock_w, 19.0), 0x000000);
        c.fill_rect((tray_x, bar_y + 17.0, tray_w, 19.0), 0x000000);
        (dock_x, dock_w, tray_x, tray_w)
    } else {
        let dock_x = x + 10.0;
        let dock_w = w - 20.0;
        c.fill_round((dock_x, bar_y, dock_w, 36.0), 12.0, 0x263244);
        c.fill_rect((dock_x, bar_y + 17.0, dock_w, 19.0), 0x263244);
        (dock_x, dock_w, dock_x + dock_w - 112.0, 112.0)
    };

    let icon = (dock_w / 10.0).clamp(14.0, 20.0);
    let gap = (icon * 0.7).max(8.0);
    let cluster = 5.0 * icon + 4.0 * gap;
    let start_x = dock_x + ((dock_w - cluster) / 2.0).max(8.0);
    let icon_y = bar_y + (36.0 - icon) / 2.0;
    let square = icon * 0.36;
    for (dx, dy) in [
        (0.0, 0.0),
        (square + 2.0, 0.0),
        (0.0, square + 2.0),
        (square + 2.0, square + 2.0),
    ] {
        c.fill_round((start_x + dx, icon_y + dy, square, square), 1.2, 0xEAF5FF);
    }
    for (index, color) in [0x77B5E4, 0xF2C46C, 0x8BC9B5, 0xD6A9B6]
        .into_iter()
        .enumerate()
    {
        let icon_x = start_x + (index as f32 + 1.0) * (icon + gap);
        c.fill_round((icon_x, icon_y, icon, icon), 5.0, color);
        if index == 1 {
            c.fill_round(
                (icon_x + icon / 3.0, bar_y + 32.0, icon / 3.0, 2.0),
                1.0,
                0xEAF5FF,
            );
        }
    }
    let middle = tray_x + tray_w / 2.0;
    c.ellipse((middle - 19.0, bar_y + 18.0), 3.0, 0xEAF5FF);
    c.fill_round((middle - 4.0, bar_y + 14.0, 6.0, 8.0), 2.0, 0xEAF5FF);
    c.fill_round((middle + 12.0, bar_y + 15.0, 16.0, 6.0), 3.0, 0xEAF5FF);
}

/// Section surfaces separate settings without adding shadows or background effects.
fn paint_page(window: HWND) {
    let mut paint = PAINTSTRUCT::default();
    let dc = unsafe { BeginPaint(window, &mut paint) };
    let mut client = RECT::default();
    let _ = unsafe { GetClientRect(window, &mut client) };
    let s = scale_of(window);
    let (cards, dividers, previews, scroll) = with_ui(|ui| {
        (
            ui.cards.clone(),
            ui.dividers.clone(),
            ui.previews.clone(),
            ui.scroll,
        )
    })
    .unwrap_or_default();
    let px = |v: i32| v as f32 / s;
    let (w, h) = (px(client.right), px(client.bottom));
    gfx::paint_dc(dc, client, s, |c| {
        c.fill_rect((0.0, 0.0, w, h), BACKGROUND);
        for (left, top, width, bottom) in cards {
            let (x, y, cw, ch) = (px(left), px(top - scroll), px(width), px(bottom - top));
            if y > h || y + ch < 0.0 {
                continue;
            }
            c.fill_round((x, y, cw, ch), 12.0, CARD);
            c.outline_round(
                (x + 0.5 / s, y + 0.5 / s, cw - 1.0 / s, ch - 1.0 / s),
                12.0,
                1.0 / s,
                CARD_BORDER,
            );
        }
        for (left, top, width) in dividers {
            let y = px(top - scroll);
            if y >= 0.0 && y <= h {
                c.fill_rect(
                    (px(left), y, px(width), 1.0 / s),
                    blend(CARD, CARD_BORDER, 0.65),
                );
            }
        }
        for (left, top, width, height, shape) in previews {
            let (x, y, pw, ph) = (px(left), px(top - scroll), px(width), px(height));
            if y <= h && y + ph >= 0.0 {
                paint_taskbar_preview(c, (x, y, pw, ph), shape);
            }
        }
    });
    let _ = unsafe { EndPaint(window, &paint) };
}

/// Native checkboxes and buttons keep their keyboard and screen-reader behavior; custom drawing
/// gives them the same quiet surfaces as the rest of the window.
fn draw_control(draw: &NMCUSTOMDRAW) -> LRESULT {
    if draw.dwDrawStage != 1 {
        return 0; // not CDDS_PREPAINT: CDRF_DODEFAULT
    }
    let window = draw.hdr.hwndFrom;
    let check = unsafe { GetWindowLongPtrW(window, -16) } & 0xF == 0x3; // GWL_STYLE: BS_AUTOCHECKBOX
    let marker = unsafe { GetWindowLongPtrW(window, -21) }; // GWLP_USERDATA
    let menu_choice = marker == 1;
    let state = draw.uItemState;
    // CDIS_HOT, CDIS_SELECTED (pressed), CDIS_FOCUS with CDIS_SHOWKEYBOARDCUES
    let (hot, pressed) = (state & 0x40 != 0, state & 0x1 != 0);
    let focus = state & 0x10 != 0 && state & 0x200 != 0;
    let enabled = unsafe { IsWindowEnabled(window) }.as_bool();
    let s = scale_of(window);
    let r = draw.rc;
    let (w, h) = ((r.right - r.left) as f32 / s, (r.bottom - r.top) as f32 / s);
    if marker == 2 {
        gfx::paint_dc(draw.hdc, r, s, |c| {
            c.fill_rect((0.0, 0.0, w, h), CARD);
            let tint = if hot { ACCENT } else { MUTED };
            let size = 20.0;
            let x = (w - size) / 2.0;
            let y = (h - size) / 2.0;
            c.outline_round((x, y, size, size), size / 2.0, 1.2, tint);
            c.text_variable_ellipsis(
                "i",
                (x, y - 0.5, size, size + 1.0),
                12.0,
                700,
                Align::Center,
                tint,
            );
            if focus {
                c.outline_round((0.5, 0.5, w - 1.0, h - 1.0), (h - 1.0) / 2.0, 2.0, ACCENT);
            }
        });
        return 4; // CDRF_SKIPDEFAULT; the HWND retains its accessible label
    }
    let mut text_box = r;
    let flags = if check {
        let on = unsafe { SendMessageW(window, 0x00F0, 0, 0) } == 1; // BM_GETCHECK
        let (tw, th) = (42.0, 22.0);
        let (tx, ty) = (w - tw - 2.0, (h - th) / 2.0);
        let fill = match (enabled, on) {
            (true, true) if hot => blend(SWITCH_ON, 0xFFFFFF, 0.08),
            (true, true) => SWITCH_ON,
            (true, false) if hot => blend(TRACK_OFF, ACCENT, 0.1),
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
            c.ellipse((center.0, center.1 + 1.0), knob / 2.0, blend(fill, 0, 0.12));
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
            blend(CONTROL, ACCENT, 0.17)
        } else if hot {
            blend(CONTROL, ACCENT, 0.07)
        } else {
            CONTROL
        };
        let border = if enabled && hot {
            blend(CONTROL_BORDER, ACCENT, 0.33)
        } else {
            CONTROL_BORDER
        };
        gfx::paint_dc(draw.hdc, r, s, |c| {
            c.fill_rect((0.0, 0.0, w, h), CARD);
            let half = 0.5 / s;
            let shape = (half, half, w - 2.0 * half, h - 2.0 * half);
            let radius = if menu_choice { 8.0 } else { 9.0 };
            c.fill_round(shape, radius, surface);
            c.outline_round(shape, radius, 1.0 / s, border);
            if menu_choice {
                c.glyph(
                    '\u{E70D}',
                    ((w - 30.0).max(0.0), 0.0, 24.0, h),
                    12.0,
                    if enabled { MUTED } else { DISABLED },
                );
            }
            if focus {
                c.outline_round((2.5, 2.5, w - 5.0, h - 5.0), radius - 2.0, 2.0, ACCENT);
            }
        });
        if menu_choice {
            text_box.left += (12.0 * s) as i32;
            text_box.right = (text_box.right - (31.0 * s) as i32).max(text_box.left + 1);
            // DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX
            0x4 | 0x20 | 0x8000 | 0x800
        } else {
            // DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX
            0x1 | 0x4 | 0x20 | 0x8000 | 0x800
        }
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

#[cfg(test)]
mod search_tests {
    use super::{fit_rect_to_work, matching_pages, min_track_size, selected_nav_index};
    use crate::win::Rect;

    #[test]
    fn search_filters_by_all_terms_and_keeps_page_order() {
        let index = vec![
            "appearance color opacity".to_string(),
            "apps hidden buttons".to_string(),
            "app folders open on click".to_string(),
        ];
        assert_eq!(matching_pages(&index, "", 3), vec![0, 1, 2]);
        assert_eq!(matching_pages(&index, "FOLDERS app", 3), vec![2]);
        assert_eq!(matching_pages(&index, "app click", 3), vec![2]);
        assert!(matching_pages(&index, "clock", 3).is_empty());
    }

    #[test]
    fn filtering_does_not_preselect_an_unopened_page() {
        assert_eq!(selected_nav_index(&[2, 4, 6], 4), Some(1));
        assert_eq!(selected_nav_index(&[2, 4, 6], 1), None);
        assert_eq!(selected_nav_index(&[], 1), None);
    }

    #[test]
    fn settings_frame_and_minimum_fit_a_short_high_dpi_work_area() {
        let work = Rect {
            left: 1920,
            top: 0,
            right: 3286,
            bottom: 728,
        };
        for dpi in [120, 144, 192] {
            let desired = Rect {
                left: 2000,
                top: 40,
                right: 2000 + 960 * dpi / 96,
                bottom: 40 + 700 * dpi / 96,
            };
            let fitted = fit_rect_to_work(desired, work);
            assert!(fitted.left >= work.left && fitted.right <= work.right);
            assert!(fitted.top >= work.top && fitted.bottom <= work.bottom);
            assert_eq!(fitted.height(), work.height());
            let (min_width, min_height) = min_track_size(dpi, Some(work));
            assert!(min_width <= work.width() && min_height <= work.height());
        }
    }
}
