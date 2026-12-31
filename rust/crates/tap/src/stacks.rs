//! App stacks (taskbar folders): which pinned buttons fold into a stack and the folder tile on
//! the anchor. The XAML functions run on the button's UI thread.

use crate::bindings::Windows::Storage::Streams::IBuffer;
use crate::bindings::Windows::UI::Color;
use crate::bindings::Windows::UI::Xaml::Controls::{Border, Canvas, Grid, Image, Panel, TextBlock};
use crate::bindings::Windows::UI::Xaml::Media::Imaging::WriteableBitmap;
use crate::bindings::Windows::UI::Xaml::Media::{ImageSource, SolidColorBrush};
use crate::bindings::Windows::UI::Xaml::{
    CornerRadius, FrameworkElement, HorizontalAlignment, Thickness, UIElement, VerticalAlignment,
    Visibility,
};
use crate::bindings::Windows::Win32::{
    GetAsyncKeyState, GetSystemMetrics, SM_SWAPBUTTON, VK_LBUTTON, VK_RBUTTON,
};
use windows_core::{Interface, Result};

// The pixel buffer exposed by Windows.UI.Xaml.Media.Imaging.WriteableBitmap implements this
// documented COM interface. Its bytes belong to the owning XAML UI thread; never retain the
// pointer after the copy or move it across threads.
windows_core::imp::define_interface!(
    IBufferByteAccess,
    IBufferByteAccess_Vtbl,
    0x905a0fef_bc53_11df_8c49_001e4fc686da
);
#[repr(C)]
pub struct IBufferByteAccess_Vtbl {
    base__: windows_core::IUnknown_Vtbl,
    buffer:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut *mut u8) -> windows_core::HRESULT,
}

/// Where a pinned button sits in a stack.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Stack {
    pub(crate) slot: u32,
    /// Members present on this taskbar.
    pub(crate) size: u32,
    /// The anchor stays visible and carries the badge or folder tile.
    pub(crate) anchor: bool,
    /// AppId group (WBS1) rather than a positional span.
    pub(crate) identity: bool,
}

/// Drops spans with fewer than two members, past position 31 or overlapping an earlier group.
pub(crate) fn sanitize_spans(requested: u64) -> u64 {
    let mut accepted = 0;
    let mut occupied = 0u64;
    for group in 0..4 {
        let span = (requested >> (group * 10)) & 0x3FF;
        let (start, count) = (span & 31, (span >> 5) & 31);
        if count < 2 || start + count > 32 {
            continue;
        }
        let bits = ((1u64 << count) - 1) << start;
        if occupied & bits != 0 {
            continue;
        }
        occupied |= bits;
        accepted |= span << (group * 10);
    }
    accepted
}

/// Positional stack containing the `position`-th tracked button of a taskbar.
pub(crate) fn stack_for_position(position: u32, spans: u64) -> Option<Stack> {
    (0..4).find_map(|slot| {
        let span = (spans >> (slot * 10)) & 0x3FF;
        let (start, count) = ((span & 31) as u32, ((span >> 5) & 31) as u32);
        (count >= 2 && position >= start && position < start + count).then_some(Stack {
            slot,
            size: count,
            anchor: position == start,
            identity: false,
        })
    })
}

/// The first enabled AppId group containing `app_id`, if at least two of its members are on the
/// same taskbar row (`present`, including this button). A member shown twice makes the group
/// ambiguous: it stays unfolded rather than hiding the wrong button.
pub(crate) fn identity_stack(
    groups: &[proto::StackGroup],
    mask: u32,
    app_id: &[u16],
    present: &[&[u16]],
) -> Option<Stack> {
    let (slot, group) = groups.iter().enumerate().take(4).find(|(slot, group)| {
        mask & (1 << slot) != 0 && group.ids.iter().any(|id| proto::same_id(id, app_id))
    })?;
    let mut first = None;
    let mut size = 0;
    for id in &group.ids {
        match present.iter().filter(|p| proto::same_id(p, id)).count() {
            0 => {}
            1 => {
                first.get_or_insert(id);
                size += 1;
            }
            _ => return None,
        }
    }
    (size >= 2).then(|| Stack {
        slot: slot as u32,
        size,
        anchor: first.is_some_and(|first| proto::same_id(first, app_id)),
        identity: true,
    })
}

/// `on_demand`: the pinned-app setting would hide this button. Anchors and expanded stacks stay;
/// a positional stack folds only pinned-only members, an identity stack all its members.
pub(crate) fn should_hide(
    on_demand: bool,
    pinned_only: bool,
    stack: Option<Stack>,
    expanded: bool,
) -> bool {
    if expanded || stack.is_some_and(|s| s.anchor) {
        return false;
    }
    on_demand || stack.is_some_and(|s| s.identity || pinned_only)
}

/// A worker result belongs to exactly the WBS1 membership currently assigned to each slot.
/// This rejects a late WBS2 result even if the same slot was reused for a different folder.
pub(crate) fn icons_match_groups(
    groups: &[proto::StackGroup],
    icons: &[proto::StackIconGroup; 4],
) -> bool {
    groups.len() == 4
        && groups.iter().zip(icons).all(|(group, image)| {
            let allowed = (1u8 << group.ids.len().min(4)) - 1;
            image.members == proto::stack_icon_members(group)
                && image.mask & !allowed == 0
                && (group.ids.len() >= 2 || image.mask == 0)
        })
}

/// GetAsyncKeyState reports physical buttons; with swapped mouse buttons the primary one is the right.
pub(crate) fn primary_button_down() -> bool {
    let key = if unsafe { GetSystemMetrics(SM_SWAPBUTTON) } != 0 {
        VK_RBUTTON
    } else {
        VK_LBUTTON
    };
    (unsafe { GetAsyncKeyState(key) } as u16) & 0x8000 != 0
}

/// Hover suppression must never take over a press that belongs to Explorer's native click,
/// context menu, middle-click, or drag handling. These VK values are physical mouse buttons.
pub(crate) fn any_mouse_button_down() -> bool {
    [VK_LBUTTON, VK_RBUTTON, 4] // VK_MBUTTON
        .into_iter()
        .any(|key| (unsafe { GetAsyncKeyState(key) } as u16) & 0x8000 != 0)
}

fn activate<T: windows_core::RuntimeName + Interface>() -> Result<T> {
    // Filtered bindings have no constructors; activate the class directly.
    windows_core::factory::<T, windows_core::imp::IGenericFactory>()?.ActivateInstance::<T>()
}

fn brush(a: u8, r: u8, g: u8, b: u8) -> Result<SolidColorBrush> {
    let brush = SolidColorBrush::new()?;
    brush.SetColor(Color { a, r, g, b })?;
    Ok(brush)
}

fn align(element: &impl Interface, h: i32, v: i32) -> Result<()> {
    let element = element.cast::<FrameworkElement>()?;
    element.SetHorizontalAlignment(HorizontalAlignment(h))?;
    element.SetVerticalAlignment(VerticalAlignment(v))
}

const LEFT_OR_TOP: i32 = 0;
const CENTER: i32 = 1;
const RIGHT: i32 = 2;

fn corners(radius: f64) -> CornerRadius {
    CornerRadius {
        top_left: radius,
        top_right: radius,
        bottom_right: radius,
        bottom_left: radius,
    }
}

/// Effective taskbar treatment received from winBar for this monitor. The group color is
/// independent: users can keep a folder pigment while switching the surrounding theme.
#[derive(Clone, Copy)]
pub(crate) struct FolderLook {
    pub(crate) islands: bool,
    pub(crate) accent_state: u32,
    /// ABGR, like the Explorer accent snapshot.
    pub(crate) accent_color: u32,
    /// Windows system light mode for default and clear styles without a reliable tint.
    pub(crate) system_light: bool,
}

struct FolderTreatment {
    surface: Color,
    outline: Color,
    cell: Color,
    cell_outline: Color,
    ink: Color,
    outline_width: f64,
}

fn color(a: u8, rgb: (u8, u8, u8)) -> Color {
    Color {
        a,
        r: rgb.0,
        g: rgb.1,
        b: rgb.2,
    }
}

fn mixed(a: (u8, u8, u8), b: (u8, u8, u8), weight: u16) -> (u8, u8, u8) {
    let channel =
        |a: u8, b: u8| ((u16::from(a) * (255 - weight) + u16::from(b) * weight + 127) / 255) as u8;
    (channel(a.0, b.0), channel(a.1, b.1), channel(a.2, b.2))
}

fn is_light(rgb: (u8, u8, u8)) -> bool {
    u32::from(rgb.0) * 2126 + u32::from(rgb.1) * 7152 + u32::from(rgb.2) * 722 > 1_430_000
}

fn folder_treatment(folder_color: u32, look: FolderLook) -> FolderTreatment {
    let folder = (
        (folder_color >> 16) as u8,
        (folder_color >> 8) as u8,
        folder_color as u8,
    );
    if look.islands {
        // The black dock already defines the silhouette. One quiet inset is enough here.
        return FolderTreatment {
            surface: color(255, mixed((24, 24, 26), folder, 24)),
            outline: color(0, (0, 0, 0)),
            cell: color(255, mixed((43, 43, 46), folder, 10)),
            cell_outline: color(0, (0, 0, 0)),
            ink: color(255, (255, 255, 255)),
            outline_width: 0.0,
        };
    }

    let has_tint = (2..=4).contains(&look.accent_state) && look.accent_color >> 24 != 0;
    let tint = if has_tint {
        (
            look.accent_color as u8,
            (look.accent_color >> 8) as u8,
            (look.accent_color >> 16) as u8,
        )
    } else {
        (0, 0, 0)
    };
    let light = if has_tint {
        is_light(tint)
    } else {
        look.system_light
    };
    let base = if !has_tint && light {
        (233, 238, 244) // The open popup's light fallback, #E9EEF4.
    } else if !has_tint {
        (32, 35, 42) // The open popup's dark fallback, #20232A.
    } else if light {
        (234, 239, 246)
    } else {
        (24, 32, 43)
    };
    let tinted = if has_tint {
        mixed(base, tint, if light { 40 } else { 70 })
    } else {
        base
    };
    let surface = mixed(tinted, folder, 38);
    let alpha = match (look.accent_state, has_tint) {
        (3, _) => 235, // Blur keeps the backdrop soft without washing out fallback glyphs.
        (4, _) | (2, false) => 225, // Acrylic and clear are lighter glass treatments.
        _ => 250,      // Solid tint and the default taskbar read as a single quiet surface.
    };
    FolderTreatment {
        surface: color(alpha, surface),
        outline: if light {
            color(42, (32, 48, 69))
        } else {
            color(52, (255, 255, 255))
        },
        cell: if light {
            color(175, (255, 255, 255))
        } else {
            color(48, (255, 255, 255))
        },
        cell_outline: if light {
            color(26, (32, 48, 69))
        } else {
            color(32, (255, 255, 255))
        },
        ink: if light {
            color(255, (24, 36, 52))
        } else {
            color(255, (255, 255, 255))
        },
        outline_width: 1.0,
    }
}

/// Badge for a stack anchor, added to its `IconPanel` grid. A positional stack gets a small count
/// in the corner. An identity stack gets a themed tile with four small app marks inside a
/// transparent hit area over the whole button: if the pointer reaches TaskListButton itself,
/// Explorer opens its thumbnail preview or the anchor app.
pub(crate) fn build_badge(identity: bool) -> Result<Border> {
    let badge = activate::<Border>()?;
    let side = if identity { 32.0 } else { 15.0 };
    let frame = badge.cast::<FrameworkElement>()?;
    frame.SetWidth(side)?;
    frame.SetHeight(side)?;
    badge.SetCornerRadius(corners(if identity { 11.0 } else { 8.0 }))?;
    badge.SetBackground(&brush(160, 38, 55, 79)?)?;
    badge.SetBorderBrush(&brush(108, 255, 255, 255)?)?;
    badge.SetBorderThickness(Thickness {
        left: 1.0,
        top: 1.0,
        right: 1.0,
        bottom: 1.0,
    })?;
    if identity {
        align(&badge, CENTER, CENTER)?;
    } else {
        align(&badge, RIGHT, LEFT_OR_TOP)?;
    }
    badge.cast::<UIElement>()?.SetIsHitTestVisible(identity)?;
    if !identity {
        let count = activate::<TextBlock>()?;
        count.SetFontSize(9.0)?;
        count.SetForeground(&brush(255, 255, 255, 255)?)?;
        align(&count, CENTER, CENTER)?;
        badge.SetChild(&count)?;
        return Ok(badge);
    }
    let canvas = Canvas::new()?;
    let cells = canvas.cast::<Panel>()?.Children()?;
    for glyph in 0..4 {
        let cell = activate::<Border>()?;
        let frame = cell.cast::<FrameworkElement>()?;
        frame.SetWidth(10.5)?;
        frame.SetHeight(10.5)?;
        cell.SetCornerRadius(corners(3.5))?;
        cell.SetBackground(&brush(82, 255, 255, 255)?)?;
        cell.SetBorderBrush(&brush(75, 255, 255, 255)?)?;
        cell.SetBorderThickness(Thickness {
            left: 0.5,
            top: 0.5,
            right: 0.5,
            bottom: 0.5,
        })?;
        let letter = activate::<TextBlock>()?;
        letter.SetFontSize(7.5)?;
        align(&letter, CENTER, CENTER)?;
        cell.SetChild(&letter)?;
        let left = if glyph % 2 == 1 { 17.5 } else { 4.0 };
        let top = if glyph / 2 == 1 { 17.5 } else { 4.0 };
        Canvas::SetLeft(&cell, left)?;
        Canvas::SetTop(&cell, top)?;
        cells.Append(&cell.cast::<UIElement>()?)?;
    }
    let image = activate::<Image>()?;
    let frame = image.cast::<FrameworkElement>()?;
    frame.SetWidth(32.0)?;
    frame.SetHeight(32.0)?;
    image.cast::<UIElement>()?.SetIsHitTestVisible(false)?;
    cells.Append(&image.cast::<UIElement>()?)?;
    badge.SetChild(&canvas)?;
    let hit = activate::<Border>()?;
    hit.SetBackground(&brush(0, 0, 0, 0)?)?;
    Grid::SetRowSpan(&hit, 8)?;
    Grid::SetColumnSpan(&hit, 8)?;
    hit.SetChild(&badge)?;
    Ok(hit)
}

fn drop_cue_colors(accent_color: u32) -> (u8, u8, u8, u8, u8, u8) {
    let (r, g, b) = if accent_color == 0 {
        // A calm blue-gray keeps the dark outline legible on a light Windows taskbar and the
        // translucent fill legible on a dark one when no custom tint is available.
        (127, 164, 196)
    } else {
        (
            (accent_color >> 16) as u8,
            (accent_color >> 8) as u8,
            accent_color as u8,
        )
    };
    let light = u32::from(r) * 2126 + u32::from(g) * 7152 + u32::from(b) * 722 > 1_430_000;
    let (ink_r, ink_g, ink_b) = if light { (23, 39, 57) } else { (240, 249, 255) };
    (r, g, b, ink_r, ink_g, ink_b)
}

/// A quiet folder drop cue over an app icon. It never receives input: Explorer keeps its native
/// click and between-icon reorder gesture, while the central folder zone has a visible target.
/// The tint follows the taskbar color, with a neutral fallback for Windows' default style.
pub(crate) fn build_drop_cue(accent_color: u32) -> Result<Border> {
    let (r, g, b, ink_r, ink_g, ink_b) = drop_cue_colors(accent_color);
    let cue = activate::<Border>()?;
    let frame = cue.cast::<FrameworkElement>()?;
    // Keep the cue inside Explorer's existing 32-DIP icon panel so it cannot change taskbar
    // measurement or make neighboring buttons shift on its own.
    frame.SetWidth(32.0)?;
    frame.SetHeight(32.0)?;
    align(&cue, CENTER, CENTER)?;
    cue.SetCornerRadius(corners(10.0))?;
    cue.SetBackground(&brush(58, r, g, b)?)?;
    cue.SetBorderBrush(&brush(218, ink_r, ink_g, ink_b)?)?;
    cue.SetBorderThickness(Thickness {
        left: 1.0,
        top: 1.0,
        right: 1.0,
        bottom: 1.0,
    })?;
    cue.cast::<UIElement>()?.SetIsHitTestVisible(false)?;

    let canvas = Canvas::new()?;
    let plus = activate::<Border>()?;
    let plus_frame = plus.cast::<FrameworkElement>()?;
    plus_frame.SetWidth(13.0)?;
    plus_frame.SetHeight(13.0)?;
    plus.SetCornerRadius(corners(6.5))?;
    plus.SetBackground(&brush(238, r, g, b)?)?;
    plus.SetBorderBrush(&brush(170, ink_r, ink_g, ink_b)?)?;
    plus.SetBorderThickness(Thickness {
        left: 0.5,
        top: 0.5,
        right: 0.5,
        bottom: 0.5,
    })?;
    let glyph = activate::<TextBlock>()?;
    glyph.SetText("+")?;
    glyph.SetFontSize(10.5)?;
    glyph.SetForeground(&brush(255, ink_r, ink_g, ink_b)?)?;
    align(&glyph, CENTER, CENTER)?;
    plus.SetChild(&glyph)?;
    Canvas::SetLeft(&plus, 18.0)?;
    Canvas::SetTop(&plus, 18.0)?;
    canvas
        .cast::<Panel>()?
        .Children()?
        .Append(&plus.cast::<UIElement>()?)?;
    cue.SetChild(&canvas)?;
    Ok(cue)
}

/// Refresh the cached cue after a theme/color change. Called only when a new drag target appears.
pub(crate) fn paint_drop_cue(cue: &Border, accent_color: u32) -> Result<()> {
    let (r, g, b, ink_r, ink_g, ink_b) = drop_cue_colors(accent_color);
    cue.SetBackground(&brush(58, r, g, b)?)?;
    cue.SetBorderBrush(&brush(218, ink_r, ink_g, ink_b)?)?;
    let plus = cue
        .Child()?
        .cast::<Panel>()?
        .Children()?
        .GetAt(0)?
        .cast::<Border>()?;
    plus.SetBackground(&brush(238, r, g, b)?)?;
    plus.SetBorderBrush(&brush(170, ink_r, ink_g, ink_b)?)?;
    plus.Child()?
        .cast::<TextBlock>()?
        .SetForeground(&brush(255, ink_r, ink_g, ink_b)?)
}

/// Positional badge text: the number of apps in the stack.
pub(crate) fn paint_count(badge: &Border, size: u32) -> Result<()> {
    badge
        .Child()?
        .cast::<TextBlock>()?
        .SetText(&size.to_string())
}

/// Folder tile color and fallback initials. The app icons, when available, are drawn by one
/// transparent atlas above the cells; transparent icon pixels do not reveal a duplicate letter.
pub(crate) fn paint_folder(
    hit: &Border,
    folder_color: u32,
    glyphs: [u16; 4],
    size: u32,
    icon_mask: u8,
    look: FolderLook,
) -> Result<()> {
    let treatment = folder_treatment(folder_color, look);
    let folder = hit.Child()?.cast::<Border>()?;
    let surface = treatment.surface;
    folder.SetBackground(&brush(surface.a, surface.r, surface.g, surface.b)?)?;
    let outline = treatment.outline;
    folder.SetBorderBrush(&brush(outline.a, outline.r, outline.g, outline.b)?)?;
    folder.SetBorderThickness(Thickness {
        left: treatment.outline_width,
        top: treatment.outline_width,
        right: treatment.outline_width,
        bottom: treatment.outline_width,
    })?;
    let ink = treatment.ink;
    let foreground = brush(ink.a, ink.r, ink.g, ink.b)?;
    let plate = treatment.cell;
    let plate_brush = brush(plate.a, plate.r, plate.g, plate.b)?;
    let edge = treatment.cell_outline;
    let edge_brush = brush(edge.a, edge.r, edge.g, edge.b)?;
    let cell_edge = if look.islands { 0.0 } else { 0.5 };
    let cells = folder.Child()?.cast::<Panel>()?.Children()?;
    for (index, glyph) in (0u32..).zip(glyphs) {
        let cell = cells.GetAt(index)?.cast::<Border>()?;
        cell.SetBackground(&plate_brush)?;
        cell.SetBorderBrush(&edge_brush)?;
        cell.SetBorderThickness(Thickness {
            left: cell_edge,
            top: cell_edge,
            right: cell_edge,
            bottom: cell_edge,
        })?;
        let letter = cell.Child()?.cast::<TextBlock>()?;
        let text = if glyph == 0 {
            String::new()
        } else {
            String::from_utf16_lossy(&[glyph])
        };
        letter.SetText(&text)?;
        letter.SetForeground(&foreground)?;
        cell.cast::<UIElement>()?.SetVisibility(Visibility(
            if index < size && icon_mask & (1 << index) == 0 {
                0
            } else {
                1
            },
        ))?;
    }
    Ok(())
}

/// One bitmap update per WBS2 snapshot, rather than recreating XAML images on every taskbar
/// refresh. The atlas is validated by proto and copied into the XAML-owned buffer on this thread.
pub(crate) fn paint_folder_icons(
    hit: &Border,
    icons: Option<&proto::StackIconGroup>,
) -> Result<()> {
    let folder = hit.Child()?.cast::<Border>()?;
    let children = folder.Child()?.cast::<Panel>()?.Children()?;
    let image = children.GetAt(4)?.cast::<Image>()?;
    let Some(icons) = icons.filter(|icons| icons.mask != 0) else {
        return image.SetSource(None::<&ImageSource>);
    };
    if icons.pixels.len() != proto::STACK_ICON_BYTES {
        return image.SetSource(None::<&ImageSource>);
    }
    let bitmap = WriteableBitmap::CreateInstanceWithDimensions(
        proto::STACK_ICON_SIDE as i32,
        proto::STACK_ICON_SIDE as i32,
    )?;
    let buffer: IBuffer = bitmap.PixelBuffer()?;
    if buffer.Length()? as usize != proto::STACK_ICON_BYTES {
        return image.SetSource(None::<&ImageSource>);
    }
    let access = buffer.cast::<IBufferByteAccess>()?;
    let mut destination = core::ptr::null_mut();
    unsafe { (access.vtable().buffer)(access.as_raw(), &mut destination).ok()? };
    if destination.is_null() {
        return image.SetSource(None::<&ImageSource>);
    }
    unsafe {
        core::ptr::copy_nonoverlapping(icons.pixels.as_ptr(), destination, icons.pixels.len());
    }
    bitmap.Invalidate()?;
    image.SetSource(&bitmap.cast::<ImageSource>()?)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::indexing_slicing)]
mod tests {
    use super::*;

    fn span(start: u64, count: u64) -> u64 {
        start | count << 5
    }

    #[test]
    fn spans_drop_short_overflowing_and_overlapping_groups() {
        let requested = span(0, 3) | span(2, 2) << 10 | span(4, 1) << 20 | span(5, 2) << 30;
        assert_eq!(sanitize_spans(requested), span(0, 3) | span(5, 2) << 30);
        assert_eq!(sanitize_spans(span(31, 2)), 0);
        assert_eq!(sanitize_spans(span(30, 2) << 10), span(30, 2) << 10);
    }

    #[test]
    fn position_finds_its_stack_and_anchor() {
        let spans = span(1, 3) | span(6, 2) << 10;
        assert_eq!(stack_for_position(0, spans), None);
        let anchor = stack_for_position(1, spans).unwrap();
        assert!(anchor.anchor && anchor.slot == 0 && anchor.size == 3);
        assert!(!stack_for_position(3, spans).unwrap().anchor);
        assert_eq!(stack_for_position(4, spans), None);
        assert_eq!(stack_for_position(7, spans).unwrap().slot, 1);
    }

    fn utf16(text: &str) -> Vec<u16> {
        text.encode_utf16().collect()
    }

    #[test]
    fn identity_groups_need_two_unique_members() {
        let mut groups: Vec<proto::StackGroup> = vec![Default::default(); 4];
        groups[2].ids = vec![utf16("Mail"), utf16("Chrome"), utf16("Edge")];
        let (chrome, edge, mail) = (utf16("chrome"), utf16("Edge"), utf16("Mail"));
        let present = [chrome.as_slice(), edge.as_slice()];
        let stack = identity_stack(&groups, 4, &edge, &present).unwrap();
        assert_eq!((stack.slot, stack.size, stack.anchor), (2, 2, false));
        assert!(
            identity_stack(&groups, 4, &chrome, &present)
                .unwrap()
                .anchor
        );
        assert_eq!(identity_stack(&groups, 1, &edge, &present), None);
        assert_eq!(identity_stack(&groups, 4, &mail, &[mail.as_slice()]), None);
        let twice = [chrome.as_slice(), edge.as_slice(), edge.as_slice()];
        assert_eq!(identity_stack(&groups, 4, &chrome, &twice), None);
    }

    #[test]
    fn anchors_and_expanded_stacks_stay_visible() {
        let member = |identity| {
            Some(Stack {
                slot: 0,
                size: 2,
                anchor: false,
                identity,
            })
        };
        let anchor = Some(Stack {
            anchor: true,
            ..member(true).unwrap()
        });
        assert!(should_hide(false, true, member(false), false));
        assert!(!should_hide(false, false, member(false), false));
        assert!(should_hide(false, false, member(true), false));
        assert!(!should_hide(true, true, anchor, false));
        assert!(!should_hide(true, true, member(true), true));
        assert!(should_hide(true, true, None, false));
        assert!(!should_hide(false, true, None, false));
    }

    #[test]
    fn late_icon_snapshot_cannot_paint_a_reused_folder_slot() {
        let mut groups: [proto::StackGroup; 4] = Default::default();
        groups[0].ids = vec![utf16("Chrome"), utf16("Firefox")];
        let mut icons: [proto::StackIconGroup; 4] = Default::default();
        for (group, icon) in groups.iter().zip(&mut icons) {
            icon.members = proto::stack_icon_members(group);
        }
        icons[0].mask = 0b0011;
        assert!(icons_match_groups(&groups, &icons));
        groups[0].ids.reverse();
        assert!(!icons_match_groups(&groups, &icons));
        groups[0].ids = vec![utf16("Edge"), utf16("Notepad")];
        assert!(!icons_match_groups(&groups, &icons));
        groups[0].ids.clear();
        assert!(!icons_match_groups(&groups, &icons));
    }

    fn over(foreground: Color, background: Color) -> Color {
        let alpha = u32::from(foreground.a);
        let mix = |front: u8, back: u8| {
            ((u32::from(front) * alpha + u32::from(back) * (255 - alpha) + 127) / 255) as u8
        };
        Color {
            a: 255,
            r: mix(foreground.r, background.r),
            g: mix(foreground.g, background.g),
            b: mix(foreground.b, background.b),
        }
    }

    fn contrast(a: Color, b: Color) -> f64 {
        let luminance = |color: Color| {
            let linear = |channel: u8| {
                let value = f64::from(channel) / 255.0;
                if value <= 0.04045 {
                    value / 12.92
                } else {
                    ((value + 0.055) / 1.055).powf(2.4)
                }
            };
            linear(color.r) * 0.2126 + linear(color.g) * 0.7152 + linear(color.b) * 0.0722
        };
        let (a, b) = (luminance(a), luminance(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    #[test]
    fn folder_fallback_glyphs_remain_readable_over_light_and_dark_windows() {
        let looks = [
            FolderLook {
                islands: true,
                accent_state: 0,
                accent_color: 0,
                system_light: false,
            },
            FolderLook {
                islands: false,
                accent_state: 0,
                accent_color: 0,
                system_light: true,
            },
            FolderLook {
                islands: false,
                accent_state: 0,
                accent_color: 0,
                system_light: false,
            },
            FolderLook {
                islands: false,
                accent_state: 2,
                accent_color: 0,
                system_light: true,
            },
            FolderLook {
                islands: false,
                accent_state: 2,
                accent_color: 0xFFF2_F4F8,
                system_light: false,
            },
            FolderLook {
                islands: false,
                accent_state: 3,
                accent_color: 0xFF18_1410,
                system_light: false,
            },
            FolderLook {
                islands: false,
                accent_state: 4,
                accent_color: 0xFF18_1410,
                system_light: false,
            },
        ];
        // A vivid custom folder color must not decide whether initials use light or dark ink.
        for look in looks {
            let treatment = folder_treatment(0xE70F65, look);
            for backdrop in [color(255, (0, 0, 0)), color(255, (255, 255, 255))] {
                let surface = over(treatment.surface, backdrop);
                let cell = over(treatment.cell, surface);
                assert!(contrast(treatment.ink, cell) >= 4.5);
            }
        }
    }

    #[test]
    fn folder_finish_follows_islands_blur_and_acrylic_without_changing_geometry() {
        let base = FolderLook {
            islands: false,
            accent_state: 2,
            accent_color: 0xFF18_1410,
            system_light: false,
        };
        let opaque = folder_treatment(0x0A84FF, base);
        let blur = folder_treatment(
            0x0A84FF,
            FolderLook {
                accent_state: 3,
                ..base
            },
        );
        let acrylic = folder_treatment(
            0x0A84FF,
            FolderLook {
                accent_state: 4,
                ..base
            },
        );
        let islands = folder_treatment(
            0x0A84FF,
            FolderLook {
                islands: true,
                ..base
            },
        );
        assert!(opaque.surface.a > blur.surface.a && blur.surface.a > acrylic.surface.a);
        assert_eq!(islands.surface.a, 255);
        assert_eq!(islands.outline_width, 0.0);
        assert!(islands.surface.r < 60 && islands.surface.g < 60 && islands.surface.b < 60);
    }
}
