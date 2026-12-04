//! The settings window (Program.cs settings pages, SettingsShell.cs): a page list on the left and
//! native controls on the right, so keyboard navigation and screen readers work as in any Windows
//! dialog. A page is rebuilt from `pages::build` after every change, which keeps enabled states,
//! lists and texts current without per-control bookkeeping. Nothing here runs while it is closed.

use crate::bindings::*;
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
    fields: Vec<(&'static str, HWND)>,
    /// Text typed into fields, kept across rebuilds.
    kept: Vec<(&'static str, String)>,
    /// Bumped on every rebuild, so a queued change never reaches a newer control with the same id.
    generation: usize,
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
        let _ = unsafe { PostMessageW(window, WM_REBUILD, 0, 0) };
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
        let classes: [(&Vec<u16>, WNDPROC); 2] =
            [(&main, Some(main_proc)), (&host, Some(host_proc))];
        for (class, proc) in classes {
            let wc = WNDCLASSEXW {
                cbSize: size_of::<WNDCLASSEXW>() as u32,
                lpfnWndProc: proc,
                hInstance: instance(),
                hIcon: icon,
                hCursor: cursor,
                hbrBackground: 6 as HBRUSH, // COLOR_WINDOW + 1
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
        let list = CreateWindowExW(
            0,
            PCWSTR(listbox.as_ptr()),
            PCWSTR(empty.as_ptr()),
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | WS_VSCROLL | 0x1 | 0x100, // LBS_NOTIFY | LBS_NOINTEGRALHEIGHT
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
            fields: Vec::new(),
            kept: Vec::new(),
            generation: 0,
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
    let font = |points: i32, weight: i32| unsafe {
        CreateFontW(
            -(points * dpi / 72),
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
    [font(9, 400), font(12, 600), font(18, 600)]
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
        SendMessageW(list, 0x0184, 0, 0); // LB_RESETCONTENT
        SendMessageW(list, 0x01A0, 0, (34 * dpi / 96) as LPARAM); // LB_SETITEMHEIGHT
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
        let side = 212 * dpi / 96;
        // Inset so the first entry does not sit against the title bar.
        let inset = 12 * dpi / 96;
        let _ = SetWindowPos(
            list,
            core::ptr::null_mut(),
            inset,
            inset,
            side - inset,
            (client.bottom - inset).max(0),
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
        let width = (self.text_width(text) + self.px(28)).max(self.px(88));
        (index, width)
    }

    fn replace(&mut self, rows: Vec<Row>) {
        let focus = unsafe { GetFocus() };
        let focused = self.controls.iter().position(|c| c.window == focus);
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
        self.fields.clear();
        self.generation = self.generation.wrapping_add(1);
        for row in rows {
            let placed = match row {
                Row::Header(text) => Placed {
                    shape: Shape::Header,
                    label: self.label(&text, 2),
                    controls: Vec::new(),
                },
                Row::Section(text) => Placed {
                    shape: Shape::Section,
                    label: self.label(&text, 1),
                    controls: Vec::new(),
                },
                Row::Hint(text) => {
                    let label = self.label(&text, 0);
                    self.hints.push(label);
                    Placed {
                        shape: Shape::Hint,
                        label,
                        controls: Vec::new(),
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
                        }
                        controls.push((self.add(combo, Kind::Combo, Some(act), selected), 0));
                    }
                    Placed {
                        shape: Shape::Choice,
                        label: text,
                        controls,
                    }
                }
                Row::Buttons(buttons) => Placed {
                    shape: Shape::Buttons,
                    label: core::ptr::null_mut(),
                    controls: buttons
                        .into_iter()
                        .map(|(text, act)| self.button(&text, act))
                        .collect(),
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
                    // ES_AUTOHSCROLL, WS_EX_CLIENTEDGE
                    let edit = self.create("EDIT", &kept, WS_TABSTOP | 0x80, 0x200, id);
                    unsafe { SendMessageW(edit, 0x00C5, 64, 0) }; // EM_LIMITTEXT
                    self.fields.push((key, edit));
                    Placed {
                        shape: Shape::Choice,
                        label: text,
                        controls: vec![(self.add(edit, Kind::Edit, None, 0), 0)],
                    }
                }
            };
            self.rows.push(placed);
        }
        self.layout();
        if let Some(control) = focused.and_then(|i| self.controls.get(i)) {
            if unsafe { IsWindowEnabled(control.window) }.as_bool() {
                unsafe { SetFocus(control.window) };
            } else if let Some(first) = self.controls.first() {
                unsafe { SetFocus(first.window) };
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
            let margin = self.px(28);
            let width = (client.right - 2 * margin).max(self.px(200));
            let column = self.px(290).min(width / 2);
            let mut y = self.px(18);
            let mut spots: Vec<(usize, i32, i32)> = Vec::new();
            for row in &self.rows {
                match row.shape {
                    Shape::Header | Shape::Section | Shape::Hint => {
                        let (font, before, after) = match row.shape {
                            Shape::Header => (2, 0, self.px(8)),
                            Shape::Section => (1, self.px(18), self.px(6)),
                            _ => (0, 0, self.px(10)),
                        };
                        y += before;
                        let h = self.text_height(row.label, width, font);
                        self.place(row.label, margin, y - self.scroll, width, h);
                        y += h + after;
                    }
                    Shape::Check => {
                        let Some(&(index, _)) = row.controls.first() else {
                            continue;
                        };
                        let box_width = self.px(24);
                        let window = self.controls[index].window;
                        let h = (self.text_height(window, width - box_width, 0) + self.px(6))
                            .max(self.px(26));
                        self.place(window, margin, y - self.scroll, width, h);
                        spots.push((index, y, h));
                        y += h + self.px(4);
                    }
                    Shape::Choice => {
                        let count = row.controls.len().max(1) as i32;
                        let gap = self.px(8);
                        let each = (column - gap * (count - 1)) / count;
                        let label_width = width - column - self.px(16);
                        let lh = self.text_height(row.label, label_width, 0);
                        let field = self.px(28);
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
                            // A dropdown's height includes its open list.
                            let height = if control.kind == Kind::Combo {
                                self.px(320)
                            } else {
                                field
                            };
                            self.place(
                                control.window,
                                x,
                                y - self.scroll + (h - field) / 2,
                                each,
                                height,
                            );
                            spots.push((index, y, h));
                            x += each + gap;
                        }
                        y += h + self.px(6);
                    }
                    Shape::Buttons => {
                        let mut x = margin;
                        let h = self.px(30);
                        for &(index, w) in &row.controls {
                            if x > margin && x + w > margin + width {
                                x = margin;
                                y += h + self.px(8);
                            }
                            self.place(self.controls[index].window, x, y - self.scroll, w, h);
                            spots.push((index, y, h));
                            x += w + self.px(8);
                        }
                        y += h + self.px(10);
                    }
                    Shape::Item => {
                        let gap = self.px(8);
                        let buttons: i32 = row.controls.iter().map(|&(_, w)| w + gap).sum();
                        let label_width = (width - buttons - self.px(8)).max(self.px(80));
                        let lh = self.text_height(row.label, label_width, 0);
                        let bh = self.px(30);
                        let h = lh.max(bh) + self.px(4);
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
            for (index, top, height) in spots {
                self.controls[index].top = top;
                self.controls[index].height = height;
            }
            self.content = y + self.px(24);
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
            rebuild();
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
    guarded(|| host_message(message, w, l))
        .unwrap_or_else(|| unsafe { DefWindowProcW(window, message, w, l) })
}

fn host_message(message: u32, w: WPARAM, l: LPARAM) -> Option<LRESULT> {
    match message {
        0x0005 => {
            with_ui(Ui::layout); // WM_SIZE
        }
        0x0138 => {
            // WM_CTLCOLORSTATIC: page background for labels and checkboxes, grey for hints.
            let hint = with_ui(|ui| ui.hints.contains(&(l as HWND))).unwrap_or(false);
            let dc = w as HDC;
            unsafe {
                let _ = SetBkMode(dc, 1); // TRANSPARENT
                if hint {
                    let _ = SetTextColor(dc, GetSysColor(17)); // COLOR_GRAYTEXT
                }
                return Some(GetSysColorBrush(5) as LRESULT); // COLOR_WINDOW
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
