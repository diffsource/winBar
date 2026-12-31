//! Taskbar XAML elements we track and change.
//!
//! Threading: each tracked element lives on its XAML UI thread and is only touched there,
//! through its `DispatcherQueue`. `STATE` holds configuration and the tracked lists; it is never
//! held across a XAML call, because XAML fires property callbacks synchronously.
//! Per-element state uses `try_lock`: a failed lock means we re-entered from our own change.

use crate::bindings::Windows::Foundation::{Point, Rect};
use crate::bindings::Windows::System::{DispatcherQueue, DispatcherQueueHandler};
use crate::bindings::Windows::UI::Color;
use crate::bindings::Windows::UI::Xaml::Automation::Peers::FrameworkElementAutomationPeer;
use crate::bindings::Windows::UI::Xaml::Controls::{Border, Canvas, Grid, Panel};
use crate::bindings::Windows::UI::Xaml::Input::{PointerEventHandler, PointerRoutedEventArgs};
use crate::bindings::Windows::UI::Xaml::Media::{
    AcrylicBackgroundSource, AcrylicBrush, BezierSegment, Brush, GeneralTransform,
    IAcrylicBrushFactory, LineSegment, PathFigure, PathGeometry, PathSegment, SolidColorBrush,
    VisualTreeHelper, XamlCompositionBrushBase,
};
use crate::bindings::Windows::UI::Xaml::Shapes::{Path, Shape};
use crate::bindings::Windows::UI::Xaml::{
    DependencyObject, DependencyPropertyChangedCallback, FrameworkElement, HorizontalAlignment,
    IDependencyObject2, IUIElement10, RoutedEvent, UIElement, VerticalAlignment, Visibility,
    VisualStateGroup, VisualStateManager,
};
use crate::bindings::Windows::Win32::{
    FindWindowExW, FindWindowW, GetClassNameW, GetCursorPos, GetSystemMetrics, GetTickCount64,
    GetWindowRect, HWND, IXamlDiagnostics, InstanceHandle, IsWindow, LPARAM, LRESULT,
    MONITOR_DEFAULTTONEAREST, MONITOR_DEFAULTTONULL, MonitorFromPoint, MonitorFromWindow, POINT,
    PostMessageW, PtInRect, RECT, SM_SWAPBUTTON, VisualElement, WPARAM,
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
const LIVE_TARGET_LIMIT: usize = 3;
const DRAG_SAMPLE_INTERVAL_MS: u64 = 32;
const MAX_DRAG_ROOT_WATCHES: usize = 16;
const STACK_DROP_DWELL_MS: u64 = 180;
const ISLANDS_SHOULDER: f64 = 6.0;
const ISLANDS_MIN_GAP: f64 = ISLANDS_SHOULDER * 2.0 + 20.0;
const ISLANDS_INNER_PAD: f64 = 4.0;
const ISLANDS_CORE_HEIGHT: f64 = 52.0;
const ISLANDS_CORE_RADIUS: f64 = 20.0;
const ISLANDS_TRAY_HEIGHT: f64 = ISLANDS_CORE_HEIGHT;
const ISLANDS_TRAY_RADIUS: f64 = 20.0;
const ISLANDS_TRAY_PARTS: u32 =
    proto::TRAY_CLOCK | proto::TRAY_QUICK_SETTINGS | proto::TRAY_ICONS | proto::TRAY_LANGUAGE;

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
    /// Translation from Explorer's automation-peer rectangles to displayed screen pixels.
    peer_offset: POINT,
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
    last_live_target: Vec<u16>,
    last_live_point: Option<POINT>,
    last_live_ms: u64,
}

struct RootDragWatch {
    root: usize,
    content: Arc<UiWeak<UIElement>>,
    moved: bool,
    released: bool,
    canceled: bool,
    capture_lost: bool,
}

struct State {
    global: Config,
    monitors: Vec<Config>,
    /// XAML root identity to owning taskbar HWND, or `AMBIGUOUS`.
    owners: Vec<(usize, isize)>,
    items: Vec<Arc<Item>>,
    pinned: Vec<Arc<Pinned>>,
    /// Buttons in the central taskbar cluster, including Start and optional Search/Task View.
    dock_parts: Vec<Arc<DockPart>>,
    /// Collapse native Search; Edge Islands retains this state while its Alt launcher is shown.
    search_hidden: bool,
    /// The native Start animated icon, styled only when the explicit option is on.
    start_icons: Vec<Arc<StartLogo>>,
    /// Bit 0 enables logo contrast, bit 1 is Windows light mode.
    start_logo_mode: u32,
    /// 0 native/full-width styles, 1 Edge Islands. This is global across monitor snapshots.
    dock_shape: u32,
    /// Icon hover motion: 0 off, 1 magnify, 2 lift, 3 quick pop.
    hover_mode: u32,
    wheel_cycle: bool,
    /// AppStacks.Enabled, carried separately from folder count so an empty setup can create one.
    can_create_folder: bool,
    /// App window that receives stack hover, drops (`proto::WBD1`) and wheel notches (`proto::WBC1`), or 0.
    receiver: isize,
    /// AppId groups from `proto::WBS1`; empty until the app sends them.
    groups: Vec<proto::StackGroup>,
    /// Optional icon snapshot, copied from WBS2. XAML bitmaps are created on each owning UI thread.
    stack_icons: Option<Arc<[proto::StackIconGroup; 4]>>,
    stack_icon_revision: u64,
    hovered: Option<Hovered>,
    drag: Option<Drag>,
    /// One handled-too pointer observer per XAML root. Weak references do not retain roots.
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
    dock_parts: Vec::new(),
    search_hidden: false,
    start_icons: Vec::new(),
    start_logo_mode: 0,
    dock_shape: 0,
    hover_mode: 0,
    wheel_cycle: false,
    can_create_folder: false,
    receiver: 0,
    groups: Vec::new(),
    stack_icons: None,
    stack_icon_revision: 0,
    hovered: None,
    drag: None,
    drag_roots: Vec::new(),
});
static ISLANDS_ACTIVE: AtomicBool = AtomicBool::new(false);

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
    islands: Option<IslandsUi>,
}

/// Decorative geometry inside Explorer's existing background grid. The grid remains below its
/// native buttons; none of these elements can receive pointer input.
struct IslandsUi {
    canvas: UiWeak<Canvas>,
    core: UiWeak<Path>,
    start: UiWeak<Path>,
    tray: UiWeak<Path>,
    last: Option<IslandsLayout>,
}

/// Native taskbar button or system button to include in the content-width central island.
struct DockPart {
    handle: InstanceHandle,
    element: UiWeak<UIElement>,
    queue: DispatcherQueue,
    root: usize,
    app: bool,
    search: AtomicBool,
    task_view: AtomicBool,
    active: AtomicBool,
    /// -1 means winBar has not changed the native Visibility.
    original_search_visibility: AtomicI32,
    original_task_view_visibility: AtomicI32,
}

struct StartLogo {
    /// XAML diagnostics handle of AnimatedVisualPlayer#Icon, not the containing button.
    handle: InstanceHandle,
    button_handle: InstanceHandle,
    icon_identity: usize,
    icon: UiWeak<UIElement>,
    queue: DispatcherQueue,
    root: usize,
    ui: Mutex<StartLogoUi>,
}

#[derive(Default)]
struct StartLogoUi {
    original_opacity: Option<f64>,
    overlay: Option<UiWeak<Path>>,
    color: Option<u32>,
    size: Option<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Span {
    left: f64,
    right: f64,
}

impl Span {
    fn width(self) -> f64 {
        self.right - self.left
    }

    fn union(self, other: Self) -> Self {
        Self {
            left: self.left.min(other.left),
            right: self.right.max(other.right),
        }
    }

    fn gap(self, other: Self) -> f64 {
        (other.left - self.right)
            .max(self.left - other.right)
            .max(0.0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct IslandsLayout {
    width: f64,
    height: f64,
    core: Span,
    start: Option<Span>,
    tray: Option<Span>,
}

/// A taskbar app button, tracked through its `IconPanel`.
struct Pinned {
    handle: InstanceHandle,
    button: UiWeak<FrameworkElement>,
    panel: UiWeak<FrameworkElement>,
    states: UiWeak<VisualStateGroup>,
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
    /// Screen point captured with that press. UI Automation bounds can lag a moving taskbar.
    folder_press_point: AtomicU64,
    /// Updated with the tile on its XAML thread; lets pointer moves suppress Explorer's preview
    /// without locking STATE or querying XAML for every mouse sample.
    folder_hover_active: AtomicBool,
    ui: Mutex<PinnedUi>,
    motion: Mutex<Motion>,
}

/// UI thread only.
#[derive(Default)]
struct PinnedUi {
    hidden_by_us: bool,
    /// Count badge or folder tile on the anchor's `IconPanel`.
    badge: Option<UiWeak<Border>>,
    /// Decorative folder-drop cue; it never receives pointer input.
    drop_cue: Option<UiWeak<Border>>,
    /// The badge is a folder tile (identity stack) rather than a count.
    folder_tile: bool,
    /// Last WBS2 revision painted into this tile, or None before it is first populated.
    image_revision: Option<u64>,
    image_mask: u8,
}

#[derive(Clone, Copy)]
struct BadgeLook {
    icon_revision: u64,
    islands: bool,
    accent_state: u32,
    accent_color: u32,
    system_light: bool,
}

impl Pinned {
    fn stack_slot(&self) -> Option<u32> {
        u32::try_from(self.stack.load(Ordering::Relaxed)).ok()
    }

    /// The folder tile covers IconPanel, but a labeled task button also has hit space around it.
    /// Treat those edge hovers as folder hovers only while the tile is actually visible.
    fn owns_folder_button_hover(&self) -> bool {
        self.folder_hover_active.load(Ordering::Relaxed)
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

    /// Click-open folders need enter/leave and click, but repeated move notices cannot open them.
    /// Avoid queueing work on the app's single message thread for every 80 ms pointer sample.
    fn stack_move_hover(&self) -> Option<StackHover> {
        let slot = self.stack_slot()?;
        let state = lock(&STATE);
        if !moves_need_stack_hover(state.config(self.root).identity_mask, &state.groups, slot) {
            return None;
        }
        Some(StackHover {
            receiver: state.receiver,
            taskbar: state.owner(self.root),
            slot,
        })
    }
}

fn moves_need_stack_hover(identity_mask: u32, groups: &[proto::StackGroup], slot: u32) -> bool {
    !(is_identity_stack_slot(identity_mask, slot)
        && groups
            .get(slot as usize)
            .is_some_and(|group| group.ids.len() >= 2 && group.open_on_click))
}

fn is_identity_stack_slot(identity_mask: u32, slot: u32) -> bool {
    slot < 4 && identity_mask & (1_u32 << slot) != 0
}

/// Only positional stacks change which native buttons are visible on hover.
fn hover_transition_needs_pinned_refresh(
    previous_identity: Option<bool>,
    current_identity: bool,
) -> bool {
    !current_identity || previous_identity == Some(false)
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

/// A task button may belong to a different XAML root than the background Grid that paints it.
/// Button layout changes are rare, so enqueue each taskbar background instead of guessing its
/// owner from the button's root. The existing per-item layout cache skips unchanged geometry.
fn refresh_islands_backgrounds() {
    if !ISLANDS_ACTIVE.load(Ordering::Relaxed) {
        return;
    }
    let items = {
        let state = lock(&STATE);
        state
            .items
            .iter()
            .filter(|item| item.background_fill)
            .cloned()
            .collect::<Vec<_>>()
    };
    for item in items {
        let queue = item.queue.clone();
        enqueue(&queue, move || apply_item(&item));
    }
}

/// Search lives in Explorer's XAML tree. Set Visibility, not Opacity, so Windows can reclaim
/// its width and center the remaining native taskbar buttons. Each button runs on its UI queue.
fn apply_search(part: &DockPart) {
    if !part.search.load(Ordering::Acquire) || !part.active.load(Ordering::Acquire) {
        return;
    }
    let hide = lock(&STATE).search_hidden;
    let Some(element) = part.element.get() else {
        return;
    };
    let Ok(current) = element.Visibility() else {
        return;
    };
    if hide {
        if current == COLLAPSED {
            return;
        }
        let _ = part.original_search_visibility.compare_exchange(
            -1,
            current.0,
            Ordering::AcqRel,
            Ordering::Acquire,
        );
        if element.SetVisibility(COLLAPSED).is_ok() {
            refresh_islands_backgrounds();
        }
    } else {
        let original = part.original_search_visibility.swap(-1, Ordering::AcqRel);
        let should_restore = original >= 0 && current.0 != original;
        if should_restore && element.SetVisibility(Visibility(original)).is_ok() {
            refresh_islands_backgrounds();
        }
    }
}

fn restore_search_part(part: &DockPart) {
    let original = part.original_search_visibility.swap(-1, Ordering::AcqRel);
    if original < 0 {
        return;
    }
    if let Some(element) = part.element.get()
        && element
            .Visibility()
            .is_ok_and(|current| current.0 != original)
    {
        let _ = element.SetVisibility(Visibility(original));
    }
}

fn refresh_search() {
    let parts = lock(&STATE)
        .dock_parts
        .iter()
        .filter(|part| part.search.load(Ordering::Acquire))
        .cloned()
        .collect::<Vec<_>>();
    for part in parts {
        let queue = part.queue.clone();
        enqueue(&queue, move || apply_search(&part));
    }
}

/// In the elevated Alt island mode, Task View lives beside Search above the taskbar. Keep the
/// native button collapsed for the whole mode, so pressing Alt cannot make the app row jump.
fn apply_task_view(part: &DockPart) {
    if !part.task_view.load(Ordering::Acquire) || !part.active.load(Ordering::Acquire) {
        return;
    }
    let hide = {
        let state = lock(&STATE);
        state.dock_shape == 1 && state.search_hidden
    };
    let Some(element) = part.element.get() else {
        return;
    };
    let Ok(current) = element.Visibility() else {
        return;
    };
    if hide {
        if current == COLLAPSED {
            return;
        }
        let _ = part.original_task_view_visibility.compare_exchange(
            -1,
            current.0,
            Ordering::AcqRel,
            Ordering::Acquire,
        );
        if element.SetVisibility(COLLAPSED).is_ok() {
            refresh_islands_backgrounds();
        }
    } else {
        let original = part
            .original_task_view_visibility
            .swap(-1, Ordering::AcqRel);
        if original >= 0
            && current.0 != original
            && element.SetVisibility(Visibility(original)).is_ok()
        {
            refresh_islands_backgrounds();
        }
    }
}

fn restore_task_view_part(part: &DockPart) {
    let original = part
        .original_task_view_visibility
        .swap(-1, Ordering::AcqRel);
    if original < 0 {
        return;
    }
    if let Some(element) = part.element.get()
        && element
            .Visibility()
            .is_ok_and(|current| current.0 != original)
    {
        let _ = element.SetVisibility(Visibility(original));
    }
}

fn refresh_task_view() {
    let parts = lock(&STATE)
        .dock_parts
        .iter()
        .filter(|part| part.task_view.load(Ordering::Acquire))
        .cloned()
        .collect::<Vec<_>>();
    for part in parts {
        let queue = part.queue.clone();
        enqueue(&queue, move || apply_task_view(&part));
    }
}

/// Readable ink over the effective taskbar tint. The translucency estimate follows winBar's
/// XAML brushes; a fully transparent style keeps Explorer's native animated icon.
fn start_logo_color(config: Config, dock_shape: u32, mode: u32) -> Option<u32> {
    if mode & 1 == 0 {
        return None;
    }
    if dock_shape == 1 && config.hide_background {
        return Some(0xFFFF_FFFF);
    }
    // A clear bar has no dependable backdrop color; Explorer's native animated logo remains
    // readable more reliably than an ink color guessed from Windows' light/dark preference.
    if config.hide_background
        && (config.accent_state == 1
            || ((2..=4).contains(&config.accent_state) && config.accent_color >> 24 == 0))
    {
        return None;
    }
    let light = mode & 2 != 0;
    let base = if light { 244 } else { 31 };
    let color = config.accent_color;
    let alpha = (color >> 24) & 255;
    let weight = if config.hide_background {
        match config.accent_state {
            2 => alpha,
            3 => alpha * 12 / 100,
            4 => alpha * 65 / 100,
            _ => 0,
        }
    } else {
        0
    };
    let r = color & 255;
    let g = (color >> 8) & 255;
    let b = (color >> 16) & 255;
    let tint_luma = (2126 * r + 7152 * g + 722 * b) / 10_000;
    let luma = (tint_luma * weight + base * (255 - weight)) / 255;
    Some(if luma < 145 {
        0xFFFF_FFFF
    } else {
        0xFF24_1C18 // #181C24 in the helper's ABGR byte order
    })
}

fn start_logo_geometry(size: f64) -> windows_core::Result<PathGeometry> {
    let geometry = PathGeometry::new()?;
    let gap = (size / 12.0).max(1.5);
    let tile = (size - gap) / 2.0;
    for (x, y) in [
        (0.0, 0.0),
        (tile + gap, 0.0),
        (0.0, tile + gap),
        (tile + gap, tile + gap),
    ] {
        let figure = PathFigure::new()?;
        figure.SetStartPoint(islands_point(x, y))?;
        figure.SetIsClosed(true)?;
        let segments = figure.Segments()?;
        islands_line(&segments, x + tile, y)?;
        islands_line(&segments, x + tile, y + tile)?;
        islands_line(&segments, x, y + tile)?;
        geometry.Figures()?.Append(&figure)?;
    }
    Ok(geometry)
}

fn new_start_overlay(icon: &UIElement, size: f64) -> windows_core::Result<Path> {
    // On Windows 11 the Start AnimatedVisualPlayer#Icon sits in a Grid. If that changes,
    // leave the native logo alone instead of inserting a floating icon elsewhere.
    let grid = parent(&icon.cast::<DependencyObject>()?)
        .and_then(|parent| parent.cast::<Grid>().ok())
        .ok_or_else(islands_error)?;
    let path = Path::new()?;
    path.cast::<UIElement>()?.SetIsHitTestVisible(false)?;
    path.cast::<UIElement>()?.SetVisibility(COLLAPSED)?;
    let frame = path.cast::<FrameworkElement>()?;
    frame.SetWidth(size)?;
    frame.SetHeight(size)?;
    frame.SetHorizontalAlignment(HorizontalAlignment(1))?;
    frame.SetVerticalAlignment(VerticalAlignment(1))?;
    path.SetData(&start_logo_geometry(size)?)?;
    grid.cast::<Panel>()?
        .Children()?
        .Append(&path.cast::<UIElement>()?)?;
    Ok(path)
}

fn apply_start_logo_ui(
    icon: Option<&UIElement>,
    ui: &mut StartLogoUi,
    color: Option<u32>,
) -> windows_core::Result<()> {
    let overlay = ui.overlay.as_ref().and_then(UiWeak::get);
    let Some(color) = color else {
        if let Some(path) = overlay {
            let _ = path
                .cast::<UIElement>()
                .and_then(|path| path.SetVisibility(COLLAPSED));
        }
        if let (Some(icon), Some(original)) = (icon, ui.original_opacity)
            && icon.Opacity()? == 0.0
        {
            icon.SetOpacity(original)?;
        }
        ui.original_opacity = None;
        ui.color = None;
        return Ok(());
    };
    let Some(icon) = icon else {
        return Ok(());
    };
    let frame = icon.cast::<FrameworkElement>()?;
    let actual = frame.ActualWidth()?.min(frame.ActualHeight()?);
    if !actual.is_finite() || actual < 16.0 {
        return Ok(());
    }
    let size = actual.min(40.0);
    let path = match overlay {
        Some(path) => path,
        None => {
            let path = new_start_overlay(icon, size)?;
            ui.overlay = UiWeak::new(&path);
            path
        }
    };
    if ui.size != Some(size) {
        let frame = path.cast::<FrameworkElement>()?;
        frame.SetWidth(size)?;
        frame.SetHeight(size)?;
        path.SetData(&start_logo_geometry(size)?)?;
        ui.size = Some(size);
    }
    if ui.color != Some(color) {
        let brush = SolidColorBrush::new()?;
        brush.SetColor(tint(color))?;
        path.cast::<Shape>()?.SetFill(&brush)?;
        ui.color = Some(color);
    }
    if ui.original_opacity.is_none() {
        ui.original_opacity = Some(icon.Opacity()?);
    }
    path.cast::<UIElement>()?.SetVisibility(VISIBLE)?;
    icon.SetOpacity(0.0)
}

fn apply_start_logo(item: &StartLogo) {
    let (mode, shape, config) = {
        let state = lock(&STATE);
        (
            state.start_logo_mode,
            state.dock_shape,
            state.config(item.root),
        )
    };
    let color = start_logo_color(config, shape, mode);
    let Ok(mut ui) = item.ui.try_lock() else {
        return;
    };
    let icon = item.icon.get();
    let _ = apply_start_logo_ui(icon.as_ref(), &mut ui, color);
}

fn refresh_start_logos() {
    let icons = lock(&STATE).start_icons.clone();
    for item in icons {
        let queue = item.queue.clone();
        enqueue(&queue, move || apply_start_logo(&item));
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

fn black_brush() -> windows_core::Result<Brush> {
    let brush = SolidColorBrush::new()?;
    brush.SetColor(Color {
        a: 255,
        r: 0,
        g: 0,
        b: 0,
    })?;
    brush.cast()
}

fn islands_error() -> windows_core::Error {
    crate::E_FAIL.into()
}

/// Local XAML coordinates, so a change in DPI or Explorer's own layout cannot shift the island.
fn span_in_background(element: &UIElement, surface: &UIElement) -> Option<Span> {
    if element.Visibility().ok()? != VISIBLE {
        return None;
    }
    let framework = element.cast::<FrameworkElement>().ok()?;
    let width = framework.ActualWidth().ok()?;
    let height = framework.ActualHeight().ok()?;
    if !width.is_finite() || !height.is_finite() || width < 8.0 || height < 8.0 {
        return None;
    }
    let transformed = element
        .TransformToVisual(surface)
        .and_then(|transform: GeneralTransform| {
            transform.TransformBounds(Rect {
                x: 0.0,
                y: 0.0,
                width: width as f32,
                height: height as f32,
            })
        })
        .ok()?;
    if !usable(&transformed) {
        return None;
    }
    Some(Span {
        left: f64::from(transformed.x),
        right: f64::from(transformed.x + transformed.width),
    })
}

fn screen_bounds(element: &UIElement) -> Option<Rect> {
    if element.Visibility().ok()? != VISIBLE {
        return None;
    }
    let peer = FrameworkElementAutomationPeer::CreatePeerForElement(element).ok()?;
    let bounds = peer.GetBoundingRectangle().ok()?;
    usable(&bounds).then_some(bounds)
}

/// A task button can live in a different XAML root from BackgroundFill. Its own automation
/// peer can also be absent, even while the root has a valid screen rectangle. Measure the
/// button inside that root and project through the root's screen bounds instead.
fn span_via_xaml_root(element: &UIElement, surface: Rect, width: f64) -> Option<Span> {
    if element.Visibility().ok()? != VISIBLE {
        return None;
    }
    let frame = element.cast::<FrameworkElement>().ok()?;
    let element_width = frame.ActualWidth().ok()?;
    let element_height = frame.ActualHeight().ok()?;
    if element_width < 8.0 || element_height < 8.0 {
        return None;
    }
    let root = element
        .cast::<IUIElement10>()
        .ok()?
        .XamlRoot()
        .ok()?
        .Content()
        .ok()?;
    let root_frame = root.cast::<FrameworkElement>().ok()?;
    let root_width = root_frame.ActualWidth().ok()?;
    let root_height = root_frame.ActualHeight().ok()?;
    if root_width < 200.0 || root_height < 20.0 {
        return None;
    }
    let root_screen = screen_bounds(&root)?;
    let local = element
        .TransformToVisual(&root)
        .and_then(|transform: GeneralTransform| {
            transform.TransformBounds(Rect {
                x: 0.0,
                y: 0.0,
                width: element_width as f32,
                height: element_height as f32,
            })
        })
        .ok()?;
    if !usable(&local) {
        return None;
    }
    let scale_x = f64::from(root_screen.width) / root_width;
    let scale_y = f64::from(root_screen.height) / root_height;
    let bounds = Rect {
        x: (f64::from(root_screen.x) + f64::from(local.x) * scale_x) as f32,
        y: (f64::from(root_screen.y) + f64::from(local.y) * scale_y) as f32,
        width: (f64::from(local.width) * scale_x) as f32,
        height: (f64::from(local.height) * scale_y) as f32,
    };
    span_from_screen(bounds, surface, width)
}

fn button_span(
    element: &UIElement,
    surface: &UIElement,
    surface_screen: Option<Rect>,
    width: f64,
    same_root: bool,
) -> Option<Span> {
    let valid =
        |span: &Span| span.left >= -2.0 && span.right <= width + 2.0 && span.width() <= 320.0;
    let direct = same_root
        .then(|| span_in_background(element, surface))
        .flatten();
    direct
        .filter(valid)
        .or_else(|| {
            let screen = surface_screen?;
            let bounds = screen_bounds(element)?;
            span_from_screen(bounds, screen, width).filter(valid)
        })
        .or_else(|| span_via_xaml_root(element, surface_screen?, width).filter(valid))
}

/// Windows UI Automation and HWND bounds use screen pixels; the background Grid uses DIPs.
/// The Grid's own screen bounds provide both its origin and DPI scale, including when Explorer
/// insets the taskbar background on a secondary display.
fn screen_span_to_surface(span: Span, surface: Span, width: f64) -> Option<Span> {
    if !span.left.is_finite()
        || !span.right.is_finite()
        || !surface.left.is_finite()
        || !surface.right.is_finite()
        || !width.is_finite()
        || span.width() <= 0.0
        || surface.width() < 200.0
        || width < 200.0
    {
        return None;
    }
    let scale = width / surface.width();
    let result = Span {
        left: (span.left - surface.left) * scale,
        right: (span.right - surface.left) * scale,
    };
    (result.left >= -2.0 && result.right <= width + 2.0 && result.width() >= 8.0).then_some(result)
}

fn span_from_screen(bounds: Rect, surface: Rect, width: f64) -> Option<Span> {
    if !usable(&bounds) || !usable(&surface) {
        return None;
    }
    // Reject a similarly placed control on a monitor above or below this taskbar.
    let center_y = f64::from(bounds.y + bounds.height / 2.0);
    let top = f64::from(surface.y);
    let bottom = f64::from(surface.y + surface.height);
    if center_y < top - 12.0 || center_y > bottom + 12.0 {
        return None;
    }
    screen_span_to_surface(
        Span {
            left: f64::from(bounds.x),
            right: f64::from(bounds.x + bounds.width),
        },
        Span {
            left: f64::from(surface.x),
            right: f64::from(surface.x + surface.width),
        },
        width,
    )
}

fn native_part(bar: HWND, class: &str) -> Option<HWND> {
    let class = wide(class);
    let mut parents = vec![bar];
    let mut visited = 0;
    // Explorer nests MSTaskSwWClass under ReBarWindow32 and may nest Start in its XAML host.
    // This bounded search runs only if XAML geometry was unavailable; it never polls Explorer.
    for _ in 0..3 {
        let mut next = Vec::new();
        for parent in parents {
            let found = unsafe {
                FindWindowExW(
                    parent,
                    core::ptr::null_mut(),
                    PCWSTR(class.as_ptr()),
                    PCWSTR::null(),
                )
            };
            if !found.is_null() {
                return Some(found);
            }
            let mut child = core::ptr::null_mut();
            while visited < 64 {
                child = unsafe { FindWindowExW(parent, child, PCWSTR::null(), PCWSTR::null()) };
                if child.is_null() {
                    break;
                }
                let mut actual = [0u16; 64];
                let length =
                    unsafe { GetClassNameW(child, windows_core::PWSTR(actual.as_mut_ptr()), 64) };
                if actual
                    .iter()
                    .copied()
                    .take(length.max(0) as usize)
                    .eq(class.iter().copied().take_while(|unit| *unit != 0))
                {
                    return Some(child);
                }
                next.push(child);
                visited += 1;
            }
        }
        parents = next;
    }
    None
}

fn native_part_span(bar: HWND, class: &str, surface: Rect, width: f64) -> Option<Span> {
    let child = native_part(bar, class)?;
    let mut bounds = RECT::default();
    if !unsafe { GetWindowRect(child, &mut bounds) }.as_bool() {
        return None;
    }
    span_from_screen(
        Rect {
            x: bounds.left as f32,
            y: bounds.top as f32,
            width: (bounds.right - bounds.left) as f32,
            height: (bounds.bottom - bounds.top) as f32,
        },
        surface,
        width,
    )
}

fn islands_bar(root: usize, background: &UIElement) -> Option<HWND> {
    let mapped = lock(&STATE).owner(root);
    if mapped > 0 && is_taskbar(mapped as HWND) {
        return Some(mapped as HWND);
    }
    let peer_owner = owner_from_element(background);
    if peer_owner > 0 && is_taskbar(peer_owner as HWND) {
        return Some(peer_owner as HWND);
    }
    let bars = taskbars();
    bars.first().copied().filter(|_| bars.len() == 1)
}

/// Expand from individual app buttons into adjacent Start/Search/Task View controls. A broad
/// native task-list HWND is not a button: it can contain hundreds of pixels of empty spacer.
fn app_cluster(parts: &[(Span, bool)], width: f64) -> Option<Span> {
    let mut apps = parts
        .iter()
        .filter(|(span, app)| *app && span.width() <= 320.0)
        .map(|(span, _)| *span)
        .collect::<Vec<_>>();
    apps.sort_by(|a, b| a.left.total_cmp(&b.left));
    let mut groups = Vec::<(Span, usize)>::new();
    for app in apps {
        if let Some((span, count)) = groups.last_mut()
            && span.gap(app) <= 14.0
        {
            *span = span.union(app);
            *count += 1;
        } else {
            groups.push((app, 1));
        }
    }
    let mut cluster = groups
        .into_iter()
        .max_by(|a, b| {
            a.1.cmp(&b.1)
                .then_with(|| a.0.width().total_cmp(&b.0.width()))
                .then_with(|| {
                    let ac = (a.0.left + a.0.right) / 2.0;
                    let bc = (b.0.left + b.0.right) / 2.0;
                    (bc - width / 2.0)
                        .abs()
                        .total_cmp(&(ac - width / 2.0).abs())
                })
        })?
        .0;
    for _ in 0..parts.len() {
        let mut grew = false;
        for &(part, app) in parts {
            if !app && cluster.gap(part) <= 14.0 && cluster.union(part).width() <= width * 0.78 {
                let expanded = cluster.union(part);
                if expanded != cluster {
                    cluster = expanded;
                    grew = true;
                }
            }
        }
        if !grew {
            break;
        }
    }
    Some(cluster)
}

/// When the Windows Start/Search controls are detached from the app row, give their nearest
/// left-hand cluster its own compact backing rather than filling the intervening desktop.
fn detached_start(parts: &[(Span, bool)], app: Span) -> Option<Span> {
    let mut parts = parts
        .iter()
        .filter(|(span, is_app)| !is_app && span.right + 14.0 < app.left && span.width() <= 320.0)
        .map(|(span, _)| *span)
        .collect::<Vec<_>>();
    parts.sort_by(|a, b| b.right.total_cmp(&a.right));
    let mut cluster = *parts.first()?;
    for part in parts.into_iter().skip(1) {
        if cluster.gap(part) > 14.0 {
            break;
        }
        cluster = cluster.union(part);
    }
    Some(cluster)
}

fn padded_span(span: Span, padding: f64, minimum: f64, width: f64) -> Option<Span> {
    if !span.left.is_finite() || !span.right.is_finite() || span.width() < 8.0 || width < minimum {
        return None;
    }
    let center = (span.left + span.right) / 2.0;
    let wanted = (span.width() + padding * 2.0).max(minimum).min(width);
    let left = (center - wanted / 2.0).clamp(0.0, width - wanted).round();
    Some(Span {
        left,
        right: (left + wanted).round(),
    })
}

fn build_island_layout(
    width: f64,
    height: f64,
    app_content: Span,
    start_content: Option<Span>,
    tray_content: Option<Span>,
) -> Option<IslandsLayout> {
    let mut core = padded_span(app_content, 16.0, 150.0, width)?;
    let mut start = start_content.and_then(|span| padded_span(span, 8.0, 52.0, width));
    if let Some(left) = start
        && core.left - left.right < ISLANDS_MIN_GAP
    {
        core = core.union(left);
        start = None;
    }
    let mut tray = tray_content.and_then(|span| padded_span(span, 12.0, 44.0, width));
    if let (Some(raw_tray), Some(right)) = (tray_content, tray.as_mut()) {
        // Keep a clear gap between the curved shoulder tips. Trim decorative padding first;
        // only genuinely crowded native controls need one backing surface.
        if raw_tray.left - app_content.right >= ISLANDS_MIN_GAP + ISLANDS_INNER_PAD * 2.0 {
            let middle = (app_content.right + raw_tray.left) / 2.0;
            core.right = core.right.min(middle - ISLANDS_MIN_GAP / 2.0);
            right.left = right.left.max(middle + ISLANDS_MIN_GAP / 2.0);
        } else if right.left < core.right + ISLANDS_MIN_GAP {
            // Truly crowded native controls get a single backing surface, not clipped icons.
            core = core.union(*right);
            tray = None;
        }
    }
    Some(IslandsLayout {
        width,
        height,
        core,
        start,
        tray,
    })
}

fn tray_content_or_frame(
    visible_controls: Option<Span>,
    frame: Option<Span>,
    app_content: Span,
    width: f64,
) -> Option<Span> {
    visible_controls.or_else(|| {
        // The frame can start in a long empty spacer. It is a safe estimate only when it
        // already stands apart from the measured app controls.
        frame.filter(|span| {
            span.width() <= width * 0.6
                && span.left - app_content.right >= ISLANDS_MIN_GAP + ISLANDS_INNER_PAD * 2.0
        })
    })
}

fn islands_layout(background: &UIElement, root: usize) -> Option<IslandsLayout> {
    // Measure against the exact Grid that owns our Canvas, not BackgroundFill. Explorer may
    // inset or transform the rectangle independently of its container.
    let surface = parent(&background.cast::<DependencyObject>().ok()?)?
        .cast::<UIElement>()
        .ok()?;
    let frame = surface.cast::<FrameworkElement>().ok()?;
    let width = (frame.ActualWidth().ok()? * 2.0).round() / 2.0;
    let height = (frame.ActualHeight().ok()? * 2.0).round() / 2.0;
    if !width.is_finite()
        || !height.is_finite()
        || width < 200.0
        || !(40.0..=128.0).contains(&height)
    {
        return None;
    }
    let (parts, pinned, tray_items, config) = {
        let state = lock(&STATE);
        (
            state.dock_parts.clone(),
            state.pinned.clone(),
            state
                .items
                .iter()
                .filter(|item| item.bit != 0)
                .cloned()
                .collect::<Vec<_>>(),
            state.config(root),
        )
    };
    // The background Grid and task buttons are sometimes in different XAML roots. Prefer
    // individual button rectangles over the much wider native task-list container.
    let surface_screen = screen_bounds(&surface);
    let mut measured = parts
        .iter()
        .filter_map(|part| {
            let element = part.element.get()?;
            let span = button_span(&element, &surface, surface_screen, width, part.root == root)?;
            Some((span, part.app))
        })
        .collect::<Vec<_>>();
    if !measured.iter().any(|(_, app)| *app) {
        measured.extend(pinned.iter().filter_map(|item| {
            let button = item.button.get()?.cast::<UIElement>().ok()?;
            let span = button_span(&button, &surface, surface_screen, width, item.root == root)?;
            Some((span, true))
        }));
    }
    let tray_available = config.tray_mask & proto::TRAY_ALL == 0
        && config.tray_mask & ISLANDS_TRAY_PARTS != ISLANDS_TRAY_PARTS;
    let measured_tray = |full_frame: bool| {
        if !tray_available {
            return None;
        }
        tray_items
            .iter()
            .filter(|item| {
                item.root == root
                    && (item.bit == proto::TRAY_ALL) == full_frame
                    && config.tray_mask & item.bit == 0
            })
            .filter_map(|item| item.element.get())
            .filter_map(|element| span_in_background(&element, &surface))
            .filter(|span| span.left > width * 0.45 && span.right <= width + 2.0)
            .reduce(Span::union)
    };
    // The full SystemTrayFrame can include a wide empty leading column. The individual visible
    // controls define the island; consult native geometry only if Explorer does not expose them
    // in the same XAML root as BackgroundFill.
    let mut tray_content = measured_tray(false);
    if tray_available
        && tray_content.is_none()
        && let Some(screen) = surface_screen
    {
        tray_content = tray_items
            .iter()
            .filter(|item| item.bit != proto::TRAY_ALL && config.tray_mask & item.bit == 0)
            .filter_map(|item| item.element.get())
            .filter_map(|element| screen_bounds(&element))
            .filter_map(|bounds| span_from_screen(bounds, screen, width))
            .filter(|span| span.left > width * 0.45 && span.width() <= width * 0.6)
            .reduce(Span::union);
    }
    if let Some(screen) = surface_screen
        && let Some(bar) = islands_bar(root, background)
    {
        if measured.iter().any(|(_, app)| *app)
            && let Some(start) = native_part_span(bar, "Start", screen, width)
            && start.width() <= 100.0
            && !measured
                .iter()
                .any(|(span, app)| !app && span.gap(start) < 4.0)
        {
            measured.push((start, false));
        }
        if tray_available && tray_content.is_none() {
            tray_content = native_part_span(bar, "TrayNotifyWnd", screen, width)
                .filter(|span| span.left > width * 0.45 && span.width() <= width * 0.6);
        }
    }
    let app_content = app_cluster(&measured, width)?;
    let start_content = detached_start(&measured, app_content);
    tray_content = tray_content_or_frame(tray_content, measured_tray(true), app_content, width);
    if tray_available && tray_content.is_none() {
        // A visible native right area must not float over the desktop without a backing island.
        // Keep Explorer's original surface until its geometry can be measured again.
        return None;
    }
    build_island_layout(width, height, app_content, start_content, tray_content)
}

fn create_islands(background: &UIElement) -> windows_core::Result<IslandsUi> {
    let container = parent(&background.cast::<DependencyObject>()?).ok_or_else(islands_error)?;
    let grid = container.cast::<Grid>()?;
    let canvas = Canvas::new()?;
    canvas.cast::<UIElement>()?.SetIsHitTestVisible(false)?;
    canvas
        .cast::<FrameworkElement>()?
        .SetHorizontalAlignment(HorizontalAlignment(0))?;
    canvas
        .cast::<FrameworkElement>()?
        .SetVerticalAlignment(VerticalAlignment(0))?;
    let black = black_brush()?;
    let make = || -> windows_core::Result<Path> {
        let path = Path::new()?;
        path.cast::<Shape>()?.SetFill(&black)?;
        path.cast::<UIElement>()?.SetIsHitTestVisible(false)?;
        Ok(path)
    };
    let core = make()?;
    let start = make()?;
    let tray = make()?;
    let children = canvas.cast::<Panel>()?.Children()?;
    for path in [&core, &start, &tray] {
        children.Append(&path.cast::<UIElement>()?)?;
    }
    let islands = IslandsUi {
        canvas: UiWeak::new(&canvas).ok_or_else(islands_error)?,
        core: UiWeak::new(&core).ok_or_else(islands_error)?,
        start: UiWeak::new(&start).ok_or_else(islands_error)?,
        tray: UiWeak::new(&tray).ok_or_else(islands_error)?,
        last: None,
    };
    // Insert only after every object was created: a failed setup leaves Explorer's original fill.
    // The canvas is a background surface. App buttons and tray controls are siblings in this
    // Grid, so appending would paint opaque black over their icons even though hit testing is off.
    grid.cast::<Panel>()?
        .Children()?
        .InsertAt(0, &canvas.cast::<UIElement>()?)?;
    Ok(islands)
}

fn islands_point(x: f64, y: f64) -> Point {
    Point {
        x: x as f32,
        y: y as f32,
    }
}

fn islands_line(
    segments: &windows_collections::IVector<PathSegment>,
    x: f64,
    y: f64,
) -> windows_core::Result<()> {
    let segment = LineSegment::new()?;
    segment.SetPoint(islands_point(x, y))?;
    segments.Append(&segment.cast::<PathSegment>()?)
}

fn islands_curve(
    segments: &windows_collections::IVector<PathSegment>,
    control1: Point,
    control2: Point,
    end: Point,
) -> windows_core::Result<()> {
    let segment = BezierSegment::new()?;
    segment.SetPoint1(control1)?;
    segment.SetPoint2(control2)?;
    segment.SetPoint3(end)?;
    segments.Append(&segment.cast::<PathSegment>()?)
}

/// Edge Islands outline: one fill per island keeps the top corners and bottom concave
/// shoulders continuous, without the seams and square feet of overlapping Borders.
fn islands_outline(
    body_width: f64,
    height: f64,
    radius: f64,
) -> windows_core::Result<PathGeometry> {
    let e = ISLANDS_SHOULDER.min(height / 4.0);
    let r = radius.min(body_width / 2.0).min(height - e);
    let left = e;
    let right = e + body_width;
    let k = 0.552_284_75;
    let geometry = PathGeometry::new()?;
    let figure = PathFigure::new()?;
    figure.SetStartPoint(islands_point(left + r, 0.0))?;
    figure.SetIsClosed(true)?;
    let segments = figure.Segments()?;
    islands_line(&segments, right - r, 0.0)?;
    islands_curve(
        &segments,
        islands_point(right - r + k * r, 0.0),
        islands_point(right, r - k * r),
        islands_point(right, r),
    )?;
    islands_line(&segments, right, height - e)?;
    islands_curve(
        &segments,
        islands_point(right, height - e + k * e),
        islands_point(right + e - k * e, height),
        islands_point(right + e, height),
    )?;
    islands_line(&segments, 0.0, height)?;
    islands_curve(
        &segments,
        islands_point(k * e, height),
        islands_point(left, height - e + k * e),
        islands_point(left, height - e),
    )?;
    islands_line(&segments, left, r)?;
    islands_curve(
        &segments,
        islands_point(left, r - k * r),
        islands_point(left + r - k * r, 0.0),
        islands_point(left + r, 0.0),
    )?;
    geometry.Figures()?.Append(&figure)?;
    Ok(geometry)
}

fn place_islands(
    path: &Path,
    body: Span,
    bottom: f64,
    height: f64,
    radius: f64,
) -> windows_core::Result<()> {
    let geometry = islands_outline(body.width(), height, radius)?;
    let frame = path.cast::<FrameworkElement>()?;
    frame.SetWidth(body.width() + ISLANDS_SHOULDER * 2.0)?;
    frame.SetHeight(height)?;
    path.SetData(&geometry)?;
    Canvas::SetLeft(path, body.left - ISLANDS_SHOULDER)?;
    Canvas::SetTop(path, bottom - height)
}

fn show_tray(ui: &IslandsUi, tray: Option<Span>, height: f64) -> windows_core::Result<()> {
    let panel = ui.tray.get().ok_or_else(islands_error)?;
    panel
        .cast::<UIElement>()?
        .SetVisibility(if tray.is_some() { VISIBLE } else { COLLAPSED })?;
    if let Some(tray) = tray {
        place_islands(
            &panel,
            tray,
            height,
            height.min(ISLANDS_TRAY_HEIGHT),
            ISLANDS_TRAY_RADIUS,
        )?;
    }
    Ok(())
}

fn show_start(ui: &IslandsUi, start: Option<Span>, height: f64) -> windows_core::Result<()> {
    let panel = ui.start.get().ok_or_else(islands_error)?;
    panel
        .cast::<UIElement>()?
        .SetVisibility(if start.is_some() { VISIBLE } else { COLLAPSED })?;
    if let Some(start) = start {
        place_islands(
            &panel,
            start,
            height,
            height.min(ISLANDS_CORE_HEIGHT),
            ISLANDS_CORE_RADIUS,
        )?;
    }
    Ok(())
}

fn update_islands(ui: &mut IslandsUi, layout: IslandsLayout) -> windows_core::Result<()> {
    if ui.last == Some(layout) {
        return Ok(());
    }
    let (Some(canvas), Some(core)) = (ui.canvas.get(), ui.core.get()) else {
        return Err(islands_error());
    };
    let frame = canvas.cast::<FrameworkElement>()?;
    frame.SetWidth(layout.width)?;
    frame.SetHeight(layout.height)?;
    let core_height = layout.height.min(ISLANDS_CORE_HEIGHT);
    place_islands(
        &core,
        layout.core,
        layout.height,
        core_height,
        ISLANDS_CORE_RADIUS,
    )?;
    show_start(ui, layout.start, layout.height)?;
    show_tray(ui, layout.tray, layout.height)?;
    ui.last = Some(layout);
    Ok(())
}

fn remove_islands(ui: &mut ItemUi) {
    let Some(islands) = ui.islands.take() else {
        return;
    };
    let Some(canvas) = islands.canvas.get() else {
        return;
    };
    let _ = canvas
        .cast::<UIElement>()
        .and_then(|e| e.SetVisibility(COLLAPSED));
    if let Some(panel) = canvas
        .cast::<DependencyObject>()
        .ok()
        .as_ref()
        .and_then(parent)
        .and_then(|p| p.cast::<Panel>().ok())
        && let Ok(children) = panel.Children()
        && let Ok(canvas_element) = canvas.cast::<UIElement>()
    {
        let mut index = 0;
        if children
            .IndexOf(&canvas_element, &mut index)
            .unwrap_or(false)
        {
            let _ = children.RemoveAt(index);
        }
    }
}

fn apply_islands(item: &Item, background: &UIElement, ui: &mut ItemUi, enabled: bool) -> bool {
    if !enabled {
        remove_islands(ui);
        return false;
    }
    let Some(layout) = islands_layout(background, item.root) else {
        remove_islands(ui);
        return false;
    };
    if ui.islands.is_none() {
        ui.islands = create_islands(background).ok();
    }
    if let Some(islands) = ui.islands.as_mut()
        && update_islands(islands, layout).is_ok()
    {
        return true;
    }
    remove_islands(ui);
    false
}

/// Runs on the element's UI thread. One system brush on the existing rectangle: no window, timer or surface.
fn apply_item(item: &Item) {
    let Some(element) = item.element.get() else {
        return;
    };
    let Ok(mut ui) = item.ui.try_lock() else {
        return;
    };
    let (config, islands) = {
        let state = lock(&STATE);
        (state.config(item.root), state.dock_shape == 1)
    };
    let _ = apply_item_ui(item, &element, &mut ui, config, islands);
}

fn apply_item_ui(
    item: &Item,
    element: &UIElement,
    ui: &mut ItemUi,
    config: Config,
    islands: bool,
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
    let islands_requested = islands && config.hide_background && item.background_fill;
    let islands_installed = if item.background_fill {
        apply_islands(item, element, ui, islands_requested)
    } else {
        false
    };
    let custom_fill = config.hide_background
        && item.background_fill
        && !islands_requested
        && (2..=4).contains(&config.accent_state);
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
    let opacity = if islands_installed
        || (!item.background_fill && islands && config.hide_background)
        || (!custom_fill && config.hide_background && !islands)
    {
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
    let (Some(button), Some(states)) = (item.button.get(), item.states.get()) else {
        return;
    };
    // A button still being created has no running state yet (C++ returns here too).
    if states.CurrentState().is_err() {
        return;
    }
    let Ok(mut ui) = item.ui.try_lock() else {
        return;
    };
    let (config, islands, system_light, groups, icons, icon_revision, hovered, siblings) = {
        let state = lock(&STATE);
        let config = state.config(item.root);
        let islands = state.dock_shape == 1;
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
        (
            config,
            islands,
            state.start_logo_mode & 2 != 0,
            groups,
            state.stack_icons.clone(),
            state.stack_icon_revision,
            hovered,
            siblings,
        )
    };
    let pinned_only = pinned_only(&states);
    let (position, pinned_before) = position_in_row(&button, &siblings);
    let mut stack = position
        .filter(|_| config.collapse_stacks)
        .and_then(|position| stacks::stack_for_position(position, config.stack_ranges));
    if config.collapse_stacks && config.identity_mask != 0 && !item.app_id.is_empty() {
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
    let _ = update_badge(
        item,
        &mut ui,
        stack,
        expanded,
        &groups,
        icons.as_deref(),
        BadgeLook {
            icon_revision,
            islands,
            accent_state: config.accent_state,
            accent_color: config.accent_color,
            system_light,
        },
    );
    let folder_visible = stack.is_some_and(|s| s.identity && s.anchor)
        && ui.folder_tile
        && ui
            .badge
            .as_ref()
            .and_then(UiWeak::get)
            .and_then(|badge| badge.cast::<UIElement>().ok())
            .and_then(|badge| badge.Visibility().ok())
            .is_some_and(|visibility| visibility == VISIBLE);
    item.folder_hover_active
        .store(folder_visible, Ordering::Relaxed);
    if !folder_visible {
        item.tile_pressed.store(false, Ordering::Relaxed);
    }
    // By the button's real visibility, as C++: Explorer may collapse a button itself (then it is not
    // ours to show) or show one we hid (then it is collapsed again).
    let visible = button
        .cast::<UIElement>()
        .and_then(|e| e.Visibility())
        .is_ok_and(|v| v == VISIBLE);
    let mut visibility_changed = false;
    if should_hide && visible {
        hover(item, Some(false));
        if set_visibility(&button, COLLAPSED).is_ok() {
            ui.hidden_by_us = true;
            visibility_changed = true;
        }
    } else if !should_hide && ui.hidden_by_us {
        ui.hidden_by_us = false;
        visibility_changed = set_visibility(&button, VISIBLE).is_ok();
    }
    drop(ui);
    if visibility_changed {
        refresh_islands_backgrounds();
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
            .get()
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
    icons: Option<&[proto::StackIconGroup; 4]>,
    look: BadgeLook,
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
        ui.image_revision = None;
        ui.image_mask = 0;
    }
    if badge.is_none()
        && let Some(anchor) = anchor
        && let Some(panel) = item.panel.get()
        && panel.cast::<Grid>().is_ok()
        && let Ok(panel) = panel.cast::<Panel>()
    {
        let created = stacks::build_badge(anchor.identity)?;
        panel.Children()?.Append(&created.cast::<UIElement>()?)?;
        // Subscribe after attaching the tile to the live taskbar XAML tree. Some Explorer builds
        // do not deliver routed input to handlers attached while the element is still detached.
        if anchor.identity {
            watch_folder_tile(&created.cast()?, item);
        }
        ui.badge = UiWeak::new(&created);
        ui.folder_tile = anchor.identity;
        ui.image_revision = None;
        ui.image_mask = 0;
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
            let (color, glyphs, count) = groups
                .get(anchor.slot as usize)
                .map_or((0, [0; 4], 0), |g| (g.color, g.glyphs, g.ids.len() as u32));
            let icon_group = icons.and_then(|groups| groups.get(anchor.slot as usize));
            if ui.image_revision != Some(look.icon_revision) {
                ui.image_mask = if stacks::paint_folder_icons(&badge, icon_group).is_ok() {
                    icon_group.map_or(0, |g| g.mask)
                } else {
                    let _ = stacks::paint_folder_icons(&badge, None);
                    0
                };
                ui.image_revision = Some(look.icon_revision);
            }
            stacks::paint_folder(
                &badge,
                color,
                glyphs,
                count,
                ui.image_mask,
                stacks::FolderLook {
                    islands: look.islands,
                    accent_state: look.accent_state,
                    accent_color: look.accent_color,
                    system_light: look.system_light,
                },
            )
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

fn handle_from(diag: &IXamlDiagnostics, element: &UIElement) -> Option<InstanceHandle> {
    let object = element.cast::<IInspectable>().ok()?;
    unsafe { diag.GetHandleFromIInspectable(&object) }
        .ok()
        .filter(|handle| *handle != 0)
}

fn start_button_for_icon(icon: &UIElement) -> Option<UIElement> {
    let mut current = icon.cast::<DependencyObject>().ok()?;
    for _ in 0..7 {
        current = parent(&current)?;
        if class_name(&current) != "Taskbar.ExperienceToggleButton" {
            continue;
        }
        let button = current.cast::<UIElement>().ok()?;
        if is_start_button(&button) {
            return Some(button);
        }
        return None;
    }
    None
}

fn is_start_button(button: &UIElement) -> bool {
    FrameworkElementAutomationPeer::CreatePeerForElement(button)
        .and_then(|peer| peer.GetAutomationId())
        .is_ok_and(|id| id == "StartButton")
}

fn is_task_view_button(button: &UIElement) -> bool {
    FrameworkElementAutomationPeer::CreatePeerForElement(button)
        .and_then(|peer| peer.GetAutomationId())
        .is_ok_and(|id| id == "TaskViewButton")
}

fn start_icon_under(button: &UIElement) -> Option<UIElement> {
    // The Start button may be reported before its icon, or vice versa. A bounded walk covers
    // both add orders without polling Explorer or touching unrelated taskbar buttons.
    let mut pending = vec![(button.cast::<DependencyObject>().ok()?, 0_u8)];
    let mut seen = 0;
    while let Some((node, depth)) = pending.pop() {
        seen += 1;
        if seen > 64 {
            break;
        }
        // The diagnostics event identifies the ancestor as LaunchListButton. Its animated
        // player is the Start glyph; this walk is only used for that exact button.
        if depth > 0 && class_name(&node) == "Microsoft.UI.Xaml.Controls.AnimatedVisualPlayer" {
            return node.cast::<UIElement>().ok();
        }
        if depth >= 7 {
            continue;
        }
        let count = VisualTreeHelper::GetChildrenCount(&node)
            .unwrap_or(0)
            .min(16);
        for index in (0..count).rev() {
            if let Ok(child) = VisualTreeHelper::GetChild(&node, index) {
                pending.push((child, depth + 1));
            }
        }
    }
    None
}

fn track_start_logo(
    diag: &IXamlDiagnostics,
    icon: UIElement,
    handle: InstanceHandle,
    known_button: Option<UIElement>,
) {
    let Some(button) = known_button.or_else(|| start_button_for_icon(&icon)) else {
        return;
    };
    let (Some(weak), Ok(queue)) = (UiWeak::new(&icon), DispatcherQueue::GetForCurrentThread())
    else {
        return;
    };
    let root = root_identity(&icon);
    let icon_identity = identity(&icon);
    let item = Arc::new(StartLogo {
        handle,
        button_handle: handle_from(diag, &button).unwrap_or(0),
        icon_identity,
        icon: weak,
        queue,
        root,
        ui: Mutex::new(StartLogoUi::default()),
    });
    {
        let mut state = lock(&STATE);
        if state
            .start_icons
            .iter()
            .any(|known| known.handle == item.handle || known.icon_identity == icon_identity)
        {
            return;
        }
        state.start_icons.push(item.clone());
    }
    let _ = remember_owner(root, owner_from_element(&button));
    let target = Arc::downgrade(&item);
    if let Ok(revoker) = icon.cast::<FrameworkElement>().and_then(|frame| {
        frame.SizeChanged(move |_, _| {
            guard((), || {
                if let Some(item) = target.upgrade() {
                    apply_start_logo(&item);
                }
            });
        })
    }) {
        core::mem::forget(revoker);
    }
    if let (Ok(callbacks), Ok(property)) = (
        icon.cast::<IDependencyObject2>(),
        UIElement::OpacityProperty(),
    ) {
        let target = Arc::downgrade(&item);
        let _ = callbacks.RegisterPropertyChangedCallback(
            &property,
            &DependencyPropertyChangedCallback::new(move |_, _| {
                guard((), || {
                    if let Some(item) = target.upgrade() {
                        apply_start_logo(&item);
                    }
                });
            }),
        );
    }
    let queue = item.queue.clone();
    enqueue(&queue, move || apply_start_logo(&item));
}

/// Recent Windows builds put Search inside a TaskbarExtensionElement rather than using the
/// older SearchBoxButton. The extension also hosts unrelated controls, including the tray, so
/// only a descendant with this exact type identifies the Search host.
const MODERN_SEARCH_TYPE: &str = "SearchUx.SearchUI.SearchButtonControl";

fn search_extension_ancestor(element: &UIElement) -> Option<UIElement> {
    let mut node = element.cast::<DependencyObject>().ok()?;
    for _ in 0..8 {
        node = parent(&node)?;
        if class_name(&node) == "Taskbar.TaskbarExtensionElement" {
            return node.cast::<UIElement>().ok();
        }
    }
    None
}

fn extension_contains_search(element: &UIElement) -> bool {
    let Ok(root) = element.cast::<DependencyObject>() else {
        return false;
    };
    let mut pending = vec![(root, 0_u8)];
    let mut seen = 0;
    while let Some((node, depth)) = pending.pop() {
        seen += 1;
        if seen > 64 {
            break;
        }
        if depth > 0 && class_name(&node) == MODERN_SEARCH_TYPE {
            return true;
        }
        if depth >= 6 {
            continue;
        }
        let count = VisualTreeHelper::GetChildrenCount(&node)
            .unwrap_or(0)
            .min(16);
        for index in (0..count).rev() {
            if let Ok(child) = VisualTreeHelper::GetChild(&node, index) {
                pending.push((child, depth + 1));
            }
        }
    }
    false
}

/// A XAML element was added somewhere in Explorer. Called for every element: keep the miss path cheap.
pub(crate) fn on_added(diag: &IXamlDiagnostics, element: &VisualElement) {
    if equals(&element.Name, "IconPanel") {
        track_pinned(diag, element.Handle);
        return;
    }
    if equals(&element.Name, "Icon")
        && equals(
            &element.Type,
            "Microsoft.UI.Xaml.Controls.AnimatedVisualPlayer",
        )
    {
        if let Some(icon) =
            element_from(diag, element.Handle).and_then(|o| o.cast::<UIElement>().ok())
        {
            track_start_logo(diag, icon, element.Handle, None);
        }
        return;
    }
    if equals(&element.Type, MODERN_SEARCH_TYPE) {
        if let Some(host) = element_from(diag, element.Handle)
            .and_then(|object| object.cast::<UIElement>().ok())
            .and_then(|content| search_extension_ancestor(&content))
            && let Some(handle) = handle_from(diag, &host)
        {
            track_dock_part(diag, handle, false, true, false);
        }
        return;
    }
    let app = equals(&element.Type, "Taskbar.TaskListButton")
        || equals(&element.Type, "Taskbar.TaskListLabeledButton");
    let extension = equals(&element.Type, "Taskbar.TaskbarExtensionElement");
    let search = equals(&element.Type, "Taskbar.SearchBoxButton")
        || (extension
            && element_from(diag, element.Handle)
                .and_then(|object| object.cast::<UIElement>().ok())
                .is_some_and(|host| extension_contains_search(&host)));
    let task_view = equals(&element.Type, "Taskbar.ExperienceToggleButton")
        && element_from(diag, element.Handle)
            .and_then(|object| object.cast::<UIElement>().ok())
            .is_some_and(|button| is_task_view_button(&button));
    if app || equals(&element.Type, "Taskbar.ExperienceToggleButton") || extension || search {
        if equals(&element.Type, "Taskbar.ExperienceToggleButton")
            && equals(&element.Name, "LaunchListButton")
            && let Some(button) =
                element_from(diag, element.Handle).and_then(|o| o.cast::<UIElement>().ok())
            // Task View and other toggle buttons can share this diagnostics name. Only the
            // real Start button may receive the replacement four-pane glyph.
            && is_start_button(&button)
            && let Some(icon) = start_icon_under(&button)
            && let Some(icon_handle) = handle_from(diag, &icon)
        {
            track_start_logo(diag, icon, icon_handle, Some(button));
        }
        track_dock_part(diag, element.Handle, app, search, task_view);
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
                    if target.bit == proto::TRAY_ALL && ISLANDS_ACTIVE.load(Ordering::Relaxed) {
                        refresh_islands_backgrounds();
                    }
                });
            }),
        );
    }
    if item.background_fill || item.bit == proto::TRAY_ALL {
        let target = Arc::downgrade(&item);
        if let Ok(revoker) = ui.cast::<FrameworkElement>().and_then(|frame| {
            frame.SizeChanged(move |_, _| {
                guard((), || {
                    if ISLANDS_ACTIVE.load(Ordering::Relaxed)
                        && let Some(item) = target.upgrade()
                    {
                        if item.background_fill {
                            apply_item(&item);
                        } else {
                            refresh_islands_backgrounds();
                        }
                    }
                });
            })
        }) {
            // The weak target cannot retain the element; XAML removes this event with its owner.
            core::mem::forget(revoker);
        }
    }
    lock(&STATE).items.push(item.clone());
    if remember_owner(root, owner) {
        refresh(Some(root));
    }
    if bit == 0 || hidden(&item) {
        apply_item(&item);
    }
}

fn track_dock_part(
    diag: &IXamlDiagnostics,
    handle: InstanceHandle,
    app: bool,
    search: bool,
    task_view: bool,
) {
    let Some(ui) = element_from(diag, handle).and_then(|o| o.cast::<UIElement>().ok()) else {
        return;
    };
    let (Some(weak), Ok(queue)) = (UiWeak::new(&ui), DispatcherQueue::GetForCurrentThread()) else {
        return;
    };
    let root = root_identity(&ui);
    let part = Arc::new(DockPart {
        handle,
        element: weak,
        queue,
        root,
        app,
        search: AtomicBool::new(search),
        task_view: AtomicBool::new(task_view),
        active: AtomicBool::new(true),
        original_search_visibility: AtomicI32::new(-1),
        original_task_view_visibility: AtomicI32::new(-1),
    });
    let existing = {
        let mut state = lock(&STATE);
        if let Some(existing) = state
            .dock_parts
            .iter()
            .find(|part| part.handle == handle)
            .cloned()
        {
            Some(existing)
        } else {
            state.dock_parts.push(part.clone());
            None
        }
    };
    if let Some(existing) = existing {
        // The extension is commonly reported before its Search content. Keep its original
        // Visibility snapshot and callbacks while promoting the same host to a Search part.
        if search && !existing.search.swap(true, Ordering::AcqRel) {
            let queue = existing.queue.clone();
            let target = existing.clone();
            enqueue(&queue, move || apply_search(&target));
        }
        if task_view && !existing.task_view.swap(true, Ordering::AcqRel) {
            let queue = existing.queue.clone();
            enqueue(&queue, move || apply_task_view(&existing));
        }
        return;
    }
    if let Ok(revoker) = ui.cast::<FrameworkElement>().and_then(|frame| {
        frame.SizeChanged(move |_, _| {
            guard((), || {
                refresh_islands_backgrounds();
            });
        })
    }) {
        core::mem::forget(revoker);
    }
    if let (Ok(callbacks), Ok(property)) = (
        ui.cast::<IDependencyObject2>(),
        UIElement::VisibilityProperty(),
    ) {
        let target = part.clone();
        let _ = callbacks.RegisterPropertyChangedCallback(
            &property,
            &DependencyPropertyChangedCallback::new(move |_, _| {
                guard((), || {
                    if target.search.load(Ordering::Acquire) {
                        apply_search(&target);
                    }
                    if target.task_view.load(Ordering::Acquire) {
                        apply_task_view(&target);
                    }
                    refresh_islands_backgrounds();
                });
            }),
        );
    }
    if search {
        apply_search(&part);
    }
    if task_view {
        apply_task_view(&part);
    }
    refresh_islands_backgrounds();
}

fn hidden(item: &Item) -> bool {
    let config = lock(&STATE).config(item.root);
    if item.bit == 0 {
        config.hide_background
    } else {
        config.tray_mask & item.bit != 0
    }
}

fn track_pinned(diag: &IXamlDiagnostics, handle: InstanceHandle) {
    let Some(panel) = element_from(diag, handle).and_then(|o| o.cast::<FrameworkElement>().ok())
    else {
        return;
    };
    let mut ancestor = panel.cast::<DependencyObject>().ok();
    let mut button = None;
    for _ in 0..6 {
        ancestor = ancestor.as_ref().and_then(parent);
        let Some(object) = &ancestor else { return };
        let name = class_name(object);
        if name == "Taskbar.TaskListButton" || name == "Taskbar.TaskListLabeledButton" {
            button = object.cast::<FrameworkElement>().ok();
            break;
        }
    }
    let Some(button) = button else { return };
    let Ok(groups) = VisualStateManager::GetVisualStateGroups(&panel) else {
        return;
    };
    for index in 0..groups.Size().unwrap_or(0) {
        let Ok(group) = groups.GetAt(index) else {
            continue;
        };
        if group
            .Name()
            .is_ok_and(|name| name == "RunningIndicatorStates")
        {
            let (Some(weak_button), Some(weak_panel), Some(weak_group), Ok(queue)) = (
                UiWeak::new(&button),
                UiWeak::new(&panel),
                UiWeak::new(&group),
                DispatcherQueue::GetForCurrentThread(),
            ) else {
                return;
            };
            let Ok(ui) = button.cast::<UIElement>() else {
                return;
            };
            let parent_identity = button
                .cast::<DependencyObject>()
                .ok()
                .as_ref()
                .and_then(parent)
                .map_or(0, |p| identity(&p));
            let item = Arc::new(Pinned {
                handle,
                button: weak_button,
                panel: weak_panel,
                states: weak_group,
                parent: parent_identity,
                queue,
                root: root_identity(&ui),
                app_id: app_id(&button),
                stack: AtomicI32::new(-1),
                last_stack_move_ms: AtomicU64::new(0),
                tile_pressed: AtomicBool::new(false),
                folder_press_point: AtomicU64::new(0),
                folder_hover_active: AtomicBool::new(false),
                ui: Mutex::new(PinnedUi::default()),
                motion: Mutex::new(Motion::default()),
            });
            let owner = owner_from_element(&ui);
            {
                let mut state = lock(&STATE);
                if state.pinned.iter().any(|p| p.handle == handle) {
                    return;
                }
                state.pinned.push(item.clone());
            }
            if remember_owner(item.root, owner) {
                refresh(Some(item.root));
            }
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
            watch_pointer(&ui, &item);
            watch_drag_root(&ui, item.root);
            apply_pinned(&item);
            refresh_islands_backgrounds();
            return;
        }
    }
}

pub(crate) fn on_removed(handle: InstanceHandle) {
    let mut roots = Vec::new();
    let mut removed = Vec::new();
    let mut removed_items = Vec::new();
    let mut removed_controls = Vec::new();
    let mut removed_logos = Vec::new();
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
                removed_items.push(item.clone());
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
        state.dock_parts.retain(|part| {
            let keep = part.handle != handle;
            if !keep {
                roots.push(part.root);
                if part.search.load(Ordering::Acquire) || part.task_view.load(Ordering::Acquire) {
                    part.active.store(false, Ordering::Release);
                    removed_controls.push(part.clone());
                }
            }
            keep
        });
        state.start_icons.retain(|item| {
            let keep = item.handle != handle && item.button_handle != handle;
            if !keep {
                removed_logos.push(item.clone());
            }
            keep
        });
        let State {
            items,
            pinned,
            start_icons,
            owners,
            ..
        } = &mut *state;
        owners.retain(|(root, _)| {
            items.iter().any(|i| i.root == *root)
                || pinned.iter().any(|p| p.root == *root)
                || start_icons.iter().any(|logo| logo.root == *root)
        });
    }
    if let Some(leave) = leave {
        leave.post(false, false);
    }
    for item in removed {
        item.folder_hover_active.store(false, Ordering::Relaxed);
        item.tile_pressed.store(false, Ordering::Relaxed);
        let queue = item.queue.clone();
        enqueue(&queue, move || {
            let Ok(mut ui) = item.ui.try_lock() else {
                return;
            };
            if ui.hidden_by_us
                && let Some(button) = item.button.get()
            {
                let _ = set_visibility(&button, VISIBLE);
            }
            ui.hidden_by_us = false;
            // Explorer may recycle IconPanel while the old tile is still in its child collection.
            // Remove exactly our children before their Weak<Pinned> handlers become stale.
            let badge = ui.badge.take().and_then(|badge| badge.get());
            let cue = ui.drop_cue.take().and_then(|cue| cue.get());
            if let Some(panel) = item
                .panel
                .get()
                .and_then(|panel| panel.cast::<Panel>().ok())
            {
                if let Some(badge) = badge.as_ref() {
                    remove_pinned_child(&panel, badge);
                }
                if let Some(cue) = cue.as_ref() {
                    remove_pinned_child(&panel, cue);
                }
            }
        });
    }
    for item in removed_items {
        let queue = item.queue.clone();
        enqueue(&queue, move || {
            if let Ok(mut ui) = item.ui.try_lock() {
                remove_islands(&mut ui);
            }
        });
    }
    for part in removed_controls {
        let queue = part.queue.clone();
        enqueue(&queue, move || {
            restore_search_part(&part);
            restore_task_view_part(&part);
        });
    }
    for item in removed_logos {
        let queue = item.queue.clone();
        enqueue(&queue, move || {
            if let Ok(mut ui) = item.ui.try_lock() {
                let icon = item.icon.get();
                let _ = apply_start_logo_ui(icon.as_ref(), &mut ui, None);
            }
        });
    }
    for root in roots {
        refresh(Some(root));
    }
    refresh_islands_backgrounds();
}

fn remove_pinned_child(panel: &Panel, child: &Border) {
    let Ok(children) = panel.Children() else {
        return;
    };
    let Ok(element) = child.cast::<UIElement>() else {
        return;
    };
    let mut index = 0;
    if children.IndexOf(&element, &mut index).unwrap_or(false) {
        let _ = children.RemoveAt(index);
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
            if message == proto::MSG_BACKGROUND {
                refresh_start_logos();
            }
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
            refresh_start_logos();
            Some(1)
        }
        proto::MSG_DOCK_SHAPE => {
            if w > 1 {
                return Some(0);
            }
            lock(&STATE).dock_shape = w as u32;
            ISLANDS_ACTIVE.store(w == 1, Ordering::Relaxed);
            refresh(None);
            refresh_task_view();
            refresh_start_logos();
            Some(1)
        }
        proto::MSG_START_LOGO => {
            if w > 3 {
                return Some(0);
            }
            let light_changed = {
                let mut state = lock(&STATE);
                let changed = (state.start_logo_mode ^ w as u32) & 2 != 0;
                state.start_logo_mode = w as u32;
                changed
            };
            refresh_start_logos();
            if light_changed {
                refresh_pinned();
            }
            Some(1)
        }
        proto::MSG_SEARCH => {
            if w > 1 {
                return Some(0);
            }
            let count = {
                let mut state = lock(&STATE);
                state.search_hidden = w != 0;
                state
                    .dock_parts
                    .iter()
                    .filter(|part| part.search.load(Ordering::Acquire))
                    .count()
            };
            refresh_search();
            refresh_task_view();
            Some(count as LRESULT)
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
    // IReference<T> hashes this signature to derive its WinRT IID. A delegate needs
    // delegate({IID}); the generated interface's bare {IID} makes AddHandler reject the box.
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::new()
        .push_slice(b"delegate(")
        .push_other(<PointerEventHandler as windows_core::RuntimeType>::SIGNATURE)
        .push_slice(b")");
}

#[cfg(test)]
mod delegate_tests {
    use super::AgileHandler;

    #[test]
    fn boxed_pointer_delegate_has_the_expected_winrt_iid() {
        // UUIDv5 for IReference<delegate({e4385929-c004-4bcf-8970-359486e39f88})>.
        // A bare interface signature produces a different IID.
        assert_eq!(
            <windows_reference::IReference<AgileHandler> as windows_core::Interface>::IID,
            windows_core::GUID::from_u128(0xe33644c8_e0e0_5645_8722_60066c85873c)
        );
    }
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
    let Ok(event) = event else { return };
    let target = Arc::downgrade(item);
    let handler = PointerEventHandler::new(move |_, args| {
        guard((), || {
            if let (Some(target), Ok(args)) = (target.upgrade(), args.ok()) {
                f(&target, args);
            }
        });
    });
    if let Ok(boxed) =
        windows_reference::IReference::from(AgileHandler(handler)).cast::<IInspectable>()
    {
        let _ = element.AddHandler(&event, &boxed, handled_too);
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
    let Ok(event) = event else { return false };
    let handler = PointerEventHandler::new(move |_, _| guard((), || f(root)));
    let Ok(boxed) =
        windows_reference::IReference::from(AgileHandler(handler)).cast::<IInspectable>()
    else {
        return false;
    };
    element.AddHandler(&event, &boxed, true).is_ok()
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
        .map(|watch| {
            (
                Arc::clone(&watch.content),
                watch.moved,
                watch.released,
                watch.canceled,
                watch.capture_lost,
            )
        });
    let (had_move, had_release, had_cancel, had_capture_lost) = existing
        .filter(|(weak, _, _, _, _)| {
            weak.get()
                .is_some_and(|previous| identity(&previous) == identity(&content))
        })
        .map_or(
            (false, false, false, false),
            |(_, moved, released, cancel, lost)| (moved, released, cancel, lost),
        );
    if had_move && had_release && had_cancel && had_capture_lost {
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
    // Explorer can end a press through cancellation or capture loss without a routed release.
    // A held primary button still belongs to Explorer's native drag, so leave that gesture alone.
    let canceled = had_cancel
        || on_root_pointer(
            &content,
            UIElement::PointerCanceledEvent(),
            root,
            clear_released_drag_from_root,
        );
    let capture_lost = had_capture_lost
        || on_root_pointer(
            &content,
            UIElement::PointerCaptureLostEvent(),
            root,
            finish_drag_after_capture_loss,
        );
    if moved || released || canceled || capture_lost {
        let mut state = lock(&STATE);
        state.drag_roots.retain(|watch| watch.root != root);
        state.drag_roots.push(RootDragWatch {
            root,
            content: Arc::new(weak),
            moved,
            released,
            canceled,
            capture_lost,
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
        state
            .pinned
            .iter()
            .find(|item| item.root == root && item.tile_pressed.load(Ordering::Relaxed))
            .or_else(|| {
                let drag = state.drag.as_ref().filter(|drag| drag.root == root)?;
                state
                    .pinned
                    .iter()
                    .find(|item| item.root == root && proto::same_id(&item.app_id, &drag.source))
                    .or_else(|| state.pinned.iter().find(|item| item.root == root))
            })
            .cloned()
    };
    if let Some(item) = item {
        let pressed = item.tile_pressed.swap(false, Ordering::Relaxed);
        let dragged = finish_drag(&item);
        // A release can be routed to the XAML root after the magnified tile moves away from
        // the cursor. Open only if the release is still over the source button, never after a
        // drag to a different app or a release on empty taskbar space.
        if pressed
            && !dragged
            && item.owns_folder_button_hover()
            && release_near_folder_press(&item)
            && let Some(notice) = item.stack_hover()
        {
            notice.post(true, true);
        }
    }
}

fn clear_released_drag_from_root(root: usize) {
    let pressed = lock(&STATE)
        .pinned
        .iter()
        .filter(|item| item.root == root && item.tile_pressed.load(Ordering::Relaxed))
        .cloned()
        .collect::<Vec<_>>();
    for item in pressed {
        item.tile_pressed.store(false, Ordering::Relaxed);
    }
    clear_released_drag();
}

fn finish_drag_after_capture_loss(root: usize) {
    if stacks::primary_button_down() {
        return;
    }
    // Explorer may replace the routed release with capture loss. Keep a valid folder drop before
    // clearing a stranded cue; finish_drag itself still requires the pointer inside one target.
    finish_drag_from_root(root);
    clear_released_drag();
}

/// Hover springs, wheel notches, stack hover and drags on an app button. Explorer may
/// class-handle press, move and wheel input before ordinary subscribers, so those handlers also
/// see handled events.
fn watch_pointer(button: &UIElement, item: &Arc<Pinned>) {
    // The child folder tile has its own press handler on this routed event.
    on_pointer(
        button,
        UIElement::PointerPressedEvent(),
        true,
        item,
        |item, args| {
            // A press on the child folder tile bubbles here too. Keep its drag origin.
            if item.tile_pressed.load(Ordering::Relaxed) {
                return;
            }
            // The folder art covers IconPanel, but Explorer's task button can have a wider hit
            // area. Treat a press on that remaining area as the same folder gesture.
            if item.owns_folder_button_hover()
                && stacks::primary_button_down()
                && record_folder_press(item)
            {
                let _ = args.SetHandled(true);
                begin_drag(item, true, None);
                return;
            }
            begin_drag(item, false, Some(args));
        },
    );
    on_pointer(
        button,
        UIElement::PointerReleasedEvent(),
        true,
        item,
        |item, args| {
            let pressed = item.tile_pressed.swap(false, Ordering::Relaxed);
            let dragged = finish_drag(item);
            if pressed
                && !dragged
                && item.owns_folder_button_hover()
                && release_near_folder_press(item)
                && let Some(notice) = item.stack_hover()
            {
                let _ = args.SetHandled(true);
                notice.post(true, true);
            }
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
        |item, args| {
            if stacks::primary_button_down() {
                observe_drag_motion(item.root);
                remember_drag_target(item);
                return;
            }
            if item.owns_folder_button_hover() && !stacks::any_mouse_button_down() {
                let _ = args.SetHandled(true);
            }
            clear_released_drag();
            hover(item, Some(true));
            let Some(slot) = item.stack_slot() else {
                return;
            };
            let (previous, current, refresh) = {
                let mut state = lock(&STATE);
                if state
                    .hovered
                    .as_ref()
                    .is_some_and(|h| h.slot == slot && h.parent == item.parent)
                {
                    return;
                }
                let previous_identity = state.hovered.as_ref().map(|hover| {
                    is_identity_stack_slot(state.config(hover.root).identity_mask, hover.slot)
                });
                let current_identity =
                    is_identity_stack_slot(state.config(item.root).identity_mask, slot);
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
                (
                    previous,
                    current,
                    hover_transition_needs_pinned_refresh(previous_identity, current_identity),
                )
            };
            if let Some(previous) = previous {
                previous.post(false, false);
            }
            current.post(true, false);
            if refresh {
                refresh_pinned();
            }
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
        |item, args| {
            if dragging() {
                observe_drag_motion(item.root);
                if move_due(item) {
                    remember_drag_target(item);
                }
                return;
            }
            if item.owns_folder_button_hover() && !stacks::any_mouse_button_down() {
                let _ = args.SetHandled(true);
            }
            if !move_due(item) {
                return;
            }
            clear_released_drag();
            // Some Explorer templates handle Enter before our observer sees it. A handled move
            // still reaches this button, so recover hover once without restarting its spring on
            // every pointer update.
            if item.motion.try_lock().is_ok_and(|state| !state.hovering) {
                hover(item, Some(true));
            }
            if item.stack_slot().is_none() {
                return;
            }
            if let Some(notice) = item.stack_move_hover() {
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
            clear_released_drag();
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
            clear_released_drag();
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
            if move_due(item) {
                clear_released_drag();
                if let Some(notice) = item.stack_move_hover() {
                    notice.post(true, false);
                }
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
            // A magnify/lift animation can move the art out from under a stationary pressed
            // pointer. Preserve the click until release; a real drag is filtered there.
            if !primary_button_in_event(item, args) {
                item.tile_pressed.store(false, Ordering::Relaxed);
            }
            clear_released_drag();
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
            if !primary_button_in_event(item, args) {
                return;
            }
            let _ = args.SetHandled(true);
            if item.stack_slot().is_none() {
                return;
            }
            if !record_folder_press(item) {
                return;
            }
            begin_drag(item, true, None);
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
            if primary_button_in_event(item, args) {
                return;
            }
            let pressed = item.tile_pressed.swap(false, Ordering::Relaxed);
            if finish_drag(item) {
                let _ = args.SetHandled(true);
                return;
            }
            if pressed
                && release_near_folder_press(item)
                && let Some(notice) = item.stack_hover()
            {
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

fn pack_point(point: POINT) -> u64 {
    u64::from(point.x as u32) | (u64::from(point.y as u32) << 32)
}

fn unpack_point(packed: u64) -> POINT {
    POINT {
        x: packed as u32 as i32,
        y: (packed >> 32) as u32 as i32,
    }
}

fn record_folder_press(item: &Pinned) -> bool {
    let Some(point) = cursor() else {
        return false;
    };
    item.folder_press_point
        .store(pack_point(point), Ordering::Relaxed);
    item.tile_pressed.store(true, Ordering::Relaxed);
    true
}

fn release_near_folder_press(item: &Pinned) -> bool {
    cursor().is_some_and(|point| {
        folder_click_distance_ok(
            unpack_point(item.folder_press_point.load(Ordering::Relaxed)),
            point,
        )
    })
}

fn folder_click_distance_ok(pressed: POINT, released: POINT) -> bool {
    drag_distance_squared(pressed, released) < 24 * 24
}

/// A routed pointer event retains the button state from when Windows produced it. The current
/// async key state can already be up by the time Explorer dispatches a fast press or exit.
fn primary_button_in_event(item: &Pinned, args: &PointerRoutedEventArgs) -> bool {
    let properties = item
        .button
        .get()
        .and_then(|button| args.GetCurrentPoint(&button).ok())
        .and_then(|point| point.Properties().ok());
    let Some(properties) = properties else {
        return stacks::primary_button_down();
    };
    let pressed = if unsafe { GetSystemMetrics(SM_SWAPBUTTON) } != 0 {
        properties.IsRightButtonPressed()
    } else {
        properties.IsLeftButtonPressed()
    };
    pressed.unwrap_or_else(|_| stacks::primary_button_down())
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
    let buttons = {
        let state = lock(&STATE);
        if !state.can_create_folder || state.receiver == 0 {
            return Vec::new();
        }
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
    snapshot
}

/// Explorer may report taskbar automation bounds in XAML-local coordinates or park the auto-hide
/// HWND below the screen. The press event maps the source button to actual screen coordinates.
/// Accept the mapping only when the translated button remains near its owning taskbar.
fn peer_offset_from_pointer(
    screen: POINT,
    local: (f64, f64),
    element: (f64, f64),
    peer: RECT,
    taskbar: RECT,
) -> Option<POINT> {
    let (width, height) = (
        f64::from(peer.right) - f64::from(peer.left),
        f64::from(peer.bottom) - f64::from(peer.top),
    );
    let (element_width, element_height) = element;
    let (local_x, local_y) = local;
    if width < 16.0
        || height < 16.0
        || ![element_width, element_height, local_x, local_y]
            .iter()
            .all(|value| value.is_finite())
        || element_width < 8.0
        || element_height < 8.0
        || local_x < -2.0
        || local_y < -2.0
        || local_x > element_width + 2.0
        || local_y > element_height + 2.0
    {
        return None;
    }
    let (scale_x, scale_y) = (width / element_width, height / element_height);
    if !(0.75..=4.0).contains(&scale_x)
        || !(0.75..=4.0).contains(&scale_y)
        || (scale_x - scale_y).abs() > 0.3
    {
        return None;
    }
    let dx = f64::from(screen.x) - (f64::from(peer.left) + local_x * scale_x);
    let dy = f64::from(screen.y) - (f64::from(peer.top) + local_y * scale_y);
    if !dx.is_finite() || !dy.is_finite() || dx.abs() > 32768.0 || dy.abs() > 32768.0 {
        return None;
    }
    let offset = POINT {
        x: dx.round() as i32,
        y: dy.round() as i32,
    };
    let source = translated_rect(peer, offset)?;
    let bar_width = i64::from(taskbar.right) - i64::from(taskbar.left);
    let bar_height = i64::from(taskbar.bottom) - i64::from(taskbar.top);
    if !(16..=256).contains(&bar_height) || bar_width < bar_height * 2 {
        return None;
    }
    let vertical_margin = bar_height + 8;
    let horizontal_margin = 24;
    (i64::from(source.left) >= i64::from(taskbar.left) - horizontal_margin
        && i64::from(source.right) <= i64::from(taskbar.right) + horizontal_margin
        && i64::from(source.top) >= i64::from(taskbar.top) - vertical_margin
        && i64::from(source.bottom) <= i64::from(taskbar.bottom) + vertical_margin)
        .then_some(offset)
}

fn translated_rect(rect: RECT, offset: POINT) -> Option<RECT> {
    Some(RECT {
        left: rect.left.checked_add(offset.x)?,
        top: rect.top.checked_add(offset.y)?,
        right: rect.right.checked_add(offset.x)?,
        bottom: rect.bottom.checked_add(offset.y)?,
    })
}

fn translate_snapshot(snapshot: &mut [(Vec<u16>, RECT)], offset: POINT) -> bool {
    if snapshot
        .iter()
        .any(|(_, rect)| translated_rect(*rect, offset).is_none())
    {
        return false;
    }
    for (_, rect) in snapshot {
        if let Some(shifted) = translated_rect(*rect, offset) {
            *rect = shifted;
        }
    }
    true
}

fn source_peer_rect(
    source: &[u16],
    snapshot: &[(Vec<u16>, RECT)],
    fallback: impl FnOnce() -> Option<RECT>,
) -> Option<RECT> {
    let mut matches = snapshot.iter().filter(|(id, _)| proto::same_id(id, source));
    match (matches.next(), matches.next()) {
        (Some((_, rect)), None) => Some(*rect),
        _ => fallback(),
    }
}

fn press_peer_offset(
    item: &Pinned,
    args: &PointerRoutedEventArgs,
    screen: POINT,
    snapshot: &[(Vec<u16>, RECT)],
    bar: isize,
) -> Option<POINT> {
    let button = item.button.get()?;
    // A crowded bar skips the full press snapshot. Still calibrate the one source button so
    // the move-time and Enter/Move fallback use the same physical screen coordinates.
    let peer = source_peer_rect(&item.app_id, snapshot, || bounds(&button))?;
    let ui = button.cast::<UIElement>().ok()?;
    let local = args.GetCurrentPoint(&ui).ok()?.Position().ok()?;
    let mut bar_rect = RECT::default();
    if !unsafe { GetWindowRect(bar as HWND, &mut bar_rect) }.as_bool() {
        return None;
    }
    peer_offset_from_pointer(
        screen,
        (f64::from(local.x), f64::from(local.y)),
        (button.ActualWidth().ok()?, button.ActualHeight().ok()?),
        peer,
        bar_rect,
    )
}

fn begin_drag(
    item: &Pinned,
    from_folder_tile: bool,
    args: Option<&PointerRoutedEventArgs>,
) -> bool {
    if item.app_id.is_empty() || !stacks::primary_button_down() {
        return false;
    }
    clear_stale_drag();
    // Keep ordinary taskbar presses and native reorders free of UI Automation work when
    // app-on-app folder creation is off. Folder tiles keep their separate merge path.
    if !from_folder_tile {
        let state = lock(&STATE);
        if !state.can_create_folder || state.receiver == 0 {
            return false;
        }
    }
    let Some(point) = cursor() else {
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
        return false;
    }
    let mut snapshot = if from_folder_tile {
        Vec::new()
    } else {
        press_snapshot(item.root, &item.app_id)
    };
    let peer_offset = args
        .filter(|_| !from_folder_tile)
        .and_then(|args| press_peer_offset(item, args, point, &snapshot, bar))
        .unwrap_or_default();
    if !translate_snapshot(&mut snapshot, peer_offset) {
        snapshot.clear();
    }
    let snapshot_tried = !snapshot.is_empty();
    lock(&STATE).drag = Some(Drag {
        source: item.app_id.clone(),
        bar,
        root: item.root,
        from_folder_tile,
        start: point,
        peer_offset,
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
        last_live_target: Vec::new(),
        last_live_point: None,
        last_live_ms: 0,
    });
    true
}

fn drag_highlights(drag: &Drag, root: usize, id: &[u16]) -> bool {
    drag.root == root
        && ((!drag.candidate.is_empty() && proto::same_id(&drag.candidate, id))
            || (drag.from_folder_tile
                && !drag.last_target.is_empty()
                && proto::same_id(&drag.last_target, id)))
}

/// A release outside the XAML root need not route a PointerReleased event back to us. Clear the
/// former target on the next taskbar pointer event or before another press. Work is queued to the
/// target's owning XAML thread, and a new drag to that same target keeps its own cue.
fn clear_stale_drag() {
    let targets = {
        let mut state = lock(&STATE);
        let Some(drag) = state.drag.take() else {
            return;
        };
        state
            .pinned
            .iter()
            .filter(|item| drag_highlights(&drag, item.root, &item.app_id))
            .cloned()
            .collect::<Vec<_>>()
    };
    for item in targets {
        let queue = item.queue.clone();
        enqueue(&queue, move || {
            let current = lock(&STATE)
                .drag
                .as_ref()
                .is_some_and(|drag| drag_highlights(drag, item.root, &item.app_id));
            if !current {
                drag_target(&item, false);
            }
        });
    }
}

fn clear_released_drag() {
    if !stacks::primary_button_down() {
        clear_stale_drag();
    }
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
    // The central 60% is a forgiving folder target; the outer 20% on each side remains the
    // native between-icon reorder region.
    let inset_x = (width / 5).max(4);
    let inset_y = (height / 5).max(4);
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

fn app_drop_intent(drag: &Drag, point: POINT, now: u64, live: Option<Vec<u16>>) -> Vec<u16> {
    if !drag.snapshot.is_empty() {
        return armed_drag_target(drag, point, now, live);
    }
    // With no usable snapshot, only an observed Enter/Move at the target center can establish
    // intent, even if a snapshot attempt failed. Elapsed time on its own is insufficient.
    if !drag.last_target.is_empty() && entered_center_armed(drag, point, now) {
        drag.last_target.clone()
    } else {
        Vec::new()
    }
}

fn resolved_drag_target(drag: &Drag, point: POINT, live: Option<Vec<u16>>) -> Vec<u16> {
    live.unwrap_or_else(|| center_target(point, &drag.source, &drag.snapshot))
}

fn update_drag_candidate(drag: &mut Drag, point: POINT, now: u64, live: Option<Vec<u16>>) {
    if let Some(target) = &live {
        if target.is_empty() {
            drag.last_live_target.clear();
            drag.last_live_point = None;
            drag.last_live_ms = 0;
        } else {
            drag.last_live_target = target.clone();
            drag.last_live_point = Some(point);
            drag.last_live_ms = now;
        }
    }
    let target = resolved_drag_target(drag, point, live);
    if !proto::same_id(&target, &drag.candidate) {
        drag.candidate_since = if target.is_empty() { 0 } else { now };
        drag.candidate = target;
    }
}

fn armed_drag_target(drag: &Drag, point: POINT, now: u64, live: Option<Vec<u16>>) -> Vec<u16> {
    if drag.candidate.is_empty()
        || drag.candidate_since == 0
        || now.wrapping_sub(drag.candidate_since) < STACK_DROP_DWELL_MS
    {
        return Vec::new();
    }
    let live_missing = live.is_none();
    let at_release = resolved_drag_target(drag, point, live);
    if proto::same_id(&at_release, &drag.candidate) {
        at_release
    } else if live_missing
        && proto::same_id(&drag.last_live_target, &drag.candidate)
        && drag.last_live_ms != 0
        && now.wrapping_sub(drag.last_live_ms) <= 150
        && drag
            .last_live_point
            .is_some_and(|last| drag_distance_squared(point, last) <= 16 * 16)
    {
        drag.candidate.clone()
    } else {
        Vec::new()
    }
}

/// A native reorder can shift the visible destination one icon slot from its press position.
/// Inspect only a few originally nearby buttons, and accept exactly one live center hit. None
/// means the immutable press snapshot remains authoritative; Some(empty) means an ambiguous hit.
fn unique_live_center(point: POINT, source: &[u16], live: &[(Vec<u16>, RECT)]) -> Option<Vec<u16>> {
    let mut found = None;
    for (id, rect) in live {
        if proto::same_id(id, source) || !in_icon_center(point, rect) {
            continue;
        }
        if found.is_some() {
            return Some(Vec::new());
        }
        found = Some(id.clone());
    }
    found
}

fn live_target_at(
    root: usize,
    point: POINT,
    source: &[u16],
    snapshot: &[(Vec<u16>, RECT)],
    peer_offset: POINT,
) -> Option<Vec<u16>> {
    if snapshot.is_empty() {
        return None;
    }
    let near = snapshot
        .iter()
        .filter(|(id, rect)| {
            let width = i64::from(rect.right) - i64::from(rect.left);
            let height = i64::from(rect.bottom) - i64::from(rect.top);
            let center_x = (i64::from(rect.left) + i64::from(rect.right)) / 2;
            let center_y = (i64::from(rect.top) + i64::from(rect.bottom)) / 2;
            !proto::same_id(id, source)
                && width >= 16
                && height >= 16
                && (i64::from(point.x) - center_x).abs() <= width * 3 / 2
                && (i64::from(point.y) - center_y).abs() <= height
        })
        .map(|(id, _)| id)
        .collect::<Vec<_>>();
    if near.is_empty() {
        return None;
    }
    if near.len() > LIVE_TARGET_LIMIT {
        return Some(Vec::new());
    }
    let buttons = {
        let state = lock(&STATE);
        state
            .pinned
            .iter()
            .filter(|item| {
                item.root == root && near.iter().any(|id| proto::same_id(id, &item.app_id))
            })
            .take(LIVE_TARGET_LIMIT + 1)
            .cloned()
            .collect::<Vec<_>>()
    };
    if buttons.len() > LIVE_TARGET_LIMIT {
        return Some(Vec::new());
    }
    let live = buttons
        .iter()
        .filter_map(|item| {
            visible_button_snapshot(item)
                .filter(|(id, _)| proto::same_id(id, &item.app_id))
                .and_then(|(id, rect)| translated_rect(rect, peer_offset).map(|rect| (id, rect)))
        })
        .collect::<Vec<_>>();
    unique_live_center(point, source, &live)
}

/// Press-time positions take precedence. If the early snapshot was unavailable, take one bounded
/// snapshot on motion. Source-button capture and root bubbling feed the 32 ms candidate samples.
fn observe_drag_motion(root: usize) {
    if root == 0 || !stacks::primary_button_down() {
        return;
    }
    let Some(point) = cursor() else { return };
    let now = unsafe { GetTickCount64() };
    let (started, source, mut snapshot, buttons, peer_offset) = {
        let mut state = lock(&STATE);
        if state.receiver == 0 {
            return;
        }
        let Some(drag) = state.drag.as_mut().filter(|drag| drag.root == root) else {
            return;
        };
        if drag_distance_squared(point, drag.start) < DRAG_SNAPSHOT_THRESHOLD {
            return;
        }
        if drag.snapshot_tried {
            if now.wrapping_sub(drag.last_sample_ms) < DRAG_SAMPLE_INTERVAL_MS {
                return;
            }
            drag.last_sample_ms = now;
            (
                drag.started,
                drag.source.clone(),
                drag.snapshot.clone(),
                Vec::new(),
                drag.peer_offset,
            )
        } else {
            drag.snapshot_tried = true;
            drag.last_sample_ms = now;
            let started = drag.started;
            let source = drag.source.clone();
            let peer_offset = drag.peer_offset;
            let buttons = state
                .pinned
                .iter()
                .filter(|item| item.root == root)
                .take(DRAG_SNAPSHOT_LIMIT + 1)
                .cloned()
                .collect::<Vec<_>>();
            (started, source, Vec::new(), buttons, peer_offset)
        }
    };
    // Every object belongs to this XAML root and is read on its UI thread, outside STATE.
    if !buttons.is_empty() {
        snapshot = if buttons.len() <= DRAG_SNAPSHOT_LIMIT {
            buttons
                .iter()
                .filter_map(|item| visible_button_snapshot(item))
                .collect()
        } else {
            Vec::new()
        };
        if !translate_snapshot(&mut snapshot, peer_offset) {
            snapshot.clear();
        }
    }
    let live = live_target_at(root, point, &source, &snapshot, peer_offset);
    let (previous, current) = {
        let mut state = lock(&STATE);
        let change = state
            .drag
            .as_mut()
            .filter(|drag| drag.root == root && drag.started == started)
            .and_then(|drag| {
                let before = drag.candidate.clone();
                drag.snapshot = snapshot;
                update_drag_candidate(drag, point, now, live);
                (!proto::same_id(&before, &drag.candidate))
                    .then(|| (before, drag.candidate.clone()))
            });
        let find = |id: &[u16]| {
            (!id.is_empty())
                .then(|| {
                    state
                        .pinned
                        .iter()
                        .find(|item| item.root == root && proto::same_id(&item.app_id, id))
                        .cloned()
                })
                .flatten()
        };
        change.map_or((None, None), |(before, after)| {
            (find(&before), find(&after))
        })
    };
    // Routed events for this root run on its XAML thread. Neither visual call holds STATE.
    if let Some(previous) = previous {
        drag_target(&previous, false);
    }
    if let Some(current) = current {
        drag_target(&current, true);
    }
}

/// Remembers the button the drag passed over last, for a drop that lands between icons.
fn remember_drag_target(item: &Pinned) {
    if item.app_id.is_empty() || !stacks::primary_button_down() {
        return;
    }
    let peer_offset = lock(&STATE)
        .drag
        .as_ref()
        .filter(|drag| drag.root == item.root)
        .map_or(POINT::default(), |drag| drag.peer_offset);
    let Some(target) = item
        .button
        .get()
        .as_ref()
        .and_then(bounds)
        .and_then(|rect| translated_rect(rect, peer_offset))
    else {
        return;
    };
    let center = POINT {
        x: (target.left + target.right) / 2,
        y: (target.top + target.bottom) / 2,
    };
    let pointer = cursor();
    let now = unsafe { GetTickCount64() };
    let (previous, from_folder_tile) = {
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
        let center_hit = pointer.is_some_and(|point| in_icon_center(point, &target));
        if center_hit {
            if changed || drag.entered_center_since == 0 {
                drag.entered_center_since = now;
            }
            drag.entered_center_point = pointer;
        } else {
            drag.entered_center_since = 0;
            drag.entered_center_point = None;
        }
        // A regular app drag uses the sampled center-zone candidate for its cue. The original
        // folder-tile path keeps its hover cue without changing its merge gesture.
        let from_folder_tile = drag.from_folder_tile;
        let previous = previous_id.filter(|_| from_folder_tile).and_then(|id| {
            state
                .pinned
                .iter()
                .find(|other| other.root == item.root && proto::same_id(&other.app_id, &id))
                .cloned()
        });
        (previous, from_folder_tile)
    };
    if let Some(previous) = previous {
        let queue = previous.queue.clone();
        enqueue(&queue, move || drag_target(&previous, false));
    }
    if from_folder_tile {
        drag_target(item, true);
    }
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
    // Another button's release is not the end of the primary-button drag.
    if stacks::primary_button_down() {
        return false;
    }
    let Some(point) = cursor() else {
        return false;
    };
    let (drag, receiver, previous, candidate, release_on_bar) = {
        let mut state = lock(&STATE);
        let Some(drag) = state.drag.take() else {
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
        let candidate = state
            .pinned
            .iter()
            .find(|item| {
                !drag.candidate.is_empty()
                    && item.root == drag.root
                    && proto::same_id(&item.app_id, &drag.candidate)
            })
            .cloned();
        (drag, state.receiver, previous, candidate, release_on_bar)
    };
    if let Some(candidate) = candidate {
        drag_target(&candidate, false);
    }
    if let Some(previous) = &previous {
        let queue = previous.queue.clone();
        let previous = Arc::clone(previous);
        enqueue(&queue, move || drag_target(&previous, false));
    }
    if drag_distance_squared(point, drag.start) < 24 * 24 {
        return false;
    }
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
            return true;
        }
        let live = live_target_at(
            drag.root,
            point,
            &drag.source,
            &drag.snapshot,
            drag.peer_offset,
        );
        let target = app_drop_intent(&drag, point, now, live);
        if target.is_empty() {
            return true;
        }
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
    set_drop_cue(item, active);
    let mode = lock(&STATE).hover_mode;
    let (Some(panel), Ok(mut state)) = (item.panel.get(), item.motion.try_lock()) else {
        return;
    };
    motion::drag_target(&panel, &mut state, mode, active);
}

/// A decorative glass outline plus a tiny add mark communicates the folder zone without
/// intercepting Explorer's pointer stream. Create it only for a real candidate, then reuse it.
fn set_drop_cue(item: &Pinned, active: bool) {
    let accent = if active {
        let config = lock(&STATE).config(item.root);
        if (2..=4).contains(&config.accent_state) {
            config.accent_color
        } else {
            0
        }
    } else {
        0
    };
    let Ok(mut ui) = item.ui.try_lock() else {
        return;
    };
    let mut cue = ui.drop_cue.as_ref().and_then(UiWeak::get);
    let mut created_now = false;
    if cue.is_none()
        && active
        && let Some(panel) = item.panel.get()
        && panel.cast::<Grid>().is_ok()
        && let Ok(children) = panel.cast::<Panel>().and_then(|panel| panel.Children())
        && let Ok(created) = stacks::build_drop_cue(accent)
        && let Ok(element) = created.cast::<UIElement>()
        && children.Append(&element).is_ok()
    {
        ui.drop_cue = UiWeak::new(&created);
        cue = Some(created);
        created_now = true;
    }
    if let Some(cue) = cue {
        if active && !created_now {
            let _ = stacks::paint_drop_cue(&cue, accent);
        }
        let _ = cue
            .cast::<UIElement>()
            .and_then(|element| element.SetVisibility(if active { VISIBLE } else { COLLAPSED }));
    }
}

fn leave(item: &Pinned) {
    let mode = lock(&STATE).hover_mode;
    let keep_cue = lock(&STATE).drag.as_ref().is_some_and(|drag| {
        drag.root == item.root
            && !drag.candidate.is_empty()
            && proto::same_id(&drag.candidate, &item.app_id)
    });
    if !keep_cue {
        set_drop_cue(item, false);
    }
    let (Some(panel), Ok(mut state)) = (item.panel.get(), item.motion.try_lock()) else {
        return;
    };
    if keep_cue {
        motion::hover(&panel, &mut state, mode, false);
    } else {
        motion::leave(&panel, &mut state, mode);
    }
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
    let maximum = match data.dwData {
        proto::WBM6 => 8 + proto::MAX_ENTRIES * 40,
        proto::WBS1 => 16_384,
        proto::WBS2 => proto::MAX_STACK_ICON_PAYLOAD,
        _ => return 0,
    };
    if data.cbData == 0 || data.cbData as usize > maximum {
        return 0;
    }
    let bytes =
        unsafe { core::slice::from_raw_parts(data.lpData as *const u8, data.cbData as usize) };
    match data.dwData {
        proto::WBM6 => on_monitors(bytes),
        proto::WBS1 => on_groups(bytes),
        proto::WBS2 => on_stack_icons(bytes),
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
    refresh_start_logos();
    1
}

fn on_groups(bytes: &[u8]) -> LRESULT {
    let Some(groups) = proto::decode_stacks(bytes) else {
        return 0;
    };
    let leave =
        {
            let mut state = lock(&STATE);
            if state.groups.len() != 4
                || state.groups.iter().zip(&groups).any(|(old, new)| {
                    proto::stack_icon_members(old) != proto::stack_icon_members(new)
                })
            {
                state.stack_icons = None;
                state.stack_icon_revision = state.stack_icon_revision.wrapping_add(1);
            }
            state.groups = groups.into();
            state.take_hover()
        };
    if let Some(leave) = leave {
        leave.post(false, false);
    }
    refresh(None);
    1
}

fn on_stack_icons(bytes: &[u8]) -> LRESULT {
    let Some(icons) = proto::decode_stack_icons(bytes) else {
        return 0;
    };
    {
        let mut state = lock(&STATE);
        if !stacks::icons_match_groups(&state.groups, &icons) {
            return 0;
        }
        state.stack_icons = Some(Arc::new(icons));
        state.stack_icon_revision = state.stack_icon_revision.wrapping_add(1);
    }
    refresh(None);
    1
}

/// After a caught panic: put Explorer's look back, then stay idle. Bypasses `guard` on purpose.
pub(crate) fn restore_all() {
    let (items, pinned, dock_controls, start_icons) = {
        let mut state = lock(&STATE);
        state.global = Config::default();
        state.dock_shape = 0;
        state.search_hidden = false;
        state.start_logo_mode = 0;
        ISLANDS_ACTIVE.store(false, Ordering::Relaxed);
        state.hover_mode = 0;
        state.wheel_cycle = false;
        state.monitors.clear();
        state.groups.clear();
        state.stack_icons = None;
        state.hovered = None;
        state.drag = None;
        (
            state.items.clone(),
            state.pinned.clone(),
            state
                .dock_parts
                .iter()
                .filter(|part| {
                    part.search.load(Ordering::Acquire) || part.task_view.load(Ordering::Acquire)
                })
                .cloned()
                .collect::<Vec<_>>(),
            state.start_icons.clone(),
        )
    };
    for part in dock_controls {
        let queue = part.queue.clone();
        let _ = queue.TryEnqueue(&DispatcherQueueHandler::new(move || {
            let _ = std::panic::catch_unwind(|| {
                apply_search(&part);
                apply_task_view(&part);
            });
        }));
    }
    for item in items {
        let queue = item.queue.clone();
        let _ = queue.TryEnqueue(&DispatcherQueueHandler::new(move || {
            let _ = std::panic::catch_unwind(|| {
                if let (Some(element), Ok(mut ui)) = (item.element.get(), item.ui.try_lock()) {
                    let _ = apply_item_ui(&item, &element, &mut ui, Config::default(), false);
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
                    if let Some(cue) = ui.drop_cue.as_ref().and_then(UiWeak::get) {
                        let _ = cue
                            .cast::<UIElement>()
                            .and_then(|element| element.SetVisibility(COLLAPSED));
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
    for item in start_icons {
        let queue = item.queue.clone();
        let _ = queue.TryEnqueue(&DispatcherQueueHandler::new(move || {
            let _ = std::panic::catch_unwind(|| {
                if let Ok(mut ui) = item.ui.try_lock() {
                    let icon = item.icon.get();
                    let _ = apply_start_logo_ui(icon.as_ref(), &mut ui, None);
                }
            });
        }));
    }
}

#[cfg(test)]
mod start_logo_tests {
    use super::*;

    #[test]
    fn start_logo_defaults_to_native_and_islands_uses_white() {
        let config = Config {
            hide_background: true,
            accent_state: 2,
            accent_color: 0xFFFF_FFFF,
            ..Config::default()
        };
        assert_eq!(start_logo_color(config, 1, 0), None);
        assert_eq!(start_logo_color(config, 1, 2), None);
        assert_eq!(start_logo_color(config, 1, 1), Some(0xFFFF_FFFF));
    }

    #[test]
    fn start_logo_contrasts_with_dark_and_light_tints() {
        let dark = Config {
            hide_background: true,
            accent_state: 2,
            accent_color: 0xFF18_1410,
            ..Config::default()
        };
        let light = Config {
            accent_color: 0xFFF2_F4F8,
            ..dark
        };
        assert_eq!(start_logo_color(dark, 0, 3), Some(0xFFFF_FFFF));
        assert_eq!(start_logo_color(light, 0, 1), Some(0xFF24_1C18));
        assert_eq!(start_logo_color(Config::default(), 0, 3), Some(0xFF24_1C18));
    }

    #[test]
    fn transparent_background_keeps_the_native_start_animation() {
        let clear = Config {
            hide_background: true,
            accent_state: 1,
            ..Config::default()
        };
        assert_eq!(start_logo_color(clear, 0, 1), None);
        assert_eq!(start_logo_color(clear, 0, 3), None);
        assert_eq!(start_logo_color(clear, 1, 1), Some(0xFFFF_FFFF));
        assert_eq!(
            start_logo_color(
                Config {
                    accent_state: 2,
                    ..clear
                },
                0,
                1
            ),
            None
        );
    }
}

#[cfg(test)]
mod islands_tests {
    use super::*;

    #[test]
    fn screen_coordinates_use_the_grids_own_origin_and_dpi_scale() {
        // 150% display scaling, with Explorer's background Grid inset from the taskbar HWND.
        assert_eq!(
            screen_span_to_surface(
                Span {
                    left: 450.0,
                    right: 1350.0,
                },
                Span {
                    left: 300.0,
                    right: 1920.0,
                },
                1080.0,
            ),
            Some(Span {
                left: 100.0,
                right: 700.0,
            })
        );
    }

    #[test]
    fn visible_tray_controls_beat_a_frame_with_empty_leading_space() {
        let app = Span {
            left: 1000.0,
            right: 1410.0,
        };
        let leaves = Span {
            left: 1510.0,
            right: 1900.0,
        };
        let frame = Span {
            left: 1420.0,
            right: 1920.0,
        };
        assert_eq!(
            tray_content_or_frame(Some(leaves), Some(frame), app, 1920.0),
            Some(leaves)
        );
        assert_eq!(tray_content_or_frame(None, Some(frame), app, 1920.0), None);
        assert!(
            build_island_layout(1920.0, 52.0, app, None, Some(leaves))
                .is_some_and(|layout| layout.tray.is_some())
        );
    }

    #[test]
    fn decorative_padding_shrinks_before_a_real_gap_is_merged() {
        let separated = build_island_layout(
            1000.0,
            52.0,
            Span {
                left: 500.0,
                right: 600.0,
            },
            None,
            Some(Span {
                left: 640.0,
                right: 850.0,
            }),
        );
        assert_eq!(
            separated.and_then(|layout| layout.tray.map(|tray| (layout.core, tray))),
            Some((
                Span {
                    left: 475.0,
                    right: 604.0
                },
                Span {
                    left: 636.0,
                    right: 862.0
                },
            ))
        );
        let crowded = build_island_layout(
            1000.0,
            52.0,
            Span {
                left: 500.0,
                right: 600.0,
            },
            None,
            Some(Span {
                left: 615.0,
                right: 800.0,
            }),
        );
        assert!(crowded.is_some_and(|layout| layout.tray.is_none()));
        let no_inner_padding = build_island_layout(
            1000.0,
            52.0,
            Span {
                left: 500.0,
                right: 600.0,
            },
            None,
            Some(Span {
                left: 628.0,
                right: 800.0,
            }),
        );
        assert!(no_inner_padding.is_some_and(|layout| layout.tray.is_none()));
    }

    #[test]
    fn shoulder_tips_do_not_touch_when_rounded_spans_leave_a_twelve_dip_body_gap() {
        // The raw controls are just short of the gap needed to trim padding. Rounding the
        // padded spans leaves a 12 DIP body gap. Splitting would make the two tips touch.
        let layout = build_island_layout(
            1000.0,
            52.0,
            Span {
                left: 100.0,
                right: 220.0,
            },
            None,
            Some(Span {
                left: 259.5,
                right: 469.5,
            }),
        );
        assert!(layout.is_some_and(|layout| layout.tray.is_none()));
    }

    #[test]
    fn central_island_includes_adjacent_start_but_not_distant_widgets() {
        let parts = [
            (
                Span {
                    left: 0.0,
                    right: 80.0,
                },
                false,
            ),
            (
                Span {
                    left: 452.0,
                    right: 500.0,
                },
                false,
            ),
            (
                Span {
                    left: 500.0,
                    right: 548.0,
                },
                true,
            ),
            (
                Span {
                    left: 548.0,
                    right: 596.0,
                },
                true,
            ),
        ];
        assert_eq!(
            app_cluster(&parts, 1920.0),
            Some(Span {
                left: 452.0,
                right: 596.0
            })
        );
    }

    #[test]
    fn detached_start_stays_compact_when_apps_have_a_large_leading_gap() {
        // A 150% display captured Start near x=188 DIP and the app row near x=450 DIP.
        // The native task-list HWND spans the gap, but visible button bounds do not.
        let parts = [
            (
                Span {
                    left: 188.0,
                    right: 233.0,
                },
                false,
            ),
            (
                Span {
                    left: 449.0,
                    right: 493.0,
                },
                false,
            ),
            (
                Span {
                    left: 493.0,
                    right: 541.0,
                },
                true,
            ),
            (
                Span {
                    left: 541.0,
                    right: 589.0,
                },
                true,
            ),
        ];
        let app = Span {
            left: 449.0,
            right: 589.0,
        };
        assert_eq!(app_cluster(&parts, 1280.0), Some(app));
        let start = detached_start(&parts, app);
        assert_eq!(
            start,
            Some(Span {
                left: 188.0,
                right: 233.0
            })
        );
        let layout = build_island_layout(1280.0, 52.0, app, start, None);
        assert!(layout.is_some_and(|layout| {
            layout.start.is_some_and(|start| {
                start.width() <= 70.0 && layout.core.left - start.right >= ISLANDS_MIN_GAP
            })
        }));
    }

    #[test]
    fn broad_native_task_list_is_not_an_app_button() {
        assert_eq!(
            app_cluster(
                &[(
                    Span {
                        left: 233.0,
                        right: 721.0
                    },
                    true
                )],
                1280.0
            ),
            None
        );
    }

    #[test]
    fn island_keeps_minimum_width_and_stays_on_screen() {
        let narrow = Span {
            left: 20.0,
            right: 68.0,
        };
        assert_eq!(
            padded_span(narrow, 16.0, 150.0, 1920.0),
            Some(Span {
                left: 0.0,
                right: 150.0
            })
        );
        let far_right = Span {
            left: 1860.0,
            right: 1908.0,
        };
        assert_eq!(
            padded_span(far_right, 16.0, 150.0, 1920.0),
            Some(Span {
                left: 1770.0,
                right: 1920.0
            })
        );
    }
}

#[cfg(test)]
mod drag_tests {
    use super::*;

    #[test]
    fn click_open_folder_skips_repeated_move_notices_but_hover_and_positional_stacks_keep_them() {
        let click = proto::StackGroup {
            open_on_click: true,
            ids: vec![vec![b'a' as u16], vec![b'b' as u16]],
            ..Default::default()
        };
        let hover = proto::StackGroup {
            open_on_click: false,
            ..click.clone()
        };
        assert!(!moves_need_stack_hover(1, std::slice::from_ref(&click), 0));
        assert!(moves_need_stack_hover(1, &[hover], 0));
        assert!(moves_need_stack_hover(0, &[click], 0));
        assert!(moves_need_stack_hover(1, &[], 0));
    }

    #[test]
    fn identity_folder_hover_does_not_refresh_all_taskbar_buttons() {
        assert!(!hover_transition_needs_pinned_refresh(None, true));
        assert!(!hover_transition_needs_pinned_refresh(Some(true), true));
        assert!(hover_transition_needs_pinned_refresh(Some(false), true));
        assert!(hover_transition_needs_pinned_refresh(None, false));
        assert!(hover_transition_needs_pinned_refresh(Some(true), false));
    }

    fn icon(left: i32) -> RECT {
        RECT {
            left,
            top: 500,
            right: left + 48,
            bottom: 548,
        }
    }

    #[test]
    fn taskbar_button_bounds_helper_rejects_far_drag_targets() {
        let source = icon(100);
        assert!(near_bounds(POINT { x: 120, y: 524 }, &source, 8, 8));
        assert!(near_bounds(POINT { x: 153, y: 524 }, &source, 8, 8));
        assert!(!near_bounds(POINT { x: 156, y: 524 }, &source, 8, 8));
        assert!(!near_bounds(POINT { x: 120, y: 557 }, &source, 8, 8));
    }

    #[test]
    fn folder_click_uses_press_screen_point_when_automation_bounds_lag() {
        let pressed = POINT { x: -120, y: 1040 };
        assert_eq!(unpack_point(pack_point(pressed)), pressed);
        assert!(folder_click_distance_ok(pressed, POINT { x: -97, y: 1040 }));
        assert!(!folder_click_distance_ok(
            pressed,
            POINT { x: -96, y: 1040 }
        ));
        assert!(!folder_click_distance_ok(pressed, POINT { x: 20, y: 1040 }));
    }

    fn drag_with_snapshot() -> Drag {
        let id = |name: &str| name.encode_utf16().collect::<Vec<_>>();
        Drag {
            source: id("a"),
            bar: 1,
            root: 1,
            from_folder_tile: false,
            start: POINT { x: 124, y: 524 },
            peer_offset: POINT::default(),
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
            last_live_target: Vec::new(),
            last_live_point: None,
            last_live_ms: 0,
        }
    }

    #[test]
    fn parked_peer_rectangles_are_aligned_to_the_visible_press() {
        let source = RECT {
            left: 900,
            top: 1078,
            right: 966,
            bottom: 1150,
        };
        let taskbar = RECT {
            left: 0,
            top: 1078,
            right: 1920,
            bottom: 1150,
        };
        let offset = peer_offset_from_pointer(
            POINT { x: 933, y: 1044 },
            (22.0, 24.0),
            (44.0, 48.0),
            source,
            taskbar,
        );
        assert_eq!(offset, Some(POINT { x: 0, y: -70 }));
        let source_id = "a".encode_utf16().collect::<Vec<_>>();
        let mut snapshot: Vec<(Vec<u16>, RECT)> = vec![
            (source_id.clone(), source),
            (
                "b".encode_utf16().collect::<Vec<_>>(),
                RECT {
                    left: 966,
                    right: 1032,
                    ..source
                },
            ),
        ];
        let drop_point = POINT { x: 999, y: 1044 };
        assert!(center_target(drop_point, &source_id, &snapshot).is_empty());
        assert!(translate_snapshot(
            &mut snapshot,
            offset.unwrap_or_default()
        ));
        assert_eq!(
            center_target(drop_point, &source_id, &snapshot),
            "b".encode_utf16().collect::<Vec<_>>()
        );
    }

    #[test]
    fn taskbar_local_peer_bounds_are_aligned_with_the_visible_button() {
        let source = RECT {
            left: 900,
            top: 0,
            right: 966,
            bottom: 72,
        };
        let taskbar = RECT {
            left: 0,
            top: 1078,
            right: 1920,
            bottom: 1150,
        };
        let offset = peer_offset_from_pointer(
            POINT { x: 933, y: 1033 },
            (22.0, 16.666_666_666_7),
            (44.0, 48.0),
            source,
            taskbar,
        );
        assert_eq!(offset, Some(POINT { x: 0, y: 1008 }));
        assert_eq!(
            offset.and_then(|offset| translated_rect(source, offset)),
            Some(RECT {
                top: 1008,
                bottom: 1080,
                ..source
            })
        );
        let source_id = "a".encode_utf16().collect::<Vec<_>>();
        let target_id = "b".encode_utf16().collect::<Vec<_>>();
        let mut snapshot = vec![
            (source_id.clone(), source),
            (
                target_id.clone(),
                RECT {
                    left: 966,
                    right: 1032,
                    ..source
                },
            ),
        ];
        let release = POINT { x: 999, y: 1032 };
        assert!(center_target(release, &source_id, &snapshot).is_empty());
        assert!(translate_snapshot(
            &mut snapshot,
            offset.unwrap_or_default()
        ));
        assert_eq!(center_target(release, &source_id, &snapshot), target_id);
    }

    #[test]
    fn source_button_calibrates_even_without_a_full_press_snapshot() {
        let source = RECT {
            left: 900,
            top: 0,
            right: 966,
            bottom: 72,
        };
        let taskbar = RECT {
            left: 0,
            top: 1078,
            right: 1920,
            bottom: 1150,
        };
        let id = "a".encode_utf16().collect::<Vec<_>>();
        let mut fallback_calls = 0;
        let peer = source_peer_rect(&id, &[], || {
            fallback_calls += 1;
            Some(source)
        });
        assert_eq!(fallback_calls, 1);
        assert_eq!(
            peer.and_then(|rect| {
                peer_offset_from_pointer(
                    POINT { x: 933, y: 1033 },
                    (22.0, 16.666_666_666_7),
                    (44.0, 48.0),
                    rect,
                    taskbar,
                )
            }),
            Some(POINT { x: 0, y: 1008 })
        );
        let snapshot = vec![(id.clone(), source)];
        assert_eq!(
            source_peer_rect(&id, &snapshot, || {
                fallback_calls += 1;
                None
            }),
            Some(source)
        );
        assert_eq!(
            fallback_calls, 1,
            "a complete snapshot avoids a second peer query"
        );
    }

    #[test]
    fn stale_drag_cleanup_targets_only_the_previous_highlight() {
        let id = |name: &str| name.encode_utf16().collect::<Vec<_>>();
        let mut drag = drag_with_snapshot();
        drag.candidate = id("b");
        drag.last_target = id("c");
        assert!(drag_highlights(&drag, 1, &id("b")));
        assert!(!drag_highlights(&drag, 1, &id("c")));
        assert!(!drag_highlights(&drag, 2, &id("b")));
        drag.from_folder_tile = true;
        assert!(drag_highlights(&drag, 1, &id("c")));
    }

    #[test]
    fn invalid_pointer_geometry_does_not_shift_taskbar_buttons() {
        let source = icon(100);
        let taskbar = RECT {
            left: 0,
            top: 500,
            right: 1920,
            bottom: 548,
        };
        let unchanged = peer_offset_from_pointer(
            POINT { x: 124, y: 524 },
            (24.0, 24.0),
            (48.0, 48.0),
            source,
            taskbar,
        );
        assert_eq!(unchanged, Some(POINT::default()));
        let outside = peer_offset_from_pointer(
            POINT { x: 124, y: 524 },
            (100.0, 24.0),
            (48.0, 48.0),
            source,
            taskbar,
        );
        assert!(outside.is_none());
        let excessive = peer_offset_from_pointer(
            POINT { x: 124, y: 524 },
            (24.0, 24.0),
            (48.0, 48.0),
            RECT {
                top: -1000,
                bottom: -952,
                ..source
            },
            RECT {
                top: 900,
                bottom: 948,
                ..taskbar
            },
        );
        assert!(excessive.is_none());
    }

    #[test]
    fn original_icon_center_is_unique_and_excludes_source_and_reorder_gaps() {
        let drag = drag_with_snapshot();
        let id = |name: &str| name.encode_utf16().collect::<Vec<_>>();
        assert!(center_target(POINT { x: 124, y: 524 }, &drag.source, &drag.snapshot).is_empty());
        assert!(center_target(POINT { x: 151, y: 524 }, &drag.source, &drag.snapshot).is_empty());
        assert!(center_target(POINT { x: 156, y: 524 }, &drag.source, &drag.snapshot).is_empty());
        assert_eq!(
            center_target(POINT { x: 157, y: 524 }, &drag.source, &drag.snapshot),
            id("b")
        );
        assert_eq!(
            center_target(POINT { x: 172, y: 524 }, &drag.source, &drag.snapshot),
            id("b")
        );
        assert_eq!(
            center_target(POINT { x: 186, y: 524 }, &drag.source, &drag.snapshot),
            id("b")
        );
        assert!(center_target(POINT { x: 187, y: 524 }, &drag.source, &drag.snapshot).is_empty());

        let mut ambiguous = drag.snapshot.clone();
        ambiguous.push((id("d"), icon(148)));
        assert!(center_target(POINT { x: 172, y: 524 }, &drag.source, &ambiguous).is_empty());
    }

    #[test]
    fn held_original_center_survives_native_reorder_but_quick_release_does_not() {
        let mut drag = drag_with_snapshot();
        let point = POINT { x: 172, y: 524 };
        update_drag_candidate(&mut drag, point, 1100, None);
        assert!(armed_drag_target(&drag, point, 1279, None).is_empty());
        // The live icon may have slid to x=220. The frozen hit still names the intended app.
        assert_eq!(
            armed_drag_target(&drag, point, 1280, None),
            "b".encode_utf16().collect::<Vec<_>>()
        );
        assert!(armed_drag_target(&drag, POINT { x: 151, y: 524 }, 1400, None).is_empty());
    }

    #[test]
    fn shifted_visible_target_requires_unique_center_and_dwell() {
        let id = |name: &str| name.encode_utf16().collect::<Vec<_>>();
        let point = POINT { x: 124, y: 524 };
        let b = id("b");
        let live = vec![(b.clone(), icon(100))];
        assert_eq!(unique_live_center(point, &id("a"), &live), Some(b.clone()));

        let mut drag = drag_with_snapshot();
        update_drag_candidate(&mut drag, point, 1100, Some(b.clone()));
        assert!(armed_drag_target(&drag, point, 1279, Some(b.clone())).is_empty());
        update_drag_candidate(&mut drag, point, 1250, Some(b.clone()));
        assert_eq!(armed_drag_target(&drag, point, 1280, Some(b.clone())), b);
        // Explorer can snap the icon away during release; a recent verified center survives.
        assert_eq!(armed_drag_target(&drag, point, 1280, None), id("b"));

        let overlap = vec![(id("b"), icon(100)), (id("c"), icon(100))];
        assert_eq!(
            unique_live_center(point, &id("a"), &overlap),
            Some(Vec::new())
        );
        assert!(armed_drag_target(&drag, point, 1280, Some(Vec::new())).is_empty());

        // The frozen position may belong to another app after a shift; the last unique live
        // center still identifies what the user held, provided release stays at that point.
        let mut shifted = drag_with_snapshot();
        let original_b_center = POINT { x: 172, y: 524 };
        update_drag_candidate(&mut shifted, original_b_center, 1100, Some(id("c")));
        update_drag_candidate(&mut shifted, original_b_center, 1250, Some(id("c")));
        assert_eq!(
            armed_drag_target(&shifted, original_b_center, 1280, None),
            id("c")
        );
    }

    #[test]
    fn switching_targets_or_leaving_the_center_resets_folder_intent() {
        let mut drag = drag_with_snapshot();
        let b = POINT { x: 172, y: 524 };
        let c = POINT { x: 220, y: 524 };
        update_drag_candidate(&mut drag, b, 1100, None);
        update_drag_candidate(&mut drag, c, 1200, None);
        assert!(armed_drag_target(&drag, c, 1279, None).is_empty());
        assert_eq!(
            armed_drag_target(&drag, c, 1380, None),
            "c".encode_utf16().collect::<Vec<_>>()
        );
        update_drag_candidate(&mut drag, POINT { x: 192, y: 524 }, 1400, None);
        assert!(drag.candidate.is_empty());
        assert!(armed_drag_target(&drag, c, 1800, None).is_empty());
    }

    #[test]
    fn no_snapshot_requires_observed_target_center_dwell() {
        let mut drag = drag_with_snapshot();
        drag.snapshot.clear();
        drag.snapshot_tried = false;
        drag.last_target = "b".encode_utf16().collect();
        let center = POINT { x: 172, y: 524 };
        // A long press followed by native reordering does not establish a folder target.
        assert!(app_drop_intent(&drag, center, 5000, None).is_empty());
        drag.entered_center_since = 4800;
        drag.entered_center_point = Some(center);
        assert!(app_drop_intent(&drag, center, 4979, None).is_empty());
        assert_eq!(app_drop_intent(&drag, center, 4980, None), drag.last_target);
        assert!(app_drop_intent(&drag, POINT { x: 200, y: 524 }, 5000, None).is_empty());
        // A failed snapshot still permits the separately observed target-center hold.
        drag.snapshot_tried = true;
        assert_eq!(app_drop_intent(&drag, center, 5000, None), drag.last_target);
        drag.entered_center_point = Some(POINT { x: 120, y: 524 });
        assert!(app_drop_intent(&drag, center, 5000, None).is_empty());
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
