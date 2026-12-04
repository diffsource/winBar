pub mod Windows {
    pub mod Foundation {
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
        pub mod Xaml {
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
            #[repr(C)]
            pub struct IFrameworkElement_Vtbl {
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
                IsHitTestVisible: usize,
                SetIsHitTestVisible: usize,
                pub Visibility: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    *mut Visibility,
                ) -> windows_core::HRESULT,
                pub SetVisibility: unsafe extern "system" fn(
                    *mut core::ffi::c_void,
                    Visibility,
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
                PointerEnteredEvent: usize,
                PointerPressedEvent: usize,
                PointerMovedEvent: usize,
                PointerReleasedEvent: usize,
                PointerExitedEvent: usize,
                PointerCaptureLostEvent: usize,
                PointerCanceledEvent: usize,
                PointerWheelChangedEvent: usize,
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
            #[repr(C)]
            pub struct IXamlRoot_Vtbl {
                pub base__: windows_core::IInspectable_Vtbl,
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
            }
            pub mod Shapes {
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
        windows_core::link!("user32.dll" "system" fn GetClassNameW(hwnd : HWND, lpclassname : windows_core::PWSTR, nmaxcount : i32) -> i32);
        windows_core::link!("kernel32.dll" "system" fn GetModuleHandleExW(dwflags : DWORD, lpmodulename : windows_core::PCWSTR, phmodule : *mut HMODULE) -> windows_core::BOOL);
        windows_core::link!("user32.dll" "system" fn GetWindowRect(hwnd : HWND, lprect : LPRECT) -> windows_core::BOOL);
        windows_core::link!("user32.dll" "system" fn IsWindow(hwnd : HWND) -> windows_core::BOOL);
        windows_core::link!("user32.dll" "system" fn PostMessageW(hwnd : HWND, msg : UINT, wparam : WPARAM, lparam : LPARAM) -> windows_core::BOOL);
        windows_core::link!("user32.dll" "system" fn PtInRect(lprc : *const RECT, pt : POINT) -> windows_core::BOOL);
        windows_core::link!("user32.dll" "system" fn RegisterClassW(lpwndclass : *const WNDCLASSW) -> ATOM);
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
        pub type LPRECT = *mut RECT;
        pub type LPVOID = *mut core::ffi::c_void;
        pub type LRESULT = isize;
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
        pub type ULONG_PTR = usize;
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
