//! Tint sources: Windows accent, foreground app icon, wallpaper and Clarity's luminance check.
//! Each caches its result and is invalidated by the window messages that can change it,
//! instead of being re-read on a timer.

use crate::bindings::*;
use crate::win::{self, Rect, Screen};
use std::collections::HashMap;
use windows_core::{Interface, PCWSTR, PWSTR};

#[derive(Default)]
pub struct Colors {
    system: Option<Option<u32>>,
    last_process: u32,
    last_path: Option<String>,
    /// Sampled icon colors by lower-case EXE path, so a reused PID never inherits another program's tint.
    icons: HashMap<String, Option<u32>>,
    /// Wallpaper tints by display name.
    wallpapers: HashMap<String, Option<u32>>,
    /// Clarity: per display, whether the area above the taskbar is bright.
    bright: HashMap<String, bool>,
    /// Displays already sampled in the current Clarity round.
    sampled: Vec<String>,
}

impl Colors {
    /// Windows accent or light/dark mode changed.
    pub fn invalidate_system(&mut self) {
        self.system = None;
    }

    pub fn invalidate_wallpaper(&mut self) {
        self.wallpapers.clear();
    }

    /// Taskbar.SystemTint: the Windows accent blended toward the light or dark base, keeping the user's alpha.
    pub fn system_tint(&mut self, manual: u32) -> u32 {
        let rgb = *self.system.get_or_insert_with(|| {
            let mut accent = 0u32;
            let mut opaque = windows_core::BOOL(0);
            if unsafe { DwmGetColorizationColor(&mut accent, &mut opaque) }.is_err() {
                return None;
            }
            let base: u32 = if win::system_uses_light_theme() {
                0xF2F4F7
            } else {
                0x1A2232
            };
            let blend = |shift: u32| {
                (((accent >> shift) & 0xFF) * 35 + ((base >> shift) & 0xFF) * 65) / 100
            };
            Some((blend(16) << 16) | (blend(8) << 8) | blend(0))
        });
        rgb.map_or(manual, |rgb| (manual & 0xFF00_0000) | rgb)
    }

    /// AppAccent.ForegroundColor: an RGB tint for the foreground app, from settings or its icon.
    pub fn app_tint(
        &mut self,
        window: HWND,
        sample_icon: bool,
        remembered: impl Fn(&str) -> Option<u32>,
    ) -> Option<u32> {
        if window.is_null() {
            return None;
        }
        let pid = win::window_process(window);
        if pid != self.last_process {
            self.last_process = pid;
            self.last_path = if pid == 0 || pid == std::process::id() {
                None
            } else {
                win::process_path(pid)
            };
        }
        let path = self.last_path.clone()?;
        if let Some(rgb) = remembered(&path) {
            return Some(rgb & 0xFF_FFFF);
        }
        if !sample_icon {
            return None;
        }
        let key = path.to_lowercase();
        if let Some(&color) = self.icons.get(&key) {
            return color;
        }
        if self.icons.len() > 48 {
            self.icons.clear();
        }
        let color = sample_icon_file(&path);
        self.icons.insert(key, color);
        color
    }

    /// WallpaperAccent.TintFor: the screen's wallpaper tint with the user's alpha, else `manual`.
    pub fn wallpaper_tint(&mut self, screen: &Screen, manual: u32) -> u32 {
        let tint = *self
            .wallpapers
            .entry(screen.device.clone())
            .or_insert_with(|| wallpaper_for(screen.bounds));
        tint.map_or(manual, |rgb| (manual & 0xFF00_0000) | rgb)
    }

    /// Starts a Clarity round: each display is sampled again once, on the caller's 2 s timer.
    pub fn new_clarity_round(&mut self) {
        self.sampled.clear();
    }

    /// ContrastClear.TintFor, with hysteresis.
    pub fn clarity_tint(&mut self, screen: &Screen) -> u32 {
        let was_bright = self.bright.get(&screen.device).copied().unwrap_or(false);
        let bright = if !self.sampled.contains(&screen.device) {
            self.sampled.push(screen.device.clone());
            let bright = luminance(screen.bounds)
                .map_or(was_bright, |l| l >= if was_bright { 145 } else { 170 });
            self.bright.insert(screen.device.clone(), bright);
            bright
        } else {
            was_bright
        };
        (if bright { 0xB800_0000 } else { 0x2400_0000 }) | 0x001C_3047
    }
}

/// Weighted average of a 32x32 icon, favoring saturated opaque pixels, blended toward slate.
fn sample_icon_file(path: &str) -> Option<u32> {
    let mut buffer = win::wide(path);
    buffer.resize(buffer.len().max(260), 0); // ExtractAssociatedIconW may write a path back
    let mut index = 0u16;
    let icon = unsafe {
        ExtractAssociatedIconW(
            core::ptr::null_mut(),
            PWSTR(buffer.as_mut_ptr()),
            &mut index,
        )
    };
    if icon.is_null() {
        return None;
    }
    let pixels = icon_pixels(icon);
    let _ = unsafe { DestroyIcon(icon) };
    let (pixels, width, height) = pixels?;
    let (mut red, mut green, mut blue, mut weights) = (0u64, 0u64, 0u64, 0u64);
    for y in (0..height).step_by((height / 16).max(1)) {
        for x in (0..width).step_by((width / 16).max(1)) {
            let [b, g, r, a] = pixels[y * width + x].to_le_bytes().map(u64::from);
            if a < 90 {
                continue;
            }
            let saturation = r.max(g).max(b) - r.min(g).min(b);
            let weight = a * saturation.max(15);
            red += r * weight;
            green += g * weight;
            blue += b * weight;
            weights += weight;
        }
    }
    if weights == 0 {
        return None;
    }
    let blend = |channel: u64, base: u64| ((channel * 38 + base * 62) / 100) as u32;
    Some(
        (blend(red / weights, 28) << 16)
            | (blend(green / weights, 39) << 8)
            | blend(blue / weights, 57),
    )
}

/// Top-down BGRA pixels of an icon's color bitmap.
fn icon_pixels(icon: HICON) -> Option<(Vec<u32>, usize, usize)> {
    unsafe {
        let mut info = ICONINFO::default();
        if !GetIconInfo(icon, &mut info).as_bool() {
            return None;
        }
        let mut result = None;
        let mut bitmap = BITMAP::default();
        if !info.hbmColor.is_null()
            && GetObjectW(
                info.hbmColor as HANDLE,
                size_of::<BITMAP>() as i32,
                &mut bitmap as *mut _ as LPVOID,
            ) != 0
            && bitmap.bmWidth > 0
            && bitmap.bmHeight > 0
            && bitmap.bmWidth <= 256
            && bitmap.bmHeight <= 256
        {
            let (width, height) = (bitmap.bmWidth as usize, bitmap.bmHeight as usize);
            let mut header = BITMAPINFO::default();
            header.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
            header.bmiHeader.biWidth = width as i32;
            header.bmiHeader.biHeight = -(height as i32); // top-down
            header.bmiHeader.biPlanes = 1;
            header.bmiHeader.biBitCount = 32;
            let mut pixels = vec![0u32; width * height];
            let dc = CreateCompatibleDC(core::ptr::null_mut());
            if GetDIBits(
                dc,
                info.hbmColor,
                0,
                height as u32,
                pixels.as_mut_ptr() as LPVOID,
                &mut header,
                0,
            ) == height as i32
            {
                // Icons without alpha (old 24-bit ones) report 0: treat them as opaque.
                if pixels.iter().all(|p| p >> 24 == 0) {
                    pixels.iter_mut().for_each(|p| *p |= 0xFF00_0000);
                }
                result = Some((pixels, width, height));
            }
            let _ = DeleteDC(dc);
        }
        if !info.hbmColor.is_null() {
            let _ = DeleteObject(info.hbmColor as HGDIOBJ);
        }
        if !info.hbmMask.is_null() {
            let _ = DeleteObject(info.hbmMask as HGDIOBJ);
        }
        result
    }
}

/// The wallpaper of the display with these physical bounds (this process is per-monitor DPI aware).
fn wallpaper_for(bounds: Rect) -> Option<u32> {
    unsafe {
        let wallpaper: IDesktopWallpaper = create(&DesktopWallpaper)?;
        let mut count = 0;
        wallpaper.GetMonitorDevicePathCount(&mut count).ok().ok()?;
        for index in 0..count.min(16) {
            let mut id = PWSTR::null();
            if wallpaper.GetMonitorDevicePathAt(index, &mut id).is_err() || id.is_null() {
                continue;
            }
            let mut rect = RECT::default();
            let matches = wallpaper.GetMonitorRECT(PCWSTR(id.0), &mut rect).is_ok()
                && (Rect::from(rect) == bounds || count == 1);
            let mut path = PWSTR::null();
            let found = matches
                && wallpaper.GetWallpaper(PCWSTR(id.0), &mut path).is_ok()
                && !path.is_null();
            CoTaskMemFree(id.0 as LPVOID);
            if found {
                let file = path.to_string().ok();
                CoTaskMemFree(path.0 as LPVOID);
                return sample_image(&file?);
            }
            if matches {
                return None;
            }
        }
        None
    }
}

pub(crate) fn create<T: Interface>(class: &windows_core::GUID) -> Option<T> {
    let mut object = core::ptr::null_mut();
    unsafe {
        CoCreateInstance(class, core::ptr::null_mut(), 1, &T::IID, &mut object)
            .ok()
            .ok()?; // CLSCTX_INPROC_SERVER
        Some(T::from_raw(object))
    }
}

/// Average of the image reduced to 12x12, pulled toward a calm slate tint for legibility.
fn sample_image(path: &str) -> Option<u32> {
    if path.trim().is_empty() || !std::path::Path::new(path).is_file() {
        return None;
    }
    let file = win::wide(path);
    unsafe {
        let factory: IWICImagingFactory = create(&CLSID_WICImagingFactory)?;
        let decoder = factory
            .CreateDecoderFromFilename(PCWSTR(file.as_ptr()), None, 0x8000_0000, 0)
            .ok()?; // GENERIC_READ, on demand
        let frame = decoder.GetFrame(0).ok()?;
        let scaler = factory.CreateBitmapScaler().ok()?;
        scaler
            .Initialize(&frame.cast::<IWICBitmapSource>().ok()?, 12, 12, 3)
            .ok()
            .ok()?; // Fant: averages source pixels
        let converter = factory.CreateFormatConverter().ok()?;
        converter
            .Initialize(
                &scaler.cast::<IWICBitmapSource>().ok()?,
                &GUID_WICPixelFormat32bppBGRA,
                0,
                None::<&IWICPalette>,
                0.0,
                0,
            )
            .ok()
            .ok()?;
        let mut pixels = [0u8; 12 * 12 * 4];
        converter
            .CopyPixels(None, 48, pixels.len() as u32, pixels.as_mut_ptr())
            .ok()
            .ok()?;
        let (mut red, mut green, mut blue) = (0u32, 0u32, 0u32);
        for [b, g, r, _] in pixels.as_chunks::<4>().0 {
            blue += u32::from(*b);
            green += u32::from(*g);
            red += u32::from(*r);
        }
        let blend = |channel: u32, slate: u32| (channel / 144 * 55 + slate * 45) / 100;
        Some((blend(red, 48) << 16) | (blend(green, 65) << 8) | blend(blue, 86))
    }
}

/// Mean luminance of five pixels just above the taskbar area. The taskbar itself is never
/// sampled, so its own tint cannot feed back into the decision.
fn luminance(bounds: Rect) -> Option<u32> {
    if bounds.width() < 30 || bounds.height() < 120 {
        return None;
    }
    unsafe {
        let dc = GetDC(core::ptr::null_mut());
        if dc.is_null() {
            return None;
        }
        let y = bounds.bottom - (bounds.height() / 5).min(120);
        let (mut sum, mut count) = (0u32, 0u32);
        for i in 1..=5 {
            let pixel = GetPixel(dc, bounds.left + bounds.width() * i / 6, y);
            if pixel == u32::MAX {
                continue;
            }
            let (r, g, b) = (pixel & 0xFF, (pixel >> 8) & 0xFF, (pixel >> 16) & 0xFF);
            sum += (r * 299 + g * 587 + b * 114) / 1000;
            count += 1;
        }
        ReleaseDC(core::ptr::null_mut(), dc);
        (count > 0).then(|| sum / count)
    }
}
