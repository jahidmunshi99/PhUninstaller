// Made by `windows-bindgen` from Microsoft.Management.Deployment.winmd of WinGet, MIT License,
// Copyright (c) Microsoft Corporation. Not written by hand. The steps are in `winget.txt`.

#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CatalogPackage(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CatalogPackage,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for CatalogPackage {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICatalogPackage>();
}
unsafe impl windows_core::Interface for CatalogPackage {
    type Vtable = <ICatalogPackage as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ICatalogPackage as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for CatalogPackage {
    type Target = ICatalogPackage;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for CatalogPackage {
    const NAME: &'static str = "Microsoft.Management.Deployment.CatalogPackage";
}
unsafe impl Send for CatalogPackage {}
unsafe impl Sync for CatalogPackage {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CatalogPackageMetadata(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CatalogPackageMetadata,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for CatalogPackageMetadata {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICatalogPackageMetadata>();
}
unsafe impl windows_core::Interface for CatalogPackageMetadata {
    type Vtable = <ICatalogPackageMetadata as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ICatalogPackageMetadata as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for CatalogPackageMetadata {
    type Target = ICatalogPackageMetadata;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for CatalogPackageMetadata {
    const NAME: &'static str = "Microsoft.Management.Deployment.CatalogPackageMetadata";
}
unsafe impl Send for CatalogPackageMetadata {}
unsafe impl Sync for CatalogPackageMetadata {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CompositeSearchBehavior(pub i32);
impl CompositeSearchBehavior {
    pub const LocalCatalogs: Self = Self(0);
    pub const RemotePackagesFromRemoteCatalogs: Self = Self(1);
    pub const RemotePackagesFromAllCatalogs: Self = Self(2);
    pub const AllCatalogs: Self = Self(3);
}
impl windows_core::imp::TypeKind for CompositeSearchBehavior {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CompositeSearchBehavior {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Management.Deployment.CompositeSearchBehavior;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Management.Deployment.CompositeSearchBehavior",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConnectResult(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    ConnectResult,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for ConnectResult {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IConnectResult>();
}
unsafe impl windows_core::Interface for ConnectResult {
    type Vtable = <IConnectResult as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IConnectResult as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for ConnectResult {
    type Target = IConnectResult;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for ConnectResult {
    const NAME: &'static str = "Microsoft.Management.Deployment.ConnectResult";
}
unsafe impl Send for ConnectResult {}
unsafe impl Sync for ConnectResult {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ConnectResultStatus(pub i32);
impl ConnectResultStatus {
    pub const Ok: Self = Self(0);
    pub const CatalogError: Self = Self(1);
    pub const SourceAgreementsNotAccepted: Self = Self(2);
}
impl windows_core::imp::TypeKind for ConnectResultStatus {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for ConnectResultStatus {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Management.Deployment.ConnectResultStatus;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Management.Deployment.ConnectResultStatus",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CreateCompositePackageCatalogOptions(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CreateCompositePackageCatalogOptions,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for CreateCompositePackageCatalogOptions {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICreateCompositePackageCatalogOptions>();
}
unsafe impl windows_core::Interface for CreateCompositePackageCatalogOptions {
    type Vtable = <ICreateCompositePackageCatalogOptions as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICreateCompositePackageCatalogOptions as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for CreateCompositePackageCatalogOptions {
    type Target = ICreateCompositePackageCatalogOptions;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for CreateCompositePackageCatalogOptions {
    const NAME: &'static str =
        "Microsoft.Management.Deployment.CreateCompositePackageCatalogOptions";
}
unsafe impl Send for CreateCompositePackageCatalogOptions {}
unsafe impl Sync for CreateCompositePackageCatalogOptions {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FindPackagesOptions(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    FindPackagesOptions,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for FindPackagesOptions {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IFindPackagesOptions>();
}
unsafe impl windows_core::Interface for FindPackagesOptions {
    type Vtable = <IFindPackagesOptions as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IFindPackagesOptions as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for FindPackagesOptions {
    type Target = IFindPackagesOptions;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for FindPackagesOptions {
    const NAME: &'static str = "Microsoft.Management.Deployment.FindPackagesOptions";
}
unsafe impl Send for FindPackagesOptions {}
unsafe impl Sync for FindPackagesOptions {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FindPackagesResult(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    FindPackagesResult,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for FindPackagesResult {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IFindPackagesResult>();
}
unsafe impl windows_core::Interface for FindPackagesResult {
    type Vtable = <IFindPackagesResult as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IFindPackagesResult as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for FindPackagesResult {
    type Target = IFindPackagesResult;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for FindPackagesResult {
    const NAME: &'static str = "Microsoft.Management.Deployment.FindPackagesResult";
}
unsafe impl Send for FindPackagesResult {}
unsafe impl Sync for FindPackagesResult {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct FindPackagesResultStatus(pub i32);
impl FindPackagesResultStatus {
    pub const Ok: Self = Self(0);
    pub const BlockedByPolicy: Self = Self(1);
    pub const CatalogError: Self = Self(2);
    pub const InternalError: Self = Self(3);
    pub const InvalidOptions: Self = Self(4);
    pub const AuthenticationError: Self = Self(5);
    pub const AccessDenied: Self = Self(6);
}
impl windows_core::imp::TypeKind for FindPackagesResultStatus {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for FindPackagesResultStatus {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Management.Deployment.FindPackagesResultStatus;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Management.Deployment.FindPackagesResultStatus",
    );
}
windows_core::imp::define_winrt_interface!(
    ICatalogPackage,
    ICatalogPackage_Vtbl,
    0x7aceab52_4735_53d5_8fd1_8cf7f64838dc
);
impl ICatalogPackage {
    pub fn Id(&self) -> windows_core::Result<String> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Id)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| {
                let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                hstring.to_string_lossy()
            })
        }
    }
    pub fn InstalledVersion(&self) -> windows_core::Result<PackageVersionInfo> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).InstalledVersion)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn DefaultInstallVersion(&self) -> windows_core::Result<PackageVersionInfo> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DefaultInstallVersion)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn IsUpdateAvailable(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsUpdateAvailable)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
#[repr(C)]
pub struct ICatalogPackage_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Id: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    Name: usize,
    pub InstalledVersion: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    AvailableVersions: usize,
    pub DefaultInstallVersion: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    GetPackageVersionInfo: usize,
    pub IsUpdateAvailable:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICatalogPackageMetadata,
    ICatalogPackageMetadata_Vtbl,
    0xffd4e24f_5add_5728_a9c0_d8803622a753
);
impl ICatalogPackageMetadata {
    pub fn PublisherUrl(&self) -> windows_core::Result<String> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PublisherUrl)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| {
                let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                hstring.to_string_lossy()
            })
        }
    }
    pub fn PackageUrl(&self) -> windows_core::Result<String> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PackageUrl)(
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
pub struct ICatalogPackageMetadata_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    Locale: usize,
    Publisher: usize,
    pub PublisherUrl: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    PublisherSupportUrl: usize,
    PrivacyUrl: usize,
    Author: usize,
    PackageName: usize,
    pub PackageUrl: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IConnectResult,
    IConnectResult_Vtbl,
    0x7e9bd693_9a94_5ec9_8eaf_70a8156b873d
);
impl IConnectResult {
    pub fn Status(&self) -> windows_core::Result<ConnectResultStatus> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Status)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn PackageCatalog(&self) -> windows_core::Result<PackageCatalog> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PackageCatalog)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct IConnectResult_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Status: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut ConnectResultStatus,
    ) -> windows_core::HRESULT,
    pub PackageCatalog: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICreateCompositePackageCatalogOptions,
    ICreateCompositePackageCatalogOptions_Vtbl,
    0x21abaa76_089d_51c5_a745_c85eefe70116
);
impl ICreateCompositePackageCatalogOptions {
    pub fn Catalogs(
        &self,
    ) -> windows_core::Result<windows_collections::IVector<PackageCatalogReference>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Catalogs)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn SetCompositeSearchBehavior(
        &self,
        value: CompositeSearchBehavior,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetCompositeSearchBehavior)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
}
#[repr(C)]
pub struct ICreateCompositePackageCatalogOptions_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Catalogs: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    CompositeSearchBehavior: usize,
    pub SetCompositeSearchBehavior: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        CompositeSearchBehavior,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IFindPackagesOptions,
    IFindPackagesOptions_Vtbl,
    0xa5270edd_7da7_57a3_bace_f2593553561f
);
impl IFindPackagesOptions {
    pub fn Selectors(
        &self,
    ) -> windows_core::Result<windows_collections::IVector<PackageMatchFilter>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Selectors)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct IFindPackagesOptions_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Selectors: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IFindPackagesResult,
    IFindPackagesResult_Vtbl,
    0x8760dc7a_a46b_5511_9986_826f8b0a0941
);
impl IFindPackagesResult {
    pub fn Status(&self) -> windows_core::Result<FindPackagesResultStatus> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Status)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Matches(&self) -> windows_core::Result<windows_collections::IVectorView<MatchResult>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Matches)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn WasLimitExceeded(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).WasLimitExceeded)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
#[repr(C)]
pub struct IFindPackagesResult_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Status: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut FindPackagesResultStatus,
    ) -> windows_core::HRESULT,
    pub Matches: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub WasLimitExceeded:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IMatchResult,
    IMatchResult_Vtbl,
    0x5500b7ae_25eb_5cd4_8fbb_9d1cb23b5696
);
impl IMatchResult {
    pub fn CatalogPackage(&self) -> windows_core::Result<CatalogPackage> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CatalogPackage)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct IMatchResult_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CatalogPackage: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPackageCatalog,
    IPackageCatalog_Vtbl,
    0x036a0492_9532_54e2_84a0_b4418e4403b4
);
impl IPackageCatalog {
    pub fn FindPackages<P0>(&self, options: P0) -> windows_core::Result<FindPackagesResult>
    where
        P0: windows_core::Param<FindPackagesOptions>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).FindPackages)(
                windows_core::Interface::as_raw(self),
                options.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct IPackageCatalog_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    IsComposite: usize,
    Info: usize,
    FindPackagesAsync: usize,
    pub FindPackages: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPackageCatalogReference,
    IPackageCatalogReference_Vtbl,
    0x84354608_3c95_55f0_8836_78ada3d2c203
);
impl IPackageCatalogReference {
    pub fn Connect(&self) -> windows_core::Result<ConnectResult> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Connect)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct IPackageCatalogReference_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    IsComposite: usize,
    Info: usize,
    ConnectAsync: usize,
    pub Connect: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPackageManager,
    IPackageManager_Vtbl,
    0xb375e3b9_f2e0_5c93_87a7_b67497f7e593
);
impl IPackageManager {
    pub fn GetPredefinedPackageCatalog(
        &self,
        predefinedpackagecatalog: PredefinedPackageCatalog,
    ) -> windows_core::Result<PackageCatalogReference> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetPredefinedPackageCatalog)(
                windows_core::Interface::as_raw(self),
                predefinedpackagecatalog,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn CreateCompositePackageCatalog<P0>(
        &self,
        options: P0,
    ) -> windows_core::Result<PackageCatalogReference>
    where
        P0: windows_core::Param<CreateCompositePackageCatalogOptions>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateCompositePackageCatalog)(
                windows_core::Interface::as_raw(self),
                options.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct IPackageManager_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    GetPackageCatalogs: usize,
    pub GetPredefinedPackageCatalog: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        PredefinedPackageCatalog,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    GetLocalPackageCatalog: usize,
    GetPackageCatalogByName: usize,
    pub CreateCompositePackageCatalog: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPackageMatchFilter,
    IPackageMatchFilter_Vtbl,
    0xd981eca3_4de5_5ad7_967a_698c7d60fc3b
);
#[repr(C)]
pub struct IPackageMatchFilter_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IPackageVersionInfo,
    IPackageVersionInfo_Vtbl,
    0x13202ae0_8f11_58dd_a91c_917df75c6dc0
);
impl IPackageVersionInfo {
    pub fn Version(&self) -> windows_core::Result<String> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Version)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| {
                let hstring: windows_core::HSTRING = core::mem::transmute(result__);
                hstring.to_string_lossy()
            })
        }
    }
    pub fn PackageFamilyNames(
        &self,
    ) -> windows_core::Result<windows_collections::IVectorView<windows_core::HSTRING>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PackageFamilyNames)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn ProductCodes(
        &self,
    ) -> windows_core::Result<windows_collections::IVectorView<windows_core::HSTRING>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ProductCodes)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct IPackageVersionInfo_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    GetMetadata: usize,
    Id: usize,
    DisplayName: usize,
    pub Version: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    Channel: usize,
    pub PackageFamilyNames: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ProductCodes: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPackageVersionInfo4,
    IPackageVersionInfo4_Vtbl,
    0x80a48d20_594b_576a_b40e_4188ea373198
);
impl IPackageVersionInfo4 {
    pub fn GetCatalogPackageMetadata(&self) -> windows_core::Result<CatalogPackageMetadata> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetCatalogPackageMetadata)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn GetCatalogPackageMetadata2(
        &self,
        preferredlocale: &str,
    ) -> windows_core::Result<CatalogPackageMetadata> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetCatalogPackageMetadata2)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(&windows_core::HSTRING::from(preferredlocale)),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
#[repr(C)]
pub struct IPackageVersionInfo4_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub GetCatalogPackageMetadata: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetCatalogPackageMetadata2: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MatchResult(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    MatchResult,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for MatchResult {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IMatchResult>();
}
unsafe impl windows_core::Interface for MatchResult {
    type Vtable = <IMatchResult as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IMatchResult as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for MatchResult {
    type Target = IMatchResult;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for MatchResult {
    const NAME: &'static str = "Microsoft.Management.Deployment.MatchResult";
}
unsafe impl Send for MatchResult {}
unsafe impl Sync for MatchResult {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PackageCatalog(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    PackageCatalog,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for PackageCatalog {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IPackageCatalog>();
}
unsafe impl windows_core::Interface for PackageCatalog {
    type Vtable = <IPackageCatalog as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IPackageCatalog as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for PackageCatalog {
    type Target = IPackageCatalog;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for PackageCatalog {
    const NAME: &'static str = "Microsoft.Management.Deployment.PackageCatalog";
}
unsafe impl Send for PackageCatalog {}
unsafe impl Sync for PackageCatalog {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PackageCatalogReference(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    PackageCatalogReference,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for PackageCatalogReference {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IPackageCatalogReference>();
}
unsafe impl windows_core::Interface for PackageCatalogReference {
    type Vtable = <IPackageCatalogReference as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IPackageCatalogReference as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for PackageCatalogReference {
    type Target = IPackageCatalogReference;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for PackageCatalogReference {
    const NAME: &'static str = "Microsoft.Management.Deployment.PackageCatalogReference";
}
unsafe impl Send for PackageCatalogReference {}
unsafe impl Sync for PackageCatalogReference {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PackageManager(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    PackageManager,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for PackageManager {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IPackageManager>();
}
unsafe impl windows_core::Interface for PackageManager {
    type Vtable = <IPackageManager as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IPackageManager as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for PackageManager {
    type Target = IPackageManager;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for PackageManager {
    const NAME: &'static str = "Microsoft.Management.Deployment.PackageManager";
}
unsafe impl Send for PackageManager {}
unsafe impl Sync for PackageManager {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PackageMatchFilter(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    PackageMatchFilter,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for PackageMatchFilter {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IPackageMatchFilter>();
}
unsafe impl windows_core::Interface for PackageMatchFilter {
    type Vtable = <IPackageMatchFilter as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IPackageMatchFilter as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for PackageMatchFilter {
    type Target = IPackageMatchFilter;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for PackageMatchFilter {
    const NAME: &'static str = "Microsoft.Management.Deployment.PackageMatchFilter";
}
unsafe impl Send for PackageMatchFilter {}
unsafe impl Sync for PackageMatchFilter {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PackageVersionInfo(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    PackageVersionInfo,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeType for PackageVersionInfo {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IPackageVersionInfo>();
}
unsafe impl windows_core::Interface for PackageVersionInfo {
    type Vtable = <IPackageVersionInfo as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IPackageVersionInfo as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl core::ops::Deref for PackageVersionInfo {
    type Target = IPackageVersionInfo;
    fn deref(&self) -> &Self::Target {
        unsafe { core::mem::transmute(self) }
    }
}
impl windows_core::RuntimeName for PackageVersionInfo {
    const NAME: &'static str = "Microsoft.Management.Deployment.PackageVersionInfo";
}
unsafe impl Send for PackageVersionInfo {}
unsafe impl Sync for PackageVersionInfo {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct PredefinedPackageCatalog(pub i32);
impl PredefinedPackageCatalog {
    pub const OpenWindowsCatalog: Self = Self(0);
    pub const MicrosoftStore: Self = Self(1);
    pub const DesktopFrameworks: Self = Self(2);
    pub const OpenWindowsCatalogFont: Self = Self(3);
}
impl windows_core::imp::TypeKind for PredefinedPackageCatalog {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for PredefinedPackageCatalog {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Management.Deployment.PredefinedPackageCatalog;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Management.Deployment.PredefinedPackageCatalog",
    );
}
