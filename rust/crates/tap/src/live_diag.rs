//! Read-only, bounded counters for one taskbar app-folder drag diagnosis.
//! The hot path adds only relaxed atomic increments; no logging or background sampling.

use std::sync::atomic::{AtomicU32, Ordering};

static BEGIN_ACCEPTED: AtomicU32 = AtomicU32::new(0);
static BEGIN_REJECTED: AtomicU32 = AtomicU32::new(0);
static PRESS_SNAPSHOT_ATTEMPTED: AtomicU32 = AtomicU32::new(0);
static PRESS_SNAPSHOT_NONEMPTY: AtomicU32 = AtomicU32::new(0);
static MOTION_SAMPLED: AtomicU32 = AtomicU32::new(0);
static LIVE_MISSING: AtomicU32 = AtomicU32::new(0);
static LIVE_AMBIGUOUS: AtomicU32 = AtomicU32::new(0);
static LIVE_UNIQUE: AtomicU32 = AtomicU32::new(0);
static CANDIDATE_SET: AtomicU32 = AtomicU32::new(0);
static CANDIDATE_CLEARED: AtomicU32 = AtomicU32::new(0);
static DWELL_READY: AtomicU32 = AtomicU32::new(0);
static RELEASE_CALLED: AtomicU32 = AtomicU32::new(0);
static RELEASE_NO_DRAG: AtomicU32 = AtomicU32::new(0);
static RELEASE_KEY_DOWN: AtomicU32 = AtomicU32::new(0);
static RELEASE_NO_CURSOR: AtomicU32 = AtomicU32::new(0);
static RELEASE_WRONG_ROOT: AtomicU32 = AtomicU32::new(0);
static RELEASE_ENV_FAIL: AtomicU32 = AtomicU32::new(0);
static RELEASE_MOVED: AtomicU32 = AtomicU32::new(0);
static RELEASE_ENV_OK: AtomicU32 = AtomicU32::new(0);
static RELEASE_NO_INTENT: AtomicU32 = AtomicU32::new(0);
static RELEASE_INTENT: AtomicU32 = AtomicU32::new(0);
static DROP_QUEUED: AtomicU32 = AtomicU32::new(0);
static LIVE_QUERY_MAX_MS: AtomicU32 = AtomicU32::new(0);
static PRESS_SNAPSHOT_MAX_MS: AtomicU32 = AtomicU32::new(0);
static LIVE_X_CENTER_Y_OUTSIDE: AtomicU32 = AtomicU32::new(0);
static CANDIDATE_SWITCHED: AtomicU32 = AtomicU32::new(0);
static PRESS_HANDLER_REGISTERED: AtomicU32 = AtomicU32::new(0);
static PRESS_HANDLER_FAILED: AtomicU32 = AtomicU32::new(0);
static PRESS_CALLBACK_RAW: AtomicU32 = AtomicU32::new(0);
static PRESS_CALLBACK_RESOLVED: AtomicU32 = AtomicU32::new(0);
static PRESS_WITHOUT_APP_ID: AtomicU32 = AtomicU32::new(0);
static PRESS_WITHOUT_PRIMARY_DOWN: AtomicU32 = AtomicU32::new(0);
static PRESS_WITHOUT_RECEIVER: AtomicU32 = AtomicU32::new(0);

macro_rules! event {
    ($name:ident, $counter:ident) => {
        pub(crate) fn $name() {
            $counter.fetch_add(1, Ordering::Relaxed);
        }
    };
}

event!(begin_accepted, BEGIN_ACCEPTED);
event!(begin_rejected, BEGIN_REJECTED);
event!(press_snapshot_attempted, PRESS_SNAPSHOT_ATTEMPTED);
event!(press_snapshot_nonempty, PRESS_SNAPSHOT_NONEMPTY);
event!(motion_sampled, MOTION_SAMPLED);
event!(live_missing, LIVE_MISSING);
event!(live_ambiguous, LIVE_AMBIGUOUS);
event!(live_unique, LIVE_UNIQUE);
event!(candidate_set, CANDIDATE_SET);
event!(candidate_cleared, CANDIDATE_CLEARED);
event!(dwell_ready, DWELL_READY);
event!(release_called, RELEASE_CALLED);
event!(release_no_drag, RELEASE_NO_DRAG);
event!(release_key_down, RELEASE_KEY_DOWN);
event!(release_no_cursor, RELEASE_NO_CURSOR);
event!(release_wrong_root, RELEASE_WRONG_ROOT);
event!(release_env_fail, RELEASE_ENV_FAIL);
event!(release_moved, RELEASE_MOVED);
event!(release_env_ok, RELEASE_ENV_OK);
event!(release_no_intent, RELEASE_NO_INTENT);
event!(release_intent, RELEASE_INTENT);
event!(drop_queued, DROP_QUEUED);
event!(live_x_center_y_outside, LIVE_X_CENTER_Y_OUTSIDE);
event!(candidate_switched, CANDIDATE_SWITCHED);
event!(press_handler_registered, PRESS_HANDLER_REGISTERED);
event!(press_handler_failed, PRESS_HANDLER_FAILED);
event!(press_callback_raw, PRESS_CALLBACK_RAW);
event!(press_callback_resolved, PRESS_CALLBACK_RESOLVED);
event!(press_without_app_id, PRESS_WITHOUT_APP_ID);
event!(press_without_primary_down, PRESS_WITHOUT_PRIMARY_DOWN);
event!(press_without_receiver, PRESS_WITHOUT_RECEIVER);

pub(crate) fn record_live_query_ms(elapsed: u64) {
    LIVE_QUERY_MAX_MS.fetch_max(elapsed.min(u32::MAX as u64) as u32, Ordering::Relaxed);
}

pub(crate) fn record_press_snapshot_ms(elapsed: u64) {
    PRESS_SNAPSHOT_MAX_MS.fetch_max(elapsed.min(u32::MAX as u64) as u32, Ordering::Relaxed);
}

pub(crate) fn read(selector: usize, dormant: bool) -> isize {
    match selector {
        0 => proto::LIVE_DIAG_MAGIC as isize,
        1 => dormant as isize,
        2 => BEGIN_ACCEPTED.load(Ordering::Relaxed) as isize,
        3 => BEGIN_REJECTED.load(Ordering::Relaxed) as isize,
        4 => PRESS_SNAPSHOT_ATTEMPTED.load(Ordering::Relaxed) as isize,
        5 => PRESS_SNAPSHOT_NONEMPTY.load(Ordering::Relaxed) as isize,
        6 => MOTION_SAMPLED.load(Ordering::Relaxed) as isize,
        7 => LIVE_MISSING.load(Ordering::Relaxed) as isize,
        8 => LIVE_AMBIGUOUS.load(Ordering::Relaxed) as isize,
        9 => LIVE_UNIQUE.load(Ordering::Relaxed) as isize,
        10 => CANDIDATE_SET.load(Ordering::Relaxed) as isize,
        11 => CANDIDATE_CLEARED.load(Ordering::Relaxed) as isize,
        12 => DWELL_READY.load(Ordering::Relaxed) as isize,
        13 => RELEASE_CALLED.load(Ordering::Relaxed) as isize,
        14 => RELEASE_NO_DRAG.load(Ordering::Relaxed) as isize,
        15 => RELEASE_MOVED.load(Ordering::Relaxed) as isize,
        16 => RELEASE_ENV_OK.load(Ordering::Relaxed) as isize,
        17 => RELEASE_NO_INTENT.load(Ordering::Relaxed) as isize,
        18 => RELEASE_INTENT.load(Ordering::Relaxed) as isize,
        19 => DROP_QUEUED.load(Ordering::Relaxed) as isize,
        20 => crate::guard(0, || crate::xaml::diagnostic_create_enabled() as isize),
        21 => LIVE_QUERY_MAX_MS.load(Ordering::Relaxed) as isize,
        22 => PRESS_SNAPSHOT_MAX_MS.load(Ordering::Relaxed) as isize,
        23 => RELEASE_KEY_DOWN.load(Ordering::Relaxed) as isize,
        24 => RELEASE_NO_CURSOR.load(Ordering::Relaxed) as isize,
        25 => RELEASE_WRONG_ROOT.load(Ordering::Relaxed) as isize,
        26 => RELEASE_ENV_FAIL.load(Ordering::Relaxed) as isize,
        27 => LIVE_X_CENTER_Y_OUTSIDE.load(Ordering::Relaxed) as isize,
        28 => CANDIDATE_SWITCHED.load(Ordering::Relaxed) as isize,
        29 => PRESS_HANDLER_REGISTERED.load(Ordering::Relaxed) as isize,
        30 => PRESS_HANDLER_FAILED.load(Ordering::Relaxed) as isize,
        31 => PRESS_CALLBACK_RAW.load(Ordering::Relaxed) as isize,
        32 => PRESS_CALLBACK_RESOLVED.load(Ordering::Relaxed) as isize,
        33 => PRESS_WITHOUT_APP_ID.load(Ordering::Relaxed) as isize,
        34 => PRESS_WITHOUT_PRIMARY_DOWN.load(Ordering::Relaxed) as isize,
        35 => PRESS_WITHOUT_RECEIVER.load(Ordering::Relaxed) as isize,
        36 => crate::guard(0, || crate::xaml::diagnostic_pinned_count() as isize),
        37 => crate::guard(0, || crate::xaml::diagnostic_receiver_present() as isize),
        _ => 0,
    }
}
