pub mod Windows {
    pub mod Foundation {
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, PartialEq)]
        pub struct Point {
            pub x: f32,
            pub y: f32,
        }
        impl windows_core::imp::TypeKind for Point {
            type TypeKind = windows_core::imp::CopyType;
        }
        impl windows_core::RuntimeType for Point {
            const SIGNATURE: windows_core::imp::ConstBuffer =
                windows_core::imp::ConstBuffer::from_slice(
                    b"struct(Windows.Foundation.Point;f4;f4)",
                );
            const NAME: windows_core::imp::ConstBuffer =
                windows_core::imp::ConstBuffer::from_slice(b"Windows.Foundation.Point");
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, PartialEq)]
        pub struct Rect {
            pub x: f32,
            pub y: f32,
            pub width: f32,
            pub height: f32,
        }
        impl windows_core::imp::TypeKind for Rect {
            type TypeKind = windows_core::imp::CopyType;
        }
        impl windows_core::RuntimeType for Rect {
            const SIGNATURE: windows_core::imp::ConstBuffer =
                windows_core::imp::ConstBuffer::from_slice(
                    b"struct(Windows.Foundation.Rect;f4;f4;f4;f4)",
                );
            const NAME: windows_core::imp::ConstBuffer =
                windows_core::imp::ConstBuffer::from_slice(b"Windows.Foundation.Rect");
        }
    }
    pub mod Storage {
        pub mod Streams {
            windows_core::imp::define_winrt_interface!(
                IBuffer,
                IBuffer_Vtbl,
                0x905a0fe0_bc53_11df_8c49_001e4fc686da
            );
            windows_core::imp::interface_hierarchy!(
                IBuffer,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            impl IBuffer {
                pub fn Length(&self) -> windows_core::Result<u32> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).Length)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn SetLength(&self, value: u32) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetLength)(
                            windows_core::Interface::as_raw(self),
                            value,
                        )
                        .ok()
                    }
                }
            }
            #[repr(C)]
            pub struct IBuffer_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                Capacity: usize,
                pub Length: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut u32,
                ) -> windows_core::HRESULT,
                pub SetLength:
                    unsafe extern "system" fn(*mut core::ffi::c_void, u32) -> windows_core::HRESULT,
            }
        }
    }
    pub mod System {
        #[repr(transparent)]
        #[derive(Clone, Debug, Eq, PartialEq)]
        pub struct DispatcherQueue(windows_core::IUnknown);
        windows_core::imp::interface_hierarchy!(
            DispatcherQueue,
            windows_core::IUnknown,
            windows_core::IInspectable
        );
        impl DispatcherQueue {
            pub fn GetForCurrentThread() -> windows_core::Result<Self> {
                Self::IDispatcherQueueStatics(|this| unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(this).GetForCurrentThread)(
                        windows_core::Interface::as_raw(this),
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                })
            }
            fn IDispatcherQueueStatics<
                R,
                F: FnOnce(&IDispatcherQueueStatics) -> windows_core::Result<R>,
            >(
                callback: F,
            ) -> windows_core::Result<R> {
                static SHARED: windows_core::imp::FactoryCache<
                    DispatcherQueue,
                    IDispatcherQueueStatics,
                > = windows_core::imp::FactoryCache::new();
                SHARED.call(callback)
            }
        }
        impl windows_core::RuntimeType for DispatcherQueue {
            const SIGNATURE: windows_core::imp::ConstBuffer =
                windows_core::imp::ConstBuffer::for_class::<Self, IDispatcherQueue>();
        }
        unsafe impl windows_core::Interface for DispatcherQueue {
            type Vtable = <IDispatcherQueue as windows_core::Interface>::Vtable;
            const IID: windows_core::GUID = <IDispatcherQueue as windows_core::Interface>::IID;
            const INSPECTABLE: bool = true;
        }
        impl core::ops::Deref for DispatcherQueue {
            type Target = IDispatcherQueue;
            fn deref(&self) -> &Self::Target {
                unsafe { core::mem::transmute(self) }
            }
        }
        impl windows_core::RuntimeName for DispatcherQueue {
            const NAME: &'static str = "Windows.System.DispatcherQueue";
        }
        unsafe impl Send for DispatcherQueue {}
        unsafe impl Sync for DispatcherQueue {}
        windows_core::imp::define_interface!(
            DispatcherQueueHandler,
            DispatcherQueueHandler_Vtbl,
            0xdfa2dc9c_1a2d_4917_98f2_939af1d6e0c8
        );
        impl windows_core::RuntimeType for DispatcherQueueHandler {
            const SIGNATURE: windows_core::imp::ConstBuffer =
                windows_core::imp::ConstBuffer::for_interface::<Self>();
        }
        impl DispatcherQueueHandler {
            pub fn new<F: Fn() + Send + Sync + 'static>(invoke: F) -> Self {
                let com = windows_core::imp::DelegateBox::<Self, F>::new(
                    &DispatcherQueueHandlerBox::<F>::VTABLE,
                    invoke,
                );
                unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
            }
        }
        #[repr(C)]
        pub struct DispatcherQueueHandler_Vtbl {
            base__: windows_core::IUnknown_Vtbl,
            Invoke:
                unsafe extern "system" fn(this: *mut core::ffi::c_void) -> windows_core::HRESULT,
        }
        struct DispatcherQueueHandlerBox<F: Fn() + Send + Sync + 'static>(
            core::marker::PhantomData<(fn() -> F,)>,
        );
        impl<F: Fn() + Send + Sync + 'static> DispatcherQueueHandlerBox<F> {
            const VTABLE: DispatcherQueueHandler_Vtbl = DispatcherQueueHandler_Vtbl {
                base__: windows_core::IUnknown_Vtbl {
                    QueryInterface:
                        windows_core::imp::DelegateBox::<DispatcherQueueHandler, F>::QueryInterface,
                    AddRef: windows_core::imp::DelegateBox::<DispatcherQueueHandler, F>::AddRef,
                    Release: windows_core::imp::DelegateBox::<DispatcherQueueHandler, F>::Release,
                },
                Invoke: Self::Invoke,
            };
            unsafe extern "system" fn Invoke(
                this: *mut core::ffi::c_void,
            ) -> windows_core::HRESULT {
                unsafe {
                    let this = &*(this as *mut *mut core::ffi::c_void
                        as *mut windows_core::imp::DelegateBox<DispatcherQueueHandler, F>);
                    (this.invoke)();
                    windows_core::HRESULT(0)
                }
            }
        }
        windows_core::imp::define_winrt_interface!(
            IDispatcherQueue,
            IDispatcherQueue_Vtbl,
            0x603e88e4_a338_4ffe_a457_a5cfb9ceb899
        );
        impl IDispatcherQueue {
            pub fn TryEnqueue<P0>(&self, callback: P0) -> windows_core::Result<bool>
            where
                P0: windows_core::Param<DispatcherQueueHandler>,
            {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).TryEnqueue)(
                        windows_core::Interface::as_raw(self),
                        callback.param().abi(),
                        &mut result__,
                    )
                    .map(|| result__)
                }
            }
        }
        #[repr(C)]
        pub struct IDispatcherQueue_Vtbl {
            pub base__: windows_core::IInspectable_Vtbl,
            CreateTimer: usize,
            pub TryEnqueue: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *mut core::ffi::c_void,
                *mut bool,
            ) -> windows_core::HRESULT,
        }
        windows_core::imp::define_winrt_interface!(
            IDispatcherQueueStatics,
            IDispatcherQueueStatics_Vtbl,
            0xa96d83d7_9371_4517_9245_d0824ac12c74
        );
        #[repr(C)]
        pub struct IDispatcherQueueStatics_Vtbl {
            pub base__: windows_core::IInspectable_Vtbl,
            pub GetForCurrentThread: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *mut *mut core::ffi::c_void,
            )
                -> windows_core::HRESULT,
        }
    }
    pub mod UI {
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct Color {
            pub a: u8,
            pub r: u8,
            pub g: u8,
            pub b: u8,
        }
        impl windows_core::imp::TypeKind for Color {
            type TypeKind = windows_core::imp::CopyType;
        }
        impl windows_core::RuntimeType for Color {
            const SIGNATURE: windows_core::imp::ConstBuffer =
                windows_core::imp::ConstBuffer::from_slice(b"struct(Windows.UI.Color;u1;u1;u1;u1)");
            const NAME: windows_core::imp::ConstBuffer =
                windows_core::imp::ConstBuffer::from_slice(b"Windows.UI.Color");
        }
        pub mod Composition {
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct CompositionAnimation(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                CompositionAnimation,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            windows_core::imp::required_hierarchy!(CompositionAnimation, CompositionObject);
            impl windows_core::RuntimeType for CompositionAnimation {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, ICompositionAnimation>();
            }
            unsafe impl windows_core::Interface for CompositionAnimation {
                type Vtable = <ICompositionAnimation as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID =
                    <ICompositionAnimation as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for CompositionAnimation {
                type Target = ICompositionAnimation;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for CompositionAnimation {
                const NAME: &'static str = "Windows.UI.Composition.CompositionAnimation";
            }
            unsafe impl Send for CompositionAnimation {}
            unsafe impl Sync for CompositionAnimation {}
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct CompositionEasingFunction(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                CompositionEasingFunction,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            windows_core::imp::required_hierarchy!(CompositionEasingFunction, CompositionObject);
            impl windows_core::RuntimeType for CompositionEasingFunction {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, ICompositionEasingFunction>();
            }
            unsafe impl windows_core::Interface for CompositionEasingFunction {
                type Vtable = <ICompositionEasingFunction as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID =
                    <ICompositionEasingFunction as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for CompositionEasingFunction {
                type Target = ICompositionEasingFunction;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for CompositionEasingFunction {
                const NAME: &'static str = "Windows.UI.Composition.CompositionEasingFunction";
            }
            unsafe impl Send for CompositionEasingFunction {}
            unsafe impl Sync for CompositionEasingFunction {}
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct CompositionObject(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                CompositionObject,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            impl windows_core::RuntimeType for CompositionObject {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, ICompositionObject>();
            }
            unsafe impl windows_core::Interface for CompositionObject {
                type Vtable = <ICompositionObject as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID =
                    <ICompositionObject as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for CompositionObject {
                type Target = ICompositionObject;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for CompositionObject {
                const NAME: &'static str = "Windows.UI.Composition.CompositionObject";
            }
            unsafe impl Send for CompositionObject {}
            unsafe impl Sync for CompositionObject {}
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct CompositionPropertySet(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                CompositionPropertySet,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            windows_core::imp::required_hierarchy!(CompositionPropertySet, CompositionObject);
            impl windows_core::RuntimeType for CompositionPropertySet {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, ICompositionPropertySet>();
            }
            unsafe impl windows_core::Interface for CompositionPropertySet {
                type Vtable = <ICompositionPropertySet as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID =
                    <ICompositionPropertySet as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for CompositionPropertySet {
                type Target = ICompositionPropertySet;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for CompositionPropertySet {
                const NAME: &'static str = "Windows.UI.Composition.CompositionPropertySet";
            }
            unsafe impl Send for CompositionPropertySet {}
            unsafe impl Sync for CompositionPropertySet {}
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct Compositor(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                Compositor,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            impl windows_core::RuntimeType for Compositor {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, ICompositor>();
            }
            unsafe impl windows_core::Interface for Compositor {
                type Vtable = <ICompositor as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID = <ICompositor as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for Compositor {
                type Target = ICompositor;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for Compositor {
                const NAME: &'static str = "Windows.UI.Composition.Compositor";
            }
            unsafe impl Send for Compositor {}
            unsafe impl Sync for Compositor {}
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct CubicBezierEasingFunction(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                CubicBezierEasingFunction,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            windows_core::imp::required_hierarchy!(
                CubicBezierEasingFunction,
                CompositionEasingFunction,
                CompositionObject
            );
            impl windows_core::RuntimeType for CubicBezierEasingFunction {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, ICubicBezierEasingFunction>();
            }
            unsafe impl windows_core::Interface for CubicBezierEasingFunction {
                type Vtable = <ICubicBezierEasingFunction as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID =
                    <ICubicBezierEasingFunction as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for CubicBezierEasingFunction {
                type Target = ICubicBezierEasingFunction;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for CubicBezierEasingFunction {
                const NAME: &'static str = "Windows.UI.Composition.CubicBezierEasingFunction";
            }
            unsafe impl Send for CubicBezierEasingFunction {}
            unsafe impl Sync for CubicBezierEasingFunction {}
            windows_core::imp::define_winrt_interface!(
                ICompositionAnimation,
                ICompositionAnimation_Vtbl,
                0x464c4c2c_1caa_4061_9b40_e13fde1503ca
            );
            #[repr(C)]
            pub struct ICompositionAnimation_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
            }
            windows_core::imp::define_winrt_interface!(
                ICompositionEasingFunction,
                ICompositionEasingFunction_Vtbl,
                0x5145e356_bf79_4ea8_8cc2_6b5b472e6c9a
            );
            #[repr(C)]
            pub struct ICompositionEasingFunction_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
            }
            windows_core::imp::define_winrt_interface!(
                ICompositionObject,
                ICompositionObject_Vtbl,
                0xbcb4ad45_7609_4550_934f_16002a68fded
            );
            impl ICompositionObject {
                pub fn Compositor(&self) -> windows_core::Result<Compositor> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).Compositor)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
                pub fn Properties(&self) -> windows_core::Result<CompositionPropertySet> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).Properties)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
                pub fn StartAnimation<P1>(
                    &self,
                    propertyname: &str,
                    animation: P1,
                ) -> windows_core::Result<()>
                where
                    P1: windows_core::Param<CompositionAnimation>,
                {
                    unsafe {
                        (windows_core::Interface::vtable(self).StartAnimation)(
                            windows_core::Interface::as_raw(self),
                            core::mem::transmute_copy(&windows_core::HSTRING::from(propertyname)),
                            animation.param().abi(),
                        )
                        .ok()
                    }
                }
                pub fn StopAnimation(&self, propertyname: &str) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).StopAnimation)(
                            windows_core::Interface::as_raw(self),
                            core::mem::transmute_copy(&windows_core::HSTRING::from(propertyname)),
                        )
                        .ok()
                    }
                }
            }
            #[repr(C)]
            pub struct ICompositionObject_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub Compositor: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                Dispatcher: usize,
                pub Properties: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub StartAnimation: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                )
                    -> windows_core::HRESULT,
                pub StopAnimation: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                )
                    -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                ICompositionPropertySet,
                ICompositionPropertySet_Vtbl,
                0xc9d6d202_5f67_4453_9117_9eadd430d3c2
            );
            impl ICompositionPropertySet {
                pub fn InsertVector3(
                    &self,
                    propertyname: &str,
                    value: windows_numerics::Vector3,
                ) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).InsertVector3)(
                            windows_core::Interface::as_raw(self),
                            core::mem::transmute_copy(&windows_core::HSTRING::from(propertyname)),
                            value,
                        )
                        .ok()
                    }
                }
            }
            #[repr(C)]
            pub struct ICompositionPropertySet_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                InsertColor: usize,
                InsertMatrix3x2: usize,
                InsertMatrix4x4: usize,
                InsertQuaternion: usize,
                InsertScalar: usize,
                InsertVector2: usize,
                pub InsertVector3: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    windows_numerics::Vector3,
                )
                    -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                ICompositor,
                ICompositor_Vtbl,
                0xb403ca50_7f8c_4e83_985f_cc45060036d8
            );
            impl ICompositor {
                pub fn CreateCubicBezierEasingFunction(
                    &self,
                    controlpoint1: windows_numerics::Vector2,
                    controlpoint2: windows_numerics::Vector2,
                ) -> windows_core::Result<CubicBezierEasingFunction> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).CreateCubicBezierEasingFunction)(
                            windows_core::Interface::as_raw(self),
                            controlpoint1,
                            controlpoint2,
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
                pub fn CreateScalarKeyFrameAnimation(
                    &self,
                ) -> windows_core::Result<ScalarKeyFrameAnimation> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).CreateScalarKeyFrameAnimation)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
                pub fn CreateVector3KeyFrameAnimation(
                    &self,
                ) -> windows_core::Result<Vector3KeyFrameAnimation> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).CreateVector3KeyFrameAnimation)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
            }
            #[repr(C)]
            pub struct ICompositor_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                CreateColorKeyFrameAnimation: usize,
                CreateColorBrush: usize,
                CreateColorBrushWithColor: usize,
                CreateContainerVisual: usize,
                pub CreateCubicBezierEasingFunction:
                    unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        windows_numerics::Vector2,
                        windows_numerics::Vector2,
                        *mut *mut core::ffi::c_void,
                    ) -> windows_core::HRESULT,
                CreateEffectFactory: usize,
                CreateEffectFactoryWithProperties: usize,
                CreateExpressionAnimation: usize,
                CreateExpressionAnimationWithExpression: usize,
                CreateInsetClip: usize,
                CreateInsetClipWithInsets: usize,
                CreateLinearEasingFunction: usize,
                CreatePropertySet: usize,
                CreateQuaternionKeyFrameAnimation: usize,
                pub CreateScalarKeyFrameAnimation:
                    unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        *mut *mut core::ffi::c_void,
                    ) -> windows_core::HRESULT,
                CreateScopedBatch: usize,
                CreateSpriteVisual: usize,
                CreateSurfaceBrush: usize,
                CreateSurfaceBrushWithSurface: usize,
                CreateTargetForCurrentView: usize,
                CreateVector2KeyFrameAnimation: usize,
                pub CreateVector3KeyFrameAnimation:
                    unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        *mut *mut core::ffi::c_void,
                    ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                ICompositor4,
                ICompositor4_Vtbl,
                0xae47e78a_7910_4425_a482_a05b758adce9
            );
            impl ICompositor4 {
                pub fn CreateSpringVector3Animation(
                    &self,
                ) -> windows_core::Result<SpringVector3NaturalMotionAnimation> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).CreateSpringVector3Animation)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
            }
            #[repr(C)]
            pub struct ICompositor4_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                CreateColorGradientStop: usize,
                CreateColorGradientStopWithOffsetAndColor: usize,
                CreateLinearGradientBrush: usize,
                CreateSpringScalarAnimation: usize,
                CreateSpringVector2Animation: usize,
                pub CreateSpringVector3Animation:
                    unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        *mut *mut core::ffi::c_void,
                    ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                ICubicBezierEasingFunction,
                ICubicBezierEasingFunction_Vtbl,
                0x32350666_c1e8_44f9_96b8_c98acf0ae698
            );
            #[repr(C)]
            pub struct ICubicBezierEasingFunction_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
            }
            windows_core::imp::define_winrt_interface!(
                IKeyFrameAnimation,
                IKeyFrameAnimation_Vtbl,
                0x126e7f22_3ae9_4540_9a8a_deae8a4a4a84
            );
            impl IKeyFrameAnimation {
                pub fn Duration(&self) -> windows_core::Result<windows_time::TimeSpan> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).Duration)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn SetDuration(
                    &self,
                    value: windows_time::TimeSpan,
                ) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetDuration)(
                            windows_core::Interface::as_raw(self),
                            value,
                        )
                        .ok()
                    }
                }
            }
            #[repr(C)]
            pub struct IKeyFrameAnimation_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                DelayTime: usize,
                SetDelayTime: usize,
                pub Duration: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut windows_time::TimeSpan,
                ) -> windows_core::HRESULT,
                pub SetDuration: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    windows_time::TimeSpan,
                )
                    -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                INaturalMotionAnimation,
                INaturalMotionAnimation_Vtbl,
                0x438de12d_769b_4821_a949_284a6547e873
            );
            #[repr(C)]
            pub struct INaturalMotionAnimation_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
            }
            windows_core::imp::define_winrt_interface!(
                IScalarKeyFrameAnimation,
                IScalarKeyFrameAnimation_Vtbl,
                0xae288fa9_252c_4b95_a725_bf85e38000a1
            );
            impl IScalarKeyFrameAnimation {
                pub fn InsertKeyFrame(
                    &self,
                    normalizedprogresskey: f32,
                    value: f32,
                ) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).InsertKeyFrame)(
                            windows_core::Interface::as_raw(self),
                            normalizedprogresskey,
                            value,
                        )
                        .ok()
                    }
                }
                pub fn InsertKeyFrameWithEasingFunction<P2>(
                    &self,
                    normalizedprogresskey: f32,
                    value: f32,
                    easingfunction: P2,
                ) -> windows_core::Result<()>
                where
                    P2: windows_core::Param<CompositionEasingFunction>,
                {
                    unsafe {
                        (windows_core::Interface::vtable(self).InsertKeyFrameWithEasingFunction)(
                            windows_core::Interface::as_raw(self),
                            normalizedprogresskey,
                            value,
                            easingfunction.param().abi(),
                        )
                        .ok()
                    }
                }
            }
            #[repr(C)]
            pub struct IScalarKeyFrameAnimation_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub InsertKeyFrame: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    f32,
                    f32,
                )
                    -> windows_core::HRESULT,
                pub InsertKeyFrameWithEasingFunction:
                    unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        f32,
                        f32,
                        *mut core::ffi::c_void,
                    ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                ISpringVector3NaturalMotionAnimation,
                ISpringVector3NaturalMotionAnimation_Vtbl,
                0x6c8749df_d57b_4794_8e2d_cecb11e194e5
            );
            impl ISpringVector3NaturalMotionAnimation {
                pub fn DampingRatio(&self) -> windows_core::Result<f32> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).DampingRatio)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn SetDampingRatio(&self, value: f32) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetDampingRatio)(
                            windows_core::Interface::as_raw(self),
                            value,
                        )
                        .ok()
                    }
                }
                pub fn Period(&self) -> windows_core::Result<windows_time::TimeSpan> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).Period)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn SetPeriod(&self, value: windows_time::TimeSpan) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetPeriod)(
                            windows_core::Interface::as_raw(self),
                            value,
                        )
                        .ok()
                    }
                }
            }
            #[repr(C)]
            pub struct ISpringVector3NaturalMotionAnimation_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub DampingRatio: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut f32,
                )
                    -> windows_core::HRESULT,
                pub SetDampingRatio:
                    unsafe extern "system" fn(*mut core::ffi::c_void, f32) -> windows_core::HRESULT,
                pub Period: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut windows_time::TimeSpan,
                ) -> windows_core::HRESULT,
                pub SetPeriod: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    windows_time::TimeSpan,
                ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IVector3KeyFrameAnimation,
                IVector3KeyFrameAnimation_Vtbl,
                0xc8039daa_a281_43c2_a73d_b68e3c533c40
            );
            impl IVector3KeyFrameAnimation {
                pub fn InsertKeyFrame(
                    &self,
                    normalizedprogresskey: f32,
                    value: windows_numerics::Vector3,
                ) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).InsertKeyFrame)(
                            windows_core::Interface::as_raw(self),
                            normalizedprogresskey,
                            value,
                        )
                        .ok()
                    }
                }
                pub fn InsertKeyFrameWithEasingFunction<P2>(
                    &self,
                    normalizedprogresskey: f32,
                    value: windows_numerics::Vector3,
                    easingfunction: P2,
                ) -> windows_core::Result<()>
                where
                    P2: windows_core::Param<CompositionEasingFunction>,
                {
                    unsafe {
                        (windows_core::Interface::vtable(self).InsertKeyFrameWithEasingFunction)(
                            windows_core::Interface::as_raw(self),
                            normalizedprogresskey,
                            value,
                            easingfunction.param().abi(),
                        )
                        .ok()
                    }
                }
            }
            #[repr(C)]
            pub struct IVector3KeyFrameAnimation_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub InsertKeyFrame: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    f32,
                    windows_numerics::Vector3,
                )
                    -> windows_core::HRESULT,
                pub InsertKeyFrameWithEasingFunction:
                    unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        f32,
                        windows_numerics::Vector3,
                        *mut core::ffi::c_void,
                    ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IVector3NaturalMotionAnimation,
                IVector3NaturalMotionAnimation_Vtbl,
                0x9c17042c_e2ca_45ad_969e_4e78b7b9ad41
            );
            impl IVector3NaturalMotionAnimation {
                pub fn FinalValue(&self) -> windows_core::Result<windows_numerics::Vector3> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).FinalValue)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                        .and_then(
                            |r__: windows_reference::IReference<windows_numerics::Vector3>| {
                                r__.Value()
                            },
                        )
                    }
                }
                pub fn SetFinalValue(
                    &self,
                    value: Option<windows_numerics::Vector3>,
                ) -> windows_core::Result<()> {
                    let value__ = value.map(
                        <windows_reference::IReference<windows_numerics::Vector3> as From<_>>::from,
                    );
                    unsafe {
                        (windows_core::Interface::vtable(self).SetFinalValue)(
                            windows_core::Interface::as_raw(self),
                            windows_core::Param::param(value__.as_ref()).abi(),
                        )
                        .ok()
                    }
                }
            }
            #[repr(C)]
            pub struct IVector3NaturalMotionAnimation_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub FinalValue: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub SetFinalValue: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                )
                    -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IVisual,
                IVisual_Vtbl,
                0x117e202d_a859_4c89_873b_c2aa566788e3
            );
            impl IVisual {
                pub fn CenterPoint(&self) -> windows_core::Result<windows_numerics::Vector3> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).CenterPoint)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn SetCenterPoint(
                    &self,
                    value: windows_numerics::Vector3,
                ) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetCenterPoint)(
                            windows_core::Interface::as_raw(self),
                            value,
                        )
                        .ok()
                    }
                }
                pub fn Opacity(&self) -> windows_core::Result<f32> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).Opacity)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn SetOpacity(&self, value: f32) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetOpacity)(
                            windows_core::Interface::as_raw(self),
                            value,
                        )
                        .ok()
                    }
                }
                pub fn Scale(&self) -> windows_core::Result<windows_numerics::Vector3> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).Scale)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn SetScale(
                    &self,
                    value: windows_numerics::Vector3,
                ) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetScale)(
                            windows_core::Interface::as_raw(self),
                            value,
                        )
                        .ok()
                    }
                }
            }
            #[repr(C)]
            pub struct IVisual_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                AnchorPoint: usize,
                SetAnchorPoint: usize,
                BackfaceVisibility: usize,
                SetBackfaceVisibility: usize,
                BorderMode: usize,
                SetBorderMode: usize,
                pub CenterPoint: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut windows_numerics::Vector3,
                )
                    -> windows_core::HRESULT,
                pub SetCenterPoint: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    windows_numerics::Vector3,
                )
                    -> windows_core::HRESULT,
                Clip: usize,
                SetClip: usize,
                CompositeMode: usize,
                SetCompositeMode: usize,
                IsVisible: usize,
                SetIsVisible: usize,
                Offset: usize,
                SetOffset: usize,
                pub Opacity: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut f32,
                ) -> windows_core::HRESULT,
                pub SetOpacity:
                    unsafe extern "system" fn(*mut core::ffi::c_void, f32) -> windows_core::HRESULT,
                Orientation: usize,
                SetOrientation: usize,
                Parent: usize,
                RotationAngle: usize,
                SetRotationAngle: usize,
                RotationAngleInDegrees: usize,
                SetRotationAngleInDegrees: usize,
                RotationAxis: usize,
                SetRotationAxis: usize,
                pub Scale: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut windows_numerics::Vector3,
                ) -> windows_core::HRESULT,
                pub SetScale: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    windows_numerics::Vector3,
                ) -> windows_core::HRESULT,
            }
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct KeyFrameAnimation(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                KeyFrameAnimation,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            windows_core::imp::required_hierarchy!(
                KeyFrameAnimation,
                CompositionAnimation,
                CompositionObject
            );
            impl windows_core::RuntimeType for KeyFrameAnimation {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, IKeyFrameAnimation>();
            }
            unsafe impl windows_core::Interface for KeyFrameAnimation {
                type Vtable = <IKeyFrameAnimation as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID =
                    <IKeyFrameAnimation as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for KeyFrameAnimation {
                type Target = IKeyFrameAnimation;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for KeyFrameAnimation {
                const NAME: &'static str = "Windows.UI.Composition.KeyFrameAnimation";
            }
            unsafe impl Send for KeyFrameAnimation {}
            unsafe impl Sync for KeyFrameAnimation {}
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct NaturalMotionAnimation(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                NaturalMotionAnimation,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            windows_core::imp::required_hierarchy!(
                NaturalMotionAnimation,
                CompositionAnimation,
                CompositionObject
            );
            impl windows_core::RuntimeType for NaturalMotionAnimation {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, INaturalMotionAnimation>();
            }
            unsafe impl windows_core::Interface for NaturalMotionAnimation {
                type Vtable = <INaturalMotionAnimation as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID =
                    <INaturalMotionAnimation as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for NaturalMotionAnimation {
                type Target = INaturalMotionAnimation;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for NaturalMotionAnimation {
                const NAME: &'static str = "Windows.UI.Composition.NaturalMotionAnimation";
            }
            unsafe impl Send for NaturalMotionAnimation {}
            unsafe impl Sync for NaturalMotionAnimation {}
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct ScalarKeyFrameAnimation(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                ScalarKeyFrameAnimation,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            windows_core::imp::required_hierarchy!(
                ScalarKeyFrameAnimation,
                KeyFrameAnimation,
                CompositionAnimation,
                CompositionObject
            );
            impl windows_core::RuntimeType for ScalarKeyFrameAnimation {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, IScalarKeyFrameAnimation>();
            }
            unsafe impl windows_core::Interface for ScalarKeyFrameAnimation {
                type Vtable = <IScalarKeyFrameAnimation as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID =
                    <IScalarKeyFrameAnimation as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for ScalarKeyFrameAnimation {
                type Target = IScalarKeyFrameAnimation;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for ScalarKeyFrameAnimation {
                const NAME: &'static str = "Windows.UI.Composition.ScalarKeyFrameAnimation";
            }
            unsafe impl Send for ScalarKeyFrameAnimation {}
            unsafe impl Sync for ScalarKeyFrameAnimation {}
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct SpringVector3NaturalMotionAnimation(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                SpringVector3NaturalMotionAnimation,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            windows_core::imp::required_hierarchy!(
                SpringVector3NaturalMotionAnimation,
                Vector3NaturalMotionAnimation,
                NaturalMotionAnimation,
                CompositionAnimation,
                CompositionObject
            );
            impl windows_core::RuntimeType for SpringVector3NaturalMotionAnimation {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<
                        Self,
                        ISpringVector3NaturalMotionAnimation,
                    >();
            }
            unsafe impl windows_core::Interface for SpringVector3NaturalMotionAnimation {
                type Vtable =
                    <ISpringVector3NaturalMotionAnimation as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID =
                    <ISpringVector3NaturalMotionAnimation as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for SpringVector3NaturalMotionAnimation {
                type Target = ISpringVector3NaturalMotionAnimation;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for SpringVector3NaturalMotionAnimation {
                const NAME: &'static str =
                    "Windows.UI.Composition.SpringVector3NaturalMotionAnimation";
            }
            unsafe impl Send for SpringVector3NaturalMotionAnimation {}
            unsafe impl Sync for SpringVector3NaturalMotionAnimation {}
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct Vector3KeyFrameAnimation(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                Vector3KeyFrameAnimation,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            windows_core::imp::required_hierarchy!(
                Vector3KeyFrameAnimation,
                KeyFrameAnimation,
                CompositionAnimation,
                CompositionObject
            );
            impl windows_core::RuntimeType for Vector3KeyFrameAnimation {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, IVector3KeyFrameAnimation>();
            }
            unsafe impl windows_core::Interface for Vector3KeyFrameAnimation {
                type Vtable = <IVector3KeyFrameAnimation as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID =
                    <IVector3KeyFrameAnimation as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for Vector3KeyFrameAnimation {
                type Target = IVector3KeyFrameAnimation;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for Vector3KeyFrameAnimation {
                const NAME: &'static str = "Windows.UI.Composition.Vector3KeyFrameAnimation";
            }
            unsafe impl Send for Vector3KeyFrameAnimation {}
            unsafe impl Sync for Vector3KeyFrameAnimation {}
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct Vector3NaturalMotionAnimation(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                Vector3NaturalMotionAnimation,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            windows_core::imp::required_hierarchy!(
                Vector3NaturalMotionAnimation,
                NaturalMotionAnimation,
                CompositionAnimation,
                CompositionObject
            );
            impl windows_core::RuntimeType for Vector3NaturalMotionAnimation {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, IVector3NaturalMotionAnimation>(
                    );
            }
            unsafe impl windows_core::Interface for Vector3NaturalMotionAnimation {
                type Vtable = <IVector3NaturalMotionAnimation as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID =
                    <IVector3NaturalMotionAnimation as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for Vector3NaturalMotionAnimation {
                type Target = IVector3NaturalMotionAnimation;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for Vector3NaturalMotionAnimation {
                const NAME: &'static str = "Windows.UI.Composition.Vector3NaturalMotionAnimation";
            }
            unsafe impl Send for Vector3NaturalMotionAnimation {}
            unsafe impl Sync for Vector3NaturalMotionAnimation {}
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct Visual(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                Visual,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            windows_core::imp::required_hierarchy!(Visual, CompositionObject);
            impl windows_core::RuntimeType for Visual {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, IVisual>();
            }
            unsafe impl windows_core::Interface for Visual {
                type Vtable = <IVisual as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID = <IVisual as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for Visual {
                type Target = IVisual;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for Visual {
                const NAME: &'static str = "Windows.UI.Composition.Visual";
            }
            unsafe impl Send for Visual {}
            unsafe impl Sync for Visual {}
        }
        pub mod Input {
            windows_core::imp::define_winrt_interface!(
                IPointerPoint,
                IPointerPoint_Vtbl,
                0xe995317d_7296_42d9_8233_c5be73b74a4a
            );
            impl IPointerPoint {
                pub fn Position(&self) -> windows_core::Result<super::super::Foundation::Point> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).Position)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn Properties(&self) -> windows_core::Result<PointerPointProperties> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).Properties)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
            }
            #[repr(C)]
            pub struct IPointerPoint_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                PointerDevice: usize,
                pub Position: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut super::super::Foundation::Point,
                ) -> windows_core::HRESULT,
                RawPosition: usize,
                PointerId: usize,
                FrameId: usize,
                Timestamp: usize,
                IsInContact: usize,
                pub Properties: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IPointerPointProperties,
                IPointerPointProperties_Vtbl,
                0xc79d8a4b_c163_4ee7_803f_67ce79f9972d
            );
            impl IPointerPointProperties {
                pub fn IsLeftButtonPressed(&self) -> windows_core::Result<bool> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).IsLeftButtonPressed)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn IsRightButtonPressed(&self) -> windows_core::Result<bool> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).IsRightButtonPressed)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn MouseWheelDelta(&self) -> windows_core::Result<i32> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).MouseWheelDelta)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn IsHorizontalMouseWheel(&self) -> windows_core::Result<bool> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).IsHorizontalMouseWheel)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
            }
            #[repr(C)]
            pub struct IPointerPointProperties_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                Pressure: usize,
                IsInverted: usize,
                IsEraser: usize,
                Orientation: usize,
                XTilt: usize,
                YTilt: usize,
                Twist: usize,
                ContactRect: usize,
                ContactRectRaw: usize,
                TouchConfidence: usize,
                pub IsLeftButtonPressed: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut bool,
                )
                    -> windows_core::HRESULT,
                pub IsRightButtonPressed: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut bool,
                )
                    -> windows_core::HRESULT,
                IsMiddleButtonPressed: usize,
                pub MouseWheelDelta: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut i32,
                )
                    -> windows_core::HRESULT,
                pub IsHorizontalMouseWheel: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut bool,
                )
                    -> windows_core::HRESULT,
            }
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct PointerPoint(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                PointerPoint,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            impl windows_core::RuntimeType for PointerPoint {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, IPointerPoint>();
            }
            unsafe impl windows_core::Interface for PointerPoint {
                type Vtable = <IPointerPoint as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID = <IPointerPoint as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for PointerPoint {
                type Target = IPointerPoint;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for PointerPoint {
                const NAME: &'static str = "Windows.UI.Input.PointerPoint";
            }
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct PointerPointProperties(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                PointerPointProperties,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            impl windows_core::RuntimeType for PointerPointProperties {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, IPointerPointProperties>();
            }
            unsafe impl windows_core::Interface for PointerPointProperties {
                type Vtable = <IPointerPointProperties as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID =
                    <IPointerPointProperties as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for PointerPointProperties {
                type Target = IPointerPointProperties;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for PointerPointProperties {
                const NAME: &'static str = "Windows.UI.Input.PointerPointProperties";
            }
        }
        pub mod ViewManagement {
            windows_core::imp::define_winrt_interface!(
                IUISettings,
                IUISettings_Vtbl,
                0x85361600_1c63_4627_bcb1_3a89e0bc9c55
            );
            impl IUISettings {
                pub fn AnimationsEnabled(&self) -> windows_core::Result<bool> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).AnimationsEnabled)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
            }
            #[repr(C)]
            pub struct IUISettings_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                HandPreference: usize,
                CursorSize: usize,
                ScrollBarSize: usize,
                ScrollBarArrowSize: usize,
                ScrollBarThumbBoxSize: usize,
                MessageDuration: usize,
                pub AnimationsEnabled: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut bool,
                )
                    -> windows_core::HRESULT,
            }
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct UISettings(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                UISettings,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            impl windows_core::RuntimeType for UISettings {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, IUISettings>();
            }
            unsafe impl windows_core::Interface for UISettings {
                type Vtable = <IUISettings as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID = <IUISettings as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for UISettings {
                type Target = IUISettings;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for UISettings {
                const NAME: &'static str = "Windows.UI.ViewManagement.UISettings";
            }
            unsafe impl Send for UISettings {}
            unsafe impl Sync for UISettings {}
        }
        pub mod Xaml {
            #[repr(C)]
            #[derive(Clone, Copy, Debug, Default, PartialEq)]
            pub struct CornerRadius {
                pub top_left: f64,
                pub top_right: f64,
                pub bottom_right: f64,
                pub bottom_left: f64,
            }
            impl windows_core::imp::TypeKind for CornerRadius {
                type TypeKind = windows_core::imp::CopyType;
            }
            impl windows_core::RuntimeType for CornerRadius {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::from_slice(
                        b"struct(Windows.UI.Xaml.CornerRadius;f8;f8;f8;f8)",
                    );
                const NAME: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::from_slice(b"Windows.UI.Xaml.CornerRadius");
            }
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct DependencyObject(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                DependencyObject,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            impl windows_core::RuntimeType for DependencyObject {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, IDependencyObject>();
            }
            unsafe impl windows_core::Interface for DependencyObject {
                type Vtable = <IDependencyObject as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID = <IDependencyObject as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for DependencyObject {
                type Target = IDependencyObject;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for DependencyObject {
                const NAME: &'static str = "Windows.UI.Xaml.DependencyObject";
            }
            unsafe impl Send for DependencyObject {}
            unsafe impl Sync for DependencyObject {}
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct DependencyProperty(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                DependencyProperty,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            impl windows_core::RuntimeType for DependencyProperty {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, IDependencyProperty>();
            }
            unsafe impl windows_core::Interface for DependencyProperty {
                type Vtable = <IDependencyProperty as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID =
                    <IDependencyProperty as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for DependencyProperty {
                type Target = IDependencyProperty;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for DependencyProperty {
                const NAME: &'static str = "Windows.UI.Xaml.DependencyProperty";
            }
            unsafe impl Send for DependencyProperty {}
            unsafe impl Sync for DependencyProperty {}
            windows_core::imp::define_interface!(
                DependencyPropertyChangedCallback,
                DependencyPropertyChangedCallback_Vtbl,
                0x45883d16_27bf_4bc1_ac26_94c1601f3a49
            );
            impl windows_core::RuntimeType for DependencyPropertyChangedCallback {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_interface::<Self>();
            }
            impl DependencyPropertyChangedCallback {
                pub fn new<
                    F: Fn(
                            windows_core::Ref<DependencyObject>,
                            windows_core::Ref<DependencyProperty>,
                        ) + Send
                        + Sync
                        + 'static,
                >(
                    invoke: F,
                ) -> Self {
                    let com = windows_core::imp::DelegateBox::<Self, F>::new(
                        &DependencyPropertyChangedCallbackBox::<F>::VTABLE,
                        invoke,
                    );
                    unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
                }
            }
            #[repr(C)]
            pub struct DependencyPropertyChangedCallback_Vtbl {
                base__: windows_core::IUnknown_Vtbl,
                Invoke: unsafe extern "system" fn(
                    this: *mut core::ffi::c_void,
                    sender: *mut core::ffi::c_void,
                    dp: *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            }
            struct DependencyPropertyChangedCallbackBox<
                F: Fn(windows_core::Ref<DependencyObject>, windows_core::Ref<DependencyProperty>)
                    + Send
                    + Sync
                    + 'static,
            >(core::marker::PhantomData<(fn() -> F,)>);
            impl<
                F: Fn(windows_core::Ref<DependencyObject>, windows_core::Ref<DependencyProperty>)
                    + Send
                    + Sync
                    + 'static,
            > DependencyPropertyChangedCallbackBox<F>
            {
                const VTABLE: DependencyPropertyChangedCallback_Vtbl =
                    DependencyPropertyChangedCallback_Vtbl {
                        base__: windows_core::IUnknown_Vtbl {
                            QueryInterface: windows_core::imp::DelegateBox::<
                                DependencyPropertyChangedCallback,
                                F,
                            >::QueryInterface,
                            AddRef: windows_core::imp::DelegateBox::<
                                DependencyPropertyChangedCallback,
                                F,
                            >::AddRef,
                            Release: windows_core::imp::DelegateBox::<
                                DependencyPropertyChangedCallback,
                                F,
                            >::Release,
                        },
                        Invoke: Self::Invoke,
                    };
                unsafe extern "system" fn Invoke(
                    this: *mut core::ffi::c_void,
                    sender: *mut core::ffi::c_void,
                    dp: *mut core::ffi::c_void,
                ) -> windows_core::HRESULT {
                    unsafe {
                        let this = &*(this as *mut *mut core::ffi::c_void
                            as *mut windows_core::imp::DelegateBox<
                                DependencyPropertyChangedCallback,
                                F,
                            >);
                        (this.invoke)(
                            core::mem::transmute_copy(&sender),
                            core::mem::transmute_copy(&dp),
                        );
                        windows_core::HRESULT(0)
                    }
                }
            }
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct FrameworkElement(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                FrameworkElement,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            windows_core::imp::required_hierarchy!(FrameworkElement, UIElement, DependencyObject);
            impl windows_core::RuntimeType for FrameworkElement {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, IFrameworkElement>();
            }
            unsafe impl windows_core::Interface for FrameworkElement {
                type Vtable = <IFrameworkElement as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID = <IFrameworkElement as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for FrameworkElement {
                type Target = IFrameworkElement;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for FrameworkElement {
                const NAME: &'static str = "Windows.UI.Xaml.FrameworkElement";
            }
            unsafe impl Send for FrameworkElement {}
            unsafe impl Sync for FrameworkElement {}
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct HorizontalAlignment(pub i32);
            impl HorizontalAlignment {
                pub const Left: Self = Self(0);
                pub const Center: Self = Self(1);
                pub const Right: Self = Self(2);
                pub const Stretch: Self = Self(3);
            }
            impl windows_core::imp::TypeKind for HorizontalAlignment {
                type TypeKind = windows_core::imp::CopyType;
            }
            impl windows_core::RuntimeType for HorizontalAlignment {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::from_slice(
                        b"enum(Windows.UI.Xaml.HorizontalAlignment;i4)",
                    );
                const NAME: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::from_slice(
                        b"Windows.UI.Xaml.HorizontalAlignment",
                    );
            }
            windows_core::imp::define_winrt_interface!(
                IDependencyObject,
                IDependencyObject_Vtbl,
                0x5c526665_f60e_4912_af59_5fe0680f089d
            );
            #[repr(C)]
            pub struct IDependencyObject_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
            }
            windows_core::imp::define_winrt_interface!(
                IDependencyObject2,
                IDependencyObject2_Vtbl,
                0x29fed85d_3d22_43a1_add0_17027c08b212
            );
            impl IDependencyObject2 {
                pub fn RegisterPropertyChangedCallback<P0, P1>(
                    &self,
                    dp: P0,
                    callback: P1,
                ) -> windows_core::Result<i64>
                where
                    P0: windows_core::Param<DependencyProperty>,
                    P1: windows_core::Param<DependencyPropertyChangedCallback>,
                {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).RegisterPropertyChangedCallback)(
                            windows_core::Interface::as_raw(self),
                            dp.param().abi(),
                            callback.param().abi(),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
            }
            #[repr(C)]
            pub struct IDependencyObject2_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub RegisterPropertyChangedCallback:
                    unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        *mut core::ffi::c_void,
                        *mut core::ffi::c_void,
                        *mut i64,
                    ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IDependencyProperty,
                IDependencyProperty_Vtbl,
                0x85b13970_9bc4_4e96_acf1_30c8fd3d55c8
            );
            #[repr(C)]
            pub struct IDependencyProperty_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
            }
            windows_core::imp::define_winrt_interface!(
                IFrameworkElement,
                IFrameworkElement_Vtbl,
                0xa391d09b_4a99_4b7c_9d8d_6fa5d01f6fbf
            );
            impl IFrameworkElement {
                pub fn ActualWidth(&self) -> windows_core::Result<f64> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).ActualWidth)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn ActualHeight(&self) -> windows_core::Result<f64> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).ActualHeight)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn Width(&self) -> windows_core::Result<f64> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).Width)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn SetWidth(&self, value: f64) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetWidth)(
                            windows_core::Interface::as_raw(self),
                            value,
                        )
                        .ok()
                    }
                }
                pub fn Height(&self) -> windows_core::Result<f64> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).Height)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn SetHeight(&self, value: f64) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetHeight)(
                            windows_core::Interface::as_raw(self),
                            value,
                        )
                        .ok()
                    }
                }
                pub fn HorizontalAlignment(&self) -> windows_core::Result<HorizontalAlignment> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).HorizontalAlignment)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn SetHorizontalAlignment(
                    &self,
                    value: HorizontalAlignment,
                ) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetHorizontalAlignment)(
                            windows_core::Interface::as_raw(self),
                            value,
                        )
                        .ok()
                    }
                }
                pub fn VerticalAlignment(&self) -> windows_core::Result<VerticalAlignment> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).VerticalAlignment)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn SetVerticalAlignment(
                    &self,
                    value: VerticalAlignment,
                ) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetVerticalAlignment)(
                            windows_core::Interface::as_raw(self),
                            value,
                        )
                        .ok()
                    }
                }
                pub fn SizeChanged<F>(
                    &self,
                    handler: F,
                ) -> windows_core::Result<windows_core::EventRevoker>
                where
                    F: Fn(
                            windows_core::Ref<windows_core::IInspectable>,
                            windows_core::Ref<SizeChangedEventArgs>,
                        ) + Send
                        + Sync
                        + 'static,
                {
                    let handler: SizeChangedEventHandler = {
                        let com = windows_core::imp::DelegateBox::<SizeChangedEventHandler, F>::new(
                            &SizeChangedEventHandlerBox::<F>::VTABLE,
                            handler,
                        );
                        unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
                    };
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        let token__ = (windows_core::Interface::vtable(self).SizeChanged)(
                            windows_core::Interface::as_raw(self),
                            windows_core::Interface::as_raw(&handler),
                            &mut result__,
                        )
                        .map(|| result__)?;
                        Ok(windows_core::EventRevoker::new(
                            self.clone(),
                            token__,
                            windows_core::Interface::vtable(self).RemoveSizeChanged,
                        ))
                    }
                }
            }
            #[repr(C)]
            pub struct IFrameworkElement_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                Triggers: usize,
                Resources: usize,
                SetResources: usize,
                Tag: usize,
                SetTag: usize,
                Language: usize,
                SetLanguage: usize,
                pub ActualWidth: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut f64,
                )
                    -> windows_core::HRESULT,
                pub ActualHeight: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut f64,
                )
                    -> windows_core::HRESULT,
                pub Width: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut f64,
                ) -> windows_core::HRESULT,
                pub SetWidth:
                    unsafe extern "system" fn(*mut core::ffi::c_void, f64) -> windows_core::HRESULT,
                pub Height: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut f64,
                ) -> windows_core::HRESULT,
                pub SetHeight:
                    unsafe extern "system" fn(*mut core::ffi::c_void, f64) -> windows_core::HRESULT,
                MinWidth: usize,
                SetMinWidth: usize,
                MaxWidth: usize,
                SetMaxWidth: usize,
                MinHeight: usize,
                SetMinHeight: usize,
                MaxHeight: usize,
                SetMaxHeight: usize,
                pub HorizontalAlignment: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut HorizontalAlignment,
                )
                    -> windows_core::HRESULT,
                pub SetHorizontalAlignment: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    HorizontalAlignment,
                )
                    -> windows_core::HRESULT,
                pub VerticalAlignment: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut VerticalAlignment,
                )
                    -> windows_core::HRESULT,
                pub SetVerticalAlignment: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    VerticalAlignment,
                )
                    -> windows_core::HRESULT,
                Margin: usize,
                SetMargin: usize,
                Name: usize,
                SetName: usize,
                BaseUri: usize,
                DataContext: usize,
                SetDataContext: usize,
                Style: usize,
                SetStyle: usize,
                Parent: usize,
                FlowDirection: usize,
                SetFlowDirection: usize,
                Loaded: usize,
                RemoveLoaded: usize,
                Unloaded: usize,
                RemoveUnloaded: usize,
                pub SizeChanged: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    *mut i64,
                )
                    -> windows_core::HRESULT,
                pub RemoveSizeChanged:
                    unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IRoutedEvent,
                IRoutedEvent_Vtbl,
                0xa6b25818_43c1_4c70_865c_7bdd5a32e327
            );
            #[repr(C)]
            pub struct IRoutedEvent_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
            }
            windows_core::imp::define_winrt_interface!(
                IRoutedEventArgs,
                IRoutedEventArgs_Vtbl,
                0x5c985ac6_d802_4b38_a223_bf070c43fedf
            );
            #[repr(C)]
            pub struct IRoutedEventArgs_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
            }
            windows_core::imp::define_winrt_interface!(
                ISizeChangedEventArgs,
                ISizeChangedEventArgs_Vtbl,
                0xd5312e60_5cc1_42a1_920c_1af46be2f986
            );
            #[repr(C)]
            pub struct ISizeChangedEventArgs_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
            }
            windows_core::imp::define_winrt_interface!(
                IUIElement,
                IUIElement_Vtbl,
                0x676d0be9_b65c_41c6_ba40_58cf87f201c1
            );
            impl IUIElement {
                pub fn Opacity(&self) -> windows_core::Result<f64> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).Opacity)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn SetOpacity(&self, value: f64) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetOpacity)(
                            windows_core::Interface::as_raw(self),
                            value,
                        )
                        .ok()
                    }
                }
                pub fn IsHitTestVisible(&self) -> windows_core::Result<bool> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).IsHitTestVisible)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn SetIsHitTestVisible(&self, value: bool) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetIsHitTestVisible)(
                            windows_core::Interface::as_raw(self),
                            value,
                        )
                        .ok()
                    }
                }
                pub fn Visibility(&self) -> windows_core::Result<Visibility> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).Visibility)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| result__)
                    }
                }
                pub fn SetVisibility(&self, value: Visibility) -> windows_core::Result<()> {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetVisibility)(
                            windows_core::Interface::as_raw(self),
                            value,
                        )
                        .ok()
                    }
                }
                pub fn AddHandler<P0, P1>(
                    &self,
                    routedevent: P0,
                    handler: P1,
                    handledeventstoo: bool,
                ) -> windows_core::Result<()>
                where
                    P0: windows_core::Param<RoutedEvent>,
                    P1: windows_core::Param<windows_core::IInspectable>,
                {
                    unsafe {
                        (windows_core::Interface::vtable(self).AddHandler)(
                            windows_core::Interface::as_raw(self),
                            routedevent.param().abi(),
                            handler.param().abi(),
                            handledeventstoo,
                        )
                        .ok()
                    }
                }
                pub fn TransformToVisual<P0>(
                    &self,
                    visual: P0,
                ) -> windows_core::Result<Media::GeneralTransform>
                where
                    P0: windows_core::Param<UIElement>,
                {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).TransformToVisual)(
                            windows_core::Interface::as_raw(self),
                            visual.param().abi(),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
            }
            #[repr(C)]
            pub struct IUIElement_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                DesiredSize: usize,
                AllowDrop: usize,
                SetAllowDrop: usize,
                pub Opacity: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut f64,
                ) -> windows_core::HRESULT,
                pub SetOpacity:
                    unsafe extern "system" fn(*mut core::ffi::c_void, f64) -> windows_core::HRESULT,
                Clip: usize,
                SetClip: usize,
                RenderTransform: usize,
                SetRenderTransform: usize,
                Projection: usize,
                SetProjection: usize,
                RenderTransformOrigin: usize,
                SetRenderTransformOrigin: usize,
                pub IsHitTestVisible: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut bool,
                )
                    -> windows_core::HRESULT,
                pub SetIsHitTestVisible: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    bool,
                )
                    -> windows_core::HRESULT,
                pub Visibility: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut Visibility,
                ) -> windows_core::HRESULT,
                pub SetVisibility: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    Visibility,
                )
                    -> windows_core::HRESULT,
                RenderSize: usize,
                UseLayoutRounding: usize,
                SetUseLayoutRounding: usize,
                Transitions: usize,
                SetTransitions: usize,
                CacheMode: usize,
                SetCacheMode: usize,
                IsTapEnabled: usize,
                SetIsTapEnabled: usize,
                IsDoubleTapEnabled: usize,
                SetIsDoubleTapEnabled: usize,
                IsRightTapEnabled: usize,
                SetIsRightTapEnabled: usize,
                IsHoldingEnabled: usize,
                SetIsHoldingEnabled: usize,
                ManipulationMode: usize,
                SetManipulationMode: usize,
                PointerCaptures: usize,
                KeyUp: usize,
                RemoveKeyUp: usize,
                KeyDown: usize,
                RemoveKeyDown: usize,
                GotFocus: usize,
                RemoveGotFocus: usize,
                LostFocus: usize,
                RemoveLostFocus: usize,
                DragEnter: usize,
                RemoveDragEnter: usize,
                DragLeave: usize,
                RemoveDragLeave: usize,
                DragOver: usize,
                RemoveDragOver: usize,
                Drop: usize,
                RemoveDrop: usize,
                PointerPressed: usize,
                RemovePointerPressed: usize,
                PointerMoved: usize,
                RemovePointerMoved: usize,
                PointerReleased: usize,
                RemovePointerReleased: usize,
                PointerEntered: usize,
                RemovePointerEntered: usize,
                PointerExited: usize,
                RemovePointerExited: usize,
                PointerCaptureLost: usize,
                RemovePointerCaptureLost: usize,
                PointerCanceled: usize,
                RemovePointerCanceled: usize,
                PointerWheelChanged: usize,
                RemovePointerWheelChanged: usize,
                Tapped: usize,
                RemoveTapped: usize,
                DoubleTapped: usize,
                RemoveDoubleTapped: usize,
                Holding: usize,
                RemoveHolding: usize,
                RightTapped: usize,
                RemoveRightTapped: usize,
                ManipulationStarting: usize,
                RemoveManipulationStarting: usize,
                ManipulationInertiaStarting: usize,
                RemoveManipulationInertiaStarting: usize,
                ManipulationStarted: usize,
                RemoveManipulationStarted: usize,
                ManipulationDelta: usize,
                RemoveManipulationDelta: usize,
                ManipulationCompleted: usize,
                RemoveManipulationCompleted: usize,
                Measure: usize,
                Arrange: usize,
                CapturePointer: usize,
                ReleasePointerCapture: usize,
                ReleasePointerCaptures: usize,
                pub AddHandler: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    bool,
                ) -> windows_core::HRESULT,
                RemoveHandler: usize,
                pub TransformToVisual: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                )
                    -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IUIElement10,
                IUIElement10_Vtbl,
                0xd531c629_ad2c_5f6b_adcf_fb87287d18d7
            );
            impl IUIElement10 {
                pub fn XamlRoot(&self) -> windows_core::Result<XamlRoot> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).XamlRoot)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
                pub fn SetXamlRoot<P0>(&self, value: P0) -> windows_core::Result<()>
                where
                    P0: windows_core::Param<XamlRoot>,
                {
                    unsafe {
                        (windows_core::Interface::vtable(self).SetXamlRoot)(
                            windows_core::Interface::as_raw(self),
                            value.param().abi(),
                        )
                        .ok()
                    }
                }
            }
            #[repr(C)]
            pub struct IUIElement10_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                ActualOffset: usize,
                ActualSize: usize,
                pub XamlRoot: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                pub SetXamlRoot: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                )
                    -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IUIElementStatics,
                IUIElementStatics_Vtbl,
                0x58d3573b_f52c_45be_988b_a5869564873c
            );
            #[repr(C)]
            pub struct IUIElementStatics_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                KeyDownEvent: usize,
                KeyUpEvent: usize,
                pub PointerEnteredEvent: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                )
                    -> windows_core::HRESULT,
                pub PointerPressedEvent: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                )
                    -> windows_core::HRESULT,
                pub PointerMovedEvent: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                )
                    -> windows_core::HRESULT,
                pub PointerReleasedEvent: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                )
                    -> windows_core::HRESULT,
                pub PointerExitedEvent: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                )
                    -> windows_core::HRESULT,
                pub PointerCaptureLostEvent: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                )
                    -> windows_core::HRESULT,
                pub PointerCanceledEvent: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                )
                    -> windows_core::HRESULT,
                pub PointerWheelChangedEvent: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                )
                    -> windows_core::HRESULT,
                TappedEvent: usize,
                DoubleTappedEvent: usize,
                HoldingEvent: usize,
                RightTappedEvent: usize,
                ManipulationStartingEvent: usize,
                ManipulationInertiaStartingEvent: usize,
                ManipulationStartedEvent: usize,
                ManipulationDeltaEvent: usize,
                ManipulationCompletedEvent: usize,
                DragEnterEvent: usize,
                DragLeaveEvent: usize,
                DragOverEvent: usize,
                DropEvent: usize,
                AllowDropProperty: usize,
                pub OpacityProperty: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                )
                    -> windows_core::HRESULT,
                ClipProperty: usize,
                RenderTransformProperty: usize,
                ProjectionProperty: usize,
                RenderTransformOriginProperty: usize,
                IsHitTestVisibleProperty: usize,
                pub VisibilityProperty: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                )
                    -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IVisualState,
                IVisualState_Vtbl,
                0x6320affc_c31a_4450_afde_f6ea7bd1f586
            );
            impl IVisualState {
                pub fn Name(&self) -> windows_core::Result<String> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).Name)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| {
                            let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                            hstring.to_string_lossy()
                        })
                    }
                }
            }
            #[repr(C)]
            pub struct IVisualState_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub Name: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IVisualStateChangedEventArgs,
                IVisualStateChangedEventArgs_Vtbl,
                0xfe216ab1_f31f_4791_8989_c70e1d9b59ff
            );
            #[repr(C)]
            pub struct IVisualStateChangedEventArgs_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
            }
            windows_core::imp::define_winrt_interface!(
                IVisualStateGroup,
                IVisualStateGroup_Vtbl,
                0xe4f9d9a4_e028_44de_9b15_4929ae0a26c2
            );
            impl IVisualStateGroup {
                pub fn Name(&self) -> windows_core::Result<String> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).Name)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .map(|| {
                            let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                            hstring.to_string_lossy()
                        })
                    }
                }
                pub fn CurrentState(&self) -> windows_core::Result<VisualState> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).CurrentState)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
                pub fn CurrentStateChanged<F>(
                    &self,
                    handler: F,
                ) -> windows_core::Result<windows_core::EventRevoker>
                where
                    F: Fn(
                            windows_core::Ref<windows_core::IInspectable>,
                            windows_core::Ref<VisualStateChangedEventArgs>,
                        ) + Send
                        + Sync
                        + 'static,
                {
                    let handler: VisualStateChangedEventHandler = {
                        let com = windows_core::imp::DelegateBox::< VisualStateChangedEventHandler , F >::new (& VisualStateChangedEventHandlerBox::< F >::VTABLE , handler) ;
                        unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
                    };
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        let token__ = (windows_core::Interface::vtable(self).CurrentStateChanged)(
                            windows_core::Interface::as_raw(self),
                            windows_core::Interface::as_raw(&handler),
                            &mut result__,
                        )
                        .map(|| result__)?;
                        Ok(windows_core::EventRevoker::new(
                            self.clone(),
                            token__,
                            windows_core::Interface::vtable(self).RemoveCurrentStateChanged,
                        ))
                    }
                }
            }
            #[repr(C)]
            pub struct IVisualStateGroup_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub Name: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
                Transitions: usize,
                States: usize,
                pub CurrentState: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                )
                    -> windows_core::HRESULT,
                pub CurrentStateChanged: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    *mut i64,
                )
                    -> windows_core::HRESULT,
                pub RemoveCurrentStateChanged:
                    unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IVisualStateManager,
                IVisualStateManager_Vtbl,
                0x6fda9f9a_6fab_4112_9258_1006a3c3476e
            );
            #[repr(C)]
            pub struct IVisualStateManager_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
            }
            windows_core::imp::define_winrt_interface!(
                IVisualStateManagerStatics,
                IVisualStateManagerStatics_Vtbl,
                0x01d0e9e0_d713_414e_a74e_e63ec7ac8c3d
            );
            #[repr(C)]
            pub struct IVisualStateManagerStatics_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub GetVisualStateGroups: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                )
                    -> windows_core::HRESULT,
            }
            windows_core::imp::define_winrt_interface!(
                IXamlRoot,
                IXamlRoot_Vtbl,
                0x34b50756_1696_5b6d_8e9b_c71464ccad5a
            );
            impl IXamlRoot {
                pub fn Content(&self) -> windows_core::Result<UIElement> {
                    unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(self).Content)(
                            windows_core::Interface::as_raw(self),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    }
                }
            }
            #[repr(C)]
            pub struct IXamlRoot_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
                pub Content: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            }
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct RoutedEvent(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                RoutedEvent,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            impl windows_core::RuntimeType for RoutedEvent {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, IRoutedEvent>();
            }
            unsafe impl windows_core::Interface for RoutedEvent {
                type Vtable = <IRoutedEvent as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID = <IRoutedEvent as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for RoutedEvent {
                type Target = IRoutedEvent;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for RoutedEvent {
                const NAME: &'static str = "Windows.UI.Xaml.RoutedEvent";
            }
            unsafe impl Send for RoutedEvent {}
            unsafe impl Sync for RoutedEvent {}
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct RoutedEventArgs(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                RoutedEventArgs,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            impl windows_core::RuntimeType for RoutedEventArgs {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, IRoutedEventArgs>();
            }
            unsafe impl windows_core::Interface for RoutedEventArgs {
                type Vtable = <IRoutedEventArgs as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID = <IRoutedEventArgs as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for RoutedEventArgs {
                type Target = IRoutedEventArgs;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for RoutedEventArgs {
                const NAME: &'static str = "Windows.UI.Xaml.RoutedEventArgs";
            }
            unsafe impl Send for RoutedEventArgs {}
            unsafe impl Sync for RoutedEventArgs {}
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct SizeChangedEventArgs(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                SizeChangedEventArgs,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            windows_core::imp::required_hierarchy!(SizeChangedEventArgs, RoutedEventArgs);
            impl windows_core::RuntimeType for SizeChangedEventArgs {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, ISizeChangedEventArgs>();
            }
            unsafe impl windows_core::Interface for SizeChangedEventArgs {
                type Vtable = <ISizeChangedEventArgs as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID =
                    <ISizeChangedEventArgs as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for SizeChangedEventArgs {
                type Target = ISizeChangedEventArgs;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for SizeChangedEventArgs {
                const NAME: &'static str = "Windows.UI.Xaml.SizeChangedEventArgs";
            }
            unsafe impl Send for SizeChangedEventArgs {}
            unsafe impl Sync for SizeChangedEventArgs {}
            windows_core::imp::define_interface!(
                SizeChangedEventHandler,
                SizeChangedEventHandler_Vtbl,
                0x1115b13c_25d2_480b_89dc_eb3dcbd6b7fa
            );
            impl windows_core::RuntimeType for SizeChangedEventHandler {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_interface::<Self>();
            }
            #[repr(C)]
            pub struct SizeChangedEventHandler_Vtbl {
                base__: windows_core::IUnknown_Vtbl,
                Invoke: unsafe extern "system" fn(
                    this: *mut core::ffi::c_void,
                    sender: *mut core::ffi::c_void,
                    e: *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            }
            struct SizeChangedEventHandlerBox<
                F: Fn(
                        windows_core::Ref<windows_core::IInspectable>,
                        windows_core::Ref<SizeChangedEventArgs>,
                    ) + Send
                    + Sync
                    + 'static,
            >(core::marker::PhantomData<(fn() -> F,)>);
            impl<
                F: Fn(
                        windows_core::Ref<windows_core::IInspectable>,
                        windows_core::Ref<SizeChangedEventArgs>,
                    ) + Send
                    + Sync
                    + 'static,
            > SizeChangedEventHandlerBox<F>
            {
                const VTABLE : SizeChangedEventHandler_Vtbl < > = SizeChangedEventHandler_Vtbl::< > { base__ : windows_core::IUnknown_Vtbl { QueryInterface : windows_core::imp::DelegateBox::< SizeChangedEventHandler , F >::QueryInterface , AddRef : windows_core::imp::DelegateBox::< SizeChangedEventHandler , F >::AddRef , Release : windows_core::imp::DelegateBox::< SizeChangedEventHandler , F >::Release , } , Invoke : Self::Invoke , } ;
                unsafe extern "system" fn Invoke(
                    this: *mut core::ffi::c_void,
                    sender: *mut core::ffi::c_void,
                    e: *mut core::ffi::c_void,
                ) -> windows_core::HRESULT {
                    unsafe {
                        let this = &*(this as *mut *mut core::ffi::c_void
                            as *mut windows_core::imp::DelegateBox<SizeChangedEventHandler, F>);
                        (this.invoke)(
                            core::mem::transmute_copy(&sender),
                            core::mem::transmute_copy(&e),
                        );
                        windows_core::HRESULT(0)
                    }
                }
            }
            #[repr(C)]
            #[derive(Clone, Copy, Debug, Default, PartialEq)]
            pub struct Thickness {
                pub left: f64,
                pub top: f64,
                pub right: f64,
                pub bottom: f64,
            }
            impl windows_core::imp::TypeKind for Thickness {
                type TypeKind = windows_core::imp::CopyType;
            }
            impl windows_core::RuntimeType for Thickness {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::from_slice(
                        b"struct(Windows.UI.Xaml.Thickness;f8;f8;f8;f8)",
                    );
                const NAME: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::from_slice(b"Windows.UI.Xaml.Thickness");
            }
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct UIElement(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                UIElement,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            windows_core::imp::required_hierarchy!(UIElement, DependencyObject);
            impl UIElement {
                pub fn PointerEnteredEvent() -> windows_core::Result<RoutedEvent> {
                    Self::IUIElementStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).PointerEnteredEvent)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    })
                }
                pub fn PointerPressedEvent() -> windows_core::Result<RoutedEvent> {
                    Self::IUIElementStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).PointerPressedEvent)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    })
                }
                pub fn PointerMovedEvent() -> windows_core::Result<RoutedEvent> {
                    Self::IUIElementStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).PointerMovedEvent)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    })
                }
                pub fn PointerReleasedEvent() -> windows_core::Result<RoutedEvent> {
                    Self::IUIElementStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).PointerReleasedEvent)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    })
                }
                pub fn PointerExitedEvent() -> windows_core::Result<RoutedEvent> {
                    Self::IUIElementStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).PointerExitedEvent)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    })
                }
                pub fn PointerCaptureLostEvent() -> windows_core::Result<RoutedEvent> {
                    Self::IUIElementStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).PointerCaptureLostEvent)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    })
                }
                pub fn PointerCanceledEvent() -> windows_core::Result<RoutedEvent> {
                    Self::IUIElementStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).PointerCanceledEvent)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    })
                }
                pub fn PointerWheelChangedEvent() -> windows_core::Result<RoutedEvent> {
                    Self::IUIElementStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).PointerWheelChangedEvent)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    })
                }
                pub fn OpacityProperty() -> windows_core::Result<DependencyProperty> {
                    Self::IUIElementStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).OpacityProperty)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    })
                }
                pub fn VisibilityProperty() -> windows_core::Result<DependencyProperty> {
                    Self::IUIElementStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).VisibilityProperty)(
                            windows_core::Interface::as_raw(this),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    })
                }
                fn IUIElementStatics<
                    R,
                    F: FnOnce(&IUIElementStatics) -> windows_core::Result<R>,
                >(
                    callback: F,
                ) -> windows_core::Result<R> {
                    static SHARED: windows_core::imp::FactoryCache<UIElement, IUIElementStatics> =
                        windows_core::imp::FactoryCache::new();
                    SHARED.call(callback)
                }
            }
            impl windows_core::RuntimeType for UIElement {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, IUIElement>();
            }
            unsafe impl windows_core::Interface for UIElement {
                type Vtable = <IUIElement as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID = <IUIElement as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for UIElement {
                type Target = IUIElement;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for UIElement {
                const NAME: &'static str = "Windows.UI.Xaml.UIElement";
            }
            unsafe impl Send for UIElement {}
            unsafe impl Sync for UIElement {}
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct VerticalAlignment(pub i32);
            impl VerticalAlignment {
                pub const Top: Self = Self(0);
                pub const Center: Self = Self(1);
                pub const Bottom: Self = Self(2);
                pub const Stretch: Self = Self(3);
            }
            impl windows_core::imp::TypeKind for VerticalAlignment {
                type TypeKind = windows_core::imp::CopyType;
            }
            impl windows_core::RuntimeType for VerticalAlignment {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::from_slice(
                        b"enum(Windows.UI.Xaml.VerticalAlignment;i4)",
                    );
                const NAME: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::from_slice(
                        b"Windows.UI.Xaml.VerticalAlignment",
                    );
            }
            #[repr(transparent)]
            #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
            pub struct Visibility(pub i32);
            impl Visibility {
                pub const Visible: Self = Self(0);
                pub const Collapsed: Self = Self(1);
            }
            impl windows_core::imp::TypeKind for Visibility {
                type TypeKind = windows_core::imp::CopyType;
            }
            impl windows_core::RuntimeType for Visibility {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::from_slice(
                        b"enum(Windows.UI.Xaml.Visibility;i4)",
                    );
                const NAME: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::from_slice(b"Windows.UI.Xaml.Visibility");
            }
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct VisualState(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                VisualState,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            windows_core::imp::required_hierarchy!(VisualState, DependencyObject);
            impl windows_core::RuntimeType for VisualState {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, IVisualState>();
            }
            unsafe impl windows_core::Interface for VisualState {
                type Vtable = <IVisualState as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID = <IVisualState as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for VisualState {
                type Target = IVisualState;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for VisualState {
                const NAME: &'static str = "Windows.UI.Xaml.VisualState";
            }
            unsafe impl Send for VisualState {}
            unsafe impl Sync for VisualState {}
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct VisualStateChangedEventArgs(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                VisualStateChangedEventArgs,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            impl windows_core::RuntimeType for VisualStateChangedEventArgs {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, IVisualStateChangedEventArgs>(
                    );
            }
            unsafe impl windows_core::Interface for VisualStateChangedEventArgs {
                type Vtable = <IVisualStateChangedEventArgs as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID =
                    <IVisualStateChangedEventArgs as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for VisualStateChangedEventArgs {
                type Target = IVisualStateChangedEventArgs;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for VisualStateChangedEventArgs {
                const NAME: &'static str = "Windows.UI.Xaml.VisualStateChangedEventArgs";
            }
            unsafe impl Send for VisualStateChangedEventArgs {}
            unsafe impl Sync for VisualStateChangedEventArgs {}
            windows_core::imp::define_interface!(
                VisualStateChangedEventHandler,
                VisualStateChangedEventHandler_Vtbl,
                0xe6d5bbd5_e029_43a6_b36d_84a81042d774
            );
            impl windows_core::RuntimeType for VisualStateChangedEventHandler {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_interface::<Self>();
            }
            #[repr(C)]
            pub struct VisualStateChangedEventHandler_Vtbl {
                base__: windows_core::IUnknown_Vtbl,
                Invoke: unsafe extern "system" fn(
                    this: *mut core::ffi::c_void,
                    sender: *mut core::ffi::c_void,
                    e: *mut core::ffi::c_void,
                ) -> windows_core::HRESULT,
            }
            struct VisualStateChangedEventHandlerBox<
                F: Fn(
                        windows_core::Ref<windows_core::IInspectable>,
                        windows_core::Ref<VisualStateChangedEventArgs>,
                    ) + Send
                    + Sync
                    + 'static,
            >(core::marker::PhantomData<(fn() -> F,)>);
            impl<
                F: Fn(
                        windows_core::Ref<windows_core::IInspectable>,
                        windows_core::Ref<VisualStateChangedEventArgs>,
                    ) + Send
                    + Sync
                    + 'static,
            > VisualStateChangedEventHandlerBox<F>
            {
                const VTABLE: VisualStateChangedEventHandler_Vtbl =
                    VisualStateChangedEventHandler_Vtbl {
                        base__: windows_core::IUnknown_Vtbl {
                            QueryInterface: windows_core::imp::DelegateBox::<
                                VisualStateChangedEventHandler,
                                F,
                            >::QueryInterface,
                            AddRef: windows_core::imp::DelegateBox::<
                                VisualStateChangedEventHandler,
                                F,
                            >::AddRef,
                            Release: windows_core::imp::DelegateBox::<
                                VisualStateChangedEventHandler,
                                F,
                            >::Release,
                        },
                        Invoke: Self::Invoke,
                    };
                unsafe extern "system" fn Invoke(
                    this: *mut core::ffi::c_void,
                    sender: *mut core::ffi::c_void,
                    e: *mut core::ffi::c_void,
                ) -> windows_core::HRESULT {
                    unsafe {
                        let this = &*(this as *mut *mut core::ffi::c_void
                            as *mut windows_core::imp::DelegateBox<
                                VisualStateChangedEventHandler,
                                F,
                            >);
                        (this.invoke)(
                            core::mem::transmute_copy(&sender),
                            core::mem::transmute_copy(&e),
                        );
                        windows_core::HRESULT(0)
                    }
                }
            }
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct VisualStateGroup(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                VisualStateGroup,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            windows_core::imp::required_hierarchy!(VisualStateGroup, DependencyObject);
            impl windows_core::RuntimeType for VisualStateGroup {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, IVisualStateGroup>();
            }
            unsafe impl windows_core::Interface for VisualStateGroup {
                type Vtable = <IVisualStateGroup as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID = <IVisualStateGroup as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for VisualStateGroup {
                type Target = IVisualStateGroup;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for VisualStateGroup {
                const NAME: &'static str = "Windows.UI.Xaml.VisualStateGroup";
            }
            unsafe impl Send for VisualStateGroup {}
            unsafe impl Sync for VisualStateGroup {}
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct VisualStateManager(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                VisualStateManager,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            windows_core::imp::required_hierarchy!(VisualStateManager, DependencyObject);
            impl VisualStateManager {
                pub fn GetVisualStateGroups<P0>(
                    obj: P0,
                ) -> windows_core::Result<windows_collections::IVector<VisualStateGroup>>
                where
                    P0: windows_core::Param<FrameworkElement>,
                {
                    Self::IVisualStateManagerStatics(|this| unsafe {
                        let mut result__ = core::mem::zeroed();
                        (windows_core::Interface::vtable(this).GetVisualStateGroups)(
                            windows_core::Interface::as_raw(this),
                            obj.param().abi(),
                            &mut result__,
                        )
                        .and_then(|| windows_core::imp::from_abi(result__))
                    })
                }
                fn IVisualStateManagerStatics<
                    R,
                    F: FnOnce(&IVisualStateManagerStatics) -> windows_core::Result<R>,
                >(
                    callback: F,
                ) -> windows_core::Result<R> {
                    static SHARED: windows_core::imp::FactoryCache<
                        VisualStateManager,
                        IVisualStateManagerStatics,
                    > = windows_core::imp::FactoryCache::new();
                    SHARED.call(callback)
                }
            }
            impl windows_core::RuntimeType for VisualStateManager {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, IVisualStateManager>();
            }
            unsafe impl windows_core::Interface for VisualStateManager {
                type Vtable = <IVisualStateManager as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID =
                    <IVisualStateManager as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for VisualStateManager {
                type Target = IVisualStateManager;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for VisualStateManager {
                const NAME: &'static str = "Windows.UI.Xaml.VisualStateManager";
            }
            unsafe impl Send for VisualStateManager {}
            unsafe impl Sync for VisualStateManager {}
            #[repr(transparent)]
            #[derive(Clone, Debug, Eq, PartialEq)]
            pub struct XamlRoot(windows_core::IUnknown);
            windows_core::imp::interface_hierarchy!(
                XamlRoot,
                windows_core::IUnknown,
                windows_core::IInspectable
            );
            impl windows_core::RuntimeType for XamlRoot {
                const SIGNATURE: windows_core::imp::ConstBuffer =
                    windows_core::imp::ConstBuffer::for_class::<Self, IXamlRoot>();
            }
            unsafe impl windows_core::Interface for XamlRoot {
                type Vtable = <IXamlRoot as windows_core::Interface>::Vtable;
                const IID: windows_core::GUID = <IXamlRoot as windows_core::Interface>::IID;
                const INSPECTABLE: bool = true;
            }
            impl core::ops::Deref for XamlRoot {
                type Target = IXamlRoot;
                fn deref(&self) -> &Self::Target {
                    unsafe { core::mem::transmute(self) }
                }
            }
            impl windows_core::RuntimeName for XamlRoot {
                const NAME: &'static str = "Windows.UI.Xaml.XamlRoot";
            }
            unsafe impl Send for XamlRoot {}
            unsafe impl Sync for XamlRoot {}
            pub mod Automation {
                pub mod Peers {
                    #[repr(transparent)]
                    #[derive(Clone, Debug, Eq, PartialEq)]
                    pub struct AutomationPeer(windows_core::IUnknown);
                    windows_core::imp::interface_hierarchy!(
                        AutomationPeer,
                        windows_core::IUnknown,
                        windows_core::IInspectable
                    );
                    windows_core::imp::required_hierarchy!(
                        AutomationPeer,
                        super::super::DependencyObject
                    );
                    impl windows_core::RuntimeType for AutomationPeer {
                        const SIGNATURE: windows_core::imp::ConstBuffer =
                            windows_core::imp::ConstBuffer::for_class::<Self, IAutomationPeer>();
                    }
                    unsafe impl windows_core::Interface for AutomationPeer {
                        type Vtable = <IAutomationPeer as windows_core::Interface>::Vtable;
                        const IID: windows_core::GUID =
                            <IAutomationPeer as windows_core::Interface>::IID;
                        const INSPECTABLE: bool = true;
                    }
                    impl core::ops::Deref for AutomationPeer {
                        type Target = IAutomationPeer;
                        fn deref(&self) -> &Self::Target {
                            unsafe { core::mem::transmute(self) }
                        }
                    }
                    impl windows_core::RuntimeName for AutomationPeer {
                        const NAME: &'static str =
                            "Windows.UI.Xaml.Automation.Peers.AutomationPeer";
                    }
                    unsafe impl Send for AutomationPeer {}
                    unsafe impl Sync for AutomationPeer {}
                    #[repr(transparent)]
                    #[derive(Clone, Debug, Eq, PartialEq)]
                    pub struct FrameworkElementAutomationPeer(windows_core::IUnknown);
                    windows_core::imp::interface_hierarchy!(
                        FrameworkElementAutomationPeer,
                        windows_core::IUnknown,
                        windows_core::IInspectable
                    );
                    windows_core::imp::required_hierarchy!(
                        FrameworkElementAutomationPeer,
                        AutomationPeer,
                        super::super::DependencyObject
                    );
                    impl FrameworkElementAutomationPeer {
                        pub fn CreatePeerForElement<P0>(
                            element: P0,
                        ) -> windows_core::Result<AutomationPeer>
                        where
                            P0: windows_core::Param<super::super::UIElement>,
                        {
                            Self::IFrameworkElementAutomationPeerStatics(|this| unsafe {
                                let mut result__ = core::mem::zeroed();
                                (windows_core::Interface::vtable(this).CreatePeerForElement)(
                                    windows_core::Interface::as_raw(this),
                                    element.param().abi(),
                                    &mut result__,
                                )
                                .and_then(|| windows_core::imp::from_abi(result__))
                            })
                        }
                        fn IFrameworkElementAutomationPeerStatics<
                            R,
                            F: FnOnce(
                                &IFrameworkElementAutomationPeerStatics,
                            ) -> windows_core::Result<R>,
                        >(
                            callback: F,
                        ) -> windows_core::Result<R> {
                            static SHARED: windows_core::imp::FactoryCache<
                                FrameworkElementAutomationPeer,
                                IFrameworkElementAutomationPeerStatics,
                            > = windows_core::imp::FactoryCache::new();
                            SHARED.call(callback)
                        }
                    }
                    impl windows_core::RuntimeType for FrameworkElementAutomationPeer {
                        const SIGNATURE: windows_core::imp::ConstBuffer =
                            windows_core::imp::ConstBuffer::for_class::<
                                Self,
                                IFrameworkElementAutomationPeer,
                            >();
                    }
                    unsafe impl windows_core::Interface for FrameworkElementAutomationPeer {
                        type Vtable =
                            <IFrameworkElementAutomationPeer as windows_core::Interface>::Vtable;
                        const IID: windows_core::GUID =
                            <IFrameworkElementAutomationPeer as windows_core::Interface>::IID;
                        const INSPECTABLE: bool = true;
                    }
                    impl core::ops::Deref for FrameworkElementAutomationPeer {
                        type Target = IFrameworkElementAutomationPeer;
                        fn deref(&self) -> &Self::Target {
                            unsafe { core::mem::transmute(self) }
                        }
                    }
                    impl windows_core::RuntimeName for FrameworkElementAutomationPeer {
                        const NAME: &'static str =
                            "Windows.UI.Xaml.Automation.Peers.FrameworkElementAutomationPeer";
                    }
                    unsafe impl Send for FrameworkElementAutomationPeer {}
                    unsafe impl Sync for FrameworkElementAutomationPeer {}
                    windows_core::imp::define_winrt_interface!(
                        IAutomationPeer,
                        IAutomationPeer_Vtbl,
                        0x35aac87a_62ee_4d3e_a24c_2bc8432d68b7
                    );
                    impl IAutomationPeer {
                        pub fn GetAutomationId(&self) -> windows_core::Result<String> {
                            unsafe {
                                let mut result__ = core::mem::zeroed();
                                (windows_core::Interface::vtable(self).GetAutomationId)(
                                    windows_core::Interface::as_raw(self),
                                    &mut result__,
                                )
                                .map(|| {
                                    let hstring: windows_core::HSTRING =
                                        core::mem::transmute(result__);
                                    hstring.to_string_lossy()
                                })
                            }
                        }
                        pub fn GetBoundingRectangle(
                            &self,
                        ) -> windows_core::Result<super::super::super::super::Foundation::Rect>
                        {
                            unsafe {
                                let mut result__ = core::mem::zeroed();
                                (windows_core::Interface::vtable(self).GetBoundingRectangle)(
                                    windows_core::Interface::as_raw(self),
                                    &mut result__,
                                )
                                .map(|| result__)
                            }
                        }
                    }
                    #[repr(C)]
                    pub struct IAutomationPeer_Vtbl {
                        pub base__: windows_core::IInspectable_Vtbl,
                        EventsSource: usize,
                        SetEventsSource: usize,
                        GetPattern: usize,
                        RaiseAutomationEvent: usize,
                        RaisePropertyChangedEvent: usize,
                        GetAcceleratorKey: usize,
                        GetAccessKey: usize,
                        GetAutomationControlType: usize,
                        pub GetAutomationId: unsafe extern "system" fn(
                            *mut core::ffi::c_void,
                            *mut *mut core::ffi::c_void,
                        )
                            -> windows_core::HRESULT,
                        pub GetBoundingRectangle:
                            unsafe extern "system" fn(
                                *mut core::ffi::c_void,
                                *mut super::super::super::super::Foundation::Rect,
                            )
                                -> windows_core::HRESULT,
                    }
                    windows_core::imp::define_winrt_interface!(
                        IFrameworkElementAutomationPeer,
                        IFrameworkElementAutomationPeer_Vtbl,
                        0xb90ad781_bfeb_4451_bd47_9f3a63ebd24a
                    );
                    #[repr(C)]
                    pub struct IFrameworkElementAutomationPeer_Vtbl {
                        pub base__: windows_core::IInspectable_Vtbl,
                    }
                    windows_core::imp::define_winrt_interface!(
                        IFrameworkElementAutomationPeerStatics,
                        IFrameworkElementAutomationPeerStatics_Vtbl,
                        0xb9c0b997_2820_44a1_a5a8_9b801edc269e
                    );
                    #[repr(C)]
                    pub struct IFrameworkElementAutomationPeerStatics_Vtbl {
                        pub base__: windows_core::IInspectable_Vtbl,
                        FromElement: usize,
                        pub CreatePeerForElement:
                            unsafe extern "system" fn(
                                *mut core::ffi::c_void,
                                *mut core::ffi::c_void,
                                *mut *mut core::ffi::c_void,
                            )
                                -> windows_core::HRESULT,
                    }
                }
            }
            pub mod Controls {
                #[repr(transparent)]
                #[derive(Clone, Debug, Eq, PartialEq)]
                pub struct Border(windows_core::IUnknown);
                windows_core::imp::interface_hierarchy!(
                    Border,
                    windows_core::IUnknown,
                    windows_core::IInspectable
                );
                windows_core::imp::required_hierarchy!(
                    Border,
                    super::FrameworkElement,
                    super::UIElement,
                    super::DependencyObject
                );
                impl Border {
                    pub fn new() -> windows_core::Result<Self> {
                        Self::IActivationFactory(|f| f.ActivateInstance::<Self>())
                    }
                    fn IActivationFactory<
                        R,
                        F: FnOnce(&windows_core::imp::IGenericFactory) -> windows_core::Result<R>,
                    >(
                        callback: F,
                    ) -> windows_core::Result<R> {
                        static SHARED: windows_core::imp::FactoryCache<
                            Border,
                            windows_core::imp::IGenericFactory,
                        > = windows_core::imp::FactoryCache::new();
                        SHARED.call(callback)
                    }
                }
                impl windows_core::RuntimeType for Border {
                    const SIGNATURE: windows_core::imp::ConstBuffer =
                        windows_core::imp::ConstBuffer::for_class::<Self, IBorder>();
                }
                unsafe impl windows_core::Interface for Border {
                    type Vtable = <IBorder as windows_core::Interface>::Vtable;
                    const IID: windows_core::GUID = <IBorder as windows_core::Interface>::IID;
                    const INSPECTABLE: bool = true;
                }
                impl core::ops::Deref for Border {
                    type Target = IBorder;
                    fn deref(&self) -> &Self::Target {
                        unsafe { core::mem::transmute(self) }
                    }
                }
                impl windows_core::RuntimeName for Border {
                    const NAME: &'static str = "Windows.UI.Xaml.Controls.Border";
                }
                unsafe impl Send for Border {}
                unsafe impl Sync for Border {}
                #[repr(transparent)]
                #[derive(Clone, Debug, Eq, PartialEq)]
                pub struct Canvas(windows_core::IUnknown);
                windows_core::imp::interface_hierarchy!(
                    Canvas,
                    windows_core::IUnknown,
                    windows_core::IInspectable
                );
                windows_core::imp::required_hierarchy!(
                    Canvas,
                    Panel,
                    super::FrameworkElement,
                    super::UIElement,
                    super::DependencyObject
                );
                impl Canvas {
                    pub fn new() -> windows_core::Result<Self> {
                        Self::ICanvasFactory(|this| unsafe {
                            let mut result__ = core::mem::zeroed();
                            (windows_core::Interface::vtable(this).CreateInstance)(
                                windows_core::Interface::as_raw(this),
                                core::ptr::null_mut(),
                                &mut None::<windows_core::IInspectable> as *mut _ as _,
                                &mut result__,
                            )
                            .and_then(|| windows_core::imp::from_abi(result__))
                        })
                    }
                    pub fn SetLeft<P0>(element: P0, length: f64) -> windows_core::Result<()>
                    where
                        P0: windows_core::Param<super::UIElement>,
                    {
                        Self::ICanvasStatics(|this| unsafe {
                            (windows_core::Interface::vtable(this).SetLeft)(
                                windows_core::Interface::as_raw(this),
                                element.param().abi(),
                                length,
                            )
                            .ok()
                        })
                    }
                    pub fn SetTop<P0>(element: P0, length: f64) -> windows_core::Result<()>
                    where
                        P0: windows_core::Param<super::UIElement>,
                    {
                        Self::ICanvasStatics(|this| unsafe {
                            (windows_core::Interface::vtable(this).SetTop)(
                                windows_core::Interface::as_raw(this),
                                element.param().abi(),
                                length,
                            )
                            .ok()
                        })
                    }
                    fn ICanvasFactory<R, F: FnOnce(&ICanvasFactory) -> windows_core::Result<R>>(
                        callback: F,
                    ) -> windows_core::Result<R> {
                        static SHARED: windows_core::imp::FactoryCache<Canvas, ICanvasFactory> =
                            windows_core::imp::FactoryCache::new();
                        SHARED.call(callback)
                    }
                    fn ICanvasStatics<R, F: FnOnce(&ICanvasStatics) -> windows_core::Result<R>>(
                        callback: F,
                    ) -> windows_core::Result<R> {
                        static SHARED: windows_core::imp::FactoryCache<Canvas, ICanvasStatics> =
                            windows_core::imp::FactoryCache::new();
                        SHARED.call(callback)
                    }
                }
                impl windows_core::RuntimeType for Canvas {
                    const SIGNATURE: windows_core::imp::ConstBuffer =
                        windows_core::imp::ConstBuffer::for_class::<Self, ICanvas>();
                }
                unsafe impl windows_core::Interface for Canvas {
                    type Vtable = <ICanvas as windows_core::Interface>::Vtable;
                    const IID: windows_core::GUID = <ICanvas as windows_core::Interface>::IID;
                    const INSPECTABLE: bool = true;
                }
                impl core::ops::Deref for Canvas {
                    type Target = ICanvas;
                    fn deref(&self) -> &Self::Target {
                        unsafe { core::mem::transmute(self) }
                    }
                }
                impl windows_core::RuntimeName for Canvas {
                    const NAME: &'static str = "Windows.UI.Xaml.Controls.Canvas";
                }
                unsafe impl Send for Canvas {}
                unsafe impl Sync for Canvas {}
                #[repr(transparent)]
                #[derive(Clone, Debug, Eq, PartialEq)]
                pub struct Grid(windows_core::IUnknown);
                windows_core::imp::interface_hierarchy!(
                    Grid,
                    windows_core::IUnknown,
                    windows_core::IInspectable
                );
                windows_core::imp::required_hierarchy!(
                    Grid,
                    Panel,
                    super::FrameworkElement,
                    super::UIElement,
                    super::DependencyObject
                );
                impl Grid {
                    pub fn SetRowSpan<P0>(element: P0, value: i32) -> windows_core::Result<()>
                    where
                        P0: windows_core::Param<super::FrameworkElement>,
                    {
                        Self::IGridStatics(|this| unsafe {
                            (windows_core::Interface::vtable(this).SetRowSpan)(
                                windows_core::Interface::as_raw(this),
                                element.param().abi(),
                                value,
                            )
                            .ok()
                        })
                    }
                    pub fn SetColumnSpan<P0>(element: P0, value: i32) -> windows_core::Result<()>
                    where
                        P0: windows_core::Param<super::FrameworkElement>,
                    {
                        Self::IGridStatics(|this| unsafe {
                            (windows_core::Interface::vtable(this).SetColumnSpan)(
                                windows_core::Interface::as_raw(this),
                                element.param().abi(),
                                value,
                            )
                            .ok()
                        })
                    }
                    fn IGridStatics<R, F: FnOnce(&IGridStatics) -> windows_core::Result<R>>(
                        callback: F,
                    ) -> windows_core::Result<R> {
                        static SHARED: windows_core::imp::FactoryCache<Grid, IGridStatics> =
                            windows_core::imp::FactoryCache::new();
                        SHARED.call(callback)
                    }
                }
                impl windows_core::RuntimeType for Grid {
                    const SIGNATURE: windows_core::imp::ConstBuffer =
                        windows_core::imp::ConstBuffer::for_class::<Self, IGrid>();
                }
                unsafe impl windows_core::Interface for Grid {
                    type Vtable = <IGrid as windows_core::Interface>::Vtable;
                    const IID: windows_core::GUID = <IGrid as windows_core::Interface>::IID;
                    const INSPECTABLE: bool = true;
                }
                impl core::ops::Deref for Grid {
                    type Target = IGrid;
                    fn deref(&self) -> &Self::Target {
                        unsafe { core::mem::transmute(self) }
                    }
                }
                impl windows_core::RuntimeName for Grid {
                    const NAME: &'static str = "Windows.UI.Xaml.Controls.Grid";
                }
                unsafe impl Send for Grid {}
                unsafe impl Sync for Grid {}
                windows_core::imp::define_winrt_interface!(
                    IBorder,
                    IBorder_Vtbl,
                    0x797c4539_45bd_4633_a044_bfb02ef5170f
                );
                impl IBorder {
                    pub fn BorderBrush(&self) -> windows_core::Result<super::Media::Brush> {
                        unsafe {
                            let mut result__ = core::mem::zeroed();
                            (windows_core::Interface::vtable(self).BorderBrush)(
                                windows_core::Interface::as_raw(self),
                                &mut result__,
                            )
                            .and_then(|| windows_core::imp::from_abi(result__))
                        }
                    }
                    pub fn SetBorderBrush<P0>(&self, value: P0) -> windows_core::Result<()>
                    where
                        P0: windows_core::Param<super::Media::Brush>,
                    {
                        unsafe {
                            (windows_core::Interface::vtable(self).SetBorderBrush)(
                                windows_core::Interface::as_raw(self),
                                value.param().abi(),
                            )
                            .ok()
                        }
                    }
                    pub fn BorderThickness(&self) -> windows_core::Result<super::Thickness> {
                        unsafe {
                            let mut result__ = core::mem::zeroed();
                            (windows_core::Interface::vtable(self).BorderThickness)(
                                windows_core::Interface::as_raw(self),
                                &mut result__,
                            )
                            .map(|| result__)
                        }
                    }
                    pub fn SetBorderThickness(
                        &self,
                        value: super::Thickness,
                    ) -> windows_core::Result<()> {
                        unsafe {
                            (windows_core::Interface::vtable(self).SetBorderThickness)(
                                windows_core::Interface::as_raw(self),
                                value,
                            )
                            .ok()
                        }
                    }
                    pub fn Background(&self) -> windows_core::Result<super::Media::Brush> {
                        unsafe {
                            let mut result__ = core::mem::zeroed();
                            (windows_core::Interface::vtable(self).Background)(
                                windows_core::Interface::as_raw(self),
                                &mut result__,
                            )
                            .and_then(|| windows_core::imp::from_abi(result__))
                        }
                    }
                    pub fn SetBackground<P0>(&self, value: P0) -> windows_core::Result<()>
                    where
                        P0: windows_core::Param<super::Media::Brush>,
                    {
                        unsafe {
                            (windows_core::Interface::vtable(self).SetBackground)(
                                windows_core::Interface::as_raw(self),
                                value.param().abi(),
                            )
                            .ok()
                        }
                    }
                    pub fn CornerRadius(&self) -> windows_core::Result<super::CornerRadius> {
                        unsafe {
                            let mut result__ = core::mem::zeroed();
                            (windows_core::Interface::vtable(self).CornerRadius)(
                                windows_core::Interface::as_raw(self),
                                &mut result__,
                            )
                            .map(|| result__)
                        }
                    }
                    pub fn SetCornerRadius(
                        &self,
                        value: super::CornerRadius,
                    ) -> windows_core::Result<()> {
                        unsafe {
                            (windows_core::Interface::vtable(self).SetCornerRadius)(
                                windows_core::Interface::as_raw(self),
                                value,
                            )
                            .ok()
                        }
                    }
                    pub fn Child(&self) -> windows_core::Result<super::UIElement> {
                        unsafe {
                            let mut result__ = core::mem::zeroed();
                            (windows_core::Interface::vtable(self).Child)(
                                windows_core::Interface::as_raw(self),
                                &mut result__,
                            )
                            .and_then(|| windows_core::imp::from_abi(result__))
                        }
                    }
                    pub fn SetChild<P0>(&self, value: P0) -> windows_core::Result<()>
                    where
                        P0: windows_core::Param<super::UIElement>,
                    {
                        unsafe {
                            (windows_core::Interface::vtable(self).SetChild)(
                                windows_core::Interface::as_raw(self),
                                value.param().abi(),
                            )
                            .ok()
                        }
                    }
                }
                #[repr(C)]
                pub struct IBorder_Vtbl {
                    pub base__: windows_core::IInspectable_Vtbl,
                    pub BorderBrush: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        *mut *mut core::ffi::c_void,
                    )
                        -> windows_core::HRESULT,
                    pub SetBorderBrush: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        *mut core::ffi::c_void,
                    )
                        -> windows_core::HRESULT,
                    pub BorderThickness: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        *mut super::Thickness,
                    )
                        -> windows_core::HRESULT,
                    pub SetBorderThickness: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        super::Thickness,
                    )
                        -> windows_core::HRESULT,
                    pub Background: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        *mut *mut core::ffi::c_void,
                    )
                        -> windows_core::HRESULT,
                    pub SetBackground: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        *mut core::ffi::c_void,
                    )
                        -> windows_core::HRESULT,
                    pub CornerRadius: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        *mut super::CornerRadius,
                    )
                        -> windows_core::HRESULT,
                    pub SetCornerRadius: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        super::CornerRadius,
                    )
                        -> windows_core::HRESULT,
                    Padding: usize,
                    SetPadding: usize,
                    pub Child: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        *mut *mut core::ffi::c_void,
                    )
                        -> windows_core::HRESULT,
                    pub SetChild: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        *mut core::ffi::c_void,
                    )
                        -> windows_core::HRESULT,
                }
                windows_core::imp::define_winrt_interface!(
                    ICanvas,
                    ICanvas_Vtbl,
                    0x79190e19_cd38_4823_aeae_64a77132f519
                );
                #[repr(C)]
                pub struct ICanvas_Vtbl {
                    pub base__: windows_core::IInspectable_Vtbl,
                }
                windows_core::imp::define_winrt_interface!(
                    ICanvasFactory,
                    ICanvasFactory_Vtbl,
                    0x1b328bd1_b400_4a8e_943b_5ad2c45be0df
                );
                #[repr(C)]
                pub struct ICanvasFactory_Vtbl {
                    pub base__: windows_core::IInspectable_Vtbl,
                    pub CreateInstance: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        *mut core::ffi::c_void,
                        *mut *mut core::ffi::c_void,
                        *mut *mut core::ffi::c_void,
                    )
                        -> windows_core::HRESULT,
                }
                windows_core::imp::define_winrt_interface!(
                    ICanvasStatics,
                    ICanvasStatics_Vtbl,
                    0x40ce5c46_2962_446f_aafb_4cdc486939c9
                );
                #[repr(C)]
                pub struct ICanvasStatics_Vtbl {
                    pub base__: windows_core::IInspectable_Vtbl,
                    LeftProperty: usize,
                    GetLeft: usize,
                    pub SetLeft: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        *mut core::ffi::c_void,
                        f64,
                    )
                        -> windows_core::HRESULT,
                    TopProperty: usize,
                    GetTop: usize,
                    pub SetTop: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        *mut core::ffi::c_void,
                        f64,
                    )
                        -> windows_core::HRESULT,
                }
                windows_core::imp::define_winrt_interface!(
                    IGrid,
                    IGrid_Vtbl,
                    0xfd104460_2e15_4ba3_8b8f_fa693a4161e9
                );
                #[repr(C)]
                pub struct IGrid_Vtbl {
                    pub base__: windows_core::IInspectable_Vtbl,
                }
                windows_core::imp::define_winrt_interface!(
                    IGridStatics,
                    IGridStatics_Vtbl,
                    0x64fe2e9f_f951_42b6_a9ce_bb179af11595
                );
                #[repr(C)]
                pub struct IGridStatics_Vtbl {
                    pub base__: windows_core::IInspectable_Vtbl,
                    RowProperty: usize,
                    GetRow: usize,
                    SetRow: usize,
                    ColumnProperty: usize,
                    GetColumn: usize,
                    SetColumn: usize,
                    RowSpanProperty: usize,
                    GetRowSpan: usize,
                    pub SetRowSpan: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        *mut core::ffi::c_void,
                        i32,
                    )
                        -> windows_core::HRESULT,
                    ColumnSpanProperty: usize,
                    GetColumnSpan: usize,
                    pub SetColumnSpan: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        *mut core::ffi::c_void,
                        i32,
                    )
                        -> windows_core::HRESULT,
                }
                windows_core::imp::define_winrt_interface!(
                    IImage,
                    IImage_Vtbl,
                    0x495b7402_9af3_4e50_aa90_03388f3086d2
                );
                impl IImage {
                    pub fn Source(&self) -> windows_core::Result<super::Media::ImageSource> {
                        unsafe {
                            let mut result__ = core::mem::zeroed();
                            (windows_core::Interface::vtable(self).Source)(
                                windows_core::Interface::as_raw(self),
                                &mut result__,
                            )
                            .and_then(|| windows_core::imp::from_abi(result__))
                        }
                    }
                    pub fn SetSource<P0>(&self, value: P0) -> windows_core::Result<()>
                    where
                        P0: windows_core::Param<super::Media::ImageSource>,
                    {
                        unsafe {
                            (windows_core::Interface::vtable(self).SetSource)(
                                windows_core::Interface::as_raw(self),
                                value.param().abi(),
                            )
                            .ok()
                        }
                    }
                }
                #[repr(C)]
                pub struct IImage_Vtbl {
                    pub base__: windows_core::IInspectable_Vtbl,
                    pub Source: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        *mut *mut core::ffi::c_void,
                    )
                        -> windows_core::HRESULT,
                    pub SetSource: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        *mut core::ffi::c_void,
                    )
                        -> windows_core::HRESULT,
                }
                windows_core::imp::define_winrt_interface!(
                    IPanel,
                    IPanel_Vtbl,
                    0xa50a4bbd_8361_469c_90da_e9a40c7474df
                );
                impl IPanel {
                    pub fn Children(&self) -> windows_core::Result<UIElementCollection> {
                        unsafe {
                            let mut result__ = core::mem::zeroed();
                            (windows_core::Interface::vtable(self).Children)(
                                windows_core::Interface::as_raw(self),
                                &mut result__,
                            )
                            .and_then(|| windows_core::imp::from_abi(result__))
                        }
                    }
                }
                #[repr(C)]
                pub struct IPanel_Vtbl {
                    pub base__: windows_core::IInspectable_Vtbl,
                    pub Children: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        *mut *mut core::ffi::c_void,
                    )
                        -> windows_core::HRESULT,
                }
                windows_core::imp::define_winrt_interface!(
                    ITextBlock,
                    ITextBlock_Vtbl,
                    0xae2d9271_3b4a_45fc_8468_f7949548f4d5
                );
                impl ITextBlock {
                    pub fn FontSize(&self) -> windows_core::Result<f64> {
                        unsafe {
                            let mut result__ = core::mem::zeroed();
                            (windows_core::Interface::vtable(self).FontSize)(
                                windows_core::Interface::as_raw(self),
                                &mut result__,
                            )
                            .map(|| result__)
                        }
                    }
                    pub fn SetFontSize(&self, value: f64) -> windows_core::Result<()> {
                        unsafe {
                            (windows_core::Interface::vtable(self).SetFontSize)(
                                windows_core::Interface::as_raw(self),
                                value,
                            )
                            .ok()
                        }
                    }
                    pub fn Foreground(&self) -> windows_core::Result<super::Media::Brush> {
                        unsafe {
                            let mut result__ = core::mem::zeroed();
                            (windows_core::Interface::vtable(self).Foreground)(
                                windows_core::Interface::as_raw(self),
                                &mut result__,
                            )
                            .and_then(|| windows_core::imp::from_abi(result__))
                        }
                    }
                    pub fn SetForeground<P0>(&self, value: P0) -> windows_core::Result<()>
                    where
                        P0: windows_core::Param<super::Media::Brush>,
                    {
                        unsafe {
                            (windows_core::Interface::vtable(self).SetForeground)(
                                windows_core::Interface::as_raw(self),
                                value.param().abi(),
                            )
                            .ok()
                        }
                    }
                    pub fn Text(&self) -> windows_core::Result<String> {
                        unsafe {
                            let mut result__ = core::mem::zeroed();
                            (windows_core::Interface::vtable(self).Text)(
                                windows_core::Interface::as_raw(self),
                                &mut result__,
                            )
                            .map(|| {
                                let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                                hstring.to_string_lossy()
                            })
                        }
                    }
                    pub fn SetText(&self, value: &str) -> windows_core::Result<()> {
                        unsafe {
                            (windows_core::Interface::vtable(self).SetText)(
                                windows_core::Interface::as_raw(self),
                                core::mem::transmute_copy(&windows_core::HSTRING::from(value)),
                            )
                            .ok()
                        }
                    }
                }
                #[repr(C)]
                pub struct ITextBlock_Vtbl {
                    pub base__: windows_core::IInspectable_Vtbl,
                    pub FontSize: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        *mut f64,
                    )
                        -> windows_core::HRESULT,
                    pub SetFontSize: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        f64,
                    )
                        -> windows_core::HRESULT,
                    FontFamily: usize,
                    SetFontFamily: usize,
                    FontWeight: usize,
                    SetFontWeight: usize,
                    FontStyle: usize,
                    SetFontStyle: usize,
                    FontStretch: usize,
                    SetFontStretch: usize,
                    CharacterSpacing: usize,
                    SetCharacterSpacing: usize,
                    pub Foreground: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        *mut *mut core::ffi::c_void,
                    )
                        -> windows_core::HRESULT,
                    pub SetForeground: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        *mut core::ffi::c_void,
                    )
                        -> windows_core::HRESULT,
                    TextWrapping: usize,
                    SetTextWrapping: usize,
                    TextTrimming: usize,
                    SetTextTrimming: usize,
                    TextAlignment: usize,
                    SetTextAlignment: usize,
                    pub Text: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        *mut *mut core::ffi::c_void,
                    )
                        -> windows_core::HRESULT,
                    pub SetText: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        *mut core::ffi::c_void,
                    )
                        -> windows_core::HRESULT,
                }
                #[repr(transparent)]
                #[derive(Clone, Debug, Eq, PartialEq)]
                pub struct Image(windows_core::IUnknown);
                windows_core::imp::interface_hierarchy!(
                    Image,
                    windows_core::IUnknown,
                    windows_core::IInspectable
                );
                windows_core::imp::required_hierarchy!(
                    Image,
                    super::FrameworkElement,
                    super::UIElement,
                    super::DependencyObject
                );
                impl windows_core::RuntimeType for Image {
                    const SIGNATURE: windows_core::imp::ConstBuffer =
                        windows_core::imp::ConstBuffer::for_class::<Self, IImage>();
                }
                unsafe impl windows_core::Interface for Image {
                    type Vtable = <IImage as windows_core::Interface>::Vtable;
                    const IID: windows_core::GUID = <IImage as windows_core::Interface>::IID;
                    const INSPECTABLE: bool = true;
                }
                impl core::ops::Deref for Image {
                    type Target = IImage;
                    fn deref(&self) -> &Self::Target {
                        unsafe { core::mem::transmute(self) }
                    }
                }
                impl windows_core::RuntimeName for Image {
                    const NAME: &'static str = "Windows.UI.Xaml.Controls.Image";
                }
                unsafe impl Send for Image {}
                unsafe impl Sync for Image {}
                #[repr(transparent)]
                #[derive(Clone, Debug, Eq, PartialEq)]
                pub struct Panel(windows_core::IUnknown);
                windows_core::imp::interface_hierarchy!(
                    Panel,
                    windows_core::IUnknown,
                    windows_core::IInspectable
                );
                windows_core::imp::required_hierarchy!(
                    Panel,
                    super::FrameworkElement,
                    super::UIElement,
                    super::DependencyObject
                );
                impl windows_core::RuntimeType for Panel {
                    const SIGNATURE: windows_core::imp::ConstBuffer =
                        windows_core::imp::ConstBuffer::for_class::<Self, IPanel>();
                }
                unsafe impl windows_core::Interface for Panel {
                    type Vtable = <IPanel as windows_core::Interface>::Vtable;
                    const IID: windows_core::GUID = <IPanel as windows_core::Interface>::IID;
                    const INSPECTABLE: bool = true;
                }
                impl core::ops::Deref for Panel {
                    type Target = IPanel;
                    fn deref(&self) -> &Self::Target {
                        unsafe { core::mem::transmute(self) }
                    }
                }
                impl windows_core::RuntimeName for Panel {
                    const NAME: &'static str = "Windows.UI.Xaml.Controls.Panel";
                }
                unsafe impl Send for Panel {}
                unsafe impl Sync for Panel {}
                #[repr(transparent)]
                #[derive(Clone, Debug, Eq, PartialEq)]
                pub struct TextBlock(windows_core::IUnknown);
                windows_core::imp::interface_hierarchy!(
                    TextBlock,
                    windows_core::IUnknown,
                    windows_core::IInspectable
                );
                windows_core::imp::required_hierarchy!(
                    TextBlock,
                    super::FrameworkElement,
                    super::UIElement,
                    super::DependencyObject
                );
                impl windows_core::RuntimeType for TextBlock {
                    const SIGNATURE: windows_core::imp::ConstBuffer =
                        windows_core::imp::ConstBuffer::for_class::<Self, ITextBlock>();
                }
                unsafe impl windows_core::Interface for TextBlock {
                    type Vtable = <ITextBlock as windows_core::Interface>::Vtable;
                    const IID: windows_core::GUID = <ITextBlock as windows_core::Interface>::IID;
                    const INSPECTABLE: bool = true;
                }
                impl core::ops::Deref for TextBlock {
                    type Target = ITextBlock;
                    fn deref(&self) -> &Self::Target {
                        unsafe { core::mem::transmute(self) }
                    }
                }
                impl windows_core::RuntimeName for TextBlock {
                    const NAME: &'static str = "Windows.UI.Xaml.Controls.TextBlock";
                }
                unsafe impl Send for TextBlock {}
                unsafe impl Sync for TextBlock {}
                #[repr(transparent)]
                #[derive(Clone, Debug, Eq, PartialEq)]
                pub struct UIElementCollection(windows_core::IUnknown);
                windows_core::imp::interface_hierarchy!(
                    UIElementCollection,
                    windows_core::IUnknown,
                    windows_core::IInspectable,
                    windows_collections::IVector<super::UIElement>
                );
                impl windows_core::RuntimeType for UIElementCollection {
                    const SIGNATURE: windows_core::imp::ConstBuffer =
                        windows_core::imp::ConstBuffer::for_class::<
                            Self,
                            windows_collections::IVector<super::UIElement>,
                        >();
                }
                unsafe impl windows_core::Interface for UIElementCollection {
                    type Vtable = < windows_collections::IVector < super::UIElement > as windows_core::Interface >::Vtable ;
                    const IID : windows_core::GUID = < windows_collections::IVector < super::UIElement > as windows_core::Interface >::IID ;
                    const INSPECTABLE: bool = true;
                }
                impl core::ops::Deref for UIElementCollection {
                    type Target = windows_collections::IVector<super::UIElement>;
                    fn deref(&self) -> &Self::Target {
                        unsafe { core::mem::transmute(self) }
                    }
                }
                impl windows_core::RuntimeName for UIElementCollection {
                    const NAME: &'static str = "Windows.UI.Xaml.Controls.UIElementCollection";
                }
                unsafe impl Send for UIElementCollection {}
                unsafe impl Sync for UIElementCollection {}
            }
            pub mod Hosting {
                #[repr(transparent)]
                #[derive(Clone, Debug, Eq, PartialEq)]
                pub struct ElementCompositionPreview(windows_core::IUnknown);
                windows_core::imp::interface_hierarchy!(
                    ElementCompositionPreview,
                    windows_core::IUnknown,
                    windows_core::IInspectable
                );
                impl ElementCompositionPreview {
                    pub fn GetElementVisual<P0>(
                        element: P0,
                    ) -> windows_core::Result<super::super::Composition::Visual>
                    where
                        P0: windows_core::Param<super::UIElement>,
                    {
                        Self::IElementCompositionPreviewStatics(|this| unsafe {
                            let mut result__ = core::mem::zeroed();
                            (windows_core::Interface::vtable(this).GetElementVisual)(
                                windows_core::Interface::as_raw(this),
                                element.param().abi(),
                                &mut result__,
                            )
                            .and_then(|| windows_core::imp::from_abi(result__))
                        })
                    }
                    pub fn SetIsTranslationEnabled<P0>(
                        element: P0,
                        value: bool,
                    ) -> windows_core::Result<()>
                    where
                        P0: windows_core::Param<super::UIElement>,
                    {
                        Self::IElementCompositionPreviewStatics2(|this| unsafe {
                            (windows_core::Interface::vtable(this).SetIsTranslationEnabled)(
                                windows_core::Interface::as_raw(this),
                                element.param().abi(),
                                value,
                            )
                            .ok()
                        })
                    }
                    fn IElementCompositionPreviewStatics<
                        R,
                        F: FnOnce(&IElementCompositionPreviewStatics) -> windows_core::Result<R>,
                    >(
                        callback: F,
                    ) -> windows_core::Result<R> {
                        static SHARED: windows_core::imp::FactoryCache<
                            ElementCompositionPreview,
                            IElementCompositionPreviewStatics,
                        > = windows_core::imp::FactoryCache::new();
                        SHARED.call(callback)
                    }
                    fn IElementCompositionPreviewStatics2<
                        R,
                        F: FnOnce(&IElementCompositionPreviewStatics2) -> windows_core::Result<R>,
                    >(
                        callback: F,
                    ) -> windows_core::Result<R> {
                        static SHARED: windows_core::imp::FactoryCache<
                            ElementCompositionPreview,
                            IElementCompositionPreviewStatics2,
                        > = windows_core::imp::FactoryCache::new();
                        SHARED.call(callback)
                    }
                }
                impl windows_core::RuntimeType for ElementCompositionPreview {
                    const SIGNATURE: windows_core::imp::ConstBuffer =
                        windows_core::imp::ConstBuffer::for_class::<Self, IElementCompositionPreview>(
                        );
                }
                unsafe impl windows_core::Interface for ElementCompositionPreview {
                    type Vtable = <IElementCompositionPreview as windows_core::Interface>::Vtable;
                    const IID: windows_core::GUID =
                        <IElementCompositionPreview as windows_core::Interface>::IID;
                    const INSPECTABLE: bool = true;
                }
                impl core::ops::Deref for ElementCompositionPreview {
                    type Target = IElementCompositionPreview;
                    fn deref(&self) -> &Self::Target {
                        unsafe { core::mem::transmute(self) }
                    }
                }
                impl windows_core::RuntimeName for ElementCompositionPreview {
                    const NAME: &'static str = "Windows.UI.Xaml.Hosting.ElementCompositionPreview";
                }
                unsafe impl Send for ElementCompositionPreview {}
                unsafe impl Sync for ElementCompositionPreview {}
                windows_core::imp::define_winrt_interface!(
                    IElementCompositionPreview,
                    IElementCompositionPreview_Vtbl,
                    0xb6f1a676_cfe6_46ac_acf6_c4687bb65e60
                );
                #[repr(C)]
                pub struct IElementCompositionPreview_Vtbl {
                    pub base__: windows_core::IInspectable_Vtbl,
                }
                windows_core::imp::define_winrt_interface!(
                    IElementCompositionPreviewStatics,
                    IElementCompositionPreviewStatics_Vtbl,
                    0x08c92b38_ec99_4c55_bc85_a1c180b27646
                );
                #[repr(C)]
                pub struct IElementCompositionPreviewStatics_Vtbl {
                    pub base__: windows_core::IInspectable_Vtbl,
                    pub GetElementVisual: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        *mut core::ffi::c_void,
                        *mut *mut core::ffi::c_void,
                    )
                        -> windows_core::HRESULT,
                }
                windows_core::imp::define_winrt_interface!(
                    IElementCompositionPreviewStatics2,
                    IElementCompositionPreviewStatics2_Vtbl,
                    0x24148fbb_23d6_4f37_ba0c_0733e799722d
                );
                #[repr(C)]
                pub struct IElementCompositionPreviewStatics2_Vtbl {
                    pub base__: windows_core::IInspectable_Vtbl,
                    SetImplicitShowAnimation: usize,
                    SetImplicitHideAnimation: usize,
                    pub SetIsTranslationEnabled: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        *mut core::ffi::c_void,
                        bool,
                    )
                        -> windows_core::HRESULT,
                }
            }
            pub mod Input {
                windows_core::imp::define_winrt_interface!(
                    IPointerRoutedEventArgs,
                    IPointerRoutedEventArgs_Vtbl,
                    0xda628f0a_9752_49e2_bde2_49eccab9194d
                );
                impl IPointerRoutedEventArgs {
                    pub fn Handled(&self) -> windows_core::Result<bool> {
                        unsafe {
                            let mut result__ = core::mem::zeroed();
                            (windows_core::Interface::vtable(self).Handled)(
                                windows_core::Interface::as_raw(self),
                                &mut result__,
                            )
                            .map(|| result__)
                        }
                    }
                    pub fn SetHandled(&self, value: bool) -> windows_core::Result<()> {
                        unsafe {
                            (windows_core::Interface::vtable(self).SetHandled)(
                                windows_core::Interface::as_raw(self),
                                value,
                            )
                            .ok()
                        }
                    }
                    pub fn GetCurrentPoint<P0>(
                        &self,
                        relativeto: P0,
                    ) -> windows_core::Result<super::super::Input::PointerPoint>
                    where
                        P0: windows_core::Param<super::UIElement>,
                    {
                        unsafe {
                            let mut result__ = core::mem::zeroed();
                            (windows_core::Interface::vtable(self).GetCurrentPoint)(
                                windows_core::Interface::as_raw(self),
                                relativeto.param().abi(),
                                &mut result__,
                            )
                            .and_then(|| windows_core::imp::from_abi(result__))
                        }
                    }
                }
                #[repr(C)]
                pub struct IPointerRoutedEventArgs_Vtbl {
                    pub base__: windows_core::IInspectable_Vtbl,
                    Pointer: usize,
                    KeyModifiers: usize,
                    pub Handled: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        *mut bool,
                    )
                        -> windows_core::HRESULT,
                    pub SetHandled: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        bool,
                    )
                        -> windows_core::HRESULT,
                    pub GetCurrentPoint: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        *mut core::ffi::c_void,
                        *mut *mut core::ffi::c_void,
                    )
                        -> windows_core::HRESULT,
                }
                windows_core::imp::define_interface!(
                    PointerEventHandler,
                    PointerEventHandler_Vtbl,
                    0xe4385929_c004_4bcf_8970_359486e39f88
                );
                impl windows_core::RuntimeType for PointerEventHandler {
                    const SIGNATURE: windows_core::imp::ConstBuffer =
                        windows_core::imp::ConstBuffer::for_interface::<Self>();
                }
                impl PointerEventHandler {
                    pub fn new<
                        F: Fn(
                                windows_core::Ref<windows_core::IInspectable>,
                                windows_core::Ref<PointerRoutedEventArgs>,
                            ) + Send
                            + Sync
                            + 'static,
                    >(
                        invoke: F,
                    ) -> Self {
                        let com = windows_core::imp::DelegateBox::<Self, F>::new(
                            &PointerEventHandlerBox::<F>::VTABLE,
                            invoke,
                        );
                        unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
                    }
                }
                #[repr(C)]
                pub struct PointerEventHandler_Vtbl {
                    base__: windows_core::IUnknown_Vtbl,
                    Invoke: unsafe extern "system" fn(
                        this: *mut core::ffi::c_void,
                        sender: *mut core::ffi::c_void,
                        e: *mut core::ffi::c_void,
                    ) -> windows_core::HRESULT,
                }
                struct PointerEventHandlerBox<
                    F: Fn(
                            windows_core::Ref<windows_core::IInspectable>,
                            windows_core::Ref<PointerRoutedEventArgs>,
                        ) + Send
                        + Sync
                        + 'static,
                >(core::marker::PhantomData<(fn() -> F,)>);
                impl<
                    F: Fn(
                            windows_core::Ref<windows_core::IInspectable>,
                            windows_core::Ref<PointerRoutedEventArgs>,
                        ) + Send
                        + Sync
                        + 'static,
                > PointerEventHandlerBox<F>
                {
                    const VTABLE : PointerEventHandler_Vtbl < > = PointerEventHandler_Vtbl::< > { base__ : windows_core::IUnknown_Vtbl { QueryInterface : windows_core::imp::DelegateBox::< PointerEventHandler , F >::QueryInterface , AddRef : windows_core::imp::DelegateBox::< PointerEventHandler , F >::AddRef , Release : windows_core::imp::DelegateBox::< PointerEventHandler , F >::Release , } , Invoke : Self::Invoke , } ;
                    unsafe extern "system" fn Invoke(
                        this: *mut core::ffi::c_void,
                        sender: *mut core::ffi::c_void,
                        e: *mut core::ffi::c_void,
                    ) -> windows_core::HRESULT {
                        unsafe {
                            let this = &*(this as *mut *mut core::ffi::c_void
                                as *mut windows_core::imp::DelegateBox<PointerEventHandler, F>);
                            (this.invoke)(
                                core::mem::transmute_copy(&sender),
                                core::mem::transmute_copy(&e),
                            );
                            windows_core::HRESULT(0)
                        }
                    }
                }
                #[repr(transparent)]
                #[derive(Clone, Debug, Eq, PartialEq)]
                pub struct PointerRoutedEventArgs(windows_core::IUnknown);
                windows_core::imp::interface_hierarchy!(
                    PointerRoutedEventArgs,
                    windows_core::IUnknown,
                    windows_core::IInspectable
                );
                windows_core::imp::required_hierarchy!(
                    PointerRoutedEventArgs,
                    super::RoutedEventArgs
                );
                impl windows_core::RuntimeType for PointerRoutedEventArgs {
                    const SIGNATURE: windows_core::imp::ConstBuffer =
                        windows_core::imp::ConstBuffer::for_class::<Self, IPointerRoutedEventArgs>(
                        );
                }
                unsafe impl windows_core::Interface for PointerRoutedEventArgs {
                    type Vtable = <IPointerRoutedEventArgs as windows_core::Interface>::Vtable;
                    const IID: windows_core::GUID =
                        <IPointerRoutedEventArgs as windows_core::Interface>::IID;
                    const INSPECTABLE: bool = true;
                }
                impl core::ops::Deref for PointerRoutedEventArgs {
                    type Target = IPointerRoutedEventArgs;
                    fn deref(&self) -> &Self::Target {
                        unsafe { core::mem::transmute(self) }
                    }
                }
                impl windows_core::RuntimeName for PointerRoutedEventArgs {
                    const NAME: &'static str = "Windows.UI.Xaml.Input.PointerRoutedEventArgs";
                }
                unsafe impl Send for PointerRoutedEventArgs {}
                unsafe impl Sync for PointerRoutedEventArgs {}
            }
            pub mod Media {
                #[repr(transparent)]
                #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
                pub struct AcrylicBackgroundSource(pub i32);
                impl AcrylicBackgroundSource {
                    pub const HostBackdrop: Self = Self(0);
                    pub const Backdrop: Self = Self(1);
                }
                impl windows_core::imp::TypeKind for AcrylicBackgroundSource {
                    type TypeKind = windows_core::imp::CopyType;
                }
                impl windows_core::RuntimeType for AcrylicBackgroundSource {
                    const SIGNATURE: windows_core::imp::ConstBuffer =
                        windows_core::imp::ConstBuffer::from_slice(
                            b"enum(Windows.UI.Xaml.Media.AcrylicBackgroundSource;i4)",
                        );
                    const NAME: windows_core::imp::ConstBuffer =
                        windows_core::imp::ConstBuffer::from_slice(
                            b"Windows.UI.Xaml.Media.AcrylicBackgroundSource",
                        );
                }
                #[repr(transparent)]
                #[derive(Clone, Debug, Eq, PartialEq)]
                pub struct AcrylicBrush(windows_core::IUnknown);
                windows_core::imp::interface_hierarchy!(
                    AcrylicBrush,
                    windows_core::IUnknown,
                    windows_core::IInspectable
                );
                windows_core::imp::required_hierarchy!(
                    AcrylicBrush,
                    XamlCompositionBrushBase,
                    Brush,
                    super::DependencyObject
                );
                impl AcrylicBrush {
                    pub fn compose<T>(compose: T) -> windows_core::Result<Self>
                    where
                        T: windows_core::Compose,
                    {
                        Self::IAcrylicBrushFactory(|this| unsafe {
                            let (derived__, base__) = windows_core::Compose::compose(compose);
                            let mut result__ = core::mem::zeroed();
                            (windows_core::Interface::vtable(this).CreateInstance)(
                                windows_core::Interface::as_raw(this),
                                core::mem::transmute_copy(&derived__),
                                base__ as *mut _ as _,
                                &mut result__,
                            )
                            .ok()?;
                            let _ = &derived__;
                            windows_core::imp::from_abi(result__)
                        })
                    }
                    fn IAcrylicBrushFactory<
                        R,
                        F: FnOnce(&IAcrylicBrushFactory) -> windows_core::Result<R>,
                    >(
                        callback: F,
                    ) -> windows_core::Result<R> {
                        static SHARED: windows_core::imp::FactoryCache<
                            AcrylicBrush,
                            IAcrylicBrushFactory,
                        > = windows_core::imp::FactoryCache::new();
                        SHARED.call(callback)
                    }
                }
                impl windows_core::RuntimeType for AcrylicBrush {
                    const SIGNATURE: windows_core::imp::ConstBuffer =
                        windows_core::imp::ConstBuffer::for_class::<Self, IAcrylicBrush>();
                }
                unsafe impl windows_core::Interface for AcrylicBrush {
                    type Vtable = <IAcrylicBrush as windows_core::Interface>::Vtable;
                    const IID: windows_core::GUID = <IAcrylicBrush as windows_core::Interface>::IID;
                    const INSPECTABLE: bool = true;
                }
                impl core::ops::Deref for AcrylicBrush {
                    type Target = IAcrylicBrush;
                    fn deref(&self) -> &Self::Target {
                        unsafe { core::mem::transmute(self) }
                    }
                }
                impl windows_core::RuntimeName for AcrylicBrush {
                    const NAME: &'static str = "Windows.UI.Xaml.Media.AcrylicBrush";
                }
                unsafe impl Send for AcrylicBrush {}
                unsafe impl Sync for AcrylicBrush {}
                #[repr(transparent)]
                #[derive(Clone, Debug, Eq, PartialEq)]
                pub struct BezierSegment(windows_core::IUnknown);
                windows_core::imp::interface_hierarchy!(
                    BezierSegment,
                    windows_core::IUnknown,
                    windows_core::IInspectable
                );
                windows_core::imp::required_hierarchy!(
                    BezierSegment,
                    PathSegment,
                    super::DependencyObject
                );
                impl BezierSegment {
                    pub fn new() -> windows_core::Result<Self> {
                        Self::IActivationFactory(|f| f.ActivateInstance::<Self>())
                    }
                    fn IActivationFactory<
                        R,
                        F: FnOnce(&windows_core::imp::IGenericFactory) -> windows_core::Result<R>,
                    >(
                        callback: F,
                    ) -> windows_core::Result<R> {
                        static SHARED: windows_core::imp::FactoryCache<
                            BezierSegment,
                            windows_core::imp::IGenericFactory,
                        > = windows_core::imp::FactoryCache::new();
                        SHARED.call(callback)
                    }
                }
                impl windows_core::RuntimeType for BezierSegment {
                    const SIGNATURE: windows_core::imp::ConstBuffer =
                        windows_core::imp::ConstBuffer::for_class::<Self, IBezierSegment>();
                }
                unsafe impl windows_core::Interface for BezierSegment {
                    type Vtable = <IBezierSegment as windows_core::Interface>::Vtable;
                    const IID: windows_core::GUID =
                        <IBezierSegment as windows_core::Interface>::IID;
                    const INSPECTABLE: bool = true;
                }
                impl core::ops::Deref for BezierSegment {
                    type Target = IBezierSegment;
                    fn deref(&self) -> &Self::Target {
                        unsafe { core::mem::transmute(self) }
                    }
                }
                impl windows_core::RuntimeName for BezierSegment {
                    const NAME: &'static str = "Windows.UI.Xaml.Media.BezierSegment";
                }
                unsafe impl Send for BezierSegment {}
                unsafe impl Sync for BezierSegment {}
                #[repr(transparent)]
                #[derive(Clone, Debug, Eq, PartialEq)]
                pub struct Brush(windows_core::IUnknown);
                windows_core::imp::interface_hierarchy!(
                    Brush,
                    windows_core::IUnknown,
                    windows_core::IInspectable
                );
                windows_core::imp::required_hierarchy!(Brush, super::DependencyObject);
                impl windows_core::RuntimeType for Brush {
                    const SIGNATURE: windows_core::imp::ConstBuffer =
                        windows_core::imp::ConstBuffer::for_class::<Self, IBrush>();
                }
                unsafe impl windows_core::Interface for Brush {
                    type Vtable = <IBrush as windows_core::Interface>::Vtable;
                    const IID: windows_core::GUID = <IBrush as windows_core::Interface>::IID;
                    const INSPECTABLE: bool = true;
                }
                impl core::ops::Deref for Brush {
                    type Target = IBrush;
                    fn deref(&self) -> &Self::Target {
                        unsafe { core::mem::transmute(self) }
                    }
                }
                impl windows_core::RuntimeName for Brush {
                    const NAME: &'static str = "Windows.UI.Xaml.Media.Brush";
                }
                unsafe impl Send for Brush {}
                unsafe impl Sync for Brush {}
                #[repr(transparent)]
                #[derive(Clone, Debug, Eq, PartialEq)]
                pub struct GeneralTransform(windows_core::IUnknown);
                windows_core::imp::interface_hierarchy!(
                    GeneralTransform,
                    windows_core::IUnknown,
                    windows_core::IInspectable
                );
                windows_core::imp::required_hierarchy!(GeneralTransform, super::DependencyObject);
                impl windows_core::RuntimeType for GeneralTransform {
                    const SIGNATURE: windows_core::imp::ConstBuffer =
                        windows_core::imp::ConstBuffer::for_class::<Self, IGeneralTransform>();
                }
                unsafe impl windows_core::Interface for GeneralTransform {
                    type Vtable = <IGeneralTransform as windows_core::Interface>::Vtable;
                    const IID: windows_core::GUID =
                        <IGeneralTransform as windows_core::Interface>::IID;
                    const INSPECTABLE: bool = true;
                }
                impl core::ops::Deref for GeneralTransform {
                    type Target = IGeneralTransform;
                    fn deref(&self) -> &Self::Target {
                        unsafe { core::mem::transmute(self) }
                    }
                }
                impl windows_core::RuntimeName for GeneralTransform {
                    const NAME: &'static str = "Windows.UI.Xaml.Media.GeneralTransform";
                }
                unsafe impl Send for GeneralTransform {}
                unsafe impl Sync for GeneralTransform {}
                #[repr(transparent)]
                #[derive(Clone, Debug, Eq, PartialEq)]
                pub struct Geometry(windows_core::IUnknown);
                windows_core::imp::interface_hierarchy!(
                    Geometry,
                    windows_core::IUnknown,
                    windows_core::IInspectable
                );
                windows_core::imp::required_hierarchy!(Geometry, super::DependencyObject);
                impl windows_core::RuntimeType for Geometry {
                    const SIGNATURE: windows_core::imp::ConstBuffer =
                        windows_core::imp::ConstBuffer::for_class::<Self, IGeometry>();
                }
                unsafe impl windows_core::Interface for Geometry {
                    type Vtable = <IGeometry as windows_core::Interface>::Vtable;
                    const IID: windows_core::GUID = <IGeometry as windows_core::Interface>::IID;
                    const INSPECTABLE: bool = true;
                }
                impl core::ops::Deref for Geometry {
                    type Target = IGeometry;
                    fn deref(&self) -> &Self::Target {
                        unsafe { core::mem::transmute(self) }
                    }
                }
                impl windows_core::RuntimeName for Geometry {
                    const NAME: &'static str = "Windows.UI.Xaml.Media.Geometry";
                }
                unsafe impl Send for Geometry {}
                unsafe impl Sync for Geometry {}
                windows_core::imp::define_winrt_interface!(
                    IAcrylicBrush,
                    IAcrylicBrush_Vtbl,
                    0x79bbcf4e_cd66_4f1b_a8b6_cd6d2977c18d
                );
                impl IAcrylicBrush {
                    pub fn BackgroundSource(
                        &self,
                    ) -> windows_core::Result<AcrylicBackgroundSource> {
                        unsafe {
                            let mut result__ = core::mem::zeroed();
                            (windows_core::Interface::vtable(self).BackgroundSource)(
                                windows_core::Interface::as_raw(self),
                                &mut result__,
                            )
                            .map(|| result__)
                        }
                    }
                    pub fn SetBackgroundSource(
                        &self,
                        value: AcrylicBackgroundSource,
                    ) -> windows_core::Result<()> {
                        unsafe {
                            (windows_core::Interface::vtable(self).SetBackgroundSource)(
                                windows_core::Interface::as_raw(self),
                                value,
                            )
                            .ok()
                        }
                    }
                    pub fn TintColor(&self) -> windows_core::Result<super::super::Color> {
                        unsafe {
                            let mut result__ = core::mem::zeroed();
                            (windows_core::Interface::vtable(self).TintColor)(
                                windows_core::Interface::as_raw(self),
                                &mut result__,
                            )
                            .map(|| result__)
                        }
                    }
                    pub fn SetTintColor(
                        &self,
                        value: super::super::Color,
                    ) -> windows_core::Result<()> {
                        unsafe {
                            (windows_core::Interface::vtable(self).SetTintColor)(
                                windows_core::Interface::as_raw(self),
                                value,
                            )
                            .ok()
                        }
                    }
                    pub fn TintOpacity(&self) -> windows_core::Result<f64> {
                        unsafe {
                            let mut result__ = core::mem::zeroed();
                            (windows_core::Interface::vtable(self).TintOpacity)(
                                windows_core::Interface::as_raw(self),
                                &mut result__,
                            )
                            .map(|| result__)
                        }
                    }
                    pub fn SetTintOpacity(&self, value: f64) -> windows_core::Result<()> {
                        unsafe {
                            (windows_core::Interface::vtable(self).SetTintOpacity)(
                                windows_core::Interface::as_raw(self),
                                value,
                            )
                            .ok()
                        }
                    }
                }
                #[repr(C)]
                pub struct IAcrylicBrush_Vtbl {
                    pub base__: windows_core::IInspectable_Vtbl,
                    pub BackgroundSource: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        *mut AcrylicBackgroundSource,
                    )
                        -> windows_core::HRESULT,
                    pub SetBackgroundSource: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        AcrylicBackgroundSource,
                    )
                        -> windows_core::HRESULT,
                    pub TintColor: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        *mut super::super::Color,
                    )
                        -> windows_core::HRESULT,
                    pub SetTintColor: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        super::super::Color,
                    )
                        -> windows_core::HRESULT,
                    pub TintOpacity: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        *mut f64,
                    )
                        -> windows_core::HRESULT,
                    pub SetTintOpacity: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        f64,
                    )
                        -> windows_core::HRESULT,
                }
                windows_core::imp::define_winrt_interface!(
                    IAcrylicBrushFactory,
                    IAcrylicBrushFactory_Vtbl,
                    0x81a32568_f6cc_4013_8363_928ae23b7a61
                );
                #[repr(C)]
                pub struct IAcrylicBrushFactory_Vtbl {
                    pub base__: windows_core::IInspectable_Vtbl,
                    pub CreateInstance: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        *mut core::ffi::c_void,
                        *mut *mut core::ffi::c_void,
                        *mut *mut core::ffi::c_void,
                    )
                        -> windows_core::HRESULT,
                }
                windows_core::imp::define_winrt_interface!(
                    IBezierSegment,
                    IBezierSegment_Vtbl,
                    0xaf4bb9ee_8984_49b7_81df_3f35994b95eb
                );
                impl IBezierSegment {
                    pub fn Point1(
                        &self,
                    ) -> windows_core::Result<super::super::super::Foundation::Point>
                    {
                        unsafe {
                            let mut result__ = core::mem::zeroed();
                            (windows_core::Interface::vtable(self).Point1)(
                                windows_core::Interface::as_raw(self),
                                &mut result__,
                            )
                            .map(|| result__)
                        }
                    }
                    pub fn SetPoint1(
                        &self,
                        value: super::super::super::Foundation::Point,
                    ) -> windows_core::Result<()> {
                        unsafe {
                            (windows_core::Interface::vtable(self).SetPoint1)(
                                windows_core::Interface::as_raw(self),
                                value,
                            )
                            .ok()
                        }
                    }
                    pub fn Point2(
                        &self,
                    ) -> windows_core::Result<super::super::super::Foundation::Point>
                    {
                        unsafe {
                            let mut result__ = core::mem::zeroed();
                            (windows_core::Interface::vtable(self).Point2)(
                                windows_core::Interface::as_raw(self),
                                &mut result__,
                            )
                            .map(|| result__)
                        }
                    }
                    pub fn SetPoint2(
                        &self,
                        value: super::super::super::Foundation::Point,
                    ) -> windows_core::Result<()> {
                        unsafe {
                            (windows_core::Interface::vtable(self).SetPoint2)(
                                windows_core::Interface::as_raw(self),
                                value,
                            )
                            .ok()
                        }
                    }
                    pub fn Point3(
                        &self,
                    ) -> windows_core::Result<super::super::super::Foundation::Point>
                    {
                        unsafe {
                            let mut result__ = core::mem::zeroed();
                            (windows_core::Interface::vtable(self).Point3)(
                                windows_core::Interface::as_raw(self),
                                &mut result__,
                            )
                            .map(|| result__)
                        }
                    }
                    pub fn SetPoint3(
                        &self,
                        value: super::super::super::Foundation::Point,
                    ) -> windows_core::Result<()> {
                        unsafe {
                            (windows_core::Interface::vtable(self).SetPoint3)(
                                windows_core::Interface::as_raw(self),
                                value,
                            )
                            .ok()
                        }
                    }
                }
                #[repr(C)]
                pub struct IBezierSegment_Vtbl {
                    pub base__: windows_core::IInspectable_Vtbl,
                    pub Point1: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        *mut super::super::super::Foundation::Point,
                    )
                        -> windows_core::HRESULT,
                    pub SetPoint1: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        super::super::super::Foundation::Point,
                    )
                        -> windows_core::HRESULT,
                    pub Point2: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        *mut super::super::super::Foundation::Point,
                    )
                        -> windows_core::HRESULT,
                    pub SetPoint2: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        super::super::super::Foundation::Point,
                    )
                        -> windows_core::HRESULT,
                    pub Point3: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        *mut super::super::super::Foundation::Point,
                    )
                        -> windows_core::HRESULT,
                    pub SetPoint3: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        super::super::super::Foundation::Point,
                    )
                        -> windows_core::HRESULT,
                }
                windows_core::imp::define_winrt_interface!(
                    IBrush,
                    IBrush_Vtbl,
                    0x8806a321_1e06_422c_a1cc_01696559e021
                );
                impl IBrush {
                    pub fn Opacity(&self) -> windows_core::Result<f64> {
                        unsafe {
                            let mut result__ = core::mem::zeroed();
                            (windows_core::Interface::vtable(self).Opacity)(
                                windows_core::Interface::as_raw(self),
                                &mut result__,
                            )
                            .map(|| result__)
                        }
                    }
                    pub fn SetOpacity(&self, value: f64) -> windows_core::Result<()> {
                        unsafe {
                            (windows_core::Interface::vtable(self).SetOpacity)(
                                windows_core::Interface::as_raw(self),
                                value,
                            )
                            .ok()
                        }
                    }
                }
                #[repr(C)]
                pub struct IBrush_Vtbl {
                    pub base__: windows_core::IInspectable_Vtbl,
                    pub Opacity: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        *mut f64,
                    )
                        -> windows_core::HRESULT,
                    pub SetOpacity: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        f64,
                    )
                        -> windows_core::HRESULT,
                }
                windows_core::imp::define_winrt_interface!(
                    IGeneralTransform,
                    IGeneralTransform_Vtbl,
                    0xa06798b7_a2ec_415f_ade2_eade9333f2c7
                );
                impl IGeneralTransform {
                    pub fn TransformBounds(
                        &self,
                        rect: super::super::super::Foundation::Rect,
                    ) -> windows_core::Result<super::super::super::Foundation::Rect>
                    {
                        unsafe {
                            let mut result__ = core::mem::zeroed();
                            (windows_core::Interface::vtable(self).TransformBounds)(
                                windows_core::Interface::as_raw(self),
                                rect,
                                &mut result__,
                            )
                            .map(|| result__)
                        }
                    }
                }
                #[repr(C)]
                pub struct IGeneralTransform_Vtbl {
                    pub base__: windows_core::IInspectable_Vtbl,
                    Inverse: usize,
                    TransformPoint: usize,
                    TryTransform: usize,
                    pub TransformBounds: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        super::super::super::Foundation::Rect,
                        *mut super::super::super::Foundation::Rect,
                    )
                        -> windows_core::HRESULT,
                }
                windows_core::imp::define_winrt_interface!(
                    IGeometry,
                    IGeometry_Vtbl,
                    0xfa123889_0acd_417b_b62d_5ca1bf4dfc0e
                );
                #[repr(C)]
                pub struct IGeometry_Vtbl {
                    pub base__: windows_core::IInspectable_Vtbl,
                }
                windows_core::imp::define_winrt_interface!(
                    IImageSource,
                    IImageSource_Vtbl,
                    0x737ef309_ea41_4d96_a71c_98e98efcab07
                );
                #[repr(C)]
                pub struct IImageSource_Vtbl {
                    pub base__: windows_core::IInspectable_Vtbl,
                }
                windows_core::imp::define_winrt_interface!(
                    ILineSegment,
                    ILineSegment_Vtbl,
                    0xef6a2e25_3ff0_4420_a411_7182a4cecb15
                );
                impl ILineSegment {
                    pub fn Point(
                        &self,
                    ) -> windows_core::Result<super::super::super::Foundation::Point>
                    {
                        unsafe {
                            let mut result__ = core::mem::zeroed();
                            (windows_core::Interface::vtable(self).Point)(
                                windows_core::Interface::as_raw(self),
                                &mut result__,
                            )
                            .map(|| result__)
                        }
                    }
                    pub fn SetPoint(
                        &self,
                        value: super::super::super::Foundation::Point,
                    ) -> windows_core::Result<()> {
                        unsafe {
                            (windows_core::Interface::vtable(self).SetPoint)(
                                windows_core::Interface::as_raw(self),
                                value,
                            )
                            .ok()
                        }
                    }
                }
                #[repr(C)]
                pub struct ILineSegment_Vtbl {
                    pub base__: windows_core::IInspectable_Vtbl,
                    pub Point: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        *mut super::super::super::Foundation::Point,
                    )
                        -> windows_core::HRESULT,
                    pub SetPoint: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        super::super::super::Foundation::Point,
                    )
                        -> windows_core::HRESULT,
                }
                windows_core::imp::define_winrt_interface!(
                    IPathFigure,
                    IPathFigure_Vtbl,
                    0x5d955c8c_5fa9_4dda_a3cc_10fcdcaa20d7
                );
                impl IPathFigure {
                    pub fn Segments(&self) -> windows_core::Result<PathSegmentCollection> {
                        unsafe {
                            let mut result__ = core::mem::zeroed();
                            (windows_core::Interface::vtable(self).Segments)(
                                windows_core::Interface::as_raw(self),
                                &mut result__,
                            )
                            .and_then(|| windows_core::imp::from_abi(result__))
                        }
                    }
                    pub fn SetSegments<P0>(&self, value: P0) -> windows_core::Result<()>
                    where
                        P0: windows_core::Param<PathSegmentCollection>,
                    {
                        unsafe {
                            (windows_core::Interface::vtable(self).SetSegments)(
                                windows_core::Interface::as_raw(self),
                                value.param().abi(),
                            )
                            .ok()
                        }
                    }
                    pub fn StartPoint(
                        &self,
                    ) -> windows_core::Result<super::super::super::Foundation::Point>
                    {
                        unsafe {
                            let mut result__ = core::mem::zeroed();
                            (windows_core::Interface::vtable(self).StartPoint)(
                                windows_core::Interface::as_raw(self),
                                &mut result__,
                            )
                            .map(|| result__)
                        }
                    }
                    pub fn SetStartPoint(
                        &self,
                        value: super::super::super::Foundation::Point,
                    ) -> windows_core::Result<()> {
                        unsafe {
                            (windows_core::Interface::vtable(self).SetStartPoint)(
                                windows_core::Interface::as_raw(self),
                                value,
                            )
                            .ok()
                        }
                    }
                    pub fn IsClosed(&self) -> windows_core::Result<bool> {
                        unsafe {
                            let mut result__ = core::mem::zeroed();
                            (windows_core::Interface::vtable(self).IsClosed)(
                                windows_core::Interface::as_raw(self),
                                &mut result__,
                            )
                            .map(|| result__)
                        }
                    }
                    pub fn SetIsClosed(&self, value: bool) -> windows_core::Result<()> {
                        unsafe {
                            (windows_core::Interface::vtable(self).SetIsClosed)(
                                windows_core::Interface::as_raw(self),
                                value,
                            )
                            .ok()
                        }
                    }
                }
                #[repr(C)]
                pub struct IPathFigure_Vtbl {
                    pub base__: windows_core::IInspectable_Vtbl,
                    pub Segments: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        *mut *mut core::ffi::c_void,
                    )
                        -> windows_core::HRESULT,
                    pub SetSegments: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        *mut core::ffi::c_void,
                    )
                        -> windows_core::HRESULT,
                    pub StartPoint: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        *mut super::super::super::Foundation::Point,
                    )
                        -> windows_core::HRESULT,
                    pub SetStartPoint: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        super::super::super::Foundation::Point,
                    )
                        -> windows_core::HRESULT,
                    pub IsClosed: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        *mut bool,
                    )
                        -> windows_core::HRESULT,
                    pub SetIsClosed: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        bool,
                    )
                        -> windows_core::HRESULT,
                }
                windows_core::imp::define_winrt_interface!(
                    IPathGeometry,
                    IPathGeometry_Vtbl,
                    0x081b9df8_bae6_4bcb_813c_bde0e46dc8b7
                );
                impl IPathGeometry {
                    pub fn Figures(&self) -> windows_core::Result<PathFigureCollection> {
                        unsafe {
                            let mut result__ = core::mem::zeroed();
                            (windows_core::Interface::vtable(self).Figures)(
                                windows_core::Interface::as_raw(self),
                                &mut result__,
                            )
                            .and_then(|| windows_core::imp::from_abi(result__))
                        }
                    }
                    pub fn SetFigures<P0>(&self, value: P0) -> windows_core::Result<()>
                    where
                        P0: windows_core::Param<PathFigureCollection>,
                    {
                        unsafe {
                            (windows_core::Interface::vtable(self).SetFigures)(
                                windows_core::Interface::as_raw(self),
                                value.param().abi(),
                            )
                            .ok()
                        }
                    }
                }
                #[repr(C)]
                pub struct IPathGeometry_Vtbl {
                    pub base__: windows_core::IInspectable_Vtbl,
                    FillRule: usize,
                    SetFillRule: usize,
                    pub Figures: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        *mut *mut core::ffi::c_void,
                    )
                        -> windows_core::HRESULT,
                    pub SetFigures: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        *mut core::ffi::c_void,
                    )
                        -> windows_core::HRESULT,
                }
                windows_core::imp::define_winrt_interface!(
                    IPathSegment,
                    IPathSegment_Vtbl,
                    0xfcfa71cf_9ce3_474f_8157_10b6435a616b
                );
                #[repr(C)]
                pub struct IPathSegment_Vtbl {
                    pub base__: windows_core::IInspectable_Vtbl,
                }
                windows_core::imp::define_winrt_interface!(
                    ISolidColorBrush,
                    ISolidColorBrush_Vtbl,
                    0x9d850850_66f3_48df_9a8f_824bd5e070af
                );
                impl ISolidColorBrush {
                    pub fn Color(&self) -> windows_core::Result<super::super::Color> {
                        unsafe {
                            let mut result__ = core::mem::zeroed();
                            (windows_core::Interface::vtable(self).Color)(
                                windows_core::Interface::as_raw(self),
                                &mut result__,
                            )
                            .map(|| result__)
                        }
                    }
                    pub fn SetColor(&self, value: super::super::Color) -> windows_core::Result<()> {
                        unsafe {
                            (windows_core::Interface::vtable(self).SetColor)(
                                windows_core::Interface::as_raw(self),
                                value,
                            )
                            .ok()
                        }
                    }
                }
                #[repr(C)]
                pub struct ISolidColorBrush_Vtbl {
                    pub base__: windows_core::IInspectable_Vtbl,
                    pub Color: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        *mut super::super::Color,
                    )
                        -> windows_core::HRESULT,
                    pub SetColor: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        super::super::Color,
                    )
                        -> windows_core::HRESULT,
                }
                windows_core::imp::define_winrt_interface!(
                    IVisualTreeHelper,
                    IVisualTreeHelper_Vtbl,
                    0x24b935e3_52c7_4141_8bac_a73d06130569
                );
                #[repr(C)]
                pub struct IVisualTreeHelper_Vtbl {
                    pub base__: windows_core::IInspectable_Vtbl,
                }
                windows_core::imp::define_winrt_interface!(
                    IVisualTreeHelperStatics,
                    IVisualTreeHelperStatics_Vtbl,
                    0xe75758c4_d25d_4b1d_971f_596f17f12baa
                );
                #[repr(C)]
                pub struct IVisualTreeHelperStatics_Vtbl {
                    pub base__: windows_core::IInspectable_Vtbl,
                    FindElementsInHostCoordinatesPoint: usize,
                    FindElementsInHostCoordinatesRect: usize,
                    FindAllElementsInHostCoordinatesPoint: usize,
                    FindAllElementsInHostCoordinatesRect: usize,
                    pub GetChild: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        *mut core::ffi::c_void,
                        i32,
                        *mut *mut core::ffi::c_void,
                    )
                        -> windows_core::HRESULT,
                    pub GetChildrenCount: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        *mut core::ffi::c_void,
                        *mut i32,
                    )
                        -> windows_core::HRESULT,
                    pub GetParent: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        *mut core::ffi::c_void,
                        *mut *mut core::ffi::c_void,
                    )
                        -> windows_core::HRESULT,
                }
                windows_core::imp::define_winrt_interface!(
                    IXamlCompositionBrushBase,
                    IXamlCompositionBrushBase_Vtbl,
                    0x03e432d9_b35c_4a79_811c_c5652004da0e
                );
                impl IXamlCompositionBrushBase {
                    pub fn FallbackColor(&self) -> windows_core::Result<super::super::Color> {
                        unsafe {
                            let mut result__ = core::mem::zeroed();
                            (windows_core::Interface::vtable(self).FallbackColor)(
                                windows_core::Interface::as_raw(self),
                                &mut result__,
                            )
                            .map(|| result__)
                        }
                    }
                    pub fn SetFallbackColor(
                        &self,
                        value: super::super::Color,
                    ) -> windows_core::Result<()> {
                        unsafe {
                            (windows_core::Interface::vtable(self).SetFallbackColor)(
                                windows_core::Interface::as_raw(self),
                                value,
                            )
                            .ok()
                        }
                    }
                }
                #[repr(C)]
                pub struct IXamlCompositionBrushBase_Vtbl {
                    pub base__: windows_core::IInspectable_Vtbl,
                    pub FallbackColor: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        *mut super::super::Color,
                    )
                        -> windows_core::HRESULT,
                    pub SetFallbackColor: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        super::super::Color,
                    )
                        -> windows_core::HRESULT,
                }
                #[repr(transparent)]
                #[derive(Clone, Debug, Eq, PartialEq)]
                pub struct ImageSource(windows_core::IUnknown);
                windows_core::imp::interface_hierarchy!(
                    ImageSource,
                    windows_core::IUnknown,
                    windows_core::IInspectable
                );
                windows_core::imp::required_hierarchy!(ImageSource, super::DependencyObject);
                impl windows_core::RuntimeType for ImageSource {
                    const SIGNATURE: windows_core::imp::ConstBuffer =
                        windows_core::imp::ConstBuffer::for_class::<Self, IImageSource>();
                }
                unsafe impl windows_core::Interface for ImageSource {
                    type Vtable = <IImageSource as windows_core::Interface>::Vtable;
                    const IID: windows_core::GUID = <IImageSource as windows_core::Interface>::IID;
                    const INSPECTABLE: bool = true;
                }
                impl core::ops::Deref for ImageSource {
                    type Target = IImageSource;
                    fn deref(&self) -> &Self::Target {
                        unsafe { core::mem::transmute(self) }
                    }
                }
                impl windows_core::RuntimeName for ImageSource {
                    const NAME: &'static str = "Windows.UI.Xaml.Media.ImageSource";
                }
                unsafe impl Send for ImageSource {}
                unsafe impl Sync for ImageSource {}
                #[repr(transparent)]
                #[derive(Clone, Debug, Eq, PartialEq)]
                pub struct LineSegment(windows_core::IUnknown);
                windows_core::imp::interface_hierarchy!(
                    LineSegment,
                    windows_core::IUnknown,
                    windows_core::IInspectable
                );
                windows_core::imp::required_hierarchy!(
                    LineSegment,
                    PathSegment,
                    super::DependencyObject
                );
                impl LineSegment {
                    pub fn new() -> windows_core::Result<Self> {
                        Self::IActivationFactory(|f| f.ActivateInstance::<Self>())
                    }
                    fn IActivationFactory<
                        R,
                        F: FnOnce(&windows_core::imp::IGenericFactory) -> windows_core::Result<R>,
                    >(
                        callback: F,
                    ) -> windows_core::Result<R> {
                        static SHARED: windows_core::imp::FactoryCache<
                            LineSegment,
                            windows_core::imp::IGenericFactory,
                        > = windows_core::imp::FactoryCache::new();
                        SHARED.call(callback)
                    }
                }
                impl windows_core::RuntimeType for LineSegment {
                    const SIGNATURE: windows_core::imp::ConstBuffer =
                        windows_core::imp::ConstBuffer::for_class::<Self, ILineSegment>();
                }
                unsafe impl windows_core::Interface for LineSegment {
                    type Vtable = <ILineSegment as windows_core::Interface>::Vtable;
                    const IID: windows_core::GUID = <ILineSegment as windows_core::Interface>::IID;
                    const INSPECTABLE: bool = true;
                }
                impl core::ops::Deref for LineSegment {
                    type Target = ILineSegment;
                    fn deref(&self) -> &Self::Target {
                        unsafe { core::mem::transmute(self) }
                    }
                }
                impl windows_core::RuntimeName for LineSegment {
                    const NAME: &'static str = "Windows.UI.Xaml.Media.LineSegment";
                }
                unsafe impl Send for LineSegment {}
                unsafe impl Sync for LineSegment {}
                #[repr(transparent)]
                #[derive(Clone, Debug, Eq, PartialEq)]
                pub struct PathFigure(windows_core::IUnknown);
                windows_core::imp::interface_hierarchy!(
                    PathFigure,
                    windows_core::IUnknown,
                    windows_core::IInspectable
                );
                windows_core::imp::required_hierarchy!(PathFigure, super::DependencyObject);
                impl PathFigure {
                    pub fn new() -> windows_core::Result<Self> {
                        Self::IActivationFactory(|f| f.ActivateInstance::<Self>())
                    }
                    fn IActivationFactory<
                        R,
                        F: FnOnce(&windows_core::imp::IGenericFactory) -> windows_core::Result<R>,
                    >(
                        callback: F,
                    ) -> windows_core::Result<R> {
                        static SHARED: windows_core::imp::FactoryCache<
                            PathFigure,
                            windows_core::imp::IGenericFactory,
                        > = windows_core::imp::FactoryCache::new();
                        SHARED.call(callback)
                    }
                }
                impl windows_core::RuntimeType for PathFigure {
                    const SIGNATURE: windows_core::imp::ConstBuffer =
                        windows_core::imp::ConstBuffer::for_class::<Self, IPathFigure>();
                }
                unsafe impl windows_core::Interface for PathFigure {
                    type Vtable = <IPathFigure as windows_core::Interface>::Vtable;
                    const IID: windows_core::GUID = <IPathFigure as windows_core::Interface>::IID;
                    const INSPECTABLE: bool = true;
                }
                impl core::ops::Deref for PathFigure {
                    type Target = IPathFigure;
                    fn deref(&self) -> &Self::Target {
                        unsafe { core::mem::transmute(self) }
                    }
                }
                impl windows_core::RuntimeName for PathFigure {
                    const NAME: &'static str = "Windows.UI.Xaml.Media.PathFigure";
                }
                unsafe impl Send for PathFigure {}
                unsafe impl Sync for PathFigure {}
                #[repr(transparent)]
                #[derive(Clone, Debug, Eq, PartialEq)]
                pub struct PathFigureCollection(windows_core::IUnknown);
                windows_core::imp::interface_hierarchy!(
                    PathFigureCollection,
                    windows_core::IUnknown,
                    windows_core::IInspectable,
                    windows_collections::IVector<PathFigure>
                );
                impl windows_core::RuntimeType for PathFigureCollection {
                    const SIGNATURE: windows_core::imp::ConstBuffer =
                        windows_core::imp::ConstBuffer::for_class::<
                            Self,
                            windows_collections::IVector<PathFigure>,
                        >();
                }
                unsafe impl windows_core::Interface for PathFigureCollection {
                    type Vtable = < windows_collections::IVector < PathFigure > as windows_core::Interface >::Vtable ;
                    const IID: windows_core::GUID =
                        <windows_collections::IVector<PathFigure> as windows_core::Interface>::IID;
                    const INSPECTABLE: bool = true;
                }
                impl core::ops::Deref for PathFigureCollection {
                    type Target = windows_collections::IVector<PathFigure>;
                    fn deref(&self) -> &Self::Target {
                        unsafe { core::mem::transmute(self) }
                    }
                }
                impl windows_core::RuntimeName for PathFigureCollection {
                    const NAME: &'static str = "Windows.UI.Xaml.Media.PathFigureCollection";
                }
                unsafe impl Send for PathFigureCollection {}
                unsafe impl Sync for PathFigureCollection {}
                #[repr(transparent)]
                #[derive(Clone, Debug, Eq, PartialEq)]
                pub struct PathGeometry(windows_core::IUnknown);
                windows_core::imp::interface_hierarchy!(
                    PathGeometry,
                    windows_core::IUnknown,
                    windows_core::IInspectable
                );
                windows_core::imp::required_hierarchy!(
                    PathGeometry,
                    Geometry,
                    super::DependencyObject
                );
                impl PathGeometry {
                    pub fn new() -> windows_core::Result<Self> {
                        Self::IActivationFactory(|f| f.ActivateInstance::<Self>())
                    }
                    fn IActivationFactory<
                        R,
                        F: FnOnce(&windows_core::imp::IGenericFactory) -> windows_core::Result<R>,
                    >(
                        callback: F,
                    ) -> windows_core::Result<R> {
                        static SHARED: windows_core::imp::FactoryCache<
                            PathGeometry,
                            windows_core::imp::IGenericFactory,
                        > = windows_core::imp::FactoryCache::new();
                        SHARED.call(callback)
                    }
                }
                impl windows_core::RuntimeType for PathGeometry {
                    const SIGNATURE: windows_core::imp::ConstBuffer =
                        windows_core::imp::ConstBuffer::for_class::<Self, IPathGeometry>();
                }
                unsafe impl windows_core::Interface for PathGeometry {
                    type Vtable = <IPathGeometry as windows_core::Interface>::Vtable;
                    const IID: windows_core::GUID = <IPathGeometry as windows_core::Interface>::IID;
                    const INSPECTABLE: bool = true;
                }
                impl core::ops::Deref for PathGeometry {
                    type Target = IPathGeometry;
                    fn deref(&self) -> &Self::Target {
                        unsafe { core::mem::transmute(self) }
                    }
                }
                impl windows_core::RuntimeName for PathGeometry {
                    const NAME: &'static str = "Windows.UI.Xaml.Media.PathGeometry";
                }
                unsafe impl Send for PathGeometry {}
                unsafe impl Sync for PathGeometry {}
                #[repr(transparent)]
                #[derive(Clone, Debug, Eq, PartialEq)]
                pub struct PathSegment(windows_core::IUnknown);
                windows_core::imp::interface_hierarchy!(
                    PathSegment,
                    windows_core::IUnknown,
                    windows_core::IInspectable
                );
                windows_core::imp::required_hierarchy!(PathSegment, super::DependencyObject);
                impl windows_core::RuntimeType for PathSegment {
                    const SIGNATURE: windows_core::imp::ConstBuffer =
                        windows_core::imp::ConstBuffer::for_class::<Self, IPathSegment>();
                }
                unsafe impl windows_core::Interface for PathSegment {
                    type Vtable = <IPathSegment as windows_core::Interface>::Vtable;
                    const IID: windows_core::GUID = <IPathSegment as windows_core::Interface>::IID;
                    const INSPECTABLE: bool = true;
                }
                impl core::ops::Deref for PathSegment {
                    type Target = IPathSegment;
                    fn deref(&self) -> &Self::Target {
                        unsafe { core::mem::transmute(self) }
                    }
                }
                impl windows_core::RuntimeName for PathSegment {
                    const NAME: &'static str = "Windows.UI.Xaml.Media.PathSegment";
                }
                unsafe impl Send for PathSegment {}
                unsafe impl Sync for PathSegment {}
                #[repr(transparent)]
                #[derive(Clone, Debug, Eq, PartialEq)]
                pub struct PathSegmentCollection(windows_core::IUnknown);
                windows_core::imp::interface_hierarchy!(
                    PathSegmentCollection,
                    windows_core::IUnknown,
                    windows_core::IInspectable,
                    windows_collections::IVector<PathSegment>
                );
                impl windows_core::RuntimeType for PathSegmentCollection {
                    const SIGNATURE: windows_core::imp::ConstBuffer =
                        windows_core::imp::ConstBuffer::for_class::<
                            Self,
                            windows_collections::IVector<PathSegment>,
                        >();
                }
                unsafe impl windows_core::Interface for PathSegmentCollection {
                    type Vtable = < windows_collections::IVector < PathSegment > as windows_core::Interface >::Vtable ;
                    const IID: windows_core::GUID =
                        <windows_collections::IVector<PathSegment> as windows_core::Interface>::IID;
                    const INSPECTABLE: bool = true;
                }
                impl core::ops::Deref for PathSegmentCollection {
                    type Target = windows_collections::IVector<PathSegment>;
                    fn deref(&self) -> &Self::Target {
                        unsafe { core::mem::transmute(self) }
                    }
                }
                impl windows_core::RuntimeName for PathSegmentCollection {
                    const NAME: &'static str = "Windows.UI.Xaml.Media.PathSegmentCollection";
                }
                unsafe impl Send for PathSegmentCollection {}
                unsafe impl Sync for PathSegmentCollection {}
                #[repr(transparent)]
                #[derive(Clone, Debug, Eq, PartialEq)]
                pub struct SolidColorBrush(windows_core::IUnknown);
                windows_core::imp::interface_hierarchy!(
                    SolidColorBrush,
                    windows_core::IUnknown,
                    windows_core::IInspectable
                );
                windows_core::imp::required_hierarchy!(
                    SolidColorBrush,
                    Brush,
                    super::DependencyObject
                );
                impl SolidColorBrush {
                    pub fn new() -> windows_core::Result<Self> {
                        Self::IActivationFactory(|f| f.ActivateInstance::<Self>())
                    }
                    fn IActivationFactory<
                        R,
                        F: FnOnce(&windows_core::imp::IGenericFactory) -> windows_core::Result<R>,
                    >(
                        callback: F,
                    ) -> windows_core::Result<R> {
                        static SHARED: windows_core::imp::FactoryCache<
                            SolidColorBrush,
                            windows_core::imp::IGenericFactory,
                        > = windows_core::imp::FactoryCache::new();
                        SHARED.call(callback)
                    }
                }
                impl windows_core::RuntimeType for SolidColorBrush {
                    const SIGNATURE: windows_core::imp::ConstBuffer =
                        windows_core::imp::ConstBuffer::for_class::<Self, ISolidColorBrush>();
                }
                unsafe impl windows_core::Interface for SolidColorBrush {
                    type Vtable = <ISolidColorBrush as windows_core::Interface>::Vtable;
                    const IID: windows_core::GUID =
                        <ISolidColorBrush as windows_core::Interface>::IID;
                    const INSPECTABLE: bool = true;
                }
                impl core::ops::Deref for SolidColorBrush {
                    type Target = ISolidColorBrush;
                    fn deref(&self) -> &Self::Target {
                        unsafe { core::mem::transmute(self) }
                    }
                }
                impl windows_core::RuntimeName for SolidColorBrush {
                    const NAME: &'static str = "Windows.UI.Xaml.Media.SolidColorBrush";
                }
                unsafe impl Send for SolidColorBrush {}
                unsafe impl Sync for SolidColorBrush {}
                #[repr(transparent)]
                #[derive(Clone, Debug, Eq, PartialEq)]
                pub struct VisualTreeHelper(windows_core::IUnknown);
                windows_core::imp::interface_hierarchy!(
                    VisualTreeHelper,
                    windows_core::IUnknown,
                    windows_core::IInspectable
                );
                impl VisualTreeHelper {
                    pub fn GetChild<P0>(
                        reference: P0,
                        childindex: i32,
                    ) -> windows_core::Result<super::DependencyObject>
                    where
                        P0: windows_core::Param<super::DependencyObject>,
                    {
                        Self::IVisualTreeHelperStatics(|this| unsafe {
                            let mut result__ = core::mem::zeroed();
                            (windows_core::Interface::vtable(this).GetChild)(
                                windows_core::Interface::as_raw(this),
                                reference.param().abi(),
                                childindex,
                                &mut result__,
                            )
                            .and_then(|| windows_core::imp::from_abi(result__))
                        })
                    }
                    pub fn GetChildrenCount<P0>(reference: P0) -> windows_core::Result<i32>
                    where
                        P0: windows_core::Param<super::DependencyObject>,
                    {
                        Self::IVisualTreeHelperStatics(|this| unsafe {
                            let mut result__ = core::mem::zeroed();
                            (windows_core::Interface::vtable(this).GetChildrenCount)(
                                windows_core::Interface::as_raw(this),
                                reference.param().abi(),
                                &mut result__,
                            )
                            .map(|| result__)
                        })
                    }
                    pub fn GetParent<P0>(
                        reference: P0,
                    ) -> windows_core::Result<super::DependencyObject>
                    where
                        P0: windows_core::Param<super::DependencyObject>,
                    {
                        Self::IVisualTreeHelperStatics(|this| unsafe {
                            let mut result__ = core::mem::zeroed();
                            (windows_core::Interface::vtable(this).GetParent)(
                                windows_core::Interface::as_raw(this),
                                reference.param().abi(),
                                &mut result__,
                            )
                            .and_then(|| windows_core::imp::from_abi(result__))
                        })
                    }
                    fn IVisualTreeHelperStatics<
                        R,
                        F: FnOnce(&IVisualTreeHelperStatics) -> windows_core::Result<R>,
                    >(
                        callback: F,
                    ) -> windows_core::Result<R> {
                        static SHARED: windows_core::imp::FactoryCache<
                            VisualTreeHelper,
                            IVisualTreeHelperStatics,
                        > = windows_core::imp::FactoryCache::new();
                        SHARED.call(callback)
                    }
                }
                impl windows_core::RuntimeType for VisualTreeHelper {
                    const SIGNATURE: windows_core::imp::ConstBuffer =
                        windows_core::imp::ConstBuffer::for_class::<Self, IVisualTreeHelper>();
                }
                unsafe impl windows_core::Interface for VisualTreeHelper {
                    type Vtable = <IVisualTreeHelper as windows_core::Interface>::Vtable;
                    const IID: windows_core::GUID =
                        <IVisualTreeHelper as windows_core::Interface>::IID;
                    const INSPECTABLE: bool = true;
                }
                impl core::ops::Deref for VisualTreeHelper {
                    type Target = IVisualTreeHelper;
                    fn deref(&self) -> &Self::Target {
                        unsafe { core::mem::transmute(self) }
                    }
                }
                impl windows_core::RuntimeName for VisualTreeHelper {
                    const NAME: &'static str = "Windows.UI.Xaml.Media.VisualTreeHelper";
                }
                unsafe impl Send for VisualTreeHelper {}
                unsafe impl Sync for VisualTreeHelper {}
                #[repr(transparent)]
                #[derive(Clone, Debug, Eq, PartialEq)]
                pub struct XamlCompositionBrushBase(windows_core::IUnknown);
                windows_core::imp::interface_hierarchy!(
                    XamlCompositionBrushBase,
                    windows_core::IUnknown,
                    windows_core::IInspectable
                );
                windows_core::imp::required_hierarchy!(
                    XamlCompositionBrushBase,
                    Brush,
                    super::DependencyObject
                );
                impl windows_core::RuntimeType for XamlCompositionBrushBase {
                    const SIGNATURE: windows_core::imp::ConstBuffer =
                        windows_core::imp::ConstBuffer::for_class::<Self, IXamlCompositionBrushBase>(
                        );
                }
                unsafe impl windows_core::Interface for XamlCompositionBrushBase {
                    type Vtable = <IXamlCompositionBrushBase as windows_core::Interface>::Vtable;
                    const IID: windows_core::GUID =
                        <IXamlCompositionBrushBase as windows_core::Interface>::IID;
                    const INSPECTABLE: bool = true;
                }
                impl core::ops::Deref for XamlCompositionBrushBase {
                    type Target = IXamlCompositionBrushBase;
                    fn deref(&self) -> &Self::Target {
                        unsafe { core::mem::transmute(self) }
                    }
                }
                impl windows_core::RuntimeName for XamlCompositionBrushBase {
                    const NAME: &'static str = "Windows.UI.Xaml.Media.XamlCompositionBrushBase";
                }
                unsafe impl Send for XamlCompositionBrushBase {}
                unsafe impl Sync for XamlCompositionBrushBase {}
                pub mod Imaging {
                    #[repr(transparent)]
                    #[derive(Clone, Debug, Eq, PartialEq)]
                    pub struct BitmapSource(windows_core::IUnknown);
                    windows_core::imp::interface_hierarchy!(
                        BitmapSource,
                        windows_core::IUnknown,
                        windows_core::IInspectable
                    );
                    windows_core::imp::required_hierarchy!(
                        BitmapSource,
                        super::ImageSource,
                        super::super::DependencyObject
                    );
                    impl windows_core::RuntimeType for BitmapSource {
                        const SIGNATURE: windows_core::imp::ConstBuffer =
                            windows_core::imp::ConstBuffer::for_class::<Self, IBitmapSource>();
                    }
                    unsafe impl windows_core::Interface for BitmapSource {
                        type Vtable = <IBitmapSource as windows_core::Interface>::Vtable;
                        const IID: windows_core::GUID =
                            <IBitmapSource as windows_core::Interface>::IID;
                        const INSPECTABLE: bool = true;
                    }
                    impl core::ops::Deref for BitmapSource {
                        type Target = IBitmapSource;
                        fn deref(&self) -> &Self::Target {
                            unsafe { core::mem::transmute(self) }
                        }
                    }
                    impl windows_core::RuntimeName for BitmapSource {
                        const NAME: &'static str = "Windows.UI.Xaml.Media.Imaging.BitmapSource";
                    }
                    unsafe impl Send for BitmapSource {}
                    unsafe impl Sync for BitmapSource {}
                    windows_core::imp::define_winrt_interface!(
                        IBitmapSource,
                        IBitmapSource_Vtbl,
                        0x23d86411_202f_41b2_8c5b_a8a3b333800b
                    );
                    #[repr(C)]
                    pub struct IBitmapSource_Vtbl {
                        pub base__: windows_core::IInspectable_Vtbl,
                    }
                    windows_core::imp::define_winrt_interface!(
                        IWriteableBitmap,
                        IWriteableBitmap_Vtbl,
                        0xbf0b7e6f_df7c_4a85_8413_a1216285835c
                    );
                    impl IWriteableBitmap {
                        pub fn PixelBuffer(
                            &self,
                        ) -> windows_core::Result<
                            super::super::super::super::Storage::Streams::IBuffer,
                        > {
                            unsafe {
                                let mut result__ = core::mem::zeroed();
                                (windows_core::Interface::vtable(self).PixelBuffer)(
                                    windows_core::Interface::as_raw(self),
                                    &mut result__,
                                )
                                .and_then(|| windows_core::imp::from_abi(result__))
                            }
                        }
                        pub fn Invalidate(&self) -> windows_core::Result<()> {
                            unsafe {
                                (windows_core::Interface::vtable(self).Invalidate)(
                                    windows_core::Interface::as_raw(self),
                                )
                                .ok()
                            }
                        }
                    }
                    #[repr(C)]
                    pub struct IWriteableBitmap_Vtbl {
                        pub base__: windows_core::IInspectable_Vtbl,
                        pub PixelBuffer: unsafe extern "system" fn(
                            *mut core::ffi::c_void,
                            *mut *mut core::ffi::c_void,
                        )
                            -> windows_core::HRESULT,
                        pub Invalidate: unsafe extern "system" fn(
                            *mut core::ffi::c_void,
                        )
                            -> windows_core::HRESULT,
                    }
                    windows_core::imp::define_winrt_interface!(
                        IWriteableBitmapFactory,
                        IWriteableBitmapFactory_Vtbl,
                        0x5563ebb1_3ef2_42c5_9c6d_1cf5dcc041ff
                    );
                    #[repr(C)]
                    pub struct IWriteableBitmapFactory_Vtbl {
                        pub base__: windows_core::IInspectable_Vtbl,
                        pub CreateInstanceWithDimensions:
                            unsafe extern "system" fn(
                                *mut core::ffi::c_void,
                                i32,
                                i32,
                                *mut *mut core::ffi::c_void,
                            )
                                -> windows_core::HRESULT,
                    }
                    #[repr(transparent)]
                    #[derive(Clone, Debug, Eq, PartialEq)]
                    pub struct WriteableBitmap(windows_core::IUnknown);
                    windows_core::imp::interface_hierarchy!(
                        WriteableBitmap,
                        windows_core::IUnknown,
                        windows_core::IInspectable
                    );
                    windows_core::imp::required_hierarchy!(
                        WriteableBitmap,
                        BitmapSource,
                        super::ImageSource,
                        super::super::DependencyObject
                    );
                    impl WriteableBitmap {
                        pub fn CreateInstanceWithDimensions(
                            pixelwidth: i32,
                            pixelheight: i32,
                        ) -> windows_core::Result<Self> {
                            Self::IWriteableBitmapFactory(|this| unsafe {
                                let mut result__ = core::mem::zeroed();
                                (windows_core::Interface::vtable (this) . CreateInstanceWithDimensions) (windows_core::Interface::as_raw (this) , pixelwidth , pixelheight , & mut result__) . and_then (|| windows_core::imp::from_abi (result__))
                            })
                        }
                        fn IWriteableBitmapFactory<
                            R,
                            F: FnOnce(&IWriteableBitmapFactory) -> windows_core::Result<R>,
                        >(
                            callback: F,
                        ) -> windows_core::Result<R> {
                            static SHARED: windows_core::imp::FactoryCache<
                                WriteableBitmap,
                                IWriteableBitmapFactory,
                            > = windows_core::imp::FactoryCache::new();
                            SHARED.call(callback)
                        }
                    }
                    impl windows_core::RuntimeType for WriteableBitmap {
                        const SIGNATURE: windows_core::imp::ConstBuffer =
                            windows_core::imp::ConstBuffer::for_class::<Self, IWriteableBitmap>();
                    }
                    unsafe impl windows_core::Interface for WriteableBitmap {
                        type Vtable = <IWriteableBitmap as windows_core::Interface>::Vtable;
                        const IID: windows_core::GUID =
                            <IWriteableBitmap as windows_core::Interface>::IID;
                        const INSPECTABLE: bool = true;
                    }
                    impl core::ops::Deref for WriteableBitmap {
                        type Target = IWriteableBitmap;
                        fn deref(&self) -> &Self::Target {
                            unsafe { core::mem::transmute(self) }
                        }
                    }
                    impl windows_core::RuntimeName for WriteableBitmap {
                        const NAME: &'static str = "Windows.UI.Xaml.Media.Imaging.WriteableBitmap";
                    }
                    unsafe impl Send for WriteableBitmap {}
                    unsafe impl Sync for WriteableBitmap {}
                }
            }
            pub mod Shapes {
                windows_core::imp::define_winrt_interface!(
                    IPath,
                    IPath_Vtbl,
                    0x78883609_3d57_4f3c_b8a5_6cabcac9711f
                );
                impl IPath {
                    pub fn Data(&self) -> windows_core::Result<super::Media::Geometry> {
                        unsafe {
                            let mut result__ = core::mem::zeroed();
                            (windows_core::Interface::vtable(self).Data)(
                                windows_core::Interface::as_raw(self),
                                &mut result__,
                            )
                            .and_then(|| windows_core::imp::from_abi(result__))
                        }
                    }
                    pub fn SetData<P0>(&self, value: P0) -> windows_core::Result<()>
                    where
                        P0: windows_core::Param<super::Media::Geometry>,
                    {
                        unsafe {
                            (windows_core::Interface::vtable(self).SetData)(
                                windows_core::Interface::as_raw(self),
                                value.param().abi(),
                            )
                            .ok()
                        }
                    }
                }
                #[repr(C)]
                pub struct IPath_Vtbl {
                    pub base__: windows_core::IInspectable_Vtbl,
                    pub Data: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        *mut *mut core::ffi::c_void,
                    )
                        -> windows_core::HRESULT,
                    pub SetData: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        *mut core::ffi::c_void,
                    )
                        -> windows_core::HRESULT,
                }
                windows_core::imp::define_winrt_interface!(
                    IPathFactory,
                    IPathFactory_Vtbl,
                    0x2340a4e3_5a86_4fc6_9a50_cbb93b828766
                );
                #[repr(C)]
                pub struct IPathFactory_Vtbl {
                    pub base__: windows_core::IInspectable_Vtbl,
                    pub CreateInstance: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        *mut core::ffi::c_void,
                        *mut *mut core::ffi::c_void,
                        *mut *mut core::ffi::c_void,
                    )
                        -> windows_core::HRESULT,
                }
                windows_core::imp::define_winrt_interface!(
                    IRectangle,
                    IRectangle_Vtbl,
                    0x855bc230_8a11_4e18_a136_4bc21c7827b0
                );
                #[repr(C)]
                pub struct IRectangle_Vtbl {
                    pub base__: windows_core::IInspectable_Vtbl,
                }
                windows_core::imp::define_winrt_interface!(
                    IShape,
                    IShape_Vtbl,
                    0x786f2b75_9aa0_454d_ae06_a2466e37c832
                );
                impl IShape {
                    pub fn Fill(&self) -> windows_core::Result<super::Media::Brush> {
                        unsafe {
                            let mut result__ = core::mem::zeroed();
                            (windows_core::Interface::vtable(self).Fill)(
                                windows_core::Interface::as_raw(self),
                                &mut result__,
                            )
                            .and_then(|| windows_core::imp::from_abi(result__))
                        }
                    }
                    pub fn SetFill<P0>(&self, value: P0) -> windows_core::Result<()>
                    where
                        P0: windows_core::Param<super::Media::Brush>,
                    {
                        unsafe {
                            (windows_core::Interface::vtable(self).SetFill)(
                                windows_core::Interface::as_raw(self),
                                value.param().abi(),
                            )
                            .ok()
                        }
                    }
                }
                #[repr(C)]
                pub struct IShape_Vtbl {
                    pub base__: windows_core::IInspectable_Vtbl,
                    pub Fill: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        *mut *mut core::ffi::c_void,
                    )
                        -> windows_core::HRESULT,
                    pub SetFill: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        *mut core::ffi::c_void,
                    )
                        -> windows_core::HRESULT,
                }
                windows_core::imp::define_winrt_interface!(
                    IShapeStatics,
                    IShapeStatics_Vtbl,
                    0x1d7b4c55_9df3_48dc_9194_9d306faa6089
                );
                #[repr(C)]
                pub struct IShapeStatics_Vtbl {
                    pub base__: windows_core::IInspectable_Vtbl,
                    pub FillProperty: unsafe extern "system" fn(
                        *mut core::ffi::c_void,
                        *mut *mut core::ffi::c_void,
                    )
                        -> windows_core::HRESULT,
                }
                #[repr(transparent)]
                #[derive(Clone, Debug, Eq, PartialEq)]
                pub struct Path(windows_core::IUnknown);
                windows_core::imp::interface_hierarchy!(
                    Path,
                    windows_core::IUnknown,
                    windows_core::IInspectable
                );
                windows_core::imp::required_hierarchy!(
                    Path,
                    Shape,
                    super::FrameworkElement,
                    super::UIElement,
                    super::DependencyObject
                );
                impl Path {
                    pub fn new() -> windows_core::Result<Self> {
                        Self::IPathFactory(|this| unsafe {
                            let mut result__ = core::mem::zeroed();
                            (windows_core::Interface::vtable(this).CreateInstance)(
                                windows_core::Interface::as_raw(this),
                                core::ptr::null_mut(),
                                &mut None::<windows_core::IInspectable> as *mut _ as _,
                                &mut result__,
                            )
                            .and_then(|| windows_core::imp::from_abi(result__))
                        })
                    }
                    fn IPathFactory<R, F: FnOnce(&IPathFactory) -> windows_core::Result<R>>(
                        callback: F,
                    ) -> windows_core::Result<R> {
                        static SHARED: windows_core::imp::FactoryCache<Path, IPathFactory> =
                            windows_core::imp::FactoryCache::new();
                        SHARED.call(callback)
                    }
                }
                impl windows_core::RuntimeType for Path {
                    const SIGNATURE: windows_core::imp::ConstBuffer =
                        windows_core::imp::ConstBuffer::for_class::<Self, IPath>();
                }
                unsafe impl windows_core::Interface for Path {
                    type Vtable = <IPath as windows_core::Interface>::Vtable;
                    const IID: windows_core::GUID = <IPath as windows_core::Interface>::IID;
                    const INSPECTABLE: bool = true;
                }
                impl core::ops::Deref for Path {
                    type Target = IPath;
                    fn deref(&self) -> &Self::Target {
                        unsafe { core::mem::transmute(self) }
                    }
                }
                impl windows_core::RuntimeName for Path {
                    const NAME: &'static str = "Windows.UI.Xaml.Shapes.Path";
                }
                unsafe impl Send for Path {}
                unsafe impl Sync for Path {}
                #[repr(transparent)]
                #[derive(Clone, Debug, Eq, PartialEq)]
                pub struct Rectangle(windows_core::IUnknown);
                windows_core::imp::interface_hierarchy!(
                    Rectangle,
                    windows_core::IUnknown,
                    windows_core::IInspectable
                );
                windows_core::imp::required_hierarchy!(
                    Rectangle,
                    Shape,
                    super::FrameworkElement,
                    super::UIElement,
                    super::DependencyObject
                );
                impl windows_core::RuntimeType for Rectangle {
                    const SIGNATURE: windows_core::imp::ConstBuffer =
                        windows_core::imp::ConstBuffer::for_class::<Self, IRectangle>();
                }
                unsafe impl windows_core::Interface for Rectangle {
                    type Vtable = <IRectangle as windows_core::Interface>::Vtable;
                    const IID: windows_core::GUID = <IRectangle as windows_core::Interface>::IID;
                    const INSPECTABLE: bool = true;
                }
                impl core::ops::Deref for Rectangle {
                    type Target = IRectangle;
                    fn deref(&self) -> &Self::Target {
                        unsafe { core::mem::transmute(self) }
                    }
                }
                impl windows_core::RuntimeName for Rectangle {
                    const NAME: &'static str = "Windows.UI.Xaml.Shapes.Rectangle";
                }
                unsafe impl Send for Rectangle {}
                unsafe impl Sync for Rectangle {}
                #[repr(transparent)]
                #[derive(Clone, Debug, Eq, PartialEq)]
                pub struct Shape(windows_core::IUnknown);
                windows_core::imp::interface_hierarchy!(
                    Shape,
                    windows_core::IUnknown,
                    windows_core::IInspectable
                );
                windows_core::imp::required_hierarchy!(
                    Shape,
                    super::FrameworkElement,
                    super::UIElement,
                    super::DependencyObject
                );
                impl Shape {
                    pub fn FillProperty() -> windows_core::Result<super::DependencyProperty> {
                        Self::IShapeStatics(|this| unsafe {
                            let mut result__ = core::mem::zeroed();
                            (windows_core::Interface::vtable(this).FillProperty)(
                                windows_core::Interface::as_raw(this),
                                &mut result__,
                            )
                            .and_then(|| windows_core::imp::from_abi(result__))
                        })
                    }
                    fn IShapeStatics<R, F: FnOnce(&IShapeStatics) -> windows_core::Result<R>>(
                        callback: F,
                    ) -> windows_core::Result<R> {
                        static SHARED: windows_core::imp::FactoryCache<Shape, IShapeStatics> =
                            windows_core::imp::FactoryCache::new();
                        SHARED.call(callback)
                    }
                }
                impl windows_core::RuntimeType for Shape {
                    const SIGNATURE: windows_core::imp::ConstBuffer =
                        windows_core::imp::ConstBuffer::for_class::<Self, IShape>();
                }
                unsafe impl windows_core::Interface for Shape {
                    type Vtable = <IShape as windows_core::Interface>::Vtable;
                    const IID: windows_core::GUID = <IShape as windows_core::Interface>::IID;
                    const INSPECTABLE: bool = true;
                }
                impl core::ops::Deref for Shape {
                    type Target = IShape;
                    fn deref(&self) -> &Self::Target {
                        unsafe { core::mem::transmute(self) }
                    }
                }
                impl windows_core::RuntimeName for Shape {
                    const NAME: &'static str = "Windows.UI.Xaml.Shapes.Shape";
                }
                unsafe impl Send for Shape {}
                unsafe impl Sync for Shape {}
            }
        }
    }
    pub mod Win32 {
        windows_core::link!("user32.dll" "system" fn CreateWindowExW(dwexstyle : DWORD, lpclassname : windows_core::PCWSTR, lpwindowname : windows_core::PCWSTR, dwstyle : DWORD, x : i32, y : i32, nwidth : i32, nheight : i32, hwndparent : HWND, hmenu : HMENU, hinstance : HINSTANCE, lpparam : LPVOID) -> HWND);
        windows_core::link!("user32.dll" "system" fn DefWindowProcW(hwnd : HWND, msg : UINT, wparam : WPARAM, lparam : LPARAM) -> LRESULT);
        windows_core::link!("user32.dll" "system" fn FindWindowExW(hwndparent : HWND, hwndchildafter : HWND, lpszclass : windows_core::PCWSTR, lpszwindow : windows_core::PCWSTR) -> HWND);
        windows_core::link!("user32.dll" "system" fn FindWindowW(lpclassname : windows_core::PCWSTR, lpwindowname : windows_core::PCWSTR) -> HWND);
        windows_core::link!("user32.dll" "system" fn GetAsyncKeyState(vkey : i32) -> SHORT);
        windows_core::link!("user32.dll" "system" fn GetClassNameW(hwnd : HWND, lpclassname : windows_core::PWSTR, nmaxcount : i32) -> i32);
        windows_core::link!("user32.dll" "system" fn GetCursorPos(lppoint : LPPOINT) -> windows_core::BOOL);
        windows_core::link!("kernel32.dll" "system" fn GetModuleHandleExW(dwflags : DWORD, lpmodulename : windows_core::PCWSTR, phmodule : *mut HMODULE) -> windows_core::BOOL);
        windows_core::link!("user32.dll" "system" fn GetSystemMetrics(nindex : i32) -> i32);
        windows_core::link!("kernel32.dll" "system" fn GetTickCount64() -> ULONGLONG);
        windows_core::link!("user32.dll" "system" fn GetWindowRect(hwnd : HWND, lprect : LPRECT) -> windows_core::BOOL);
        windows_core::link!("user32.dll" "system" fn IsWindow(hwnd : HWND) -> windows_core::BOOL);
        windows_core::link!("user32.dll" "system" fn MonitorFromPoint(pt : POINT, dwflags : DWORD) -> HMONITOR);
        windows_core::link!("user32.dll" "system" fn MonitorFromWindow(hwnd : HWND, dwflags : DWORD) -> HMONITOR);
        windows_core::link!("user32.dll" "system" fn PostMessageW(hwnd : HWND, msg : UINT, wparam : WPARAM, lparam : LPARAM) -> windows_core::BOOL);
        windows_core::link!("user32.dll" "system" fn PtInRect(lprc : *const RECT, pt : POINT) -> windows_core::BOOL);
        windows_core::link!("user32.dll" "system" fn RegisterClassW(lpwndclass : *const WNDCLASSW) -> ATOM);
        windows_core::link!("user32.dll" "system" fn SendMessageTimeoutW(hwnd : HWND, msg : UINT, wparam : WPARAM, lparam : LPARAM, fuflags : UINT, utimeout : UINT, lpdwresult : PDWORD_PTR) -> LRESULT);
        pub type ATOM = u16;
        pub const Add: VisualMutationType = 0;
        pub const CLASS_E_CLASSNOTAVAILABLE: windows_core::HRESULT =
            windows_core::HRESULT(0x80040111_u32 as _);
        pub const CLASS_E_NOAGGREGATION: windows_core::HRESULT =
            windows_core::HRESULT(0x80040110_u32 as _);
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub struct COPYDATASTRUCT {
            pub dwData: ULONG_PTR,
            pub cbData: DWORD,
            pub lpData: PVOID,
        }
        impl Default for COPYDATASTRUCT {
            fn default() -> Self {
                unsafe { core::mem::zeroed() }
            }
        }
        pub type DWORD = u32;
        pub const ErrorInvalidResource: VisualElementState = 2;
        pub const ErrorResolved: VisualElementState = 0;
        pub const ErrorResourceNotFound: VisualElementState = 1;
        pub const GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS: i32 = 4;
        pub const GET_MODULE_HANDLE_EX_FLAG_PIN: i32 = 1;
        pub const GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT: i32 = 2;
        pub type HBRUSH = *mut HBRUSH__;
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct HBRUSH__ {
            pub unused: i32,
        }
        pub type HCURSOR = *mut HICON__;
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
        pub type HWND = *mut HWND__;
        pub const HWND_MESSAGE: HWND = -3 as _;
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct HWND__ {
            pub unused: i32,
        }
        windows_core::imp::define_interface!(
            IClassFactory,
            IClassFactory_Vtbl,
            0x00000001_0000_0000_c000_000000000046
        );
        windows_core::imp::interface_hierarchy!(IClassFactory, windows_core::IUnknown);
        impl IClassFactory {
            pub unsafe fn CreateInstance<P0, T>(&self, punkouter: P0) -> windows_core::Result<T>
            where
                P0: windows_core::Param<windows_core::IUnknown>,
                T: windows_core::Interface,
            {
                let mut result__ = core::ptr::null_mut();
                unsafe {
                    (windows_core::Interface::vtable(self).CreateInstance)(
                        windows_core::Interface::as_raw(self),
                        punkouter.param().abi(),
                        &T::IID,
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                }
            }
            pub unsafe fn LockServer(&self, flock: bool) -> windows_core::HRESULT {
                unsafe {
                    (windows_core::Interface::vtable(self).LockServer)(
                        windows_core::Interface::as_raw(self),
                        flock.into(),
                    )
                }
            }
        }
        #[repr(C)]
        pub struct IClassFactory_Vtbl {
            pub base__: windows_core::IUnknown_Vtbl,
            pub CreateInstance: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *mut core::ffi::c_void,
                *const IID,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub LockServer: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                windows_core::BOOL,
            ) -> windows_core::HRESULT,
        }
        pub trait IClassFactory_Impl: windows_core::IUnknownImpl {
            fn CreateInstance(
                &self,
                punkouter: windows_core::Ref<windows_core::IUnknown>,
                riid: *const IID,
                ppvobject: *mut *mut core::ffi::c_void,
            ) -> windows_core::Result<()>;
            fn LockServer(&self, flock: windows_core::BOOL) -> windows_core::HRESULT;
        }
        impl IClassFactory_Vtbl {
            pub const fn new<Identity: IClassFactory_Impl, const OFFSET: isize>() -> Self {
                unsafe extern "system" fn CreateInstance<
                    Identity: IClassFactory_Impl,
                    const OFFSET: isize,
                >(
                    this: *mut core::ffi::c_void,
                    punkouter: *mut core::ffi::c_void,
                    riid: *const IID,
                    ppvobject: *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT {
                    unsafe {
                        let this: &Identity =
                            &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                        IClassFactory_Impl::CreateInstance(
                            this,
                            core::mem::transmute_copy(&punkouter),
                            core::mem::transmute_copy(&riid),
                            core::mem::transmute_copy(&ppvobject),
                        )
                        .into()
                    }
                }
                unsafe extern "system" fn LockServer<
                    Identity: IClassFactory_Impl,
                    const OFFSET: isize,
                >(
                    this: *mut core::ffi::c_void,
                    flock: windows_core::BOOL,
                ) -> windows_core::HRESULT {
                    unsafe {
                        let this: &Identity =
                            &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                        IClassFactory_Impl::LockServer(this, core::mem::transmute_copy(&flock))
                    }
                }
                Self {
                    base__: windows_core::IUnknown_Vtbl::new::<Identity, OFFSET>(),
                    CreateInstance: CreateInstance::<Identity, OFFSET>,
                    LockServer: LockServer::<Identity, OFFSET>,
                }
            }
            pub fn matches(iid: &windows_core::GUID) -> bool {
                iid == &<IClassFactory as windows_core::Interface>::IID
            }
        }
        impl windows_core::RuntimeName for IClassFactory {}
        pub type IID = windows_core::GUID;
        windows_core::imp::define_interface!(
            IObjectWithSite,
            IObjectWithSite_Vtbl,
            0xfc4801a3_2ba9_11cf_a229_00aa003d7352
        );
        windows_core::imp::interface_hierarchy!(IObjectWithSite, windows_core::IUnknown);
        impl IObjectWithSite {
            pub unsafe fn SetSite<P0>(&self, punksite: P0) -> windows_core::HRESULT
            where
                P0: windows_core::Param<windows_core::IUnknown>,
            {
                unsafe {
                    (windows_core::Interface::vtable(self).SetSite)(
                        windows_core::Interface::as_raw(self),
                        punksite.param().abi(),
                    )
                }
            }
            pub unsafe fn GetSite<T>(&self) -> windows_core::Result<T>
            where
                T: windows_core::Interface,
            {
                let mut result__ = core::ptr::null_mut();
                unsafe {
                    (windows_core::Interface::vtable(self).GetSite)(
                        windows_core::Interface::as_raw(self),
                        &T::IID,
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                }
            }
        }
        #[repr(C)]
        pub struct IObjectWithSite_Vtbl {
            pub base__: windows_core::IUnknown_Vtbl,
            pub SetSite: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub GetSite: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *const IID,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
        }
        pub trait IObjectWithSite_Impl: windows_core::IUnknownImpl {
            fn SetSite(
                &self,
                punksite: windows_core::Ref<windows_core::IUnknown>,
            ) -> windows_core::HRESULT;
            fn GetSite(
                &self,
                riid: *const IID,
                ppvsite: *mut *mut core::ffi::c_void,
            ) -> windows_core::Result<()>;
        }
        impl IObjectWithSite_Vtbl {
            pub const fn new<Identity: IObjectWithSite_Impl, const OFFSET: isize>() -> Self {
                unsafe extern "system" fn SetSite<
                    Identity: IObjectWithSite_Impl,
                    const OFFSET: isize,
                >(
                    this: *mut core::ffi::c_void,
                    punksite: *mut core::ffi::c_void,
                ) -> windows_core::HRESULT {
                    unsafe {
                        let this: &Identity =
                            &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                        IObjectWithSite_Impl::SetSite(this, core::mem::transmute_copy(&punksite))
                    }
                }
                unsafe extern "system" fn GetSite<
                    Identity: IObjectWithSite_Impl,
                    const OFFSET: isize,
                >(
                    this: *mut core::ffi::c_void,
                    riid: *const IID,
                    ppvsite: *mut *mut core::ffi::c_void,
                ) -> windows_core::HRESULT {
                    unsafe {
                        let this: &Identity =
                            &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                        IObjectWithSite_Impl::GetSite(
                            this,
                            core::mem::transmute_copy(&riid),
                            core::mem::transmute_copy(&ppvsite),
                        )
                        .into()
                    }
                }
                Self {
                    base__: windows_core::IUnknown_Vtbl::new::<Identity, OFFSET>(),
                    SetSite: SetSite::<Identity, OFFSET>,
                    GetSite: GetSite::<Identity, OFFSET>,
                }
            }
            pub fn matches(iid: &windows_core::GUID) -> bool {
                iid == &<IObjectWithSite as windows_core::Interface>::IID
            }
        }
        impl windows_core::RuntimeName for IObjectWithSite {}
        windows_core::imp::define_interface!(
            IVisualTreeService,
            IVisualTreeService_Vtbl,
            0xa593b11a_d17f_48bb_8f66_83910731c8a5
        );
        windows_core::imp::interface_hierarchy!(IVisualTreeService, windows_core::IUnknown);
        impl IVisualTreeService {
            pub unsafe fn AdviseVisualTreeChange<P0>(&self, pcallback: P0) -> windows_core::HRESULT
            where
                P0: windows_core::Param<IVisualTreeServiceCallback>,
            {
                unsafe {
                    (windows_core::Interface::vtable(self).AdviseVisualTreeChange)(
                        windows_core::Interface::as_raw(self),
                        pcallback.param().abi(),
                    )
                }
            }
        }
        #[repr(C)]
        pub struct IVisualTreeService_Vtbl {
            pub base__: windows_core::IUnknown_Vtbl,
            pub AdviseVisualTreeChange: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *mut core::ffi::c_void,
            )
                -> windows_core::HRESULT,
            UnadviseVisualTreeChange: usize,
            GetEnums: usize,
            CreateInstance: usize,
            GetPropertyValuesChain: usize,
            SetProperty: usize,
            ClearProperty: usize,
            GetCollectionCount: usize,
            GetCollectionElements: usize,
            AddChild: usize,
            RemoveChild: usize,
            ClearChildren: usize,
        }
        windows_core::imp::define_interface!(
            IVisualTreeService2,
            IVisualTreeService2_Vtbl,
            0x130f5136_ec43_4f61_89c7_9801a36d2e95
        );
        impl core::ops::Deref for IVisualTreeService2 {
            type Target = IVisualTreeService;
            fn deref(&self) -> &Self::Target {
                unsafe { core::mem::transmute(self) }
            }
        }
        windows_core::imp::interface_hierarchy!(
            IVisualTreeService2,
            windows_core::IUnknown,
            IVisualTreeService
        );
        #[repr(C)]
        pub struct IVisualTreeService2_Vtbl {
            pub base__: IVisualTreeService_Vtbl,
            GetPropertyIndex: usize,
            GetProperty: usize,
            ReplaceResource: usize,
            RenderTargetBitmap: usize,
        }
        windows_core::imp::define_interface!(
            IVisualTreeService3,
            IVisualTreeService3_Vtbl,
            0x0e79c6e0_85a0_4be8_b41a_655cf1fd19bd
        );
        impl core::ops::Deref for IVisualTreeService3 {
            type Target = IVisualTreeService2;
            fn deref(&self) -> &Self::Target {
                unsafe { core::mem::transmute(self) }
            }
        }
        windows_core::imp::interface_hierarchy!(
            IVisualTreeService3,
            windows_core::IUnknown,
            IVisualTreeService,
            IVisualTreeService2
        );
        impl IVisualTreeService3 {
            pub unsafe fn ResolveResource<P1>(
                &self,
                resourcecontext: InstanceHandle,
                resourcename: P1,
                resourcetype: ResourceType,
                propertyindex: u32,
            ) -> windows_core::HRESULT
            where
                P1: windows_core::Param<windows_core::PCWSTR>,
            {
                unsafe {
                    (windows_core::Interface::vtable(self).ResolveResource)(
                        windows_core::Interface::as_raw(self),
                        resourcecontext,
                        resourcename.param().abi(),
                        resourcetype,
                        propertyindex,
                    )
                }
            }
            pub unsafe fn GetDictionaryItem<P1>(
                &self,
                dictionaryhandle: InstanceHandle,
                resourcename: P1,
                resourceisimplicitstyle: bool,
                resourcehandle: *mut InstanceHandle,
            ) -> windows_core::HRESULT
            where
                P1: windows_core::Param<windows_core::PCWSTR>,
            {
                unsafe {
                    (windows_core::Interface::vtable(self).GetDictionaryItem)(
                        windows_core::Interface::as_raw(self),
                        dictionaryhandle,
                        resourcename.param().abi(),
                        resourceisimplicitstyle.into(),
                        resourcehandle as _,
                    )
                }
            }
            pub unsafe fn AddDictionaryItem(
                &self,
                dictionaryhandle: InstanceHandle,
                resourcekey: InstanceHandle,
                resourcehandle: InstanceHandle,
            ) -> windows_core::HRESULT {
                unsafe {
                    (windows_core::Interface::vtable(self).AddDictionaryItem)(
                        windows_core::Interface::as_raw(self),
                        dictionaryhandle,
                        resourcekey,
                        resourcehandle,
                    )
                }
            }
            pub unsafe fn RemoveDictionaryItem(
                &self,
                dictionaryhandle: InstanceHandle,
                resourcekey: InstanceHandle,
            ) -> windows_core::HRESULT {
                unsafe {
                    (windows_core::Interface::vtable(self).RemoveDictionaryItem)(
                        windows_core::Interface::as_raw(self),
                        dictionaryhandle,
                        resourcekey,
                    )
                }
            }
        }
        #[repr(C)]
        pub struct IVisualTreeService3_Vtbl {
            pub base__: IVisualTreeService2_Vtbl,
            pub ResolveResource: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                InstanceHandle,
                windows_core::PCWSTR,
                ResourceType,
                u32,
            ) -> windows_core::HRESULT,
            pub GetDictionaryItem: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                InstanceHandle,
                windows_core::PCWSTR,
                windows_core::BOOL,
                *mut InstanceHandle,
            ) -> windows_core::HRESULT,
            pub AddDictionaryItem: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                InstanceHandle,
                InstanceHandle,
                InstanceHandle,
            ) -> windows_core::HRESULT,
            pub RemoveDictionaryItem: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                InstanceHandle,
                InstanceHandle,
            )
                -> windows_core::HRESULT,
        }
        windows_core::imp::define_interface!(
            IVisualTreeServiceCallback,
            IVisualTreeServiceCallback_Vtbl,
            0xaa7a8931_80e4_4fec_8f3b_553f87b4966e
        );
        windows_core::imp::interface_hierarchy!(IVisualTreeServiceCallback, windows_core::IUnknown);
        #[repr(C)]
        pub struct IVisualTreeServiceCallback_Vtbl {
            pub base__: windows_core::IUnknown_Vtbl,
            pub OnVisualTreeChange: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                ParentChildRelation,
                VisualElement,
                VisualMutationType,
            ) -> windows_core::HRESULT,
        }
        pub trait IVisualTreeServiceCallback_Impl: windows_core::IUnknownImpl {
            fn OnVisualTreeChange(
                &self,
                relation: &ParentChildRelation,
                element: &VisualElement,
                mutationtype: VisualMutationType,
            ) -> windows_core::HRESULT;
        }
        impl IVisualTreeServiceCallback_Vtbl {
            pub const fn new<Identity: IVisualTreeServiceCallback_Impl, const OFFSET: isize>()
            -> Self {
                unsafe extern "system" fn OnVisualTreeChange<
                    Identity: IVisualTreeServiceCallback_Impl,
                    const OFFSET: isize,
                >(
                    this: *mut core::ffi::c_void,
                    relation: ParentChildRelation,
                    element: VisualElement,
                    mutationtype: VisualMutationType,
                ) -> windows_core::HRESULT {
                    unsafe {
                        let this: &Identity =
                            &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                        IVisualTreeServiceCallback_Impl::OnVisualTreeChange(
                            this,
                            &*(&raw const relation).cast(),
                            &*(&raw const element).cast(),
                            core::mem::transmute_copy(&mutationtype),
                        )
                    }
                }
                Self {
                    base__: windows_core::IUnknown_Vtbl::new::<Identity, OFFSET>(),
                    OnVisualTreeChange: OnVisualTreeChange::<Identity, OFFSET>,
                }
            }
            pub fn matches(iid: &windows_core::GUID) -> bool {
                iid == &<IVisualTreeServiceCallback as windows_core::Interface>::IID
            }
        }
        impl windows_core::RuntimeName for IVisualTreeServiceCallback {}
        windows_core::imp::define_interface!(
            IVisualTreeServiceCallback2,
            IVisualTreeServiceCallback2_Vtbl,
            0xbad9eb88_ae77_4397_b948_5fa2db0a19ea
        );
        impl core::ops::Deref for IVisualTreeServiceCallback2 {
            type Target = IVisualTreeServiceCallback;
            fn deref(&self) -> &Self::Target {
                unsafe { core::mem::transmute(self) }
            }
        }
        windows_core::imp::interface_hierarchy!(
            IVisualTreeServiceCallback2,
            windows_core::IUnknown,
            IVisualTreeServiceCallback
        );
        impl IVisualTreeServiceCallback2 {
            pub unsafe fn OnElementStateChanged<P2>(
                &self,
                element: InstanceHandle,
                elementstate: VisualElementState,
                context: P2,
            ) -> windows_core::HRESULT
            where
                P2: windows_core::Param<windows_core::PCWSTR>,
            {
                unsafe {
                    (windows_core::Interface::vtable(self).OnElementStateChanged)(
                        windows_core::Interface::as_raw(self),
                        element,
                        elementstate,
                        context.param().abi(),
                    )
                }
            }
        }
        #[repr(C)]
        pub struct IVisualTreeServiceCallback2_Vtbl {
            pub base__: IVisualTreeServiceCallback_Vtbl,
            pub OnElementStateChanged: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                InstanceHandle,
                VisualElementState,
                windows_core::PCWSTR,
            )
                -> windows_core::HRESULT,
        }
        pub trait IVisualTreeServiceCallback2_Impl: IVisualTreeServiceCallback_Impl {
            fn OnElementStateChanged(
                &self,
                element: InstanceHandle,
                elementstate: VisualElementState,
                context: &windows_core::PCWSTR,
            ) -> windows_core::HRESULT;
        }
        impl IVisualTreeServiceCallback2_Vtbl {
            pub const fn new<Identity: IVisualTreeServiceCallback2_Impl, const OFFSET: isize>()
            -> Self {
                unsafe extern "system" fn OnElementStateChanged<
                    Identity: IVisualTreeServiceCallback2_Impl,
                    const OFFSET: isize,
                >(
                    this: *mut core::ffi::c_void,
                    element: InstanceHandle,
                    elementstate: VisualElementState,
                    context: windows_core::PCWSTR,
                ) -> windows_core::HRESULT {
                    unsafe {
                        let this: &Identity =
                            &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                        IVisualTreeServiceCallback2_Impl::OnElementStateChanged(
                            this,
                            core::mem::transmute_copy(&element),
                            core::mem::transmute_copy(&elementstate),
                            &*(&raw const context).cast(),
                        )
                    }
                }
                Self {
                    base__: IVisualTreeServiceCallback_Vtbl::new::<Identity, OFFSET>(),
                    OnElementStateChanged: OnElementStateChanged::<Identity, OFFSET>,
                }
            }
            pub fn matches(iid: &windows_core::GUID) -> bool {
                iid == &<IVisualTreeServiceCallback2 as windows_core::Interface>::IID
                    || IVisualTreeServiceCallback_Vtbl::matches(iid)
            }
        }
        impl windows_core::RuntimeName for IVisualTreeServiceCallback2 {}
        windows_core::imp::define_interface!(
            IXamlDiagnostics,
            IXamlDiagnostics_Vtbl,
            0x18c9e2b6_3f43_4116_9f2b_ff935d7770d2
        );
        windows_core::imp::interface_hierarchy!(IXamlDiagnostics, windows_core::IUnknown);
        impl IXamlDiagnostics {
            pub unsafe fn GetDispatcher(&self) -> windows_core::Result<windows_core::IInspectable> {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).GetDispatcher)(
                        windows_core::Interface::as_raw(self),
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                }
            }
            pub unsafe fn GetUiLayer(&self) -> windows_core::Result<windows_core::IInspectable> {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).GetUiLayer)(
                        windows_core::Interface::as_raw(self),
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                }
            }
            pub unsafe fn GetApplication(
                &self,
            ) -> windows_core::Result<windows_core::IInspectable> {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).GetApplication)(
                        windows_core::Interface::as_raw(self),
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                }
            }
            pub unsafe fn GetIInspectableFromHandle(
                &self,
                instancehandle: InstanceHandle,
            ) -> windows_core::Result<windows_core::IInspectable> {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).GetIInspectableFromHandle)(
                        windows_core::Interface::as_raw(self),
                        instancehandle,
                        &mut result__,
                    )
                    .and_then(|| windows_core::imp::from_abi(result__))
                }
            }
            pub unsafe fn GetHandleFromIInspectable<P0>(
                &self,
                pinstance: P0,
            ) -> windows_core::Result<InstanceHandle>
            where
                P0: windows_core::Param<windows_core::IInspectable>,
            {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).GetHandleFromIInspectable)(
                        windows_core::Interface::as_raw(self),
                        pinstance.param().abi(),
                        &mut result__,
                    )
                    .map(|| result__)
                }
            }
            pub unsafe fn HitTest(
                &self,
                rect: RECT,
                pcount: *mut u32,
                ppinstancehandles: *mut *mut InstanceHandle,
            ) -> windows_core::HRESULT {
                unsafe {
                    (windows_core::Interface::vtable(self).HitTest)(
                        windows_core::Interface::as_raw(self),
                        rect,
                        pcount as _,
                        ppinstancehandles as _,
                    )
                }
            }
            pub unsafe fn RegisterInstance<P0>(
                &self,
                pinstance: P0,
            ) -> windows_core::Result<InstanceHandle>
            where
                P0: windows_core::Param<windows_core::IInspectable>,
            {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).RegisterInstance)(
                        windows_core::Interface::as_raw(self),
                        pinstance.param().abi(),
                        &mut result__,
                    )
                    .map(|| result__)
                }
            }
            pub unsafe fn GetInitializationData(&self) -> windows_core::Result<windows_core::BSTR> {
                unsafe {
                    let mut result__ = core::mem::zeroed();
                    (windows_core::Interface::vtable(self).GetInitializationData)(
                        windows_core::Interface::as_raw(self),
                        &mut result__,
                    )
                    .map(|| core::mem::transmute(result__))
                }
            }
        }
        #[repr(C)]
        pub struct IXamlDiagnostics_Vtbl {
            pub base__: windows_core::IUnknown_Vtbl,
            pub GetDispatcher: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub GetUiLayer: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub GetApplication: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *mut *mut core::ffi::c_void,
            ) -> windows_core::HRESULT,
            pub GetIInspectableFromHandle: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                InstanceHandle,
                *mut *mut core::ffi::c_void,
            )
                -> windows_core::HRESULT,
            pub GetHandleFromIInspectable: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *mut core::ffi::c_void,
                *mut InstanceHandle,
            )
                -> windows_core::HRESULT,
            pub HitTest: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                RECT,
                *mut u32,
                *mut *mut InstanceHandle,
            ) -> windows_core::HRESULT,
            pub RegisterInstance: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *mut core::ffi::c_void,
                *mut InstanceHandle,
            ) -> windows_core::HRESULT,
            pub GetInitializationData: unsafe extern "system" fn(
                *mut core::ffi::c_void,
                *mut *mut core::ffi::c_void,
            )
                -> windows_core::HRESULT,
        }
        pub type InstanceHandle = u64;
        pub type LONG = i32;
        pub type LPARAM = isize;
        pub type LPPOINT = *mut POINT;
        pub type LPRECT = *mut RECT;
        pub type LPVOID = *mut core::ffi::c_void;
        pub type LRESULT = isize;
        pub const MONITOR_DEFAULTTONEAREST: i32 = 2;
        pub const MONITOR_DEFAULTTONULL: i32 = 0;
        pub type PDWORD_PTR = *mut ULONG_PTR;
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct POINT {
            pub x: LONG,
            pub y: LONG,
        }
        pub type PVOID = *mut core::ffi::c_void;
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct ParentChildRelation {
            pub Parent: InstanceHandle,
            pub Child: InstanceHandle,
            pub ChildIndex: u32,
        }
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct RECT {
            pub left: LONG,
            pub top: LONG,
            pub right: LONG,
            pub bottom: LONG,
        }
        pub const Remove: VisualMutationType = 1;
        pub type ResourceType = i32;
        pub type SHORT = i16;
        pub const SMTO_ABORTIFHUNG: i32 = 2;
        pub const SMTO_BLOCK: i32 = 1;
        pub const SM_SWAPBUTTON: i32 = 23;
        #[repr(C)]
        #[derive(Clone, Debug, Default, Eq, PartialEq)]
        pub struct SourceInfo {
            pub FileName: core::mem::ManuallyDrop<windows_core::BSTR>,
            pub LineNumber: u32,
            pub ColumnNumber: u32,
            pub CharPosition: u32,
            pub Hash: core::mem::ManuallyDrop<windows_core::BSTR>,
        }
        pub type UINT = u32;
        pub type ULONGLONG = u64;
        pub type ULONG_PTR = usize;
        pub const VK_LBUTTON: i32 = 1;
        pub const VK_RBUTTON: i32 = 2;
        #[repr(C)]
        #[derive(Clone, Debug, Default, Eq, PartialEq)]
        pub struct VisualElement {
            pub Handle: InstanceHandle,
            pub SrcInfo: SourceInfo,
            pub Type: core::mem::ManuallyDrop<windows_core::BSTR>,
            pub Name: core::mem::ManuallyDrop<windows_core::BSTR>,
            pub NumChildren: u32,
        }
        pub type VisualElementState = i32;
        pub type VisualMutationType = i32;
        pub const WM_APP: i32 = 32768;
        pub const WM_COPYDATA: i32 = 74;
        #[repr(C)]
        #[derive(Clone, Copy, Debug)]
        pub struct WNDCLASSW {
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
        }
        impl Default for WNDCLASSW {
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
        pub type WPARAM = usize;
    }
}
