//! Read-only, bounded diagnostics for one app-folder drop reaching the winBar process.
//! No user paths, app identities, logging, timers, or background work.

use std::sync::atomic::{AtomicU32, Ordering};

const MAGIC: isize = 0x5742_4144; // WBAD

static COPY_PAYLOAD: AtomicU32 = AtomicU32::new(0);
static COPY_DECODED: AtomicU32 = AtomicU32::new(0);
static POSTED: AtomicU32 = AtomicU32::new(0);
static DISPATCHED: AtomicU32 = AtomicU32::new(0);
static ENGINE_PRESENT: AtomicU32 = AtomicU32::new(0);
static SETTINGS_ALLOWED: AtomicU32 = AtomicU32::new(0);
static BAR_MATCHED: AtomicU32 = AtomicU32::new(0);
static LAST_APP_COUNT: AtomicU32 = AtomicU32::new(0);
static IDS_RESOLVED: AtomicU32 = AtomicU32::new(0);
static MEMBERS_RESOLVED: AtomicU32 = AtomicU32::new(0);
static APPLY_ACCEPTED: AtomicU32 = AtomicU32::new(0);
static STACKS_SET: AtomicU32 = AtomicU32::new(0);
static SAVE_SUCCEEDED: AtomicU32 = AtomicU32::new(0);
static SAVE_FAILED: AtomicU32 = AtomicU32::new(0);
static SETTINGS_REJECTED: AtomicU32 = AtomicU32::new(0);
static BAR_MISSING: AtomicU32 = AtomicU32::new(0);
static IDS_MISSING: AtomicU32 = AtomicU32::new(0);
static MEMBERS_MISSING: AtomicU32 = AtomicU32::new(0);
static APPLY_REJECTED: AtomicU32 = AtomicU32::new(0);
static COPY_MESSAGE: AtomicU32 = AtomicU32::new(0);

macro_rules! event {
    ($name:ident, $counter:ident) => {
        pub(crate) fn $name() {
            $counter.fetch_add(1, Ordering::Relaxed);
        }
    };
}

event!(copy_payload, COPY_PAYLOAD);
event!(copy_decoded, COPY_DECODED);
event!(posted, POSTED);
event!(dispatched, DISPATCHED);
event!(engine_present, ENGINE_PRESENT);
event!(settings_allowed, SETTINGS_ALLOWED);
event!(bar_matched, BAR_MATCHED);
event!(ids_resolved, IDS_RESOLVED);
event!(members_resolved, MEMBERS_RESOLVED);
event!(apply_accepted, APPLY_ACCEPTED);
event!(stacks_set, STACKS_SET);
event!(save_succeeded, SAVE_SUCCEEDED);
event!(save_failed, SAVE_FAILED);
event!(settings_rejected, SETTINGS_REJECTED);
event!(bar_missing, BAR_MISSING);
event!(ids_missing, IDS_MISSING);
event!(members_missing, MEMBERS_MISSING);
event!(apply_rejected, APPLY_REJECTED);
event!(copy_message, COPY_MESSAGE);

pub(crate) fn app_count(count: usize) {
    LAST_APP_COUNT.store(count.min(u32::MAX as usize) as u32, Ordering::Relaxed);
}

pub(crate) fn read(selector: usize, group_count: usize) -> isize {
    let value = match selector {
        0 => return MAGIC,
        1 => &COPY_PAYLOAD,
        2 => &COPY_DECODED,
        3 => &POSTED,
        4 => &DISPATCHED,
        5 => &ENGINE_PRESENT,
        6 => &SETTINGS_ALLOWED,
        7 => &BAR_MATCHED,
        8 => &LAST_APP_COUNT,
        9 => &IDS_RESOLVED,
        10 => &MEMBERS_RESOLVED,
        11 => &APPLY_ACCEPTED,
        12 => &STACKS_SET,
        13 => &SAVE_SUCCEEDED,
        14 => &SAVE_FAILED,
        15 => return group_count.min(isize::MAX as usize) as isize,
        16 => &SETTINGS_REJECTED,
        17 => &BAR_MISSING,
        18 => &IDS_MISSING,
        19 => &MEMBERS_MISSING,
        20 => &APPLY_REJECTED,
        21 => &COPY_MESSAGE,
        _ => return 0,
    };
    value.load(Ordering::Relaxed) as isize
}
