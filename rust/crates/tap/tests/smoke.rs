//! Loads the built TaskbarTap.dll in this test process (not Explorer) and walks the COM
//! entry points Explorer uses: DllGetClassObject, IClassFactory, IObjectWithSite.

use core::ffi::c_void;
use windows_core::{GUID, HRESULT};

windows_core::link!("kernel32.dll" "system" fn LoadLibraryW(name: *const u16) -> *mut c_void);
windows_core::link!("kernel32.dll" "system" fn GetProcAddress(module: *mut c_void, name: *const u8) -> *mut c_void);

const IID_ICLASSFACTORY: GUID = GUID::from_u128(0x00000001_0000_0000_C000_000000000046);
const IID_IOBJECTWITHSITE: GUID = GUID::from_u128(0xFC4801A3_2BA9_11CF_A229_00AA003D7352);
const S_OK: HRESULT = HRESULT(0);
const S_FALSE: HRESULT = HRESULT(1);
const E_NOINTERFACE: HRESULT = HRESULT(0x8000_4002_u32 as i32);
const E_FAIL: HRESULT = HRESULT(0x8000_4005_u32 as i32);
const CLASS_E_NOAGGREGATION: HRESULT = HRESULT(0x8004_0110_u32 as i32);
const CLASS_E_CLASSNOTAVAILABLE: HRESULT = HRESULT(0x8004_0111_u32 as i32);

type GetClassObject =
    unsafe extern "system" fn(*const GUID, *const GUID, *mut *mut c_void) -> HRESULT;
type CanUnloadNow = unsafe extern "system" fn() -> HRESULT;

/// Slot `index` of a COM object's vtable.
unsafe fn slot<T: Copy>(object: *mut c_void, index: usize) -> T {
    unsafe {
        let table = *(object as *const *const usize);
        core::mem::transmute_copy(&*table.add(index))
    }
}

unsafe fn release(object: *mut c_void) {
    unsafe { slot::<unsafe extern "system" fn(*mut c_void) -> u32>(object, 2)(object) };
}

#[test]
fn com_entry_points_behave() {
    let dll = std::env::current_exe()
        .ok()
        .and_then(|p| Some(p.parent()?.parent()?.join("TaskbarTap.dll")))
        .expect("test path");
    assert!(dll.is_file(), "build the DLL first: {}", dll.display());
    let path: Vec<u16> = dll
        .as_os_str()
        .to_string_lossy()
        .encode_utf16()
        .chain(Some(0))
        .collect();
    unsafe {
        let module = LoadLibraryW(path.as_ptr());
        assert!(!module.is_null());
        let get: GetClassObject =
            core::mem::transmute(GetProcAddress(module, c"DllGetClassObject".as_ptr().cast()));
        let unload: CanUnloadNow =
            core::mem::transmute(GetProcAddress(module, c"DllCanUnloadNow".as_ptr().cast()));
        assert_eq!(unload(), S_FALSE, "the DLL must never unload");

        let mut factory = core::ptr::null_mut();
        assert_eq!(
            get(&IID_IOBJECTWITHSITE, &IID_ICLASSFACTORY, &mut factory),
            CLASS_E_CLASSNOTAVAILABLE
        );
        let clsid = GUID::from_u128(proto::TAP_CLSID);
        assert_eq!(get(&clsid, &IID_ICLASSFACTORY, &mut factory), S_OK);
        assert!(!factory.is_null());

        type Create = unsafe extern "system" fn(
            *mut c_void,
            *mut c_void,
            *const GUID,
            *mut *mut c_void,
        ) -> HRESULT;
        let create: Create = slot(factory, 3);
        let mut tap = core::ptr::null_mut();
        assert_eq!(
            create(factory, factory, &IID_IOBJECTWITHSITE, &mut tap),
            CLASS_E_NOAGGREGATION
        );
        assert_eq!(
            create(
                factory,
                core::ptr::null_mut(),
                &IID_IOBJECTWITHSITE,
                &mut tap
            ),
            S_OK
        );
        assert!(!tap.is_null());

        type SetSite = unsafe extern "system" fn(*mut c_void, *mut c_void) -> HRESULT;
        type GetSite =
            unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> HRESULT;
        let (set_site, get_site): (SetSite, GetSite) = (slot(tap, 3), slot(tap, 4));
        // A site without XAML diagnostics is refused and leaves nothing behind.
        assert_eq!(set_site(tap, factory), E_NOINTERFACE);
        let mut site = core::ptr::null_mut();
        assert_eq!(get_site(tap, &IID_ICLASSFACTORY, &mut site), E_FAIL);
        assert_eq!(set_site(tap, core::ptr::null_mut()), S_OK);

        release(tap);
        release(factory);
    }
}
