//! Optional miniature app icons for the taskbar folder tile. Shell resolution and WIC scaling
//! run on a worker only when a folder's first four members change, never on Explorer's XAML thread.

use crate::bindings::*;
use crate::settings::{Settings, StackMember};
use crate::stacks;
use windows_core::Interface;

const MINI_SIDE: usize = 34;
const MINI_POSITIONS: [(usize, usize); 4] = [(10, 10), (52, 10), (10, 52), (52, 52)];

fn tile_icon_count(members: usize) -> usize {
    // WBS1 uses '+' in the fourth cell for a larger folder. Preserve that quiet overflow hint.
    if members > 4 { 3 } else { members.min(4) }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IconMember {
    app_id: String,
    launch_path: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Source {
    /// Also used by the helper to reject an atlas from an older group.
    members: [u64; 4],
    icons: [Vec<IconMember>; 4],
}

impl Source {
    /// Common pointer/foreground refreshes compare borrowed strings and avoid allocating or
    /// starting a worker. Folder edits and helper restarts take the slower snapshot path.
    pub fn matches_settings(&self, settings: &Settings) -> bool {
        self.icons.iter().enumerate().all(|(slot, icons)| {
            // Unused or invalid WBS1 slots deliberately have no icon source. A membership edit
            // changes the WBS1 bytes and takes the slow re-evaluation path.
            if icons.is_empty() {
                return true;
            }
            let expected: &[StackMember] = settings
                .app_stacks
                .groups
                .get(slot)
                .map_or(&[], |saved| saved.members.get(..icons.len()).unwrap_or(&[]));
            icons.len() == expected.len()
                && icons.iter().zip(expected).all(|(stored, current)| {
                    stored.app_id == current.app_id && stored.launch_path == current.launch_path
                })
        })
    }

    pub fn from_settings(settings: &Settings, wire: &[proto::StackGroup; 4]) -> Self {
        let mut source = Self::default();
        for (slot, group) in wire.iter().enumerate() {
            source.members[slot] = proto::stack_icon_members(group);
            if group.ids.len() < 2 {
                continue;
            }
            let Some(saved) = settings.app_stacks.groups.get(slot) else {
                continue;
            };
            source.icons[slot] = saved
                .members
                .iter()
                .take(tile_icon_count(group.ids.len()))
                .map(|member| IconMember {
                    app_id: member.app_id.clone(),
                    launch_path: member.launch_path.clone(),
                })
                .collect();
        }
        source
    }

    pub fn has_members(&self) -> bool {
        self.icons.iter().any(|group| !group.is_empty())
    }
}

/// A bounded, premultiplied BGRA atlas. A failed icon stays transparent and uses the helper's
/// existing initial. Each icon is resolved, scaled, copied and destroyed before the next one.
pub fn render(source: &Source) -> Option<Vec<u8>> {
    let initialized = unsafe { CoInitializeEx(core::ptr::null_mut(), 2) }.is_ok(); // STA
    if !initialized {
        return None;
    }
    let result = render_initialized(source);
    unsafe { CoUninitialize() };
    result
}

fn render_initialized(source: &Source) -> Option<Vec<u8>> {
    let factory = crate::colors::create::<IWICImagingFactory>(&CLSID_WICImagingFactory)?;
    let mut groups: [proto::StackIconGroup; 4] = Default::default();
    for (slot, out) in groups.iter_mut().enumerate() {
        out.members = source.members[slot];
        let Some(members) = source.icons.get(slot) else {
            continue;
        };
        let mut atlas = vec![0u8; proto::STACK_ICON_BYTES];
        for (index, member) in members.iter().enumerate().take(4) {
            let actual = StackMember {
                app_id: member.app_id.clone(),
                name: String::new(),
                launch_path: member.launch_path.clone(),
            };
            let icon = stacks::app_icon(&actual);
            if icon.is_null() {
                continue;
            }
            let pixels = icon_pixels(&factory, icon);
            let _ = unsafe { DestroyIcon(icon) };
            let Some(pixels) = pixels else {
                continue;
            };
            let (left, top) = MINI_POSITIONS[index];
            for row in 0..MINI_SIDE {
                let src = row * MINI_SIDE * 4;
                let dst = ((top + row) * proto::STACK_ICON_SIDE + left) * 4;
                atlas[dst..dst + MINI_SIDE * 4].copy_from_slice(&pixels[src..src + MINI_SIDE * 4]);
            }
            out.mask |= 1 << index;
        }
        if out.mask != 0 {
            out.pixels = atlas;
        }
    }
    proto::encode_stack_icons(&groups)
}

/// WIC handles old masked icons as well as alpha icons and returns PBGRA for XAML's bitmap.
fn icon_pixels(factory: &IWICImagingFactory, icon: HICON) -> Option<Vec<u8>> {
    unsafe {
        let bitmap = factory.CreateBitmapFromHICON(icon).ok()?;
        let scaler = factory.CreateBitmapScaler().ok()?;
        scaler
            .Initialize(
                &bitmap.cast::<IWICBitmapSource>().ok()?,
                MINI_SIDE as u32,
                MINI_SIDE as u32,
                3, // Fant interpolation
            )
            .ok()
            .ok()?;
        let converter = factory.CreateFormatConverter().ok()?;
        converter
            .Initialize(
                &scaler.cast::<IWICBitmapSource>().ok()?,
                &GUID_WICPixelFormat32bppPBGRA,
                0,
                None::<&IWICPalette>,
                0.0,
                0,
            )
            .ok()
            .ok()?;
        let mut pixels = vec![0u8; MINI_SIDE * MINI_SIDE * 4];
        converter
            .CopyPixels(
                None,
                (MINI_SIDE * 4) as u32,
                pixels.len() as u32,
                pixels.as_mut_ptr(),
            )
            .ok()
            .ok()?;
        Some(pixels)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mini_icons_fit_inside_bounded_atlas_without_overlap() {
        let mut covered = [false; proto::STACK_ICON_SIDE * proto::STACK_ICON_SIDE];
        for (x, y) in MINI_POSITIONS {
            assert!(x + MINI_SIDE <= proto::STACK_ICON_SIDE);
            assert!(y + MINI_SIDE <= proto::STACK_ICON_SIDE);
            for row in y..y + MINI_SIDE {
                for column in x..x + MINI_SIDE {
                    let pixel = row * proto::STACK_ICON_SIDE + column;
                    assert!(!covered[pixel]);
                    covered[pixel] = true;
                }
            }
        }
    }

    #[test]
    fn larger_folders_keep_the_fourth_cell_for_more_apps() {
        assert_eq!(tile_icon_count(2), 2);
        assert_eq!(tile_icon_count(4), 4);
        assert_eq!(tile_icon_count(5), 3);
        assert_eq!(tile_icon_count(12), 3);
    }
}
