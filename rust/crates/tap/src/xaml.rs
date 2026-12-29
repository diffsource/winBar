//! Taskbar XAML elements we track and change.
//!
//! Threading: each tracked element lives on its XAML UI thread and is only touched there,
//! through its `DispatcherQueue`. `STATE` holds configuration and the tracked lists; it is never
//! held across a XAML call, because XAML fires property callbacks synchronously.
//! Per-element state uses `try_lock`: a failed lock means we re-entered from our own change.

use crate::bindings::Windows::Foundation::Rect;
use crate::bindings::Windows::System::{DispatcherQueue, DispatcherQueueHandler};
use crate::bindings::Windows::UI::Color;
use crate::bindings::Windows::UI::Xaml::Automation::Peers::FrameworkElementAutomationPeer;
use crate::bindings::Windows::UI::Xaml::Controls::{Border, Grid, Panel};
use crate::bindings::Windows::UI::Xaml::Input::{PointerEventHandler, PointerRoutedEventArgs};
use crate::bindings::Windows::UI::Xaml::Media::{
    AcrylicBackgroundSource, AcrylicBrush, Brush, IAcrylicBrushFactory, SolidColorBrush,
    VisualTreeHelper, XamlCompositionBrushBase,
};
use crate::bindings::Windows::UI::Xaml::Shapes::Shape;
use crate::bindings::Windows::UI::Xaml::{
    DependencyObject, DependencyPropertyChangedCallback, FrameworkElement, IDependencyObject2,
    IUIElement10, RoutedEvent, UIElement, Visibility, VisualStateGroup, VisualStateManager,
};
use crate::bindings::Windows::Win32::{
    FindWindowExW, FindWindowW, GetClassNameW, GetCursorPos, GetTickCount64, GetWindowRect, HWND,
    IXamlDiagnostics, InstanceHandle, IsWindow, LPARAM, LRESULT, MONITOR_DEFAULTTONEAREST,
    MONITOR_DEFAULTTONULL, MonitorFromPoint, MonitorFromWindow, POINT, PostMessageW, PtInRect,
    RECT, VisualElement, WPARAM,
};
use crate::motion::{self, Motion};
use crate::stacks::{self, Stack};
use crate::{guard, lock, wide};
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::ThreadId;
use windows_core::{BSTR, IInspectable, Interface, PCWSTR, Weak};

const VISIBLE: Visibility = Visibility(0);
const COLLAPSED: Visibility = Visibility(1);
const AMBIGUOUS: isize = -1;
const DRAG_SNAPSHOT_THRESHOLD: i64 = 8 * 8;
const DRAG_SNAPSHOT_LIMIT: usize = 64;
const PRESS_SNAPSHOT_LIMIT: usize = 32;
const DRAG_SAMPLE_INTERVAL_MS: u64 = 32;
const MAX_DRAG_ROOT_WATCHES: usize = 16;
const STACK_DROP_DWELL_MS: u64 = 180;

/// Tray parts by XAML type and name (Windows 11 24H2+ tree). `bit` is the `proto::MSG_TRAY` mask bit.
const PARTS: [(&str, &str, u32); 6] = [
    (
        "SystemTray.OmniButton",
        "NotificationCenterButton",
        proto::TRAY_CLOCK,
    ),
    (
        "SystemTray.OmniButton",
        "ControlCenterButton",
        proto::TRAY_QUICK_SETTINGS,
    ),
    (
        "SystemTray.NotificationAreaIcons",
        "NotificationAreaIcons",
        proto::TRAY_ICONS,
    ),
    ("SystemTray.Stack", "NotifyIconStack", proto::TRAY_ICONS),
    (
        "SystemTray.Stack",
        "NonActivatableStack",
        proto::TRAY_LANGUAGE,
    ),
    ("SystemTray.SystemTrayFrame", "", proto::TRAY_ALL),
];

#[derive(Clone, Copy, Default, PartialEq)]
struct Config {
    taskbar: isize,
    hide_background: bool,
    tray_mask: u32,
    hide_pinned: bool,
    keep_pinned: u32,
    accent_state: u32,
    accent_color: u32,
    /// Four positional stacks, see `proto::MSG_STACKS`; already sanitized.
    stack_ranges: u64,
    /// Enabled AppId groups (`State::groups`), bits 0..=3.
    identity_mask: u32,
    /// Alt: show every stack member.
    reveal_stacks: bool,
    /// The pointer is on this taskbar, so a hovered positional stack may expand.
    pointer_on_bar: bool,
    /// Fold stacks; cleared when the taskbar has room for all members.
    collapse_stacks: bool,
}

/// The positional stack the pointer opened; it stays expanded until the app reports the pointer left.
struct Hovered {
    slot: u32,
    parent: usize,
    root: usize,
}

/// Explorer's own icon drag, observed from press to release without capturing the pointer.
struct Drag {
    source: Vec<u16>,
    bar: isize,
    root: usize,
    from_folder_tile: bool,
    start: POINT,
    started: u64,
    last_target: Vec<u16>,
    last_target_ms: u64,
    last_target_point: Option<POINT>,
    entered_center_since: u64,
    entered_center_point: Option<POINT>,
    snapshot_tried: bool,
    snapshot: Vec<(Vec<u16>, RECT)>,
    candidate: Vec<u16>,
    candidate_since: u64,
    last_sample_ms: u64,
}

struct RootDragWatch {
    root: usize,
    content: Arc<UiWeak<UIElement>>,
    moved: bool,
    released: bool,
}

struct State {
    global: Config,
    monitors: Vec<Config>,
    /// XAML root identity to owning taskbar HWND, or `AMBIGUOUS`.
    owners: Vec<(usize, isize)>,
    items: Vec<Arc<Item>>,
    pinned: Vec<Arc<Pinned>>,
    /// Icon hover motion: 0 off, 1 magnify, 2 lift, 3 quick pop.
    hover_mode: u32,
    wheel_cycle: bool,
    /// AppStacks.Enabled, carried separately from folder count so an empty setup can create one.
    can_create_folder: bool,
    /// App window that receives stack hover, drops (`proto::WBD1`) and wheel notches (`proto::WBC1`), or 0.
    receiver: isize,
    /// AppId groups from `proto::WBS1`; empty until the app sends them.
    groups: Vec<proto::StackGroup>,
    hovered: Option<Hovered>,
    drag: Option<Drag>,
    /// One handled-too move/release observer per XAML root. Weak references do not retain roots.
    drag_roots: Vec<RootDragWatch>,
}

static STATE: Mutex<State> = Mutex::new(State {
    // Keep Explorer's own background until the app sends its look: no transparent flash.
    global: Config {
        taskbar: 0,
        hide_background: false,
        tray_mask: 0,
        hide_pinned: false,
        keep_pinned: 0,
        accent_state: 0,
        accent_color: 0,
        stack_ranges: 0,
        identity_mask: 0,
        reveal_stacks: false,
        pointer_on_bar: true,
        collapse_stacks: false,
    },
    monitors: Vec::new(),
    owners: Vec::new(),
    items: Vec::new(),
    pinned: Vec::new(),
    hover_mode: 0,
    wheel_cycle: false,
    can_create_folder: false,
    receiver: 0,
    groups: Vec::new(),
    hovered: None,
    drag: None,
    drag_roots: Vec::new(),
});

impl State {
    fn owner(&self, root: usize) -> isize {
        match self.owners.iter().find(|(r, _)| *r == root) {
            Some(&(_, owner)) if root != 0 && owner != AMBIGUOUS => owner,
            _ => 0,
        }
    }

    /// Unresolved or ambiguous elements use the global configuration.
    fn config(&self, root: usize) -> Config {
        let owner = self.owner(root);
        if owner == 0 {
            return self.global;
        }
        self.monitors
            .iter()
            .find(|c| c.taskbar == owner)
            .copied()
            .unwrap_or(self.global)
    }

    /// Forgets the hovered stack; returns the leave notice to post once the lock is released.
    fn take_hover(&mut self) -> Option<StackHover> {
        let hovered = self.hovered.take()?;
        Some(StackHover {
            receiver: self.receiver,
            taskbar: self.owner(hovered.root),
            slot: hovered.slot,
        })
    }
}

/// A `proto::MSG_STACK_HOVER` notice for the app.
struct StackHover {
    receiver: isize,
    taskbar: isize,
    slot: u32,
}

impl StackHover {
    fn post(&self, entered: bool, clicked: bool) {
        if self.receiver != 0 && self.slot < 4 {
            unsafe {
                let _ = PostMessageW(
                    self.receiver as HWND,
                    proto::MSG_STACK_HOVER,
                    self.taskbar as usize,
                    proto::stack_hover(self.slot, entered, clicked),
                );
            }
        }
    }
}

/// Weak reference usable only on the thread that created it (its XAML UI thread).
struct UiWeak<T: Interface> {
    weak: Weak<T>,
    thread: ThreadId,
}

// SAFETY: the weak reference is only resolved on its own thread (checked in `get`); elsewhere
// it is only moved or dropped, which the C++ helper also does with the same objects.
unsafe impl<T: Interface> Send for UiWeak<T> {}
unsafe impl<T: Interface> Sync for UiWeak<T> {}

impl<T: Interface> UiWeak<T> {
    fn new(object: &T) -> Option<Self> {
        Some(Self {
            weak: object.downgrade().ok()?,
            thread: std::thread::current().id(),
        })
    }

    fn get(&self) -> Option<T> {
        if std::thread::current().id() != self.thread {
            return None;
        }
        self.weak.upgrade()
    }
}

/// Taskbar background rectangle (`bit == 0`) or a tray part.
struct Item {
    handle: InstanceHandle,
    element: UiWeak<UIElement>,
    queue: DispatcherQueue,
    bit: u32,
    root: usize,
    background_fill: bool,
    entrance_generation: AtomicU64,
    ui: Mutex<ItemUi>,
}

#[derive(Default)]
struct ItemUi {
    original_fill: Option<Brush>,
    applied_fill: Option<Brush>,
    applied_color: u32,
    applied_state: u32,
    /// We changed opacity or visibility and must restore it. Without this flag an idle helper
    /// would fight the C++ helper if both end up loaded in one Explorer.
    changed: bool,
}

/// A taskbar app button, tracked even when a Windows template omits `IconPanel` or its state group.
struct Pinned {
    handle: InstanceHandle,
    button_identity: usize,
    panel_quality: u8,
    button: UiWeak<FrameworkElement>,
    panel: UiWeak<FrameworkElement>,
    states: Option<UiWeak<VisualStateGroup>>,
    parent: usize,
    queue: DispatcherQueue,
    root: usize,
    /// Taskbar AppId without the `Appid: ` prefix, stable across reorder and open/close; empty
    /// when the button has none.
    app_id: Vec<u16>,
    /// Stack slot from the last `apply_pinned`, -1 for none. Read by the pointer handlers.
    stack: AtomicI32,
    /// Explorer can route a move to both the folder tile and the button: one shared throttle.
    last_stack_move_ms: AtomicU64,
    /// Only a primary press on the tile itself may open its folder on release.
    tile_pressed: AtomicBool,
    ui: Mutex<PinnedUi>,
    motion: Mutex<Motion>,
}

/// UI thread only.
#[derive(Default)]
struct PinnedUi {
    hidden_by_us: bool,
    /// Count badge or folder tile on the anchor's `IconPanel`.
    badge: Option<UiWeak<Border>>,
    /// The badge is a folder tile (identity stack) rather than a count.
    folder_tile: bool,
}

impl Pinned {
    fn stack_slot(&self) -> Option<u32> {
        u32::try_from(self.stack.load(Ordering::Relaxed)).ok()
    }

    /// Hover notice for this button's stack, or `None` outside a stack.
    fn stack_hover(&self) -> Option<StackHover> {
        let slot = self.stack_slot()?;
        let state = lock(&STATE);
        Some(StackHover {
            receiver: state.receiver,
            taskbar: state.owner(self.root),
            slot,
        })
    }
}

fn set_visibility(button: &FrameworkElement, visibility: Visibility) -> windows_core::Result<()> {
    button.cast::<UIElement>()?.SetVisibility(visibility)
}

fn identity<T: Interface>(object: &T) -> usize {
    object.as_raw() as usize
}

fn equals(text: &BSTR, expected: &str) -> bool {
    text.iter().copied().eq(expected.encode_utf16())
}

fn class_name(object: &DependencyObject) -> String {
    object
        .cast::<IInspectable>()
        .and_then(|o| o.GetRuntimeClassName())
        .map(|n| n.to_string_lossy())
        .unwrap_or_default()
}

fn parent(object: &DependencyObject) -> Option<DependencyObject> {
    VisualTreeHelper::GetParent(object).ok()
}

fn root_identity(element: &UIElement) -> usize {
    element
        .cast::<IUIElement10>()
        .and_then(|e| e.XamlRoot())
        .map(|root| identity(&root))
        .unwrap_or(0)
}

fn enqueue(queue: &DispatcherQueue, work: impl Fn() + Send + Sync + 'static) {
    let _ = queue.TryEnqueue(&DispatcherQueueHandler::new(move || guard((), &work)));
}

fn taskbars() -> Vec<HWND> {
    let primary = wide("Shell_TrayWnd");
    let secondary = wide("Shell_SecondaryTrayWnd");
    let mut bars = Vec::new();
    unsafe {
        let main = FindWindowW(PCWSTR(primary.as_ptr()), PCWSTR::null());
        if !main.is_null() {
            bars.push(main);
        }
        let mut next: HWND = core::ptr::null_mut();
        loop {
            next = FindWindowExW(
                core::ptr::null_mut(),
                next,
                PCWSTR(secondary.as_ptr()),
                PCWSTR::null(),
            );
            if next.is_null() {
                break;
            }
            bars.push(next);
        }
    }
    bars
}

fn is_taskbar(bar: HWND) -> bool {
    let mut name = [0u16; 64];
    let length = unsafe { GetClassNameW(bar, windows_core::PWSTR(name.as_mut_ptr()), 64) };
    let name = name.get(..length.max(0) as usize).unwrap_or_default();
    unsafe { IsWindow(bar) }.as_bool()
        && (name.iter().copied().eq("Shell_TrayWnd".encode_utf16())
            || name
                .iter()
                .copied()
                .eq("Shell_SecondaryTrayWnd".encode_utf16()))
}

fn usable(rect: &Rect) -> bool {
    [rect.x, rect.y, rect.width, rect.height]
        .iter()
        .all(|v| v.is_finite())
        && rect.width > 0.0
        && rect.height > 0.0
        && rect.x.abs() < 100_000.0
        && rect.y.abs() < 100_000.0
}

/// Taskbar HWND whose window contains the element, 0 if unknown, `AMBIGUOUS` if several do.
/// UI thread only. A peer can be missing on internal Windows controls.
fn owner_from_element(element: &UIElement) -> isize {
    let mut current = element.cast::<DependencyObject>().ok();
    for _ in 0..8 {
        let Some(object) = current else { break };
        if let Ok(framework) = object.cast::<UIElement>()
            && let Ok(peer) = FrameworkElementAutomationPeer::CreatePeerForElement(&framework)
            && let Ok(rect) = peer.GetBoundingRectangle()
            && usable(&rect)
        {
            let center = POINT {
                x: (rect.x + rect.width / 2.0) as i32,
                y: (rect.y + rect.height / 2.0) as i32,
            };
            let mut found = 0isize;
            for bar in taskbars() {
                let mut bounds = RECT::default();
                if unsafe {
                    GetWindowRect(bar, &mut bounds).as_bool() && PtInRect(&bounds, center).as_bool()
                } {
                    found = if found == 0 { bar as isize } else { AMBIGUOUS };
                }
            }
            if found != 0 {
                return found;
            }
        }
        current = parent(&object);
    }
    0
}

/// Returns true when the mapping changed, so items of this root must be refreshed.
fn remember_owner(root: usize, owner: isize) -> bool {
    if root == 0 || owner == 0 {
        return false;
    }
    let mut state = lock(&STATE);
    match state.owners.iter_mut().find(|(r, _)| *r == root) {
        None => {
            state.owners.push((root, owner));
            true
        }
        Some((_, known)) if *known == owner || *known == AMBIGUOUS => false,
        Some((_, known)) => {
            *known = AMBIGUOUS;
            true
        }
    }
}

fn refresh(root: Option<usize>) {
    let (items, pinned) = {
        let state = lock(&STATE);
        let wanted = |r: usize| root.is_none_or(|root| root == r);
        let items: Vec<_> = state
            .items
            .iter()
            .filter(|i| wanted(i.root))
            .cloned()
            .collect();
        let pinned: Vec<_> = state
            .pinned
            .iter()
            .filter(|p| wanted(p.root))
            .cloned()
            .collect();
        (items, pinned)
    };
    for item in items {
        let queue = item.queue.clone();
        enqueue(&queue, move || apply_item(&item));
    }
    for button in pinned {
        let queue = button.queue.clone();
        enqueue(&queue, move || apply_pinned(&button));
    }
}

fn refresh_pinned() {
    let pinned = lock(&STATE).pinned.clone();
    for button in pinned {
        let queue = button.queue.clone();
        enqueue(&queue, move || apply_pinned(&button));
    }
}

/// XAML brushes from Explorer's own factories. AcrylicBrush is composable: create it with no outer object.
fn new_acrylic() -> windows_core::Result<AcrylicBrush> {
    let factory = windows_core::factory::<AcrylicBrush, IAcrylicBrushFactory>()?;
    let mut inner = core::ptr::null_mut();
    let mut result = core::ptr::null_mut();
    unsafe {
        (factory.vtable().CreateInstance)(
            factory.as_raw(),
            core::ptr::null_mut(),
            &mut inner,
            &mut result,
        )
        .ok()?;
        if !inner.is_null() {
            drop(IInspectable::from_raw(inner));
        }
        Ok(AcrylicBrush::from_raw(result))
    }
}

fn tint(abgr: u32) -> Color {
    Color {
        a: 255,
        r: abgr as u8,
        g: (abgr >> 8) as u8,
        b: (abgr >> 16) as u8,
    }
}

/// Runs on the element's UI thread. One system brush on the existing rectangle: no window, timer or surface.
fn apply_item(item: &Item) {
    let Some(element) = item.element.get() else {
        return;
    };
    let Ok(mut ui) = item.ui.try_lock() else {
        return;
    };
    let config = lock(&STATE).config(item.root);
    let _ = apply_item_ui(item, &element, &mut ui, config);
}

fn apply_item_ui(
    item: &Item,
    element: &UIElement,
    ui: &mut ItemUi,
    config: Config,
) -> windows_core::Result<()> {
    if item.bit != 0 {
        // Tray parts: only touched while hidden, so Explorer's own visibility stays as is otherwise.
        // Explorer re-shows parts on its own (new icons, theme or DPI changes): collapse them again.
        if config.tray_mask & item.bit != 0 {
            // Only parts we collapsed come back: Explorer hides an empty language or overflow stack.
            if element.Visibility()? != COLLAPSED {
                element.SetVisibility(COLLAPSED)?;
                ui.changed = true;
            }
        } else if ui.changed {
            ui.changed = false;
            element.SetVisibility(VISIBLE)?;
        }
        return Ok(());
    }
    let custom_fill =
        config.hide_background && item.background_fill && (2..=4).contains(&config.accent_state);
    if item.background_fill {
        let shape = element.cast::<Shape>()?;
        let current = shape.Fill().ok();
        let ours = ui.applied_fill.is_some() && current == ui.applied_fill;
        if custom_fill {
            if !ours {
                ui.original_fill = current.clone();
            }
            let color = config.accent_color;
            let tint = tint(color);
            let opacity = f64::from((color >> 24) as u8) / 255.0;
            if config.accent_state == 3 || config.accent_state == 4 {
                let existing = ui
                    .applied_fill
                    .as_ref()
                    .and_then(|b| b.cast::<AcrylicBrush>().ok());
                let created = existing.is_none();
                let brush = match existing {
                    Some(brush) => brush,
                    None => {
                        let brush = new_acrylic()?;
                        brush.SetBackgroundSource(AcrylicBackgroundSource(0))?; // Backdrop
                        ui.applied_fill = Some(brush.cast()?);
                        brush
                    }
                };
                if created
                    || ui.applied_color != color
                    || ui.applied_state != config.accent_state
                    || !ours
                {
                    let mut fallback = tint;
                    if config.accent_state == 3 {
                        // Keep Blur visibly softer when Windows replaces acrylic with its fallback color.
                        fallback.r = ((u32::from(tint.r) * 55 + 170 * 45) / 100) as u8;
                        fallback.g = ((u32::from(tint.g) * 55 + 188 * 45) / 100) as u8;
                        fallback.b = ((u32::from(tint.b) * 55 + 208 * 45) / 100) as u8;
                    }
                    brush.SetTintColor(tint)?;
                    brush
                        .cast::<XamlCompositionBrushBase>()?
                        .SetFallbackColor(fallback)?;
                    brush.SetTintOpacity(if config.accent_state == 3 { 0.12 } else { 0.65 })?;
                    brush.cast::<Brush>()?.SetOpacity(opacity)?;
                }
            } else {
                let existing = ui
                    .applied_fill
                    .as_ref()
                    .and_then(|b| b.cast::<SolidColorBrush>().ok());
                let created = existing.is_none();
                let brush = match existing {
                    Some(brush) => brush,
                    None => {
                        let brush = SolidColorBrush::new()?;
                        ui.applied_fill = Some(brush.cast()?);
                        brush
                    }
                };
                if created || ui.applied_color != color || !ours {
                    brush.SetColor(tint)?;
                    brush.cast::<Brush>()?.SetOpacity(opacity)?;
                }
            }
            ui.applied_color = color;
            ui.applied_state = config.accent_state;
            if current != ui.applied_fill {
                shape.SetFill(ui.applied_fill.as_ref())?;
            }
        } else if ours {
            shape.SetFill(ui.original_fill.as_ref())?;
            ui.applied_fill = None;
        }
    }
    let opacity = if !custom_fill && config.hide_background {
        0.0
    } else {
        1.0
    };
    if opacity != 1.0 || ui.changed {
        if element.Opacity()? != opacity {
            element.SetOpacity(opacity)?;
        }
        ui.changed = opacity != 1.0;
    }
    Ok(())
}

/// `RunningIndicatorStates` reports `NoRunningIndicator` for pinned apps with no window. Unknown
/// states stay visible, so a Windows update cannot hide running apps.
fn pinned_only(states: &VisualStateGroup) -> bool {
    states
        .CurrentState()
        .and_then(|state| state.Name())
        .is_ok_and(|name| name == "NoRunningIndicator")
}

fn apply_pinned(item: &Arc<Pinned>) {
    let Some(button) = item.button.get() else {
        return;
    };
    let states = item.states.as_ref().and_then(UiWeak::get);
    // A button still being created has no running state yet (C++ returns here too).
    if states
        .as_ref()
        .is_some_and(|states| states.CurrentState().is_err())
    {
        return;
    }
    let Ok(mut ui) = item.ui.try_lock() else {
        return;
    };
    let (config, groups, hovered, siblings) = {
        let state = lock(&STATE);
        let config = state.config(item.root);
        let groups = if config.identity_mask != 0 {
            state.groups.clone()
        } else {
            Vec::new()
        };
        let siblings: Vec<_> = if (config.hide_pinned && config.keep_pinned > 0)
            || config.stack_ranges != 0
            || config.identity_mask != 0
        {
            state
                .pinned
                .iter()
                .filter(|p| p.parent == item.parent)
                .cloned()
                .collect()
        } else {
            Vec::new()
        };
        let hovered = state.hovered.as_ref().map(|h| (h.slot, h.parent));
        (config, groups, hovered, siblings)
    };
    let pinned_only = states.as_ref().is_some_and(pinned_only);
    let (position, pinned_before) = position_in_row(&button, &siblings);
    // A provisional button-level observer cannot host the folder tile. Keep all members
    // accessible until every button in this row has a real Grid panel for its badge.
    let stack_panels_ready = siblings.iter().all(|sibling| sibling.panel_quality > 0);
    let mut stack = position
        .filter(|_| config.collapse_stacks && stack_panels_ready)
        .and_then(|position| stacks::stack_for_position(position, config.stack_ranges));
    if config.collapse_stacks
        && stack_panels_ready
        && config.identity_mask != 0
        && !item.app_id.is_empty()
    {
        let present: Vec<&[u16]> = siblings
            .iter()
            .filter(|s| s.button.get().is_some())
            .map(|s| s.app_id.as_slice())
            .collect();
        if let Some(identity) =
            stacks::identity_stack(&groups, config.identity_mask, &item.app_id, &present)
        {
            stack = Some(identity);
        }
    }
    item.stack
        .store(stack.map_or(-1, |s| s.slot as i32), Ordering::Relaxed);
    // Identity stacks open their compact folder popup on hover. Alt still reveals native buttons
    // for keyboard users and as a safe fallback.
    let expanded = config.reveal_stacks
        || stack.is_some_and(|s| {
            !s.identity && config.pointer_on_bar && hovered == Some((s.slot, item.parent))
        });
    let on_demand = config.hide_pinned && pinned_only && pinned_before >= config.keep_pinned;
    let should_hide = stacks::should_hide(on_demand, pinned_only, stack, expanded);
    // The badge is part of the native icon panel, so it needs no separate window or timer.
    let _ = update_badge(item, &mut ui, stack, expanded, &groups);
    // By the button's real visibility, as C++: Explorer may collapse a button itself (then it is not
    // ours to show) or show one we hid (then it is collapsed again).
    let visible = button
        .cast::<UIElement>()
        .and_then(|e| e.Visibility())
        .is_ok_and(|v| v == VISIBLE);
    if should_hide && visible {
        hover(item, Some(false));
        if set_visibility(&button, COLLAPSED).is_ok() {
            ui.hidden_by_us = true;
        }
    } else if !should_hide && ui.hidden_by_us {
        ui.hidden_by_us = false;
        let _ = set_visibility(&button, VISIBLE);
    }
}

/// Tracked buttons left of `button` in visual order (`None` if it is not in its parent), and how
/// many of them are pinned-only.
fn position_in_row(button: &FrameworkElement, siblings: &[Arc<Pinned>]) -> (Option<u32>, u32) {
    let mut position = 0;
    let mut before = 0;
    if siblings.is_empty() {
        return (None, 0);
    }
    let Some(panel) = button
        .cast::<DependencyObject>()
        .ok()
        .as_ref()
        .and_then(parent)
    else {
        return (None, 0);
    };
    let count = VisualTreeHelper::GetChildrenCount(&panel).unwrap_or(0);
    for index in 0..count {
        let Ok(child) =
            VisualTreeHelper::GetChild(&panel, index).and_then(|c| c.cast::<FrameworkElement>())
        else {
            continue;
        };
        if child == *button {
            return (Some(position), before);
        }
        let Some(sibling) = siblings
            .iter()
            .find(|s| s.button.get().as_ref() == Some(&child))
        else {
            continue;
        };
        position += 1;
        if sibling
            .states
            .as_ref()
            .and_then(UiWeak::get)
            .is_some_and(|states| pinned_only(&states))
        {
            before += 1;
        }
    }
    (None, before)
}

/// Shows, updates or hides the count badge or folder tile on a stack anchor.
fn update_badge(
    item: &Arc<Pinned>,
    ui: &mut PinnedUi,
    stack: Option<Stack>,
    expanded: bool,
    groups: &[proto::StackGroup],
) -> windows_core::Result<()> {
    let anchor = stack.filter(|s| s.anchor);
    let mut badge = ui.badge.as_ref().and_then(UiWeak::get);
    if let (Some(old), Some(anchor)) = (&badge, anchor)
        && ui.folder_tile != anchor.identity
    {
        if let Some(panel) = item.panel.get() {
            let children = panel.cast::<Panel>()?.Children()?;
            let mut index = 0;
            if children.IndexOf(&old.cast::<UIElement>()?, &mut index)? {
                children.RemoveAt(index)?;
            }
        }
        badge = None;
        ui.badge = None;
    }
    if badge.is_none()
        && let Some(anchor) = anchor
        && let Some(panel) = item.panel.get()
        && panel.cast::<Grid>().is_ok()
        && let Ok(panel) = panel.cast::<Panel>()
    {
        let created = stacks::build_badge(anchor.identity)?;
        if anchor.identity {
            watch_folder_tile(&created.cast()?, item);
        }
        panel.Children()?.Append(&created.cast::<UIElement>()?)?;
        ui.badge = UiWeak::new(&created);
        ui.folder_tile = anchor.identity;
        badge = Some(created);
    }
    let Some(badge) = badge else {
        return Ok(());
    };
    let visible = anchor.is_some_and(|a| a.identity || !expanded);
    badge
        .cast::<UIElement>()?
        .SetVisibility(if visible { VISIBLE } else { COLLAPSED })?;
    match anchor {
        Some(anchor) if anchor.identity => {
            let (color, glyphs) = groups
                .get(anchor.slot as usize)
                .map_or((0, [0; 4]), |g| (g.color, g.glyphs));
            stacks::paint_folder(&badge, color, glyphs, anchor.size)
        }
        Some(anchor) => stacks::paint_count(&badge, anchor.size),
        None => Ok(()),
    }
}

/// Matches `Taskbar.TaskbarBackground > Grid > Rectangle#BackgroundFill / #BackgroundStroke`.
fn in_taskbar_background(element: &UIElement) -> bool {
    let mut current = element.cast::<DependencyObject>().ok();
    for _ in 0..4 {
        current = current.as_ref().and_then(parent);
        match &current {
            Some(object) if class_name(object) == "Taskbar.TaskbarBackground" => return true,
            Some(_) => {}
            None => return false,
        }
    }
    false
}

fn element_from(diag: &IXamlDiagnostics, handle: InstanceHandle) -> Option<IInspectable> {
    unsafe { diag.GetIInspectableFromHandle(handle) }.ok()
}

/// A XAML element was added somewhere in Explorer. Called for every element: keep the miss path cheap.
pub(crate) fn on_added(diag: &IXamlDiagnostics, element: &VisualElement) {
    crate::diag::visual_added();
    let icon_panel = equals(&element.Name, "IconPanel");
    if icon_panel {
        crate::diag::icon_panel_seen();
    }
    let task_button = equals(&element.Type, "Taskbar.TaskListButton")
        || equals(&element.Type, "Taskbar.TaskListLabeledButton");
    if icon_panel || task_button {
        track_pinned(diag, element.Handle, icon_panel);
    }
    if task_button
        && let Some(button) = element_from(diag, element.Handle)
            .and_then(|object| object.cast::<FrameworkElement>().ok())
        && let (Some(weak), Ok(queue)) =
            (UiWeak::new(&button), DispatcherQueue::GetForCurrentThread())
    {
        let handle = element.Handle;
        enqueue(&queue, move || {
            if let Some(button) = weak.get()
                && button
                    .cast::<DependencyObject>()
                    .ok()
                    .as_ref()
                    .and_then(parent)
                    .is_some()
            {
                track_pinned_element(button, handle, false);
            }
        });
    }
    if icon_panel {
        return;
    }
    let bit =
        if equals(&element.Name, "BackgroundFill") || equals(&element.Name, "BackgroundStroke") {
            0
        } else if let Some(&(_, _, bit)) = PARTS
            .iter()
            .find(|(kind, name, _)| equals(&element.Type, kind) && equals(&element.Name, name))
        {
            bit
        } else {
            return;
        };
    let Some(ui) = element_from(diag, element.Handle).and_then(|o| o.cast::<UIElement>().ok())
    else {
        return;
    };
    if bit == 0 && !in_taskbar_background(&ui) {
        return;
    }
    let (Some(weak), Ok(queue)) = (UiWeak::new(&ui), DispatcherQueue::GetForCurrentThread()) else {
        return;
    };
    let root = root_identity(&ui);
    let owner = owner_from_element(&ui);
    let shape = if bit == 0 && equals(&element.Name, "BackgroundFill") {
        ui.cast::<Shape>().ok()
    } else {
        None
    };
    let item = Arc::new(Item {
        handle: element.Handle,
        element: weak,
        queue,
        bit,
        root,
        background_fill: shape.is_some(),
        entrance_generation: AtomicU64::new(0),
        ui: Mutex::new(ItemUi {
            original_fill: shape.as_ref().and_then(|s| s.Fill().ok()),
            ..Default::default()
        }),
    });
    let Ok(callbacks) = ui.cast::<IDependencyObject2>() else {
        return;
    };
    if let (Some(_), Ok(property)) = (&shape, Shape::FillProperty()) {
        let target = item.clone();
        let _ = callbacks.RegisterPropertyChangedCallback(
            &property,
            &DependencyPropertyChangedCallback::new(move |_, _| guard((), || apply_item(&target))),
        );
    }
    // Explorer resets opacity or visibility on theme and state changes: force it back while hidden.
    let property = if bit == 0 {
        UIElement::OpacityProperty()
    } else {
        UIElement::VisibilityProperty()
    };
    if let Ok(property) = property {
        let target = item.clone();
        let _ = callbacks.RegisterPropertyChangedCallback(
            &property,
            &DependencyPropertyChangedCallback::new(move |_, _| {
                guard((), || {
                    if hidden(&target) {
                        apply_item(&target);
                    }
                });
            }),
        );
    }
    lock(&STATE).items.push(item.clone());
    if remember_owner(root, owner) {
        refresh(Some(root));
    }
    if bit == 0 || hidden(&item) {
        apply_item(&item);
    }
}

fn hidden(item: &Item) -> bool {
    let config = lock(&STATE).config(item.root);
    if item.bit == 0 {
        config.hide_background
    } else {
        config.tray_mask & item.bit != 0
    }
}

fn is_task_button(name: &str) -> bool {
    name == "Taskbar.TaskListButton" || name == "Taskbar.TaskListLabeledButton"
}

fn running_group(panel: &FrameworkElement) -> Option<VisualStateGroup> {
    let groups = VisualStateManager::GetVisualStateGroups(panel).ok()?;
    for index in 0..groups.Size().ok()?.min(8) {
        let Ok(group) = groups.GetAt(index) else {
            continue;
        };
        if group
            .Name()
            .is_ok_and(|name| name == "RunningIndicatorStates")
        {
            return Some(group);
        }
    }
    None
}

/// A task button may be reported before its template children. A second queued pass sees the
/// completed tree. Scan only that button, never every Explorer Grid; stop after a small budget.
fn button_panel(button: &FrameworkElement) -> (FrameworkElement, Option<VisualStateGroup>, u8) {
    let mut panel = button.clone();
    let mut states = running_group(button);
    let mut quality = 0;
    let Ok(root) = button.cast::<DependencyObject>() else {
        return (panel, states, quality);
    };
    let mut pending = vec![(root, 0u8)];
    let mut visited = 0;
    while let Some((node, depth)) = pending.pop() {
        visited += 1;
        if visited > 48 {
            break;
        }
        if class_name(&node) == "Windows.UI.Xaml.Controls.Grid"
            && let Ok(grid) = node.cast::<FrameworkElement>()
        {
            let group = running_group(&grid);
            let candidate_quality = if group.is_some() { 2 } else { 1 };
            if candidate_quality > quality {
                panel = grid;
                quality = candidate_quality;
            }
            if states.is_none() {
                states = group;
            }
        }
        if depth < 6 {
            let count = VisualTreeHelper::GetChildrenCount(&node)
                .unwrap_or(0)
                .clamp(0, 12);
            for index in (0..count).rev() {
                if let Ok(child) = VisualTreeHelper::GetChild(&node, index) {
                    pending.push((child, depth + 1));
                }
            }
        }
    }
    (panel, states, quality)
}

fn tracking_upgrade(
    old_quality: u8,
    old_has_id: bool,
    old_has_states: bool,
    quality: u8,
    has_id: bool,
    has_states: bool,
) -> bool {
    quality > old_quality || (!old_has_id && has_id) || (!old_has_states && has_states)
}

/// A retired observer keeps no strong XAML reference. Restore its visual changes before the
/// replacement observer applies the current settings to the same button.
fn retire_pinned(item: &Pinned) {
    if let Ok(mut ui) = item.ui.try_lock() {
        if ui.hidden_by_us {
            if let Some(button) = item.button.get() {
                let _ = set_visibility(&button, VISIBLE);
            }
            ui.hidden_by_us = false;
        }
        if let Some(badge) = ui.badge.take().and_then(|badge| badge.get())
            && let Some(panel) = item.panel.get()
            && let Ok(children) = panel.cast::<Panel>().and_then(|panel| panel.Children())
            && let Ok(badge) = badge.cast::<UIElement>()
        {
            let mut index = 0;
            if children.IndexOf(&badge, &mut index).unwrap_or(false) {
                let _ = children.RemoveAt(index);
            }
        }
    }
    if let (Some(panel), Ok(mut state)) = (item.panel.get(), item.motion.try_lock()) {
        motion::drag_target(&panel, &mut state, 0, false);
        motion::hover(&panel, &mut state, 0, false);
    }
}

fn track_pinned(diag: &IXamlDiagnostics, handle: InstanceHandle, icon_panel: bool) {
    let Some(candidate) =
        element_from(diag, handle).and_then(|o| o.cast::<FrameworkElement>().ok())
    else {
        return;
    };
    track_pinned_element(candidate, handle, icon_panel);
}

fn track_pinned_element(candidate: FrameworkElement, handle: InstanceHandle, icon_panel: bool) {
    let mut ancestor = candidate.cast::<DependencyObject>().ok();
    // The VisualTree callback already identified a task button by its Type. Its runtime class
    // name may be a base XAML type on some Explorer builds.
    let mut button = (!icon_panel).then(|| candidate.clone());
    for _ in 0..8 {
        if button.is_some() {
            break;
        }
        let Some(object) = &ancestor else { return };
        if is_task_button(&class_name(object)) {
            button = object.cast::<FrameworkElement>().ok();
            break;
        }
        ancestor = parent(object);
    }
    let Some(button) = button else { return };
    crate::diag::button_candidate();
    let button_identity = identity(&button);
    let existing = lock(&STATE)
        .pinned
        .iter()
        .find(|item| item.button_identity == button_identity)
        .cloned();
    let (mut panel, mut states, mut quality) = if icon_panel {
        let states = running_group(&candidate);
        (candidate, states, 3)
    } else {
        button_panel(&button)
    };
    if states.is_some() {
        crate::diag::state_group_seen();
        if quality == 1 {
            quality = 2;
        }
    }
    if let Some(old) = &existing {
        if old.panel_quality > quality
            && let Some(previous_panel) = old.panel.get()
        {
            panel = previous_panel;
            quality = old.panel_quality;
        }
        if states.is_none() {
            states = old.states.as_ref().and_then(UiWeak::get);
        }
    }
    let mut id = app_id(&button);
    if id.is_empty()
        && let Some(old) = &existing
    {
        id = old.app_id.clone();
    }
    if existing.as_ref().is_some_and(|old| {
        !tracking_upgrade(
            old.panel_quality,
            !old.app_id.is_empty(),
            old.states.is_some(),
            quality,
            !id.is_empty(),
            states.is_some(),
        ) && old.panel.get().is_some()
    }) {
        return;
    }
    let (Some(weak_button), Some(weak_panel), Ok(queue), Ok(ui)) = (
        UiWeak::new(&button),
        UiWeak::new(&panel),
        DispatcherQueue::GetForCurrentThread(),
        button.cast::<UIElement>(),
    ) else {
        return;
    };
    let parent_identity = button
        .cast::<DependencyObject>()
        .ok()
        .as_ref()
        .and_then(parent)
        .map_or(0, |parent| identity(&parent));
    let item = Arc::new(Pinned {
        handle,
        button_identity,
        panel_quality: quality,
        button: weak_button,
        panel: weak_panel,
        states: states.as_ref().and_then(UiWeak::new),
        parent: parent_identity,
        queue,
        root: root_identity(&ui),
        app_id: id,
        stack: AtomicI32::new(-1),
        last_stack_move_ms: AtomicU64::new(0),
        tile_pressed: AtomicBool::new(false),
        ui: Mutex::new(PinnedUi::default()),
        motion: Mutex::new(Motion::default()),
    });
    let owner = owner_from_element(&ui);
    let replaced = {
        let mut state = lock(&STATE);
        let replaced = state
            .pinned
            .iter()
            .position(|old| old.button_identity == button_identity)
            .map(|index| state.pinned.remove(index));
        state.pinned.push(item.clone());
        crate::diag::set_tracked(
            state.pinned.len(),
            state
                .pinned
                .iter()
                .filter(|item| !item.app_id.is_empty())
                .count(),
        );
        replaced
    };
    let panel_became_ready = replaced
        .as_ref()
        .is_some_and(|old| old.panel_quality == 0 && item.panel_quality > 0);
    if let Some(old) = replaced {
        retire_pinned(&old);
    }
    if remember_owner(item.root, owner) {
        refresh(Some(item.root));
    }
    if let Some(group) = states {
        let target = Arc::downgrade(&item);
        if let Ok(revoker) = group.CurrentStateChanged(move |_, _| {
            guard((), || {
                if let Some(target) = target.upgrade() {
                    apply_pinned(&target);
                }
            })
        }) {
            // Dropping the revoker would remove the handler; Explorer owns the element's lifetime.
            core::mem::forget(revoker);
        }
    }
    watch_pointer(&ui, &item);
    watch_drag_root(&ui, item.root);
    apply_pinned(&item);
    if item.panel_quality == 0 || panel_became_ready {
        let stack_layout_active = {
            let state = lock(&STATE);
            state.global.stack_ranges != 0
                || state.global.identity_mask != 0
                || state
                    .monitors
                    .iter()
                    .any(|config| config.stack_ranges != 0 || config.identity_mask != 0)
        };
        if stack_layout_active {
            refresh_pinned();
        }
    }
}

pub(crate) fn on_removed(handle: InstanceHandle) {
    let mut roots = Vec::new();
    let mut removed = Vec::new();
    let mut leave = None;
    {
        let mut state = lock(&STATE);
        let hovered = state.hovered.as_ref().map(|h| (h.slot, h.parent));
        if state.pinned.iter().any(|p| {
            p.handle == handle
                && hovered.is_some_and(|h| Some(h) == p.stack_slot().map(|s| (s, p.parent)))
        }) {
            leave = state.take_hover();
        }
        state.items.retain(|item| {
            let keep = item.handle != handle;
            if !keep {
                roots.push(item.root);
            }
            keep
        });
        state.pinned.retain(|item| {
            let keep = item.handle != handle;
            if !keep {
                roots.push(item.root);
                removed.push(item.clone());
            }
            keep
        });
        let State {
            items,
            pinned,
            owners,
            ..
        } = &mut *state;
        owners.retain(|(root, _)| {
            items.iter().any(|i| i.root == *root) || pinned.iter().any(|p| p.root == *root)
        });
        crate::diag::set_tracked(
            pinned.len(),
            pinned.iter().filter(|item| !item.app_id.is_empty()).count(),
        );
    }
    if let Some(leave) = leave {
        leave.post(false, false);
    }
    for item in removed {
        if item.ui.try_lock().is_ok_and(|ui| ui.hidden_by_us)
            && let Some(button) = item.button.get()
        {
            let _ = set_visibility(&button, VISIBLE);
        }
    }
    for root in roots {
        refresh(Some(root));
    }
}

/// Handles a message to the control window. `None` passes it to `DefWindowProcW`.
pub(crate) fn on_message(message: u32, w: WPARAM, l: LPARAM) -> Option<LRESULT> {
    match message {
        proto::MSG_BACKGROUND | proto::MSG_TRAY => {
            let count = {
                let mut state = lock(&STATE);
                if message == proto::MSG_BACKGROUND {
                    state.global.hide_background = w != 0;
                } else {
                    state.global.tray_mask = (w & 31) as u32;
                }
                state
                    .items
                    .iter()
                    .filter(|i| (i.bit == 0) == (message == proto::MSG_BACKGROUND))
                    .count()
            };
            refresh(None);
            Some(count as LRESULT)
        }
        proto::MSG_PINNED => {
            let count = {
                let mut state = lock(&STATE);
                state.global.hide_pinned = w & 1 != 0;
                state.global.keep_pinned = ((w >> 1) as u32).min(proto::MAX_KEEP_PINNED);
                state.pinned.len()
            };
            refresh(None);
            Some(count as LRESULT)
        }
        proto::MSG_ACCENT => {
            if w > 4 {
                return Some(0);
            }
            {
                let mut state = lock(&STATE);
                state.global.accent_state = w as u32;
                state.global.accent_color = l as u32;
            }
            refresh(None);
            Some(1)
        }
        proto::MSG_HOVER_RECEIVER => {
            let receiver = w as isize;
            let receiver = if receiver != 0 && unsafe { IsWindow(receiver as HWND) }.as_bool() {
                receiver
            } else {
                0
            };
            let had_hover = {
                let mut state = lock(&STATE);
                // Explorer outlives winBar during updates. A new receiver must never inherit the
                // previous process's hovered folder.
                let had_hover = state.receiver != receiver && state.hovered.take().is_some();
                state.receiver = receiver;
                had_hover
            };
            if had_hover {
                refresh_pinned();
            }
            Some(LRESULT::from(receiver != 0))
        }
        proto::MSG_HOVER_MOTION => {
            if w > 3 {
                return Some(0);
            }
            let pinned = {
                let mut state = lock(&STATE);
                state.hover_mode = w as u32;
                state.pinned.clone()
            };
            for item in pinned {
                let queue = item.queue.clone();
                enqueue(&queue, move || hover(&item, None));
            }
            Some(1)
        }
        proto::MSG_ENTRANCE => Some(start_entrance(w, l)),
        proto::MSG_WHEEL => {
            lock(&STATE).wheel_cycle = w != 0;
            Some(1)
        }
        proto::MSG_STACKS => {
            let (count, leave) = {
                let mut state = lock(&STATE);
                let root = state.hovered.as_ref().map_or(0, |h| h.root);
                let previous = state.config(root);
                state.global.stack_ranges = stacks::sanitize_spans(w as u64);
                state.global.identity_mask = ((l as u32) >> 3) & 15;
                state.can_create_folder = (l as usize) & proto::STACKS_ALLOW_CREATE != 0;
                state.global.reveal_stacks = l & 1 != 0;
                state.global.collapse_stacks = l & 4 != 0;
                let effective = state.config(root);
                let owner = state.owner(root);
                let uses_global = !state.monitors.iter().any(|c| c.taskbar == owner);
                let leave = if effective.stack_ranges != previous.stack_ranges
                    || effective.identity_mask != previous.identity_mask
                    || effective.collapse_stacks != previous.collapse_stacks
                    || (uses_global && l & 2 == 0)
                {
                    state.take_hover()
                } else {
                    None
                };
                (state.pinned.len(), leave)
            };
            if let Some(leave) = leave {
                leave.post(false, false);
            }
            refresh_pinned();
            Some(count as LRESULT)
        }
        0x004A => Some(on_copy_data(l)),
        _ => None,
    }
}

pub(crate) fn diagnostic_config() -> (u32, usize, bool) {
    let state = lock(&STATE);
    (
        state.hover_mode,
        state
            .groups
            .iter()
            .filter(|group| !group.ids.is_empty())
            .count(),
        state.receiver != 0,
    )
}

pub(crate) fn diagnostic_create_enabled() -> bool {
    lock(&STATE).can_create_folder
}

/// `PointerEventHandler` boxed as `IReference<T>`, the form C++/WinRT's `box_value` gives
/// `UIElement::AddHandler`. The newtype only adds `Send + Sync`, which the stock
/// `IReference::from` asks for: WinRT delegates are agile.
#[repr(transparent)]
#[derive(Clone)]
struct AgileHandler(PointerEventHandler);
// SAFETY: windows-rs delegates implement IAgileObject and our closures are Send + Sync.
unsafe impl Send for AgileHandler {}
unsafe impl Sync for AgileHandler {}
impl windows_core::imp::TypeKind for AgileHandler {
    type TypeKind = windows_core::imp::InterfaceType;
}
impl windows_core::RuntimeType for AgileHandler {
    // The generated delegate is an IUnknown interface, so its RuntimeType signature is
    // just {IID}. Inside IReference<T>, WinRT requires delegate({IID}); without that
    // wrapper AddHandler rejects the boxed handler with E_INVALIDARG.
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::new()
        .push_slice(b"delegate(")
        .push_other(<PointerEventHandler as windows_core::RuntimeType>::SIGNATURE)
        .push_slice(b")");
}

/// Subscribes `f` to a routed pointer event of `element`. The handler holds `item` weakly: a
/// button Explorer recycles for a new `IconPanel` must not keep acting for the removed one.
// The generated event helpers do not compile across modules (windows-bindgen 0.101), so every
// pointer event goes through AddHandler.
fn on_pointer(
    element: &UIElement,
    event: windows_core::Result<RoutedEvent>,
    handled_too: bool,
    item: &Arc<Pinned>,
    f: impl Fn(&Arc<Pinned>, &PointerRoutedEventArgs) + Send + Sync + 'static,
) {
    let event = match event {
        Ok(event) => event,
        Err(error) => {
            crate::diag::handler_event_failed(error.code());
            return;
        }
    };
    let target = Arc::downgrade(item);
    let handler = PointerEventHandler::new(move |_, args| {
        guard((), || {
            if let (Some(target), Ok(args)) = (target.upgrade(), args.ok()) {
                f(&target, args);
            }
        });
    });
    let boxed =
        match windows_reference::IReference::from(AgileHandler(handler)).cast::<IInspectable>() {
            Ok(boxed) => boxed,
            Err(error) => {
                crate::diag::handler_box_failed(error.code());
                return;
            }
        };
    match element.AddHandler(&event, &boxed, handled_too) {
        Ok(()) => crate::diag::handler_attached(),
        Err(error) => crate::diag::handler_add_failed(error.code()),
    }
}

/// A release on a gap between icons does not reach either button. Observe the taskbar XAML
/// root without handling the event or taking pointer capture away from Explorer.
fn on_root_pointer(
    element: &UIElement,
    event: windows_core::Result<RoutedEvent>,
    root: usize,
    f: fn(usize),
) -> bool {
    let event = match event {
        Ok(event) => event,
        Err(error) => {
            crate::diag::handler_event_failed(error.code());
            return false;
        }
    };
    let handler = PointerEventHandler::new(move |_, _| guard((), || f(root)));
    let boxed =
        match windows_reference::IReference::from(AgileHandler(handler)).cast::<IInspectable>() {
            Ok(boxed) => boxed,
            Err(error) => {
                crate::diag::handler_box_failed(error.code());
                return false;
            }
        };
    match element.AddHandler(&event, &boxed, true) {
        Ok(()) => {
            crate::diag::handler_attached();
            true
        }
        Err(error) => {
            crate::diag::handler_add_failed(error.code());
            false
        }
    }
}

fn watch_drag_root(button: &UIElement, root: usize) {
    if root == 0 {
        return;
    }
    let Ok(content) = button
        .cast::<IUIElement10>()
        .and_then(|button| button.XamlRoot())
        .and_then(|root| root.Content())
    else {
        return;
    };
    let existing = lock(&STATE)
        .drag_roots
        .iter()
        .find(|watch| watch.root == root)
        .map(|watch| (Arc::clone(&watch.content), watch.moved, watch.released));
    let (had_move, had_release) = existing
        .filter(|(weak, _, _)| {
            weak.get()
                .is_some_and(|previous| identity(&previous) == identity(&content))
        })
        .map_or((false, false), |(_, moved, released)| (moved, released));
    if had_move && had_release {
        return;
    }
    // Weak XAML references can only be resolved on their owning UI thread. Prune expired roots
    // from this thread before adding another observer; a hard fallback below bounds old threads.
    let same_thread = lock(&STATE)
        .drag_roots
        .iter()
        .filter(|watch| watch.content.thread == std::thread::current().id())
        .map(|watch| (watch.root, Arc::clone(&watch.content)))
        .collect::<Vec<_>>();
    let expired = same_thread
        .iter()
        .filter(|(_, weak)| weak.get().is_none())
        .map(|(root, _)| *root)
        .collect::<Vec<_>>();
    if !expired.is_empty() {
        lock(&STATE)
            .drag_roots
            .retain(|watch| !expired.contains(&watch.root));
    }
    let Some(weak) = UiWeak::new(&content) else {
        return;
    };
    let moved = had_move
        || on_root_pointer(
            &content,
            UIElement::PointerMovedEvent(),
            root,
            observe_drag_motion,
        );
    let released = had_release
        || on_root_pointer(
            &content,
            UIElement::PointerReleasedEvent(),
            root,
            finish_drag_from_root,
        );
    if moved || released {
        let mut state = lock(&STATE);
        state.drag_roots.retain(|watch| watch.root != root);
        state.drag_roots.push(RootDragWatch {
            root,
            content: Arc::new(weak),
            moved,
            released,
        });
        if state.drag_roots.len() > MAX_DRAG_ROOT_WATCHES {
            let active = state
                .items
                .iter()
                .map(|item| item.root)
                .chain(state.pinned.iter().map(|item| item.root))
                .collect::<Vec<_>>();
            state
                .drag_roots
                .retain(|watch| watch.root == root || active.contains(&watch.root));
        }
    }
}

fn finish_drag_from_root(root: usize) {
    let item = {
        let state = lock(&STATE);
        let Some(drag) = state.drag.as_ref().filter(|drag| drag.root == root) else {
            return;
        };
        state
            .pinned
            .iter()
            .find(|item| item.root == root && proto::same_id(&item.app_id, &drag.source))
            .or_else(|| state.pinned.iter().find(|item| item.root == root))
            .cloned()
    };
    if let Some(item) = item {
        finish_drag(&item);
    }
}

/// Hover springs, wheel notches, stack hover and drags on an app button. Explorer may
/// class-handle press, move and wheel input before ordinary subscribers, so those handlers also
/// see handled events.
fn watch_pointer(button: &UIElement, item: &Arc<Pinned>) {
    // Keep the drag origin even when a folder tile owns the press.
    on_pointer(
        button,
        UIElement::PointerPressedEvent(),
        true,
        item,
        |item, _| {
            crate::diag::pointer_pressed();
            begin_drag(item, false);
        },
    );
    on_pointer(
        button,
        UIElement::PointerReleasedEvent(),
        true,
        item,
        |item, _| {
            finish_drag(item);
        },
    );
    on_pointer(
        button,
        UIElement::PointerWheelChangedEvent(),
        true,
        item,
        on_wheel,
    );
    on_pointer(
        button,
        UIElement::PointerEnteredEvent(),
        true,
        item,
        |item, _| {
            crate::diag::pointer_entered();
            if stacks::primary_button_down() {
                observe_drag_motion(item.root);
                remember_drag_target(item);
                return;
            }
            hover(item, Some(true));
            let Some(slot) = item.stack_slot() else {
                return;
            };
            let (previous, current) = {
                let mut state = lock(&STATE);
                if state
                    .hovered
                    .as_ref()
                    .is_some_and(|h| h.slot == slot && h.parent == item.parent)
                {
                    return;
                }
                let previous = state.take_hover();
                state.hovered = Some(Hovered {
                    slot,
                    parent: item.parent,
                    root: item.root,
                });
                let current = StackHover {
                    receiver: state.receiver,
                    taskbar: state.owner(item.root),
                    slot,
                };
                (previous, current)
            };
            if let Some(previous) = previous {
                previous.post(false, false);
            }
            current.post(true, false);
            refresh_pinned();
        },
    );
    // Explorer may keep the pointer inside the same button while winBar restarts, so no new
    // PointerEntered arrives. Handled moves are a bounded fallback, only over a stack member and
    // without suppressing Explorer's drag.
    on_pointer(
        button,
        UIElement::PointerMovedEvent(),
        true,
        item,
        |item, _| {
            if dragging() {
                observe_drag_motion(item.root);
                if move_due(item) {
                    remember_drag_target(item);
                }
                return;
            }
            if !move_due(item) {
                return;
            }
            // Some Explorer templates handle Enter before our observer sees it. A handled move
            // still reaches this button, so recover hover once without restarting its spring on
            // every pointer update.
            if item.motion.try_lock().is_ok_and(|state| !state.hovering) {
                hover(item, Some(true));
            }
            if item.stack_slot().is_none() {
                return;
            }
            if let Some(notice) = item.stack_hover() {
                notice.post(true, false);
            }
        },
    );
    on_pointer(
        button,
        UIElement::PointerExitedEvent(),
        true,
        item,
        |item, _| {
            leave(item);
            let Some(slot) = item.stack_slot() else {
                return;
            };
            let hovered = lock(&STATE)
                .hovered
                .as_ref()
                .is_some_and(|h| h.slot == slot && h.parent == item.parent);
            if hovered && let Some(notice) = item.stack_hover() {
                notice.post(false, false);
            }
        },
    );
}

/// The folder tile owns hover and click, so Explorer neither opens the anchor app nor covers the
/// folder with its thumbnail. Right-click stays native.
fn watch_folder_tile(tile: &UIElement, item: &Arc<Pinned>) {
    on_pointer(
        tile,
        UIElement::PointerEnteredEvent(),
        true,
        item,
        |item, args| {
            let _ = args.SetHandled(true);
            if item.stack_slot().is_none() {
                return;
            }
            if stacks::primary_button_down() {
                observe_drag_motion(item.root);
                remember_drag_target(item);
                return;
            }
            hover(item, Some(true));
            if let Some(notice) = item.stack_hover() {
                notice.post(true, false);
            }
        },
    );
    // Windows 11 sometimes routes the first enter to the task button underneath. A move over the
    // visible folder still opens it.
    on_pointer(
        tile,
        UIElement::PointerMovedEvent(),
        true,
        item,
        |item, args| {
            let _ = args.SetHandled(true);
            if item.stack_slot().is_none() {
                return;
            }
            if stacks::primary_button_down() {
                observe_drag_motion(item.root);
                if move_due(item) {
                    remember_drag_target(item);
                }
                return;
            }
            if move_due(item)
                && let Some(notice) = item.stack_hover()
            {
                notice.post(true, false);
            }
        },
    );
    on_pointer(
        tile,
        UIElement::PointerExitedEvent(),
        true,
        item,
        |item, args| {
            let _ = args.SetHandled(true);
            item.tile_pressed.store(false, Ordering::Relaxed);
            leave(item);
            if item.stack_slot().is_none() {
                return;
            }
            if let Some(notice) = item.stack_hover() {
                notice.post(false, false);
            }
        },
    );
    on_pointer(
        tile,
        UIElement::PointerPressedEvent(),
        true,
        item,
        |item, args| {
            if !stacks::primary_button_down() {
                return;
            }
            let _ = args.SetHandled(true);
            if item.stack_slot().is_none() {
                return;
            }
            item.tile_pressed.store(true, Ordering::Relaxed);
            begin_drag(item, true);
            if let Some(notice) = item.stack_hover() {
                notice.post(false, false);
            }
        },
    );
    on_pointer(
        tile,
        UIElement::PointerReleasedEvent(),
        true,
        item,
        |item, args| {
            if stacks::primary_button_down() {
                return;
            }
            let pressed = item.tile_pressed.swap(false, Ordering::Relaxed);
            if finish_drag(item) {
                let _ = args.SetHandled(true);
                return;
            }
            if pressed && let Some(notice) = item.stack_hover() {
                let _ = args.SetHandled(true);
                notice.post(true, true);
            }
        },
    );
}

/// At most one stack hover notice per 80 ms from pointer moves.
fn move_due(item: &Pinned) -> bool {
    let now = unsafe { GetTickCount64() };
    let last = item.last_stack_move_ms.load(Ordering::Relaxed);
    if now.wrapping_sub(last) < 80 {
        return false;
    }
    item.last_stack_move_ms.store(now, Ordering::Relaxed);
    true
}

/// An icon drag is in progress: stack hover must not open a folder under it.
fn dragging() -> bool {
    stacks::primary_button_down() && lock(&STATE).drag.is_some()
}

fn taskbar_at(point: POINT) -> isize {
    let mut found = 0;
    for bar in taskbars() {
        let mut bounds = RECT::default();
        if unsafe {
            GetWindowRect(bar, &mut bounds).as_bool() && PtInRect(&bounds, point).as_bool()
        } {
            found = if found == 0 { bar as isize } else { AMBIGUOUS };
        }
    }
    found
}

fn cursor() -> Option<POINT> {
    let mut point = POINT::default();
    unsafe { GetCursorPos(&mut point) }
        .as_bool()
        .then_some(point)
}

fn same_monitor(point: POINT, bar: isize) -> bool {
    unsafe {
        let monitor = MonitorFromPoint(point, MONITOR_DEFAULTTONULL as u32);
        !monitor.is_null()
            && monitor == MonitorFromWindow(bar as HWND, MONITOR_DEFAULTTONEAREST as u32)
    }
}

/// Screen bounds of a button from its automation peer.
fn bounds(button: &FrameworkElement) -> Option<RECT> {
    let rect = FrameworkElementAutomationPeer::CreatePeerForElement(button)
        .and_then(|peer| peer.GetBoundingRectangle())
        .ok()
        .filter(usable)?;
    Some(RECT {
        left: rect.x as i32,
        top: rect.y as i32,
        right: (rect.x + rect.width) as i32,
        bottom: (rect.y + rect.height) as i32,
    })
}

/// Capture the original icon positions before Explorer starts its native reorder. This only
/// runs for an enabled folder gesture, on the owning XAML thread, and never holds STATE during
/// UI Automation calls. Crowded bars retain the existing move-time snapshot fallback.
fn press_snapshot(root: usize, source: &[u16]) -> Vec<(Vec<u16>, RECT)> {
    let started = unsafe { GetTickCount64() };
    let snapshot = press_snapshot_inner(root, source);
    crate::diag::record_press_snapshot_ms(unsafe { GetTickCount64() }.wrapping_sub(started));
    snapshot
}

fn press_snapshot_inner(root: usize, source: &[u16]) -> Vec<(Vec<u16>, RECT)> {
    let buttons = {
        let state = lock(&STATE);
        if !state.can_create_folder || state.receiver == 0 {
            return Vec::new();
        }
        crate::diag::drag_snapshot_started();
        state
            .pinned
            .iter()
            .filter(|item| item.root == root)
            .take(PRESS_SNAPSHOT_LIMIT + 1)
            .cloned()
            .collect::<Vec<_>>()
    };
    if buttons.len() > PRESS_SNAPSHOT_LIMIT {
        return Vec::new();
    }
    let snapshot = buttons
        .iter()
        .filter_map(|item| visible_button_snapshot(item))
        .collect::<Vec<_>>();
    if snapshot.len() < 2 || !snapshot.iter().any(|(id, _)| proto::same_id(id, source)) {
        return Vec::new();
    }
    crate::diag::drag_snapshot_nonempty();
    snapshot
}

fn begin_drag(item: &Pinned, from_folder_tile: bool) -> bool {
    if item.app_id.is_empty() {
        crate::diag::drag_begin_no_id();
        return false;
    }
    if !stacks::primary_button_down() {
        crate::diag::drag_begin_key_up();
        return false;
    }
    let Some(point) = cursor() else {
        crate::diag::drag_begin_no_cursor();
        return false;
    };
    let mut bar = lock(&STATE).owner(item.root);
    if bar == 0 {
        bar = item
            .button
            .get()
            .and_then(|b| b.cast::<UIElement>().ok())
            .map_or(0, |b| owner_from_element(&b));
    }
    if bar == 0 {
        bar = taskbar_at(point);
    }
    if bar == 0 || bar == AMBIGUOUS {
        crate::diag::drag_begin_no_bar();
        return false;
    }
    let snapshot = if from_folder_tile {
        Vec::new()
    } else {
        press_snapshot(item.root, &item.app_id)
    };
    let snapshot_tried = !snapshot.is_empty();
    lock(&STATE).drag = Some(Drag {
        source: item.app_id.clone(),
        bar,
        root: item.root,
        from_folder_tile,
        start: point,
        started: unsafe { GetTickCount64() },
        last_target: Vec::new(),
        last_target_ms: 0,
        last_target_point: None,
        entered_center_since: 0,
        entered_center_point: None,
        snapshot_tried,
        snapshot,
        candidate: Vec::new(),
        candidate_since: 0,
        last_sample_ms: 0,
    });
    crate::diag::drag_begin_accepted();
    true
}

fn drag_distance_squared(a: POINT, b: POINT) -> i64 {
    let dx = i64::from(a.x) - i64::from(b.x);
    let dy = i64::from(a.y) - i64::from(b.y);
    dx * dx + dy * dy
}

/// A folder drop targets the center of exactly one original icon. The outer quarter is left to
/// Explorer's native between-icon reorder gesture.
fn in_icon_center(point: POINT, rect: &RECT) -> bool {
    let width = rect.right - rect.left;
    let height = rect.bottom - rect.top;
    if width < 16 || height < 16 {
        return false;
    }
    let inset_x = (width / 4).max(4);
    let inset_y = (height / 4).max(4);
    point.x >= rect.left + inset_x
        && point.x < rect.right - inset_x
        && point.y >= rect.top + inset_y
        && point.y < rect.bottom - inset_y
}

fn center_target(point: POINT, source: &[u16], snapshot: &[(Vec<u16>, RECT)]) -> Vec<u16> {
    let mut found = None;
    for (id, rect) in snapshot {
        if id.is_empty() || proto::same_id(id, source) || !in_icon_center(point, rect) {
            continue;
        }
        if found.is_some() {
            return Vec::new();
        }
        found = Some(id);
    }
    found.cloned().unwrap_or_default()
}

/// If Explorer swallowed source moves before the snapshot, a real target Enter/Move at its
/// center is still enough evidence after a short hold. A release must stay near that sample.
fn entered_center_armed(drag: &Drag, point: POINT, now: u64) -> bool {
    drag.entered_center_since != 0
        && now.wrapping_sub(drag.entered_center_since) >= STACK_DROP_DWELL_MS
        && drag
            .entered_center_point
            .is_some_and(|center| drag_distance_squared(point, center) <= 16 * 16)
}

fn app_drop_intent(drag: &Drag, point: POINT, now: u64) -> Vec<u16> {
    if !drag.snapshot.is_empty() {
        return armed_drag_target(drag, point, now);
    }
    // With no snapshot, only an observed Enter/Move at the target center can establish intent.
    // Elapsed time since pressing the source alone would misclassify Explorer's native reorder.
    if !drag.snapshot_tried
        && !drag.last_target.is_empty()
        && entered_center_armed(drag, point, now)
    {
        drag.last_target.clone()
    } else {
        Vec::new()
    }
}

fn update_drag_candidate(drag: &mut Drag, point: POINT, now: u64) {
    let target = center_target(point, &drag.source, &drag.snapshot);
    if !proto::same_id(&target, &drag.candidate) {
        if !target.is_empty() {
            crate::diag::drag_candidate_seen();
        }
        drag.candidate_since = if target.is_empty() { 0 } else { now };
        drag.candidate = target;
    }
}

fn armed_drag_target(drag: &Drag, point: POINT, now: u64) -> Vec<u16> {
    if drag.candidate.is_empty()
        || drag.candidate_since == 0
        || now.wrapping_sub(drag.candidate_since) < STACK_DROP_DWELL_MS
    {
        return Vec::new();
    }
    let at_release = center_target(point, &drag.source, &drag.snapshot);
    if proto::same_id(&at_release, &drag.candidate) {
        at_release
    } else {
        Vec::new()
    }
}

/// Press-time positions take precedence. If the early snapshot was unavailable, take one bounded
/// snapshot on motion. Source-button capture and root bubbling feed the 32 ms candidate samples.
fn observe_drag_motion(root: usize) {
    if root == 0 || !stacks::primary_button_down() {
        return;
    }
    let Some(point) = cursor() else { return };
    let now = unsafe { GetTickCount64() };
    let (started, buttons) = {
        let mut state = lock(&STATE);
        if state.receiver == 0 {
            return;
        }
        let Some(drag) = state.drag.as_mut().filter(|drag| drag.root == root) else {
            return;
        };
        crate::diag::drag_motion_with_source();
        if drag_distance_squared(point, drag.start) < DRAG_SNAPSHOT_THRESHOLD {
            return;
        }
        if drag.snapshot_tried {
            if now.wrapping_sub(drag.last_sample_ms) >= DRAG_SAMPLE_INTERVAL_MS {
                drag.last_sample_ms = now;
                update_drag_candidate(drag, point, now);
            }
            return;
        }
        drag.snapshot_tried = true;
        crate::diag::drag_snapshot_started();
        drag.last_sample_ms = now;
        let started = drag.started;
        let buttons = state
            .pinned
            .iter()
            .filter(|item| item.root == root)
            .take(DRAG_SNAPSHOT_LIMIT + 1)
            .cloned()
            .collect::<Vec<_>>();
        (started, buttons)
    };
    // Every object belongs to this XAML root and is read on its UI thread, outside STATE.
    let snapshot = if buttons.len() <= DRAG_SNAPSHOT_LIMIT {
        buttons
            .iter()
            .filter_map(|item| visible_button_snapshot(item))
            .collect()
    } else {
        Vec::new()
    };
    if !snapshot.is_empty() {
        crate::diag::drag_snapshot_nonempty();
    }
    let mut state = lock(&STATE);
    if let Some(drag) = state
        .drag
        .as_mut()
        .filter(|drag| drag.root == root && drag.started == started)
    {
        drag.snapshot = snapshot;
        update_drag_candidate(drag, point, now);
    }
}

/// Remembers the button the drag passed over last, for a drop that lands between icons.
fn remember_drag_target(item: &Pinned) {
    if item.app_id.is_empty() || !stacks::primary_button_down() {
        return;
    }
    let Some(target) = item.button.get().as_ref().and_then(bounds) else {
        return;
    };
    let center = POINT {
        x: (target.left + target.right) / 2,
        y: (target.top + target.bottom) / 2,
    };
    let pointer = cursor();
    let now = unsafe { GetTickCount64() };
    let previous = {
        let mut state = lock(&STATE);
        let Some(drag) = &mut state.drag else {
            return;
        };
        if proto::same_id(&drag.source, &item.app_id)
            || !unsafe { IsWindow(drag.bar as HWND) }.as_bool()
            || !same_monitor(center, drag.bar)
        {
            return;
        }
        let changed = !proto::same_id(&drag.last_target, &item.app_id);
        let previous_id = if changed {
            Some(drag.last_target.clone())
        } else {
            None
        };
        drag.last_target = item.app_id.clone();
        drag.last_target_ms = now;
        drag.last_target_point = pointer;
        if pointer.is_some_and(|point| in_icon_center(point, &target)) {
            if changed || drag.entered_center_since == 0 {
                drag.entered_center_since = now;
                crate::diag::drag_candidate_seen();
            }
            drag.entered_center_point = pointer;
        } else {
            drag.entered_center_since = 0;
            drag.entered_center_point = None;
        }
        previous_id.and_then(|id| {
            state
                .pinned
                .iter()
                .find(|other| other.root == item.root && proto::same_id(&other.app_id, &id))
                .cloned()
        })
    };
    if let Some(previous) = previous {
        let queue = previous.queue.clone();
        enqueue(&queue, move || drag_target(&previous, false));
    }
    drag_target(item, true);
}

fn near_bounds(point: POINT, bounds: &RECT, x: i32, y: i32) -> bool {
    bounds.right > bounds.left
        && bounds.bottom > bounds.top
        && point.x >= bounds.left - x
        && point.x < bounds.right + x
        && point.y >= bounds.top - y
        && point.y < bounds.bottom + y
}

fn recent_drag_target(point: POINT, bounds: &RECT, remembered: u64, now: u64) -> bool {
    if remembered == 0 {
        return false;
    }
    let age = now.wrapping_sub(remembered);
    // A quick release gets a small tolerance. If the pointer rests on an icon before release,
    // keep the target only inside its actual bounds; native reorder may stop move events.
    (age <= 350 && near_bounds(point, bounds, 12, 12))
        || (age <= 2_000 && near_bounds(point, bounds, 0, 0))
}

/// Explorer may slide the intended icon away to make room for a native reorder. If the pointer
/// stayed where it hovered that icon, keep its identity even though its current bounds moved.
fn shifted_drag_target(point: POINT, hovered: Option<POINT>, remembered: u64, now: u64) -> bool {
    let Some(hovered) = hovered else { return false };
    if remembered == 0 || now.wrapping_sub(remembered) > 2_000 {
        return false;
    }
    let (dx, dy) = (
        i64::from(point.x) - i64::from(hovered.x),
        i64::from(point.y) - i64::from(hovered.y),
    );
    dx * dx + dy * dy <= 24 * 24
}

/// A release checks only its own element and the last remembered target. Explorer may reorder
/// buttons during a drag, so a remembered AppId is valid only when its live element still has it.
/// Ambiguous or unknown targets are left to the app's bounded UI Automation hit test.
#[allow(
    clippy::too_many_arguments,
    reason = "release, remembered and pointer evidence stay explicit for this pure target check"
)]
fn drop_target_at(
    point: POINT,
    source: &[u16],
    release: Option<&(Vec<u16>, RECT)>,
    remembered: Option<&(Vec<u16>, RECT)>,
    remembered_id: &[u16],
    remembered_at: u64,
    remembered_point: Option<POINT>,
    now: u64,
) -> Vec<u16> {
    let release_hit = release.filter(|(id, rect)| {
        !id.is_empty() && !proto::same_id(id, source) && near_bounds(point, rect, 0, 0)
    });
    let remembered = remembered.filter(|(id, _)| {
        !id.is_empty() && !proto::same_id(id, source) && proto::same_id(id, remembered_id)
    });
    let remembered_hit = remembered.filter(|(_, rect)| near_bounds(point, rect, 0, 0));
    match (release_hit, remembered_hit) {
        (Some((released_id, _)), Some((remembered_id, _)))
            if !proto::same_id(released_id, remembered_id) =>
        {
            return Vec::new();
        }
        (Some((id, _)), _) | (_, Some((id, _))) => return id.clone(),
        _ => {}
    }
    remembered
        .filter(|(_, rect)| {
            recent_drag_target(point, rect, remembered_at, now)
                || shifted_drag_target(point, remembered_point, remembered_at, now)
        })
        .map_or_else(Vec::new, |(id, _)| id.clone())
}

/// A single live peer supplies both the AppId and bounds. Tracked AppIds may be stale if Explorer
/// recycled a taskbar button between the last move and release.
fn visible_button_snapshot(item: &Pinned) -> Option<(Vec<u16>, RECT)> {
    let button = item.button.get()?;
    let visible = button
        .cast::<UIElement>()
        .and_then(|b| b.Visibility())
        .is_ok_and(|v| v == VISIBLE);
    if !visible {
        return None;
    }
    let peer = FrameworkElementAutomationPeer::CreatePeerForElement(&button).ok()?;
    let id = parse_app_id(&peer.GetAutomationId().ok()?);
    if id.is_empty() {
        return None;
    }
    let rect = peer.GetBoundingRectangle().ok().filter(usable)?;
    Some((
        id,
        RECT {
            left: rect.x as i32,
            top: rect.y as i32,
            right: (rect.x + rect.width) as i32,
            bottom: (rect.y + rect.height) as i32,
        },
    ))
}

/// Ends an observed drag. Returns true when the release belonged to a drag (moved at least
/// 24 px), so it must not count as a click. Only a drop on the same taskbar is reported.
fn finish_drag(released: &Pinned) -> bool {
    crate::diag::drag_release_called();
    // Another button's release is not the end of the primary-button drag.
    if stacks::primary_button_down() {
        crate::diag::drag_release_key_down();
        return false;
    }
    let Some(point) = cursor() else {
        crate::diag::drag_release_no_cursor();
        return false;
    };
    let (drag, receiver, previous, release_on_bar) = {
        let mut state = lock(&STATE);
        let Some(drag) = state.drag.take() else {
            crate::diag::drag_release_no_source();
            return false;
        };
        let release_on_bar = released.root != 0 && state.owner(released.root) == drag.bar;
        let previous = state
            .pinned
            .iter()
            .find(|item| {
                !drag.last_target.is_empty()
                    && item.root == drag.root
                    && proto::same_id(&item.app_id, &drag.last_target)
                    && state.owner(item.root) == drag.bar
            })
            .cloned();
        (drag, state.receiver, previous, release_on_bar)
    };
    if let Some(previous) = &previous {
        let queue = previous.queue.clone();
        let previous = Arc::clone(previous);
        enqueue(&queue, move || drag_target(&previous, false));
    }
    if drag_distance_squared(point, drag.start) < 24 * 24 {
        return false;
    }
    crate::diag::drag_release_moved();
    // Explorer's auto-hide HWND can stay offscreen while its XAML icon is visible on the display.
    // Compare monitors, then require a real icon hit.
    let now = unsafe { GetTickCount64() };
    if !unsafe { IsWindow(drag.bar as HWND) }.as_bool()
        || !same_monitor(point, drag.bar)
        || receiver == 0
        || !unsafe { IsWindow(receiver as HWND) }.as_bool()
        || now.wrapping_sub(drag.started) > 20_000
    {
        return true;
    }
    crate::diag::drag_release_env_ok();
    let target = if drag.from_folder_tile {
        // The folder tile handles Explorer's pointer gesture itself, so its established merge
        // path can use the live release hit and app-side UI Automation fallback.
        let release_snapshot = release_on_bar
            .then(|| visible_button_snapshot(released))
            .flatten();
        let same_element = previous
            .as_ref()
            .is_some_and(|item| std::ptr::eq(item.as_ref(), released));
        let remembered_snapshot = previous.as_ref().and_then(|item| {
            (release_on_bar && item.root == released.root && !same_element)
                .then(|| visible_button_snapshot(item))
                .flatten()
        });
        let remembered = if same_element {
            release_snapshot.as_ref()
        } else {
            remembered_snapshot.as_ref()
        };
        drop_target_at(
            point,
            &drag.source,
            release_snapshot.as_ref(),
            remembered,
            &drag.last_target,
            drag.last_target_ms,
            drag.last_target_point,
            now,
        )
    } else {
        if released.root != drag.root {
            crate::diag::drag_release_wrong_root();
            return true;
        }
        let target = app_drop_intent(&drag, point, now);
        if target.is_empty() {
            crate::diag::drag_release_no_intent();
            return true;
        }
        crate::diag::drag_release_intent();
        // A snapshot-less target was seen on Enter/Move. Verify that Explorer still tracks that
        // AppId in this root; recycled buttons must not make folders for a different app.
        if drag.snapshot.is_empty()
            && !previous.as_ref().is_some_and(|item| {
                visible_button_snapshot(item).is_some_and(|(id, _)| proto::same_id(&id, &target))
            })
        {
            return true;
        }
        target
    };
    // The app gets one last bounded UI Automation hit test if the target is still unknown.
    let drop = proto::Drop {
        taskbar: drag.bar as u64,
        start: Some((drag.start.x, drag.start.y)),
        point: (point.x, point.y),
        source: drag.source,
        target,
    };
    if let Some(payload) = proto::encode_drop(&drop) {
        motion::send_copy_data(receiver, None, proto::WBD1, payload);
        crate::diag::drop_queued();
    }
    true
}

/// `hovering: None` re-applies the last pointer state, after the hover mode changed.
fn hover(item: &Pinned, hovering: Option<bool>) {
    let mode = lock(&STATE).hover_mode;
    let (Some(panel), Ok(mut state)) = (item.panel.get(), item.motion.try_lock()) else {
        return;
    };
    let hovering = hovering.unwrap_or(state.hovering);
    motion::hover(&panel, &mut state, mode, hovering);
}

fn drag_target(item: &Pinned, active: bool) {
    let mode = lock(&STATE).hover_mode;
    let (Some(panel), Ok(mut state)) = (item.panel.get(), item.motion.try_lock()) else {
        return;
    };
    motion::drag_target(&panel, &mut state, mode, active);
}

fn leave(item: &Pinned) {
    let mode = lock(&STATE).hover_mode;
    let (Some(panel), Ok(mut state)) = (item.panel.get(), item.motion.try_lock()) else {
        return;
    };
    motion::leave(&panel, &mut state, mode);
}

fn on_wheel(item: &Arc<Pinned>, args: &PointerRoutedEventArgs) {
    if item.app_id.is_empty() || item.stack_slot().is_some() {
        return;
    }
    let (receiver, taskbar) = {
        let state = lock(&STATE);
        if !state.wheel_cycle {
            return;
        }
        (state.receiver, state.owner(item.root))
    };
    if receiver == 0 || taskbar == 0 {
        return;
    }
    let (Some(button), Ok(mut state)) = (item.button.get(), item.motion.try_lock()) else {
        return;
    };
    let Ok(properties) = button
        .cast::<UIElement>()
        .and_then(|b| args.GetCurrentPoint(&b))
        .and_then(|point| point.Properties())
    else {
        return;
    };
    if properties.IsHorizontalMouseWheel().unwrap_or(true) {
        return;
    }
    let delta = properties.MouseWheelDelta().unwrap_or(0);
    if delta == 0 {
        return;
    }
    let Some(step) = motion::wheel_step(&mut state, delta, unsafe { GetTickCount64() }) else {
        return;
    };
    let _ = args.SetHandled(true);
    motion::post_window_cycle(receiver, taskbar, item.app_id.clone(), step);
}

/// Taskbar AppId from the button's automation id `Appid: <id>`; stable across reorder and
/// open/close. Explorer varies the prefix casing across templates. Empty when the button has none.
fn parse_app_id(id: &str) -> Vec<u16> {
    let Some(value) = id
        .get(..7)
        .filter(|prefix| prefix.eq_ignore_ascii_case("Appid: "))
        .and_then(|_| id.get(7..))
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return Vec::new();
    };
    let value: Vec<u16> = value.encode_utf16().collect();
    if value.len() <= 256 {
        value
    } else {
        Vec::new()
    }
}

fn app_id(button: &FrameworkElement) -> Vec<u16> {
    FrameworkElementAutomationPeer::CreatePeerForElement(button)
        .and_then(|peer| peer.GetAutomationId())
        .map_or_else(|_| Vec::new(), |id| parse_app_id(&id))
}

/// Auto-hide reveal: animate the XAML content of one taskbar. Returns the number of roots.
fn start_entrance(w: WPARAM, l: LPARAM) -> LRESULT {
    let taskbar = w as isize;
    let mode = (l & 0xFF) as u32;
    let duration = l >> 8;
    if !(1..=3).contains(&mode)
        || !(80..=450).contains(&duration)
        || !unsafe { IsWindow(taskbar as HWND) }.as_bool()
    {
        return 0;
    }
    let class = wide("Shell_SecondaryTrayWnd");
    let single_taskbar = unsafe {
        FindWindowExW(
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            PCWSTR(class.as_ptr()),
            PCWSTR::null(),
        )
    }
    .is_null();
    let targets: Vec<Arc<Item>> = {
        let state = lock(&STATE);
        let mut seen = Vec::new();
        state
            .items
            .iter()
            .filter(|item| {
                let owner = state.owner(item.root);
                let key = if item.root != 0 {
                    item.root
                } else {
                    Arc::as_ptr(item) as usize
                };
                item.background_fill
                    && (owner == 0 || owner == taskbar)
                    && !seen.contains(&key)
                    && {
                        seen.push(key);
                        true
                    }
            })
            .cloned()
            .collect()
    };
    for item in &targets {
        let item = item.clone();
        let generation = item.entrance_generation.fetch_add(1, Ordering::Relaxed) + 1;
        let queue = item.queue.clone();
        enqueue(&queue, move || {
            if item.entrance_generation.load(Ordering::Relaxed) != generation {
                return;
            }
            let Some(element) = item.element.get() else {
                return;
            };
            let owner = owner_from_element(&element);
            if (owner != 0 && owner != taskbar) || (owner == 0 && !single_taskbar) {
                return;
            }
            motion::entrance(&element, mode, duration as u32);
        });
    }
    targets.len() as LRESULT
}

fn on_copy_data(l: LPARAM) -> LRESULT {
    let data = l as *const crate::bindings::Windows::Win32::COPYDATASTRUCT;
    if data.is_null() {
        return 0;
    }
    let data = unsafe { &*data };
    if data.lpData.is_null() {
        return 0;
    }
    let bytes =
        unsafe { core::slice::from_raw_parts(data.lpData as *const u8, data.cbData as usize) };
    match data.dwData {
        proto::WBM6 => on_monitors(bytes),
        proto::WBS1 => on_groups(bytes),
        _ => 0,
    }
}

fn on_monitors(bytes: &[u8]) -> LRESULT {
    let Some(entries) = proto::decode(bytes) else {
        return 0;
    };
    if !entries
        .iter()
        .all(|e| is_taskbar(e.taskbar as usize as HWND))
    {
        return 0;
    }
    let monitors: Vec<Config> = entries
        .iter()
        .map(|e| Config {
            taskbar: e.taskbar as isize,
            hide_background: e.flags & proto::FLAG_BACKGROUND != 0,
            tray_mask: e.tray_mask,
            hide_pinned: e.flags & proto::FLAG_PINNED != 0,
            keep_pinned: e.keep_pinned,
            accent_state: e.accent_state,
            accent_color: e.accent_color,
            stack_ranges: stacks::sanitize_spans(e.stack_ranges),
            identity_mask: e.identity_mask,
            reveal_stacks: e.flags & proto::FLAG_REVEAL_STACKS != 0,
            pointer_on_bar: e.flags & proto::FLAG_POINTER != 0,
            collapse_stacks: e.flags & proto::FLAG_COLLAPSE_STACKS != 0,
        })
        .collect();
    let leave = {
        let mut state = lock(&STATE);
        let root = state.hovered.as_ref().map_or(0, |h| h.root);
        let previous = state.config(root);
        let cleared = monitors.is_empty();
        state.monitors = monitors;
        let effective = state.config(root);
        if cleared
            || !effective.pointer_on_bar
            || !effective.collapse_stacks
            || (effective.stack_ranges == 0 && effective.identity_mask == 0)
            || effective.stack_ranges != previous.stack_ranges
            || effective.identity_mask != previous.identity_mask
        {
            state.take_hover()
        } else {
            None
        }
    };
    if let Some(leave) = leave {
        leave.post(false, false);
    }
    refresh(None);
    1
}

fn on_groups(bytes: &[u8]) -> LRESULT {
    let Some(groups) = proto::decode_stacks(bytes) else {
        return 0;
    };
    let leave = {
        let mut state = lock(&STATE);
        state.groups = groups.into();
        state.take_hover()
    };
    if let Some(leave) = leave {
        leave.post(false, false);
    }
    refresh(None);
    1
}

/// After a caught panic: put Explorer's look back, then stay idle. Bypasses `guard` on purpose.
pub(crate) fn restore_all() {
    let (items, pinned) = {
        let mut state = lock(&STATE);
        state.global = Config::default();
        state.hover_mode = 0;
        state.wheel_cycle = false;
        state.monitors.clear();
        state.groups.clear();
        state.hovered = None;
        state.drag = None;
        (state.items.clone(), state.pinned.clone())
    };
    for item in items {
        let queue = item.queue.clone();
        let _ = queue.TryEnqueue(&DispatcherQueueHandler::new(move || {
            let _ = std::panic::catch_unwind(|| {
                if let (Some(element), Ok(mut ui)) = (item.element.get(), item.ui.try_lock()) {
                    let _ = apply_item_ui(&item, &element, &mut ui, Config::default());
                }
            });
        }));
    }
    for item in pinned {
        let queue = item.queue.clone();
        let _ = queue.TryEnqueue(&DispatcherQueueHandler::new(move || {
            let _ = std::panic::catch_unwind(|| {
                if let Ok(mut ui) = item.ui.try_lock() {
                    if let Some(button) = item.button.get()
                        && ui.hidden_by_us
                    {
                        ui.hidden_by_us = false;
                        let _ = set_visibility(&button, VISIBLE);
                    }
                    // A dormant folder tile would still cover the anchor app.
                    if let Some(badge) = ui.badge.as_ref().and_then(UiWeak::get) {
                        let _ = badge
                            .cast::<UIElement>()
                            .and_then(|b| b.SetVisibility(COLLAPSED));
                    }
                }
                if let (Some(panel), Ok(mut state)) = (item.panel.get(), item.motion.try_lock()) {
                    let hovering = state.hovering;
                    motion::drag_target(&panel, &mut state, 0, false);
                    motion::hover(&panel, &mut state, 0, hovering);
                }
            });
        }));
    }
}

#[cfg(test)]
mod drag_tests {
    use super::*;

    fn icon(left: i32) -> RECT {
        RECT {
            left,
            top: 500,
            right: left + 48,
            bottom: 548,
        }
    }

    fn drag_with_snapshot() -> Drag {
        let id = |name: &str| name.encode_utf16().collect::<Vec<_>>();
        Drag {
            source: id("a"),
            bar: 1,
            root: 1,
            from_folder_tile: false,
            start: POINT { x: 124, y: 524 },
            started: 1000,
            last_target: Vec::new(),
            last_target_ms: 0,
            last_target_point: None,
            entered_center_since: 0,
            entered_center_point: None,
            snapshot_tried: true,
            snapshot: vec![
                (id("a"), icon(100)),
                (id("b"), icon(148)),
                (id("c"), icon(196)),
            ],
            candidate: Vec::new(),
            candidate_since: 0,
            last_sample_ms: 0,
        }
    }

    #[test]
    fn original_icon_center_is_unique_and_excludes_source_and_reorder_gaps() {
        let drag = drag_with_snapshot();
        let id = |name: &str| name.encode_utf16().collect::<Vec<_>>();
        assert!(center_target(POINT { x: 124, y: 524 }, &drag.source, &drag.snapshot).is_empty());
        assert!(center_target(POINT { x: 151, y: 524 }, &drag.source, &drag.snapshot).is_empty());
        assert_eq!(
            center_target(POINT { x: 172, y: 524 }, &drag.source, &drag.snapshot),
            id("b")
        );

        let mut ambiguous = drag.snapshot.clone();
        ambiguous.push((id("d"), icon(148)));
        assert!(center_target(POINT { x: 172, y: 524 }, &drag.source, &ambiguous).is_empty());
    }

    #[test]
    fn held_original_center_survives_native_reorder_but_quick_release_does_not() {
        let mut drag = drag_with_snapshot();
        let point = POINT { x: 172, y: 524 };
        update_drag_candidate(&mut drag, point, 1100);
        assert!(armed_drag_target(&drag, point, 1279).is_empty());
        // The live icon may have slid to x=220. The frozen hit still names the intended app.
        assert_eq!(
            armed_drag_target(&drag, point, 1280),
            "b".encode_utf16().collect::<Vec<_>>()
        );
        assert!(armed_drag_target(&drag, POINT { x: 151, y: 524 }, 1400).is_empty());
    }

    #[test]
    fn switching_targets_or_leaving_the_center_resets_folder_intent() {
        let mut drag = drag_with_snapshot();
        let b = POINT { x: 172, y: 524 };
        let c = POINT { x: 220, y: 524 };
        update_drag_candidate(&mut drag, b, 1100);
        update_drag_candidate(&mut drag, c, 1200);
        assert!(armed_drag_target(&drag, c, 1279).is_empty());
        assert_eq!(
            armed_drag_target(&drag, c, 1380),
            "c".encode_utf16().collect::<Vec<_>>()
        );
        update_drag_candidate(&mut drag, POINT { x: 192, y: 524 }, 1400);
        assert!(drag.candidate.is_empty());
        assert!(armed_drag_target(&drag, c, 1800).is_empty());
    }

    #[test]
    fn no_snapshot_requires_observed_target_center_dwell() {
        let mut drag = drag_with_snapshot();
        drag.snapshot.clear();
        drag.snapshot_tried = false;
        drag.last_target = "b".encode_utf16().collect();
        let center = POINT { x: 172, y: 524 };
        // A long press followed by native reordering does not establish a folder target.
        assert!(app_drop_intent(&drag, center, 5000).is_empty());
        drag.entered_center_since = 4800;
        drag.entered_center_point = Some(center);
        assert!(app_drop_intent(&drag, center, 4979).is_empty());
        assert_eq!(app_drop_intent(&drag, center, 4980), drag.last_target);
        assert!(app_drop_intent(&drag, POINT { x: 200, y: 524 }, 5000).is_empty());
        // A failed snapshot is not replaced with the now-shifted live icon rectangle.
        drag.snapshot_tried = true;
        assert!(app_drop_intent(&drag, center, 5000).is_empty());
    }

    #[test]
    fn app_id_prefix_matches_explorers_button_variants() {
        let expected: Vec<u16> = "Vendor.App!Main".encode_utf16().collect();
        for id in ["Appid: Vendor.App!Main", "AppId: Vendor.App!Main"] {
            assert_eq!(parse_app_id(id), expected);
        }
        assert!(parse_app_id("PinnedButton: Vendor.App!Main").is_empty());
    }

    #[test]
    fn remembered_target_only_applies_near_a_recent_real_icon() {
        let icon = RECT {
            left: 100,
            top: 500,
            right: 148,
            bottom: 548,
        };
        assert!(recent_drag_target(
            POINT { x: 124, y: 524 },
            &icon,
            1000,
            1200
        ));
        assert!(!recent_drag_target(
            POINT { x: 196, y: 524 },
            &icon,
            1000,
            1200
        ));
        assert!(recent_drag_target(
            POINT { x: 124, y: 524 },
            &icon,
            1000,
            1351
        ));
        assert!(!recent_drag_target(
            POINT { x: 155, y: 524 },
            &icon,
            1000,
            1351
        ));
        assert!(!recent_drag_target(
            POINT { x: 124, y: 524 },
            &icon,
            1000,
            3001
        ));
        assert!(!recent_drag_target(POINT { x: 124, y: 524 }, &icon, 0, 200));
    }

    #[test]
    fn release_uses_current_button_bounds_after_reorder() {
        let id = |name: &str| name.encode_utf16().collect::<Vec<_>>();
        let rect = |left| RECT {
            left,
            top: 500,
            right: left + 48,
            bottom: 548,
        };
        // "b" was hovered at x=100, but Explorer moved "c" there before release.
        let source = id("a");
        let remembered = (id("b"), rect(200));
        let release = (id("c"), rect(100));
        assert_eq!(
            drop_target_at(
                POINT { x: 124, y: 524 },
                &source,
                Some(&release),
                Some(&remembered),
                &id("b"),
                1000,
                None,
                1200
            ),
            id("c")
        );
        assert_eq!(
            drop_target_at(
                POINT { x: 224, y: 524 },
                &source,
                Some(&release),
                Some(&remembered),
                &id("b"),
                1000,
                None,
                1200
            ),
            id("b")
        );
        assert_eq!(
            drop_target_at(
                POINT { x: 254, y: 524 },
                &source,
                Some(&release),
                Some(&remembered),
                &id("b"),
                1000,
                None,
                1200
            ),
            id("b")
        );
        let overlapping = (id("b"), rect(100));
        assert!(
            drop_target_at(
                POINT { x: 124, y: 524 },
                &source,
                Some(&release),
                Some(&overlapping),
                &id("b"),
                1000,
                None,
                1200
            )
            .is_empty()
        );
    }

    #[test]
    fn shifted_target_still_accepts_a_stationary_drop() {
        let id = |name: &str| name.encode_utf16().collect::<Vec<_>>();
        let source = id("a");
        let moved = (
            id("b"),
            RECT {
                left: 200,
                top: 500,
                right: 248,
                bottom: 548,
            },
        );
        let hovered = POINT { x: 124, y: 524 };
        let target = drop_target_at(
            POINT { x: 125, y: 524 },
            &source,
            None,
            Some(&moved),
            &id("b"),
            1000,
            Some(hovered),
            1200,
        );
        assert_eq!(target, id("b"));
        assert!(
            drop_target_at(
                POINT { x: 180, y: 524 },
                &source,
                None,
                Some(&moved),
                &id("b"),
                1000,
                Some(hovered),
                1200,
            )
            .is_empty()
        );
    }

    #[test]
    fn stale_or_unknown_release_target_is_deferred_to_app_hit_test() {
        let id = |name: &str| name.encode_utf16().collect::<Vec<_>>();
        let rect = RECT {
            left: 100,
            top: 500,
            right: 148,
            bottom: 548,
        };
        let point = POINT { x: 124, y: 524 };
        let source = id("a");
        let recycled_remembered = (id("c"), rect);
        assert!(
            drop_target_at(
                point,
                &source,
                None,
                Some(&recycled_remembered),
                &id("b"),
                1000,
                None,
                1200
            )
            .is_empty()
        );
        assert!(drop_target_at(point, &source, None, None, &id("b"), 1000, None, 1200).is_empty());
        let source_button = (source.clone(), rect);
        assert!(
            drop_target_at(
                point,
                &source,
                Some(&source_button),
                None,
                &[],
                0,
                None,
                1200
            )
            .is_empty()
        );
    }
}

#[cfg(test)]
mod tracking_tests {
    use super::*;

    #[test]
    fn boxed_pointer_delegate_uses_winrt_delegate_generic_iid() {
        // UUIDv5 for IReference<delegate({e4385929-c004-4bcf-8970-359486e39f88})>.
        // A bare interface signature produces a different IID and XAML rejects AddHandler.
        assert_eq!(
            <windows_reference::IReference<AgileHandler> as windows_core::Interface>::IID,
            windows_core::GUID::from_u128(0xe33644c8_e0e0_5645_8722_60066c85873c)
        );
    }

    #[test]
    fn both_known_taskbar_button_templates_are_candidates() {
        assert!(is_task_button("Taskbar.TaskListButton"));
        assert!(is_task_button("Taskbar.TaskListLabeledButton"));
        assert!(!is_task_button("SystemTray.OmniButton"));
    }

    #[test]
    fn tracking_upgrades_panel_identity_and_late_app_id_without_repeating_same_candidate() {
        assert!(tracking_upgrade(0, false, false, 1, false, false));
        assert!(tracking_upgrade(1, false, false, 1, true, false));
        assert!(tracking_upgrade(1, true, false, 1, true, true));
        assert!(tracking_upgrade(1, true, true, 3, true, true));
        assert!(!tracking_upgrade(3, true, true, 1, true, true));
        assert!(!tracking_upgrade(3, true, true, 3, true, true));
    }
}
