//! Taskbar motion: icon hover springs, the auto-hide entrance and wheel notches over app icons.
//! Everything here except `post_window_cycle` runs on a XAML UI thread.

use crate::bindings::Windows::UI::Composition::{
    CompositionObject, Compositor, ICompositor4, IKeyFrameAnimation,
    IVector3NaturalMotionAnimation, Visual,
};
use crate::bindings::Windows::UI::ViewManagement::UISettings;
use crate::bindings::Windows::UI::Xaml::Hosting::ElementCompositionPreview;
use crate::bindings::Windows::UI::Xaml::{FrameworkElement, IUIElement10, UIElement};
use crate::bindings::Windows::Win32::{
    COPYDATASTRUCT, IsWindow, SMTO_ABORTIFHUNG, SMTO_BLOCK, SendMessageTimeoutW,
};
use windows_core::{Interface, Result};
use windows_numerics::{Vector2, Vector3};
use windows_time::TimeSpan;

const WHEEL_DELTA: i32 = 120;
const WM_COPYDATA: u32 = 0x004A;

/// Per app button, UI thread only.
#[derive(Default)]
pub(crate) struct Motion {
    pub(crate) hovering: bool,
    drag_target: bool,
    prepared: bool,
    /// An unfamiliar Explorer template keeps its native behaviour.
    unavailable: bool,
    applied_mode: u32,
    original_scale: Vector3,
    original_center: Vector3,
    /// Precise wheels can send fractions of a notch.
    wheel_remainder: i32,
    last_wheel_ms: u64,
}

fn time(ms: i64) -> TimeSpan {
    TimeSpan {
        duration: ms * 10_000,
    }
}

fn animations_enabled() -> bool {
    // The filtered bindings have no constructor; activate the class directly.
    windows_core::factory::<UISettings, windows_core::imp::IGenericFactory>()
        .and_then(|f| f.ActivateInstance::<UISettings>())
        .and_then(|s| s.AnimationsEnabled())
        .unwrap_or(false)
}

/// Scale, spring damping and rise in pixels for a hover mode (1 magnify, 2 lift, 3 quick pop).
fn hover_curve(mode: u32, hovering: bool) -> (f32, f32, f32) {
    match (hovering, mode) {
        (false, _) => (1.0, 1.0, 0.0),
        (true, 1) => (1.24, 0.78, -4.0),
        (true, 2) => (1.11, 0.7, -9.0),
        _ => (1.18, 0.45, -4.0),
    }
}

/// Animates the icon panel after XAML layout. Explorer still owns the button position and its
/// running-state transitions.
pub(crate) fn hover(panel: &FrameworkElement, motion: &mut Motion, mode: u32, hovering: bool) {
    motion.hovering = hovering;
    if motion.unavailable || (mode != 0 && !hovering && !motion.prepared) {
        return;
    }
    if apply_hover(panel, motion, mode, hovering, false).is_err() {
        restore_hover(panel, motion);
        motion.unavailable = true;
    }
}

/// A folder drop target settles into place without the bounce of an icon hover. This is only
/// called when a drag enters or leaves an icon, so it does not add a frame loop to Explorer.
pub(crate) fn drag_target(panel: &FrameworkElement, motion: &mut Motion, mode: u32, active: bool) {
    if motion.drag_target == active || motion.unavailable {
        return;
    }
    motion.drag_target = active;
    if apply_hover(panel, motion, mode, motion.hovering, !active).is_err() {
        restore_hover(panel, motion);
        motion.unavailable = true;
    }
}

/// Leaving a button clears both hover and drop feedback in one animation. Retargeting twice here
/// would make the tile appear to hop after a drop.
pub(crate) fn leave(panel: &FrameworkElement, motion: &mut Motion, mode: u32) {
    motion.hovering = false;
    motion.drag_target = false;
    if motion.unavailable || !motion.prepared {
        return;
    }
    if apply_hover(panel, motion, mode, false, false).is_err() {
        restore_hover(panel, motion);
        motion.unavailable = true;
    }
}

/// A partially started Scale or Translation animation must not stay on an Explorer icon.
/// Each restore is independent because the failed channel may be unavailable on this template.
fn restore_hover(panel: &FrameworkElement, motion: &mut Motion) {
    if !motion.prepared {
        return;
    }
    if let Ok(element) = panel.cast::<UIElement>()
        && let Ok(visual) = ElementCompositionPreview::GetElementVisual(&element)
    {
        if let Ok(object) = visual.cast::<CompositionObject>() {
            let _ = object.StopAnimation("Scale");
            let _ = object.StopAnimation("Translation");
            if let Ok(properties) = object.Properties() {
                let _ = properties.InsertVector3("Translation", Vector3::zero());
            }
        }
        let _ = visual.SetScale(motion.original_scale);
        let _ = visual.SetCenterPoint(motion.original_center);
    }
    motion.prepared = false;
    motion.applied_mode = 0;
    motion.drag_target = false;
}

fn apply_hover(
    panel: &FrameworkElement,
    motion: &mut Motion,
    mode: u32,
    hovering: bool,
    settling: bool,
) -> Result<()> {
    let mode = if !animations_enabled() {
        0
    } else if motion.drag_target {
        4
    } else {
        mode
    };
    let element = panel.cast::<UIElement>()?;
    if mode != 0 {
        ElementCompositionPreview::SetIsTranslationEnabled(&element, true)?;
    }
    let visual = ElementCompositionPreview::GetElementVisual(&element)?;
    let object = visual.cast::<CompositionObject>()?;
    if mode == 0 {
        if !motion.prepared {
            return Ok(());
        }
        let _ = object.StopAnimation("Scale");
        if motion.applied_mode != 0 {
            let _ = object.StopAnimation("Translation");
            // A stopped animation keeps its value: a lifted icon would stay raised.
            if let Ok(properties) = object.Properties() {
                let _ = properties.InsertVector3("Translation", Vector3::new(0.0, 0.0, 0.0));
            }
        }
        visual.SetScale(motion.original_scale)?;
        visual.SetCenterPoint(motion.original_center)?;
        motion.prepared = false;
        motion.applied_mode = 0;
        return Ok(());
    }
    if !motion.prepared {
        motion.original_scale = visual.Scale()?;
        motion.original_center = visual.CenterPoint()?;
        motion.prepared = true;
    }
    let width = panel.ActualWidth()? as f32;
    let height = panel.ActualHeight()? as f32;
    visual.SetCenterPoint(Vector3::new(width / 2.0, height / 2.0, 0.0))?;
    let (scale, damping, rise) = if motion.drag_target {
        (1.12, 0.94, -2.0)
    } else {
        hover_curve(mode, hovering)
    };
    let damping = if settling { 0.94 } else { damping };
    let original = motion.original_scale;
    // Springs start from the current value and velocity, so moving quickly across icons
    // retargets smoothly. Quick pop gets its bounce from low damping; leaving never overshoots.
    let period = if settling || motion.drag_target {
        85
    } else if hovering {
        55
    } else {
        45
    };
    let compositor = object.Compositor()?;
    let target = Vector3::new(original.x * scale, original.y * scale, original.z);
    object.StartAnimation("Scale", &spring(&compositor, target, damping, period)?)?;
    let lift = Vector3::new(0.0, rise, 0.0);
    object.StartAnimation("Translation", &spring(&compositor, lift, damping, period)?)?;
    motion.applied_mode = mode;
    Ok(())
}

fn spring(
    compositor: &Compositor,
    value: Vector3,
    damping: f32,
    period_ms: i64,
) -> Result<crate::bindings::Windows::UI::Composition::CompositionAnimation> {
    let animation = compositor
        .cast::<ICompositor4>()?
        .CreateSpringVector3Animation()?;
    animation
        .cast::<IVector3NaturalMotionAnimation>()?
        .SetFinalValue(Some(value))?;
    animation.SetDampingRatio(damping)?;
    animation.SetPeriod(time(period_ms))?;
    animation.cast()
}

/// Start offset in pixels (rise and glide move) and start opacity factor of an entrance mode.
fn entrance_curve(mode: u32) -> (Option<f32>, f32) {
    match mode {
        1 => (Some(24.0), 0.45),
        3 => (Some(30.0), 0.20),
        _ => (None, 0.0),
    }
}

/// Animates the taskbar's XAML content as it slides in. Explorer owns the root's Offset for
/// layout; Translation is a separate post-layout channel, so our animation cannot snap it back.
pub(crate) fn entrance(element: &UIElement, mode: u32, duration_ms: u32) {
    if !animations_enabled() {
        return;
    }
    let mut started: (Option<Visual>, bool, bool) = (None, false, false);
    if start_entrance(element, mode, duration_ms, &mut started).is_err() {
        // Never leave a half-started effect on Explorer's root visual.
        if let (Some(visual), moved, faded) = started
            && let Ok(object) = visual.cast::<CompositionObject>()
        {
            if moved {
                let _ = object.StopAnimation("Translation");
                if let Ok(properties) = object.Properties() {
                    let _ = properties.InsertVector3("Translation", Vector3::zero());
                }
            }
            if faded {
                let _ = object.StopAnimation("Opacity");
            }
        }
    }
}

// shortcut: no scoped batch to release the finished animations; a finished key-frame animation
// leaves its final value, which equals the static one. Add the batch if a template shows drift.
fn start_entrance(
    element: &UIElement,
    mode: u32,
    duration_ms: u32,
    started: &mut (Option<Visual>, bool, bool),
) -> Result<()> {
    let content = element.cast::<IUIElement10>()?.XamlRoot()?.Content()?;
    let (offset, fade_from) = entrance_curve(mode);
    if offset.is_some() {
        ElementCompositionPreview::SetIsTranslationEnabled(&content, true)?;
    }
    let visual = ElementCompositionPreview::GetElementVisual(&content)?;
    started.0 = Some(visual.clone());
    let object = visual.cast::<CompositionObject>()?;
    let compositor = object.Compositor()?;
    let base = visual.Opacity()?;
    let easing = compositor
        .CreateCubicBezierEasingFunction(Vector2::new(0.18, 0.72), Vector2::new(0.24, 1.0))?;
    let duration = time(i64::from(duration_ms));
    if let Some(offset) = offset {
        let motion = compositor.CreateVector3KeyFrameAnimation()?;
        motion.InsertKeyFrame(0.0, Vector3::new(0.0, offset, 0.0))?;
        motion.InsertKeyFrameWithEasingFunction(1.0, Vector3::zero(), &easing)?;
        motion.cast::<IKeyFrameAnimation>()?.SetDuration(duration)?;
        object.StartAnimation("Translation", &motion)?;
        started.1 = true;
    }
    let opacity = compositor.CreateScalarKeyFrameAnimation()?;
    opacity.InsertKeyFrame(0.0, base * fade_from)?;
    opacity.InsertKeyFrameWithEasingFunction(1.0, base, &easing)?;
    opacity
        .cast::<IKeyFrameAnimation>()?
        .SetDuration(duration)?;
    object.StartAnimation("Opacity", &opacity)?;
    started.2 = true;
    Ok(())
}

/// Adds a wheel delta; returns the cycle step (+1 next, -1 previous) once a full notch is
/// reached, at most one step per 120 ms.
pub(crate) fn wheel_step(motion: &mut Motion, delta: i32, now_ms: u64) -> Option<i32> {
    motion.wheel_remainder = motion.wheel_remainder.saturating_add(delta);
    if motion.wheel_remainder.abs() < WHEEL_DELTA {
        return None;
    }
    let step = if motion.wheel_remainder > 0 { -1 } else { 1 };
    motion.wheel_remainder = 0;
    if now_ms.wrapping_sub(motion.last_wheel_ms) < 120 {
        return None;
    }
    motion.last_wheel_ms = now_ms;
    Some(step)
}

/// Sends the notch to the app off Explorer's XAML thread. The app enumerates windows only after
/// a real notch, never in the idle path.
pub(crate) fn post_window_cycle(receiver: isize, taskbar: isize, app_id: Vec<u16>, step: i32) {
    let wheel = proto::Wheel {
        taskbar: taskbar as u64,
        step,
        app_id,
    };
    if let Some(payload) = proto::encode_wheel(&wheel) {
        send_copy_data(receiver, Some(taskbar), proto::WBC1, payload);
    }
}

/// `WM_COPYDATA` to the app from a short-lived thread: a hung app must never block Explorer's UI.
/// `taskbar`, when given, must still exist at send time.
pub(crate) fn send_copy_data(
    receiver: isize,
    taskbar: Option<isize>,
    kind: usize,
    payload: Vec<u8>,
) {
    let is_drop = kind == proto::WBD1;
    let spawned = std::thread::Builder::new().spawn(move || {
        if is_drop {
            crate::live_diag::drop_send_worker_started();
        }
        let receiver = receiver as crate::bindings::Windows::Win32::HWND;
        let taskbar_gone = taskbar.is_some_and(|taskbar| {
            !unsafe { IsWindow(taskbar as crate::bindings::Windows::Win32::HWND) }.as_bool()
        });
        let receiver_valid = unsafe { IsWindow(receiver) }.as_bool();
        if is_drop {
            if receiver_valid {
                crate::live_diag::drop_send_receiver_valid();
            } else {
                crate::live_diag::drop_send_receiver_invalid();
            }
        }
        if !receiver_valid || taskbar_gone {
            return;
        }
        let data = COPYDATASTRUCT {
            dwData: kind,
            cbData: payload.len() as u32,
            lpData: payload.as_ptr() as *mut _,
        };
        let mut reply = 0;
        let sent = unsafe {
            SendMessageTimeoutW(
                receiver,
                WM_COPYDATA,
                0,
                &data as *const COPYDATASTRUCT as isize,
                (SMTO_ABORTIFHUNG | SMTO_BLOCK) as u32,
                300,
                &mut reply,
            )
        };
        if is_drop {
            if sent != 0 {
                crate::live_diag::drop_send_completed();
                if reply != 0 {
                    crate::live_diag::drop_send_reply_accepted();
                } else {
                    crate::live_diag::drop_send_reply_rejected();
                }
            } else {
                let code = std::io::Error::last_os_error().raw_os_error().unwrap_or(0) as u32;
                crate::live_diag::drop_send_error(code);
                crate::live_diag::drop_send_failed();
            }
        }
    });
    if is_drop {
        if spawned.is_ok() {
            crate::live_diag::drop_send_spawned();
        } else {
            crate::live_diag::drop_send_spawn_failed();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wheel_needs_a_full_notch_and_throttles() {
        let mut motion = Motion::default();
        assert_eq!(wheel_step(&mut motion, 60, 1_000), None);
        assert_eq!(wheel_step(&mut motion, 60, 1_000), Some(-1));
        assert_eq!(wheel_step(&mut motion, -120, 1_050), None);
        assert_eq!(wheel_step(&mut motion, -120, 1_200), Some(1));
    }

    #[test]
    fn curves_match_the_cpp_helper() {
        assert_eq!(hover_curve(2, true), (1.11, 0.7, -9.0));
        assert_eq!(hover_curve(3, false), (1.0, 1.0, 0.0));
        assert_eq!(entrance_curve(2), (None, 0.0));
        assert_eq!(entrance_curve(3), (Some(30.0), 0.20));
    }
}
