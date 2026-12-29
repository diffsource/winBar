//! Read-only, bounded Explorer-side counters for diagnosing unfamiliar taskbar templates.
//! An event costs one relaxed atomic increment. Queries do not traverse XAML or change state.

use std::sync::atomic::{AtomicI32, AtomicU32, Ordering};

static ADVISE_STATE: AtomicI32 = AtomicI32::new(-1); // pending, failed, succeeded
static ADVISE_HRESULT: AtomicI32 = AtomicI32::new(0);
static VISUAL_ADDED: AtomicU32 = AtomicU32::new(0);
static ICON_PANEL: AtomicU32 = AtomicU32::new(0);
static BUTTON_CANDIDATE: AtomicU32 = AtomicU32::new(0);
static STATE_GROUP: AtomicU32 = AtomicU32::new(0);
static TRACKED: AtomicU32 = AtomicU32::new(0);
static TRACKED_WITH_ID: AtomicU32 = AtomicU32::new(0);
static POINTER_ENTERED: AtomicU32 = AtomicU32::new(0);
static POINTER_PRESSED: AtomicU32 = AtomicU32::new(0);
static HANDLER_ATTACHED: AtomicU32 = AtomicU32::new(0);
static MOTION_ATTEMPT: AtomicU32 = AtomicU32::new(0);
static POLICY_DISABLED: AtomicU32 = AtomicU32::new(0);
static MOTION_FAILED: AtomicU32 = AtomicU32::new(0);
static MOTION_UNAVAILABLE: AtomicU32 = AtomicU32::new(0);
static STACK_DROP_QUEUED: AtomicU32 = AtomicU32::new(0);
static HANDLER_EVENT_FAILED: AtomicU32 = AtomicU32::new(0);
static HANDLER_BOX_FAILED: AtomicU32 = AtomicU32::new(0);
static HANDLER_ADD_FAILED: AtomicU32 = AtomicU32::new(0);
static FIRST_HANDLER_ADD_HRESULT: AtomicI32 = AtomicI32::new(0);
static LAST_HANDLER_ADD_HRESULT: AtomicI32 = AtomicI32::new(0);
static LAST_HANDLER_EVENT_HRESULT: AtomicI32 = AtomicI32::new(0);
static LAST_HANDLER_BOX_HRESULT: AtomicI32 = AtomicI32::new(0);

pub(crate) fn reset_advised() {
    ADVISE_STATE.store(-1, Ordering::Release);
    ADVISE_HRESULT.store(0, Ordering::Relaxed);
}

pub(crate) fn set_advised(result: windows_core::HRESULT) {
    ADVISE_HRESULT.store(result.0, Ordering::Relaxed);
    ADVISE_STATE.store(i32::from(result.0 >= 0), Ordering::Release);
}

macro_rules! event {
    ($name:ident, $counter:ident) => {
        pub(crate) fn $name() {
            $counter.fetch_add(1, Ordering::Relaxed);
        }
    };
}

event!(visual_added, VISUAL_ADDED);
event!(icon_panel_seen, ICON_PANEL);
event!(button_candidate, BUTTON_CANDIDATE);
event!(state_group_seen, STATE_GROUP);
event!(pointer_entered, POINTER_ENTERED);
event!(pointer_pressed, POINTER_PRESSED);
event!(handler_attached, HANDLER_ATTACHED);
event!(motion_attempt, MOTION_ATTEMPT);
event!(policy_disabled, POLICY_DISABLED);
event!(motion_failed, MOTION_FAILED);
event!(motion_unavailable, MOTION_UNAVAILABLE);
event!(drop_queued, STACK_DROP_QUEUED);

pub(crate) fn handler_event_failed(code: windows_core::HRESULT) {
    HANDLER_EVENT_FAILED.fetch_add(1, Ordering::Relaxed);
    LAST_HANDLER_EVENT_HRESULT.store(code.0, Ordering::Relaxed);
}

pub(crate) fn handler_box_failed(code: windows_core::HRESULT) {
    HANDLER_BOX_FAILED.fetch_add(1, Ordering::Relaxed);
    LAST_HANDLER_BOX_HRESULT.store(code.0, Ordering::Relaxed);
}

pub(crate) fn handler_add_failed(code: windows_core::HRESULT) {
    HANDLER_ADD_FAILED.fetch_add(1, Ordering::Relaxed);
    let _ = FIRST_HANDLER_ADD_HRESULT.compare_exchange(
        0,
        code.0,
        Ordering::Relaxed,
        Ordering::Relaxed,
    );
    LAST_HANDLER_ADD_HRESULT.store(code.0, Ordering::Relaxed);
}

pub(crate) fn set_tracked(pinned: usize, with_id: usize) {
    TRACKED.store(pinned.min(u32::MAX as usize) as u32, Ordering::Relaxed);
    TRACKED_WITH_ID.store(with_id.min(u32::MAX as usize) as u32, Ordering::Relaxed);
}

/// `MSG_DIAG` selectors. Unknown selectors return zero. Selector 0 detects older helpers.
pub(crate) fn read(selector: usize, dormant: bool) -> isize {
    match selector {
        0 => proto::DIAG_MAGIC as isize,
        1 => dormant as isize,
        2 => ADVISE_STATE.load(Ordering::Acquire) as isize,
        3 => VISUAL_ADDED.load(Ordering::Relaxed) as isize,
        4 => ICON_PANEL.load(Ordering::Relaxed) as isize,
        5 => BUTTON_CANDIDATE.load(Ordering::Relaxed) as isize,
        6 => STATE_GROUP.load(Ordering::Relaxed) as isize,
        7 => TRACKED.load(Ordering::Relaxed) as isize,
        8 => TRACKED_WITH_ID.load(Ordering::Relaxed) as isize,
        9 => POINTER_ENTERED.load(Ordering::Relaxed) as isize,
        10 => POINTER_PRESSED.load(Ordering::Relaxed) as isize,
        11 => HANDLER_ATTACHED.load(Ordering::Relaxed) as isize,
        12 => MOTION_ATTEMPT.load(Ordering::Relaxed) as isize,
        13 => POLICY_DISABLED.load(Ordering::Relaxed) as isize,
        14 => MOTION_FAILED.load(Ordering::Relaxed) as isize,
        15 => MOTION_UNAVAILABLE.load(Ordering::Relaxed) as isize,
        16 => STACK_DROP_QUEUED.load(Ordering::Relaxed) as isize,
        17 => ADVISE_HRESULT.load(Ordering::Relaxed) as isize,
        // These three selectors take STATE's mutex, so they still run through the panic guard.
        // The atomic selectors above remain readable after a callback made the helper dormant.
        18 => crate::guard(0, || crate::xaml::diagnostic_config().0 as isize),
        19 => crate::guard(0, || crate::xaml::diagnostic_config().1 as isize),
        20 => crate::guard(0, || crate::xaml::diagnostic_config().2 as isize),
        21 => HANDLER_EVENT_FAILED.load(Ordering::Relaxed) as isize,
        22 => HANDLER_BOX_FAILED.load(Ordering::Relaxed) as isize,
        23 => HANDLER_ADD_FAILED.load(Ordering::Relaxed) as isize,
        24 => FIRST_HANDLER_ADD_HRESULT.load(Ordering::Relaxed) as isize,
        25 => LAST_HANDLER_ADD_HRESULT.load(Ordering::Relaxed) as isize,
        26 => LAST_HANDLER_EVENT_HRESULT.load(Ordering::Relaxed) as isize,
        27 => LAST_HANDLER_BOX_HRESULT.load(Ordering::Relaxed) as isize,
        _ => 0,
    }
}
