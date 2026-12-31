//! Layered popup windows drawn with Direct2D and DirectWrite (the C# build used WinForms + GDI+).
//!
//! A `Surface` is a topmost, never-activated popup. Each `draw` renders into a 32-bit
//! premultiplied DIB through a Direct2D DC render target and hands it to `UpdateLayeredWindow`,
//! so nothing repaints unless the content changed.

use crate::bindings::*;
use crate::win::{self, Rect};
use std::cell::RefCell;
use std::sync::atomic::{AtomicPtr, Ordering};
use windows_core::{Interface, PCWSTR};
use windows_numerics::Vector2;

/// Mouse input of a surface goes to the shell window as `WM_SURFACE_MOUSE`:
/// wParam = surface window, lParam = message << 32 | low 32 bits of its lParam (wheel: delta).
pub const WM_SURFACE_MOUSE: u32 = 0x8000 + 50;
pub static SHELL: AtomicPtr<HWND__> = AtomicPtr::new(core::ptr::null_mut());
const HWND_TOPMOST: HWND = -1isize as HWND;

struct Gfx {
    target: ID2D1DCRenderTarget,
    dwrite: IDWriteFactory,
    d2d: ID2D1Factory,
}

thread_local! {
    static GFX: RefCell<Option<Gfx>> = const { RefCell::new(None) };
}

fn gfx() -> Option<(ID2D1DCRenderTarget, IDWriteFactory, ID2D1Factory)> {
    GFX.with_borrow_mut(|slot| {
        if slot.is_none() {
            *slot = create();
        }
        slot.as_ref()
            .map(|g| (g.target.clone(), g.dwrite.clone(), g.d2d.clone()))
    })
}

fn create() -> Option<Gfx> {
    unsafe {
        let mut raw = core::ptr::null_mut();
        D2D1CreateFactory(0, &ID2D1Factory::IID, core::ptr::null(), &mut raw)
            .ok()
            .ok()?; // SINGLE_THREADED
        let d2d = ID2D1Factory::from_raw(raw);
        let properties = D2D1_RENDER_TARGET_PROPERTIES {
            pixelFormat: D2D1_PIXEL_FORMAT {
                format: 87,   // DXGI_FORMAT_B8G8R8A8_UNORM
                alphaMode: 1, // PREMULTIPLIED
            },
            ..Default::default()
        };
        let target = d2d.CreateDCRenderTarget(&properties).ok()?;
        let mut raw = core::ptr::null_mut();
        DWriteCreateFactory(0, &IDWriteFactory::IID, &mut raw)
            .ok()
            .ok()?; // SHARED
        Some(Gfx {
            target,
            dwrite: IDWriteFactory::from_raw(raw),
            d2d,
        })
    }
}

/// Text placement inside its box.
#[derive(Clone, Copy, PartialEq)]
pub enum Align {
    Left,
    Center,
    Right,
}

/// Drawing calls in logical units (96 dpi); `scale` maps them to pixels.
pub struct Canvas {
    target: ID2D1DCRenderTarget,
    dwrite: IDWriteFactory,
    factory: ID2D1Factory,
    brush: ID2D1SolidColorBrush,
    pub scale: f32,
    /// Icons go onto the bitmap with GDI after Direct2D finishes: (icon, x, y, size) in pixels.
    icons: RefCell<Vec<(HICON, i32, i32, i32)>>,
}

fn color(rgb: u32, alpha: f32) -> D2D1_COLOR_F {
    D2D1_COLOR_F {
        r: ((rgb >> 16) & 0xFF) as f32 / 255.0,
        g: ((rgb >> 8) & 0xFF) as f32 / 255.0,
        b: (rgb & 0xFF) as f32 / 255.0,
        a: alpha,
    }
}

impl Canvas {
    fn rect(&self, x: f32, y: f32, w: f32, h: f32) -> D2D1_RECT_F {
        let s = self.scale;
        D2D1_RECT_F {
            left: x * s,
            top: y * s,
            right: (x + w) * s,
            bottom: (y + h) * s,
        }
    }

    fn paint(&self, rgb: u32) -> &ID2D1SolidColorBrush {
        self.paint_alpha(rgb, 1.0)
    }

    fn paint_alpha(&self, rgb: u32, alpha: f32) -> &ID2D1SolidColorBrush {
        unsafe { self.brush.SetColor(&color(rgb, alpha.clamp(0.0, 1.0))) };
        &self.brush
    }

    pub fn fill_round(&self, (x, y, w, h): (f32, f32, f32, f32), radius: f32, rgb: u32) {
        self.fill_round_alpha((x, y, w, h), radius, rgb, 1.0);
    }

    /// Per-pixel translucency for glass surfaces. Unlike window opacity, text and icons stay crisp.
    pub fn fill_round_alpha(
        &self,
        (x, y, w, h): (f32, f32, f32, f32),
        radius: f32,
        rgb: u32,
        alpha: f32,
    ) {
        let shape = D2D1_ROUNDED_RECT {
            rect: self.rect(x, y, w, h),
            radiusX: radius * self.scale,
            radiusY: radius * self.scale,
        };
        unsafe {
            self.target
                .FillRoundedRectangle(&shape, self.paint_alpha(rgb, alpha))
        };
    }

    /// A filled rounded box with a 1 px border, inset by half a pixel so the border stays sharp.
    pub fn panel(&self, (w, h): (f32, f32), radius: f32, fill: u32, border: u32) {
        let half = 0.5 / self.scale;
        self.fill_round((0.0, 0.0, w, h), radius, fill);
        let shape = D2D1_ROUNDED_RECT {
            rect: self.rect(half, half, w - 2.0 * half, h - 2.0 * half),
            radiusX: radius * self.scale,
            radiusY: radius * self.scale,
        };
        unsafe {
            self.target.DrawRoundedRectangle(
                &shape,
                self.paint(border),
                1.0,
                None::<&ID2D1StrokeStyle>,
            )
        };
    }

    /// A rounded outline of `width` logical pixels.
    pub fn outline_round(
        &self,
        (x, y, w, h): (f32, f32, f32, f32),
        radius: f32,
        width: f32,
        rgb: u32,
    ) {
        self.outline_round_alpha((x, y, w, h), radius, width, rgb, 1.0);
    }

    pub fn outline_round_alpha(
        &self,
        (x, y, w, h): (f32, f32, f32, f32),
        radius: f32,
        width: f32,
        rgb: u32,
        alpha: f32,
    ) {
        let shape = D2D1_ROUNDED_RECT {
            rect: self.rect(x, y, w, h),
            radiusX: radius * self.scale,
            radiusY: radius * self.scale,
        };
        unsafe {
            self.target.DrawRoundedRectangle(
                &shape,
                self.paint_alpha(rgb, alpha),
                width * self.scale,
                None::<&ID2D1StrokeStyle>,
            )
        };
    }

    pub fn fill_rect(&self, (x, y, w, h): (f32, f32, f32, f32), rgb: u32) {
        unsafe {
            self.target
                .FillRectangle(&self.rect(x, y, w, h), self.paint(rgb))
        };
    }

    pub fn ellipse(&self, (cx, cy): (f32, f32), radius: f32, rgb: u32) {
        let s = self.scale;
        let shape = D2D1_ELLIPSE {
            point: Vector2::new(cx * s, cy * s),
            radiusX: radius * s,
            radiusY: radius * s,
        };
        unsafe { self.target.FillEllipse(&shape, self.paint(rgb)) };
    }

    pub fn line(&self, (x0, y0): (f32, f32), (x1, y1): (f32, f32), rgb: u32) {
        let s = self.scale;
        unsafe {
            self.target.DrawLine(
                Vector2::new(x0 * s, y0 * s),
                Vector2::new(x1 * s, y1 * s),
                self.paint(rgb),
                1.0,
                None::<&ID2D1StrokeStyle>,
            )
        };
    }

    /// Single line of text, vertically centered, cut off at the box edge.
    #[allow(clippy::too_many_arguments)]
    pub fn text(
        &self,
        text: &str,
        area: (f32, f32, f32, f32),
        size: f32,
        weight: i32,
        align: Align,
        rgb: u32,
    ) {
        self.text_in("Segoe UI", text, area, size, weight, align, rgb, false);
    }

    /// Single-line text with the native DirectWrite ellipsis when it exceeds its box.
    #[allow(clippy::too_many_arguments)]
    pub fn text_ellipsis(
        &self,
        text: &str,
        area: (f32, f32, f32, f32),
        size: f32,
        weight: i32,
        align: Align,
        rgb: u32,
    ) {
        self.text_in("Segoe UI", text, area, size, weight, align, rgb, true);
    }

    /// Medium-weight sidebar labels use the same variable family as the native search field.
    #[allow(clippy::too_many_arguments)]
    pub fn text_variable_ellipsis(
        &self,
        text: &str,
        area: (f32, f32, f32, f32),
        size: f32,
        weight: i32,
        align: Align,
        rgb: u32,
    ) {
        self.text_in(
            "Segoe UI Variable",
            text,
            area,
            size,
            weight,
            align,
            rgb,
            true,
        );
    }

    /// One Segoe Fluent Icons glyph (Windows 11), centered in its box.
    pub fn glyph(&self, glyph: char, area: (f32, f32, f32, f32), size: f32, rgb: u32) {
        let text = glyph.to_string();
        self.text_in(
            "Segoe Fluent Icons",
            &text,
            area,
            size,
            400,
            Align::Center,
            rgb,
            false,
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn text_in(
        &self,
        family: &str,
        text: &str,
        (x, y, w, h): (f32, f32, f32, f32),
        size: f32,
        weight: i32,
        align: Align,
        rgb: u32,
        ellipsis: bool,
    ) {
        let family = win::wide(family);
        let locale = win::wide("");
        let Ok(format) = (unsafe {
            self.dwrite.CreateTextFormat(
                family.as_ptr(),
                None::<&IDWriteFontCollection>,
                weight,
                0, // NORMAL style
                5, // NORMAL stretch
                size * self.scale,
                locale.as_ptr(),
            )
        }) else {
            return;
        };
        unsafe {
            let _ = format.SetTextAlignment(match align {
                Align::Left => 0,
                Align::Right => 1,
                Align::Center => 2,
            });
            let _ = format.SetParagraphAlignment(2); // CENTER
            let _ = format.SetWordWrapping(1); // NO_WRAP
            let trimming = DWRITE_TRIMMING {
                granularity: 1, // CHARACTER
                ..Default::default()
            };
            let sign = ellipsis
                .then(|| self.dwrite.CreateEllipsisTrimmingSign(&format).ok())
                .flatten();
            let _ = format.SetTrimming(&trimming, sign.as_ref());
            let text: Vec<u16> = text.encode_utf16().collect();
            self.target.DrawText(
                text.as_ptr(),
                text.len() as u32,
                &format,
                &self.rect(x, y, w, h),
                self.paint(rgb),
                0x4, // D2D1_DRAW_TEXT_OPTIONS_CLIP
                0,
            );
        }
    }

    /// Draws `icon` (owned by the caller) at a logical position and size, above all Direct2D drawing.
    /// shortcut: GDI draws 32-bit alpha icons correctly here because the popups are opaque under
    /// them; icons without alpha would punch holes. Move to WIC bitmaps if such icons show up.
    pub fn icon(&self, icon: HICON, (x, y): (f32, f32), size: f32) {
        let s = self.scale;
        self.icons.borrow_mut().push((
            icon,
            (x * s).round() as i32,
            (y * s).round() as i32,
            (size * s).round() as i32,
        ));
    }

    /// A filled triangle (play symbol).
    pub fn triangle(&self, points: [(f32, f32); 3], rgb: u32) {
        let s = self.scale;
        let Ok(path) = (unsafe { self.factory.CreatePathGeometry() }) else {
            return;
        };
        unsafe {
            let Ok(sink) = path.Open() else { return };
            let [a, b, c] = points.map(|(x, y)| Vector2::new(x * s, y * s));
            sink.BeginFigure(a, 0); // FILLED
            sink.AddLine(b);
            sink.AddLine(c);
            sink.EndFigure(1); // CLOSED
            if sink.Close().is_err() {
                return;
            }
            self.target
                .FillGeometry(&path, self.paint(rgb), None::<&ID2D1Brush>);
        }
    }
}

/// Draws into a window's device context (owner-drawn controls) with antialiasing. `area` is the
/// part of the DC to cover, in pixels; `paint` draws in logical units from its top-left corner and
/// must cover the whole area, since nothing is cleared first.
pub fn paint_dc(dc: HDC, area: RECT, scale: f32, paint: impl FnOnce(&Canvas)) {
    let Some((target, dwrite, factory)) = gfx() else {
        return;
    };
    unsafe {
        if target.BindDC(dc, &area).is_err() {
            return;
        }
        let Ok(brush) = target.CreateSolidColorBrush(&color(0, 1.0), None) else {
            return;
        };
        target.BeginDraw();
        target.SetTextAntialiasMode(2); // GRAYSCALE, as on the popups
        let canvas = Canvas {
            target: target.clone(),
            dwrite,
            factory,
            brush,
            scale,
            icons: RefCell::new(Vec::new()),
        };
        paint(&canvas);
        if target.EndDraw(None, None).is_err() {
            GFX.with_borrow_mut(|slot| *slot = None);
        }
    }
}

/// DPI scale of the display under a rectangle, 1.0 to 4.0.
pub fn dpi_scale(area: Rect) -> f32 {
    let rect = RECT {
        left: area.left,
        top: area.top,
        right: area.right,
        bottom: area.bottom,
    };
    let (mut x, mut y) = (96u32, 96u32);
    unsafe {
        let monitor = MonitorFromRect(&rect, 2); // MONITOR_DEFAULTTONEAREST
        let _ = GetDpiForMonitor(monitor, 0, &mut x, &mut y); // MDT_EFFECTIVE_DPI
    }
    x.clamp(96, 384) as f32 / 96.0
}

pub struct Surface {
    pub window: HWND,
    pub bounds: Rect,
    pub visible: bool,
}

impl Surface {
    /// `click_through` surfaces let every click reach the taskbar beneath.
    pub fn new(click_through: bool) -> Option<Self> {
        let class = win::wide("winBar.Surface");
        unsafe {
            let instance = GetModuleHandleW(PCWSTR::null());
            let wc = WNDCLASSEXW {
                cbSize: size_of::<WNDCLASSEXW>() as u32,
                lpfnWndProc: Some(surface_proc),
                hInstance: instance,
                hCursor: LoadImageW(
                    core::ptr::null_mut(),
                    PCWSTR(std::ptr::without_provenance::<u16>(32512)), // IDC_ARROW
                    2,
                    0,
                    0,
                    0x8040, // LR_SHARED | LR_DEFAULTSIZE
                ) as HCURSOR,
                lpszClassName: PCWSTR(class.as_ptr()),
                ..Default::default()
            };
            RegisterClassExW(&wc); // fails harmlessly when already registered
            // LAYERED | TOOLWINDOW | NOACTIVATE | TOPMOST, plus TRANSPARENT for click-through
            let ex = 0x0008_0000 | 0x80 | 0x0800_0000 | 0x8 | if click_through { 0x20 } else { 0 };
            let window = CreateWindowExW(
                ex,
                PCWSTR(class.as_ptr()),
                PCWSTR::null(),
                0x8000_0000, // WS_POPUP
                0,
                0,
                0,
                0,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                instance,
                core::ptr::null_mut(),
            );
            (!window.is_null()).then_some(Self {
                window,
                bounds: Rect::default(),
                visible: false,
            })
        }
    }

    /// Renders and shows the surface at `bounds` (pixels). `paint` draws in logical units.
    pub fn draw(&mut self, bounds: Rect, scale: f32, opacity: u8, paint: impl FnOnce(&Canvas)) {
        let (w, h) = (bounds.width(), bounds.height());
        if w <= 0 || h <= 0 {
            self.hide();
            return;
        }
        let Some((target, dwrite, factory)) = gfx() else {
            return;
        };
        unsafe {
            let screen = GetDC(core::ptr::null_mut());
            let memory = CreateCompatibleDC(screen);
            let info = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: w,
                    biHeight: -h, // top-down
                    biPlanes: 1,
                    biBitCount: 32,
                    ..Default::default()
                },
                ..Default::default()
            };
            let mut bits = core::ptr::null_mut();
            let bitmap = CreateDIBSection(memory, &info, 0, &mut bits, core::ptr::null_mut(), 0);
            if !bitmap.is_null() {
                let old = SelectObject(memory, bitmap as HGDIOBJ);
                let area = RECT {
                    left: 0,
                    top: 0,
                    right: w,
                    bottom: h,
                };
                if target.BindDC(memory, &area).is_ok()
                    && let Ok(brush) = target.CreateSolidColorBrush(&color(0, 1.0), None)
                {
                    target.BeginDraw();
                    target.Clear(Some(&color(0, 0.0)));
                    target.SetTextAntialiasMode(2); // GRAYSCALE: ClearType needs an opaque background
                    let canvas = Canvas {
                        target: target.clone(),
                        dwrite,
                        factory,
                        brush,
                        scale,
                        icons: RefCell::new(Vec::new()),
                    };
                    paint(&canvas);
                    if target.EndDraw(None, None).is_ok() {
                        for (icon, x, y, size) in canvas.icons.take() {
                            let _ = DrawIconEx(
                                memory,
                                x,
                                y,
                                icon,
                                size,
                                size,
                                0,
                                core::ptr::null_mut(),
                                0x3,
                            ); // DI_NORMAL
                        }
                        let position = POINT {
                            x: bounds.left,
                            y: bounds.top,
                        };
                        let size = SIZE { cx: w, cy: h };
                        let source = POINT { x: 0, y: 0 };
                        let blend = BLENDFUNCTION {
                            BlendOp: 0,
                            BlendFlags: 0,
                            SourceConstantAlpha: opacity,
                            AlphaFormat: 1, // AC_SRC_ALPHA
                        };
                        let _ = UpdateLayeredWindow(
                            self.window,
                            screen,
                            &position,
                            &size,
                            memory,
                            &source,
                            0,
                            &blend,
                            2, // ULW_ALPHA
                        );
                        self.bounds = bounds;
                    } else {
                        // The device was lost: build a new render target next time.
                        GFX.with_borrow_mut(|slot| *slot = None);
                    }
                }
                SelectObject(memory, old);
                let _ = DeleteObject(bitmap as HGDIOBJ);
            }
            let _ = DeleteDC(memory);
            ReleaseDC(core::ptr::null_mut(), screen);
            // Above the taskbar, which is topmost too.
            let _ = SetWindowPos(
                self.window,
                HWND_TOPMOST,
                0,
                0,
                0,
                0,
                0x0001 | 0x0002 | 0x0010 | 0x0040, // NOSIZE | NOMOVE | NOACTIVATE | SHOWWINDOW
            );
        }
        self.visible = true;
    }

    pub fn hide(&mut self) {
        if self.visible {
            let _ = unsafe { ShowWindow(self.window, 0) }; // SW_HIDE
            self.visible = false;
        }
    }

    /// Pointer inside the shown surface.
    pub fn contains(&self, (x, y): (i32, i32)) -> bool {
        self.visible && self.bounds.contains(x, y)
    }
}

impl Drop for Surface {
    fn drop(&mut self) {
        let _ = unsafe { DestroyWindow(self.window) };
    }
}

unsafe extern "system" fn surface_proc(
    window: HWND,
    message: u32,
    w: WPARAM,
    l: LPARAM,
) -> LRESULT {
    match message {
        // WM_MOUSEMOVE, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_RBUTTONUP, WM_MOUSELEAVE
        0x0200 | 0x0201 | 0x0202 | 0x0205 | 0x02A3 => {
            if message == 0x0200 {
                let mut track = TRACKMOUSEEVENT {
                    cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: 0x2, // TME_LEAVE
                    hwndTrack: window,
                    dwHoverTime: 0,
                };
                let _ = unsafe { TrackMouseEvent(&mut track) };
            }
            forward(window, message, l as u32 as i64);
            0
        }
        0x0215 => {
            // WM_CAPTURECHANGED: Explorer can take capture before the tile sees a release.
            forward(window, message, 0);
            0
        }
        0x020A => {
            // WM_MOUSEWHEEL: the delta is the high word of wParam
            forward(
                window,
                message,
                i64::from((w >> 16) as u16 as i16) as u16 as i64,
            );
            0
        }
        0x0100 | 0x0102 => {
            // WM_KEYDOWN (Escape) and WM_CHAR while folder search has keyboard focus.
            // A held Escape repeats WM_KEYDOWN; one press must only clear the search once.
            if message == 0x0100 && w == 0x1B && (l & (1 << 30)) != 0 {
                return 0;
            }
            forward(window, message, w as i64);
            0
        }
        0x0021 => 3, // WM_MOUSEACTIVATE: MA_NOACTIVATE
        _ => unsafe { DefWindowProcW(window, message, w, l) },
    }
}

fn forward(window: HWND, message: u32, low: i64) {
    let shell = SHELL.load(Ordering::Acquire);
    let packed = (i64::from(message) << 32) | (low & 0xFFFF_FFFF);
    let _ = unsafe { PostMessageW(shell, WM_SURFACE_MOUSE, window as usize, packed as isize) };
}

/// Unpacks a `WM_SURFACE_MOUSE`: message and client point (or wheel delta as x).
pub fn unpack(l: LPARAM) -> (u32, i32, i32) {
    let l = l as i64;
    let message = (l >> 32) as u32;
    let low = l as u32;
    if message == 0x020A {
        return (message, low as u16 as i16 as i32, 0);
    }
    if matches!(message, 0x0100 | 0x0102) {
        return (message, low as i32, 0);
    }
    (
        message,
        (low & 0xFFFF) as u16 as i16 as i32,
        (low >> 16) as u16 as i16 as i32,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mouse_messages_round_trip() {
        let pack =
            |message: u32, low: i64| ((i64::from(message) << 32) | (low & 0xFFFF_FFFF)) as isize;
        assert_eq!(unpack(pack(0x0201, (20 << 16) | 300)), (0x0201, 300, 20));
        assert_eq!(
            unpack(pack(0x020A, (-120i16) as u16 as i64)),
            (0x020A, -120, 0)
        );
        assert_eq!(unpack(pack(0x0100, 0x1B)), (0x0100, 0x1B, 0));
    }
}
