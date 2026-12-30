//! Bounded, read-only timing markers for the latest folder tile click in Explorer.
//! The diagnostic window only exposes counters and monotonic milliseconds.

use crate::bindings::Windows::Win32::GetTickCount64;
use std::sync::atomic::{AtomicU64, Ordering};

const MAGIC: isize = 0x5742_4354; // WBCT
static PRESSES: AtomicU64 = AtomicU64::new(0);
static RELEASES: AtomicU64 = AtomicU64::new(0);
static POSTED: AtomicU64 = AtomicU64::new(0);
static POST_FAILED: AtomicU64 = AtomicU64::new(0);
static PRESS_AT: AtomicU64 = AtomicU64::new(0);
static RELEASE_AT: AtomicU64 = AtomicU64::new(0);
static POST_AT: AtomicU64 = AtomicU64::new(0);

pub(crate) fn press() {
    PRESS_AT.store(unsafe { GetTickCount64() }, Ordering::Relaxed);
    PRESSES.fetch_add(1, Ordering::Relaxed);
}

pub(crate) fn release() {
    RELEASE_AT.store(unsafe { GetTickCount64() }, Ordering::Relaxed);
    RELEASES.fetch_add(1, Ordering::Relaxed);
}

pub(crate) fn posted(at: u64, success: bool) {
    POST_AT.store(at, Ordering::Relaxed);
    if success {
        POSTED.fetch_add(1, Ordering::Relaxed);
    } else {
        POST_FAILED.fetch_add(1, Ordering::Relaxed);
    }
}

pub(crate) fn read(selector: usize) -> isize {
    let value = match selector {
        0 => return MAGIC,
        1 => &PRESSES,
        2 => &RELEASES,
        3 => &POSTED,
        4 => &POST_FAILED,
        5 => &PRESS_AT,
        6 => &RELEASE_AT,
        7 => &POST_AT,
        _ => return 0,
    };
    value.load(Ordering::Relaxed) as isize
}
