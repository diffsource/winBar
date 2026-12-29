//! Read-only counters for the optional app-folder WBD1 sender diagnostic preview.
//! No HWND, app identity, path, or payload is retained.

use std::sync::atomic::{AtomicU32, Ordering};

static SPAWNED: AtomicU32 = AtomicU32::new(0);
static SPAWN_FAILED: AtomicU32 = AtomicU32::new(0);
static WORKER_STARTED: AtomicU32 = AtomicU32::new(0);
static RECEIVER_VALID: AtomicU32 = AtomicU32::new(0);
static RECEIVER_INVALID: AtomicU32 = AtomicU32::new(0);
static SEND_COMPLETED: AtomicU32 = AtomicU32::new(0);
static SEND_FAILED: AtomicU32 = AtomicU32::new(0);
static REPLY_ACCEPTED: AtomicU32 = AtomicU32::new(0);
static REPLY_REJECTED: AtomicU32 = AtomicU32::new(0);
static LAST_ERROR: AtomicU32 = AtomicU32::new(0);

macro_rules! event {
    ($name:ident, $counter:ident) => {
        pub(crate) fn $name() {
            $counter.fetch_add(1, Ordering::Relaxed);
        }
    };
}

event!(spawned, SPAWNED);
event!(spawn_failed, SPAWN_FAILED);
event!(worker_started, WORKER_STARTED);
event!(receiver_valid, RECEIVER_VALID);
event!(receiver_invalid, RECEIVER_INVALID);
event!(send_completed, SEND_COMPLETED);
event!(send_failed, SEND_FAILED);
event!(reply_accepted, REPLY_ACCEPTED);
event!(reply_rejected, REPLY_REJECTED);

pub(crate) fn send_error(code: u32) {
    LAST_ERROR.store(code, Ordering::Relaxed);
}

pub(crate) fn read(selector: usize) -> isize {
    match selector {
        0 => 0x5742_4844, // WBHD
        1 => SPAWNED.load(Ordering::Relaxed) as isize,
        2 => SPAWN_FAILED.load(Ordering::Relaxed) as isize,
        3 => WORKER_STARTED.load(Ordering::Relaxed) as isize,
        4 => RECEIVER_VALID.load(Ordering::Relaxed) as isize,
        5 => RECEIVER_INVALID.load(Ordering::Relaxed) as isize,
        6 => SEND_COMPLETED.load(Ordering::Relaxed) as isize,
        7 => SEND_FAILED.load(Ordering::Relaxed) as isize,
        8 => REPLY_ACCEPTED.load(Ordering::Relaxed) as isize,
        9 => REPLY_REJECTED.load(Ordering::Relaxed) as isize,
        10 => LAST_ERROR.load(Ordering::Relaxed) as isize,
        _ => 0,
    }
}
