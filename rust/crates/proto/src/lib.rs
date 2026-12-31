//! Wire protocol between TaskbarTweaker.exe and TaskbarTap.dll (and the older C++ TaskbarTap.dll).
//! Message numbers and the WBM6 layout must remain compatible with older helper DLLs.
#![no_std]
extern crate alloc;
use alloc::vec::Vec;

/// Helper window class of the Rust DLL. Bump the suffix when the protocol changes:
/// Explorer keeps an older DLL loaded until it restarts.
pub const TAP_CLASS: &str = "TaskbarTweakerTapR2";
/// Older helper window classes, newest first. An R1 helper stays pinned until Explorer restarts.
pub const LEGACY_TAP_CLASSES: [&str; 3] = [
    "TaskbarTweakerTapR1",
    "TaskbarTweakerTap16",
    "TaskbarTweakerTap15",
];
/// {3F0F7A5E-8E3B-4C1D-9B2A-6D1E5C7A9B42}, the CLSID both DLLs register.
pub const TAP_CLSID: u128 = 0x3F0F7A5E_8E3B_4C1D_9B2A_6D1E5C7A9B42;

const WM_APP: u32 = 0x8000;
/// wParam 1 hides the XAML background, 0 restores it.
pub const MSG_BACKGROUND: u32 = WM_APP;
/// wParam is a mask of tray parts to hide, see `TRAY_*`.
pub const MSG_TRAY: u32 = WM_APP + 1;
/// wParam bit 0 hides pinned-only buttons, bits 1.. are the number of pinned buttons to keep (max 10).
pub const MSG_PINNED: u32 = WM_APP + 2;
/// wParam four 10-bit stack spans (5-bit start, 5-bit count), lParam bit 0 reveal all, bit 1
/// pointer over a taskbar, bit 2 collapse stacks, bits 3..6 the identity folder slots, bit 7
/// allows creating folders by dragging apps. The app sends zeros to clear an earlier app's state.
pub const MSG_STACKS: u32 = WM_APP + 3;
/// Old helpers ignore this spare `MSG_STACKS` lParam bit.
pub const STACKS_ALLOW_CREATE: usize = 1 << 7;
/// wParam is the receiver HWND for stack hover, WBD1 drops and WBC1 wheel events; 0 clears it.
pub const MSG_HOVER_RECEIVER: u32 = WM_APP + 4;
/// DLL to app: wParam owning taskbar HWND (0 if unresolved), lParam see stack_hover.
pub const MSG_STACK_HOVER: u32 = WM_APP + 5;
/// wParam accent state (0..=4), lParam ABGR tint.
pub const MSG_ACCENT: u32 = WM_APP + 6;
/// wParam icon hover motion: 0 off, 1 magnify, 2 lift, 3 quick pop.
pub const MSG_HOVER_MOTION: u32 = WM_APP + 7;
/// wParam taskbar HWND, lParam `duration_ms << 8 | mode` (1 rise, 2 fade, 3 glide and fade; 80..=450 ms).
pub const MSG_ENTRANCE: u32 = WM_APP + 8;
/// wParam 1 sends `WBC1` wheel events to the hover receiver, 0 stops them.
pub const MSG_WHEEL: u32 = WM_APP + 9;
/// wParam 1 enables the Edge Islands taskbar silhouette, 0 restores the regular background.
/// Older helpers ignore this optional message.
pub const MSG_DOCK_SHAPE: u32 = WM_APP + 10;
/// wParam 1 collapses native Windows Search; 0 restores its original visibility. The app keeps
/// it collapsed in Edge Islands while its own elevated Alt search launcher is available.
/// Older helpers ignore this optional message.
pub const MSG_SEARCH: u32 = WM_APP + 11;
/// wParam: bit 0 enables a theme-matched Start logo, bit 1 is Windows light mode.
/// Older helpers ignore this optional message.
pub const MSG_START_LOGO: u32 = WM_APP + 12;
/// `COPYDATASTRUCT::dwData` of a per-monitor snapshot.
pub const WBM6: usize = 0x5742_4D36;
/// `COPYDATASTRUCT::dwData` of a wheel notch over an app icon, DLL to app.
pub const WBC1: usize = 0x5742_4331;
/// `COPYDATASTRUCT::dwData` of the app-folder (identity stack) groups, app to DLL.
pub const WBS1: usize = 0x5742_5331;
/// Optional miniature app icon atlas for a WBS1 group. Older helpers ignore this kind.
pub const WBS2: usize = 0x5742_5332;
/// `COPYDATASTRUCT::dwData` of a finished icon drag on one taskbar, DLL to app.
pub const WBD1: usize = 0x5742_4431;
const MAX_APP_ID: usize = 256;

/// `MSG_STACK_HOVER` lParam: `slot << 1 | entered | clicked << 8`.
pub const fn stack_hover(slot: u32, entered: bool, clicked: bool) -> isize {
    ((slot << 1) | entered as u32 | if clicked { 0x100 } else { 0 }) as isize
}

/// Slot (0..=3), entered and clicked from a `MSG_STACK_HOVER` lParam.
pub fn read_stack_hover(l: isize) -> Option<(u32, bool, bool)> {
    let l = l as u32;
    let slot = (l >> 1) & 0x7F;
    (slot < 4 && l >> 9 == 0).then_some((slot, l & 1 != 0, l & 0x100 != 0))
}

/// One app folder in a `WBS1` snapshot. An empty `ids` list is an unused slot.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StackGroup {
    /// Folder color as ARGB.
    pub color: u32,
    /// Up to four upper-case initials shown on the folder tile (+ for more than four apps).
    pub glyphs: [u16; 4],
    pub open_on_click: bool,
    /// UTF-16 taskbar AppIds, 0 or 2..=12, each 1..=256 units, unique across all groups.
    pub ids: Vec<Vec<u16>>,
}

/// A 32-DIP folder tile at 3x resolution, with up to four premultiplied BGRA mini icons.
pub const STACK_ICON_SIDE: usize = 96;
pub const STACK_ICON_BYTES: usize = STACK_ICON_SIDE * STACK_ICON_SIDE * 4;
pub const MAX_STACK_ICON_PAYLOAD: usize = 8 + 4 * (8 + 1 + 4 + STACK_ICON_BYTES);

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StackIconGroup {
    /// Hash of the ordered WBS1 AppIds. The helper rejects images for a different group.
    pub members: u64,
    /// Which of the first four apps have an icon in `pixels`.
    pub mask: u8,
    /// One transparent 96x96 premultiplied BGRA image; empty if no icon resolved.
    pub pixels: Vec<u8>,
}

/// Stable across setting changes that only recolor the folder. Not a security hash: it merely
/// prevents an asynchronous icon render for an older group being displayed on a newer one.
pub fn stack_icon_members(group: &StackGroup) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    let mut feed = |byte: u8| {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    };
    for id in &group.ids {
        for byte in (id.len() as u16).to_le_bytes() {
            feed(byte);
        }
        for unit in id {
            let unit = if (0x41..=0x5A).contains(unit) {
                *unit + 32
            } else {
                *unit
            };
            for byte in unit.to_le_bytes() {
                feed(byte);
            }
        }
    }
    hash
}

/// WBS2 version 1: four slots, each with a member fingerprint, four-bit icon mask and a
/// length-prefixed 96x96 image. Empty slots carry no image. At most 145 KiB total.
pub fn encode_stack_icons(groups: &[StackIconGroup; 4]) -> Option<Vec<u8>> {
    let mut bytes = Vec::with_capacity(8 + 4 * 13);
    bytes.extend_from_slice(&1u32.to_le_bytes());
    bytes.extend_from_slice(&4u32.to_le_bytes());
    for group in groups {
        if group.mask & !0x0F != 0
            || (group.mask == 0 && !group.pixels.is_empty())
            || (group.mask != 0 && group.pixels.len() != STACK_ICON_BYTES)
        {
            return None;
        }
        bytes.extend_from_slice(&group.members.to_le_bytes());
        bytes.push(group.mask);
        bytes.extend_from_slice(&(group.pixels.len() as u32).to_le_bytes());
        bytes.extend_from_slice(&group.pixels);
    }
    Some(bytes)
}

/// Strictly bounds the untrusted Explorer-side WBS2 allocation and image dimensions.
pub fn decode_stack_icons(bytes: &[u8]) -> Option<[StackIconGroup; 4]> {
    if bytes.len() > MAX_STACK_ICON_PAYLOAD || u32_at(bytes, 0)? != 1 || u32_at(bytes, 4)? != 4 {
        return None;
    }
    let mut groups: [StackIconGroup; 4] = Default::default();
    let mut at = 8;
    for group in &mut groups {
        let members = u64_at(bytes, at)?;
        let mask = *bytes.get(at + 8)?;
        let length = usize::try_from(u32_at(bytes, at + 9)?).ok()?;
        if mask & !0x0F != 0
            || (mask == 0 && length != 0)
            || (mask != 0 && length != STACK_ICON_BYTES)
        {
            return None;
        }
        at += 13;
        let pixels = bytes.get(at..at + length)?.to_vec();
        *group = StackIconGroup {
            members,
            mask,
            pixels,
        };
        at += length;
    }
    (at == bytes.len()).then_some(groups)
}

/// IdentityStackProtocol.Send: u32 version 3, u32 count 4, then per slot u16 members, i32 color,
/// 4 x u16 glyphs, u8 open-on-click, members x (u16 length, UTF-16 id). At most 16 KiB.
pub fn encode_stacks(groups: &[StackGroup; 4]) -> Option<Vec<u8>> {
    let mut bytes = Vec::with_capacity(512);
    bytes.extend_from_slice(&3u32.to_le_bytes());
    bytes.extend_from_slice(&4u32.to_le_bytes());
    for group in groups {
        bytes.extend_from_slice(&(group.ids.len() as u16).to_le_bytes());
        bytes.extend_from_slice(&group.color.to_le_bytes());
        for glyph in group.glyphs {
            bytes.extend_from_slice(&glyph.to_le_bytes());
        }
        bytes.push(group.open_on_click as u8);
        for id in &group.ids {
            bytes.extend_from_slice(&(id.len() as u16).to_le_bytes());
            for unit in id {
                bytes.extend_from_slice(&unit.to_le_bytes());
            }
        }
    }
    decode_stacks(&bytes).is_some().then_some(bytes)
}

/// Decodes and validates a `WBS1` snapshot from an untrusted sender (the C++ WBS1 handler).
pub fn decode_stacks(bytes: &[u8]) -> Option<[StackGroup; 4]> {
    if bytes.len() > 16384 || u32_at(bytes, 0)? != 3 || u32_at(bytes, 4)? != 4 {
        return None;
    }
    let mut groups: [StackGroup; 4] = Default::default();
    let mut at = 8;
    for slot in 0..4 {
        let members = usize::from(u16_at(bytes, at)?);
        if members == 1 || members > 12 {
            return None;
        }
        let mut group = StackGroup {
            color: u32_at(bytes, at + 2)?,
            ..Default::default()
        };
        for (i, glyph) in group.glyphs.iter_mut().enumerate() {
            *glyph = u16_at(bytes, at + 6 + i * 2)?;
        }
        group.open_on_click = match *bytes.get(at + 14)? {
            0 => false,
            1 => true,
            _ => return None,
        };
        at += 15;
        for _ in 0..members {
            let (id, next) = read_id(bytes, at, false)?;
            let duplicate = groups[..slot]
                .iter()
                .chain(core::iter::once(&group))
                .flat_map(|g| g.ids.iter())
                .any(|known| same_id(known, &id));
            if duplicate {
                return None;
            }
            group.ids.push(id);
            at = next;
        }
        groups[slot] = group;
    }
    (at == bytes.len()).then_some(groups)
}

/// Case-insensitive AppId comparison (ASCII; AppIds and paths are compared like `_wcsicmp`).
pub fn same_id(a: &[u16], b: &[u16]) -> bool {
    a.len() == b.len()
        && a.iter().zip(b).all(|(x, y)| {
            let lower = |u: u16| {
                if (0x41..=0x5A).contains(&u) {
                    u + 32
                } else {
                    u
                }
            };
            lower(*x) == lower(*y)
        })
}

fn read_id(bytes: &[u8], at: usize, allow_empty: bool) -> Option<(Vec<u16>, usize)> {
    let length = usize::from(u16_at(bytes, at)?);
    if length > MAX_APP_ID || (!allow_empty && length == 0) {
        return None;
    }
    let units: Vec<u16> = bytes
        .get(at + 2..at + 2 + length * 2)?
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| u16::from_le_bytes(*pair))
        .collect();
    (!units.contains(&0)).then_some((units, at + 2 + length * 2))
}

/// An icon dragged onto another icon of the same taskbar.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Drop {
    pub taskbar: u64,
    /// Where the drag started (version 3 only).
    pub start: Option<(i32, i32)>,
    pub point: (i32, i32),
    /// Dragged AppId, 1..=256 units.
    pub source: Vec<u16>,
    /// AppId under the pointer, empty when the DLL could not tell.
    pub target: Vec<u16>,
}

/// `WBD1` version 3: u32 3, u64 taskbar, i32 x2 start, i32 x2 point, u16 + source, u16 + target.
pub fn encode_drop(drop: &Drop) -> Option<Vec<u8>> {
    let (sx, sy) = drop.start?;
    let mut bytes = Vec::with_capacity(36 + (drop.source.len() + drop.target.len()) * 2);
    bytes.extend_from_slice(&3u32.to_le_bytes());
    bytes.extend_from_slice(&drop.taskbar.to_le_bytes());
    for v in [sx, sy, drop.point.0, drop.point.1] {
        bytes.extend_from_slice(&v.to_le_bytes());
    }
    for id in [&drop.source, &drop.target] {
        bytes.extend_from_slice(&(id.len() as u16).to_le_bytes());
        for unit in id {
            bytes.extend_from_slice(&unit.to_le_bytes());
        }
    }
    decode_drop(&bytes).filter(|d| d == drop).map(|_| bytes)
}

/// IdentityStackProtocol.TryReadDrop: versions 2 (no start point) and 3, 24..=2048 bytes.
pub fn decode_drop(bytes: &[u8]) -> Option<Drop> {
    let version = u32_at(bytes, 0)?;
    if !(24..=2048).contains(&bytes.len()) || !matches!(version, 2 | 3) {
        return None;
    }
    let taskbar = u64_at(bytes, 4)?;
    let point = |at| Some((u32_at(bytes, at)? as i32, u32_at(bytes, at + 4)? as i32));
    let (start, at) = if version == 3 {
        (Some(point(12)?), 20)
    } else {
        (None, 12)
    };
    let drop_point = point(at)?;
    let (source, at) = read_id(bytes, at + 8, false)?;
    let (target, at) = read_id(bytes, at, true)?;
    (taskbar != 0 && at == bytes.len()).then_some(Drop {
        taskbar,
        start,
        point: drop_point,
        source,
        target,
    })
}

/// A wheel notch over a taskbar app icon: cycle that app's windows by `step` (1 or -1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wheel {
    pub taskbar: u64,
    pub step: i32,
    /// UTF-16 taskbar AppId, 1..=256 units, no NUL.
    pub app_id: Vec<u16>,
}

/// WindowCycle payload: u32 version 1, u64 taskbar, i32 step, u16 length, UTF-16 AppId.
pub fn encode_wheel(wheel: &Wheel) -> Option<Vec<u8>> {
    let length = wheel.app_id.len();
    if wheel.taskbar == 0
        || !matches!(wheel.step, 1 | -1)
        || !(1..=MAX_APP_ID).contains(&length)
        || wheel.app_id.contains(&0)
    {
        return None;
    }
    let mut bytes = Vec::with_capacity(18 + length * 2);
    bytes.extend_from_slice(&1u32.to_le_bytes());
    bytes.extend_from_slice(&wheel.taskbar.to_le_bytes());
    bytes.extend_from_slice(&wheel.step.to_le_bytes());
    bytes.extend_from_slice(&(length as u16).to_le_bytes());
    for unit in &wheel.app_id {
        bytes.extend_from_slice(&unit.to_le_bytes());
    }
    Some(bytes)
}

/// Decodes a wheel event from an untrusted sender (WindowCycle.TryReadPayload).
pub fn decode_wheel(bytes: &[u8]) -> Option<Wheel> {
    let length = usize::from(u16::from_le_bytes(bytes.get(16..18)?.try_into().ok()?));
    if u32_at(bytes, 0)? != 1
        || !(1..=MAX_APP_ID).contains(&length)
        || bytes.len() != 18 + length * 2
    {
        return None;
    }
    let wheel = Wheel {
        taskbar: u64_at(bytes, 4)?,
        step: u32_at(bytes, 12)? as i32,
        app_id: bytes
            .get(18..)?
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| u16::from_le_bytes(*pair))
            .collect(),
    };
    encode_wheel(&wheel).is_some().then_some(wheel)
}

pub const TRAY_CLOCK: u32 = 1;
pub const TRAY_QUICK_SETTINGS: u32 = 2;
pub const TRAY_ICONS: u32 = 4;
pub const TRAY_LANGUAGE: u32 = 8;
pub const TRAY_ALL: u32 = 16;

pub const FLAG_BACKGROUND: u32 = 1;
pub const FLAG_PINNED: u32 = 2;
pub const FLAG_REVEAL_STACKS: u32 = 4;
pub const FLAG_POINTER: u32 = 8;
pub const FLAG_COLLAPSE_STACKS: u32 = 16;

pub const MAX_ENTRIES: usize = 8;
pub const MAX_KEEP_PINNED: u32 = 10;
const VERSION: u32 = 2;
const ENTRY: usize = 40;

/// One taskbar's look in a WBM6 snapshot.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MonitorEntry {
    pub taskbar: u64,
    pub stack_ranges: u64,
    pub tray_mask: u32,
    pub flags: u32,
    pub keep_pinned: u32,
    pub accent_state: u32,
    pub accent_color: u32,
    pub identity_mask: u32,
}

impl MonitorEntry {
    fn valid(&self) -> bool {
        self.taskbar != 0
            && self.tray_mask <= 31
            && self.flags <= 31
            && self.keep_pinned <= MAX_KEEP_PINNED
            && self.accent_state <= 4
            && self.identity_mask <= 15
    }
}

/// Encodes a snapshot. `None` for too many or invalid entries (same rules as MonitorTapProtocol.Send).
pub fn encode(entries: &[MonitorEntry]) -> Option<Vec<u8>> {
    if entries.len() > MAX_ENTRIES || !entries.iter().all(MonitorEntry::valid) {
        return None;
    }
    let mut bytes = Vec::with_capacity(8 + ENTRY * entries.len());
    bytes.extend_from_slice(&VERSION.to_le_bytes());
    bytes.extend_from_slice(&(entries.len() as u32).to_le_bytes());
    for e in entries {
        bytes.extend_from_slice(&e.taskbar.to_le_bytes());
        bytes.extend_from_slice(&e.stack_ranges.to_le_bytes());
        for v in [
            e.tray_mask,
            e.flags,
            e.keep_pinned,
            e.accent_state,
            e.accent_color,
            e.identity_mask,
        ] {
            bytes.extend_from_slice(&v.to_le_bytes());
        }
    }
    Some(bytes)
}

/// Decodes and validates a snapshot from an untrusted sender. Duplicate taskbars are rejected.
/// The caller still checks that each HWND is a live taskbar window.
pub fn decode(bytes: &[u8]) -> Option<Vec<MonitorEntry>> {
    let version = u32_at(bytes, 0)?;
    let count = u32_at(bytes, 4)? as usize;
    if version != VERSION || count > MAX_ENTRIES || bytes.len() != 8 + count * ENTRY {
        return None;
    }
    let mut entries = Vec::with_capacity(count);
    for i in 0..count {
        let at = 8 + i * ENTRY;
        let entry = MonitorEntry {
            taskbar: u64_at(bytes, at)?,
            stack_ranges: u64_at(bytes, at + 8)?,
            tray_mask: u32_at(bytes, at + 16)?,
            flags: u32_at(bytes, at + 20)?,
            keep_pinned: u32_at(bytes, at + 24)?,
            accent_state: u32_at(bytes, at + 28)?,
            accent_color: u32_at(bytes, at + 32)?,
            identity_mask: u32_at(bytes, at + 36)?,
        };
        if !entry.valid()
            || entries
                .iter()
                .any(|e: &MonitorEntry| e.taskbar == entry.taskbar)
        {
            return None;
        }
        entries.push(entry);
    }
    Some(entries)
}

fn u16_at(bytes: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(bytes.get(at..at + 2)?.try_into().ok()?))
}

fn u32_at(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?))
}

fn u64_at(bytes: &[u8], at: usize) -> Option<u64> {
    Some(u64::from_le_bytes(bytes.get(at..at + 8)?.try_into().ok()?))
}

/// ARGB (settings.json `Color`) to the ABGR layout `SetWindowCompositionAttribute` and the DLL expect.
pub const fn to_abgr(argb: u32) -> u32 {
    (argb & 0xFF00_FF00) | ((argb & 0xFF) << 16) | ((argb >> 16) & 0xFF)
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;

    fn entry(taskbar: u64) -> MonitorEntry {
        MonitorEntry {
            taskbar,
            stack_ranges: 0x3FF,
            tray_mask: 5,
            flags: 3,
            keep_pinned: 2,
            accent_state: 4,
            accent_color: 0xA05A402A,
            identity_mask: 0,
        }
    }

    #[test]
    fn round_trip_matches_csharp_layout() {
        let bytes = encode(&[entry(0x1234)]).unwrap();
        assert_eq!(bytes.len(), 48);
        assert_eq!(&bytes[0..8], &[2, 0, 0, 0, 1, 0, 0, 0]);
        assert_eq!(&bytes[8..16], &0x1234u64.to_le_bytes());
        assert_eq!(&bytes[40..44], &0xA05A402Au32.to_le_bytes());
        assert_eq!(decode(&bytes).unwrap(), [entry(0x1234)]);
        assert_eq!(decode(&encode(&[]).unwrap()).unwrap(), []);
    }

    #[test]
    fn rejects_malformed_payloads() {
        let good = encode(&[entry(1), entry(2)]).unwrap();
        assert!(decode(&good[..good.len() - 1]).is_none());
        assert!(decode(&[]).is_none());
        let mut wrong_version = good.clone();
        wrong_version[0] = 3;
        assert!(decode(&wrong_version).is_none());
        let mut bad_flags = good.clone();
        bad_flags[8 + 20] = 32;
        assert!(decode(&bad_flags).is_none());
        let mut lying_count = good.clone();
        lying_count[4] = 9;
        assert!(decode(&lying_count).is_none());
        assert!(
            encode(&[entry(1), entry(1)])
                .map(|b| decode(&b))
                .unwrap()
                .is_none()
        );
        assert!(
            encode(&[MonitorEntry {
                accent_state: 5,
                ..entry(1)
            }])
            .is_none()
        );
        assert!(encode(&[entry(1); 9]).is_none());
    }

    #[test]
    fn wheel_payload_matches_the_cpp_layout() {
        let wheel = Wheel {
            taskbar: 0x10_0042,
            step: -1,
            app_id: "Chrome".encode_utf16().collect(),
        };
        let bytes = encode_wheel(&wheel).unwrap();
        assert_eq!(bytes.len(), 18 + 12);
        assert_eq!(&bytes[12..16], &(-1i32).to_le_bytes());
        assert_eq!(&bytes[16..18], &[6, 0]);
        assert_eq!(decode_wheel(&bytes).unwrap(), wheel);

        let mut zero_step = bytes.clone();
        zero_step[12..16].copy_from_slice(&0i32.to_le_bytes());
        assert!(decode_wheel(&zero_step).is_none());
        assert!(decode_wheel(&bytes[..bytes.len() - 2]).is_none());
        let mut nul = bytes.clone();
        nul[18] = 0;
        assert!(decode_wheel(&nul).is_none());
        assert!(decode_wheel(&[1, 0, 0]).is_none());
    }

    fn utf16(text: &str) -> Vec<u16> {
        text.encode_utf16().collect()
    }

    #[test]
    fn stack_payload_matches_the_csharp_layout() {
        let mut groups: [StackGroup; 4] = Default::default();
        groups[1] = StackGroup {
            color: 0xFF336699,
            glyphs: [0x43, 0x46, 0x20, 0x20],
            open_on_click: true,
            ids: vec![utf16("Chrome"), utf16("Firefox")],
        };
        let bytes = encode_stacks(&groups).unwrap();
        assert_eq!(&bytes[0..8], &[3, 0, 0, 0, 4, 0, 0, 0]);
        assert_eq!(bytes.len(), 8 + 4 * 15 + 2 + 12 + 2 + 14);
        assert_eq!(&bytes[23..25], &[2, 0]); // slot 1 member count
        assert_eq!(decode_stacks(&bytes).unwrap(), groups);

        let mut duplicate = groups.clone();
        duplicate[2].ids = vec![utf16("CHROME"), utf16("Edge")];
        assert!(encode_stacks(&duplicate).is_none());
        let mut single = groups.clone();
        single[0].ids = vec![utf16("Solo")];
        assert!(encode_stacks(&single).is_none());
        assert!(decode_stacks(&bytes[..bytes.len() - 1]).is_none());
    }

    #[test]
    fn icon_atlas_is_bounded_and_tied_to_ordered_members() {
        let group = StackGroup {
            ids: vec![utf16("Chrome"), utf16("Firefox")],
            ..Default::default()
        };
        let mut reordered = group.clone();
        reordered.ids.reverse();
        assert_eq!(
            stack_icon_members(&group),
            stack_icon_members(&StackGroup {
                ids: vec![utf16("CHROME"), utf16("Firefox")],
                ..Default::default()
            })
        );
        assert_ne!(stack_icon_members(&group), stack_icon_members(&reordered));

        let mut icons: [StackIconGroup; 4] = Default::default();
        icons[0] = StackIconGroup {
            members: stack_icon_members(&group),
            mask: 0b0011,
            pixels: vec![42; STACK_ICON_BYTES],
        };
        let encoded = encode_stack_icons(&icons).unwrap();
        assert_eq!(decode_stack_icons(&encoded).unwrap(), icons);
        assert!(decode_stack_icons(&encoded[..encoded.len() - 1]).is_none());
        let mut oversized = encoded.clone();
        oversized.extend_from_slice(&[0]);
        assert!(decode_stack_icons(&oversized).is_none());
        let mut bad_mask = encoded.clone();
        bad_mask[16] = 0x10;
        assert!(decode_stack_icons(&bad_mask).is_none());
        let mut bad_length = encoded.clone();
        bad_length[17..21].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(decode_stack_icons(&bad_length).is_none());
        icons[0].pixels.pop();
        assert!(encode_stack_icons(&icons).is_none());
    }

    #[test]
    fn drop_payload_round_trips_and_reads_version_2() {
        let drop = Drop {
            taskbar: 0x42,
            start: Some((10, 20)),
            point: (-5, 1040),
            source: utf16("App.A"),
            target: Vec::new(),
        };
        let bytes = encode_drop(&drop).unwrap();
        assert_eq!(decode_drop(&bytes).unwrap(), drop);
        let mut v2 = Vec::new();
        v2.extend_from_slice(&2u32.to_le_bytes());
        v2.extend_from_slice(&0x42u64.to_le_bytes());
        v2.extend_from_slice(&(-5i32).to_le_bytes());
        v2.extend_from_slice(&1040i32.to_le_bytes());
        v2.extend_from_slice(&bytes[28..]);
        assert_eq!(
            decode_drop(&v2).unwrap(),
            Drop {
                start: None,
                ..drop.clone()
            }
        );
        assert!(decode_drop(&bytes[..bytes.len() - 1]).is_none());
    }

    #[test]
    fn stack_hover_bits() {
        assert_eq!(
            read_stack_hover(stack_hover(3, true, true)),
            Some((3, true, true))
        );
        assert_eq!(
            read_stack_hover(stack_hover(0, false, false)),
            Some((0, false, false))
        );
        assert_eq!(read_stack_hover(9 << 1), None);
    }

    #[test]
    fn abgr_swaps_red_and_blue() {
        assert_eq!(to_abgr(0x80112233), 0x80332211);
    }
}
