//! winBar (TaskbarTweaker.exe): native Windows taskbar app, settings window and updater.
//!
//! Everything runs on one thread with a plain message loop. There is no permanent timer: work
//! happens on window messages, WinEvents and raw keyboard input; timers run only while a setting
//! needs them (see `engine::Needs`).
#![windows_subsystem = "windows"]

mod alt_shelf;
mod autohide;
#[allow(
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    dead_code,
    clippy::all
)]
mod bindings;
mod capsule;
mod clock;
mod colors;
mod companion;
mod cycle;
mod engine;
mod gfx;
mod hider;
mod holm_package;
mod media;
mod net;
mod pages;
mod settings;
mod stack_icons;
mod stacks;
mod ui;
mod update;
mod win;
mod workspace;
mod zh_cn;

use bindings::*;
use engine::{Engine, Needs};
use std::cell::{Cell, RefCell};
use std::sync::atomic::{AtomicPtr, Ordering};
use windows_core::PCWSTR;

const WM_TRAY: u32 = 0x8000 + 41;
const WM_FOREGROUND: u32 = 0x8000 + 42;
const WM_LOCATION: u32 = 0x8000 + 43;
const WM_EXPLORER_SHOW: u32 = 0x8000 + 44;
const WM_WHEEL_CYCLE: u32 = 0x8000 + 45;
/// Posted to itself after a WBD1 drop, so Explorer's WM_COPYDATA returns at once.
const WM_STACK_DROP: u32 = 0x8000 + 46;
const WM_COPYDATA: u32 = 0x004A;
const WM_INPUT: u32 = 0x00FF;
const WM_DISPLAYCHANGE: u32 = 0x007E;
const WM_SETTINGCHANGE: u32 = 0x001A;
const WM_THEMECHANGED: u32 = 0x031A;
const WM_DWMCOLORIZATIONCOLORCHANGED: u32 = 0x0320;
const WM_TIMER: u32 = 0x0113;

const TIMER_POINTER: usize = 1;
const TIMER_INJECT: usize = 2;
const TIMER_CLARITY: usize = 3;
const TIMER_LEGACY_PINNED: usize = 4;
const TIMER_DEBOUNCE: usize = 5;
const TIMER_DISPLAY: usize = 6;
/// One-shot: the focus session ends.
const TIMER_FOCUS: usize = 7;
/// One-shot after a new top-level window: its title and visibility settle first.
const TIMER_NEW_WINDOW: usize = 8;
/// Overlay pointer poll (clock card, media card, Alt capsule).
const TIMER_HOVER: usize = 9;
/// One-shot at the next minute: styled clock repaint.
const TIMER_CLOCK: usize = 10;
const TIMER_MEDIA: usize = 11;
/// One-shot: the next automatic scene check.
const TIMER_SCENE: usize = 12;
/// Release check every 12 hours while `AutoUpdates` is on.
const TIMER_UPDATE: usize = 13;
/// Low-frequency recovery if Explorer restarts without a TaskbarCreated broadcast reaching us.
const TIMER_EXPLORER: usize = 14;
/// A 16 ms timer only while the elevated Alt search island is moving.
const TIMER_SHELF: usize = 15;

const EVENT_SYSTEM_FOREGROUND: u32 = 0x0003;
const EVENT_SYSTEM_MINIMIZEEND: u32 = 0x0017;
const EVENT_OBJECT_SHOW: u32 = 0x8002;
const EVENT_OBJECT_LOCATIONCHANGE: u32 = 0x800B;
const WINEVENT_SKIPOWNPROCESS: u32 = 0x0002;

static SHELL: AtomicPtr<HWND__> = AtomicPtr::new(core::ptr::null_mut());

#[derive(Default)]
struct Hooks {
    foreground: Option<HWINEVENTHOOK>,
    location: Option<(HWINEVENTHOOK, u32)>,
    explorer: Option<(HWINEVENTHOOK, u32)>,
    /// Location events of Explorer's windows, for the auto-hide extras.
    explorer_moves: Option<(HWINEVENTHOOK, u32)>,
}

thread_local! {
    static ENGINE: RefCell<Option<Engine>> = const { RefCell::new(None) };
    static HOOKS: RefCell<Hooks> = RefCell::new(Hooks::default());
    static APPLIED_NEEDS: Cell<Needs> = Cell::new(Needs::default());
    static LAST_MAXIMIZED: Cell<bool> = const { Cell::new(false) };
    static DISPLAY_RETRIES: Cell<u32> = const { Cell::new(0) };
    /// winBar.Exit, TaskbarCreated, SHELLHOOK, winBar.Folders.
    static MESSAGES: Cell<(u32, u32, u32, u32)> = const { Cell::new((0, 0, 0, 0)) };
    static SHELL_HOOK: Cell<bool> = const { Cell::new(false) };
    /// Key of the hotkey that fired last, until it is released: ignores key repeat.
    static HOTKEY_HELD: Cell<u16> = const { Cell::new(0) };
    static PENDING_WHEEL: RefCell<Option<proto::Wheel>> = const { RefCell::new(None) };
    static PENDING_DROP: RefCell<Option<proto::Drop>> = const { RefCell::new(None) };
}

fn register_message(name: &str) -> u32 {
    let name = win::wide(name);
    unsafe { RegisterWindowMessageW(PCWSTR(name.as_ptr())) }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let has = |flag: &str| args.iter().any(|a| a == flag);
    // A verified update waits in the staging folder: it starts instead of this copy.
    if update::launch_staged(&args) {
        return;
    }
    if has("--exit") {
        exit_running();
        return;
    }
    if has("--folders") {
        // Forward the shelf shortcut to the running winBar instance.
        let running = win::find_window("winBar.Rust");
        if running.is_null() {
            message_box(t(
                saved_language(),
                "Start winBar first, then open the folder shelf again.",
                "Starte zuerst winBar und öffne dann die Ordnerablage erneut.",
                "Start zersch winBar und mach denn d Ordnerablag nomal uf.",
            ));
        } else {
            let _ = unsafe { PostMessageW(running, register_message("winBar.Folders"), 0, 0) };
        }
        return;
    }
    if args.first().is_some_and(|a| a == "--workspace") {
        // A taskbar shortcut made by the workspace dialog: restore in this process, at most 15 s.
        if let [_, id] = args.as_slice() {
            let key = settings::guid_key(id);
            let store = settings::Store::load(&settings::Store::default_path());
            let found = store
                .settings
                .workspaces
                .iter()
                .find(|w| key.len() == 32 && settings::guid_key(&w.id) == key);
            if let Some(found) = found {
                let _ = unsafe { CoInitializeEx(core::ptr::null_mut(), 2) };
                let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
                let timeout = stop.clone();
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_secs(15));
                    timeout.store(true, std::sync::atomic::Ordering::Relaxed);
                });
                workspace::restore(found, &stop);
            }
        }
        return;
    }
    // `--tray` (autostart, an update taking over in the background) starts hidden in the tray.
    // `--updated` comes from an update started while the settings window was open: wait for the
    // old instance like `--tray`, then show the window again, as the C# build does.
    let quiet = has("--tray") || has("--updated");
    if !single_instance(quiet) {
        if !quiet {
            message_box(t(
                saved_language(),
                "winBar is already running. Stop it first with: TaskbarTweaker.exe --exit",
                "winBar läuft bereits. Beende es zuerst mit: TaskbarTweaker.exe --exit",
                "winBar lauft scho. Beend es zersch mit: TaskbarTweaker.exe --exit",
            ));
        }
        return;
    }
    let _ = unsafe { CoInitializeEx(core::ptr::null_mut(), 2) }; // COINIT_APARTMENTTHREADED, for WIC and IDesktopWallpaper
    run(!has("--tray"));
}

fn message_box(text: &str) {
    let (text, title) = (win::wide(text), win::wide("winBar"));
    unsafe {
        MessageBoxW(
            core::ptr::null_mut(),
            PCWSTR(text.as_ptr()),
            PCWSTR(title.as_ptr()),
            0x40,
        )
    }; // MB_ICONINFORMATION
}

/// Other TaskbarTweaker.exe processes (C# or Rust build), excluding this one.
fn other_instances() -> Vec<u32> {
    let mut pids = Vec::new();
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(0x2, 0); // TH32CS_SNAPPROCESS
        if snapshot as isize == -1 {
            return pids;
        }
        let mut entry = PROCESSENTRY32W {
            dwSize: size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        let me = GetCurrentProcessId();
        let mut ok = Process32FirstW(snapshot, &mut entry).as_bool();
        while ok {
            if entry.th32ProcessID != me
                && win::from_wide(&entry.szExeFile).eq_ignore_ascii_case("TaskbarTweaker.exe")
            {
                pids.push(entry.th32ProcessID);
            }
            ok = Process32NextW(snapshot, &mut entry).as_bool();
        }
        let _ = CloseHandle(snapshot);
    }
    pids
}

/// Waits up to `ms` for a process to end. True when it ended (or cannot be opened).
fn wait_for_exit(pid: u32, ms: u32) -> bool {
    unsafe {
        let process = OpenProcess(0x0010_0000, false.into(), pid); // SYNCHRONIZE
        if process.is_null() {
            return true;
        }
        let ended = WaitForSingleObject(process, ms) == 0;
        let _ = CloseHandle(process);
        ended
    }
}

/// Lets scripts and agents stop the tray instance cleanly (taskbar restored), as the C# build does.
fn exit_running() {
    let others = other_instances();
    let _ = unsafe { PostMessageW(win::HWND_BROADCAST, register_message("winBar.Exit"), 0, 0) };
    for pid in others {
        wait_for_exit(pid, 5000);
    }
}

/// One instance at a time, whichever build: two would fight over the taskbar.
/// `quiet` starts (autostart, an update taking over) wait up to 10 s for an instance that is exiting.
fn single_instance(quiet: bool) -> bool {
    let name = win::wide("Local\\winBar.TaskbarTweaker.Rust");
    let mut tries = if quiet { 40 } else { 1 };
    loop {
        let mutex =
            unsafe { CreateMutexW(core::ptr::null_mut(), true.into(), PCWSTR(name.as_ptr())) };
        if !mutex.is_null() && unsafe { GetLastError() } != 183 {
            break; // the handle lives until the process ends
        }
        // ERROR_ALREADY_EXISTS: our own handle would keep the mutex alive, so close it first.
        if !mutex.is_null() {
            let _ = unsafe { CloseHandle(mutex) };
        }
        tries -= 1;
        if tries == 0 {
            return false;
        }
        std::thread::sleep(std::time::Duration::from_millis(250));
    }
    // Another Rust instance that lost the mutex is exiting right now; a C# instance stays. A quiet
    // start waits longer: the C# build hands over to a staged update with `--tray` and then still
    // needs a moment to restore the taskbar and shut down .NET.
    let budget = if quiet { 10_000u128 } else { 1000 };
    let start = std::time::Instant::now();
    other_instances().into_iter().all(|pid| {
        let left = budget.saturating_sub(start.elapsed().as_millis());
        wait_for_exit(pid, left as u32)
    })
}

fn run(open_settings: bool) {
    let instance = unsafe { GetModuleHandleW(PCWSTR::null()) };
    let class = win::wide("winBar.Rust");
    let wc = WNDCLASSEXW {
        cbSize: size_of::<WNDCLASSEXW>() as u32,
        lpfnWndProc: Some(window_proc),
        hInstance: instance,
        lpszClassName: PCWSTR(class.as_ptr()),
        ..Default::default()
    };
    unsafe { RegisterClassExW(&wc) };
    MESSAGES.set((
        register_message("winBar.Exit"),
        register_message("TaskbarCreated"),
        register_message("SHELLHOOK"),
        register_message("winBar.Folders"),
    ));
    // A hidden top-level window: message-only windows miss broadcasts (exit, TaskbarCreated, setting changes).
    let shell = unsafe {
        CreateWindowExW(
            0x80, // WS_EX_TOOLWINDOW
            PCWSTR(class.as_ptr()),
            PCWSTR(class.as_ptr()),
            0,
            0,
            0,
            0,
            0,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            instance,
            core::ptr::null_mut(),
        )
    };
    if shell.is_null() {
        return;
    }
    SHELL.store(shell, Ordering::Release);
    gfx::SHELL.store(shell, Ordering::Release);
    let mut engine = Engine::new(settings::Store::load(&settings::Store::default_path()));
    engine.sync_windows_theme(true);
    ENGINE.with_borrow_mut(|e| *e = Some(engine));
    // Hotkeys are observed, not registered: RegisterHotKey would swallow AltGr combinations.
    // Keyboard raw input stays on for them; it costs one message per key.
    let device = RAWINPUTDEVICE {
        usUsagePage: 1,
        usUsage: 6,     // keyboard
        dwFlags: 0x100, // RIDEV_INPUTSINK
        hwndTarget: shell,
    };
    let _ = unsafe { RegisterRawInputDevices(&device, 1, size_of::<RAWINPUTDEVICE>() as u32) };
    tray(shell, 0x0000_0000); // NIM_ADD
    refresh(shell, false);
    check_scenes(shell);
    // Like the C# build: a normal start shows the settings, the first one the welcome tour.
    let welcome_seen = ENGINE.with_borrow(|e| {
        e.as_ref()
            .and_then(|e| e.store.value("WelcomeSeen"))
            .and_then(serde_json::Value::as_bool)
            .unwrap_or(false)
    });
    // Like the C# build: the first check right after start, then every 12 hours.
    unsafe { SetTimer(shell, TIMER_UPDATE, 12 * 60 * 60 * 1000, None) };
    if auto_updates() {
        update::check(false, current_language());
    }
    if !welcome_seen {
        // Shown once: a later autostart stays quiet even if the tour was closed early.
        ENGINE.with_borrow_mut(|e| {
            e.as_mut().map(|e| {
                e.store.set("WelcomeSeen", true.into());
                e.store.save()
            })
        });
        ui::open(Some(0));
    } else if open_settings {
        ui::open(None);
    }
    let mut message = MSG::default();
    while unsafe { GetMessageW(&mut message, core::ptr::null_mut(), 0, 0) }.as_bool() {
        // Tab, arrow keys and Esc in the settings window, as in a dialog.
        let settings = ui::window();
        if !settings.is_null() && unsafe { IsDialogMessageW(settings, &mut message) }.as_bool() {
            continue;
        }
        unsafe {
            let _ = TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
}

/// Automatic scenes and the workspace restored when a monitor connects.
fn check_scenes(shell: HWND) {
    let result = ENGINE.with_borrow_mut(|e| e.as_mut().map(Engine::evaluate_scenes));
    let Some((changed, next)) = result else {
        return;
    };
    match next {
        Some(delay) => unsafe {
            SetTimer(shell, TIMER_SCENE, delay, None);
        },
        None => {
            let _ = unsafe { KillTimer(shell, TIMER_SCENE) };
        }
    }
    if changed {
        win::notify_tray_settings();
        refresh(shell, true);
    }
}

/// Runs a refresh and adapts timers, hooks and raw input to what the settings now need.
fn refresh(shell: HWND, clarity: bool) {
    let needs = ENGINE.with_borrow_mut(|engine| {
        let engine = engine.as_mut()?;
        engine.refresh(shell, clarity);
        Some(engine.needs)
    });
    if let Some(needs) = needs {
        apply_needs(shell, needs);
    }
}

fn apply_needs(shell: HWND, needs: Needs) {
    let old = APPLIED_NEEDS.replace(needs);
    let timer = |on: bool, was: bool, id: usize, ms: u32| unsafe {
        if on && !was {
            SetTimer(shell, id, ms, None);
        } else if !on && was {
            let _ = KillTimer(shell, id);
        }
    };
    timer(
        needs.pointer || needs.fullscreen,
        old.pointer || old.fullscreen,
        TIMER_POINTER,
        100,
    );
    timer(needs.inject, old.inject, TIMER_INJECT, 1000);
    timer(
        needs.explorer_watch,
        old.explorer_watch,
        TIMER_EXPLORER,
        5000,
    );
    timer(needs.clarity, old.clarity, TIMER_CLARITY, 2000);
    timer(
        needs.legacy_pinned,
        old.legacy_pinned,
        TIMER_LEGACY_PINNED,
        5000,
    );
    timer(needs.hover_poll, old.hover_poll, TIMER_HOVER, 150);
    timer(needs.shelf_motion, old.shelf_motion, TIMER_SHELF, 16);
    timer(needs.media_tick, old.media_tick, TIMER_MEDIA, 1000);
    if needs.clock_tick && !old.clock_tick {
        unsafe { SetTimer(shell, TIMER_CLOCK, clock::ms_to_next_minute(), None) };
    } else if !needs.clock_tick && old.clock_tick {
        let _ = unsafe { KillTimer(shell, TIMER_CLOCK) };
    }
    if needs.new_windows != SHELL_HOOK.get() {
        let _ = unsafe {
            if needs.new_windows {
                RegisterShellHookWindow(shell)
            } else {
                DeregisterShellHookWindow(shell)
            }
        };
        SHELL_HOOK.set(needs.new_windows);
    }
    HOOKS.with_borrow_mut(|hooks| {
        if needs.foreground && hooks.foreground.is_none() {
            let hook = unsafe {
                SetWinEventHook(
                    EVENT_SYSTEM_FOREGROUND,
                    EVENT_SYSTEM_MINIMIZEEND,
                    core::ptr::null_mut(),
                    Some(on_win_event),
                    0,
                    0,
                    WINEVENT_SKIPOWNPROCESS,
                )
            };
            hooks.foreground = (!hook.is_null()).then_some(hook);
        } else if !needs.foreground
            && let Some(hook) = hooks.foreground.take()
        {
            let _ = unsafe { UnhookWinEvent(hook) };
        }
        retarget_location_hook(hooks, needs.foreground_location);
        // Explorer shows new taskbars after display changes, and re-shows hidden ones.
        let explorer = win::window_process(win::find_window("Shell_TrayWnd"));
        if hooks.explorer.is_some_and(|(_, pid)| pid != explorer)
            && let Some((hook, _)) = hooks.explorer.take()
        {
            let _ = unsafe { UnhookWinEvent(hook) };
        }
        if hooks.explorer.is_none() && explorer != 0 {
            let hook = unsafe {
                SetWinEventHook(
                    EVENT_OBJECT_SHOW,
                    EVENT_OBJECT_SHOW,
                    core::ptr::null_mut(),
                    Some(on_win_event),
                    explorer,
                    0,
                    0,
                )
            };
            hooks.explorer = (!hook.is_null()).then_some((hook, explorer));
        }
        let wanted = if needs.taskbar_moves { explorer } else { 0 };
        if hooks.explorer_moves.is_some_and(|(_, pid)| pid != wanted)
            && let Some((hook, _)) = hooks.explorer_moves.take()
        {
            let _ = unsafe { UnhookWinEvent(hook) };
        }
        if hooks.explorer_moves.is_none() && wanted != 0 {
            let hook = unsafe {
                SetWinEventHook(
                    EVENT_OBJECT_LOCATIONCHANGE,
                    EVENT_OBJECT_LOCATIONCHANGE,
                    core::ptr::null_mut(),
                    Some(on_win_event),
                    wanted,
                    0,
                    0,
                )
            };
            hooks.explorer_moves = (!hook.is_null()).then_some((hook, wanted));
        }
    });
}

/// Location events only for the foreground window's thread: a global hook would fire for every
/// window and cursor move.
fn retarget_location_hook(hooks: &mut Hooks, wanted: bool) {
    let foreground = unsafe { GetForegroundWindow() };
    let mut pid = 0;
    let thread = if wanted && !foreground.is_null() {
        unsafe { GetWindowThreadProcessId(foreground, &mut pid) }
    } else {
        0
    };
    if hooks.location.is_some_and(|(_, t)| t == thread) {
        return;
    }
    if let Some((hook, _)) = hooks.location.take() {
        let _ = unsafe { UnhookWinEvent(hook) };
    }
    if thread != 0 {
        let hook = unsafe {
            SetWinEventHook(
                EVENT_OBJECT_LOCATIONCHANGE,
                EVENT_OBJECT_LOCATIONCHANGE,
                core::ptr::null_mut(),
                Some(on_win_event),
                pid,
                thread,
                WINEVENT_SKIPOWNPROCESS,
            )
        };
        hooks.location = (!hook.is_null()).then_some((hook, thread));
    }
    LAST_MAXIMIZED.set(!foreground.is_null() && unsafe { IsZoomed(foreground) }.as_bool());
}

/// Out-of-context WinEvents arrive through this thread's message loop; post to keep handling in one place.
unsafe extern "system" fn on_win_event(
    _: HWINEVENTHOOK,
    event: u32,
    window: HWND,
    object: i32,
    _: i32,
    _: u32,
    _: u32,
) {
    let shell = SHELL.load(Ordering::Acquire);
    let message = match event {
        EVENT_OBJECT_LOCATIONCHANGE if object == 0 => WM_LOCATION,
        EVENT_OBJECT_SHOW if object == 0 => WM_EXPLORER_SHOW,
        EVENT_SYSTEM_FOREGROUND..=EVENT_SYSTEM_MINIMIZEEND => WM_FOREGROUND,
        _ => return,
    };
    let _ = unsafe { PostMessageW(shell, message, window as usize, 0) };
}

/// Coalesces bursts of events into one refresh.
fn debounce(shell: HWND) {
    unsafe { SetTimer(shell, TIMER_DEBOUNCE, 50, None) };
}

fn tray(shell: HWND, action: u32) {
    let mut data = NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: shell,
        uID: 1,
        uFlags: 0x1 | 0x2 | 0x4, // NIF_MESSAGE | NIF_ICON | NIF_TIP
        uCallbackMessage: WM_TRAY,
        ..Default::default()
    };
    unsafe {
        let size = GetSystemMetrics(49); // SM_CXSMICON
        data.hIcon = LoadImageW(
            GetModuleHandleW(PCWSTR::null()),
            PCWSTR(std::ptr::without_provenance::<u16>(1)), // MAKEINTRESOURCE(1): the icon from the resource file
            1,
            size,
            size,
            0x8000, // LR_SHARED: re-adding the icon after an Explorer restart loads no new copy
        ) as HICON;
    }
    for (slot, unit) in data.szTip.iter_mut().zip("winBar".encode_utf16()) {
        *slot = unit;
    }
    let _ = unsafe { Shell_NotifyIconW(action, &mut data) };
}

#[derive(Clone, Copy, Default, PartialEq)]
enum Language {
    #[default]
    English,
    German,
    Swiss,
    Chinese,
}

fn language(setting: &str) -> Language {
    match setting.trim() {
        "Deutsch" | "German" => Language::German,
        "Schwiizerdütsch" | "Swiss German" => Language::Swiss,
        "简体中文" | "Chinese (Simplified)" | "zh-CN" => Language::Chinese,
        "System" => system_language(unsafe { GetUserDefaultUILanguage() }),
        _ => Language::English,
    }
}

fn system_language(langid: LANGID) -> Language {
    match langid {
        id if id & 0x3FF == 0x07 => Language::German,
        0x0004 | 0x0804 | 0x1004 | 0x7804 => Language::Chinese,
        _ => Language::English,
    }
}

fn saved_language() -> Language {
    let store = settings::Store::load(&settings::Store::default_path());
    language(&store.settings.language)
}

fn focus_minutes_label(lang: Language, minutes: u32) -> String {
    match lang {
        Language::Chinese => format!("{minutes} 分钟"),
        _ => format!("{minutes} min"),
    }
}

fn t(
    language: Language,
    english: &'static str,
    german: &'static str,
    swiss: &'static str,
) -> &'static str {
    match language {
        Language::English => english,
        Language::German => german,
        Language::Swiss => swiss,
        Language::Chinese => zh_cn::text(english),
    }
}

const MENU_THEME: usize = 100;
const MENU_FOLLOW: usize = 200;
const MENU_RELOAD: usize = 201;
const MENU_EXIT: usize = 202;
const MENU_AUTOSTART: usize = 203;
const MENU_PRESENTATION: usize = 204;
const MENU_FOCUS_LENS: usize = 205;
/// 25, 50 and 90 minutes, then end.
const MENU_FOCUS: usize = 210;
const FOCUS_MINUTES: [u32; 3] = [25, 50, 90];
const MENU_FOCUS_END: usize = 213;
const MENU_PROFILE_APPLY: usize = 220;
const MENU_PROFILE_SAVE: usize = 222;
const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const RUN_VALUE: &str = "TaskbarTweaker";

fn show_menu(shell: HWND) {
    let Some((
        current,
        follow,
        lang,
        presentation,
        lens,
        focusing,
        profiles,
        stack_groups,
        (scenes, workspaces, can_undo),
    )) = ENGINE.with_borrow(|e| {
        e.as_ref().map(|e| {
            let s = &e.store.settings;
            let scenes: Vec<String> = s.scenes.iter().take(20).map(|(_, n)| n.clone()).collect();
            let workspaces: Vec<String> = s
                .workspaces
                .iter()
                .take(12)
                .map(|w| w.name.clone())
                .collect();
            let extra = (scenes, workspaces, e.pairing.can_undo());
            let stack_groups: Vec<(usize, String)> = e
                .store
                .settings
                .app_stacks
                .groups
                .iter()
                .enumerate()
                .take(4)
                .filter(|(_, g)| g.enabled && !g.launch_paths.is_empty())
                .map(|(slot, g)| (slot, g.name.clone()))
                .collect();
            (
                e.store.theme_match().map(|t| t.id),
                e.store.settings.follow_windows_theme,
                language(&e.store.settings.language),
                e.presentation,
                e.store.settings.focus_lens,
                e.focus_until.is_some(),
                [e.store.profile(0).is_some(), e.store.profile(1).is_some()],
                stack_groups,
                extra,
            )
        })
    })
    else {
        return;
    };
    let add = |menu: HMENU, flags: u32, id: usize, text: &str| {
        let text = win::wide(text);
        let _ = unsafe { AppendMenuW(menu, flags, id, PCWSTR(text.as_ptr())) };
    };
    let checked = |on: bool| if on { 0x8 } else { 0 }; // MF_CHECKED
    let command = unsafe {
        let menu = CreatePopupMenu();
        add(
            menu,
            0,
            MENU_SETTINGS,
            t(lang, "Settings…", "Einstellungen…", "Iistellige…"),
        );
        add(menu, 0x800, 0, ""); // MF_SEPARATOR
        let themes = CreatePopupMenu();
        for (i, theme) in settings::THEMES.iter().enumerate() {
            add(
                themes,
                checked(current == Some(theme.id)),
                MENU_THEME + i,
                theme.name,
            );
        }
        add(
            menu,
            0x10,
            themes as usize,
            t(lang, "Themes", "Designs", "Designs"),
        ); // MF_POPUP
        add(
            menu,
            checked(follow),
            MENU_FOLLOW,
            t(
                lang,
                "Follow Windows light/dark mode",
                "Windows-Modus hell/dunkel folgen",
                "Em Windows-Modus hell/dunkel folge",
            ),
        );
        add(menu, 0x800, 0, ""); // MF_SEPARATOR
        add(
            menu,
            checked(presentation),
            MENU_PRESENTATION,
            t(
                lang,
                "Presentation mode",
                "Bildschirmfreigabe-Modus",
                "Bildschirmfreigab-Modus",
            ),
        );
        add(
            menu,
            checked(lens),
            MENU_FOCUS_LENS,
            t(lang, "Focus lens", "Fokus-Linse", "Fokus-Linse"),
        );
        let focus = CreatePopupMenu();
        for (i, minutes) in FOCUS_MINUTES.iter().enumerate() {
            add(
                focus,
                0,
                MENU_FOCUS + i,
                &focus_minutes_label(lang, *minutes),
            );
        }
        add(
            focus,
            if focusing { 0 } else { 0x1 }, // MF_GRAYED
            MENU_FOCUS_END,
            t(
                lang,
                "End focus session",
                "Fokuszeit beenden",
                "Fokusziit beände",
            ),
        );
        add(
            menu,
            0x10 | checked(focusing),
            focus as usize,
            t(lang, "Focus session", "Fokuszeit", "Fokusziit"),
        );
        let profile_menu = CreatePopupMenu();
        let names = [
            t(lang, "Work", "Arbeit", "Arbet"),
            t(lang, "Personal", "Privat", "Privat"),
        ];
        for (slot, name) in names.iter().enumerate() {
            let apply = match lang {
                Language::English => format!("Apply {name}"),
                Language::German => format!("{name} anwenden"),
                Language::Swiss => format!("{name} aawände"),
                Language::Chinese => format!("应用{name}"),
            };
            let grayed = if profiles[slot] { 0 } else { 0x1 };
            add(profile_menu, grayed, MENU_PROFILE_APPLY + slot, &apply);
        }
        add(profile_menu, 0x800, 0, "");
        for (slot, name) in names.iter().enumerate() {
            let save = match lang {
                Language::English => format!("Save current as {name}"),
                Language::German => format!("Aktuelle Einstellungen als {name} speichern"),
                Language::Swiss => format!("Aktuelli Iistellige als {name} speichere"),
                Language::Chinese => format!("将当前设置保存为{name}"),
            };
            add(profile_menu, 0, MENU_PROFILE_SAVE + slot, &save);
        }
        add(
            menu,
            0x10,
            profile_menu as usize,
            t(lang, "Profiles", "Profile", "Profil"),
        );
        let stack_menu = CreatePopupMenu();
        for (slot, name) in &stack_groups {
            add(stack_menu, 0, MENU_STACK_LAUNCH + slot, name);
        }
        add(
            menu,
            0x10 | if stack_groups.is_empty() { 0x1 } else { 0 },
            stack_menu as usize,
            t(
                lang,
                "Launch app stack",
                "App-Stapel starten",
                "App-Stäpel starte",
            ),
        );
        let scene_menu = CreatePopupMenu();
        for (i, name) in scenes.iter().enumerate() {
            add(scene_menu, 0, MENU_SCENE + i, name);
        }
        add(
            menu,
            0x10 | if scenes.is_empty() { 0x1 } else { 0 },
            scene_menu as usize,
            t(lang, "Scenes", "Szenen", "Szene"),
        );
        let workspace_menu = CreatePopupMenu();
        for (i, name) in workspaces.iter().enumerate() {
            add(workspace_menu, 0, MENU_WORKSPACE + i, name);
        }
        add(
            menu,
            0x10 | if workspaces.is_empty() { 0x1 } else { 0 },
            workspace_menu as usize,
            t(
                lang,
                "Open workspace",
                "Arbeitsbereich öffnen",
                "Arbetsbriich öffne",
            ),
        );
        let pair_menu = CreatePopupMenu();
        add(
            pair_menu,
            0,
            MENU_PAIR,
            t(
                lang,
                "Pair windows",
                "Fenster anordnen",
                "Fänschter aaordne",
            ),
        );
        add(
            pair_menu,
            if can_undo { 0 } else { 0x1 },
            MENU_PAIR_UNDO,
            t(lang, "Undo", "Rückgängig", "Rückgängig"),
        );
        add(
            menu,
            0x10,
            pair_menu as usize,
            t(
                lang,
                "Pair two windows",
                "Zwei Fenster nebeneinander",
                "Zwei Fänschter nebeenand",
            ),
        );
        add(menu, 0x800, 0, "");
        add(
            menu,
            0,
            MENU_RELOAD,
            t(
                lang,
                "Reload settings.json",
                "settings.json neu laden",
                "settings.json neu lade",
            ),
        );
        add(
            menu,
            checked(win::user_value_exists(RUN_KEY, RUN_VALUE)),
            MENU_AUTOSTART,
            t(
                lang,
                "Start with Windows in the tray",
                "Mit Windows starten (im Tray)",
                "Mit Windows starte (im Tray)",
            ),
        );
        add(menu, 0x800, 0, ""); // MF_SEPARATOR
        add(menu, 0, MENU_EXIT, t(lang, "Exit", "Beenden", "Beände"));
        let (x, y) = win::cursor();
        let _ = SetForegroundWindow(shell);
        // The menu runs a modal loop that dispatches messages: no engine borrow is held here.
        let command =
            TrackPopupMenu(menu, 0x100 | 0x2, x, y, 0, shell, core::ptr::null()).0 as usize; // TPM_RETURNCMD | TPM_RIGHTBUTTON
        let _ = PostMessageW(shell, 0, 0, 0); // WM_NULL, so the menu closes on the next outside click
        let _ = DestroyMenu(menu);
        command
    };
    run_command(shell, command);
}

/// Shows a popup menu at the pointer and returns the chosen id (0 for none); destroys the menu.
fn popup(shell: HWND, menu: HMENU) -> usize {
    let (x, y) = win::cursor();
    unsafe {
        let _ = SetForegroundWindow(shell);
        // The menu runs a modal loop that dispatches messages: no engine borrow is held here.
        let command =
            TrackPopupMenu(menu, 0x100 | 0x2, x, y, 0, shell, core::ptr::null()).0 as usize; // TPM_RETURNCMD | TPM_RIGHTBUTTON
        let _ = PostMessageW(shell, 0, 0, 0); // WM_NULL, so the menu closes on the next outside click
        let _ = DestroyMenu(menu);
        command
    }
}

fn add_item(menu: HMENU, flags: u32, id: usize, text: &str) {
    let text = win::wide(text);
    let _ = unsafe { AppendMenuW(menu, flags, id, PCWSTR(text.as_ptr())) };
}

fn current_language() -> Language {
    ENGINE.with_borrow(|e| {
        e.as_ref()
            .map_or(Language::English, |e| language(&e.store.settings.language))
    })
}

/// Overlay poll without a full refresh; adapts the timers it needs.
fn poll_overlays(shell: HWND) {
    let needs = ENGINE.with_borrow_mut(|e| {
        let e = e.as_mut()?;
        e.poll_overlays();
        Some(e.needs)
    });
    if let Some(needs) = needs {
        apply_needs(shell, needs);
    }
}

const MENU_POWER: usize = 230;
const MENU_STACK_LAUNCH: usize = 240;
const MENU_SCENE: usize = 260;
const MENU_WORKSPACE: usize = 280;
const MENU_PAIR: usize = 206;
const MENU_PAIR_UNDO: usize = 207;
const MENU_PAIR_PICK: usize = 400;
const MENU_SETTINGS: usize = 208;

/// Workspaces to open, as a menu at the pointer (Alt capsule).
fn workspace_menu(shell: HWND) {
    let names = ENGINE.with_borrow(|e| {
        e.as_ref().map_or_else(Vec::new, |e| {
            e.store
                .settings
                .workspaces
                .iter()
                .take(12)
                .map(|w| w.name.clone())
                .collect::<Vec<_>>()
        })
    });
    let lang = current_language();
    let menu = unsafe { CreatePopupMenu() };
    for (i, name) in names.iter().enumerate() {
        add_item(menu, 0, MENU_WORKSPACE + i, name);
    }
    if names.is_empty() {
        add_item(
            menu,
            0x1,
            0,
            t(
                lang,
                "No workspaces yet",
                "Noch keine Arbeitsbereiche",
                "No kei Arbetsbriich",
            ),
        );
    }
    run_command(shell, popup(shell, menu));
}

/// `WindowPairDialog` as two menus: the left window, then the right one. They share the
/// display under the pointer.
fn pair_windows(shell: HWND) {
    let lang = current_language();
    let screen = {
        let (x, y) = win::cursor();
        let screens = win::screens();
        screens
            .iter()
            .find(|s| s.bounds.contains(x, y))
            .or(screens.first())
            .cloned()
    };
    let windows: Vec<(isize, String)> = cycle::app_windows()
        .into_iter()
        .take(100)
        .map(|w| {
            let name = std::path::Path::new(&w.path)
                .file_stem()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            (w.handle as isize, format!("{} \u{00B7} {name}", w.title))
        })
        .collect();
    let (Some(screen), true) = (screen, windows.len() >= 2) else {
        message_box(t(
            lang,
            "Open two windows first.",
            "Öffne zuerst zwei Fenster.",
            "Mach zersch zwei Fänschter uf.",
        ));
        return;
    };
    let pick = |caption: &str, skip: Option<isize>| {
        let menu = unsafe { CreatePopupMenu() };
        add_item(menu, 0x1, 0, caption);
        add_item(menu, 0x800, 0, "");
        for (i, (window, title)) in windows.iter().enumerate() {
            if Some(*window) != skip {
                add_item(menu, 0, MENU_PAIR_PICK + i, title);
            }
        }
        let chosen = popup(shell, menu).checked_sub(MENU_PAIR_PICK)?;
        windows.get(chosen).map(|(w, _)| *w)
    };
    let Some(left) = pick(
        t(lang, "Left window", "Linkes Fenster", "Links Fänschter"),
        None,
    ) else {
        return;
    };
    let Some(right) = pick(
        t(lang, "Right window", "Rechtes Fenster", "Rächts Fänschter"),
        Some(left),
    ) else {
        return;
    };
    let paired = ENGINE.with_borrow_mut(|e| {
        e.as_mut()
            .is_some_and(|e| e.pairing.pair(left as HWND, right as HWND, &screen))
    });
    if !paired {
        let too_small = workspace::halves(screen.bounds, screen.work).is_none();
        message_box(if too_small {
            t(
                lang,
                "Display is too small.",
                "Bildschirm ist zu klein.",
                "De Bildschirm isch z chlii.",
            )
        } else {
            t(
                lang,
                "A window could not be moved.",
                "Ein Fenster konnte nicht verschoben werden.",
                "Es Fänschter het nöd chöne verschobe wärde.",
            )
        });
    }
}
const MENU_REMOVE: usize = 250;
const MENU_WINDOW: usize = 300;

/// Right-click on an app in a folder.
fn remove_menu(shell: HWND, slot: usize, app_id: &str) {
    let lang = current_language();
    let menu = unsafe { CreatePopupMenu() };
    add_item(
        menu,
        0,
        MENU_REMOVE,
        t(
            lang,
            "Remove from folder",
            "Aus Ordner entfernen",
            "Us em Ordner entferne",
        ),
    );
    if popup(shell, menu) == MENU_REMOVE {
        change_settings(shell, |e| e.remove_stack_member(slot, app_id));
    }
}

/// Window overview of a folder app: its window titles.
fn window_menu(shell: HWND, windows: &[(isize, String)]) {
    let menu = unsafe { CreatePopupMenu() };
    for (i, (_, title)) in windows.iter().enumerate().take(30) {
        add_item(menu, 0, MENU_WINDOW + i, title);
    }
    let chosen = popup(shell, menu).checked_sub(MENU_WINDOW);
    if let Some(&(window, _)) = chosen.and_then(|i| windows.get(i)) {
        cycle::bring(window as HWND);
    }
}

/// Tray menu "Launch app stack": starts every launch file of a group (`LaunchStack`).
fn launch_stack(slot: usize) {
    let (paths, lang) = ENGINE.with_borrow(|e| {
        e.as_ref()
            .and_then(|e| {
                let s = &e.store.settings;
                let group = s.app_stacks.groups.get(slot)?;
                Some((group.launch_paths.clone(), language(&s.language)))
            })
            .unwrap_or((Vec::new(), Language::English))
    });
    let mut done: Vec<&String> = Vec::new();
    let mut failed = 0;
    for path in &paths {
        if done.iter().any(|p| p.eq_ignore_ascii_case(path)) {
            continue;
        }
        done.push(path);
        if !stacks::launch_path(path) {
            failed += 1;
        }
    }
    if failed > 0 {
        let text = match lang {
            Language::English => {
                format!("{failed} apps could not be started. Check the paths in the app stack.")
            }
            Language::German => format!(
                "{failed} Apps konnten nicht gestartet werden. Prüfe die Pfade im App-Stapel."
            ),
            Language::Swiss => {
                format!("{failed} Apps händ nöd chönne gstartet werde. Prüef d Pfäd im App-Stapel.")
            }
            Language::Chinese => {
                format!("{failed} 个应用无法启动。请检查应用文件夹中的路径。")
            }
        };
        message_box(&text);
    }
}

/// A click on the Alt capsule.
fn capsule_action(shell: HWND, action: capsule::Action) {
    let lang = current_language();
    match action {
        capsule::Action::Settings => ui::open(None),
        capsule::Action::Focus => {
            let focusing =
                ENGINE.with_borrow(|e| e.as_ref().is_some_and(|e| e.focus_until.is_some()));
            let menu = unsafe { CreatePopupMenu() };
            for (i, minutes) in FOCUS_MINUTES.iter().enumerate() {
                add_item(
                    menu,
                    0,
                    MENU_FOCUS + i,
                    &focus_minutes_label(lang, *minutes),
                );
            }
            add_item(
                menu,
                if focusing { 0 } else { 0x1 },
                MENU_FOCUS_END,
                t(
                    lang,
                    "End focus session",
                    "Fokuszeit beenden",
                    "Fokusziit beände",
                ),
            );
            run_command(shell, popup(shell, menu));
        }
        capsule::Action::Power => {
            let current = capsule::power_mode();
            let menu = unsafe { CreatePopupMenu() };
            let names = [
                t(
                    lang,
                    "Best efficiency",
                    "Beste Energieeffizienz",
                    "Bescht Energieeffizienz",
                ),
                t(lang, "Balanced", "Ausbalanciert", "Usbalanciert"),
                t(lang, "Best performance", "Beste Leistung", "Bescht Leistig"),
            ];
            for (i, name) in names.iter().enumerate() {
                let checked = if current == Some(i) { 0x8 } else { 0 };
                add_item(menu, checked, MENU_POWER + i, name);
            }
            let command = popup(shell, menu);
            if (MENU_POWER..MENU_POWER + 3).contains(&command)
                && !capsule::set_power_mode(command - MENU_POWER)
            {
                message_box(t(
                    lang,
                    "Windows could not change the power mode on this device.",
                    "Windows konnte den Energiemodus auf diesem Gerät nicht ändern.",
                    "Windows het dr Energiemodus uf däm Gerät nöd chönne ändere.",
                ));
            }
        }
        capsule::Action::Workspaces => workspace_menu(shell),
        capsule::Action::Sound => {
            let (open, target) = (win::wide("open"), win::wide("ms-settings:sound"));
            unsafe {
                ShellExecuteW(
                    core::ptr::null_mut(),
                    PCWSTR(open.as_ptr()),
                    PCWSTR(target.as_ptr()),
                    PCWSTR::null(),
                    PCWSTR::null(),
                    1, // SW_SHOWNORMAL
                )
            };
        }
    }
}

fn run_command(shell: HWND, command: usize) {
    match command {
        MENU_EXIT => exit_app(shell),
        MENU_SETTINGS => ui::open(None),
        MENU_AUTOSTART => {
            // Same value as the C# build, so either build can turn it off again.
            let command = std::env::current_exe()
                .ok()
                .map(|exe| format!("\"{}\" --tray", exe.display()));
            let on = win::user_value_exists(RUN_KEY, RUN_VALUE);
            if let Some(command) = command.filter(|_| !on) {
                win::set_user_string(RUN_KEY, RUN_VALUE, Some(&command));
            } else if on {
                win::set_user_string(RUN_KEY, RUN_VALUE, None);
            }
        }
        MENU_PRESENTATION => toggle_presentation(shell),
        id if (MENU_STACK_LAUNCH..MENU_STACK_LAUNCH + 4).contains(&id) => {
            launch_stack(id - MENU_STACK_LAUNCH)
        }
        MENU_FOCUS_LENS => change_settings(shell, |engine| {
            let lens = !engine.store.settings.focus_lens;
            engine.store.set("FocusLens", lens.into());
            let _ = engine.store.save();
        }),
        id if (MENU_FOCUS..MENU_FOCUS + FOCUS_MINUTES.len()).contains(&id) => {
            if let Some(&minutes) = FOCUS_MINUTES.get(id - MENU_FOCUS) {
                change_settings(shell, |engine| {
                    engine.focus_until = Some(
                        std::time::Instant::now()
                            + std::time::Duration::from_secs(u64::from(minutes) * 60),
                    );
                });
                unsafe { SetTimer(shell, TIMER_FOCUS, minutes * 60_000, None) };
            }
        }
        MENU_FOCUS_END => end_focus(shell),
        MENU_PROFILE_APPLY | 221 => apply_profile(shell, command - MENU_PROFILE_APPLY),
        MENU_PROFILE_SAVE | 223 => {
            ENGINE.with_borrow_mut(|e| {
                e.as_mut()
                    .map(|e| e.save_profile(command - MENU_PROFILE_SAVE))
            });
        }
        MENU_FOLLOW => change_settings(shell, |engine| {
            let follow = !engine.store.settings.follow_windows_theme;
            engine.store.set("FollowWindowsTheme", follow.into());
            let _ = engine.store.save();
            engine.sync_windows_theme(true);
        }),
        MENU_RELOAD => {
            change_settings(shell, |engine| {
                engine.store = settings::Store::load(&settings::Store::default_path());
                engine.sync_windows_theme(true);
            });
            check_scenes(shell);
        }
        MENU_PAIR => pair_windows(shell),
        MENU_PAIR_UNDO => {
            ENGINE.with_borrow_mut(|e| e.as_mut().map(|e| e.pairing.undo()));
        }
        id if (MENU_SCENE..MENU_SCENE + 20).contains(&id) => {
            let id = ENGINE.with_borrow(|e| {
                e.as_ref()
                    .and_then(|e| e.store.settings.scenes.get(id - MENU_SCENE).cloned())
            });
            if let Some((scene, _)) = id {
                change_settings(shell, |e| {
                    e.apply_scene(&scene);
                });
                win::notify_tray_settings();
            }
        }
        id if (MENU_WORKSPACE..MENU_WORKSPACE + 12).contains(&id) => {
            ENGINE.with_borrow_mut(|e| e.as_mut().map(|e| e.open_workspace(id - MENU_WORKSPACE)));
        }
        id if (MENU_THEME..MENU_THEME + settings::THEMES.len()).contains(&id) => {
            change_settings(shell, |engine| {
                if let Some(theme) = settings::THEMES.get(id - MENU_THEME) {
                    engine.store.apply_theme(theme);
                    // Picking a theme by hand ends following the Windows mode, as in the C# build.
                    engine.store.set("FollowWindowsTheme", false.into());
                    let _ = engine.store.save();
                }
            })
        }
        _ => {}
    }
}

fn toggle_presentation(shell: HWND) {
    change_settings(shell, |engine| engine.presentation = !engine.presentation);
}

fn end_focus(shell: HWND) {
    let _ = unsafe { KillTimer(shell, TIMER_FOCUS) };
    change_settings(shell, |engine| engine.focus_until = None);
}

fn apply_profile(shell: HWND, slot: usize) {
    change_settings(shell, |engine| {
        engine.apply_profile(slot);
    });
}

/// A hotkey from `Shortcuts` went down. Matching follows `HotkeyDown`: exact modifiers.
fn on_hotkey(shell: HWND, key: u16) {
    let down = |vk| unsafe { GetAsyncKeyState(vk) } < 0;
    let modifiers = u32::from(down(0x11)) | u32::from(down(0x12)) << 1 | u32::from(down(0x10)) << 2;
    let chord = settings::Chord {
        modifiers,
        key: u32::from(key),
    };
    // Ctrl+Alt+F1-F12 open app folders.
    if modifiers == 3 && (0x70..=0x7B).contains(&key) {
        HOTKEY_HELD.set(key);
        ENGINE.with_borrow_mut(|e| {
            e.as_mut()
                .map(|e| e.open_stack_shortcut(u32::from(key) - 0x6F))
        });
        poll_overlays(shell);
        return;
    }
    let action = ENGINE.with_borrow(|e| {
        e.as_ref()
            .and_then(|e| e.store.settings.shortcuts.iter().position(|c| *c == chord))
    });
    let Some(action) = action else { return };
    HOTKEY_HELD.set(key);
    match action {
        0 => ui::open(None),
        2 => toggle_presentation(shell),
        1 => {
            ENGINE.with_borrow_mut(|e| e.as_mut().map(Engine::toggle_shelf));
            poll_overlays(shell);
        }
        3 | 4 => apply_profile(shell, action - 3),
        _ => {}
    }
}

/// `AutoUpdates`, on unless turned off.
fn auto_updates() -> bool {
    ENGINE.with_borrow(|e| {
        e.as_ref()
            .and_then(|e| e.store.value("AutoUpdates"))
            .and_then(serde_json::Value::as_bool)
            .unwrap_or(true)
    })
}

/// The staged copy starts first; this one exits only once that launch worked.
pub fn install_update(shell: HWND) {
    let args: Vec<String> = if ui::window().is_null() {
        vec!["--tray".into()]
    } else {
        Vec::new()
    };
    if update::launch_staged(&args) {
        exit_app(shell);
    }
}

fn change_settings(shell: HWND, change: impl FnOnce(&mut Engine)) {
    ENGINE.with_borrow_mut(|engine| engine.as_mut().map(change));
    refresh(shell, true);
    ui::sync();
}

/// Apply a trackbar's intermediate value without rebuilding its live control or writing a file
/// for every pointer move. The final value goes through change_settings on release.
fn preview_settings(shell: HWND, change: impl FnOnce(&mut Engine)) {
    ENGINE.with_borrow_mut(|engine| engine.as_mut().map(change));
    refresh(shell, false);
}

fn exit_app(shell: HWND) {
    ENGINE.with_borrow_mut(|engine| {
        if let Some(engine) = engine.as_mut() {
            engine.restore();
        }
    });
    tray(shell, 0x2); // NIM_DELETE
    unsafe {
        let _ = DestroyWindow(shell);
        PostQuitMessage(0);
    }
}

/// The payload of a WM_COPYDATA from another process, if it carries kind and a sane size.
fn read_copy_data(l: LPARAM, kind: usize) -> Option<Vec<u8>> {
    #[repr(C)]
    struct CopyData {
        data: usize,
        size: u32,
        pointer: *const u8,
    }
    let copy = unsafe { (l as *const CopyData).as_ref() }?;
    if copy.data != kind || copy.pointer.is_null() || !(1..=4096).contains(&copy.size) {
        return None;
    }
    // Valid for the duration of the message, as WM_COPYDATA guarantees.
    Some(unsafe { std::slice::from_raw_parts(copy.pointer, copy.size as usize) }.to_vec())
}

/// Virtual key and whether it went down, from a keyboard raw input.
fn read_key(handle: LPARAM) -> Option<(u16, bool)> {
    let mut input = RAWINPUT::default();
    let mut size = size_of::<RAWINPUT>() as u32;
    let read = unsafe {
        GetRawInputData(
            handle as HRAWINPUT,
            0x1000_0003,
            &mut input as *mut RAWINPUT as LPVOID,
            &mut size,
            size_of::<RAWINPUTHEADER>() as u32,
        ) // RID_INPUT
    };
    if read == u32::MAX || input.header.dwType != 1 {
        return None; // not RIM_TYPEKEYBOARD
    }
    let keyboard = unsafe { input.data.keyboard };
    Some((keyboard.VKey, keyboard.Flags & 1 == 0)) // RI_KEY_BREAK
}

unsafe extern "system" fn window_proc(shell: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let handled = std::panic::catch_unwind(|| handle(shell, message, w, l));
    match handled {
        Ok(Some(result)) => result,
        Ok(None) => unsafe { DefWindowProcW(shell, message, w, l) },
        Err(_) => {
            // Never leave the taskbar half-styled after a bug: restore it and quit.
            let _ = std::panic::catch_unwind(|| exit_app(shell));
            0
        }
    }
}

fn handle(shell: HWND, message: u32, w: WPARAM, l: LPARAM) -> Option<LRESULT> {
    let (exit, taskbar_created, shell_hook, folders) = MESSAGES.get();
    match message {
        _ if message == exit && exit != 0 => exit_app(shell),
        _ if message == folders && folders != 0 => {
            ENGINE.with_borrow_mut(|e| e.as_mut().map(Engine::toggle_shelf));
            poll_overlays(shell);
        }
        proto::MSG_STACK_HOVER => {
            if let Some((slot, entered, clicked)) = proto::read_stack_hover(l) {
                ENGINE.with_borrow_mut(|e| {
                    e.as_mut()
                        .map(|e| e.stack_hover(w as HWND, slot, entered, clicked))
                });
                poll_overlays(shell);
            }
        }
        _ if message == taskbar_created && taskbar_created != 0 => {
            ENGINE.with_borrow_mut(|e| e.as_mut().map(Engine::explorer_restarted));
            tray(shell, 0x0); // NIM_ADD: the old icon died with Explorer
            refresh(shell, true);
        }
        _ if message == shell_hook && shell_hook != 0 => {
            if w == 1 {
                // HSHELL_WINDOWCREATED
                unsafe { SetTimer(shell, TIMER_NEW_WINDOW, 300, None) };
            }
        }
        WM_TRAY => {
            match l as u32 & 0xFFFF {
                0x0202 => ui::open(None),            // WM_LBUTTONUP, as the C# tray icon
                0x0205 | 0x007B => show_menu(shell), // WM_RBUTTONUP, WM_CONTEXTMENU
                _ => {}
            }
            return Some(0);
        }
        WM_INPUT => {
            if let Some((key, down)) = read_key(l) {
                if key == 0x12 {
                    if APPLIED_NEEDS.get().alt {
                        refresh(shell, false);
                    }
                } else if !down {
                    if HOTKEY_HELD.get() == key {
                        HOTKEY_HELD.set(0);
                    }
                } else if key == 0x1B {
                    // Esc closes an open folder or the shelf.
                    if ENGINE.with_borrow_mut(|e| e.as_mut().is_some_and(Engine::close_popup)) {
                        poll_overlays(shell);
                    }
                } else if HOTKEY_HELD.get() != key && !matches!(key, 0x10 | 0x11) {
                    on_hotkey(shell, key);
                }
            }
            return None; // DefWindowProc releases the input
        }
        WM_FOREGROUND => {
            HOOKS.with_borrow_mut(|hooks| {
                retarget_location_hook(hooks, APPLIED_NEEDS.get().foreground_location)
            });
            refresh(shell, false);
        }
        WM_LOCATION => {
            let window = w as HWND;
            let class = win::class_name(window);
            if class == "Shell_TrayWnd" || class == "Shell_SecondaryTrayWnd" {
                ENGINE.with_borrow_mut(|e| e.as_mut().map(|e| e.taskbar_moved(window)));
            } else if window == unsafe { GetForegroundWindow() } {
                // Only maximize and restore matter; ignore ordinary moves and resizes.
                let maximized = unsafe { IsZoomed(window) }.as_bool();
                if LAST_MAXIMIZED.replace(maximized) != maximized {
                    refresh(shell, false);
                }
            }
        }
        WM_EXPLORER_SHOW => {
            let class = win::class_name(w as HWND);
            if class == "Shell_TrayWnd" || class == "Shell_SecondaryTrayWnd" {
                debounce(shell);
            }
        }
        engine::WM_INJECTED => refresh(shell, false),
        stacks::WM_STACK_ICONS => {
            ENGINE.with_borrow_mut(|e| e.as_mut().map(Engine::popup_icons_ready));
        }
        media::WM_MEDIA => poll_overlays(shell),
        gfx::WM_SURFACE_MOUSE => {
            let followup =
                ENGINE.with_borrow_mut(|e| e.as_mut().and_then(|e| e.surface_mouse(w as HWND, l)));
            match followup {
                Some(engine::Followup::Capsule(action)) => capsule_action(shell, action),
                Some(engine::Followup::AltShelf(action)) => {
                    match action {
                        alt_shelf::Action::Search => {
                            // Paint the short handoff and enable its timer before Search appears.
                            poll_overlays(shell);
                            if !win::open_windows_search() {
                                ENGINE.with_borrow_mut(|e| {
                                    if let Some(engine) = e.as_mut() {
                                        engine.alt_shelf.hide();
                                    }
                                });
                                poll_overlays(shell);
                            }
                        }
                        alt_shelf::Action::TaskView => {
                            let _ = win::open_task_view();
                        }
                    }
                }
                Some(engine::Followup::Refresh) => {
                    refresh(shell, false);
                    ui::sync();
                }
                Some(engine::Followup::RemoveMenu { slot, app_id }) => {
                    remove_menu(shell, slot, &app_id)
                }
                Some(engine::Followup::Windows(windows)) => window_menu(shell, &windows),
                None => {}
            }
            poll_overlays(shell);
        }
        WM_COPYDATA => {
            // A drop of one app icon on another. Reply at once; the UI Automation lookup is slow.
            if let Some(drop) =
                read_copy_data(l, proto::WBD1).and_then(|bytes| proto::decode_drop(&bytes))
            {
                PENDING_DROP.set(Some(drop));
                let _ = unsafe { PostMessageW(shell, WM_STACK_DROP, 0, 0) };
                return Some(1);
            }
            // A wheel notch over an app icon. Reply at once; Explorer waits at most 300 ms.
            let wheel =
                read_copy_data(l, proto::WBC1).and_then(|bytes| proto::decode_wheel(&bytes));
            PENDING_WHEEL.set(Some(wheel?));
            let _ = unsafe { PostMessageW(shell, WM_WHEEL_CYCLE, 0, 0) };
            return Some(1);
        }
        update::WM_UPDATE => {
            ui::sync();
            if w == 1 {
                if !auto_updates() && l == 0 {
                    update::discard_ready();
                } else if auto_updates() && ui::window().is_null() {
                    // Restart only while winBar sits in the tray, so nobody loses an open page.
                    install_update(shell);
                }
            }
            return Some(0);
        }
        companion::WM_COMPANION => {
            if let Some(&app) = companion::ALL.get(l as usize) {
                match w {
                    1 => {
                        if let Some(release) = app.take_pending() {
                            pages::confirm_companion(app, release, current_language());
                        }
                    }
                    2 => pages::companion_installed(app, current_language()),
                    _ => {}
                }
            }
            ui::sync();
            return Some(0);
        }
        WM_STACK_DROP => {
            if let Some(drop) = PENDING_DROP.take() {
                ENGINE.with_borrow_mut(|e| e.as_mut().map(|e| e.stack_drop(&drop)));
                refresh(shell, false);
                ui::sync();
            }
        }
        WM_WHEEL_CYCLE => {
            if let Some(wheel) = PENDING_WHEEL.take() {
                let app_id = String::from_utf16_lossy(&wheel.app_id);
                ENGINE.with_borrow_mut(|e| {
                    e.as_mut()
                        .filter(|e| e.store.settings.wheel_cycle)
                        .map(|e| e.cycle.activate(wheel.taskbar as HWND, &app_id, wheel.step))
                });
            }
        }
        WM_DISPLAYCHANGE => {
            ENGINE.with_borrow_mut(|e| e.as_mut().map(Engine::display_changed));
            refresh(shell, true);
            // Explorer creates the taskbars of new displays a little later.
            DISPLAY_RETRIES.set(3);
            unsafe { SetTimer(shell, TIMER_DISPLAY, 1500, None) };
        }
        WM_SETTINGCHANGE | WM_THEMECHANGED | WM_DWMCOLORIZATIONCOLORCHANGED => {
            // Decode the wallpaper again only when it (SPI_SETDESKWALLPAPER) or the theme changed.
            let wallpaper = message != WM_SETTINGCHANGE || w == 0x14;
            ENGINE.with_borrow_mut(|e| {
                if let Some(e) = e.as_mut() {
                    e.theme_changed(wallpaper);
                    e.sync_windows_theme(false);
                }
            });
            refresh(shell, false);
            if message == WM_SETTINGCHANGE {
                ui::sync_language();
            }
        }
        WM_TIMER => {
            match w {
                TIMER_DEBOUNCE => {
                    let _ = unsafe { KillTimer(shell, TIMER_DEBOUNCE) };
                    refresh(shell, false);
                }
                TIMER_DISPLAY => {
                    let left = DISPLAY_RETRIES.get().saturating_sub(1);
                    DISPLAY_RETRIES.set(left);
                    if left == 0 {
                        let _ = unsafe { KillTimer(shell, TIMER_DISPLAY) };
                    }
                    refresh(shell, false);
                    check_scenes(shell);
                }
                TIMER_SCENE => check_scenes(shell),
                TIMER_UPDATE => {
                    if auto_updates() {
                        update::check(false, current_language());
                    }
                }
                TIMER_CLARITY => refresh(shell, true),
                TIMER_HOVER | TIMER_MEDIA | TIMER_SHELF => poll_overlays(shell),
                TIMER_CLOCK => {
                    ENGINE.with_borrow_mut(|e| e.as_mut().map(|e| e.clock.tick()));
                    unsafe { SetTimer(shell, TIMER_CLOCK, clock::ms_to_next_minute(), None) };
                }
                TIMER_FOCUS => end_focus(shell),
                TIMER_NEW_WINDOW => {
                    let _ = unsafe { KillTimer(shell, TIMER_NEW_WINDOW) };
                    ENGINE.with_borrow_mut(|e| e.as_mut().map(|e| e.hider.refresh()));
                }
                TIMER_POINTER => {
                    if APPLIED_NEEDS.get().fullscreen {
                        ENGINE.with_borrow_mut(|e| e.as_mut().map(Engine::poll_fullscreen));
                    }
                    if ENGINE.with_borrow_mut(|e| e.as_mut().is_some_and(Engine::pointer_moved)) {
                        refresh(shell, false);
                    }
                }
                TIMER_LEGACY_PINNED => {
                    ENGINE.with_borrow_mut(|e| e.as_mut().map(Engine::resend_pinned));
                    refresh(shell, false);
                }
                TIMER_EXPLORER => {
                    if ENGINE.with_borrow_mut(|engine| {
                        engine.as_mut().is_some_and(|engine| {
                            let recovered = engine.resume_injection_after_cooldown();
                            let restarted = engine.explorer_restarted();
                            recovered || restarted
                        })
                    }) {
                        refresh(shell, false);
                    }
                }
                _ => refresh(shell, false),
            }
            return Some(0);
        }
        0x0010 => return Some(0), // WM_CLOSE: only --exit or the tray menu end winBar
        _ => return None,
    }
    Some(0)
}

#[cfg(test)]
mod language_tests {
    use super::*;

    #[test]
    fn simplified_chinese_is_explicit_and_unknown_languages_fall_back() {
        assert!(matches!(language("简体中文"), Language::Chinese));
        assert!(matches!(language("zh-CN"), Language::Chinese));
        assert!(matches!(language("unknown"), Language::English));
        assert_eq!(focus_minutes_label(Language::Chinese, 25), "25 分钟");
    }

    #[test]
    fn system_language_recognizes_simplified_chinese_without_using_traditional() {
        for id in [0x0004, 0x0804, 0x1004, 0x7804] {
            assert!(matches!(system_language(id), Language::Chinese));
        }
        for id in [0x0404, 0x0C04, 0x1404, 0x7C04] {
            assert!(matches!(system_language(id), Language::English));
        }
        assert!(matches!(system_language(0x0407), Language::German));
    }
}
