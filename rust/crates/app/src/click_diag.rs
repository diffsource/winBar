//! Bounded, read-only timing markers for the latest folder click handled by winBar.
//! Timestamps use the same Windows uptime clock as TaskbarTap, with no names or paths.

use crate::bindings::GetTickCount64;
use std::cell::Cell;
use std::sync::atomic::{AtomicU64, Ordering};

const MAGIC: isize = 0x5742_4354; // WBCT
static RECEIVED: AtomicU64 = AtomicU64::new(0);
static OPEN_REQUESTED: AtomicU64 = AtomicU64::new(0);
static OPENED: AtomicU64 = AtomicU64::new(0);
static OPEN_FAILED: AtomicU64 = AtomicU64::new(0);
static RECEIVE_AT: AtomicU64 = AtomicU64::new(0);
static OPEN_START_AT: AtomicU64 = AtomicU64::new(0);
static WINDOWS_AT: AtomicU64 = AtomicU64::new(0);
static MEMBERS_AT: AtomicU64 = AtomicU64::new(0);
static ICONS_AT: AtomicU64 = AtomicU64::new(0);
static VIEW_AT: AtomicU64 = AtomicU64::new(0);
static SURFACE_AT: AtomicU64 = AtomicU64::new(0);
static DRAW_AT: AtomicU64 = AtomicU64::new(0);
static OPEN_RETURN_AT: AtomicU64 = AtomicU64::new(0);
static ICON_COUNT: AtomicU64 = AtomicU64::new(0);
static ICON_MAX_MS: AtomicU64 = AtomicU64::new(0);

thread_local! {
    static MEASURING_OPEN: Cell<bool> = const { Cell::new(false) };
}

pub(crate) enum Stage {
    Windows,
    Members,
    Icons,
    View,
    Surface,
    Draw,
}

pub(crate) fn receive() {
    RECEIVE_AT.store(unsafe { GetTickCount64() }, Ordering::Relaxed);
    RECEIVED.fetch_add(1, Ordering::Relaxed);
    ICON_COUNT.store(0, Ordering::Relaxed);
    ICON_MAX_MS.store(0, Ordering::Relaxed);
    for stage in [
        &OPEN_START_AT,
        &WINDOWS_AT,
        &MEMBERS_AT,
        &ICONS_AT,
        &VIEW_AT,
        &SURFACE_AT,
        &DRAW_AT,
        &OPEN_RETURN_AT,
    ] {
        stage.store(0, Ordering::Relaxed);
    }
}

pub(crate) fn now() -> u64 {
    unsafe { GetTickCount64() }
}

pub(crate) fn icon_lookup(started: u64) {
    if MEASURING_OPEN.with(Cell::get) {
        ICON_COUNT.fetch_add(1, Ordering::Relaxed);
        ICON_MAX_MS.fetch_max(now().saturating_sub(started), Ordering::Relaxed);
    }
}

pub(crate) fn begin_open() {
    MEASURING_OPEN.with(|flag| flag.set(true));
    OPEN_START_AT.store(unsafe { GetTickCount64() }, Ordering::Relaxed);
    OPEN_REQUESTED.fetch_add(1, Ordering::Relaxed);
}

pub(crate) fn stage(stage: Stage) {
    if !MEASURING_OPEN.with(Cell::get) {
        return;
    }
    let target = match stage {
        Stage::Windows => &WINDOWS_AT,
        Stage::Members => &MEMBERS_AT,
        Stage::Icons => &ICONS_AT,
        Stage::View => &VIEW_AT,
        Stage::Surface => &SURFACE_AT,
        Stage::Draw => &DRAW_AT,
    };
    target.store(unsafe { GetTickCount64() }, Ordering::Relaxed);
}

pub(crate) fn finish_open(visible: bool) {
    OPEN_RETURN_AT.store(unsafe { GetTickCount64() }, Ordering::Relaxed);
    if visible {
        OPENED.fetch_add(1, Ordering::Relaxed);
    } else {
        OPEN_FAILED.fetch_add(1, Ordering::Relaxed);
    }
    MEASURING_OPEN.with(|flag| flag.set(false));
}

pub(crate) fn read(selector: usize) -> isize {
    let value = match selector {
        0 => return MAGIC,
        1 => &RECEIVED,
        2 => &OPEN_REQUESTED,
        3 => &OPENED,
        4 => &OPEN_FAILED,
        5 => &RECEIVE_AT,
        6 => &OPEN_START_AT,
        7 => &WINDOWS_AT,
        8 => &MEMBERS_AT,
        9 => &ICONS_AT,
        10 => &VIEW_AT,
        11 => &SURFACE_AT,
        12 => &DRAW_AT,
        13 => &OPEN_RETURN_AT,
        14 => &ICON_COUNT,
        15 => &ICON_MAX_MS,
        _ => return 0,
    };
    value.load(Ordering::Relaxed) as isize
}
