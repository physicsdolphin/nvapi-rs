#![allow(non_upper_case_globals)]

use crate::prelude_::*;

nvstruct! {
    pub struct NV_CHIPSET_INFO_v1 {
        /// structure version
        pub version: NvVersion,
        /// vendor ID
        pub vendorId: u32,
        /// device ID
        pub deviceId: u32,
        /// vendor Name
        pub szVendorName: NvAPI_ShortString,
        /// device Name
        pub szChipsetName: NvAPI_ShortString,
    }
}

nvstruct! {
    pub struct NV_CHIPSET_INFO_v2 {
        #[nv_inherit]
        #[nv_version_field]
        pub v1: NV_CHIPSET_INFO_v1,
        /// Chipset info flags - obsolete
        #[deprecated]
        pub flags: u32,
    }
}

nvstruct! {
    pub struct NV_CHIPSET_INFO_v3 {
        #[nv_inherit]
        #[nv_version_field]
        pub v2: NV_CHIPSET_INFO_v2,
        /// subsystem vendor ID
        pub subSysVendorId: u32,
        /// subsystem device ID
        pub subSysDeviceId: u32,
        /// subsystem vendor Name
        pub szSubSysVendorName: NvAPI_ShortString,
    }
}

nvstruct! {
    pub struct NV_CHIPSET_INFO_v4 {
        #[nv_inherit]
        #[nv_version_field]
        pub v3: NV_CHIPSET_INFO_v3,
        /// Host bridge vendor identification
        pub HBvendorId: u32,
        /// Host bridge device identification
        pub HBdeviceId: u32,
        /// Host bridge subsystem vendor identification
        pub HBsubSysVendorId: u32,
        /// Host bridge subsystem device identification
        pub HBsubSysDeviceId: u32,
    }
}

nvversion! { NV_CHIPSET_INFO_v1(1) }
nvversion! { NV_CHIPSET_INFO_v2(2) }
nvversion! { NV_CHIPSET_INFO_v3(3) }
nvversion! { @=NV_CHIPSET_INFO NV_CHIPSET_INFO_v4(4) }

nvapi! {
    pub type SYS_GetChipSetInfoFn = extern "C" fn(pChipSetInfo: *mut NV_CHIPSET_INFO) -> NvAPI_Status;

    /// This API returns display driver version and driver-branch string.
    pub unsafe fn NvAPI_SYS_GetChipSetInfo;
}

nvapi! {
    /// This API converts a Physical GPU handle and output ID to a display ID.
    pub unsafe fn NvAPI_SYS_GetDisplayIdFromGpuAndOutputId(hPhysicalGpu: NvPhysicalGpuHandle, outputId: u32, displayId: *mut u32) -> NvAPI_Status;
}

nvapi! {
    /// This API converts a display ID to a Physical GPU handle and output ID.
    pub unsafe fn NvAPI_SYS_GetGpuAndOutputIdFromDisplayId(displayId: u32, hPhysicalGpu: *mut NvPhysicalGpuHandle, outputId: *mut u32) -> NvAPI_Status;
}

nvapi! {
    /// This API retrieves the Physical GPU handle of the connected display
    pub unsafe fn NvAPI_SYS_GetPhysicalGpuFromDisplayId(displayId: u32, hPhysicalGpu: *mut NvPhysicalGpuHandle) -> NvAPI_Status;
}

nvbits! {
    /// Bitfield in [NV_DISPLAY_DRIVER_INFO_V1]
    pub enum NV_DISPLAY_DRIVER_INFO_FLAGS / DisplayDriverInfoFlags {
        /// Contains the driver DCH status after successful return.
        ///
        /// Value of 1 means that this is DCH driver.
        ///
        /// Value of 0 means that this is not a DCH driver
        /// (NVAPI may be unable to query the DCH status of the driver due to some registry API errors, in that case the API will return with NVAPI_ERROR)
        NV_DISPLAY_DRIVER_INFO_FLAGS_IS_DCH_DRIVER / IsDCHDriver = 0b00000001,
        /// this field provides information about whether the installed driver is from an NVIDIA Studio Driver package.
        ///
        /// Value of 1 means that this driver is from the NVIDIA Studio Driver package.
        NV_DISPLAY_DRIVER_INFO_FLAGS_IS_NVIDIA_STUDIO_PACKAGE / IsNVIDIAStudioPackage = 0b00000010,
        /// this field provides information about whether the installed driver is from an NVIDIA Game Ready Driver package.
        ///
        /// Value of 1 means that this driver is from the NVIDIA Game Ready Driver package.
        NV_DISPLAY_DRIVER_INFO_FLAGS_IS_GAME_READY_PACKAGE / IsNVIDIAGameReadyPackage = 0b00000100,
        /// this field confirms whether the installed driver package is from an NVIDIA RTX Enterprise Production Branch which offers ISV certifications, long life-cycle support, regular security updates, and access to the same functionality as corresponding NVIDIA Studio Driver Packages (i.e., of the same driver version number).
        ///
        /// Value of 1 means that this driver is from the NVIDIA RTX Enterprise Production Branch package.
        NV_DISPLAY_DRIVER_INFO_FLAGS_IS_NVIDIA_RTX_PRODUCTION_BRANCH_PACKAGE / IsNVIDIARTXProductionBranchPackage = 0b00001000,
        /// this field confirms whether the installed driver package is from an NVIDIA RTX New Feature Branch.
        ///
        /// This driver typically gives access to new features, bug fixes, new operating system support, and other driver enhancements offered between NVIDIA RTX Enterprise Production Branch releases. Support duration for NVIDIA RTX New Feature Branches is shorter than that for NVIDIA RTX Enterprise Production Branches.
        ///
        /// Value of 1 means that this driver is from the NVIDIA RTX New Feature Branch package.
        NV_DISPLAY_DRIVER_INFO_FLAGS_IS_NVIDIA_RTX_NEW_FEATURE_BRANCH_PACKAGE / IsNVIDIARTXNewFeatureBranchPackage = 0b00010000,
    }
}

nvstruct! {
    pub struct NV_DISPLAY_DRIVER_INFO_V1 {
        /// Structure Version.
        pub version: NvVersion,
        /// the driver version
        pub driverVersion: u32,
        /// the driver-branch string
        pub szBuildBranch: NvAPI_ShortString,
        pub flags: NV_DISPLAY_DRIVER_INFO_FLAGS,
    }
}

nvstruct! {
    pub struct NV_DISPLAY_DRIVER_INFO_V2 {
        #[nv_inherit]
        #[nv_version_field]
        pub v1: NV_DISPLAY_DRIVER_INFO_V1,
        /// the driver base branch string
        pub szBuildBaseBranch: NvAPI_ShortString,
        /// Reserved for future use
        pub reservedEx: u32,
    }
}

nvversion! { @=NV_DISPLAY_DRIVER_INFO NV_DISPLAY_DRIVER_INFO_V2(2) }
nvversion! { NV_DISPLAY_DRIVER_INFO_V1(1) }

nvapi! {
    /// This API will return information related to the NVIDIA Display Driver.
    ///
    /// Note that out of the driver types - Studio, Game Ready, RTX Production Branch, RTX New Feature Branch -
    /// only one driver type can be available in system.
    ///
    /// If NVAPI is unable to get the information of particular driver type, we report all flags as 0 (Unknown).
    pub unsafe fn NvAPI_SYS_GetDisplayDriverInfo(pDriverInfo: *mut NV_DISPLAY_DRIVER_INFO) -> NvAPI_Status;
}

nvapi! {
    /// Undocumented (ID 0xB4B26B65, from the nvapioc tool). Restarts the
    /// display driver — the classic "apply OC" trigger used by legacy OC
    /// CLIs after writing clock/voltage settings (nvapioc's `-restart`).
    /// No arguments. Modern drivers apply most settings without a restart,
    /// so this is mostly vestigial.
    pub unsafe fn NvAPI_RestartDisplayDriver() -> NvAPI_Status;
}

/// V1 stamp accepted by both `NvAPI_SYS_GetPhysicalGPUs` and
/// `NvAPI_SYS_GetLogicalGPUs` (`version = 1`, size `0x820` = 2080 B).
pub const NV_SYS_PHYSICAL_GPUS_V1_STAMP: u32 = 0x0001_0820;
/// Shared V1 stamp for the logical-GPU enumeration buffer.
pub const NV_SYS_LOGICAL_GPUS_V1_STAMP: u32 = 0x0001_0820;

nvstruct! {
    /// One 0x20-byte entry in [`NV_SYS_PHYSICAL_GPUS_V1`].
    ///
    /// 621.40 helper `0x180376600` reads the handle qword at buffer +0x08
    /// (entry +0x00) and state/status dword at buffer +0x10 (entry +0x08);
    /// the remaining 0x14 bytes are not decoded.
    pub struct NV_SYS_PHYSICAL_GPU_ENTRY {
        pub hPhysicalGpu: NvPhysicalGpuHandle,
        pub state: u32,
        pub payload: Array<[u8; 0x14]>,
    }
}

nvstruct! {
    /// 0x820-byte versioned buffer consumed by `NvAPI_SYS_GetPhysicalGPUs`
    /// (621.40 handler `0x180382180` / helper `0x180376600`).
    ///
    /// Layout: version at +0x00, up to `NVAPI_MAX_PHYSICAL_GPUS` (0x40)
    /// entries of stride 0x20 starting at +0x08, and the returned count at
    /// +0x808. The +0x04 gap and trailing +0x80C..+0x820 bytes are opaque.
    pub struct NV_SYS_PHYSICAL_GPUS_V1 {
        pub version: NvVersion,
        pub header_padding: Array<[u8; 4]>,
        pub entries: [NV_SYS_PHYSICAL_GPU_ENTRY; NVAPI_MAX_PHYSICAL_GPUS],
        pub gpuCount: u32,
        pub tail_padding: Array<[u8; 0x14]>,
    }
}

nvstruct! {
    /// One 0x20-byte entry in [`NV_SYS_LOGICAL_GPUS_V1`].
    ///
    /// 621.40 helper `0x1803762E0` reads the handle qword at buffer +0x08
    /// (entry +0x00) and state dword at buffer +0x10 (entry +0x08); the
    /// remaining 0x14 bytes are not decoded.
    pub struct NV_SYS_LOGICAL_GPU_ENTRY {
        pub hLogicalGpu: handles::NvLogicalGpuHandle,
        pub state: u32,
        pub payload: Array<[u8; 0x14]>,
    }
}

nvstruct! {
    /// 0x820-byte versioned buffer consumed by `NvAPI_SYS_GetLogicalGPUs`
    /// (621.40 handler `0x180381050` / helper `0x1803762E0`).
    ///
    /// Layout: version at +0x00, up to `NVAPI_MAX_LOGICAL_GPUS` (0x40)
    /// entries of stride 0x20 starting at +0x08, and the returned count at
    /// +0x808. The +0x04 gap and trailing +0x80C..+0x820 bytes are opaque.
    pub struct NV_SYS_LOGICAL_GPUS_V1 {
        pub version: NvVersion,
        pub header_padding: Array<[u8; 4]>,
        pub entries: [NV_SYS_LOGICAL_GPU_ENTRY; NVAPI_MAX_LOGICAL_GPUS],
        pub gpuCount: u32,
        pub tail_padding: Array<[u8; 0x14]>,
    }
}

nvversion! { @=NV_SYS_PHYSICAL_GPUS NV_SYS_PHYSICAL_GPUS_V1(1) = 0x820 }
nvversion! { @=NV_SYS_LOGICAL_GPUS NV_SYS_LOGICAL_GPUS_V1(1) = 0x820 }

nvapi! {
    pub type SYS_GetPhysicalGPUsFn = extern "C" fn(pGpus: *mut NV_SYS_PHYSICAL_GPUS) -> NvAPI_Status;

    /// Undocumented (ID 0xD3B24D2D). Legacy-driver sibling of
    /// [`NvAPI_EnumPhysicalGPUs`] — the GPU Caps Viewer ref tool plugin uses
    /// this pair as its pre-R530 enumeration path when EnumPhysicalGPUs/
    /// EnumTCCPhysicalGPUs fail. Bound for old-driver compatibility probing.
    ///
    /// # ABI CORRECTION / VERSION GATE (Windows 621.40 handler `0x180382180`)
    ///
    /// The wrapper previously declared a two-argument array+count ABI
    /// (`*mut [NvPhysicalGpuHandle; 64], *mut u32`). Static disassembly of the
    /// 621.40 handler and helper `0x180376600` proves `rdx` (the old count
    /// pointer) is never read: the handler consumes ONE 0x820-byte versioned
    /// buffer in `rcx` whose stamp at +0x00 must be `0x10820`
    /// ([`NV_SYS_PHYSICAL_GPUS_V1_STAMP`]); the returned count is written to
    /// +0x808 and up to 0x40 entries of stride 0x20 start at +0x08 (handle
    /// qword at +0x08, state dword at +0x10, entry status 4). Any other stamp
    /// returns `NVAPI_INCOMPATIBLE_STRUCT_VERSION (-9)`. The wrapper now takes
    /// that single [`NV_SYS_PHYSICAL_GPUS`] buffer pointer.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized and
    /// `pGpus` points to a valid zeroed versioned buffer; no safe write
    /// contract is provided.
    pub unsafe fn NvAPI_SYS_GetPhysicalGPUs;
}

nvapi! {
    pub type SYS_GetLogicalGPUsFn = extern "C" fn(pGpus: *mut NV_SYS_LOGICAL_GPUS) -> NvAPI_Status;

    /// Undocumented (ID 0xCCFFFC10) — logical-GPU counterpart of
    /// [`NvAPI_SYS_GetPhysicalGPUs`] (same legacy-driver fallback path used
    /// by the ref tool plugin).
    ///
    /// # ABI CORRECTION / VERSION GATE (Windows 621.40 handler `0x180381050`)
    ///
    /// The handler ignores `rdx` (the old `pGpuCount` argument) and consumes
    /// ONE 0x820-byte versioned buffer in `rcx` (helper `0x1803762E0`): stamp
    /// `0x10820` at +0x00 ([`NV_SYS_LOGICAL_GPUS_V1_STAMP`]), count written
    /// at +0x808, and up to 0x40 entries of stride 0x20 starting at +0x08
    /// (handle qword at +0x08, state dword at +0x10). Any other stamp returns
    /// `NVAPI_INCOMPATIBLE_STRUCT_VERSION (-9)`. The wrapper now takes that
    /// single [`NV_SYS_LOGICAL_GPUS`] buffer pointer.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized and
    /// `pGpus` points to a valid zeroed versioned buffer; no safe write
    /// contract is provided.
    pub unsafe fn NvAPI_SYS_GetLogicalGPUs;
}

/// V1 stamp for [`NV_SYS_DRIVER_AND_BRANCH_VERSION_EX_V1`] (`version=1, size=0x84`).
pub const NV_SYS_DRIVER_AND_BRANCH_VERSION_EX_V1_STAMP: u32 = 0x0001_0084;

/// `NvAPI_SYS_GetDriverAndBranchVersionEx` V1 output struct (132 bytes).
///
/// Verified against the Linux 620.73.04 shim handler `0x7db00`: the stamp
/// must equal [`NV_SYS_DRIVER_AND_BRANCH_VERSION_EX_V1_STAMP`]; the handler
/// writes a 64-byte `NvAPI_ShortString` at +0x04 and another at +0x44.
#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct NV_SYS_DRIVER_AND_BRANCH_VERSION_EX_V1 {
    /// Must be [`NV_SYS_DRIVER_AND_BRANCH_VERSION_EX_V1_STAMP`] (`0x0001_0084`).
    pub version: NvVersion,
    /// Driver version string (live 620.73.04: `620.73.04`).
    pub driver_version: NvAPI_ShortString,
    /// Driver build branch string (live 620.73.04: `r621_20`).
    pub build_branch: NvAPI_ShortString,
}

impl Default for NV_SYS_DRIVER_AND_BRANCH_VERSION_EX_V1 {
    fn default() -> Self {
        Self {
            version: NvVersion::with_version(NV_SYS_DRIVER_AND_BRANCH_VERSION_EX_V1_STAMP),
            driver_version: NvAPI_ShortString::default(),
            build_branch: NvAPI_ShortString::default(),
        }
    }
}

const _: () = assert!(core::mem::size_of::<NV_SYS_DRIVER_AND_BRANCH_VERSION_EX_V1>() == 0x84);

nvapi! {
    pub type SYS_GetDriverAndBranchVersionExFn = extern "C" fn(pVersion: *mut NV_SYS_DRIVER_AND_BRANCH_VERSION_EX_V1) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_SYS_GetDriverAndBranchVersionEx` (ID `0xbf75a81e`; family `SYS_`).
    ///
    /// Audit matrix: handler_va `0x7db00`; accepted_stamps `unknown (Linux-only)`; rm_cmd `handler 0x7db00`.
    /// Matrix note: Linux-only; unwrapped; 610 doc handler 0x88C00
    ///
    /// ABI (Linux-only; 620.73.04 shim handler `0x7db00`; 610 doc `0x88c00`):
    /// single pointer to a V1 struct whose stamp must be `0x0001_0084` (132 B).
    /// The handler writes `driver_version` (64-byte NvAPI_ShortString) at +0x04
    /// and `build_branch` at +0x44; static 620.73.04 values are `620.73.04` and
    /// `r621_20`. Returns `NVAPI_INVALID_POINTER (-14)` for a NULL pointer and
    /// `NVAPI_INCOMPATIBLE_STRUCT_VERSION (-9)` for any other stamp.
    /// Safe read-only helper: `nvapi::driver_and_branch_version_ex`.
    /// Resolves on Linux 620.73.04; absent from Windows tables (QI NULL).
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_SYS_GetDriverAndBranchVersionEx;
}

#[cfg(test)]
mod sys_version_ex_layout_tests {
    use super::*;

    #[test]
    fn sys_version_ex_layout_pins_132_bytes_and_stamp() {
        assert_eq!(
            core::mem::size_of::<NV_SYS_DRIVER_AND_BRANCH_VERSION_EX_V1>(),
            0x84
        );
        assert_eq!(NV_SYS_DRIVER_AND_BRANCH_VERSION_EX_V1_STAMP, 0x0001_0084);
        let s = NV_SYS_DRIVER_AND_BRANCH_VERSION_EX_V1::default();
        assert_eq!(s.version.data, 0x0001_0084);
    }
}

#[cfg(test)]
mod gpu_enumeration_buffer_tests {
    use super::*;
    use crate::handles::NvLogicalGpuHandle;
    use crate::nvapi::StructVersion;
    use crate::status::NvAPI_Status;
    use core::mem::{offset_of, size_of};

    #[test]
    fn physical_gpu_buffer_matches_0x820_abi() {
        assert_eq!(size_of::<NV_SYS_PHYSICAL_GPU_ENTRY>(), 0x20);
        assert_eq!(offset_of!(NV_SYS_PHYSICAL_GPU_ENTRY, hPhysicalGpu), 0);
        assert_eq!(offset_of!(NV_SYS_PHYSICAL_GPU_ENTRY, state), 0x08);

        assert_eq!(size_of::<NV_SYS_PHYSICAL_GPUS_V1>(), 0x820);
        assert_eq!(offset_of!(NV_SYS_PHYSICAL_GPUS_V1, version), 0x00);
        assert_eq!(offset_of!(NV_SYS_PHYSICAL_GPUS_V1, entries), 0x08);
        assert_eq!(offset_of!(NV_SYS_PHYSICAL_GPUS_V1, gpuCount), 0x808);
        assert_eq!(size_of::<NV_SYS_PHYSICAL_GPUS>(), 0x820);

        assert_eq!(NV_SYS_PHYSICAL_GPUS_V1_STAMP, 0x0001_0820);
        assert_eq!(
            <NV_SYS_PHYSICAL_GPUS_V1 as StructVersion<1>>::NVAPI_VERSION.data,
            0x0001_0820
        );
        assert_eq!(NV_SYS_PHYSICAL_GPUS::default().version.data, 0x0001_0820);
    }

    #[test]
    fn logical_gpu_buffer_matches_0x820_abi() {
        assert_eq!(size_of::<NV_SYS_LOGICAL_GPU_ENTRY>(), 0x20);
        assert_eq!(offset_of!(NV_SYS_LOGICAL_GPU_ENTRY, hLogicalGpu), 0);
        assert_eq!(offset_of!(NV_SYS_LOGICAL_GPU_ENTRY, state), 0x08);

        assert_eq!(size_of::<NV_SYS_LOGICAL_GPUS_V1>(), 0x820);
        assert_eq!(offset_of!(NV_SYS_LOGICAL_GPUS_V1, version), 0x00);
        assert_eq!(offset_of!(NV_SYS_LOGICAL_GPUS_V1, entries), 0x08);
        assert_eq!(offset_of!(NV_SYS_LOGICAL_GPUS_V1, gpuCount), 0x808);
        assert_eq!(size_of::<NV_SYS_LOGICAL_GPUS>(), 0x820);

        assert_eq!(NV_SYS_LOGICAL_GPUS_V1_STAMP, 0x0001_0820);
        assert_eq!(
            <NV_SYS_LOGICAL_GPUS_V1 as StructVersion<1>>::NVAPI_VERSION.data,
            0x0001_0820
        );
        assert_eq!(NV_SYS_LOGICAL_GPUS::default().version.data, 0x0001_0820);
    }

    #[test]
    fn single_buffer_abi_signatures_compile() {
        extern "C" fn physical_sig(_p: *mut NV_SYS_PHYSICAL_GPUS) -> NvAPI_Status {
            0
        }
        extern "C" fn logical_sig(_p: *mut NV_SYS_LOGICAL_GPUS) -> NvAPI_Status {
            0
        }
        let _: SYS_GetPhysicalGPUsFn = physical_sig;
        let _: SYS_GetLogicalGPUsFn = logical_sig;
        let _ = NvLogicalGpuHandle::default();
    }
}
