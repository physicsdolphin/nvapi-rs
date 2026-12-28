use crate::prelude_::*;
use std::os::raw::c_void;

/// The GPU cooler APIs are used to get and set the fan level or equivalent
/// cooler levels for various target devices associated with the GPU.
pub mod cooler;

/// The GPU performance state APIs are used to get and set various performance
/// levels on a per-GPU basis. P-States are GPU active/executing performance
/// capability and power consumption states.
///
/// P-States range from P0 to P15, with P0 being the highest performance/power
/// state, and P15 being the lowest performance/power state. Each P-State maps
/// to a performance level. Not all P-States are available on a given system.
/// The definition of each P-States are currently as follows:
///
/// - `P0`/`P1` Maximum 3D performance
/// - `P2`/`P3` Balanced 3D performance-power
/// - `P8` Basic HD video playback
/// - `P10` DVD playback
/// - `P12` Minimum idle power consumption
pub mod pstate;

/// The GPU clock control APIs are used to get and set individual clock domains
/// on a per-GPU basis.
pub mod clock;

/// The GPU thermal control APIs are used to get temperature levels from the
/// various thermal sensors associated with the GPU.
pub mod thermal;

pub mod power;

/// Raw register access (`NvAPI_GPU_RegisterOp`, 0x2EB3C140).
pub mod register;

pub mod display;

/// GPU illumination (LED brightness) query/control
pub mod illumination;

/// ECC memory error information
pub mod ecc;

nvapi! {
    pub type EnumPhysicalGPUsFn = extern "C" fn(nvGPUHandle: *mut [NvPhysicalGpuHandle; NVAPI_MAX_PHYSICAL_GPUS], pGpuCount: *mut u32) -> NvAPI_Status;

    /// This function returns an array of physical GPU handles.
    /// Each handle represents a physical GPU present in the system.
    /// That GPU may be part of an SLI configuration, or may not be visible to the OS directly.
    ///
    /// At least one GPU must be present in the system and running an NVIDIA display driver.
    ///
    /// The array nvGPUHandle will be filled with physical GPU handle values. The returned
    /// gpuCount determines how many entries in the array are valid.
    ///
    /// Note: In drivers older than 105.00, all physical GPU handles get invalidated on a
    /// modeset. So the calling applications need to renum the handles after every modeset.
    /// With drivers 105.00 and up, all physical GPU handles are constant.
    /// Physical GPU handles are constant as long as the GPUs are not physically moved and
    /// the SBIOS VGA order is unchanged.
    ///
    /// For GPU handles in TCC MODE please use NvAPI_EnumTCCPhysicalGPUs()
    pub unsafe fn NvAPI_EnumPhysicalGPUs;
}

nvapi! {
    pub type EnumTCCPhysicalGPUsFn = extern "C" fn(nvGPUHandle: *mut [NvPhysicalGpuHandle; NVAPI_MAX_PHYSICAL_GPUS], pGpuCount: *mut u32) -> NvAPI_Status;

    /// This function returns an array of physical GPU handles operating in TCC mode.
    pub unsafe fn NvAPI_EnumTCCPhysicalGPUs;
}

nvapi! {
    pub type GPU_GetFullNameFn = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, szName: *mut NvAPI_ShortString) -> NvAPI_Status;

    /// This function retrieves the full GPU name as an ASCII string - for example, "Quadro FX 1400".
    pub unsafe fn NvAPI_GPU_GetFullName;
}

nvapi! {
    pub type GPU_GetSerialNumberFn = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, szSerialNumber: *mut NvAPI_ShortString) -> NvAPI_Status;

    /// Undocumented (ID 0x14B83A5F, from the vertminer wrapper). Returns the
    /// GPU serial number as a short string. vertminer resolves it via
    /// QueryInterface; availability on modern consumer boards unverified.
    ///
    /// Live 4060 Laptop (R610.74, probe_misc_ids): resolves, returns OK, but
    /// the buffer gets 5 binary bytes (`E1 19 C2 B0 05`) + zeros — NOT a
    /// NUL-terminated string. Either the serial is binary-encoded on this
    /// board or the ShortString prototype is wrong for modern drivers
    /// (vertminer never live-verified it). Treat output as raw bytes.
    pub unsafe fn NvAPI_GPU_GetSerialNumber;
}

nvapi! {
    pub type GPU_ClientMemoryInfoPrivateFn = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, pMemoryInfo: *mut NV_GPU_CLIENT_MEMORY_INFO_PRIVATE) -> NvAPI_Status;

    /// Undocumented (ID 0xC03C31E8, PNY VelocityX `NVpower_wrapper.dll`
    /// Nvpower_GPU_GetMemoryInfoEx, RE'd 2026-08-25). Private MemoryInfo
    /// variant — NOT the deprecated public NvAPI_GPU_GetMemoryInfo /
    /// GetMemoryInfoEx family. Out-struct: version magic 0x10090 (v1|144B)
    /// followed by 9×u64 the wrapper copies straight out as VRAM fields
    /// (semantics of each qword not yet decoded — desktop-driver family;
    /// QI NULL on R610.74 mobile 4060).
    pub unsafe fn NvAPI_GPU_ClientMemoryInfoPrivate;
}

nvstruct! {
    pub struct NV_GPU_CLIENT_MEMORY_INFO_PRIVATE_V1 {
        pub version: NvVersion,
        pub reserved: u32,
        pub values: [u64; 9],
        pub padding: Padding<[u32; (144 - 8 - 72) / 4]>,
    }
}

nvversion! { @=NV_GPU_CLIENT_MEMORY_INFO_PRIVATE NV_GPU_CLIENT_MEMORY_INFO_PRIVATE_V1(1) = 144 }

nvapi! {
    pub type GPU_GetPhysicalFrameBufferSizeFn = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, pSize: *mut u32) -> NvAPI_Status;

    /// This function returns the physical size of framebuffer in KB.  This does NOT include any
    /// system RAM that may be dedicated for use by the GPU.
    pub unsafe fn NvAPI_GPU_GetPhysicalFrameBufferSize;
}

nvapi! {
    pub type GPU_GetVirtualFrameBufferSizeFn = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, pSize: *mut u32) -> NvAPI_Status;

    /// This function returns the virtual size of framebuffer in KB.  This includes the physical RAM plus any
    /// system RAM that has been dedicated for use by the GPU.
    pub unsafe fn NvAPI_GPU_GetVirtualFrameBufferSize;
}

nvapi! {
    pub type GPU_GetVbiosRevision = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, pBiosRevision: *mut u32) -> NvAPI_Status;

    /// This function returns the revision of the video BIOS associated with this GPU.
    pub unsafe fn NvAPI_GPU_GetVbiosRevision;
}

nvapi! {
    pub type GPU_GetVbiosOEMRevision = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, pBiosRevision: *mut u32) -> NvAPI_Status;

    /// This function returns the OEM revision of the video BIOS associated with this GPU.
    pub unsafe fn NvAPI_GPU_GetVbiosOEMRevision;
}

nvapi! {
    pub type GPU_GetVbiosVersionStringFn = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, szBiosRevision: *mut NvAPI_ShortString) -> NvAPI_Status;

    /// This function returns the full video BIOS version string in the form of xx.xx.xx.xx.yy where
    /// - xx numbers come from NvAPI_GPU_GetVbiosRevision() and
    /// - yy comes from NvAPI_GPU_GetVbiosOEMRevision().
    pub unsafe fn NvAPI_GPU_GetVbiosVersionString;
}

// VBIOS image retrieval (ID 0xFC13EE11). 621.40 handler 0x1801A9B50 (and
// earlier shims) issues RM escape 0x0700003E to read the full VBIOS image
// into the caller's buffer; 621.40 gate accepts only stamps 0x10008 (V1,
// exact size 0x10000) and 0x20010 (V2, exact size 1,024,000 = 0xFA000),
// returning -174 for any other size (including the null-pointer query
// path).
//
// Layout (16 bytes):
// - `version` (u32 @+0): struct stamp. Handler accepts 0x10008 (V1, 64 KiB
//   buffer) or 0x20010 (V2, ~1 MiB buffer). With V1 the image is truncated
//   to 0x10000; V2 returns the full image (typical VBIOS is 64–256 KiB).
//   V1 is anomalous: the handled literal stamp is 0x10008 even though the
//   on-wire struct is 16 bytes, so `NvVersion::with_struct::<Self>(1)`
//   computes 0x10010 and would be rejected. Always use the literal
//   constants / constructors below (do not use `nvversion!` for V1).
// - `size` (u32 @+4): input = caller buffer capacity; output = actual image
//   size. Input 0 makes the handler fill `size` with the default (1024000)
//   and return without copying (size-query mode).
// - `pImage` (*mut u8 @+8): caller-allocated buffer; the image is copied
//   here when `size` on output ≤ input capacity.

/// `NvAPI_GPU_GetVbiosImage` V1 stamp (literal `0x10008`, NOT the
/// 16-byte size|version formula).
pub const NV_GPU_VBIOS_IMAGE_V1_STAMP: u32 = 0x0001_0008;
/// Exact V1 buffer capacity required by the handler (0x10000 = 64 KiB).
pub const NV_GPU_VBIOS_IMAGE_V1_SIZE: usize = 0x10000;
/// `NvAPI_GPU_GetVbiosImage` V2 stamp (literal `0x20010`; coincides with
/// version 2 | 16-byte struct size).
pub const NV_GPU_VBIOS_IMAGE_V2_STAMP: u32 = 0x0002_0010;
/// Exact V2 buffer capacity required by the handler (0xFA000 = 1,024,000).
pub const NV_GPU_VBIOS_IMAGE_V2_SIZE: usize = 0xFA000;

nvstruct! {
    /// `NvAPI_GPU_GetVbiosImage` wire struct (16 bytes).
    ///
    /// Version stamp accepts exactly [`NV_GPU_VBIOS_IMAGE_V1_STAMP`]
    /// (`0x10008`) or [`NV_GPU_VBIOS_IMAGE_V2_STAMP`] (`0x20010`); the
    /// handler additionally requires `size` to be exactly
    /// [`NV_GPU_VBIOS_IMAGE_V1_SIZE`] or [`NV_GPU_VBIOS_IMAGE_V2_SIZE`]
    /// respectively, else returns `-174`. Use [`NV_GPU_VBIOS_IMAGE::v1`] or
    /// [`NV_GPU_VBIOS_IMAGE::v2`] (or `Default`, which writes the V2
    /// literal) to stamp the version correctly.
    pub struct NV_GPU_VBIOS_IMAGE {
        /// Struct stamp: literal `0x10008` (V1, 64 KiB) or `0x20010`
        /// (V2, ~1 MiB).
        pub version: NvVersion,
        /// Input = caller buffer capacity; output = actual image size.
        pub size: u32,
        /// Caller-allocated buffer pointer, stored as a raw `usize` because
        /// the `nvstruct!` derive requires `IntoBytes`/`FromBytes` (zerocopy),
        /// which raw pointers don't implement. Cast to `*mut u8` at the call
        /// site. Layout is the ABI pointer at offset +8.
        pub pImage: usize,
    }
}

impl NV_GPU_VBIOS_IMAGE {
    /// Construct a request with the literal V1 stamp `0x10008`.
    pub const fn v1(size: u32, p_image: usize) -> Self {
        Self {
            version: NvVersion::with_version(NV_GPU_VBIOS_IMAGE_V1_STAMP),
            size,
            pImage: p_image,
        }
    }

    /// Construct a request with the literal V2 stamp `0x20010` (the
    /// preferred/default tier).
    pub const fn v2(size: u32, p_image: usize) -> Self {
        Self {
            version: NvVersion::with_version(NV_GPU_VBIOS_IMAGE_V2_STAMP),
            size,
            pImage: p_image,
        }
    }
}

impl crate::nvapi::StructVersion<1> for NV_GPU_VBIOS_IMAGE {
    const NVAPI_VERSION: NvVersion = NvVersion::with_version(NV_GPU_VBIOS_IMAGE_V1_STAMP);
}

impl crate::nvapi::StructVersion<2> for NV_GPU_VBIOS_IMAGE {
    const NVAPI_VERSION: NvVersion = NvVersion::with_version(NV_GPU_VBIOS_IMAGE_V2_STAMP);
}

impl crate::nvapi::StructVersion for NV_GPU_VBIOS_IMAGE {
    const NVAPI_VERSION: NvVersion = NvVersion::with_version(NV_GPU_VBIOS_IMAGE_V2_STAMP);
}

impl Default for NV_GPU_VBIOS_IMAGE {
    fn default() -> Self {
        Self::v2(0, 0)
    }
}

nvapi! {
    pub type GPU_GetVbiosImageFn = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, pVbiosImage: *mut NV_GPU_VBIOS_IMAGE) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_GetVbiosImage` (ID `0xfc13ee11`).
    ///
    /// 621.40 handler `0x1801A9B50`: `(hPhysicalGPU, pVbiosImage)`; two
    /// gates on the 16-byte struct:
    /// - `+0` stamp must be literally `0x10008` (V1,
    ///   [`NV_GPU_VBIOS_IMAGE_V1_STAMP`]) or `0x20010` (V2,
    ///   [`NV_GPU_VBIOS_IMAGE_V2_STAMP`]), else `-9`;
    /// - `+4` size must be exactly `0x10000` (V1,
    ///   [`NV_GPU_VBIOS_IMAGE_V1_SIZE`]) or `0xFA000` (V2,
    ///   [`NV_GPU_VBIOS_IMAGE_V2_SIZE`]), else `-174`.
    ///
    /// Use [`NV_GPU_VBIOS_IMAGE::v1`], [`NV_GPU_VBIOS_IMAGE::v2`], or the
    /// V2-stamped `Default`; do not compute `with_struct` for V1 (it yields
    /// `0x10010`, rejected by the handler). Reads the full VBIOS image via
    /// RM escape `0x0700003E` on 621.40; on legacy drivers this succeeds
    /// where the VFP-curve path is kernel-unimplemented — read the image,
    /// then parse the BIT VoltageTable offline.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGPU` is a valid handle, `pVbiosImage` points to a writable
    /// 16-byte struct with a literal accepted stamp and matching size, and
    /// `pImage` (when non-null) points to a buffer of at least `size`
    /// bytes. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_GetVbiosImage;
}

// VBIOS security info (ID 0x8d3ac6b9). 621.40 handler 0x1801AA9D0 accepts
// exactly stamps 0x1000C (V1, 12 B), 0x21010 (V2, 4112 B), and 0x31014
// (V3, 4116 B); every other stamp returns -9 (IncompatibleStructVersion).
// The struct is a structured block, not an opaque bitmask:
// - +0x00 u32 version/stamp (caller supplies; handler does not rewrite it)
// - +0x04 u8 status (handler switch 1..6; 0 = unspecified)
// - +0x05 u8 mode (0..3; mode 3 is coerced to 2 for stamps < 0x31014)
// - +0x06 u8 day, +0x07 u8 month, +0x08 u16 year (from subcommand 9)
// - V1: +0x0A u16 reserved (handler writes 0); total 12 B.
// - V2 adds +0x0A reserved u16, +0x0C second day, +0x0D second month,
//   +0x0E second year, +0x10 4096-B `escDataOEMInfo` string (RM slot 1).
// - V3 places the same second date at +0x0A..+0x0D, the 4096-B
//   `escDataOEMInfo` string at +0x0E, then two words at +0x100E/+0x1010 and
//   an untouched reserved word at +0x1012.
// V2/V3 call internal 0x07000020 subcommand 10 (second date) and, for V3,
// auxiliary 0x07000024; V2/V3 also call 0x07000DF -> RM 0x20800807 to copy
// RM block slot 1 into `esc_data_oem_info`. The handler does not clear the
// caller buffer: zero-init the full struct before calling.
pub const NV_GPU_VBIOS_SECURITY_INFO_V1_STAMP: u32 = 0x0001_000C;
/// `NvAPI_GPU_GetVbiosSecurityInfo` V1 buffer size (12 B).
pub const NV_GPU_VBIOS_SECURITY_INFO_V1_SIZE: usize = 0x0C;
/// `NvAPI_GPU_GetVbiosSecurityInfo` V2 stamp (version 2, size 0x1010).
pub const NV_GPU_VBIOS_SECURITY_INFO_V2_STAMP: u32 = 0x0002_1010;
/// `NvAPI_GPU_GetVbiosSecurityInfo` V2 buffer size (4112 B).
pub const NV_GPU_VBIOS_SECURITY_INFO_V2_SIZE: usize = 0x1010;
/// `NvAPI_GPU_GetVbiosSecurityInfo` V3 stamp (version 3, size 0x1014).
pub const NV_GPU_VBIOS_SECURITY_INFO_V3_STAMP: u32 = 0x0003_1014;
/// `NvAPI_GPU_GetVbiosSecurityInfo` V3 buffer size (4116 B).
pub const NV_GPU_VBIOS_SECURITY_INFO_V3_SIZE: usize = 0x1014;

nvstruct! {
    pub struct NV_GPU_VBIOS_SECURITY_INFO {
        pub version: NvVersion,
        /// V1 payload dword (out): status|mode<<8|day<<16|month<<24.
        pub flags: u32,
        /// V1 payload dword (out): low u16 = year, high u16 = 0.
        pub padding: u32,
    }
}

/// `NvAPI_GPU_GetVbiosSecurityInfo` V2 wire struct (0x1010 bytes).
///
/// Exact stamp [`NV_GPU_VBIOS_SECURITY_INFO_V2_STAMP`]. Header `+0x04..+0x10`
/// mirrors V1 (`flags`/`padding`) plus a second date and the 4096-byte RM
/// block slot-1 string (`escDataOEMInfo`). Zero-init the full structure before
/// calling; the handler does not clear trailing bytes.
#[repr(C)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NV_GPU_VBIOS_SECURITY_INFO_V2 {
    pub version: NvVersion,
    pub status: u8,
    pub mode: u8,
    pub day: u8,
    pub month: u8,
    pub year: u16,
    pub reserved0: u16,
    pub second_day: u8,
    pub second_month: u8,
    pub second_year: u16,
    pub esc_data_oem_info: NvAPI_String,
}

impl Default for NV_GPU_VBIOS_SECURITY_INFO_V2 {
    fn default() -> Self {
        Self {
            version: NvVersion::with_version(NV_GPU_VBIOS_SECURITY_INFO_V2_STAMP),
            status: 0,
            mode: 0,
            day: 0,
            month: 0,
            year: 0,
            reserved0: 0,
            second_day: 0,
            second_month: 0,
            second_year: 0,
            esc_data_oem_info: NvAPI_String::default(),
        }
    }
}

/// `NvAPI_GPU_GetVbiosSecurityInfo` V3 wire struct (0x1014 bytes).
///
/// Exact stamp [`NV_GPU_VBIOS_SECURITY_INFO_V3_STAMP`]. Adds the two trailing
/// words written from internal command 0x07000020 subcommand 11 and auxiliary
/// command 0x07000024; `reserved0` at +0x1012 is never written by the handler
/// and stays caller-initialized. Zero-init the full structure before calling.
#[repr(C)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NV_GPU_VBIOS_SECURITY_INFO_V3 {
    pub version: NvVersion,
    pub status: u8,
    pub mode: u8,
    pub day: u8,
    pub month: u8,
    pub year: u16,
    pub second_day: u8,
    pub second_month: u8,
    pub second_year: u16,
    pub esc_data_oem_info: NvAPI_String,
    /// +0x100E: low 16 bits of subcommand 11 response (semantics unproven).
    pub subcmd11_low16: u16,
    /// +0x1010: high 16 bits of first dword from auxiliary 0x07000024
    /// (semantics unproven).
    pub aux_24_word: u16,
    /// +0x1012: handler never writes this word.
    pub reserved0: u16,
}

impl Default for NV_GPU_VBIOS_SECURITY_INFO_V3 {
    fn default() -> Self {
        Self {
            version: NvVersion::with_version(NV_GPU_VBIOS_SECURITY_INFO_V3_STAMP),
            status: 0,
            mode: 0,
            day: 0,
            month: 0,
            year: 0,
            second_day: 0,
            second_month: 0,
            second_year: 0,
            esc_data_oem_info: NvAPI_String::default(),
            subcmd11_low16: 0,
            aux_24_word: 0,
            reserved0: 0,
        }
    }
}

nvapi! {
    // Multi-tier (V1/V2/V3) entry point: the pointer type stays opaque because
    // the caller-selected stamp at +0 determines the concrete layout.
    pub type GPU_GetVbiosSecurityInfoFn = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, pSecurityInfo: *mut c_void) -> NvAPI_Status;

    /// Reads the VBIOS security info block. Struct stamps 0x1000C (V1, 12 B),
    /// 0x21010 (V2, 0x1010 B), and 0x31014 (V3, 0x1014 B); wrong stamps return
    /// IncompatibleStructVersion. The pointer must match the supplied stamp's
    /// layout and be zero-initialized; V2/V3 return `escDataOEMInfo` in their
    /// 4096-byte string field. Safe helpers:
    /// `nvapi::PhysicalGpu::vbios_security_info{,_v2,_v3,_ex}`.
    pub unsafe fn NvAPI_GPU_GetVbiosSecurityInfo;
}

nvapi! {
    pub type GPU_GetVbiosStatusStringFn = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, szStatus: *mut NvAPI_String) -> NvAPI_Status;

    /// Reads the VBIOS status as a plain (handle, out-string) call — no
    /// struct, no version gate. 621.40 handler 0x18010BB30 actually switches
    /// on arg1 as a status enum 0..52; passing a GPU handle hits the default
    /// and returns the literal "Unexpected value " (trailing space). Treat
    /// the text as a driver sentinel rather than a GPU VBIOS status.
    pub unsafe fn NvAPI_GPU_GetVbiosStatusString;
}

nvapi! {
    pub type GPU_GetPCIIdentifiersFn = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, pDeviceId: *mut u32, pSubSystemId: *mut u32, pRevisionId: *mut u32, pExtDeviceId: *mut u32) -> NvAPI_Status;

    /// This function returns the PCI identifiers associated with this GPU.
    pub unsafe fn NvAPI_GPU_GetPCIIdentifiers;
}

nvenum! {
    /// Used in NvAPI_GPU_GetGPUType().
    pub enum NV_GPU_TYPE / GpuType {
        NV_SYSTEM_TYPE_GPU_UNKNOWN / Unknown = 0,
        /// Integrated GPU
        NV_SYSTEM_TYPE_IGPU / Integrated = 1,
        /// Discrete GPU
        NV_SYSTEM_TYPE_DGPU / Discrete = 2,
    }
}
nvenum_display! {
    GpuType => {
        Unknown = "Unknown",
        Integrated = "iGPU",
        Discrete = "dGPU",
    }
}

nvapi! {
    pub type GPU_GetGPUTypeFn = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, pGpuType: *mut NV_GPU_TYPE) -> NvAPI_Status;

    /// This function returns the GPU type (integrated or discrete).
    ///
    /// See [GpuType].
    pub unsafe fn NvAPI_GPU_GetGPUType;
}

nvenum! {
    /// Used in NvAPI_GPU_GetBusType()
    pub enum NV_GPU_BUS_TYPE / BusType {
        NVAPI_GPU_BUS_TYPE_UNDEFINED / Unknown = 0,
        NVAPI_GPU_BUS_TYPE_PCI / Pci = 1,
        NVAPI_GPU_BUS_TYPE_AGP / Agp = 2,
        NVAPI_GPU_BUS_TYPE_PCI_EXPRESS / PciExpress = 3,
        NVAPI_GPU_BUS_TYPE_FPCI / Fpci = 4,
        NVAPI_GPU_BUS_TYPE_AXI / Axi = 5,
    }
}

#[allow(clippy::derivable_impls)]
impl Default for BusType {
    fn default() -> Self {
        BusType::Unknown
    }
}

nvenum_display! {
    BusType => {
        Unknown = "Unknown",
        Pci = "PCI",
        Agp = "AGP",
        PciExpress = "PCIe",
        Fpci = "FPCI",
        Axi = "AXI",
    }
}

nvapi! {
    pub type GPU_GetBusTypeFn = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, pBusType: *mut NV_GPU_BUS_TYPE) -> NvAPI_Status;

    /// This function returns the type of bus associated with this GPU.
    ///
    /// See [BusType].
    pub unsafe fn NvAPI_GPU_GetBusType;
}

nvapi! {
    pub type GPU_GetBusId = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, pBusId: *mut u32) -> NvAPI_Status;

    /// Returns the ID of the bus associated with this GPU.
    pub unsafe fn NvAPI_GPU_GetBusId;
}

nvapi! {
    pub type GPU_GetBusSlotId = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, pBusSlotId: *mut u32) -> NvAPI_Status;

    /// Returns the ID of the bus slot associated with this GPU.
    pub unsafe fn NvAPI_GPU_GetBusSlotId;
}

nvapi! {
    pub type GPU_GetIRQ = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, pIRQ: *mut u32) -> NvAPI_Status;

    /// This function returns the interrupt number associated with this GPU.
    pub unsafe fn NvAPI_GPU_GetIRQ;
}

nvapi! {
    pub type GPU_GetCurrentPCIEDownstreamWidth = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, pWidth: *mut u32) -> NvAPI_Status;

    /// This function returns the number of PCIE lanes being used for the PCIE interface
    /// downstream from the GPU.
    pub unsafe fn NvAPI_GPU_GetCurrentPCIEDownstreamWidth;
}

nvenum! {
    /// Used in NvAPI_GPU_GetSystemType()
    pub enum NV_SYSTEM_TYPE / SystemType {
        NV_SYSTEM_TYPE_UNKNOWN / Unknown = 0,
        NV_SYSTEM_TYPE_LAPTOP / Laptop = 1,
        NV_SYSTEM_TYPE_DESKTOP / Desktop = 2,
    }
}

nvenum_display! {
    SystemType => _
}

nvapi! {
    pub type GPU_GetSystemTypeFn = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, pSystemType: *mut NV_SYSTEM_TYPE) -> NvAPI_Status;

    /// This function identifies whether the GPU is a notebook GPU or a desktop GPU.
    pub unsafe fn NvAPI_GPU_GetSystemType;
}

nvapi! {
    pub type GPU_GetShaderSubPipeCountFn = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, pCount: *mut u32) -> NvAPI_Status;

    /// This function retrieves the number of Shader SubPipes on the GPU
    /// On newer architectures, this corresponds to the number of SM units
    pub unsafe fn NvAPI_GPU_GetShaderSubPipeCount;
}

nvapi! {
    pub type GPU_GetGpuCoreCountFn = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, pCount: *mut u32) -> NvAPI_Status;

    /// Retrieves the total number of cores defined for a GPU.
    /// Returns 0 on architectures that don't define GPU cores.
    pub unsafe fn NvAPI_GPU_GetGpuCoreCount;
}

nvstruct! {
    pub struct NV_BOARD_INFO_V1 {
        /// structure version
        pub version: NvVersion,
        /// Board Serial Number
        pub BoardNum: Array<[u8; 16]>,
    }
}

nvversion! { @=NV_BOARD_INFO NV_BOARD_INFO_V1(1) }

nvapi! {
    /// This API Retrieves the Board information (a unique GPU Board Serial Number) stored in the InfoROM.
    pub unsafe fn NvAPI_GPU_GetBoardInfo(hPhysicalGpu: NvPhysicalGpuHandle, pBoardInfo: *mut NV_BOARD_INFO) -> NvAPI_Status;
}

nvapi! {
    pub type GPU_GetRamBusWidthFn = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, pBusWidth: *mut u32) -> NvAPI_Status;

    /// This function returns the width of the GPU's RAM memory bus.
    pub unsafe fn NvAPI_GPU_GetRamBusWidth;
}

nvbits! {
    /// Bit masks for knowing the exact reason for performance decrease
    ///
    /// Used in `NvAPI_GPU_GetPerfDecreaseInfo`
    pub enum NVAPI_GPU_PERF_DECREASE / PerformanceDecreaseReason {
        NV_GPU_PERF_DECREASE_REASON_THERMAL_PROTECTION / THERMAL_PROTECTION = 0x01,
        NV_GPU_PERF_DECREASE_REASON_POWER_CONTROL / POWER_CONTROL = 0x02,
        NV_GPU_PERF_DECREASE_REASON_AC_BATT / AC_BATTERY = 0x04,
        NV_GPU_PERF_DECREASE_REASON_API_TRIGGERED / API_TRIGGERED = 0x08,
        NV_GPU_PERF_DECREASE_REASON_INSUFFICIENT_POWER / INSUFFICIENT_POWER = 0x10,
        NV_GPU_PERF_DECREASE_REASON_UNKNOWN / UNKNOWN = 0x00,
    }
}

nvapi! {
    /// This function retrieves reasons for the current performance decrease.
    pub unsafe fn NvAPI_GPU_GetPerfDecreaseInfo(hPhysicalGpu: NvPhysicalGpuHandle, pPerfDecrInfo: *mut NVAPI_GPU_PERF_DECREASE) -> NvAPI_Status;
}

nvbits! {
    pub enum NVAPI_GPU_WORKSTATION_FEATURE_MASK / WorkstationFeatureMask {
        NVAPI_GPU_WORKSTATION_FEATURE_MASK_SWAPGROUP / SWAPGROUP = 0x01,
        NVAPI_GPU_WORKSTATION_FEATURE_MASK_STEREO / STEREO = 0x10,
        NVAPI_GPU_WORKSTATION_FEATURE_MASK_WARPING / WARPING = 0x100,
        NVAPI_GPU_WORKSTATION_FEATURE_MASK_PIXINTENSITY / PIXINTENSITY = 0x200,
        NVAPI_GPU_WORKSTATION_FEATURE_MASK_GRAYSCALE / GRAYSCALE = 0x400,
        NVAPI_GPU_WORKSTATION_FEATURE_MASK_BPC10 / BPC10 = 0x1000,
    }
}

nvapi! {
    pub unsafe fn NvAPI_GPU_WorkstationFeatureSetup(hPhysicalGpu: NvPhysicalGpuHandle, featureEnableMask: NVAPI_GPU_WORKSTATION_FEATURE_MASK, featureDisableMask: NVAPI_GPU_WORKSTATION_FEATURE_MASK) -> NvAPI_Status;
}

nvapi! {
    /// This API queries the current set of workstation features.
    pub unsafe fn NvAPI_GPU_WorkstationFeatureQuery(hPhysicalGpu: NvPhysicalGpuHandle, pConfiguredFeatureMask: *mut NVAPI_GPU_WORKSTATION_FEATURE_MASK, pConsistentFeatureMask: *mut NVAPI_GPU_WORKSTATION_FEATURE_MASK) -> NvAPI_Status;
}

// NV_GPU_COMPUTE_CAPS — capability word returned by NvAPI_GPU_GetComputeCapabilities
// (QueryInterface ID 0xb7bcf50d). Authoritative bit semantics reversed from
// nvapi64_impl.dll handler @0x1801ABAD0 (RTTI _NV_ESC_NVAPI_GET_COMPUTE_CAPS, RM escape
// 0x7000029). IMPORTANT: despite the "compute caps" name, the bits are NOT SR-IOV /
// virtualization / large-BAR — they are PhysX / compute-software / framebuffer oriented.
// The driver maps -104 (DATA_NOT_FOUND) to a zero word, so an all-clear default is
// meaningful. A typical discrete desktop GPU reports 0x703 = BASE_COMPUTE |
// COMPUTE_CAPABLE | PHYSX_INSTALLED | VRAM_GE_256MB | PHYSX_GPU_SELECTED (note 0x4
// BOARD_DB_MATCH is absent because the GPU matched no board-DB row).
nvbits! {
    pub enum NV_GPU_COMPUTE_CAPS / ComputeCaps {
        /// Base compute-supported fallback. Forced ON (`or eax,1` @0x1801ACF1A) when
        /// neither bit 0x4 (board-DB match) nor 0x8 is set — generic compute with no
        /// board-DB qualification. NOT SR-IOV.
        NV_GPU_COMPUTE_CAPS_BASE_COMPUTE / BASE_COMPUTE = 0x1,
        /// Kernel RM escape 0x7000029 (status dword bit0) confirms the GPU is
        /// compute-capable (CUDA). The real "compute capable" bit.
        NV_GPU_COMPUTE_CAPS_COMPUTE_CAPABLE / COMPUTE_CAPABLE = 0x2,
        /// GPU's (PCI deviceId, subVendor, subDevice, revision, FB-size-MB) tuple
        /// exactly matched a row in the driver's board database (sub_1803B94B0 reads
        /// the registry/inifile board list into a 0x3020-byte buffer, ';' delimited).
        /// Absent simply means no board-DB entry matched this SKU.
        NV_GPU_COMPUTE_CAPS_BOARD_DB_MATCH / BOARD_DB_MATCH = 0x4,
        /// PhysX runtime software is installed: Physx.cpl found in the system/WoW64 dir
        /// with file version >= 8.9.4.0 (sub_18017BE10). NOT virtualization.
        NV_GPU_COMPUTE_CAPS_PHYSX_INSTALLED / PHYSX_INSTALLED = 0x100,
        /// Physical VRAM >= 256 MiB. Read via RM escape 0x700023D (or 0x7000025 if
        /// NV_USE_CARVEOUT_MEM set), KB rounded to MB, compared >= 0x40000 KB
        /// (sub_18019EC20). NOT large-BAR.
        NV_GPU_COMPUTE_CAPS_VRAM_GE_256MB / VRAM_GE_256MB = 0x200,
        /// This GPU is the registry-selected PhysX GPU
        /// (\Parameters\NVAPI\PhysxGpuId == this GPU's id, sub_18039B9C0) AND bit 0x100
        /// is set. NOT virtualization host.
        NV_GPU_COMPUTE_CAPS_PHYSX_GPU_SELECTED / PHYSX_GPU_SELECTED = 0x400,
    }
}

nvstruct! {
    /// Used in NvAPI_GPU_GetComputeCapabilities(). Versioned 8-byte struct:
    /// `[version: NvVersion][flags: NV_GPU_COMPUTE_CAPS]`. The handler requires
    /// `version == 0x00010008` (v1, sz8). Named `..._INFO` to avoid clashing with
    /// the `NV_GPU_COMPUTE_CAPS` bitmask type alias.
    pub struct NV_GPU_COMPUTE_CAPS_INFO_V1 {
        pub version: NvVersion,
        pub flags: NV_GPU_COMPUTE_CAPS,
    }
}
nvversion! { @=NV_GPU_COMPUTE_CAPS_INFO NV_GPU_COMPUTE_CAPS_INFO_V1(1) }

nvapi! {
    pub type GPU_GetComputeCapabilitiesFn = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, pCaps: *mut NV_GPU_COMPUTE_CAPS_INFO) -> NvAPI_Status;

    /// Retrieves the GPU's static compute/PhysX/framebuffer capability word.
    /// One-shot capability descriptor (not a live sensor) — appropriate for `get-info`.
    pub unsafe fn NvAPI_GPU_GetComputeCapabilities;
}

nvstruct! {
    /// Used in NvAPI_GPU_GetArchInfo()
    pub struct NV_GPU_ARCH_INFO_V1 {
        pub version: NvVersion,
        pub architecture: NV_GPU_ARCHITECTURE_ID,
        pub implementation: NV_GPU_ARCH_IMPLEMENTATION_ID,
        pub revision: NV_GPU_CHIP_REVISION,
    }
}

nvversion! { NV_GPU_ARCH_INFO_V1(1) }
nvversion! { @=NV_GPU_ARCH_INFO NV_GPU_ARCH_INFO_V1(2) }

nvapi! {
    pub type GPU_GetArchInfo = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, pGpuArchInfo: *mut NV_GPU_ARCH_INFO) -> NvAPI_Status;

    pub unsafe fn NvAPI_GPU_GetArchInfo;
}

nvenum! {
    /// NV_GPU_ARCH_INFO() values to identify Architecture level for the GPU.
    pub enum NV_GPU_ARCHITECTURE_ID / ArchitectureId {
        NV_GPU_ARCHITECTURE_T2X / T2X = 0xE0000020,
        NV_GPU_ARCHITECTURE_T3X / T3X = 0xE0000030,
        NV_GPU_ARCHITECTURE_NV40 / NV40 = 0x00000040,
        NV_GPU_ARCHITECTURE_NV50 / NV50 = 0x00000050,
        NV_GPU_ARCHITECTURE_G78 / G78 = 0x00000060,
        NV_GPU_ARCHITECTURE_G80 / G80 = 0x00000080,
        NV_GPU_ARCHITECTURE_G90 / G90 = 0x00000090,
        NV_GPU_ARCHITECTURE_GT200 / GT200 = 0x000000A0,
        NV_GPU_ARCHITECTURE_GF100 / GF100 = 0x000000C0,
        NV_GPU_ARCHITECTURE_GF110 / GF110 = 0x000000D0,
        NV_GPU_ARCHITECTURE_GK100 / GK100 = 0x000000E0,
        NV_GPU_ARCHITECTURE_GK110 / GK110 = 0x000000F0,
        NV_GPU_ARCHITECTURE_GK200 / GK200 = 0x00000100,
        NV_GPU_ARCHITECTURE_GM000 / GM000 = 0x00000110,
        NV_GPU_ARCHITECTURE_GM200 / GM200 = 0x00000120,
        NV_GPU_ARCHITECTURE_GP100 / GP100 = 0x00000130,
        NV_GPU_ARCHITECTURE_GV100 / GV100 = 0x00000140,
        NV_GPU_ARCHITECTURE_GV110 / GV110 = 0x00000150,
        NV_GPU_ARCHITECTURE_TU100 / TU100 = 0x00000160,
        NV_GPU_ARCHITECTURE_GA100 / GA100 = 0x00000170,
        // Hopper (GH) — H100/H200/H800/H20/GH200. 0x180 fills the slot
        // between Ampere GA100 (0x170) and Ada AD100 (0x190); public NVIDIA
        // nvapi.h still has no GH100 enum (only GA100/AD100/GB200), but live
        // H200 SXM (10de:2335, driver 580.173.02) confirmed GetArchInfo raw
        // id 0x180, implementation 0x0 and chip revision 0xA1 (161). The
        // local 580 shim's GetArchInfo handler copies the RM dwords through
        // raw; GH100Raw still covers any unexpected implementation value.
        NV_GPU_ARCHITECTURE_GH100 / GH100 = 0x00000180,
        // Ada Lovelace (AD). NOTE: the authoritative NVIDIA nvapi.h assigns
        // AD100 = 0x190 (NOT 0x180 — that was a stale assumption). Ada GPUs
        // (RTX 40 / RTX 50 consumer, L4/L40 server) report architecture_id
        // 0x190; e.g. AD107 (RTX 4060 Laptop) reports id=400=0x190, impl=7.
        NV_GPU_ARCHITECTURE_AD100 / AD100 = 0x00000190,
        // Blackwell (GB). RTX 50 consumer + B100/B200 server.
        NV_GPU_ARCHITECTURE_GB200 / GB200 = 0x000001B0,
    }
}

pub const NV_GPU_ARCHITECTURE_T4X: NV_GPU_ARCHITECTURE_ID = NV_GPU_ARCHITECTURE_NV40;
pub const NV_GPU_ARCHITECTURE_T12X: NV_GPU_ARCHITECTURE_ID = NV_GPU_ARCHITECTURE_NV40;

nvenum_display! {
    ArchitectureId => {
        NV40 = "NV40 / T12X / T4X",
        _ = _,
    }
}

nvenum! {
    pub enum NV_GPU_ARCH_IMPLEMENTATION_ID_T2X / ArchitectureImplementationT2X {
        NV_GPU_ARCH_IMPLEMENTATION_T20 / T20 = 0x00000000,
    }
}
nvenum_display! {
    ArchitectureImplementationT2X => _
}

nvenum! {
    pub enum NV_GPU_ARCH_IMPLEMENTATION_ID_T3X / ArchitectureImplementationT3X {
        NV_GPU_ARCH_IMPLEMENTATION_T30 / T30 = 0x00000000,
        NV_GPU_ARCH_IMPLEMENTATION_T35 / T35 = 0x00000005,
    }
}
nvenum_display! {
    ArchitectureImplementationT3X => _
}

nvenum! {
    pub enum NV_GPU_ARCH_IMPLEMENTATION_ID_T4X / ArchitectureImplementationT4X {
        NV_GPU_ARCH_IMPLEMENTATION_T40 / T40 = 0x00000000,
    }
}
nvenum_display! {
    ArchitectureImplementationT4X => _
}

nvenum! {
    pub enum NV_GPU_ARCH_IMPLEMENTATION_ID_T12X / ArchitectureImplementationT12X {
        NV_GPU_ARCH_IMPLEMENTATION_T124 / T124 = 0x00000000,
    }
}
nvenum_display! {
    ArchitectureImplementationT12X => _
}

nvenum! {
    pub enum NV_GPU_ARCH_IMPLEMENTATION_ID_NV40 / ArchitectureImplementationNV40 {
        NV_GPU_ARCH_IMPLEMENTATION_NV40 / NV40 = 0x00000000,
        NV_GPU_ARCH_IMPLEMENTATION_NV41 / NV41 = 0x00000001,
        NV_GPU_ARCH_IMPLEMENTATION_NV42 / NV42 = 0x00000002,
        NV_GPU_ARCH_IMPLEMENTATION_NV43 / NV43 = 0x00000003,
        NV_GPU_ARCH_IMPLEMENTATION_NV44 / NV44 = 0x00000004,
        NV_GPU_ARCH_IMPLEMENTATION_NV44A / NV44A = 0x0000000A,
        NV_GPU_ARCH_IMPLEMENTATION_NV46 / NV46 = 0x00000006,
        NV_GPU_ARCH_IMPLEMENTATION_NV47 / NV47 = 0x00000007,
        NV_GPU_ARCH_IMPLEMENTATION_NV49 / NV49 = 0x00000009,
        NV_GPU_ARCH_IMPLEMENTATION_NV4B / NV4B = 0x0000000B,
        NV_GPU_ARCH_IMPLEMENTATION_NV4C / NV4C = 0x0000000C,
        NV_GPU_ARCH_IMPLEMENTATION_NV4E / NV4E = 0x0000000E,
    }
}
nvenum_display! {
    ArchitectureImplementationNV40 => _
}

nvenum! {
    pub enum NV_GPU_ARCH_IMPLEMENTATION_ID_NV50 / ArchitectureImplementationNV50 {
        NV_GPU_ARCH_IMPLEMENTATION_NV50 / NV50 = 0x00000000,
        NV_GPU_ARCH_IMPLEMENTATION_NV63 / NV63 = 0x00000003,
        NV_GPU_ARCH_IMPLEMENTATION_NV67 / NV67 = 0x00000007,
    }
}
nvenum_display! {
    ArchitectureImplementationNV50 => _
}

nvenum! {
    pub enum NV_GPU_ARCH_IMPLEMENTATION_ID_G80 / ArchitectureImplementationG80 {
        NV_GPU_ARCH_IMPLEMENTATION_G84 / G84 = 0x00000004,
        NV_GPU_ARCH_IMPLEMENTATION_G86 / G86 = 0x00000006,
    }
}
nvenum_display! {
    ArchitectureImplementationG80 => _
}

nvenum! {
    pub enum NV_GPU_ARCH_IMPLEMENTATION_ID_G90 / ArchitectureImplementationG90 {
        NV_GPU_ARCH_IMPLEMENTATION_G92 / G92 = 0x00000002,
        NV_GPU_ARCH_IMPLEMENTATION_G94 / G94 = 0x00000004,
        NV_GPU_ARCH_IMPLEMENTATION_G96 / G96 = 0x00000006,
        NV_GPU_ARCH_IMPLEMENTATION_G98 / G98 = 0x00000008,
    }
}
nvenum_display! {
    ArchitectureImplementationG90 => _
}

nvenum! {
    pub enum NV_GPU_ARCH_IMPLEMENTATION_ID_GT200 / ArchitectureImplementationGT200 {
        NV_GPU_ARCH_IMPLEMENTATION_GT200 / GT200 = 0x00000000,
        NV_GPU_ARCH_IMPLEMENTATION_GT212 / GT212 = 0x00000002,
        NV_GPU_ARCH_IMPLEMENTATION_GT214 / GT214 = 0x00000004,
        NV_GPU_ARCH_IMPLEMENTATION_GT215 / GT215 = 0x00000003,
        NV_GPU_ARCH_IMPLEMENTATION_GT216 / GT216 = 0x00000005,
        NV_GPU_ARCH_IMPLEMENTATION_GT218 / GT218 = 0x00000008,
        NV_GPU_ARCH_IMPLEMENTATION_MCP77 / MCP77 = 0x0000000A,
        NV_GPU_ARCH_IMPLEMENTATION_GT21C / GT21C = 0x0000000B,
        NV_GPU_ARCH_IMPLEMENTATION_MCP79 / MCP79 = 0x0000000C,
        NV_GPU_ARCH_IMPLEMENTATION_GT21A / GT21A = 0x0000000D,
        NV_GPU_ARCH_IMPLEMENTATION_MCP89 / MCP89 = 0x0000000F,
    }
}
nvenum_display! {
    ArchitectureImplementationGT200 => _
}

nvenum! {
    pub enum NV_GPU_ARCH_IMPLEMENTATION_ID_GF100 / ArchitectureImplementationGF100 {
        NV_GPU_ARCH_IMPLEMENTATION_GF100 / GF100 = 0x00000000,
        NV_GPU_ARCH_IMPLEMENTATION_GF104 / GF104 = 0x00000004,
        NV_GPU_ARCH_IMPLEMENTATION_GF106 / GF106 = 0x00000003,
        NV_GPU_ARCH_IMPLEMENTATION_GF108 / GF108 = 0x00000001,
    }
}
nvenum_display! {
    ArchitectureImplementationGF100 => _
}

nvenum! {
    pub enum NV_GPU_ARCH_IMPLEMENTATION_ID_GF110 / ArchitectureImplementationGF110 {
        NV_GPU_ARCH_IMPLEMENTATION_GF110 / GF110 = 0x00000000,
        NV_GPU_ARCH_IMPLEMENTATION_GF116 / GF116 = 0x00000006,
        NV_GPU_ARCH_IMPLEMENTATION_GF117 / GF117 = 0x00000007,
        NV_GPU_ARCH_IMPLEMENTATION_GF118 / GF118 = 0x00000008,
        NV_GPU_ARCH_IMPLEMENTATION_GF119 / GF119 = 0x00000009,
    }
}
nvenum_display! {
    ArchitectureImplementationGF110 => _
}

nvenum! {
    pub enum NV_GPU_ARCH_IMPLEMENTATION_ID_GK100 / ArchitectureImplementationGK100 {
        NV_GPU_ARCH_IMPLEMENTATION_GK104 / GK104 = 0x00000004,
        NV_GPU_ARCH_IMPLEMENTATION_GK106 / GK106 = 0x00000006,
        NV_GPU_ARCH_IMPLEMENTATION_GK107 / GK107 = 0x00000007,
        NV_GPU_ARCH_IMPLEMENTATION_GK20A / GK20A = 0x0000000A,
    }
}
nvenum_display! {
    ArchitectureImplementationGK100 => _
}

nvenum! {
    pub enum NV_GPU_ARCH_IMPLEMENTATION_ID_GK110 / ArchitectureImplementationGK110 {
        NV_GPU_ARCH_IMPLEMENTATION_GK110 / GK110 = 0x00000000,
    }
}
nvenum_display! {
    ArchitectureImplementationGK110 => _
}

nvenum! {
    pub enum NV_GPU_ARCH_IMPLEMENTATION_ID_GK200 / ArchitectureImplementationGK200 {
        NV_GPU_ARCH_IMPLEMENTATION_GK208 / GK208 = 0x00000008,
    }
}
nvenum_display! {
    ArchitectureImplementationGK200 => _
}

nvenum! {
    pub enum NV_GPU_ARCH_IMPLEMENTATION_ID_GM200 / ArchitectureImplementationGM200 {
        NV_GPU_ARCH_IMPLEMENTATION_GM204 / GM204 = 0x00000004,
        NV_GPU_ARCH_IMPLEMENTATION_GM206 / GM206 = 0x00000006,
    }
}
nvenum_display! {
    ArchitectureImplementationGM200 => _
}

nvenum! {
    pub enum NV_GPU_ARCH_IMPLEMENTATION_ID_GP100 / ArchitectureImplementationGP100 {
        NV_GPU_ARCH_IMPLEMENTATION_GP100 / GP100 = 0x00000000,
        NV_GPU_ARCH_IMPLEMENTATION_GP000 / GP000 = 0x00000001,
        NV_GPU_ARCH_IMPLEMENTATION_GP102 / GP102 = 0x00000002,
        NV_GPU_ARCH_IMPLEMENTATION_GP104 / GP104 = 0x00000004,
        NV_GPU_ARCH_IMPLEMENTATION_GP106 / GP106 = 0x00000006,
        NV_GPU_ARCH_IMPLEMENTATION_GP107 / GP107 = 0x00000007,
        NV_GPU_ARCH_IMPLEMENTATION_GP108 / GP108 = 0x00000008,
    }
}
nvenum_display! {
    ArchitectureImplementationGP100 => _
}

nvenum! {
    pub enum NV_GPU_ARCH_IMPLEMENTATION_ID_GV100 / ArchitectureImplementationGV100 {
        NV_GPU_ARCH_IMPLEMENTATION_GV100 / GV100 = 0x00000000,
        NV_GPU_ARCH_IMPLEMENTATION_GV10B / GV10B = 0x0000000B,
    }
}
nvenum_display! {
    ArchitectureImplementationGV100 => _
}

nvenum! {
    pub enum NV_GPU_ARCH_IMPLEMENTATION_ID_TU100 / ArchitectureImplementationTU100 {
        NV_GPU_ARCH_IMPLEMENTATION_TU100 / TU100 = 0x00000000,
        NV_GPU_ARCH_IMPLEMENTATION_TU102 / TU102 = 0x00000002,
        NV_GPU_ARCH_IMPLEMENTATION_TU104 / TU104 = 0x00000004,
        NV_GPU_ARCH_IMPLEMENTATION_TU106 / TU106 = 0x00000006,
        NV_GPU_ARCH_IMPLEMENTATION_TU116 / TU116 = 0x00000008,
        NV_GPU_ARCH_IMPLEMENTATION_TU117 / TU117 = 0x00000007,
        NV_GPU_ARCH_IMPLEMENTATION_TU000 / TU000 = 0x00000001,
    }
}
nvenum_display! {
    ArchitectureImplementationTU100 => _
}

nvenum! {
    pub enum NV_GPU_ARCH_IMPLEMENTATION_ID_GA100 / ArchitectureImplementationGA100 {
        NV_GPU_ARCH_IMPLEMENTATION_GA100 / GA100 = 0x00000000,
        NV_GPU_ARCH_IMPLEMENTATION_GA102 / GA102 = 0x00000002,
        NV_GPU_ARCH_IMPLEMENTATION_GA104 / GA104 = 0x00000004,
    }
}
nvenum_display! {
    ArchitectureImplementationGA100 => _
}

nvenum! {
    pub enum NV_GPU_ARCH_IMPLEMENTATION_ID_GH100 / ArchitectureImplementationGH100 {
        /// GH100 baseline — live-confirmed on H200 SXM (10de:2335, driver
        /// 580.173.02: GetArchInfo implementation 0, revision 0xA1); not
        /// present in public nvapi.h.
        NV_GPU_ARCH_IMPLEMENTATION_GH100 / GH100 = 0x00000000,
    }
}
nvenum_display! {
    ArchitectureImplementationGH100 => _
}

nvenum! {
    pub enum NV_GPU_ARCH_IMPLEMENTATION_ID_AD100 / ArchitectureImplementationAD100 {
        NV_GPU_ARCH_IMPLEMENTATION_AD102 / AD102 = 0x00000002,
        NV_GPU_ARCH_IMPLEMENTATION_AD103 / AD103 = 0x00000003,
        NV_GPU_ARCH_IMPLEMENTATION_AD104 / AD104 = 0x00000004,
        // AD106 (0x06) / AD107 (0x07) are not in the upstream nvapi.h enum,
        // but the driver reports them (RTX 4060 Laptop = AD107, impl=7). Keep
        // them named so the hi-layer can render "AD106"/"AD107" instead of the
        // raw value, matching how GPU-Z / nvapi report these chips.
        NV_GPU_ARCH_IMPLEMENTATION_AD106 / AD106 = 0x00000006,
        NV_GPU_ARCH_IMPLEMENTATION_AD107 / AD107 = 0x00000007,
    }
}
nvenum_display! {
    ArchitectureImplementationAD100 => _
}

nvenum! {
    pub enum NV_GPU_ARCH_IMPLEMENTATION_ID_GB200 / ArchitectureImplementationGB200 {
        NV_GPU_ARCH_IMPLEMENTATION_GB202 / GB202 = 0x00000002,
        /// GB10 / Grace-Blackwell SoC (live: NVIDIA GB10 reports
        /// architecture GB200=0x1B0, implementation 0x0B, revision 0xA1).
        NV_GPU_ARCH_IMPLEMENTATION_GB20B / GB20B = 0x0000000B,
    }
}
nvenum_display! {
    ArchitectureImplementationGB200 => _
}

pub type NV_GPU_ARCH_IMPLEMENTATION_ID = NV_GPU_ARCH_IMPLEMENTATION_ID_AD100;

nvenum! {
    pub enum NV_GPU_CHIP_REVISION / ChipRevision {
        /// QT chip
        NV_GPU_CHIP_REV_EMULATION_QT / QT = 0x00000000,
        /// FPGA implementation of the chipset
        NV_GPU_CHIP_REV_EMULATION_FPGA / FPGA = 0x00000001,
        /// First silicon chipset revision
        NV_GPU_CHIP_REV_A01 / A01 = 0x00000011,
        /// Second Silicon chipset revision
        NV_GPU_CHIP_REV_A02 / A02 = 0x00000012,
        /// Third Silicon chipset revision
        NV_GPU_CHIP_REV_A03 / A03 = 0x00000013,
        /// Unknown chip revision
        NV_GPU_CHIP_REV_UNKNOWN / Unknown = 0xffffffff,
    }
}

nvenum_display! {
    ChipRevision => _
}

#[allow(clippy::derivable_impls)]
impl Default for ChipRevision {
    fn default() -> Self {
        ChipRevision::Unknown
    }
}

/// Undocumented API
pub mod undocumented {
    use crate::prelude_::*;

    pub const NVAPI_MAX_PROCESSES: usize = 128;

    nvapi! {
        pub type GPU_GetShaderPipeCountFn = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, pCount: *mut u32) -> NvAPI_Status;

        pub unsafe fn NvAPI_GPU_GetShaderPipeCount;
    }

    nvenum! {
        /// Undocumented function NvAPI_GPU_GetRamType()
        pub enum NV_GPU_RAM_TYPE / RamType {
            NV_GPU_RAM_UNKNOWN / Unknown = 0,
            NV_GPU_RAM_SDRAM / SDRAM = 1,
            NV_GPU_RAM_DDR1 / DDR1 = 2,
            NV_GPU_RAM_DDR2 / DDR2 = 3,
            NV_GPU_RAM_GDDR2 / GDDR2 = 4,
            NV_GPU_RAM_GDDR3 / GDDR3 = 5,
            NV_GPU_RAM_GDDR4 / GDDR4 = 6,
            NV_GPU_RAM_DDR3 / DDR3 = 7,
            NV_GPU_RAM_GDDR5 / GDDR5 = 8,
            NV_GPU_RAM_LPDDR2 / LPDDR2 = 9,
            NV_GPU_RAM_GDDR5X / GDDR5X = 10,
            /// HBM1. Linux 580 `GetRamType` handler 0xD670 maps RM FB_INFO
            /// RAM_TYPE code 0xE to NVAPI 11; core RM naming `0xE => "HBM1"`.
            NV_GPU_RAM_HBM1 / HBM1 = 11,
            /// HBM2. Linux 580 handler 0xD670 maps RM FB_INFO code 0xF to
            /// NVAPI 12; core RM naming `0xF => "HBM2"`.
            NV_GPU_RAM_HBM2 / HBM2 = 12,
            /// SDDR4. Linux 580 handler 0xD670 maps RM FB_INFO code 0xC to
            /// NVAPI 13; core RM naming `0xC => "SDDR4"`.
            NV_GPU_RAM_SDDR4 / SDDR4 = 13,
            /// GDDR6. Live-confirmed on desktop TU106 (RTX 2070, 610.47
            /// Windows): GetRamType rc=0 raw=14 — the NVAPI encoding slots
            /// GDDR6 right below GDDR6X=15 (distinct from the RM
            /// FB_INFO RAM_TYPE encoding, where GDDR6=0x11).
            NV_GPU_RAM_GDDR6 / GDDR6 = 14,
            NV_GPU_RAM_GDDR6X / GDDR6X = 15,
            /// GDDR7. Live-confirmed on RTX PRO 6000 Blackwell Server Edition
            /// (580.173.02 Linux): NvAPI_GPU_GetRamType rc=0 raw=16 —
            /// tests/blackwell_pro6000_identity_live.rs.
            NV_GPU_RAM_GDDR7 / GDDR7 = 16,
        }
    }

    nvenum_display! {
        RamType => _
    }

    nvapi! {
        pub type GPU_GetRamTypeFn = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, pMemType: *mut NV_GPU_RAM_TYPE) -> NvAPI_Status;

        /// Undocumented function.
        pub unsafe fn NvAPI_GPU_GetRamType;
    }

    nvenum! {
        /// Undocumented function NvAPI_GPU_GetRamMaker()
        pub enum NV_GPU_RAM_MAKER / RamMaker {
            NV_GPU_RAM_MAKER_UNKNOWN / Unknown = 0,
            NV_GPU_RAM_MAKER_SAMSUNG / Samsung = 1,
            NV_GPU_RAM_MAKER_QIMONDA / Qimonda = 2,
            NV_GPU_RAM_MAKER_ELPIDA / Elpida = 3,
            NV_GPU_RAM_MAKER_ETRON / Etron = 4,
            NV_GPU_RAM_MAKER_NANYA / Nanya = 5,
            NV_GPU_RAM_MAKER_HYNIX / Hynix = 6,
            NV_GPU_RAM_MAKER_MOSEL / Mosel = 7,
            NV_GPU_RAM_MAKER_WINBOND / Winbond = 8,
            NV_GPU_RAM_MAKER_ELITE / Elite = 9,
            NV_GPU_RAM_MAKER_MICRON / Micron = 10,
        }
    }

    nvenum_display! {
        RamMaker => _
    }

    nvapi! {
        pub type GPU_GetRamMakerFn = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, pRamMaker: *mut NV_GPU_RAM_MAKER) -> NvAPI_Status;

        /// Undocumented function.
        pub unsafe fn NvAPI_GPU_GetRamMaker;
    }

    nvapi! {
        pub type GPU_GetRamBankCountFn = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, pRamBankCount: *mut u32) -> NvAPI_Status;

        /// Undocumented function.
        pub unsafe fn NvAPI_GPU_GetRamBankCount;
    }

    nvenum! {
        /// Undocumented function NvAPI_GPU_GetFoundry()
        pub enum NV_GPU_FOUNDRY / Foundry {
            NV_GPU_FOUNDRY_UNKNOWN / Unknown = 0,
            NV_GPU_FOUNDRY_TSMC / TSMC = 1,
            NV_GPU_FOUNDRY_UMC / UMC = 2,
            NV_GPU_FOUNDRY_IBM / IBM = 3,
            NV_GPU_FOUNDRY_SMIC / SMIC = 4,
            NV_GPU_FOUNDRY_CSM / CSM = 5,
            NV_GPU_FOUNDRY_TOSHIBA / Toshiba = 6,
        }
    }

    nvenum_display! {
        Foundry => {
            TSMC = "Taiwan Semiconductor Manufacturing Company (TSMC)",
            UMC = "United Microelectronics Corporation (UMC)",
            IBM = "IBM Microelectronics",
            SMIC = "Semiconductor Manufacturing International Corporation (SMIC)",
            CSM = "Chartered Semiconductor Manufacturing (CSM)",
            Toshiba = "Toshiba Corporation",
            _ = _,
        }
    }

    nvapi! {
        pub type GPU_GetFoundryFn = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, pFoundry: *mut NV_GPU_FOUNDRY) -> NvAPI_Status;

        /// Undocumented function.
        pub unsafe fn NvAPI_GPU_GetFoundry;
    }

    nvapi! {
        pub unsafe fn NvAPI_GPU_GetFBWidthAndLocation(hPhysicalGpu: NvPhysicalGpuHandle, pWidth: *mut u32, pLocation: *mut u32) -> NvAPI_Status;
    }

    nvenum! {
        pub enum NV_GPU_VENDOR / VendorId {
            NV_GPU_VENDOR_UNKNOWN / Unknown = 0,
            NV_GPU_VENDOR_ASUS / ASUS = 0x1043,
            NV_GPU_VENDOR_ELSA / Elsa = 0x1048,
            NV_GPU_VENDOR_LEADTEK / Leadtek = 0x107d,
            NV_GPU_VENDOR_GAINWARD / Gainward = 0x10b0,
            NV_GPU_VENDOR_NVIDIA / NVIDIA = 0x10de,
            NV_GPU_VENDOR_GIGABYTE / Gigabyte = 0x1458,
            NV_GPU_VENDOR_MSI / MSI = 0x1462,
            NV_GPU_VENDOR_PNY_ / PNY_ = 0x154b, // maybe storage devices
            NV_GPU_VENDOR_PALIT / Palit = 0x1569,
            NV_GPU_VENDOR_XFX / XFX = 0x1682,
            NV_GPU_VENDOR_CLUB3D / Club3D = 0x196d,
            NV_GPU_VENDOR_PNY / PNY = 0x196e,
            NV_GPU_VENDOR_ZOTAC / Zotac = 0x19da,
            NV_GPU_VENDOR_BFG / BFG = 0x19f1,
            NV_GPU_VENDOR_POV / PoV = 0x1acc,
            NV_GPU_VENDOR_GALAX / Galax = 0x1b4c, // KFA2 in EU
            NV_GPU_VENDOR_EVGA / EVGA = 0x3842,
            NV_GPU_VENDOR_COLORFUL / Colorful = 0x7377,
        }
    }

    nvenum_display! {
        VendorId => {
            ASUS = "ASUSTeK Computer Inc.",
            Gigabyte = "Gigabyte Technology",
            MSI = "Micro-Star International",
            PNY_ = "PNY",
            Galax = "Galax / KFA2",
            _ = _,
        }
    }

    #[allow(clippy::derivable_impls)]
    impl Default for VendorId {
        fn default() -> Self {
            VendorId::Unknown
        }
    }

    nvapi! {
        pub unsafe fn NvAPI_GetGPUIDfromPhysicalGPU(hPhysicalGpu: NvPhysicalGpuHandle, gpuid: *mut u32) -> NvAPI_Status;
    }

    nvapi! {
        pub unsafe fn NvAPI_GPU_GetShortName(hPhysicalGpu: NvPhysicalGpuHandle, pName: *mut NvAPI_ShortString) -> NvAPI_Status;
    }

    nvapi! {
        pub unsafe fn NvAPI_GPU_GetPartitionCount(hPhysicalGpu: NvPhysicalGpuHandle, pPartitionCount: *mut u32) -> NvAPI_Status;
    }

    nvapi! {
        pub unsafe fn NvAPI_GetDriverModel(hPhysicalGpu: NvPhysicalGpuHandle, pDriverModel: *mut u32) -> NvAPI_Status;
    }

    nvapi! {
        pub unsafe fn NvAPI_GPU_GetUUID(hPhysicalGpu: NvPhysicalGpuHandle, pUuid: *mut NvAPI_ShortString) -> NvAPI_Status;
    }
}

/// GPU UUID structure (V1) for `NvAPI_GPU_GetUUID`.
///
/// Introduced in R595. On older drivers the string-based `NvAPI_ShortString` overload
/// is used instead; on newer drivers (especially with 10/20-series GPUs) the driver
/// may return `NVAPI_INCOMPATIBLE_STRUCT_VERSION` for the string overload and expect
/// this versioned struct instead.
#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct NV_GPU_UUID_V1 {
    pub version: NvVersion,
    pub uuid: [u8; NVAPI_UUID_LEN],
}

unsafe impl zerocopy::IntoBytes for NV_GPU_UUID_V1 {
    fn only_derive_is_allowed_to_implement_this_trait()
    where
        Self: Sized,
    {
    }
}
unsafe impl zerocopy::Immutable for NV_GPU_UUID_V1 {
    fn only_derive_is_allowed_to_implement_this_trait()
    where
        Self: Sized,
    {
    }
}

unsafe impl zerocopy::FromBytes for NV_GPU_UUID_V1 {
    fn only_derive_is_allowed_to_implement_this_trait()
    where
        Self: Sized,
    {
    }
}
unsafe impl zerocopy::TryFromBytes for NV_GPU_UUID_V1 {
    fn only_derive_is_allowed_to_implement_this_trait()
    where
        Self: Sized,
    {
    }
    fn is_bit_valid<A>(candidate: zerocopy::Maybe<'_, Self, A>) -> bool
    where
        A: zerocopy::invariant::Alignment,
    {
        // plain old data: every bit pattern is valid
        let _ = candidate;
        true
    }
}
unsafe impl zerocopy::FromZeros for NV_GPU_UUID_V1 {
    fn only_derive_is_allowed_to_implement_this_trait()
    where
        Self: Sized,
    {
    }
}

impl crate::nvapi::VersionedStructField for NV_GPU_UUID_V1 {
    fn nvapi_version_ref(&self) -> &NvVersion {
        &self.version
    }

    fn nvapi_version_mut(&mut self) -> &mut NvVersion {
        &mut self.version
    }
}

impl crate::nvapi::StructVersion<1> for NV_GPU_UUID_V1 {
    const NVAPI_VERSION: NvVersion = NvVersion::with_struct::<Self>(1);
}

impl Default for NV_GPU_UUID_V1 {
    fn default() -> Self {
        use crate::nvapi::StructVersion;
        Self {
            version: <Self as StructVersion<1>>::NVAPI_VERSION,
            uuid: [0u8; NVAPI_UUID_LEN],
        }
    }
}

// ------------------------------------------------------------------
// PCI-e link control + BAR topology (R465 + 621.01 IDA).
// All three handlers live behind RM escapes in the 0x070000xx family.
// ------------------------------------------------------------------
//
// GetBarInfo (ID 0xE4B701E3):
// - R465 handler @0x1801C9910 has NO version check: escape 0x0700004D,
//   192-byte scratch (gpu handle at +0x30, BAR table at +0x40). Caller
//   struct has no version dword; handler writes count at +4 (≤ 8) and
//   16-byte records at +8: {u32 tag, u32 size-or-flags, u64 base}.
// - 621.01 handler @0x18018E7E0 (`nvapi64_impl.dll`) checks the first
//   dword: it accepts only 0x10088 (V1) or 0x20148 (V2) and rejects
//   everything else with -9. Layout is a 328-byte V2 buffer:
//     +0  u32 magic (0x20148)
//     +4  u8  bar_count (≤ 8)
//     +5  pad[3]
//     +8  8 × 40-byte records:
//         +0  u32 tag
//         +4  u32 size_mib (raw size >> 20)
//         +8  u64 base
//         +16 u64 size_bytes (V2 only; V1 leaves this zero)
//         +24 u64 reserved
//   V1 (0x10088) uses the same 40-byte record stride but omits the
//   size_bytes write. IMPORTANT: the handler always writes 40-byte-strided
//   records, so callers must pass a 328-byte buffer even for V1 to avoid
//   overflowing a 136-byte buffer when count > 3.
//
// SetCurrentPCIEWidth (ID 0x3F28E1B9, @0x1801EE360) and
// SetCurrentPCIESpeed (ID 0x3BD32008, @0x1801EE1F0): `fn(hGpu, value)` —
// escapes 0x07000053 / 0x0700006D respectively, 56-byte buffer with the
// (gpu, value) pair at +0x30. BOTH are gated by the driver-global
// capability bit 12 (`(dword >> 12) & 1` @0x18037BD10) — the same gate
// that makes the public SetCoolerLevels return -104 on boards whose
// fan/PCIe surfaces are owned elsewhere (e.g. 1650 SUPER). On gated
// boards the refuse path runs before any escape.
nvstruct! {
    /// Caller buffer for [`NvAPI_GPU_GetBarInfo`] on versioned drivers
    /// (621.01+): 328-byte V2 layout = 8-byte header + 8 × 40-byte records.
    /// Stamp with [`Self::MAGIC_V2`] (0x20148) first, falling back to
    /// [`Self::MAGIC_V1`] (0x10088) on older stamped drivers.
    pub struct NV_GPU_BAR_INFO {
        /// handler-accepted version magic (u32, no NvVersion packing):
        /// 0x10088 (V1) or 0x20148 (V2)
        pub version: u32,
        /// number of valid records in `bars` (driver-written, ≤ 8)
        pub bar_count: u8,
        pub padding: Padding<[u8; 3]>,
        /// 8 × 40-byte records (see module comment for field offsets)
        pub bars: Array<[[u8; 40]; 8]>,
    }
}

impl NV_GPU_BAR_INFO {
    /// Accepted V1 magic (version 1, legacy size 0x88 = 136).
    pub const MAGIC_V1: u32 = 0x10088;
    /// Accepted V2 magic (version 2, size 0x148 = 328).
    pub const MAGIC_V2: u32 = 0x20148;
    /// Size of one BAR record in the versioned layout.
    pub const RECORD_STRIDE: usize = 40;
    /// Maximum number of BAR records.
    pub const MAX_BARS: usize = 8;

    /// Clamped record count (driver may write anything; cap at 8).
    pub fn bar_count(&self) -> usize {
        (self.bar_count as usize).min(Self::MAX_BARS)
    }

    fn rec(&self, index: usize) -> Option<&[u8; 40]> {
        if index >= self.bar_count() {
            return None;
        }
        self.bars.data.get(index)
    }

    /// The (tag, size_mib, base) triple of record `index`.
    pub fn record(&self, index: usize) -> Option<(u32, u32, u64)> {
        let r = self.rec(index)?;
        let tag = u32::from_le_bytes(r[0..4].try_into().ok()?);
        let size_mib = u32::from_le_bytes(r[4..8].try_into().ok()?);
        let base = u64::from_le_bytes(r[8..16].try_into().ok()?);
        Some((tag, size_mib, base))
    }

    /// V2 raw size in bytes (`rec+16`; zero on V1 or an I/O BAR).
    pub fn record_size_bytes(&self, index: usize) -> Option<u64> {
        let r = self.rec(index)?;
        Some(u64::from_le_bytes(r[16..24].try_into().ok()?))
    }
}

nvstruct! {
    /// Pre-versioning R465 caller buffer for [`NvAPI_GPU_GetBarInfo`]
    /// (136 bytes, unstamped): count at +4 and 8 × 16-byte records at +8.
    /// Probed first for R465 compatibility (that handler ignores the version
    /// dword); newer drivers reject the zero version and fall through to the
    /// stamped layouts. Callers should back the probe with a full 328-byte
    /// [`NV_GPU_BAR_INFO`] allocation so a versioned handler cannot overflow
    /// the legacy-sized view.
    pub struct NV_GPU_BAR_INFO_LEGACY {
        /// unused by the R465 handler (leave zeroed)
        pub reserved: u32,
        /// number of valid records in `bars` (driver-written, ≤ 8)
        pub bar_count: u8,
        pub padding: Padding<[u8; 3]>,
        /// per-BAR records: {tag u32, size/flags u32, base u64} — 16 B each.
        pub bars: Array<[[u32; 4]; 8]>,
    }
}

impl NV_GPU_BAR_INFO_LEGACY {
    /// Clamped legacy record count.
    pub fn bar_count(&self) -> usize {
        (self.bar_count as usize).min(NV_GPU_BAR_INFO::MAX_BARS)
    }

    /// The (tag, size, base) triple of legacy record `index`.
    pub fn record(&self, index: usize) -> Option<(u32, u32, u64)> {
        if index >= self.bar_count() {
            return None;
        }
        let r = self.bars.data.get(index)?;
        let base = (r[2] as u64) | ((r[3] as u64) << 32);
        Some((r[0], r[1], base))
    }
}

nvapi! {
    /// Undocumented (ID 0xE4B701E3, escape 0x0700004D): read the GPU's PCI
    /// BAR topology — count + per-BAR {tag, size/flags, base} records.
    pub unsafe fn NvAPI_GPU_GetBarInfo(hPhysicalGPU: NvPhysicalGpuHandle, pBarInfo: *mut NV_GPU_BAR_INFO) -> NvAPI_Status;
}

nvapi! {
    /// Undocumented (ID 0x3F28E1B9, escape 0x07000053): set the current
    /// PCIe link width. Capability-gated (bit 12) — returns -104-class
    /// refusal on boards where the surface is disabled.
    pub unsafe fn NvAPI_GPU_SetCurrentPCIEWidth(hPhysicalGPU: NvPhysicalGpuHandle, width: u32) -> NvAPI_Status;
}

nvapi! {
    /// Undocumented (ID 0x3BD32008, escape 0x0700006D): set the current
    /// PCIe link speed (gen). Capability-gated (bit 12) — same refusal
    /// class as [`NvAPI_GPU_SetCurrentPCIEWidth`].
    pub unsafe fn NvAPI_GPU_SetCurrentPCIESpeed(hPhysicalGPU: NvPhysicalGpuHandle, speed: u32) -> NvAPI_Status;
}

// ---------------------------------------------------------------------------
// GPU-Z 2.71 audit gap-fill (gpuz-sensor-audit.md §9): count/identity family.
// (handle, *mut u32) reads; GPU-Z 2.71 resolves every one for its
// compute-capability panel. Already present elsewhere in this file and NOT
// redeclared here: GetShaderPipeCount, GetShaderSubPipeCount,
// GetPartitionCount, GetGpuCoreCount, GetSerialNumber, GetRamMaker,
// GetPerGpuTopologyStatus.
// ---------------------------------------------------------------------------

nvapi! {
    /// Number of video processing engines (VPE).
    pub unsafe fn NvAPI_GPU_GetVPECount(hPhysicalGPU: NvPhysicalGpuHandle, pCount: *mut u32) -> NvAPI_Status;
}

nvapi! {
    /// Number of raster backends (ROP clusters).
    pub unsafe fn NvAPI_GPU_GetRasterBackendCount(hPhysicalGPU: NvPhysicalGpuHandle, pCount: *mut u32) -> NvAPI_Status;
}

nvapi! {
    /// Total TPC count.
    pub unsafe fn NvAPI_GPU_GetTotalTPCCount(hPhysicalGPU: NvPhysicalGpuHandle, pCount: *mut u32) -> NvAPI_Status;
}

nvapi! {
    /// Total SM count.
    pub unsafe fn NvAPI_GPU_GetTotalSMCount(hPhysicalGPU: NvPhysicalGpuHandle, pCount: *mut u32) -> NvAPI_Status;
}

nvapi! {
    /// Total SP count (shader processor / CUDA core count).
    pub unsafe fn NvAPI_GPU_GetTotalSPCount(hPhysicalGPU: NvPhysicalGpuHandle, pCount: *mut u32) -> NvAPI_Status;
}

nvapi! {
    /// Currently driven outputs bitmask (GPU-Z ctx +0x54).
    pub unsafe fn NvAPI_GPU_GetActiveOutputs(hPhysicalGPU: NvPhysicalGpuHandle, pOutputs: *mut u32) -> NvAPI_Status;
}

nvapi! {
    /// Valid GPU topologies as a bitmask (GPU-Z ctx +0x17c; pairs with
    /// `GetPerGpuTopologyStatus`).
    pub unsafe fn NvAPI_GetValidGpuTopologies(pTopologyMask: *mut u32) -> NvAPI_Status;
}

/// `NvAPI_GPU_PerfVfTablesGetInfo` V1 stamp (version 1, size 0xA0C = 2572).
pub const NV_GPU_PERF_VF_TABLES_GET_INFO_V1_STAMP: u32 = 0x0001_0A0C;
/// Output buffer size for the V1 `PerfVfTablesGetInfo` stamp.
pub const NV_GPU_PERF_VF_TABLES_GET_INFO_V1_SIZE: usize = 0x0A0C;
/// `NvAPI_GPU_PerfVfTablesGetInfo` V2 stamp (version 2, size 0x100C = 4108).
pub const NV_GPU_PERF_VF_TABLES_GET_INFO_V2_STAMP: u32 = 0x0002_100C;
/// Output buffer size for the V2 `PerfVfTablesGetInfo` stamp.
pub const NV_GPU_PERF_VF_TABLES_GET_INFO_V2_SIZE: usize = 0x100C;

// ---------------------------------------------------------------------------
// PCIe info / LTR / link-switch read-only wire layouts (Windows 621.40 audit)
// ---------------------------------------------------------------------------

/// `NvAPI_GPU_GetPCIEInfo` V1 stamp (version 1, size 0x64).
pub const NV_GPU_PCIE_INFO_V1_STAMP: u32 = 0x0001_0064;
/// `NvAPI_GPU_GetPCIEInfo` V1 buffer size.
pub const NV_GPU_PCIE_INFO_V1_SIZE: usize = 0x64;
/// `NvAPI_GPU_GetPCIEInfo` V2 stamp (version 2, size 0xA4).
pub const NV_GPU_PCIE_INFO_V2_STAMP: u32 = 0x0002_00A4;
/// `NvAPI_GPU_GetPCIEInfo` V2 buffer size.
pub const NV_GPU_PCIE_INFO_V2_SIZE: usize = 0xA4;
/// `NvAPI_GPU_GetPCIEInfo` V3 stamp (version 3, size 0xB0).
pub const NV_GPU_PCIE_INFO_V3_STAMP: u32 = 0x0003_00B0;
/// `NvAPI_GPU_GetPCIEInfo` V3 buffer size.
pub const NV_GPU_PCIE_INFO_V3_SIZE: usize = 0xB0;
/// `NvAPI_GPU_GetPCIEInfo` V4 stamp (version 4, size 0xB4).
pub const NV_GPU_PCIE_INFO_V4_STAMP: u32 = 0x0004_00B4;
/// `NvAPI_GPU_GetPCIEInfo` V4 buffer size.
pub const NV_GPU_PCIE_INFO_V4_SIZE: usize = 0xB4;

/// One V2/V3/V4 `NvAPI_GPU_GetPCIEInfo` link record (0x20 bytes).
#[repr(C)]
#[derive(Debug, Default, Copy, Clone, PartialEq, Eq)]
pub struct NV_GPU_PCIE_INFO_RECORD {
    /// +0x00: speed code (0/2500/5000/8000/16000; overrides also 32000/64000).
    pub speed_max: u32,
    /// +0x04: raw B generation nibble, override value, or 0xFFFFFFFF sentinel.
    pub gen_b: u32,
    /// +0x08: lane count max (6-bit field).
    pub width_max: u32,
    /// +0x0C: opaque 2-bit B field.
    pub flags_b: u32,
    /// +0x10: side A speed code.
    pub speed_a: u32,
    /// +0x14: side A generation.
    pub gen_a: u32,
    /// +0x18: side A lane count (6-bit field).
    pub width_a: u32,
    /// +0x1C: opaque 2-bit A field.
    pub flags_a: u32,
}

/// `NvAPI_GPU_GetPCIEInfo` V4 wire struct (0xB4 bytes).
#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct NV_GPU_PCIE_INFO_V4 {
    pub version: u32,
    pub records: [NV_GPU_PCIE_INFO_RECORD; 5],
    pub trailer_a4: u32,
    pub trailer_a8: u32,
    pub flags_ac: u32,
    pub link_state_b0: u32,
}

impl Default for NV_GPU_PCIE_INFO_V4 {
    fn default() -> Self {
        Self {
            version: NV_GPU_PCIE_INFO_V4_STAMP,
            records: [NV_GPU_PCIE_INFO_RECORD::default(); 5],
            trailer_a4: 0,
            trailer_a8: 0,
            flags_ac: 0,
            link_state_b0: 0,
        }
    }
}

/// `NvAPI_GPU_GetPCIEInfo` V3 wire struct (0xB0 bytes).
#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct NV_GPU_PCIE_INFO_V3 {
    pub version: u32,
    pub records: [NV_GPU_PCIE_INFO_RECORD; 5],
    pub trailer_a4: u32,
    pub trailer_a8: u32,
    pub flags_ac: u32,
}

impl Default for NV_GPU_PCIE_INFO_V3 {
    fn default() -> Self {
        Self {
            version: NV_GPU_PCIE_INFO_V3_STAMP,
            records: [NV_GPU_PCIE_INFO_RECORD::default(); 5],
            trailer_a4: 0,
            trailer_a8: 0,
            flags_ac: 0,
        }
    }
}

/// `NvAPI_GPU_GetPCIEInfo` V2 wire struct (0xA4 bytes).
#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct NV_GPU_PCIE_INFO_V2 {
    pub version: u32,
    pub records: [NV_GPU_PCIE_INFO_RECORD; 5],
}

impl Default for NV_GPU_PCIE_INFO_V2 {
    fn default() -> Self {
        Self {
            version: NV_GPU_PCIE_INFO_V2_STAMP,
            records: [NV_GPU_PCIE_INFO_RECORD::default(); 5],
        }
    }
}

/// Compressed V1 `NvAPI_GPU_GetPCIEInfo` record (0x18 bytes, no gen fields).
#[repr(C)]
#[derive(Debug, Default, Copy, Clone, PartialEq, Eq)]
pub struct NV_GPU_PCIE_INFO_RECORD_V1 {
    pub speed_max: u32,
    pub width_max: u32,
    pub flags_b: u32,
    pub speed_a: u32,
    pub width_a: u32,
    pub flags_a: u32,
}

/// `NvAPI_GPU_GetPCIEInfo` V1 wire struct (0x64 bytes).
#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct NV_GPU_PCIE_INFO_V1 {
    pub version: u32,
    pub records: [NV_GPU_PCIE_INFO_RECORD_V1; 4],
}

impl Default for NV_GPU_PCIE_INFO_V1 {
    fn default() -> Self {
        Self {
            version: NV_GPU_PCIE_INFO_V1_STAMP,
            records: [NV_GPU_PCIE_INFO_RECORD_V1::default(); 4],
        }
    }
}

/// `NvAPI_GPU_GetPCIELtrInfo` V1 stamp (version 1, size 0x10).
pub const NV_GPU_PCIE_LTR_INFO_V1_STAMP: u32 = 0x0001_0010;
/// `NvAPI_GPU_GetPCIELtrInfo` V1 buffer size.
pub const NV_GPU_PCIE_LTR_INFO_V1_SIZE: usize = 0x10;

/// `NvAPI_GPU_GetPCIELtrInfo` V1 wire struct (0x10 bytes).
#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct NV_GPU_PCIE_LTR_INFO_V1 {
    pub version: u32,
    pub flags: u8,
    pub _pad0: u8,
    pub value_a: u16,
    pub scale_a: u8,
    pub _pad1: u8,
    pub value_b: u16,
    pub scale_b: u8,
    pub _pad2: [u8; 3],
}

impl Default for NV_GPU_PCIE_LTR_INFO_V1 {
    fn default() -> Self {
        Self {
            version: NV_GPU_PCIE_LTR_INFO_V1_STAMP,
            flags: 0,
            _pad0: 0,
            value_a: 0,
            scale_a: 0,
            _pad1: 0,
            value_b: 0,
            scale_b: 0,
            _pad2: [0; 3],
        }
    }
}

/// `NvAPI_GPU_GetPCIELinkSwitchErrorInfo` V1 stamp (version 1, size 0x0C).
pub const NV_GPU_PCIE_LINK_SWITCH_ERROR_INFO_V1_STAMP: u32 = 0x0001_000C;
/// `NvAPI_GPU_GetPCIELinkSwitchErrorInfo` V1 buffer size.
pub const NV_GPU_PCIE_LINK_SWITCH_ERROR_INFO_V1_SIZE: usize = 0x0C;

/// `NvAPI_GPU_GetPCIELinkSwitchErrorInfo` V1 wire struct (0x0C bytes).
#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct NV_GPU_PCIE_LINK_SWITCH_ERROR_INFO_V1 {
    pub version: u32,
    pub value_a: u32,
    pub value_b: u32,
}

impl Default for NV_GPU_PCIE_LINK_SWITCH_ERROR_INFO_V1 {
    fn default() -> Self {
        Self {
            version: NV_GPU_PCIE_LINK_SWITCH_ERROR_INFO_V1_STAMP,
            value_a: 0,
            value_b: 0,
        }
    }
}

/// `NvAPI_GPU_GetVbiosOemInfo` V1 stamp (version 1, size 0xC4).
pub const NV_GPU_VBIOS_OEM_INFO_V1_STAMP: u32 = 0x0001_00C4;
/// `NvAPI_GPU_GetVbiosOemInfo` V1 buffer size.
pub const NV_GPU_VBIOS_OEM_INFO_V1_SIZE: usize = 0xC4;

/// `NvAPI_GPU_GetVbiosOemInfo` V1 wire struct (0xC4 bytes).
///
/// 621.40 handler `0x1801AA3A0` requires the exact stamp
/// [`NV_GPU_VBIOS_OEM_INFO_V1_STAMP`] and copies three 64-byte strings into
/// `slot0`, `slot2`, and `slot3` (RM block slots 0, 2, 3; slot 1 is skipped).
#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct NV_GPU_VBIOS_OEM_INFO_V1 {
    pub version: NvVersion,
    pub slot0: NvAPI_ShortString,
    pub slot2: NvAPI_ShortString,
    pub slot3: NvAPI_ShortString,
}

impl Default for NV_GPU_VBIOS_OEM_INFO_V1 {
    fn default() -> Self {
        Self {
            version: NvVersion::with_version(NV_GPU_VBIOS_OEM_INFO_V1_STAMP),
            slot0: NvAPI_ShortString::default(),
            slot2: NvAPI_ShortString::default(),
            slot3: NvAPI_ShortString::default(),
        }
    }
}

nvapi! {
    // Multi-tier (V1..V4) entry point: the pointer type stays opaque because
    // the caller-selected stamp at +0 determines the concrete layout.
    pub type GPU_GetPCIEInfoFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut c_void) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_GetPCIEInfo` (ID `0xe3795199`; family `Get`).
    ///
    /// Audit matrix: handler_va `0xb990`; accepted_stamps `0x10064|0x200A4|0x300B0|0x400B4`;
    /// rm_cmd `0x7000023 -> RM 0x20801823 + gdi32!D3DKMTEscape`.
    ///
    /// ABI (Windows 621.40 handler `0x18019EE70`): `(hGpu, pParams)` with exact
    /// stamp ladder V1 `0x10064` (0x64 B, 4 compressed records), V2 `0x200A4`
    /// (0xA4 B), V3 `0x300B0` (0xB0 B), V4 `0x400B4` (0xB4 B, 5 records +
    /// trailer + link state). Zero-init and pre-fill the intended stamp, one
    /// call per tier. The handler masks widths to 6 bits and flags to 2 bits;
    /// gen fields may carry `0xFFFFFFFF` sentinels. V3/V4 may return OK with a
    /// zero trailer when the trailing D3DKMTEscape fails.
    ///
    /// Safe read-only helper: `nvapi::PhysicalGpu::pcie_info`
    /// (`nvapi::hi::Gpu::pcie_info`). The `SetPCIELtrInfo` and Clear* siblings
    /// remain raw-only mutating surfaces.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` is a valid handle, and `pParams` points to a zeroed
    /// buffer of the accepted versioned struct. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_GetPCIEInfo;
}

nvapi! {
    pub type GPU_GetPCIELinkSwitchErrorInfoFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_PCIE_LINK_SWITCH_ERROR_INFO_V1) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_GetPCIELinkSwitchErrorInfo` (ID `0xa96bddf9`; family `Get`).
    ///
    /// Audit matrix: handler_va `0x100c0`; accepted_stamps `0x1000C`;
    /// rm_cmd `0x7000023 -> RM 0x20801823 (subcmd 0x1A then 0x19)`.
    ///
    /// ABI (Windows 621.40 handler `0x18019FA00`): `(hGpu, pParams)`, exact
    /// stamp `0x1000C` (12 B): version + two opaque u32 values. Zero-init the
    /// 12-byte struct before calling; a non-OK status can leave a partial
    /// `value_a` in the caller buffer, so discard partial output on error.
    ///
    /// Safe read-only helper: `nvapi::PhysicalGpu::pcie_link_switch_error_info`
    /// (`nvapi::hi::Gpu::pcie_link_switch_error_info`).
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` is a valid handle, and `pParams` points to a zeroed
    /// `NV_GPU_PCIE_LINK_SWITCH_ERROR_INFO_V1`. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_GetPCIELinkSwitchErrorInfo;
}

nvapi! {
    pub type GPU_GetPCIELtrInfoFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_PCIE_LTR_INFO_V1) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_GetPCIELtrInfo` (ID `0xd662113a`; family `Get`).
    ///
    /// Audit matrix: handler_va `0xe770`; accepted_stamps `0x10010`;
    /// rm_cmd `0x700018E -> RM 0x20801817 (0xC)`.
    ///
    /// ABI (Windows 621.40 handler `0x1801A0100`): `(hGpu, pParams)`, exact
    /// stamp `0x10010` (16 B). The handler writes flags bits 0..2 and leaves
    /// bits 3..7 and explicit padding untouched, so zero-init the full struct
    /// before every call. The companion `NvAPI_GPU_SetPCIELtrInfo` is raw-only
    /// and mutating.
    ///
    /// Safe read-only helper: `nvapi::PhysicalGpu::pcie_ltr_info`
    /// (`nvapi::hi::Gpu::pcie_ltr_info`).
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` is a valid handle, and `pParams` points to a zeroed
    /// `NV_GPU_PCIE_LTR_INFO_V1`. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_GetPCIELtrInfo;
}

nvapi! {
    pub type GPU_GetPerfClockControlFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pOut0: *mut u32, pOut1: *mut u32, pOut2: *mut u32) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_GetPerfClockControl` (ID `0x77d8f573`; family `Get`).
    ///
    /// Audit matrix: handler_va `0x72890`; accepted_stamps `undecoded`; rm_cmd `undecoded`.
    ///
    /// ABI (620.73.04 shim handler `0x72890`): `(hPhysicalGpu, pOut0, pOut1, pOut2)`.
    /// All three output pointers are optional (NULL is skipped); there is no version
    /// stamp gate. Live GB10 status 0 outputs `(out0=1, out1=1, out2=0)` from RM
    /// control `0x2080a020` (response 3); field semantics are not decoded.
    /// Safe read-only helper: `nvapi::PhysicalGpu::perf_clock_control`
    /// (`nvapi::hi::Gpu::perf_clock_control`).
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_GetPerfClockControl;
}

nvapi! {
    pub type GPU_GetVbiosMxmVersionFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut u32) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_GetVbiosMxmVersion` (ID `0xe1d5daba`; family `Get`).
    ///
    /// Audit matrix: handler_va `0xd010`; accepted_stamps `Win621.40: none (raw u32 out)`;
    /// rm_cmd `Win621.40: 0x70000020 -> RM 0x20800802 BIOS_GET_INFO index 6`.
    ///
    /// ABI (Windows 621.40 handler `0x1801AA0C0`): `(hGpu, pVersion*)` where
    /// the second argument is a raw `*mut u32`, NOT a versioned struct and has
    /// no stamp gate. The handler writes one LE dword (private BIOS_GET_INFO
    /// index 6) and writes nothing on error. `0` does not prove non-MXM and
    /// units/packing are unknown.
    ///
    /// Safe read-only helper: `nvapi::PhysicalGpu::vbios_mxm_version`
    /// (`nvapi::hi::Gpu::vbios_mxm_version`).
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` is a valid handle, and `pVersion` points to a valid
    /// 4-byte writable output. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_GetVbiosMxmVersion;
}

nvapi! {
    pub type GPU_GetVbiosOemInfoFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_VBIOS_OEM_INFO_V1) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_GetVbiosOemInfo` (ID `0xbca92ad5`; family `Get`).
    ///
    /// Audit matrix: handler_va `0xcea0`; accepted_stamps `0x100C4`;
    /// rm_cmd `0x70000DF -> RM 0x20800807 (0x100)`.
    ///
    /// ABI (Windows 621.40 handler `0x1801AA3A0`): `(hGpu, pParams)`, exact
    /// stamp `0x100C4` (196 B): version + three 64-byte `NvAPI_ShortString`
    /// fields at `+0x04` (slot0), `+0x44` (slot2), `+0x84` (slot3). The
    /// handler does not clear the caller struct and `strncpy_s` leaves bytes
    /// after the terminating NUL untouched, so zero-init the full
    /// `NV_GPU_VBIOS_OEM_INFO_V1` before calling. Slot names remain neutral
    /// until live comparison with the offline VBIOS parser.
    ///
    /// Safe read-only helper: `nvapi::PhysicalGpu::vbios_oem_info`
    /// (`nvapi::hi::Gpu::vbios_oem_info`).
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` is a valid handle, and `pParams` points to a zeroed
    /// `NV_GPU_VBIOS_OEM_INFO_V1`. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_GetVbiosOemInfo;
}

nvstruct! {
    /// `NvAPI_GPU_PerfVfTablesGetInfo` V1 wire struct (0x0A0C = 2572 bytes).
    ///
    /// Exact stamp [`NV_GPU_PERF_VF_TABLES_GET_INFO_V1_STAMP`] (`0x10A0C` /
    /// version 1). The handler leaves the version dword as supplied, writes
    /// the primary count at `+0x04` (capped at 64) and the secondary count
    /// at `+0x408` (capped at 64 for V1), and fills two unmodeled entry
    /// tables. `table0` (`+0x08..+0x408`) and `tail` (`+0x40C..end`) are
    /// opaque; do not invent record offsets.
    pub struct NV_GPU_PERF_VF_TABLES_GET_INFO_V1 {
        pub version: NvVersion,
        /// Primary table count written at `+0x04` (handler caps at 64).
        pub count: u32,
        /// Opaque primary table region (`+0x08..+0x408`), 1024 bytes.
        pub table0: Padding<[u8; 0x400]>,
        /// Secondary table count written at `+0x408` (<=64 for V1).
        pub secondary_count: u32,
        /// Opaque trailing region (`+0x40C..end`), 0x600 bytes.
        pub tail: Array<[u8; 0x600]>,
    }
}

impl Default for NV_GPU_PERF_VF_TABLES_GET_INFO_V1 {
    fn default() -> Self {
        Self {
            version: NvVersion::with_version(NV_GPU_PERF_VF_TABLES_GET_INFO_V1_STAMP),
            count: 0,
            table0: Padding::default(),
            secondary_count: 0,
            tail: Padding::default(),
        }
    }
}

nvstruct! {
    /// `NvAPI_GPU_PerfVfTablesGetInfo` V2 wire struct (0x100C = 4108 bytes).
    ///
    /// Exact stamp [`NV_GPU_PERF_VF_TABLES_GET_INFO_V2_STAMP`] (`0x2100C` /
    /// version 2), the preferred/default tier. Same header offsets as V1:
    /// primary count at `+0x04` (<=64) and secondary count at `+0x408`
    /// (<=128 for V2); entry tables remain opaque (`table0` is 1024 bytes,
    /// `tail` is 0xC00 bytes).
    pub struct NV_GPU_PERF_VF_TABLES_GET_INFO_V2 {
        pub version: NvVersion,
        /// Primary table count written at `+0x04` (handler caps at 64).
        pub count: u32,
        /// Opaque primary table region (`+0x08..+0x408`), 1024 bytes.
        pub table0: Padding<[u8; 0x400]>,
        /// Secondary table count written at `+0x408` (<=128 for V2).
        pub secondary_count: u32,
        /// Opaque trailing region (`+0x40C..end`), 0xC00 bytes.
        pub tail: Array<[u8; 0xC00]>,
    }
}

nvversion! { NV_GPU_PERF_VF_TABLES_GET_INFO_V1(1) = 0x0A0C }
nvversion! { @=NV_GPU_PERF_VF_TABLES_GET_INFO NV_GPU_PERF_VF_TABLES_GET_INFO_V2(2) = 0x100C }

nvapi! {
    pub type GPU_PerfVfTablesGetInfoFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_PERF_VF_TABLES_GET_INFO) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_PerfVfTablesGetInfo` (ID `0x3f475f9b`; family `PerfVf`).
    ///
    /// 621.40 handler `0x1802B3FC0` (earlier 620.73.04 shim `0x6dfa0`):
    /// `(hPhysicalGpu, pParams)`. The caller-struct stamp gate at `+0`
    /// accepts exactly V1 `0x10A0C` (0x0A0C = 2572 B) or V2 `0x2100C`
    /// (0x100C = 4108 B), otherwise returns `-9`. The output version dword
    /// stays as supplied, the handler writes the primary count at `+0x04`
    /// (<=64) and the secondary count at `+0x408` (<=64 V1 / <=128 V2);
    /// the two entry-record tables are unmodeled opaque payload.
    /// [`NV_GPU_PERF_VF_TABLES_GET_INFO`] is the V2 default alias and its
    /// `Default` writes `0x2100C`; [`NV_GPU_PERF_VF_TABLES_GET_INFO_V1::default`]
    /// writes `0x10A0C`. Live GB10: both stamps status 0 with empty output;
    /// RM candidates `0x2080a0a0`, `0x2080a0a1`.
    /// Safe structured read-only helper (raw counts + raw buffer):
    /// `nvapi::PhysicalGpu::perf_vf_tables_info`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, `pParams` points to
    /// a writable struct matching the supplied stamp/layout, and the handler
    /// accepts the stamp. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_PerfVfTablesGetInfo;
}

// Compile-time layout pins for PCIe/VBIOS/VF wire structs staged in this module.
const _: () = {
    use core::mem::{offset_of, size_of};

    assert!(size_of::<NV_GPU_PCIE_INFO_RECORD>() == 0x20);
    assert!(size_of::<NV_GPU_PCIE_INFO_V4>() == 0xB4);
    assert!(size_of::<NV_GPU_PCIE_INFO_V3>() == 0xB0);
    assert!(size_of::<NV_GPU_PCIE_INFO_V2>() == 0xA4);
    assert!(size_of::<NV_GPU_PCIE_INFO_V1>() == 0x64);
    assert!(size_of::<NV_GPU_PCIE_INFO_RECORD_V1>() == 0x18);
    assert!(offset_of!(NV_GPU_PCIE_INFO_V4, records) == 0x04);
    assert!(offset_of!(NV_GPU_PCIE_INFO_V4, trailer_a4) == 0xA4);
    assert!(offset_of!(NV_GPU_PCIE_INFO_V4, trailer_a8) == 0xA8);
    assert!(offset_of!(NV_GPU_PCIE_INFO_V4, flags_ac) == 0xAC);
    assert!(offset_of!(NV_GPU_PCIE_INFO_V4, link_state_b0) == 0xB0);
    assert!(size_of::<NV_GPU_PCIE_LTR_INFO_V1>() == 0x10);
    assert!(offset_of!(NV_GPU_PCIE_LTR_INFO_V1, flags) == 4);
    assert!(offset_of!(NV_GPU_PCIE_LTR_INFO_V1, value_a) == 6);
    assert!(offset_of!(NV_GPU_PCIE_LTR_INFO_V1, scale_a) == 8);
    assert!(offset_of!(NV_GPU_PCIE_LTR_INFO_V1, value_b) == 10);
    assert!(offset_of!(NV_GPU_PCIE_LTR_INFO_V1, scale_b) == 12);
    assert!(size_of::<NV_GPU_PCIE_LINK_SWITCH_ERROR_INFO_V1>() == 0x0C);
    assert!(offset_of!(NV_GPU_PCIE_LINK_SWITCH_ERROR_INFO_V1, value_a) == 4);
    assert!(offset_of!(NV_GPU_PCIE_LINK_SWITCH_ERROR_INFO_V1, value_b) == 8);
    assert!(size_of::<NV_GPU_VBIOS_OEM_INFO_V1>() == 0xC4);
    assert!(offset_of!(NV_GPU_VBIOS_OEM_INFO_V1, version) == 0x00);
    assert!(offset_of!(NV_GPU_VBIOS_OEM_INFO_V1, slot0) == 0x04);
    assert!(offset_of!(NV_GPU_VBIOS_OEM_INFO_V1, slot2) == 0x44);
    assert!(offset_of!(NV_GPU_VBIOS_OEM_INFO_V1, slot3) == 0x84);
    assert!(size_of::<NV_GPU_VBIOS_SECURITY_INFO>() == 0x0C);
    assert!(size_of::<NV_GPU_VBIOS_SECURITY_INFO_V2>() == 0x1010);
    assert!(offset_of!(NV_GPU_VBIOS_SECURITY_INFO_V2, version) == 0x00);
    assert!(offset_of!(NV_GPU_VBIOS_SECURITY_INFO_V2, status) == 0x04);
    assert!(offset_of!(NV_GPU_VBIOS_SECURITY_INFO_V2, mode) == 0x05);
    assert!(offset_of!(NV_GPU_VBIOS_SECURITY_INFO_V2, day) == 0x06);
    assert!(offset_of!(NV_GPU_VBIOS_SECURITY_INFO_V2, month) == 0x07);
    assert!(offset_of!(NV_GPU_VBIOS_SECURITY_INFO_V2, year) == 0x08);
    assert!(offset_of!(NV_GPU_VBIOS_SECURITY_INFO_V2, reserved0) == 0x0A);
    assert!(offset_of!(NV_GPU_VBIOS_SECURITY_INFO_V2, second_day) == 0x0C);
    assert!(offset_of!(NV_GPU_VBIOS_SECURITY_INFO_V2, second_month) == 0x0D);
    assert!(offset_of!(NV_GPU_VBIOS_SECURITY_INFO_V2, second_year) == 0x0E);
    assert!(offset_of!(NV_GPU_VBIOS_SECURITY_INFO_V2, esc_data_oem_info) == 0x10);
    assert!(size_of::<NV_GPU_VBIOS_SECURITY_INFO_V3>() == 0x1014);
    assert!(offset_of!(NV_GPU_VBIOS_SECURITY_INFO_V3, version) == 0x00);
    assert!(offset_of!(NV_GPU_VBIOS_SECURITY_INFO_V3, status) == 0x04);
    assert!(offset_of!(NV_GPU_VBIOS_SECURITY_INFO_V3, mode) == 0x05);
    assert!(offset_of!(NV_GPU_VBIOS_SECURITY_INFO_V3, day) == 0x06);
    assert!(offset_of!(NV_GPU_VBIOS_SECURITY_INFO_V3, month) == 0x07);
    assert!(offset_of!(NV_GPU_VBIOS_SECURITY_INFO_V3, year) == 0x08);
    assert!(offset_of!(NV_GPU_VBIOS_SECURITY_INFO_V3, second_day) == 0x0A);
    assert!(offset_of!(NV_GPU_VBIOS_SECURITY_INFO_V3, second_month) == 0x0B);
    assert!(offset_of!(NV_GPU_VBIOS_SECURITY_INFO_V3, second_year) == 0x0C);
    assert!(offset_of!(NV_GPU_VBIOS_SECURITY_INFO_V3, esc_data_oem_info) == 0x0E);
    assert!(offset_of!(NV_GPU_VBIOS_SECURITY_INFO_V3, subcmd11_low16) == 0x100E);
    assert!(offset_of!(NV_GPU_VBIOS_SECURITY_INFO_V3, aux_24_word) == 0x1010);
    assert!(offset_of!(NV_GPU_VBIOS_SECURITY_INFO_V3, reserved0) == 0x1012);
    assert!(size_of::<NV_GPU_VBIOS_IMAGE>() == 16);
    assert!(offset_of!(NV_GPU_VBIOS_IMAGE, version) == 0x00);
    assert!(offset_of!(NV_GPU_VBIOS_IMAGE, size) == 0x04);
    assert!(offset_of!(NV_GPU_VBIOS_IMAGE, pImage) == 0x08);
    assert!(size_of::<NV_GPU_PERF_VF_TABLES_GET_INFO_V1>() == 0x0A0C);
    assert!(offset_of!(NV_GPU_PERF_VF_TABLES_GET_INFO_V1, version) == 0x00);
    assert!(offset_of!(NV_GPU_PERF_VF_TABLES_GET_INFO_V1, count) == 0x04);
    assert!(offset_of!(NV_GPU_PERF_VF_TABLES_GET_INFO_V1, table0) == 0x08);
    assert!(offset_of!(NV_GPU_PERF_VF_TABLES_GET_INFO_V1, secondary_count) == 0x408);
    assert!(offset_of!(NV_GPU_PERF_VF_TABLES_GET_INFO_V1, tail) == 0x40C);
    assert!(size_of::<NV_GPU_PERF_VF_TABLES_GET_INFO_V2>() == 0x100C);
    assert!(offset_of!(NV_GPU_PERF_VF_TABLES_GET_INFO_V2, version) == 0x00);
    assert!(offset_of!(NV_GPU_PERF_VF_TABLES_GET_INFO_V2, count) == 0x04);
    assert!(offset_of!(NV_GPU_PERF_VF_TABLES_GET_INFO_V2, table0) == 0x08);
    assert!(offset_of!(NV_GPU_PERF_VF_TABLES_GET_INFO_V2, secondary_count) == 0x408);
    assert!(offset_of!(NV_GPU_PERF_VF_TABLES_GET_INFO_V2, tail) == 0x40C);
};

#[cfg(test)]
mod promoted_gpu_wire_tests {
    use super::*;

    #[test]
    fn promoted_gpu_wire_defaults_pin_exact_stamps() {
        assert_eq!(NV_GPU_PCIE_INFO_V4::default().version, 0x0004_00B4);
        assert_eq!(NV_GPU_PCIE_INFO_V3::default().version, 0x0003_00B0);
        assert_eq!(NV_GPU_PCIE_INFO_V2::default().version, 0x0002_00A4);
        assert_eq!(NV_GPU_PCIE_INFO_V1::default().version, 0x0001_0064);
        assert_eq!(NV_GPU_PCIE_LTR_INFO_V1::default().version, 0x0001_0010);
        assert_eq!(
            NV_GPU_PCIE_LINK_SWITCH_ERROR_INFO_V1::default().version,
            0x0001_000C
        );
        assert_eq!(
            NV_GPU_VBIOS_OEM_INFO_V1::default().version.data,
            NV_GPU_VBIOS_OEM_INFO_V1_STAMP
        );
        assert_eq!(
            NV_GPU_VBIOS_SECURITY_INFO_V2::default().version.data,
            NV_GPU_VBIOS_SECURITY_INFO_V2_STAMP
        );
        assert_eq!(
            NV_GPU_VBIOS_SECURITY_INFO_V3::default().version.data,
            NV_GPU_VBIOS_SECURITY_INFO_V3_STAMP
        );
    }

    #[test]
    fn vbios_image_stamps_and_constructors_pin_literals() {
        use crate::nvapi::{NvVersion, StructVersion};

        assert_eq!(NV_GPU_VBIOS_IMAGE_V1_STAMP, 0x10008);
        assert_eq!(NV_GPU_VBIOS_IMAGE_V1_SIZE, 0x10000);
        assert_eq!(NV_GPU_VBIOS_IMAGE_V2_STAMP, 0x20010);
        assert_eq!(NV_GPU_VBIOS_IMAGE_V2_SIZE, 0xFA000);

        let v1 = NV_GPU_VBIOS_IMAGE::v1(0x10000, 0x1234);
        assert_eq!(v1.version.data, 0x10008);
        assert_eq!(v1.size, 0x10000);
        assert_eq!(v1.pImage, 0x1234);
        let v2 = NV_GPU_VBIOS_IMAGE::v2(0xFA000, 0x5678);
        assert_eq!(v2.version.data, 0x20010);
        assert_eq!(v2.size, 0xFA000);
        assert_eq!(v2.pImage, 0x5678);
        assert_eq!(NV_GPU_VBIOS_IMAGE::default().version.data, 0x20010);

        // V1 is the anomalous literal stamp: the size|version formula
        // yields 0x10010 (rejected by the handler), so the constant and
        // constructors must not be derived from with_struct.
        assert_eq!(
            NvVersion::with_struct::<NV_GPU_VBIOS_IMAGE>(1).data,
            0x10010
        );
        assert_ne!(
            NvVersion::with_struct::<NV_GPU_VBIOS_IMAGE>(1).data,
            NV_GPU_VBIOS_IMAGE_V1_STAMP
        );
        assert_eq!(
            NvVersion::with_struct::<NV_GPU_VBIOS_IMAGE>(2).data,
            0x20010
        );
        assert_eq!(
            <NV_GPU_VBIOS_IMAGE as StructVersion<1>>::NVAPI_VERSION.data,
            NV_GPU_VBIOS_IMAGE_V1_STAMP
        );
        assert_eq!(
            <NV_GPU_VBIOS_IMAGE as StructVersion<2>>::NVAPI_VERSION.data,
            NV_GPU_VBIOS_IMAGE_V2_STAMP
        );
        assert_eq!(
            <NV_GPU_VBIOS_IMAGE as StructVersion>::NVAPI_VERSION.data,
            NV_GPU_VBIOS_IMAGE_V2_STAMP
        );
    }

    #[test]
    fn ram_type_hbm_variants_match_580_shim_mapping() {
        use super::undocumented::RamType;
        // 580 GetRamType handler 0xD670 maps RM codes:
        //   0xE -> 11 (HBM1), 0xF -> 12 (HBM2), 0xC -> 13 (SDDR4).
        assert_eq!(RamType::HBM1.repr(), 11);
        assert_eq!(RamType::HBM2.repr(), 12);
        assert_eq!(RamType::SDDR4.repr(), 13);
        // Existing encodings remain unchanged.
        assert_eq!(RamType::GDDR5X.repr(), 10);
        assert_eq!(RamType::GDDR6.repr(), 14);
        assert_eq!(RamType::GDDR6X.repr(), 15);
        assert_eq!(RamType::GDDR7.repr(), 16);
        assert_eq!(RamType::try_from(11).unwrap(), RamType::HBM1);
        assert_eq!(RamType::try_from(12).unwrap(), RamType::HBM2);
        assert_eq!(RamType::try_from(13).unwrap(), RamType::SDDR4);
    }

    #[test]
    fn perf_vf_tables_stamps_and_defaults_pin() {
        assert_eq!(NV_GPU_PERF_VF_TABLES_GET_INFO_V1_STAMP, 0x10A0C);
        assert_eq!(NV_GPU_PERF_VF_TABLES_GET_INFO_V1_SIZE, 0x0A0C);
        assert_eq!(NV_GPU_PERF_VF_TABLES_GET_INFO_V2_STAMP, 0x2100C);
        assert_eq!(NV_GPU_PERF_VF_TABLES_GET_INFO_V2_SIZE, 0x100C);
        assert_eq!(
            NV_GPU_PERF_VF_TABLES_GET_INFO_V1::default().version.data,
            0x10A0C
        );
        assert_eq!(
            NV_GPU_PERF_VF_TABLES_GET_INFO_V2::default().version.data,
            0x2100C
        );
        assert_eq!(
            NV_GPU_PERF_VF_TABLES_GET_INFO::default().version.data,
            0x2100C
        );
    }
}
