windows_core::link!("user32.dll" "system" fn AppendMenuW(hmenu : HMENU, uflags : UINT, uidnewitem : UINT_PTR, lpnewitem : windows_core::PCWSTR) -> windows_core::BOOL);
windows_core::link!("kernel32.dll" "system" fn CloseHandle(hobject : HANDLE) -> windows_core::BOOL);
windows_core::link!("ole32.dll" "system" fn CoCreateInstance(rclsid : *const IID, punkouter : *mut core::ffi::c_void, dwclscontext : DWORD, riid : *const IID, ppv : *mut LPVOID) -> windows_core::HRESULT);
windows_core::link!("ole32.dll" "system" fn CoInitializeEx(pvreserved : LPVOID, dwcoinit : DWORD) -> windows_core::HRESULT);
windows_core::link!("ole32.dll" "system" fn CoTaskMemFree(pv : LPVOID));
windows_core::link!("gdi32.dll" "system" fn CreateCompatibleDC(hdc : HDC) -> HDC);
windows_core::link!("kernel32.dll" "system" fn CreateMutexW(lpmutexattributes : LPSECURITY_ATTRIBUTES, binitialowner : windows_core::BOOL, lpname : windows_core::PCWSTR) -> HANDLE);
windows_core::link!("user32.dll" "system" fn CreatePopupMenu() -> HMENU);
windows_core::link!("kernel32.dll" "system" fn CreateToolhelp32Snapshot(dwflags : DWORD, th32processid : DWORD) -> HANDLE);
windows_core::link!("user32.dll" "system" fn CreateWindowExW(dwexstyle : DWORD, lpclassname : windows_core::PCWSTR, lpwindowname : windows_core::PCWSTR, dwstyle : DWORD, x : i32, y : i32, nwidth : i32, nheight : i32, hwndparent : HWND, hmenu : HMENU, hinstance : HINSTANCE, lpparam : LPVOID) -> HWND);
windows_core::link!("user32.dll" "system" fn DefWindowProcW(hwnd : HWND, msg : UINT, wparam : WPARAM, lparam : LPARAM) -> LRESULT);
windows_core::link!("gdi32.dll" "system" fn DeleteDC(hdc : HDC) -> windows_core::BOOL);
windows_core::link!("gdi32.dll" "system" fn DeleteObject(ho : HGDIOBJ) -> windows_core::BOOL);
windows_core::link!("user32.dll" "system" fn DestroyIcon(hicon : HICON) -> windows_core::BOOL);
windows_core::link!("user32.dll" "system" fn DestroyMenu(hmenu : HMENU) -> windows_core::BOOL);
windows_core::link!("user32.dll" "system" fn DestroyWindow(hwnd : HWND) -> windows_core::BOOL);
windows_core::link!("user32.dll" "system" fn DispatchMessageW(lpmsg : *const MSG) -> LRESULT);
windows_core::link!("dwmapi.dll" "system" fn DwmGetColorizationColor(pcrcolorization : *mut DWORD, pfopaqueblend : *mut windows_core::BOOL) -> windows_core::HRESULT);
windows_core::link!("user32.dll" "system" fn EnumDisplayMonitors(hdc : HDC, lprcclip : LPCRECT, lpfnenum : MONITORENUMPROC, dwdata : LPARAM) -> windows_core::BOOL);
windows_core::link!("shell32.dll" "system" fn ExtractAssociatedIconW(hinst : HINSTANCE, psziconpath : windows_core::PWSTR, piicon : *mut WORD) -> HICON);
windows_core::link!("user32.dll" "system" fn FindWindowExW(hwndparent : HWND, hwndchildafter : HWND, lpszclass : windows_core::PCWSTR, lpszwindow : windows_core::PCWSTR) -> HWND);
windows_core::link!("user32.dll" "system" fn FindWindowW(lpclassname : windows_core::PCWSTR, lpwindowname : windows_core::PCWSTR) -> HWND);
windows_core::link!("user32.dll" "system" fn GetAsyncKeyState(vkey : i32) -> SHORT);
windows_core::link!("user32.dll" "system" fn GetClassNameW(hwnd : HWND, lpclassname : windows_core::PWSTR, nmaxcount : i32) -> i32);
windows_core::link!("kernel32.dll" "system" fn GetCurrentProcessId() -> DWORD);
windows_core::link!("user32.dll" "system" fn GetCursorPos(lppoint : LPPOINT) -> windows_core::BOOL);
windows_core::link!("user32.dll" "system" fn GetDC(hwnd : HWND) -> HDC);
windows_core::link!("gdi32.dll" "system" fn GetDIBits(hdc : HDC, hbm : HBITMAP, start : UINT, clines : UINT, lpvbits : LPVOID, lpbmi : LPBITMAPINFO, usage : UINT) -> i32);
windows_core::link!("user32.dll" "system" fn GetForegroundWindow() -> HWND);
windows_core::link!("user32.dll" "system" fn GetIconInfo(hicon : HICON, piconinfo : PICONINFO) -> windows_core::BOOL);
windows_core::link!("kernel32.dll" "system" fn GetLastError() -> DWORD);
windows_core::link!("user32.dll" "system" fn GetMessageW(lpmsg : LPMSG, hwnd : HWND, wmsgfiltermin : UINT, wmsgfiltermax : UINT) -> windows_core::BOOL);
windows_core::link!("kernel32.dll" "system" fn GetModuleFileNameW(hmodule : HMODULE, lpfilename : windows_core::PWSTR, nsize : DWORD) -> DWORD);
windows_core::link!("kernel32.dll" "system" fn GetModuleHandleW(lpmodulename : windows_core::PCWSTR) -> HMODULE);
windows_core::link!("user32.dll" "system" fn GetMonitorInfoW(hmonitor : HMONITOR, lpmi : LPMONITORINFO) -> windows_core::BOOL);
windows_core::link!("gdi32.dll" "system" fn GetObjectW(h : HANDLE, c : i32, pv : LPVOID) -> i32);
windows_core::link!("gdi32.dll" "system" fn GetPixel(hdc : HDC, x : i32, y : i32) -> COLORREF);
windows_core::link!("kernel32.dll" "system" fn GetProcAddress(hmodule : HMODULE, lpprocname : windows_core::PCSTR) -> FARPROC);
windows_core::link!("user32.dll" "system" fn GetRawInputData(hrawinput : HRAWINPUT, uicommand : UINT, pdata : LPVOID, pcbsize : PUINT, cbsizeheader : UINT) -> UINT);
windows_core::link!("user32.dll" "system" fn GetSystemMetrics(nindex : i32) -> i32);
windows_core::link!("kernel32.dll" "system" fn GetUserDefaultUILanguage() -> LANGID);
windows_core::link!("user32.dll" "system" fn GetWindowRect(hwnd : HWND, lprect : LPRECT) -> windows_core::BOOL);
windows_core::link!("user32.dll" "system" fn GetWindowThreadProcessId(hwnd : HWND, lpdwprocessid : LPDWORD) -> DWORD);
windows_core::link!("user32.dll" "system" fn IsWindowVisible(hwnd : HWND) -> windows_core::BOOL);
windows_core::link!("user32.dll" "system" fn IsZoomed(hwnd : HWND) -> windows_core::BOOL);
windows_core::link!("user32.dll" "system" fn KillTimer(hwnd : HWND, uidevent : UINT_PTR) -> windows_core::BOOL);
windows_core::link!("user32.dll" "system" fn LoadImageW(hinst : HINSTANCE, name : windows_core::PCWSTR, r#type : UINT, cx : i32, cy : i32, fuload : UINT) -> HANDLE);
windows_core::link!("kernel32.dll" "system" fn LoadLibraryW(lplibfilename : windows_core::PCWSTR) -> HMODULE);
windows_core::link!("user32.dll" "system" fn MessageBoxW(hwnd : HWND, lptext : windows_core::PCWSTR, lpcaption : windows_core::PCWSTR, utype : UINT) -> i32);
windows_core::link!("user32.dll" "system" fn MonitorFromRect(lprc : LPCRECT, dwflags : DWORD) -> HMONITOR);
windows_core::link!("user32.dll" "system" fn MonitorFromWindow(hwnd : HWND, dwflags : DWORD) -> HMONITOR);
windows_core::link!("kernel32.dll" "system" fn OpenProcess(dwdesiredaccess : DWORD, binherithandle : windows_core::BOOL, dwprocessid : DWORD) -> HANDLE);
windows_core::link!("user32.dll" "system" fn PostMessageW(hwnd : HWND, msg : UINT, wparam : WPARAM, lparam : LPARAM) -> windows_core::BOOL);
windows_core::link!("user32.dll" "system" fn PostQuitMessage(nexitcode : i32));
windows_core::link!("kernel32.dll" "system" fn Process32FirstW(hsnapshot : HANDLE, lppe : LPPROCESSENTRY32W) -> windows_core::BOOL);
windows_core::link!("kernel32.dll" "system" fn Process32NextW(hsnapshot : HANDLE, lppe : LPPROCESSENTRY32W) -> windows_core::BOOL);
windows_core::link!("kernel32.dll" "system" fn QueryFullProcessImageNameW(hprocess : HANDLE, dwflags : DWORD, lpexename : windows_core::PWSTR, lpdwsize : PDWORD) -> windows_core::BOOL);
windows_core::link!("advapi32.dll" "system" fn RegGetValueW(hkey : HKEY, lpsubkey : windows_core::PCWSTR, lpvalue : windows_core::PCWSTR, dwflags : DWORD, pdwtype : LPDWORD, pvdata : PVOID, pcbdata : LPDWORD) -> LSTATUS);
windows_core::link!("user32.dll" "system" fn RegisterClassExW(param0 : *const WNDCLASSEXW) -> ATOM);
windows_core::link!("user32.dll" "system" fn RegisterRawInputDevices(prawinputdevices : PCRAWINPUTDEVICE, uinumdevices : UINT, cbsize : UINT) -> windows_core::BOOL);
windows_core::link!("user32.dll" "system" fn RegisterWindowMessageW(lpstring : windows_core::PCWSTR) -> UINT);
windows_core::link!("user32.dll" "system" fn ReleaseDC(hwnd : HWND, hdc : HDC) -> i32);
windows_core::link!("user32.dll" "system" fn SendMessageTimeoutW(hwnd : HWND, msg : UINT, wparam : WPARAM, lparam : LPARAM, fuflags : UINT, utimeout : UINT, lpdwresult : PDWORD_PTR) -> LRESULT);
windows_core::link!("user32.dll" "system" fn SetForegroundWindow(hwnd : HWND) -> windows_core::BOOL);
windows_core::link!("user32.dll" "system" fn SetTimer(hwnd : HWND, nidevent : UINT_PTR, uelapse : UINT, lptimerfunc : TIMERPROC) -> UINT_PTR);
windows_core::link!("user32.dll" "system" fn SetWinEventHook(eventmin : DWORD, eventmax : DWORD, hmodwineventproc : HMODULE, pfnwineventproc : WINEVENTPROC, idprocess : DWORD, idthread : DWORD, dwflags : DWORD) -> HWINEVENTHOOK);
windows_core::link!("shell32.dll" "system" fn Shell_NotifyIconW(dwmessage : DWORD, lpdata : PNOTIFYICONDATAW) -> windows_core::BOOL);
windows_core::link!("user32.dll" "system" fn ShowWindow(hwnd : HWND, ncmdshow : i32) -> windows_core::BOOL);
windows_core::link!("user32.dll" "system" fn TrackPopupMenu(hmenu : HMENU, uflags : UINT, x : i32, y : i32, nreserved : i32, hwnd : HWND, prcrect : *const RECT) -> windows_core::BOOL);
windows_core::link!("user32.dll" "system" fn TranslateMessage(lpmsg : *const MSG) -> windows_core::BOOL);
windows_core::link!("user32.dll" "system" fn UnhookWinEvent(hwineventhook : HWINEVENTHOOK) -> windows_core::BOOL);
windows_core::link!("kernel32.dll" "system" fn WaitForSingleObject(hhandle : HANDLE, dwmilliseconds : DWORD) -> DWORD);
pub type ATOM = u16;
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BITMAP {
    pub bmType: LONG,
    pub bmWidth: LONG,
    pub bmHeight: LONG,
    pub bmWidthBytes: LONG,
    pub bmPlanes: WORD,
    pub bmBitsPixel: WORD,
    pub bmBits: LPVOID,
}
impl Default for BITMAP {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BITMAPINFO {
    pub bmiHeader: BITMAPINFOHEADER,
    pub bmiColors: [RGBQUAD; 1],
}
impl Default for BITMAPINFO {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct BITMAPINFOHEADER {
    pub biSize: DWORD,
    pub biWidth: LONG,
    pub biHeight: LONG,
    pub biPlanes: WORD,
    pub biBitCount: WORD,
    pub biCompression: DWORD,
    pub biSizeImage: DWORD,
    pub biXPelsPerMeter: LONG,
    pub biYPelsPerMeter: LONG,
    pub biClrUsed: DWORD,
    pub biClrImportant: DWORD,
}
pub type BYTE = u8;
pub const CLSID_WICImagingFactory: windows_core::GUID =
    windows_core::GUID::from_u128(0xcacaf262_9370_4615_a13b_9f5539da4c0a);
pub type COLORREF = u32;
pub type DESKTOP_SLIDESHOW_DIRECTION = i32;
pub type DESKTOP_SLIDESHOW_OPTIONS = i32;
pub type DESKTOP_SLIDESHOW_STATE = i32;
pub type DESKTOP_WALLPAPER_POSITION = i32;
pub type DWORD = u32;
pub const DesktopWallpaper: windows_core::GUID =
    windows_core::GUID::from_u128(0xc2cf3110_460e_4fc1_b9d0_8a1c0c9cc4bd);
#[cfg(target_arch = "x86")]
pub type FARPROC = Option<unsafe extern "system" fn() -> i32>;
#[cfg(any(
    target_arch = "aarch64",
    target_arch = "arm64ec",
    target_arch = "x86_64"
))]
pub type FARPROC = Option<unsafe extern "system" fn() -> INT_PTR>;
pub const GUID_WICPixelFormat32bppBGRA: windows_core::GUID =
    windows_core::GUID::from_u128(0x6fddc324_4e03_4bfe_b185_3d77768dc90f);
pub type HANDLE = *mut core::ffi::c_void;
pub type HBITMAP = *mut HBITMAP__;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct HBITMAP__ {
    pub unused: i32,
}
pub type HBRUSH = *mut HBRUSH__;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct HBRUSH__ {
    pub unused: i32,
}
pub type HCURSOR = *mut HICON__;
pub type HDC = *mut HDC__;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct HDC__ {
    pub unused: i32,
}
pub type HGDIOBJ = *mut core::ffi::c_void;
pub type HICON = *mut HICON__;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct HICON__ {
    pub unused: i32,
}
pub type HINSTANCE = *mut HINSTANCE__;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct HINSTANCE__ {
    pub unused: i32,
}
pub type HKEY = *mut HKEY__;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct HKEY__ {
    pub unused: i32,
}
pub type HMENU = *mut HMENU__;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct HMENU__ {
    pub unused: i32,
}
pub type HMODULE = *mut HINSTANCE__;
pub type HMONITOR = *mut HMONITOR__;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct HMONITOR__ {
    pub unused: i32,
}
pub type HPALETTE = *mut HPALETTE__;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct HPALETTE__ {
    pub unused: i32,
}
pub type HRAWINPUT = *mut HRAWINPUT__;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct HRAWINPUT__ {
    pub unused: i32,
}
pub type HWINEVENTHOOK = *mut HWINEVENTHOOK__;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct HWINEVENTHOOK__ {
    pub unused: i32,
}
pub type HWND = *mut HWND__;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct HWND__ {
    pub unused: i32,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ICONINFO {
    pub fIcon: windows_core::BOOL,
    pub xHotspot: DWORD,
    pub yHotspot: DWORD,
    pub hbmMask: HBITMAP,
    pub hbmColor: HBITMAP,
}
impl Default for ICONINFO {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
windows_core::imp::define_interface!(
    IDesktopWallpaper,
    IDesktopWallpaper_Vtbl,
    0xb92b56a9_8b55_4e14_9a89_0199bbb6f93b
);
windows_core::imp::interface_hierarchy!(IDesktopWallpaper, windows_core::IUnknown);
impl IDesktopWallpaper {
    pub unsafe fn SetWallpaper<P0, P1>(&self, monitorid: P0, wallpaper: P1) -> windows_core::HRESULT
    where
        P0: windows_core::Param<windows_core::PCWSTR>,
        P1: windows_core::Param<windows_core::PCWSTR>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetWallpaper)(
                windows_core::Interface::as_raw(self),
                monitorid.param().abi(),
                wallpaper.param().abi(),
            )
        }
    }
    pub unsafe fn GetWallpaper<P0>(
        &self,
        monitorid: P0,
        wallpaper: *mut windows_core::PWSTR,
    ) -> windows_core::HRESULT
    where
        P0: windows_core::Param<windows_core::PCWSTR>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).GetWallpaper)(
                windows_core::Interface::as_raw(self),
                monitorid.param().abi(),
                wallpaper as _,
            )
        }
    }
    pub unsafe fn GetMonitorDevicePathAt(
        &self,
        monitorindex: UINT,
        monitorid: *mut windows_core::PWSTR,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).GetMonitorDevicePathAt)(
                windows_core::Interface::as_raw(self),
                monitorindex,
                monitorid as _,
            )
        }
    }
    pub unsafe fn GetMonitorDevicePathCount(&self, count: *mut UINT) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).GetMonitorDevicePathCount)(
                windows_core::Interface::as_raw(self),
                count as _,
            )
        }
    }
    pub unsafe fn GetMonitorRECT<P0>(
        &self,
        monitorid: P0,
        displayrect: *mut RECT,
    ) -> windows_core::HRESULT
    where
        P0: windows_core::Param<windows_core::PCWSTR>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).GetMonitorRECT)(
                windows_core::Interface::as_raw(self),
                monitorid.param().abi(),
                displayrect as _,
            )
        }
    }
    pub unsafe fn SetBackgroundColor(&self, color: COLORREF) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).SetBackgroundColor)(
                windows_core::Interface::as_raw(self),
                color,
            )
        }
    }
    pub unsafe fn GetBackgroundColor(&self, color: *mut COLORREF) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).GetBackgroundColor)(
                windows_core::Interface::as_raw(self),
                color as _,
            )
        }
    }
    pub unsafe fn SetPosition(
        &self,
        position: DESKTOP_WALLPAPER_POSITION,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).SetPosition)(
                windows_core::Interface::as_raw(self),
                position,
            )
        }
    }
    pub unsafe fn GetPosition(
        &self,
        position: *mut DESKTOP_WALLPAPER_POSITION,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).GetPosition)(
                windows_core::Interface::as_raw(self),
                position as _,
            )
        }
    }
    pub unsafe fn SetSlideshow<P0>(&self, items: P0) -> windows_core::HRESULT
    where
        P0: windows_core::Param<IShellItemArray>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetSlideshow)(
                windows_core::Interface::as_raw(self),
                items.param().abi(),
            )
        }
    }
    pub unsafe fn GetSlideshow(&self) -> windows_core::Result<IShellItemArray> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetSlideshow)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn SetSlideshowOptions(
        &self,
        options: DESKTOP_SLIDESHOW_OPTIONS,
        slideshowtick: UINT,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).SetSlideshowOptions)(
                windows_core::Interface::as_raw(self),
                options,
                slideshowtick,
            )
        }
    }
    pub unsafe fn GetSlideshowOptions(
        &self,
        options: *mut DESKTOP_SLIDESHOW_OPTIONS,
        slideshowtick: *mut UINT,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).GetSlideshowOptions)(
                windows_core::Interface::as_raw(self),
                options as _,
                slideshowtick as _,
            )
        }
    }
    pub unsafe fn AdvanceSlideshow<P0>(
        &self,
        monitorid: P0,
        direction: DESKTOP_SLIDESHOW_DIRECTION,
    ) -> windows_core::HRESULT
    where
        P0: windows_core::Param<windows_core::PCWSTR>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).AdvanceSlideshow)(
                windows_core::Interface::as_raw(self),
                monitorid.param().abi(),
                direction,
            )
        }
    }
    pub unsafe fn GetStatus(&self, state: *mut DESKTOP_SLIDESHOW_STATE) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).GetStatus)(
                windows_core::Interface::as_raw(self),
                state as _,
            )
        }
    }
    pub unsafe fn Enable(&self, enable: bool) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).Enable)(
                windows_core::Interface::as_raw(self),
                enable.into(),
            )
        }
    }
}
#[repr(C)]
pub struct IDesktopWallpaper_Vtbl {
    pub base__: windows_core::IUnknown_Vtbl,
    pub SetWallpaper: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        windows_core::PCWSTR,
        windows_core::PCWSTR,
    ) -> windows_core::HRESULT,
    pub GetWallpaper: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        windows_core::PCWSTR,
        *mut windows_core::PWSTR,
    ) -> windows_core::HRESULT,
    pub GetMonitorDevicePathAt: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        UINT,
        *mut windows_core::PWSTR,
    ) -> windows_core::HRESULT,
    pub GetMonitorDevicePathCount:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut UINT) -> windows_core::HRESULT,
    pub GetMonitorRECT: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        windows_core::PCWSTR,
        *mut RECT,
    ) -> windows_core::HRESULT,
    pub SetBackgroundColor:
        unsafe extern "system" fn(*mut core::ffi::c_void, COLORREF) -> windows_core::HRESULT,
    pub GetBackgroundColor:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut COLORREF) -> windows_core::HRESULT,
    pub SetPosition: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        DESKTOP_WALLPAPER_POSITION,
    ) -> windows_core::HRESULT,
    pub GetPosition: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut DESKTOP_WALLPAPER_POSITION,
    ) -> windows_core::HRESULT,
    pub SetSlideshow: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetSlideshow: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetSlideshowOptions: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        DESKTOP_SLIDESHOW_OPTIONS,
        UINT,
    ) -> windows_core::HRESULT,
    pub GetSlideshowOptions: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut DESKTOP_SLIDESHOW_OPTIONS,
        *mut UINT,
    ) -> windows_core::HRESULT,
    pub AdvanceSlideshow: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        windows_core::PCWSTR,
        DESKTOP_SLIDESHOW_DIRECTION,
    ) -> windows_core::HRESULT,
    pub GetStatus: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut DESKTOP_SLIDESHOW_STATE,
    ) -> windows_core::HRESULT,
    pub Enable: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        windows_core::BOOL,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_interface!(
    IEnumUnknown,
    IEnumUnknown_Vtbl,
    0x00000100_0000_0000_c000_000000000046
);
windows_core::imp::interface_hierarchy!(IEnumUnknown, windows_core::IUnknown);
#[repr(C)]
pub struct IEnumUnknown_Vtbl {
    pub base__: windows_core::IUnknown_Vtbl,
    Next: usize,
    Skip: usize,
    Reset: usize,
    Clone: usize,
}
pub type IID = windows_core::GUID;
pub type INT = i32;
pub type INT_PTR = isize;
windows_core::imp::define_interface!(
    ISequentialStream,
    ISequentialStream_Vtbl,
    0x0c733a30_2a1c_11ce_ade5_00aa0044773d
);
windows_core::imp::interface_hierarchy!(ISequentialStream, windows_core::IUnknown);
#[repr(C)]
pub struct ISequentialStream_Vtbl {
    pub base__: windows_core::IUnknown_Vtbl,
    Read: usize,
    Write: usize,
}
windows_core::imp::define_interface!(
    IShellItemArray,
    IShellItemArray_Vtbl,
    0xb63ea76d_1f85_456f_a19c_48159efa858b
);
windows_core::imp::interface_hierarchy!(IShellItemArray, windows_core::IUnknown);
#[repr(C)]
pub struct IShellItemArray_Vtbl {
    pub base__: windows_core::IUnknown_Vtbl,
    BindToHandler: usize,
    GetPropertyStore: usize,
    GetPropertyDescriptionList: usize,
    GetAttributes: usize,
    GetCount: usize,
    GetItemAt: usize,
    EnumItems: usize,
}
windows_core::imp::define_interface!(
    IStream,
    IStream_Vtbl,
    0x0000000c_0000_0000_c000_000000000046
);
impl core::ops::Deref for IStream {
    type Target = ISequentialStream;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(IStream, windows_core::IUnknown, ISequentialStream);
#[repr(C)]
pub struct IStream_Vtbl {
    pub base__: ISequentialStream_Vtbl,
    Seek: usize,
    SetSize: usize,
    CopyTo: usize,
    Commit: usize,
    Revert: usize,
    LockRegion: usize,
    UnlockRegion: usize,
    Stat: usize,
    Clone: usize,
}
windows_core::imp::define_interface!(
    IWICBitmap,
    IWICBitmap_Vtbl,
    0x00000121_a8f2_4877_ba0a_fd2b6645fb94
);
impl core::ops::Deref for IWICBitmap {
    type Target = IWICBitmapSource;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(IWICBitmap, windows_core::IUnknown, IWICBitmapSource);
#[repr(C)]
pub struct IWICBitmap_Vtbl {
    pub base__: IWICBitmapSource_Vtbl,
    Lock: usize,
    SetPalette: usize,
    SetResolution: usize,
}
windows_core::imp::define_interface!(
    IWICBitmapClipper,
    IWICBitmapClipper_Vtbl,
    0xe4fbcf03_223d_4e81_9333_d635556dd1b5
);
impl core::ops::Deref for IWICBitmapClipper {
    type Target = IWICBitmapSource;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(
    IWICBitmapClipper,
    windows_core::IUnknown,
    IWICBitmapSource
);
#[repr(C)]
pub struct IWICBitmapClipper_Vtbl {
    pub base__: IWICBitmapSource_Vtbl,
    Initialize: usize,
}
windows_core::imp::define_interface!(
    IWICBitmapCodecInfo,
    IWICBitmapCodecInfo_Vtbl,
    0xe87a44c4_b76e_4c47_8b09_298eb12a2714
);
impl core::ops::Deref for IWICBitmapCodecInfo {
    type Target = IWICComponentInfo;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(
    IWICBitmapCodecInfo,
    windows_core::IUnknown,
    IWICComponentInfo
);
#[repr(C)]
pub struct IWICBitmapCodecInfo_Vtbl {
    pub base__: IWICComponentInfo_Vtbl,
    GetContainerFormat: usize,
    GetPixelFormats: usize,
    GetColorManagementVersion: usize,
    GetDeviceManufacturer: usize,
    GetDeviceModels: usize,
    GetMimeTypes: usize,
    GetFileExtensions: usize,
    DoesSupportAnimation: usize,
    DoesSupportChromakey: usize,
    DoesSupportLossless: usize,
    DoesSupportMultiframe: usize,
    MatchesMimeType: usize,
}
windows_core::imp::define_interface!(
    IWICBitmapDecoder,
    IWICBitmapDecoder_Vtbl,
    0x9edde9e7_8dee_47ea_99df_e6faf2ed44bf
);
windows_core::imp::interface_hierarchy!(IWICBitmapDecoder, windows_core::IUnknown);
impl IWICBitmapDecoder {
    pub unsafe fn QueryCapability<P0>(
        &self,
        pistream: P0,
        pdwcapability: *mut DWORD,
    ) -> windows_core::HRESULT
    where
        P0: windows_core::Param<IStream>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).QueryCapability)(
                windows_core::Interface::as_raw(self),
                pistream.param().abi(),
                pdwcapability as _,
            )
        }
    }
    pub unsafe fn Initialize<P0>(
        &self,
        pistream: P0,
        cacheoptions: WICDecodeOptions,
    ) -> windows_core::HRESULT
    where
        P0: windows_core::Param<IStream>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).Initialize)(
                windows_core::Interface::as_raw(self),
                pistream.param().abi(),
                cacheoptions,
            )
        }
    }
    pub unsafe fn GetContainerFormat(
        &self,
        pguidcontainerformat: *mut windows_core::GUID,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).GetContainerFormat)(
                windows_core::Interface::as_raw(self),
                pguidcontainerformat as _,
            )
        }
    }
    pub unsafe fn GetDecoderInfo(&self) -> windows_core::Result<IWICBitmapDecoderInfo> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetDecoderInfo)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CopyPalette<P0>(&self, pipalette: P0) -> windows_core::HRESULT
    where
        P0: windows_core::Param<IWICPalette>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).CopyPalette)(
                windows_core::Interface::as_raw(self),
                pipalette.param().abi(),
            )
        }
    }
    pub unsafe fn GetMetadataQueryReader(&self) -> windows_core::Result<IWICMetadataQueryReader> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetMetadataQueryReader)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn GetPreview(&self) -> windows_core::Result<IWICBitmapSource> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetPreview)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn GetColorContexts(
        &self,
        ccount: UINT,
        ppicolorcontexts: Option<*mut Option<IWICColorContext>>,
        pcactualcount: *mut UINT,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).GetColorContexts)(
                windows_core::Interface::as_raw(self),
                ccount,
                ppicolorcontexts.unwrap_or(core::mem::zeroed()) as _,
                pcactualcount as _,
            )
        }
    }
    pub unsafe fn GetThumbnail(&self) -> windows_core::Result<IWICBitmapSource> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetThumbnail)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn GetFrameCount(&self, pcount: *mut UINT) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).GetFrameCount)(
                windows_core::Interface::as_raw(self),
                pcount as _,
            )
        }
    }
    pub unsafe fn GetFrame(&self, index: UINT) -> windows_core::Result<IWICBitmapFrameDecode> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetFrame)(
                windows_core::Interface::as_raw(self),
                index,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct IWICBitmapDecoder_Vtbl {
    pub base__: windows_core::IUnknown_Vtbl,
    pub QueryCapability: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut DWORD,
    ) -> windows_core::HRESULT,
    pub Initialize: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        WICDecodeOptions,
    ) -> windows_core::HRESULT,
    pub GetContainerFormat: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut windows_core::GUID,
    ) -> windows_core::HRESULT,
    pub GetDecoderInfo: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CopyPalette: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetMetadataQueryReader: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetPreview: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetColorContexts: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        UINT,
        *mut *mut core::ffi::c_void,
        *mut UINT,
    ) -> windows_core::HRESULT,
    pub GetThumbnail: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetFrameCount:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut UINT) -> windows_core::HRESULT,
    pub GetFrame: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        UINT,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_interface!(
    IWICBitmapDecoderInfo,
    IWICBitmapDecoderInfo_Vtbl,
    0xd8cd007f_d08f_4191_9bfc_236ea7f0e4b5
);
impl core::ops::Deref for IWICBitmapDecoderInfo {
    type Target = IWICBitmapCodecInfo;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(
    IWICBitmapDecoderInfo,
    windows_core::IUnknown,
    IWICComponentInfo,
    IWICBitmapCodecInfo
);
#[repr(C)]
pub struct IWICBitmapDecoderInfo_Vtbl {
    pub base__: IWICBitmapCodecInfo_Vtbl,
    GetPatterns: usize,
    MatchesPattern: usize,
    CreateInstance: usize,
}
windows_core::imp::define_interface!(
    IWICBitmapEncoder,
    IWICBitmapEncoder_Vtbl,
    0x00000103_a8f2_4877_ba0a_fd2b6645fb94
);
windows_core::imp::interface_hierarchy!(IWICBitmapEncoder, windows_core::IUnknown);
#[repr(C)]
pub struct IWICBitmapEncoder_Vtbl {
    pub base__: windows_core::IUnknown_Vtbl,
    Initialize: usize,
    GetContainerFormat: usize,
    GetEncoderInfo: usize,
    SetColorContexts: usize,
    SetPalette: usize,
    SetThumbnail: usize,
    SetPreview: usize,
    CreateNewFrame: usize,
    Commit: usize,
    GetMetadataQueryWriter: usize,
}
windows_core::imp::define_interface!(
    IWICBitmapFlipRotator,
    IWICBitmapFlipRotator_Vtbl,
    0x5009834f_2d6a_41ce_9e1b_17c5aff7a782
);
impl core::ops::Deref for IWICBitmapFlipRotator {
    type Target = IWICBitmapSource;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(
    IWICBitmapFlipRotator,
    windows_core::IUnknown,
    IWICBitmapSource
);
#[repr(C)]
pub struct IWICBitmapFlipRotator_Vtbl {
    pub base__: IWICBitmapSource_Vtbl,
    Initialize: usize,
}
windows_core::imp::define_interface!(
    IWICBitmapFrameDecode,
    IWICBitmapFrameDecode_Vtbl,
    0x3b16811b_6a43_4ec9_a813_3d930c13b940
);
impl core::ops::Deref for IWICBitmapFrameDecode {
    type Target = IWICBitmapSource;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(
    IWICBitmapFrameDecode,
    windows_core::IUnknown,
    IWICBitmapSource
);
impl IWICBitmapFrameDecode {
    pub unsafe fn GetMetadataQueryReader(&self) -> windows_core::Result<IWICMetadataQueryReader> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetMetadataQueryReader)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn GetColorContexts(
        &self,
        ccount: UINT,
        ppicolorcontexts: Option<*mut Option<IWICColorContext>>,
        pcactualcount: *mut UINT,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).GetColorContexts)(
                windows_core::Interface::as_raw(self),
                ccount,
                ppicolorcontexts.unwrap_or(core::mem::zeroed()) as _,
                pcactualcount as _,
            )
        }
    }
    pub unsafe fn GetThumbnail(&self) -> windows_core::Result<IWICBitmapSource> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetThumbnail)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct IWICBitmapFrameDecode_Vtbl {
    pub base__: IWICBitmapSource_Vtbl,
    pub GetMetadataQueryReader: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetColorContexts: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        UINT,
        *mut *mut core::ffi::c_void,
        *mut UINT,
    ) -> windows_core::HRESULT,
    pub GetThumbnail: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_interface!(
    IWICBitmapScaler,
    IWICBitmapScaler_Vtbl,
    0x00000302_a8f2_4877_ba0a_fd2b6645fb94
);
impl core::ops::Deref for IWICBitmapScaler {
    type Target = IWICBitmapSource;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(IWICBitmapScaler, windows_core::IUnknown, IWICBitmapSource);
impl IWICBitmapScaler {
    pub unsafe fn Initialize<P0>(
        &self,
        pisource: P0,
        uiwidth: UINT,
        uiheight: UINT,
        mode: WICBitmapInterpolationMode,
    ) -> windows_core::HRESULT
    where
        P0: windows_core::Param<IWICBitmapSource>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).Initialize)(
                windows_core::Interface::as_raw(self),
                pisource.param().abi(),
                uiwidth,
                uiheight,
                mode,
            )
        }
    }
}
#[repr(C)]
pub struct IWICBitmapScaler_Vtbl {
    pub base__: IWICBitmapSource_Vtbl,
    pub Initialize: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        UINT,
        UINT,
        WICBitmapInterpolationMode,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_interface!(
    IWICBitmapSource,
    IWICBitmapSource_Vtbl,
    0x00000120_a8f2_4877_ba0a_fd2b6645fb94
);
windows_core::imp::interface_hierarchy!(IWICBitmapSource, windows_core::IUnknown);
impl IWICBitmapSource {
    pub unsafe fn GetSize(
        &self,
        puiwidth: *mut UINT,
        puiheight: *mut UINT,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).GetSize)(
                windows_core::Interface::as_raw(self),
                puiwidth as _,
                puiheight as _,
            )
        }
    }
    pub unsafe fn GetPixelFormat(
        &self,
        ppixelformat: *mut WICPixelFormatGUID,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).GetPixelFormat)(
                windows_core::Interface::as_raw(self),
                ppixelformat as _,
            )
        }
    }
    pub unsafe fn GetResolution(&self, pdpix: *mut f64, pdpiy: *mut f64) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).GetResolution)(
                windows_core::Interface::as_raw(self),
                pdpix as _,
                pdpiy as _,
            )
        }
    }
    pub unsafe fn CopyPalette<P0>(&self, pipalette: P0) -> windows_core::HRESULT
    where
        P0: windows_core::Param<IWICPalette>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).CopyPalette)(
                windows_core::Interface::as_raw(self),
                pipalette.param().abi(),
            )
        }
    }
    pub unsafe fn CopyPixels(
        &self,
        prc: Option<*const WICRect>,
        cbstride: UINT,
        cbbuffersize: UINT,
        pbbuffer: *mut BYTE,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).CopyPixels)(
                windows_core::Interface::as_raw(self),
                prc.unwrap_or(core::mem::zeroed()) as _,
                cbstride,
                cbbuffersize,
                pbbuffer as _,
            )
        }
    }
}
#[repr(C)]
pub struct IWICBitmapSource_Vtbl {
    pub base__: windows_core::IUnknown_Vtbl,
    pub GetSize: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut UINT,
        *mut UINT,
    ) -> windows_core::HRESULT,
    pub GetPixelFormat: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut WICPixelFormatGUID,
    ) -> windows_core::HRESULT,
    pub GetResolution: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut f64,
        *mut f64,
    ) -> windows_core::HRESULT,
    pub CopyPalette: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CopyPixels: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *const WICRect,
        UINT,
        UINT,
        *mut BYTE,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_interface!(
    IWICColorContext,
    IWICColorContext_Vtbl,
    0x3c613a02_34b2_44ea_9a7c_45aea9c6fd6d
);
windows_core::imp::interface_hierarchy!(IWICColorContext, windows_core::IUnknown);
#[repr(C)]
pub struct IWICColorContext_Vtbl {
    pub base__: windows_core::IUnknown_Vtbl,
    InitializeFromFilename: usize,
    InitializeFromMemory: usize,
    InitializeFromExifColorSpace: usize,
    GetType: usize,
    GetProfileBytes: usize,
    GetExifColorSpace: usize,
}
windows_core::imp::define_interface!(
    IWICColorTransform,
    IWICColorTransform_Vtbl,
    0xb66f034f_d0e2_40ab_b436_6de39e321a94
);
impl core::ops::Deref for IWICColorTransform {
    type Target = IWICBitmapSource;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(
    IWICColorTransform,
    windows_core::IUnknown,
    IWICBitmapSource
);
#[repr(C)]
pub struct IWICColorTransform_Vtbl {
    pub base__: IWICBitmapSource_Vtbl,
    Initialize: usize,
}
windows_core::imp::define_interface!(
    IWICComponentInfo,
    IWICComponentInfo_Vtbl,
    0x23bc3f0a_698b_4357_886b_f24d50671334
);
windows_core::imp::interface_hierarchy!(IWICComponentInfo, windows_core::IUnknown);
#[repr(C)]
pub struct IWICComponentInfo_Vtbl {
    pub base__: windows_core::IUnknown_Vtbl,
    GetComponentType: usize,
    GetCLSID: usize,
    GetSigningStatus: usize,
    GetAuthor: usize,
    GetVendorGUID: usize,
    GetVersion: usize,
    GetSpecVersion: usize,
    GetFriendlyName: usize,
}
windows_core::imp::define_interface!(
    IWICFastMetadataEncoder,
    IWICFastMetadataEncoder_Vtbl,
    0xb84e2c09_78c9_4ac4_8bd3_524ae1663a2f
);
windows_core::imp::interface_hierarchy!(IWICFastMetadataEncoder, windows_core::IUnknown);
#[repr(C)]
pub struct IWICFastMetadataEncoder_Vtbl {
    pub base__: windows_core::IUnknown_Vtbl,
    Commit: usize,
    GetMetadataQueryWriter: usize,
}
windows_core::imp::define_interface!(
    IWICFormatConverter,
    IWICFormatConverter_Vtbl,
    0x00000301_a8f2_4877_ba0a_fd2b6645fb94
);
impl core::ops::Deref for IWICFormatConverter {
    type Target = IWICBitmapSource;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(
    IWICFormatConverter,
    windows_core::IUnknown,
    IWICBitmapSource
);
impl IWICFormatConverter {
    pub unsafe fn Initialize<P0, P3>(
        &self,
        pisource: P0,
        dstformat: *const windows_core::GUID,
        dither: WICBitmapDitherType,
        pipalette: P3,
        alphathresholdpercent: f64,
        palettetranslate: WICBitmapPaletteType,
    ) -> windows_core::HRESULT
    where
        P0: windows_core::Param<IWICBitmapSource>,
        P3: windows_core::Param<IWICPalette>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).Initialize)(
                windows_core::Interface::as_raw(self),
                pisource.param().abi(),
                dstformat,
                dither,
                pipalette.param().abi(),
                alphathresholdpercent,
                palettetranslate,
            )
        }
    }
    pub unsafe fn CanConvert(
        &self,
        srcpixelformat: *const windows_core::GUID,
        dstpixelformat: *const windows_core::GUID,
        pfcanconvert: *mut windows_core::BOOL,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).CanConvert)(
                windows_core::Interface::as_raw(self),
                srcpixelformat,
                dstpixelformat,
                pfcanconvert as _,
            )
        }
    }
}
#[repr(C)]
pub struct IWICFormatConverter_Vtbl {
    pub base__: IWICBitmapSource_Vtbl,
    pub Initialize: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *const windows_core::GUID,
        WICBitmapDitherType,
        *mut core::ffi::c_void,
        f64,
        WICBitmapPaletteType,
    ) -> windows_core::HRESULT,
    pub CanConvert: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *const windows_core::GUID,
        *const windows_core::GUID,
        *mut windows_core::BOOL,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_interface!(
    IWICImagingFactory,
    IWICImagingFactory_Vtbl,
    0xec5ec8a9_c395_4314_9c77_54d7a935ff70
);
windows_core::imp::interface_hierarchy!(IWICImagingFactory, windows_core::IUnknown);
impl IWICImagingFactory {
    pub unsafe fn CreateDecoderFromFilename<P0>(
        &self,
        wzfilename: P0,
        pguidvendor: Option<*const windows_core::GUID>,
        dwdesiredaccess: DWORD,
        metadataoptions: WICDecodeOptions,
    ) -> windows_core::Result<IWICBitmapDecoder>
    where
        P0: windows_core::Param<windows_core::PCWSTR>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateDecoderFromFilename)(
                windows_core::Interface::as_raw(self),
                wzfilename.param().abi(),
                pguidvendor.unwrap_or(core::mem::zeroed()) as _,
                dwdesiredaccess,
                metadataoptions,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateDecoderFromStream<P0>(
        &self,
        pistream: P0,
        pguidvendor: Option<*const windows_core::GUID>,
        metadataoptions: WICDecodeOptions,
    ) -> windows_core::Result<IWICBitmapDecoder>
    where
        P0: windows_core::Param<IStream>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateDecoderFromStream)(
                windows_core::Interface::as_raw(self),
                pistream.param().abi(),
                pguidvendor.unwrap_or(core::mem::zeroed()) as _,
                metadataoptions,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateDecoderFromFileHandle(
        &self,
        hfile: ULONG_PTR,
        pguidvendor: Option<*const windows_core::GUID>,
        metadataoptions: WICDecodeOptions,
    ) -> windows_core::Result<IWICBitmapDecoder> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateDecoderFromFileHandle)(
                windows_core::Interface::as_raw(self),
                hfile,
                pguidvendor.unwrap_or(core::mem::zeroed()) as _,
                metadataoptions,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateComponentInfo(
        &self,
        clsidcomponent: *const IID,
    ) -> windows_core::Result<IWICComponentInfo> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateComponentInfo)(
                windows_core::Interface::as_raw(self),
                clsidcomponent,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateDecoder(
        &self,
        guidcontainerformat: *const windows_core::GUID,
        pguidvendor: Option<*const windows_core::GUID>,
    ) -> windows_core::Result<IWICBitmapDecoder> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateDecoder)(
                windows_core::Interface::as_raw(self),
                guidcontainerformat,
                pguidvendor.unwrap_or(core::mem::zeroed()) as _,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateEncoder(
        &self,
        guidcontainerformat: *const windows_core::GUID,
        pguidvendor: Option<*const windows_core::GUID>,
    ) -> windows_core::Result<IWICBitmapEncoder> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateEncoder)(
                windows_core::Interface::as_raw(self),
                guidcontainerformat,
                pguidvendor.unwrap_or(core::mem::zeroed()) as _,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreatePalette(&self) -> windows_core::Result<IWICPalette> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreatePalette)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateFormatConverter(&self) -> windows_core::Result<IWICFormatConverter> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateFormatConverter)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateBitmapScaler(&self) -> windows_core::Result<IWICBitmapScaler> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateBitmapScaler)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateBitmapClipper(&self) -> windows_core::Result<IWICBitmapClipper> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateBitmapClipper)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateBitmapFlipRotator(&self) -> windows_core::Result<IWICBitmapFlipRotator> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateBitmapFlipRotator)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateStream(&self) -> windows_core::Result<IWICStream> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateStream)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateColorContext(&self) -> windows_core::Result<IWICColorContext> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateColorContext)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateColorTransformer(&self) -> windows_core::Result<IWICColorTransform> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateColorTransformer)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateBitmap(
        &self,
        uiwidth: UINT,
        uiheight: UINT,
        pixelformat: *const windows_core::GUID,
        option: WICBitmapCreateCacheOption,
    ) -> windows_core::Result<IWICBitmap> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateBitmap)(
                windows_core::Interface::as_raw(self),
                uiwidth,
                uiheight,
                pixelformat,
                option,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateBitmapFromSource<P0>(
        &self,
        pibitmapsource: P0,
        option: WICBitmapCreateCacheOption,
    ) -> windows_core::Result<IWICBitmap>
    where
        P0: windows_core::Param<IWICBitmapSource>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateBitmapFromSource)(
                windows_core::Interface::as_raw(self),
                pibitmapsource.param().abi(),
                option,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateBitmapFromSourceRect<P0>(
        &self,
        pibitmapsource: P0,
        x: UINT,
        y: UINT,
        width: UINT,
        height: UINT,
    ) -> windows_core::Result<IWICBitmap>
    where
        P0: windows_core::Param<IWICBitmapSource>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateBitmapFromSourceRect)(
                windows_core::Interface::as_raw(self),
                pibitmapsource.param().abi(),
                x,
                y,
                width,
                height,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateBitmapFromMemory(
        &self,
        uiwidth: UINT,
        uiheight: UINT,
        pixelformat: *const windows_core::GUID,
        cbstride: UINT,
        cbbuffersize: UINT,
        pbbuffer: *mut BYTE,
    ) -> windows_core::Result<IWICBitmap> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateBitmapFromMemory)(
                windows_core::Interface::as_raw(self),
                uiwidth,
                uiheight,
                pixelformat,
                cbstride,
                cbbuffersize,
                pbbuffer,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateBitmapFromHBITMAP(
        &self,
        hbitmap: HBITMAP,
        hpalette: Option<HPALETTE>,
        options: WICBitmapAlphaChannelOption,
    ) -> windows_core::Result<IWICBitmap> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateBitmapFromHBITMAP)(
                windows_core::Interface::as_raw(self),
                hbitmap,
                hpalette.unwrap_or(core::mem::zeroed()) as _,
                options,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateBitmapFromHICON(&self, hicon: HICON) -> windows_core::Result<IWICBitmap> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateBitmapFromHICON)(
                windows_core::Interface::as_raw(self),
                hicon,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateComponentEnumerator(
        &self,
        componenttypes: DWORD,
        options: DWORD,
    ) -> windows_core::Result<IEnumUnknown> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateComponentEnumerator)(
                windows_core::Interface::as_raw(self),
                componenttypes,
                options,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateFastMetadataEncoderFromDecoder<P0>(
        &self,
        pidecoder: P0,
    ) -> windows_core::Result<IWICFastMetadataEncoder>
    where
        P0: windows_core::Param<IWICBitmapDecoder>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateFastMetadataEncoderFromDecoder)(
                windows_core::Interface::as_raw(self),
                pidecoder.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateFastMetadataEncoderFromFrameDecode<P0>(
        &self,
        piframedecoder: P0,
    ) -> windows_core::Result<IWICFastMetadataEncoder>
    where
        P0: windows_core::Param<IWICBitmapFrameDecode>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateFastMetadataEncoderFromFrameDecode)(
                windows_core::Interface::as_raw(self),
                piframedecoder.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateQueryWriter(
        &self,
        guidmetadataformat: *const windows_core::GUID,
        pguidvendor: Option<*const windows_core::GUID>,
    ) -> windows_core::Result<IWICMetadataQueryWriter> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateQueryWriter)(
                windows_core::Interface::as_raw(self),
                guidmetadataformat,
                pguidvendor.unwrap_or(core::mem::zeroed()) as _,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn CreateQueryWriterFromReader<P0>(
        &self,
        piqueryreader: P0,
        pguidvendor: Option<*const windows_core::GUID>,
    ) -> windows_core::Result<IWICMetadataQueryWriter>
    where
        P0: windows_core::Param<IWICMetadataQueryReader>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateQueryWriterFromReader)(
                windows_core::Interface::as_raw(self),
                piqueryreader.param().abi(),
                pguidvendor.unwrap_or(core::mem::zeroed()) as _,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct IWICImagingFactory_Vtbl {
    pub base__: windows_core::IUnknown_Vtbl,
    pub CreateDecoderFromFilename: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        windows_core::PCWSTR,
        *const windows_core::GUID,
        DWORD,
        WICDecodeOptions,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateDecoderFromStream: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *const windows_core::GUID,
        WICDecodeOptions,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateDecoderFromFileHandle: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        ULONG_PTR,
        *const windows_core::GUID,
        WICDecodeOptions,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateComponentInfo: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *const IID,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateDecoder: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *const windows_core::GUID,
        *const windows_core::GUID,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateEncoder: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *const windows_core::GUID,
        *const windows_core::GUID,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreatePalette: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateFormatConverter: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateBitmapScaler: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateBitmapClipper: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateBitmapFlipRotator: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateStream: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateColorContext: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateColorTransformer: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateBitmap: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        UINT,
        UINT,
        *const windows_core::GUID,
        WICBitmapCreateCacheOption,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateBitmapFromSource: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        WICBitmapCreateCacheOption,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateBitmapFromSourceRect: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        UINT,
        UINT,
        UINT,
        UINT,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateBitmapFromMemory: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        UINT,
        UINT,
        *const windows_core::GUID,
        UINT,
        UINT,
        *mut BYTE,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateBitmapFromHBITMAP: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        HBITMAP,
        HPALETTE,
        WICBitmapAlphaChannelOption,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateBitmapFromHICON: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        HICON,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateComponentEnumerator: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        DWORD,
        DWORD,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateFastMetadataEncoderFromDecoder: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    )
        -> windows_core::HRESULT,
    pub CreateFastMetadataEncoderFromFrameDecode:
        unsafe extern "system" fn(
            *mut core::ffi::c_void,
            *mut core::ffi::c_void,
            *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT,
    pub CreateQueryWriter: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *const windows_core::GUID,
        *const windows_core::GUID,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateQueryWriterFromReader: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *const windows_core::GUID,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_interface!(
    IWICMetadataQueryReader,
    IWICMetadataQueryReader_Vtbl,
    0x30989668_e1c9_4597_b395_458eedb808df
);
windows_core::imp::interface_hierarchy!(IWICMetadataQueryReader, windows_core::IUnknown);
#[repr(C)]
pub struct IWICMetadataQueryReader_Vtbl {
    pub base__: windows_core::IUnknown_Vtbl,
    GetContainerFormat: usize,
    GetLocation: usize,
    GetMetadataByName: usize,
    GetEnumerator: usize,
}
windows_core::imp::define_interface!(
    IWICMetadataQueryWriter,
    IWICMetadataQueryWriter_Vtbl,
    0xa721791a_0def_4d06_bd91_2118bf1db10b
);
impl core::ops::Deref for IWICMetadataQueryWriter {
    type Target = IWICMetadataQueryReader;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(
    IWICMetadataQueryWriter,
    windows_core::IUnknown,
    IWICMetadataQueryReader
);
#[repr(C)]
pub struct IWICMetadataQueryWriter_Vtbl {
    pub base__: IWICMetadataQueryReader_Vtbl,
    SetMetadataByName: usize,
    RemoveMetadataByName: usize,
}
windows_core::imp::define_interface!(
    IWICPalette,
    IWICPalette_Vtbl,
    0x00000040_a8f2_4877_ba0a_fd2b6645fb94
);
windows_core::imp::interface_hierarchy!(IWICPalette, windows_core::IUnknown);
impl IWICPalette {
    pub unsafe fn InitializePredefined(
        &self,
        epalettetype: WICBitmapPaletteType,
        faddtransparentcolor: bool,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).InitializePredefined)(
                windows_core::Interface::as_raw(self),
                epalettetype,
                faddtransparentcolor.into(),
            )
        }
    }
    pub unsafe fn InitializeCustom(
        &self,
        pcolors: *mut WICColor,
        ccount: UINT,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).InitializeCustom)(
                windows_core::Interface::as_raw(self),
                pcolors,
                ccount,
            )
        }
    }
    pub unsafe fn InitializeFromBitmap<P0>(
        &self,
        pisurface: P0,
        ccount: UINT,
        faddtransparentcolor: bool,
    ) -> windows_core::HRESULT
    where
        P0: windows_core::Param<IWICBitmapSource>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).InitializeFromBitmap)(
                windows_core::Interface::as_raw(self),
                pisurface.param().abi(),
                ccount,
                faddtransparentcolor.into(),
            )
        }
    }
    pub unsafe fn InitializeFromPalette<P0>(&self, pipalette: P0) -> windows_core::HRESULT
    where
        P0: windows_core::Param<Self>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).InitializeFromPalette)(
                windows_core::Interface::as_raw(self),
                pipalette.param().abi(),
            )
        }
    }
    pub unsafe fn GetType(
        &self,
        pepalettetype: *mut WICBitmapPaletteType,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).GetType)(
                windows_core::Interface::as_raw(self),
                pepalettetype as _,
            )
        }
    }
    pub unsafe fn GetColorCount(&self, pccount: *mut UINT) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).GetColorCount)(
                windows_core::Interface::as_raw(self),
                pccount as _,
            )
        }
    }
    pub unsafe fn GetColors(
        &self,
        ccount: UINT,
        pcolors: *mut WICColor,
        pcactualcolors: *mut UINT,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).GetColors)(
                windows_core::Interface::as_raw(self),
                ccount,
                pcolors as _,
                pcactualcolors as _,
            )
        }
    }
    pub unsafe fn IsBlackWhite(
        &self,
        pfisblackwhite: *mut windows_core::BOOL,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).IsBlackWhite)(
                windows_core::Interface::as_raw(self),
                pfisblackwhite as _,
            )
        }
    }
    pub unsafe fn IsGrayscale(
        &self,
        pfisgrayscale: *mut windows_core::BOOL,
    ) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).IsGrayscale)(
                windows_core::Interface::as_raw(self),
                pfisgrayscale as _,
            )
        }
    }
    pub unsafe fn HasAlpha(&self, pfhasalpha: *mut windows_core::BOOL) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).HasAlpha)(
                windows_core::Interface::as_raw(self),
                pfhasalpha as _,
            )
        }
    }
}
#[repr(C)]
pub struct IWICPalette_Vtbl {
    pub base__: windows_core::IUnknown_Vtbl,
    pub InitializePredefined: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        WICBitmapPaletteType,
        windows_core::BOOL,
    ) -> windows_core::HRESULT,
    pub InitializeCustom: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut WICColor,
        UINT,
    ) -> windows_core::HRESULT,
    pub InitializeFromBitmap: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        UINT,
        windows_core::BOOL,
    ) -> windows_core::HRESULT,
    pub InitializeFromPalette: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetType: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut WICBitmapPaletteType,
    ) -> windows_core::HRESULT,
    pub GetColorCount:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut UINT) -> windows_core::HRESULT,
    pub GetColors: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        UINT,
        *mut WICColor,
        *mut UINT,
    ) -> windows_core::HRESULT,
    pub IsBlackWhite: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut windows_core::BOOL,
    ) -> windows_core::HRESULT,
    pub IsGrayscale: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut windows_core::BOOL,
    ) -> windows_core::HRESULT,
    pub HasAlpha: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut windows_core::BOOL,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_interface!(
    IWICStream,
    IWICStream_Vtbl,
    0x135ff860_22b7_4ddf_b0f6_218f4f299a43
);
impl core::ops::Deref for IWICStream {
    type Target = IStream;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
windows_core::imp::interface_hierarchy!(
    IWICStream,
    windows_core::IUnknown,
    ISequentialStream,
    IStream
);
#[repr(C)]
pub struct IWICStream_Vtbl {
    pub base__: IStream_Vtbl,
    InitializeFromIStream: usize,
    InitializeFromFilename: usize,
    InitializeFromMemory: usize,
    InitializeFromIStreamRegion: usize,
}
pub type LANGID = u16;
pub type LONG = i32;
pub type LPARAM = isize;
pub type LPBITMAPINFO = *mut BITMAPINFO;
pub type LPCRECT = *const RECT;
pub type LPDWORD = *mut u32;
pub type LPMONITORINFO = *mut MONITORINFO;
pub type LPMSG = *mut MSG;
pub type LPPOINT = *mut POINT;
pub type LPPROCESSENTRY32W = *mut PROCESSENTRY32W;
pub type LPRECT = *mut RECT;
pub type LPSECURITY_ATTRIBUTES = *mut SECURITY_ATTRIBUTES;
pub type LPVOID = *mut core::ffi::c_void;
pub type LRESULT = isize;
pub type LSTATUS = i32;
pub type MONITORENUMPROC = Option<
    unsafe extern "system" fn(
        param0: HMONITOR,
        param1: HDC,
        param2: LPRECT,
        param3: LPARAM,
    ) -> windows_core::BOOL,
>;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct MONITORINFO {
    pub cbSize: DWORD,
    pub rcMonitor: RECT,
    pub rcWork: RECT,
    pub dwFlags: DWORD,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MONITORINFOEXW {
    pub base: MONITORINFO,
    pub szDevice: [WCHAR; 32],
}
impl Default for MONITORINFOEXW {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MSG {
    pub hwnd: HWND,
    pub message: UINT,
    pub wParam: WPARAM,
    pub lParam: LPARAM,
    pub time: DWORD,
    pub pt: POINT,
}
impl Default for MSG {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C, packed(1))]
#[cfg(target_arch = "x86")]
#[derive(Clone, Copy)]
pub struct NOTIFYICONDATAW {
    pub cbSize: DWORD,
    pub hWnd: HWND,
    pub uID: UINT,
    pub uFlags: UINT,
    pub uCallbackMessage: UINT,
    pub hIcon: HICON,
    pub szTip: [WCHAR; 128],
    pub dwState: DWORD,
    pub dwStateMask: DWORD,
    pub szInfo: [WCHAR; 256],
    pub Anonymous: NOTIFYICONDATAW_0,
    pub szInfoTitle: [WCHAR; 64],
    pub dwInfoFlags: DWORD,
    pub guidItem: windows_core::GUID,
    pub hBalloonIcon: HICON,
}
#[cfg(target_arch = "x86")]
impl Default for NOTIFYICONDATAW {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C, packed(1))]
#[cfg(target_arch = "x86")]
#[derive(Clone, Copy)]
pub union NOTIFYICONDATAW_0 {
    pub uTimeout: UINT,
    pub uVersion: UINT,
}
#[cfg(target_arch = "x86")]
impl Default for NOTIFYICONDATAW_0 {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[cfg(any(
    target_arch = "aarch64",
    target_arch = "arm64ec",
    target_arch = "x86_64"
))]
#[derive(Clone, Copy)]
pub struct NOTIFYICONDATAW {
    pub cbSize: DWORD,
    pub hWnd: HWND,
    pub uID: UINT,
    pub uFlags: UINT,
    pub uCallbackMessage: UINT,
    pub hIcon: HICON,
    pub szTip: [WCHAR; 128],
    pub dwState: DWORD,
    pub dwStateMask: DWORD,
    pub szInfo: [WCHAR; 256],
    pub Anonymous: NOTIFYICONDATAW_0,
    pub szInfoTitle: [WCHAR; 64],
    pub dwInfoFlags: DWORD,
    pub guidItem: windows_core::GUID,
    pub hBalloonIcon: HICON,
}
#[cfg(any(
    target_arch = "aarch64",
    target_arch = "arm64ec",
    target_arch = "x86_64"
))]
impl Default for NOTIFYICONDATAW {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[cfg(any(
    target_arch = "aarch64",
    target_arch = "arm64ec",
    target_arch = "x86_64"
))]
#[derive(Clone, Copy)]
pub union NOTIFYICONDATAW_0 {
    pub uTimeout: UINT,
    pub uVersion: UINT,
}
#[cfg(any(
    target_arch = "aarch64",
    target_arch = "arm64ec",
    target_arch = "x86_64"
))]
impl Default for NOTIFYICONDATAW_0 {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
pub type PCRAWINPUTDEVICE = *const RAWINPUTDEVICE;
pub type PDWORD = *mut u32;
pub type PDWORD_PTR = *mut ULONG_PTR;
pub type PICONINFO = *mut ICONINFO;
pub type PNOTIFYICONDATAW = *mut NOTIFYICONDATAW;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct POINT {
    pub x: LONG,
    pub y: LONG,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PROCESSENTRY32W {
    pub dwSize: DWORD,
    pub cntUsage: DWORD,
    pub th32ProcessID: DWORD,
    pub th32DefaultHeapID: ULONG_PTR,
    pub th32ModuleID: DWORD,
    pub cntThreads: DWORD,
    pub th32ParentProcessID: DWORD,
    pub pcPriClassBase: LONG,
    pub dwFlags: DWORD,
    pub szExeFile: [WCHAR; 260],
}
impl Default for PROCESSENTRY32W {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
pub type PUINT = *mut u32;
pub type PVOID = *mut core::ffi::c_void;
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RAWHID {
    pub dwSizeHid: DWORD,
    pub dwCount: DWORD,
    pub bRawData: [BYTE; 1],
}
impl Default for RAWHID {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RAWINPUT {
    pub header: RAWINPUTHEADER,
    pub data: RAWINPUT_0,
}
impl Default for RAWINPUT {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub union RAWINPUT_0 {
    pub mouse: RAWMOUSE,
    pub keyboard: RAWKEYBOARD,
    pub hid: RAWHID,
}
impl Default for RAWINPUT_0 {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RAWINPUTDEVICE {
    pub usUsagePage: USHORT,
    pub usUsage: USHORT,
    pub dwFlags: DWORD,
    pub hwndTarget: HWND,
}
impl Default for RAWINPUTDEVICE {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RAWINPUTHEADER {
    pub dwType: DWORD,
    pub dwSize: DWORD,
    pub hDevice: HANDLE,
    pub wParam: WPARAM,
}
impl Default for RAWINPUTHEADER {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct RAWKEYBOARD {
    pub MakeCode: USHORT,
    pub Flags: USHORT,
    pub Reserved: USHORT,
    pub VKey: USHORT,
    pub Message: UINT,
    pub ExtraInformation: ULONG,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RAWMOUSE {
    pub usFlags: USHORT,
    pub Anonymous: RAWMOUSE_0,
    pub ulRawButtons: ULONG,
    pub lLastX: LONG,
    pub lLastY: LONG,
    pub ulExtraInformation: ULONG,
}
impl Default for RAWMOUSE {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub union RAWMOUSE_0 {
    pub ulButtons: ULONG,
    pub Anonymous: RAWMOUSE_0_0,
}
impl Default for RAWMOUSE_0 {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct RAWMOUSE_0_0 {
    pub usButtonFlags: USHORT,
    pub usButtonData: USHORT,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct RECT {
    pub left: LONG,
    pub top: LONG,
    pub right: LONG,
    pub bottom: LONG,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct RGBQUAD {
    pub rgbBlue: BYTE,
    pub rgbGreen: BYTE,
    pub rgbRed: BYTE,
    pub rgbReserved: BYTE,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SECURITY_ATTRIBUTES {
    pub nLength: DWORD,
    pub lpSecurityDescriptor: LPVOID,
    pub bInheritHandle: windows_core::BOOL,
}
impl Default for SECURITY_ATTRIBUTES {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
pub type SHORT = i16;
pub type TIMERPROC =
    Option<unsafe extern "system" fn(param0: HWND, param1: UINT, param2: UINT_PTR, param3: DWORD)>;
pub type UINT = u32;
pub type UINT_PTR = usize;
pub type ULONG = u32;
pub type ULONG_PTR = usize;
pub type USHORT = u16;
pub type WCHAR = u16;
pub type WICBitmapAlphaChannelOption = i32;
pub type WICBitmapCreateCacheOption = i32;
pub type WICBitmapDitherType = i32;
pub type WICBitmapInterpolationMode = i32;
pub type WICBitmapPaletteType = i32;
pub type WICColor = u32;
pub type WICDecodeOptions = i32;
pub type WICPixelFormatGUID = windows_core::GUID;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct WICRect {
    pub X: INT,
    pub Y: INT,
    pub Width: INT,
    pub Height: INT,
}
pub type WINEVENTPROC = Option<
    unsafe extern "system" fn(
        hwineventhook: HWINEVENTHOOK,
        event: DWORD,
        hwnd: HWND,
        idobject: LONG,
        idchild: LONG,
        ideventthread: DWORD,
        dwmseventtime: DWORD,
    ),
>;
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct WNDCLASSEXW {
    pub cbSize: UINT,
    pub style: UINT,
    pub lpfnWndProc: WNDPROC,
    pub cbClsExtra: i32,
    pub cbWndExtra: i32,
    pub hInstance: HINSTANCE,
    pub hIcon: HICON,
    pub hCursor: HCURSOR,
    pub hbrBackground: HBRUSH,
    pub lpszMenuName: windows_core::PCWSTR,
    pub lpszClassName: windows_core::PCWSTR,
    pub hIconSm: HICON,
}
impl Default for WNDCLASSEXW {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
pub type WNDPROC = Option<
    unsafe extern "system" fn(
        param0: HWND,
        param1: UINT,
        param2: WPARAM,
        param3: LPARAM,
    ) -> LRESULT,
>;
pub type WORD = u16;
pub type WPARAM = usize;
