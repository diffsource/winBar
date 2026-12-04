//! Taskbar XAML elements we track and change. Port of the core parts of tap/TaskbarTap.cpp.
//!
//! Threading: each tracked element lives on its XAML UI thread and is only touched there,
//! through its `DispatcherQueue`. `STATE` holds configuration and the tracked lists; it is never
//! held across a XAML call, because XAML fires property callbacks synchronously.
//! Per-element state uses `try_lock`: a failed lock means we re-entered from our own change.

use crate::bindings::Windows::Foundation::Rect;
use crate::bindings::Windows::System::{DispatcherQueue, DispatcherQueueHandler};
use crate::bindings::Windows::UI::Color;
use crate::bindings::Windows::UI::Xaml::Automation::Peers::FrameworkElementAutomationPeer;
use crate::bindings::Windows::UI::Xaml::Input::{PointerEventHandler, PointerRoutedEventArgs};
use crate::bindings::Windows::UI::Xaml::Media::{
    AcrylicBackgroundSource, AcrylicBrush, Brush, IAcrylicBrushFactory, SolidColorBrush,
    VisualTreeHelper, XamlCompositionBrushBase,
};
use crate::bindings::Windows::UI::Xaml::Shapes::Shape;
use crate::bindings::Windows::UI::Xaml::{
    DependencyObject, DependencyPropertyChangedCallback, FrameworkElement, IDependencyObject2,
    IUIElement10, UIElement, Visibility, VisualStateGroup, VisualStateManager,
};
use crate::bindings::Windows::Win32::{
    FindWindowExW, FindWindowW, GetClassNameW, GetTickCount64, GetWindowRect, HWND,
    IXamlDiagnostics, InstanceHandle, IsWindow, LPARAM, LRESULT, POINT, PtInRect, RECT,
    VisualElement, WPARAM,
};
use crate::motion::{self, Motion};
use crate::{guard, lock, wide};
use std::sync::{Arc, Mutex};
use std::thread::ThreadId;
use windows_core::{BSTR, IInspectable, Interface, PCWSTR, Weak};

const VISIBLE: Visibility = Visibility(0);
const COLLAPSED: Visibility = Visibility(1);
const AMBIGUOUS: isize = -1;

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
    /// App window that receives wheel notches (`proto::WBC1`), or 0.
    receiver: isize,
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
    },
    monitors: Vec::new(),
    owners: Vec::new(),
    items: Vec::new(),
    pinned: Vec::new(),
    hover_mode: 0,
    wheel_cycle: false,
    receiver: 0,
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

/// A taskbar app button, tracked through its `IconPanel`.
struct Pinned {
    handle: InstanceHandle,
    button: UiWeak<FrameworkElement>,
    panel: UiWeak<FrameworkElement>,
    states: UiWeak<VisualStateGroup>,
    parent: usize,
    queue: DispatcherQueue,
    root: usize,
    hidden_by_us: Mutex<bool>,
    motion: Mutex<Motion>,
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
            if element.Visibility()? != COLLAPSED {
                element.SetVisibility(COLLAPSED)?;
            }
            ui.changed = true;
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

fn apply_pinned(item: &Pinned) {
    let (Some(button), Some(states)) = (item.button.get(), item.states.get()) else {
        return;
    };
    let Ok(mut hidden_by_us) = item.hidden_by_us.try_lock() else {
        return;
    };
    let (config, siblings) = {
        let state = lock(&STATE);
        let config = state.config(item.root);
        let siblings: Vec<_> = if config.hide_pinned && config.keep_pinned > 0 {
            state
                .pinned
                .iter()
                .filter(|p| p.parent == item.parent)
                .cloned()
                .collect()
        } else {
            Vec::new()
        };
        (config, siblings)
    };
    let should_hide = config.hide_pinned
        && pinned_only(&states)
        && pinned_before(&button, &siblings) >= config.keep_pinned;
    if should_hide && !*hidden_by_us {
        *hidden_by_us = true;
        let _ = set_visibility(&button, COLLAPSED);
    } else if !should_hide && *hidden_by_us {
        *hidden_by_us = false;
        let _ = set_visibility(&button, VISIBLE);
    }
}

/// Pinned-only buttons left of `button`, in visual order.
fn pinned_before(button: &FrameworkElement, siblings: &[Arc<Pinned>]) -> u32 {
    if siblings.is_empty() {
        return 0;
    }
    let Ok(object) = button.cast::<DependencyObject>() else {
        return 0;
    };
    let Some(panel) = parent(&object) else {
        return 0;
    };
    let count = VisualTreeHelper::GetChildrenCount(&panel).unwrap_or(0);
    let mut before = 0;
    for index in 0..count {
        let Ok(child) =
            VisualTreeHelper::GetChild(&panel, index).and_then(|c| c.cast::<FrameworkElement>())
        else {
            continue;
        };
        if child == *button {
            break;
        }
        let sibling = siblings
            .iter()
            .find(|s| s.button.get().as_ref() == Some(&child));
        if sibling
            .and_then(|s| s.states.get())
            .is_some_and(|states| pinned_only(&states))
        {
            before += 1;
        }
    }
    before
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
    if equals(&element.Name, "IconPanel") {
        track_pinned(diag, element.Handle);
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
                hidden_by_us: Mutex::new(false),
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
            let target = item.clone();
            if let Ok(revoker) =
                group.CurrentStateChanged(move |_, _| guard((), || apply_pinned(&target)))
            {
                // Dropping the revoker would remove the handler; Explorer owns the element's lifetime.
                core::mem::forget(revoker);
            }
            watch_pointer(&ui, &item);
            apply_pinned(&item);
            return;
        }
    }
}

pub(crate) fn on_removed(handle: InstanceHandle) {
    let mut roots = Vec::new();
    let mut removed = Vec::new();
    {
        let mut state = lock(&STATE);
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
    }
    for item in removed {
        if item.hidden_by_us.try_lock().is_ok_and(|hidden| *hidden)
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
            lock(&STATE).receiver = receiver;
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
        // App stacks are not part of the Rust core yet: accept and ignore.
        proto::MSG_STACKS => Some(1),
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
    const SIGNATURE: windows_core::imp::ConstBuffer =
        <PointerEventHandler as windows_core::RuntimeType>::SIGNATURE;
}

/// Hover springs and wheel notches on an app button. Explorer may class-handle wheel input
/// before ordinary subscribers, so the wheel handler also sees handled events.
// The generated PointerEntered/PointerExited event helpers do not compile across modules
// (windows-bindgen 0.101), so all three go through AddHandler.
fn watch_pointer(button: &UIElement, item: &Arc<Pinned>) {
    let events = [
        (UIElement::PointerEnteredEvent(), Some(true)),
        (UIElement::PointerExitedEvent(), Some(false)),
        (UIElement::PointerWheelChangedEvent(), None),
    ];
    for (event, entered) in events {
        let Ok(event) = event else { continue };
        let target = item.clone();
        let handler = PointerEventHandler::new(move |_, args| {
            guard((), || match entered {
                Some(entered) => hover(&target, Some(entered)),
                None => {
                    if let Ok(args) = args.ok() {
                        on_wheel(&target, args);
                    }
                }
            });
        });
        let Ok(boxed) =
            windows_reference::IReference::from(AgileHandler(handler)).cast::<IInspectable>()
        else {
            continue;
        };
        let _ = button.AddHandler(&event, &boxed, entered.is_none());
    }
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

fn on_wheel(item: &Pinned, args: &PointerRoutedEventArgs) {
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
    let app_id = state.app_id.get_or_insert_with(|| app_id(&button)).clone();
    if app_id.is_empty() {
        return;
    }
    let Some(step) = motion::wheel_step(&mut state, delta, unsafe { GetTickCount64() }) else {
        return;
    };
    let _ = args.SetHandled(true);
    motion::post_window_cycle(receiver, taskbar, app_id, step);
}

/// Taskbar AppId from the button's automation id `Appid: <id>`; stable across reorder and
/// open/close. Empty when the button has none.
fn app_id(button: &FrameworkElement) -> Vec<u16> {
    let id = FrameworkElementAutomationPeer::CreatePeerForElement(button)
        .and_then(|peer| peer.GetAutomationId())
        .unwrap_or_default();
    match id.strip_prefix("Appid: ") {
        Some(id) if !id.is_empty() && id.encode_utf16().count() <= 256 => {
            id.encode_utf16().collect()
        }
        _ => Vec::new(),
    }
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
        let queue = item.queue.clone();
        enqueue(&queue, move || {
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
    if data.dwData != proto::WBM6 || data.lpData.is_null() {
        return 0;
    }
    let bytes =
        unsafe { core::slice::from_raw_parts(data.lpData as *const u8, data.cbData as usize) };
    let Some(entries) = proto::decode(bytes) else {
        return 0;
    };
    if !entries
        .iter()
        .all(|e| is_taskbar(e.taskbar as usize as HWND))
    {
        return 0;
    }
    let monitors = entries
        .iter()
        .map(|e| Config {
            taskbar: e.taskbar as isize,
            hide_background: e.flags & proto::FLAG_BACKGROUND != 0,
            tray_mask: e.tray_mask,
            hide_pinned: e.flags & proto::FLAG_PINNED != 0,
            keep_pinned: e.keep_pinned,
            accent_state: e.accent_state,
            accent_color: e.accent_color,
        })
        .collect();
    lock(&STATE).monitors = monitors;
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
                if let (Some(button), Ok(mut hidden)) =
                    (item.button.get(), item.hidden_by_us.try_lock())
                    && *hidden
                {
                    *hidden = false;
                    let _ = set_visibility(&button, VISIBLE);
                }
                if let (Some(panel), Ok(mut state)) = (item.panel.get(), item.motion.try_lock()) {
                    let hovering = state.hovering;
                    motion::hover(&panel, &mut state, 0, hovering);
                }
            });
        }));
    }
}
