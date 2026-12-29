//! Read-only, bounded counters for one taskbar app-folder drag diagnosis.
//! The hot path adds only relaxed atomic increments; no logging or background sampling.

use std::sync::atomic::{AtomicI32, AtomicU32, Ordering};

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
static PRESS_SOURCE_DX: AtomicI32 = AtomicI32::new(0);
static PRESS_SOURCE_DY: AtomicI32 = AtomicI32::new(0);
static PRESS_SOURCE_WIDTH: AtomicI32 = AtomicI32::new(0);
static PRESS_SOURCE_HEIGHT: AtomicI32 = AtomicI32::new(0);
static MOTION_NEAREST_DX: AtomicI32 = AtomicI32::new(0);
static MOTION_NEAREST_DY: AtomicI32 = AtomicI32::new(0);
static MOTION_NEAREST_WIDTH: AtomicI32 = AtomicI32::new(0);
static MOTION_NEAREST_HEIGHT: AtomicI32 = AtomicI32::new(0);
static RELEASE_NEAREST_DX: AtomicI32 = AtomicI32::new(0);
static RELEASE_NEAREST_DY: AtomicI32 = AtomicI32::new(0);
static RELEASE_NEAREST_WIDTH: AtomicI32 = AtomicI32::new(0);
static RELEASE_NEAREST_HEIGHT: AtomicI32 = AtomicI32::new(0);
static MOTION_ORIGINAL_CENTER: AtomicU32 = AtomicU32::new(0);
static RELEASE_ORIGINAL_CENTER: AtomicU32 = AtomicU32::new(0);
static NEAR_PREFILTER_NONEMPTY: AtomicU32 = AtomicU32::new(0);
static LAST_LIVE_PEER_COUNT: AtomicU32 = AtomicU32::new(0);
static PRESS_CURSOR_Y: AtomicI32 = AtomicI32::new(0);
static PRESS_SOURCE_TOP: AtomicI32 = AtomicI32::new(0);
static PRESS_SOURCE_BOTTOM: AtomicI32 = AtomicI32::new(0);
static RELEASE_CURSOR_Y: AtomicI32 = AtomicI32::new(0);
static RELEASE_NEAREST_TOP: AtomicI32 = AtomicI32::new(0);
static RELEASE_NEAREST_BOTTOM: AtomicI32 = AtomicI32::new(0);
static PEER_CALIBRATION_ATTEMPTED: AtomicU32 = AtomicU32::new(0);
static PEER_CALIBRATION_ACCEPTED: AtomicU32 = AtomicU32::new(0);
static PEER_CALIBRATION_REJECTED: AtomicU32 = AtomicU32::new(0);
static LAST_PEER_OFFSET_X: AtomicI32 = AtomicI32::new(0);
static LAST_PEER_OFFSET_Y: AtomicI32 = AtomicI32::new(0);
static TRANSLATED_SOURCE_PRESS_HIT: AtomicU32 = AtomicU32::new(0);
static DROP_SEND_SPAWNED: AtomicU32 = AtomicU32::new(0);
static DROP_SEND_SPAWN_FAILED: AtomicU32 = AtomicU32::new(0);
static DROP_SEND_WORKER_STARTED: AtomicU32 = AtomicU32::new(0);
static DROP_SEND_RECEIVER_VALID: AtomicU32 = AtomicU32::new(0);
static DROP_SEND_RECEIVER_INVALID: AtomicU32 = AtomicU32::new(0);
static DROP_SEND_COMPLETED: AtomicU32 = AtomicU32::new(0);
static DROP_SEND_FAILED: AtomicU32 = AtomicU32::new(0);
static DROP_SEND_REPLY_ACCEPTED: AtomicU32 = AtomicU32::new(0);
static DROP_SEND_REPLY_REJECTED: AtomicU32 = AtomicU32::new(0);
static DROP_SEND_LAST_ERROR: AtomicU32 = AtomicU32::new(0);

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
event!(motion_original_center, MOTION_ORIGINAL_CENTER);
event!(release_original_center, RELEASE_ORIGINAL_CENTER);
event!(near_prefilter_nonempty, NEAR_PREFILTER_NONEMPTY);
event!(drop_send_spawned, DROP_SEND_SPAWNED);
event!(drop_send_spawn_failed, DROP_SEND_SPAWN_FAILED);
event!(drop_send_worker_started, DROP_SEND_WORKER_STARTED);
event!(drop_send_receiver_valid, DROP_SEND_RECEIVER_VALID);
event!(drop_send_receiver_invalid, DROP_SEND_RECEIVER_INVALID);
event!(drop_send_completed, DROP_SEND_COMPLETED);
event!(drop_send_failed, DROP_SEND_FAILED);
event!(drop_send_reply_accepted, DROP_SEND_REPLY_ACCEPTED);
event!(drop_send_reply_rejected, DROP_SEND_REPLY_REJECTED);

pub(crate) fn drop_send_error(code: u32) {
    DROP_SEND_LAST_ERROR.store(code, Ordering::Relaxed);
}

pub(crate) fn record_press_source_geometry(dx: i32, dy: i32, width: i32, height: i32) {
    PRESS_SOURCE_DX.store(dx, Ordering::Relaxed);
    PRESS_SOURCE_DY.store(dy, Ordering::Relaxed);
    PRESS_SOURCE_WIDTH.store(width, Ordering::Relaxed);
    PRESS_SOURCE_HEIGHT.store(height, Ordering::Relaxed);
}

pub(crate) fn record_press_y(cursor: i32, top: i32, bottom: i32) {
    PRESS_CURSOR_Y.store(cursor, Ordering::Relaxed);
    PRESS_SOURCE_TOP.store(top, Ordering::Relaxed);
    PRESS_SOURCE_BOTTOM.store(bottom, Ordering::Relaxed);
}

pub(crate) fn record_peer_calibration(
    offset_x: i32,
    offset_y: i32,
    accepted: bool,
    source_hit: bool,
) {
    PEER_CALIBRATION_ATTEMPTED.fetch_add(1, Ordering::Relaxed);
    if accepted {
        PEER_CALIBRATION_ACCEPTED.fetch_add(1, Ordering::Relaxed);
    } else {
        PEER_CALIBRATION_REJECTED.fetch_add(1, Ordering::Relaxed);
    }
    LAST_PEER_OFFSET_X.store(offset_x, Ordering::Relaxed);
    LAST_PEER_OFFSET_Y.store(offset_y, Ordering::Relaxed);
    if source_hit {
        TRANSLATED_SOURCE_PRESS_HIT.fetch_add(1, Ordering::Relaxed);
    }
}

pub(crate) fn record_motion_nearest_geometry(dx: i32, dy: i32, width: i32, height: i32) {
    MOTION_NEAREST_DX.store(dx, Ordering::Relaxed);
    MOTION_NEAREST_DY.store(dy, Ordering::Relaxed);
    MOTION_NEAREST_WIDTH.store(width, Ordering::Relaxed);
    MOTION_NEAREST_HEIGHT.store(height, Ordering::Relaxed);
}

pub(crate) fn record_release_nearest_geometry(dx: i32, dy: i32, width: i32, height: i32) {
    RELEASE_NEAREST_DX.store(dx, Ordering::Relaxed);
    RELEASE_NEAREST_DY.store(dy, Ordering::Relaxed);
    RELEASE_NEAREST_WIDTH.store(width, Ordering::Relaxed);
    RELEASE_NEAREST_HEIGHT.store(height, Ordering::Relaxed);
}

pub(crate) fn record_release_y(cursor: i32, top: i32, bottom: i32) {
    RELEASE_CURSOR_Y.store(cursor, Ordering::Relaxed);
    RELEASE_NEAREST_TOP.store(top, Ordering::Relaxed);
    RELEASE_NEAREST_BOTTOM.store(bottom, Ordering::Relaxed);
}

pub(crate) fn record_live_peer_count(count: usize) {
    LAST_LIVE_PEER_COUNT.store(count.min(u32::MAX as usize) as u32, Ordering::Relaxed);
}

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
        38 => PRESS_SOURCE_DX.load(Ordering::Relaxed) as isize,
        39 => PRESS_SOURCE_DY.load(Ordering::Relaxed) as isize,
        40 => PRESS_SOURCE_WIDTH.load(Ordering::Relaxed) as isize,
        41 => PRESS_SOURCE_HEIGHT.load(Ordering::Relaxed) as isize,
        42 => MOTION_NEAREST_DX.load(Ordering::Relaxed) as isize,
        43 => MOTION_NEAREST_DY.load(Ordering::Relaxed) as isize,
        44 => MOTION_NEAREST_WIDTH.load(Ordering::Relaxed) as isize,
        45 => MOTION_NEAREST_HEIGHT.load(Ordering::Relaxed) as isize,
        46 => RELEASE_NEAREST_DX.load(Ordering::Relaxed) as isize,
        47 => RELEASE_NEAREST_DY.load(Ordering::Relaxed) as isize,
        48 => RELEASE_NEAREST_WIDTH.load(Ordering::Relaxed) as isize,
        49 => RELEASE_NEAREST_HEIGHT.load(Ordering::Relaxed) as isize,
        50 => MOTION_ORIGINAL_CENTER.load(Ordering::Relaxed) as isize,
        51 => RELEASE_ORIGINAL_CENTER.load(Ordering::Relaxed) as isize,
        52 => NEAR_PREFILTER_NONEMPTY.load(Ordering::Relaxed) as isize,
        53 => LAST_LIVE_PEER_COUNT.load(Ordering::Relaxed) as isize,
        54 => PRESS_CURSOR_Y.load(Ordering::Relaxed) as isize,
        55 => PRESS_SOURCE_TOP.load(Ordering::Relaxed) as isize,
        56 => PRESS_SOURCE_BOTTOM.load(Ordering::Relaxed) as isize,
        57 => RELEASE_CURSOR_Y.load(Ordering::Relaxed) as isize,
        58 => RELEASE_NEAREST_TOP.load(Ordering::Relaxed) as isize,
        59 => RELEASE_NEAREST_BOTTOM.load(Ordering::Relaxed) as isize,
        60 => PEER_CALIBRATION_ATTEMPTED.load(Ordering::Relaxed) as isize,
        61 => PEER_CALIBRATION_ACCEPTED.load(Ordering::Relaxed) as isize,
        62 => PEER_CALIBRATION_REJECTED.load(Ordering::Relaxed) as isize,
        63 => LAST_PEER_OFFSET_X.load(Ordering::Relaxed) as isize,
        64 => LAST_PEER_OFFSET_Y.load(Ordering::Relaxed) as isize,
        65 => TRANSLATED_SOURCE_PRESS_HIT.load(Ordering::Relaxed) as isize,
        66 => DROP_SEND_SPAWNED.load(Ordering::Relaxed) as isize,
        67 => DROP_SEND_SPAWN_FAILED.load(Ordering::Relaxed) as isize,
        68 => DROP_SEND_WORKER_STARTED.load(Ordering::Relaxed) as isize,
        69 => DROP_SEND_RECEIVER_VALID.load(Ordering::Relaxed) as isize,
        70 => DROP_SEND_RECEIVER_INVALID.load(Ordering::Relaxed) as isize,
        71 => DROP_SEND_COMPLETED.load(Ordering::Relaxed) as isize,
        72 => DROP_SEND_FAILED.load(Ordering::Relaxed) as isize,
        73 => DROP_SEND_REPLY_ACCEPTED.load(Ordering::Relaxed) as isize,
        74 => DROP_SEND_REPLY_REJECTED.load(Ordering::Relaxed) as isize,
        75 => DROP_SEND_LAST_ERROR.load(Ordering::Relaxed) as isize,
        _ => 0,
    }
}
