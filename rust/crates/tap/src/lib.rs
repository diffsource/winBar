//! TaskbarTap.dll: XAML diagnostics TAP that TaskbarTweaker loads into explorer.exe through
//! `InitializeXamlDiagnosticsEx`. It fades or
//! re-tints the taskbar background, collapses tray parts, hides pinned-only buttons and folds
//! app stacks.
//!
//! Control: message-only window `proto::TAP_CLASS`; messages are listed in the `proto` crate.
//!
//! This code runs inside Explorer. A panic that crosses an `extern "system"` boundary would abort
//! Explorer, so every entry point runs through `guard`, which catches the panic, restores what it
//! can and leaves the DLL dormant until Explorer restarts.
// The output must stay TaskbarTap.dll: the updater and older releases expect that name.
#![allow(non_snake_case)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]

#[allow(
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    dead_code,
    unsafe_op_in_unsafe_fn,
    clippy::all,
    clippy::restriction
)]
mod bindings;
mod diag;
mod motion;
mod stacks;
mod xaml;

use bindings::Windows::Win32::*;
use core::ffi::c_void;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};
use windows_core::{GUID, HRESULT, IUnknown, IUnknownImpl, Interface, PCWSTR, Ref, implement};

const S_OK: HRESULT = HRESULT(0);
const S_FALSE: HRESULT = HRESULT(1);
const E_FAIL: HRESULT = HRESULT(0x80004005_u32 as i32);
const E_NOINTERFACE: HRESULT = HRESULT(0x80004002_u32 as i32);
const E_POINTER: HRESULT = HRESULT(0x80004003_u32 as i32);

static DORMANT: AtomicBool = AtomicBool::new(false);
static CONTROL_WINDOW: AtomicIsize = AtomicIsize::new(0);

/// Runs `f` unless the DLL went dormant. A panic makes the DLL dormant and returns `fallback`.
pub(crate) fn guard<R>(fallback: R, f: impl FnOnce() -> R) -> R {
    if DORMANT.load(Ordering::Acquire) {
        return fallback;
    }
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(value) => value,
        Err(payload) => {
            // Dropping the payload could panic again; leaking a few bytes is the safe choice.
            core::mem::forget(payload);
            if !DORMANT.swap(true, Ordering::AcqRel) {
                let _ = catch_unwind(xaml::restore_all);
            }
            fallback
        }
    }
}

/// Locks a mutex even after a caught panic poisoned it: the data is plain configuration.
pub(crate) fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

pub(crate) fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}

fn class_window_exists(class: &str) -> bool {
    let class = wide(class);
    !unsafe {
        FindWindowExW(
            HWND_MESSAGE,
            core::ptr::null_mut(),
            PCWSTR(class.as_ptr()),
            PCWSTR::null(),
        )
    }
    .is_null()
}

/// Keeps the DLL mapped for the life of Explorer: XAML holds callbacks into it.
fn pin_module() {
    let mut module: HMODULE = core::ptr::null_mut();
    let address = DllGetClassObject as *const () as *const u16;
    unsafe {
        let _ = GetModuleHandleExW(
            (GET_MODULE_HANDLE_EX_FLAG_PIN | GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS) as u32,
            PCWSTR(address),
            &mut module,
        );
    }
}

/// Our own interface pointers, handed to the thread that registers the tree callback.
struct SendCom<T>(T);
// SAFETY: XAML diagnostics expects these pointers to be used from its worker threads, as the
// C++ helper does with the same (non-agile) objects.
unsafe impl<T> Send for SendCom<T> {}
unsafe impl<T> Sync for SendCom<T> {}

#[implement(IObjectWithSite, IVisualTreeServiceCallback2, Agile = false)]
struct Tap {
    site: Mutex<Option<SendCom<(IUnknown, IXamlDiagnostics)>>>,
}

impl IObjectWithSite_Impl for Tap_Impl {
    fn SetSite(&self, site: Ref<IUnknown>) -> HRESULT {
        guard(E_FAIL, || {
            *lock(&self.site) = None;
            let Some(site) = site.as_ref() else {
                return S_OK;
            };
            let (Ok(diag), Ok(tree)) = (
                site.cast::<IXamlDiagnostics>(),
                site.cast::<IVisualTreeService3>(),
            ) else {
                return E_NOINTERFACE;
            };
            *lock(&self.site) = Some(SendCom((site.clone(), diag)));
            // An older C++ helper (or this DLL from an earlier injection) already drives this Explorer.
            // A second set of tree callbacks would apply every effect twice.
            if proto::LEGACY_TAP_CLASSES
                .iter()
                .chain([&proto::TAP_CLASS])
                .any(|class| class_window_exists(class))
            {
                return S_OK;
            }
            if !create_control_window() {
                return E_FAIL;
            }
            let callback = SendCom((
                tree,
                self.to_object()
                    .to_interface::<IVisualTreeServiceCallback2>(),
            ));
            // AdviseVisualTreeChange walks the tree on the UI thread and waits for it: calling it here would deadlock.
            diag::reset_advised();
            std::thread::spawn(move || {
                guard((), || {
                    let SendCom((tree, callback)) = &callback;
                    let result = unsafe { tree.AdviseVisualTreeChange(callback) };
                    diag::set_advised(result);
                });
            });
            S_OK
        })
    }

    fn GetSite(&self, iid: *const GUID, out: *mut *mut c_void) -> windows_core::Result<()> {
        guard(Err(E_FAIL.into()), || {
            if out.is_null() || iid.is_null() {
                return Err(E_POINTER.into());
            }
            unsafe { *out = core::ptr::null_mut() };
            match lock(&self.site).as_ref() {
                Some(SendCom((site, _))) => unsafe { site.query(iid, out).ok() },
                None => Err(E_FAIL.into()),
            }
        })
    }
}

impl IVisualTreeServiceCallback_Impl for Tap_Impl {
    fn OnVisualTreeChange(
        &self,
        _: &ParentChildRelation,
        element: &VisualElement,
        mutation: VisualMutationType,
    ) -> HRESULT {
        guard(S_OK, || {
            if mutation == Remove {
                xaml::on_removed(element.Handle);
            } else {
                // Clone, then release the lock: XAML calls below may re-enter this object.
                let diag = lock(&self.site).as_ref().map(|site| site.0.1.clone());
                if let Some(diag) = diag {
                    xaml::on_added(&diag, element);
                }
            }
            S_OK
        })
    }
}

impl IVisualTreeServiceCallback2_Impl for Tap_Impl {
    fn OnElementStateChanged(
        &self,
        _: InstanceHandle,
        _: VisualElementState,
        _: &PCWSTR,
    ) -> HRESULT {
        S_OK
    }
}

#[implement(IClassFactory)]
struct Factory;

impl IClassFactory_Impl for Factory_Impl {
    fn CreateInstance(
        &self,
        outer: Ref<IUnknown>,
        iid: *const GUID,
        out: *mut *mut c_void,
    ) -> windows_core::Result<()> {
        guard(Err(E_FAIL.into()), || {
            if out.is_null() || iid.is_null() {
                return Err(E_POINTER.into());
            }
            unsafe { *out = core::ptr::null_mut() };
            if outer.is_some() {
                return Err(CLASS_E_NOAGGREGATION.into());
            }
            let tap: IUnknown = Tap {
                site: Mutex::new(None),
            }
            .into();
            unsafe { tap.query(iid, out).ok() }
        })
    }

    fn LockServer(&self, _: windows_core::BOOL) -> HRESULT {
        S_OK
    }
}

fn create_control_window() -> bool {
    if CONTROL_WINDOW.load(Ordering::Acquire) != 0 {
        return true;
    }
    let class = wide(proto::TAP_CLASS);
    let mut instance: HMODULE = core::ptr::null_mut();
    unsafe {
        let _ = GetModuleHandleExW(
            (GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT)
                as u32,
            PCWSTR(window_proc as *const () as *const u16),
            &mut instance,
        );
        let wc = WNDCLASSW {
            lpfnWndProc: Some(window_proc),
            hInstance: instance,
            lpszClassName: PCWSTR(class.as_ptr()),
            ..Default::default()
        };
        RegisterClassW(&wc);
        let window = CreateWindowExW(
            0,
            PCWSTR(class.as_ptr()),
            PCWSTR::null(),
            0,
            0,
            0,
            0,
            0,
            HWND_MESSAGE,
            core::ptr::null_mut(),
            instance,
            core::ptr::null_mut(),
        );
        CONTROL_WINDOW.store(window as isize, Ordering::Release);
        !window.is_null()
    }
}

unsafe extern "system" fn window_proc(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    // Must stay outside `guard`: if a callback panicked, the dormant state is the diagnostic.
    if message == proto::MSG_DIAG {
        return diag::read(w, DORMANT.load(Ordering::Acquire));
    }
    let handled = guard(None, || xaml::on_message(message, w, l));
    match handled {
        Some(result) => result,
        None => unsafe { DefWindowProcW(window, message, w, l) },
    }
}

/// # Safety
/// COM export: `out` must be writable; `clsid` and `iid` must be valid or null.
#[unsafe(no_mangle)]
pub unsafe extern "system" fn DllGetClassObject(
    clsid: *const GUID,
    iid: *const GUID,
    out: *mut *mut c_void,
) -> HRESULT {
    guard(E_FAIL, || {
        if out.is_null() || clsid.is_null() || iid.is_null() {
            return E_POINTER;
        }
        unsafe { *out = core::ptr::null_mut() };
        if unsafe { *clsid } != GUID::from_u128(proto::TAP_CLSID) {
            return CLASS_E_CLASSNOTAVAILABLE;
        }
        pin_module();
        let factory: IUnknown = Factory.into();
        unsafe { factory.query(iid, out) }
    })
}

/// Never unload: XAML keeps callbacks into this DLL until Explorer exits.
#[unsafe(no_mangle)]
pub extern "system" fn DllCanUnloadNow() -> HRESULT {
    S_FALSE
}
