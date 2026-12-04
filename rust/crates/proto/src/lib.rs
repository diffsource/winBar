//! Wire protocol between TaskbarTweaker.exe and TaskbarTap.dll (and the older C++ TaskbarTap.dll).
//! Message numbers and the WBM6 layout must stay identical to tap/TaskbarTap.cpp and MonitorTapProtocol.cs.
#![no_std]
extern crate alloc;
use alloc::vec::Vec;

/// Helper window class of the Rust DLL. Bump the suffix when the protocol changes:
/// Explorer keeps an older DLL loaded until it restarts.
pub const TAP_CLASS: &str = "TaskbarTweakerTapR1";
/// Helper window classes of the C++ DLL, newest first.
pub const LEGACY_TAP_CLASSES: [&str; 2] = ["TaskbarTweakerTap16", "TaskbarTweakerTap15"];
/// {3F0F7A5E-8E3B-4C1D-9B2A-6D1E5C7A9B42}, the CLSID both DLLs register.
pub const TAP_CLSID: u128 = 0x3F0F7A5E_8E3B_4C1D_9B2A_6D1E5C7A9B42;

const WM_APP: u32 = 0x8000;
/// wParam 1 hides the XAML background, 0 restores it.
pub const MSG_BACKGROUND: u32 = WM_APP;
/// wParam is a mask of tray parts to hide, see `TRAY_*`.
pub const MSG_TRAY: u32 = WM_APP + 1;
/// wParam bit 0 hides pinned-only buttons, bits 1.. are the number of pinned buttons to keep (max 10).
pub const MSG_PINNED: u32 = WM_APP + 2;
/// wParam stack spans, lParam flags. Core only sends zeros to clear state left by an earlier app.
pub const MSG_STACKS: u32 = WM_APP + 3;
/// wParam is the hover receiver HWND. Core sends 0 to clear it.
pub const MSG_HOVER_RECEIVER: u32 = WM_APP + 4;
/// wParam accent state (0..=4), lParam ABGR tint.
pub const MSG_ACCENT: u32 = WM_APP + 6;
/// wParam icon hover motion: 0 off, 1 magnify, 2 lift, 3 quick pop.
pub const MSG_HOVER_MOTION: u32 = WM_APP + 7;
/// wParam taskbar HWND, lParam `duration_ms << 8 | mode` (1 rise, 2 fade, 3 glide and fade; 80..=450 ms).
pub const MSG_ENTRANCE: u32 = WM_APP + 8;
/// wParam 1 sends `WBC1` wheel events to the hover receiver, 0 stops them.
pub const MSG_WHEEL: u32 = WM_APP + 9;
/// `COPYDATASTRUCT::dwData` of a per-monitor snapshot.
pub const WBM6: usize = 0x5742_4D36;
/// `COPYDATASTRUCT::dwData` of a wheel notch over an app icon, DLL to app.
pub const WBC1: usize = 0x5742_4331;
const MAX_APP_ID: usize = 256;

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

    #[test]
    fn abgr_swaps_red_and_blue() {
        assert_eq!(to_abgr(0x80112233), 0x80332211);
    }
}
