//! Typed-wrapper implementation group split from `unwrapped.rs` during
//! the raw-version audit remediation batch. Each `nvapi!` block below
//! used to live in `unwrapped.rs`; the group file is owned by one
//! implementation agent so typed structs/stamps/tests can be added
//! without concurrent edits to `unwrapped.rs`.
//!
//! Every wrapper in this module has a `version_stamp` gate at caller
//! parameter offset 0. Accepted stamps are the exact 621.40 handler
//! comparisons (`(GET_NVAPI_VERSION << 16) | GET_NVAPI_SIZE`). Where the
//! audit only proved the header stamp/size and not payload semantics, the
//! payload is kept as an opaque `Array<[u8; N]>` with the observed
//! handler byte offsets documented; do not infer field meanings from it.
//!
//! The three `_Wrapper` debug-mode entries (`0x9cd57b5f`, `0xb3935cc2`,
//! `0xa0bd930d`) are ABI-corrected single-argument calls: the 621.40
//! handlers read the versioned params pointer from `rcx` (arg1) and never
//! consume `rdx`, so their wrapper signatures take only `pParams`.

use crate::prelude_::*;

// ---------------------------------------------------------------------------
// NvAPI_GPU_GetGPUInfo (ID 0xAFD1B02C)
// ---------------------------------------------------------------------------

/// `NvAPI_GPU_GetGPUInfo` V1 stamp (version 1, size 8 bytes).
pub const NV_GPU_GET_GPU_INFO_V1_STAMP: u32 = 0x0001_0008;
/// `NvAPI_GPU_GetGPUInfo` V1 struct size in bytes.
pub const NV_GPU_GET_GPU_INFO_V1_SIZE: usize = 0x08;
/// `NvAPI_GPU_GetGPUInfo` V2 stamp (version 2, size 0x50 bytes).
pub const NV_GPU_GET_GPU_INFO_V2_STAMP: u32 = 0x0002_0050;
/// `NvAPI_GPU_GetGPUInfo` V2 struct size in bytes.
pub const NV_GPU_GET_GPU_INFO_V2_SIZE: usize = 0x50;

nvstruct! {
    /// `NvAPI_GPU_GetGPUInfo` V1 wire struct (8 bytes).
    ///
    /// Exact stamp [`NV_GPU_GET_GPU_INFO_V1_STAMP`]. Only the version
    /// header is proven; the 4-byte payload is opaque.
    pub struct NV_GPU_GET_GPU_INFO_V1 {
        pub version: NvVersion,
        pub payload: Array<[u8; 4]>,
    }
}

impl Default for NV_GPU_GET_GPU_INFO_V1 {
    fn default() -> Self {
        Self {
            version: NvVersion::with_version(NV_GPU_GET_GPU_INFO_V1_STAMP),
            payload: Padding::default(),
        }
    }
}

nvstruct! {
    /// `NvAPI_GPU_GetGPUInfo` V2 wire struct (0x50 bytes).
    ///
    /// Exact stamp [`NV_GPU_GET_GPU_INFO_V2_STAMP`]. The 621.40 handler
    /// (`0x180198FE0`) rejects any other stamp with `-9` and writes a dword
    /// at `+4`, a qword at `+8`, and dwords at `+0x10`/`+0x14` (field
    /// semantics not decoded; payload kept opaque).
    pub struct NV_GPU_GET_GPU_INFO_V2 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0x4C]>,
    }
}

nvversion! { NV_GPU_GET_GPU_INFO_V1(1) = 8 }
nvversion! { @=NV_GPU_GET_GPU_INFO NV_GPU_GET_GPU_INFO_V2(2) = 0x50 }

nvapi! {
    pub type GPU_GetGPUInfoFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_GET_GPU_INFO) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_GetGPUInfo` (ID `0xafd1b02c`; family `Get`).
    ///
    /// 621.40 handler `0x180198FE0`: `(hPhysicalGpu, pParams)`; version
    /// stamp at `+0` accepts exactly V1 `0x10008` (8 bytes) or V2 `0x20050`
    /// (0x50 bytes), otherwise returns `-9` (IncompatibleStructVersion).
    /// [`NV_GPU_GET_GPU_INFO`] is the V2 alias and its `Default` writes the
    /// preferred V2 stamp; [`NV_GPU_GET_GPU_INFO_V1::default`] writes V1.
    /// Payload semantics beyond the proven write offsets are opaque.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` is a valid handle, `pParams` points to a writable
    /// struct matching the supplied stamp/layout, and the handler accepts
    /// the stamp. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_GetGPUInfo;
}

// ---------------------------------------------------------------------------
// NvAPI_GPU_GetGPUInfoInternal (ID 0x41FDF198)
// ---------------------------------------------------------------------------

/// `NvAPI_GPU_GetGPUInfoInternal` V1 stamp (version 1, size 0x2C bytes).
pub const NV_GPU_GET_GPU_INFO_INTERNAL_V1_STAMP: u32 = 0x0001_002C;
/// `NvAPI_GPU_GetGPUInfoInternal` V1 struct size in bytes.
pub const NV_GPU_GET_GPU_INFO_INTERNAL_V1_SIZE: usize = 0x2C;

nvstruct! {
    /// `NvAPI_GPU_GetGPUInfoInternal` V1 wire struct (0x2C bytes).
    ///
    /// Exact stamp [`NV_GPU_GET_GPU_INFO_INTERNAL_V1_STAMP`]. The 621.40
    /// handler (`0x180199700`) writes status/versioned payload fields after
    /// `+4` within this 0x2C-byte layout; the field semantics are not
    /// decoded, so the 0x28-byte payload is opaque.
    pub struct NV_GPU_GET_GPU_INFO_INTERNAL_V1 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0x28]>,
    }
}

nvversion! { @=NV_GPU_GET_GPU_INFO_INTERNAL NV_GPU_GET_GPU_INFO_INTERNAL_V1(1) = 0x2C }

nvapi! {
    pub type GPU_GetGPUInfoInternalFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_GET_GPU_INFO_INTERNAL) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_GetGPUInfoInternal` (ID `0x41fdf198`; family `Get`).
    ///
    /// 621.40 handler `0x180199700`: `(hPhysicalGpu, pParams)`; version
    /// stamp at `+0` must be exactly V1 `0x1002C` (0x2C bytes), otherwise
    /// returns `-9`. [`NV_GPU_GET_GPU_INFO_INTERNAL`] aliases V1 and its
    /// `Default` writes `0x1002C`. Payload fields are opaque.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` is a valid handle, `pParams` points to a writable
    /// `NV_GPU_GET_GPU_INFO_INTERNAL_V1` stamped `0x1002C`. No safe write
    /// contract is provided.
    pub unsafe fn NvAPI_GPU_GetGPUInfoInternal;
}

// ---------------------------------------------------------------------------
// NvAPI_GPU_GetGspFeatures (ID 0x581C4391)
// ---------------------------------------------------------------------------

/// `NvAPI_GPU_GetGspFeatures` V1 stamp (version 1, size 0x48 bytes).
pub const NV_GPU_GET_GSP_FEATURES_V1_STAMP: u32 = 0x0001_0048;
/// `NvAPI_GPU_GetGspFeatures` V1 struct size in bytes.
pub const NV_GPU_GET_GSP_FEATURES_V1_SIZE: usize = 0x48;

nvstruct! {
    /// `NvAPI_GPU_GetGspFeatures` V1 wire struct (0x48 bytes).
    ///
    /// Exact stamp [`NV_GPU_GET_GSP_FEATURES_V1_STAMP`]. The 621.40 handler
    /// (`0x18019A400`) copies 0x40 bytes of feature payload into `+4`; the
    /// remaining 4 trailing bytes are reserved/opaque. Feature bit meanings
    /// are not decoded.
    pub struct NV_GPU_GET_GSP_FEATURES_V1 {
        pub version: NvVersion,
        /// Opaque 0x40-byte feature payload copied by the handler to `+4`.
        pub features: Array<[u8; 0x40]>,
        /// Trailing 4 bytes before the 0x48-byte stamp size.
        pub reserved: Padding<[u8; 4]>,
    }
}

nvversion! { @=NV_GPU_GET_GSP_FEATURES NV_GPU_GET_GSP_FEATURES_V1(1) = 0x48 }

nvapi! {
    pub type GPU_GetGspFeaturesFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_GET_GSP_FEATURES) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_GetGspFeatures` (ID `0x581c4391`; family `Get`).
    ///
    /// 621.40 handler `0x18019A400`: `(hPhysicalGpu, pParams)`; version
    /// stamp at `+0` must be exactly V1 `0x10048` (0x48 bytes), otherwise
    /// returns `-9`. The handler copies a 0x40-byte feature payload to `+4`.
    /// [`NV_GPU_GET_GSP_FEATURES`] aliases V1 and its `Default` writes
    /// `0x10048`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` is a valid handle, and `pParams` points to a writable
    /// `NV_GPU_GET_GSP_FEATURES_V1` stamped `0x10048`. No safe write
    /// contract is provided.
    pub unsafe fn NvAPI_GPU_GetGspFeatures;
}

// ---------------------------------------------------------------------------
// NvAPI_GPU_GetSKUInfo (ID 0x32464C6C)
// ---------------------------------------------------------------------------

/// `NvAPI_GPU_GetSKUInfo` V1 stamp (version 1, size 0x148 bytes).
pub const NV_GPU_SKU_INFO_V1_STAMP: u32 = 0x0001_0148;
/// `NvAPI_GPU_GetSKUInfo` V1 struct size in bytes.
pub const NV_GPU_SKU_INFO_V1_SIZE: usize = 0x148;
/// `NvAPI_GPU_GetSKUInfo` V2 stamp (version 2, size 0x188 bytes).
pub const NV_GPU_SKU_INFO_V2_STAMP: u32 = 0x0002_0188;
/// `NvAPI_GPU_GetSKUInfo` V2 struct size in bytes.
pub const NV_GPU_SKU_INFO_V2_SIZE: usize = 0x188;
/// `NvAPI_GPU_GetSKUInfo` V3 stamp (version 3, size 0x1CC bytes).
pub const NV_GPU_SKU_INFO_V3_STAMP: u32 = 0x0003_01CC;
/// `NvAPI_GPU_GetSKUInfo` V3 struct size in bytes.
pub const NV_GPU_SKU_INFO_V3_SIZE: usize = 0x1CC;

nvstruct! {
    /// `NvAPI_GPU_GetSKUInfo` V1 wire struct (0x148 bytes).
    ///
    /// Exact stamp [`NV_GPU_SKU_INFO_V1_STAMP`]. Payload fields are opaque;
    /// the tier sizes grow by appended blocks (`+0x148` for V2+, `+0x188`
    /// for V3, per the handler's conditional writes).
    pub struct NV_GPU_SKU_INFO_V1 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0x144]>,
    }
}

impl Default for NV_GPU_SKU_INFO_V1 {
    fn default() -> Self {
        Self {
            version: NvVersion::with_version(NV_GPU_SKU_INFO_V1_STAMP),
            payload: Padding::default(),
        }
    }
}

nvstruct! {
    /// `NvAPI_GPU_GetSKUInfo` V2 wire struct (0x188 bytes).
    ///
    /// Exact stamp [`NV_GPU_SKU_INFO_V2_STAMP`]. Payload fields are opaque.
    pub struct NV_GPU_SKU_INFO_V2 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0x184]>,
    }
}

impl Default for NV_GPU_SKU_INFO_V2 {
    fn default() -> Self {
        Self {
            version: NvVersion::with_version(NV_GPU_SKU_INFO_V2_STAMP),
            payload: Padding::default(),
        }
    }
}

nvstruct! {
    /// `NvAPI_GPU_GetSKUInfo` V3 wire struct (0x1CC bytes).
    ///
    /// Exact stamp [`NV_GPU_SKU_INFO_V3_STAMP`]. Preferred/default tier;
    /// payload fields are opaque.
    pub struct NV_GPU_SKU_INFO_V3 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0x1C8]>,
    }
}

nvversion! { NV_GPU_SKU_INFO_V1(1) = 0x148 }
nvversion! { NV_GPU_SKU_INFO_V2(2) = 0x188 }
nvversion! { @=NV_GPU_SKU_INFO NV_GPU_SKU_INFO_V3(3) = 0x1CC }

nvapi! {
    pub type GPU_GetSKUInfoFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_SKU_INFO) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_GetSKUInfo` (ID `0x32464c6c`; family `Get`).
    ///
    /// 621.40 handler `0x1801A3A20`: `(hPhysicalGpu, pParams)`; version
    /// stamp at `+0` accepts exactly V1 `0x10148` (0x148 B), V2 `0x20188`
    /// (0x188 B), or V3 `0x301CC` (0x1CC B), otherwise returns `-9`.
    /// The default alias [`NV_GPU_SKU_INFO`] is V3 and its `Default` writes
    /// `0x301CC`.
    /// Reference: GPUHandle::queryGPUInfo sub-call for GPU info. Payload
    /// fields beyond the header are opaque.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` is a valid handle, `pParams` points to a writable
    /// struct matching the supplied stamp/layout. No safe write contract is
    /// provided.
    pub unsafe fn NvAPI_GPU_GetSKUInfo;
}

// ---------------------------------------------------------------------------
// NvAPI_GPU_PerfChangeSeqGetControl (ID 0x139C77F6)
// ---------------------------------------------------------------------------

/// `NvAPI_GPU_PerfChangeSeqGetControl` V1 stamp (version 1, size 0x48 bytes).
pub const NV_GPU_PERF_CHANGE_SEQ_GET_CONTROL_V1_STAMP: u32 = 0x0001_0048;
/// `NvAPI_GPU_PerfChangeSeqGetControl` V1 struct size in bytes.
pub const NV_GPU_PERF_CHANGE_SEQ_GET_CONTROL_V1_SIZE: usize = 0x48;
/// `NvAPI_GPU_PerfChangeSeqGetControl` V2 stamp (version 2, size 0x121C bytes).
pub const NV_GPU_PERF_CHANGE_SEQ_GET_CONTROL_V2_STAMP: u32 = 0x0002_121C;
/// `NvAPI_GPU_PerfChangeSeqGetControl` V2 struct size in bytes.
pub const NV_GPU_PERF_CHANGE_SEQ_GET_CONTROL_V2_SIZE: usize = 0x121C;

nvstruct! {
    /// `NvAPI_GPU_PerfChangeSeqGetControl` V1 wire struct (0x48 bytes).
    ///
    /// Exact stamp [`NV_GPU_PERF_CHANGE_SEQ_GET_CONTROL_V1_STAMP`]. Payload
    /// is opaque.
    pub struct NV_GPU_PERF_CHANGE_SEQ_GET_CONTROL_V1 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0x44]>,
    }
}

impl Default for NV_GPU_PERF_CHANGE_SEQ_GET_CONTROL_V1 {
    fn default() -> Self {
        Self {
            version: NvVersion::with_version(NV_GPU_PERF_CHANGE_SEQ_GET_CONTROL_V1_STAMP),
            payload: Padding::default(),
        }
    }
}

nvstruct! {
    /// `NvAPI_GPU_PerfChangeSeqGetControl` V2 wire struct (0x121C bytes).
    ///
    /// Exact stamp [`NV_GPU_PERF_CHANGE_SEQ_GET_CONTROL_V2_STAMP`].
    /// Preferred/default tier; payload is opaque.
    pub struct NV_GPU_PERF_CHANGE_SEQ_GET_CONTROL_V2 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0x1218]>,
    }
}

nvversion! { NV_GPU_PERF_CHANGE_SEQ_GET_CONTROL_V1(1) = 0x48 }
nvversion! { @=NV_GPU_PERF_CHANGE_SEQ_GET_CONTROL NV_GPU_PERF_CHANGE_SEQ_GET_CONTROL_V2(2) = 0x121C }

nvapi! {
    pub type GPU_PerfChangeSeqGetControlFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_PERF_CHANGE_SEQ_GET_CONTROL) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_PerfChangeSeqGetControl` (ID `0x139c77f6`; family `PerfChangeSeq`).
    ///
    /// 621.40 handler `0x180289C00`: `(hPhysicalGpu, pParams)`; version
    /// stamp at `+0` accepts exactly V1 `0x10048` (0x48 B) or V2 `0x2121C`
    /// (0x121C B), otherwise returns `-9`. Tier conversion paths are at
    /// `0x18028A09A` (V1) and `0x18028A4E4` (V2). [`NV_GPU_PERF_CHANGE_SEQ_GET_CONTROL`]
    /// is the V2 alias and its `Default` writes `0x2121C`; payloads are
    /// opaque.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` is a valid handle, and `pParams` points to a writable
    /// struct matching the supplied stamp/layout. No safe write contract is
    /// provided.
    pub unsafe fn NvAPI_GPU_PerfChangeSeqGetControl;
}

// ---------------------------------------------------------------------------
// NvAPI_GPU_PerfChangeSeqGetInfo (ID 0x55590BDB)
// ---------------------------------------------------------------------------

/// `NvAPI_GPU_PerfChangeSeqGetInfo` V1 stamp (version 1, size 0xFC = 252 bytes).
pub const NV_GPU_PERF_CHANGE_SEQ_GET_INFO_V1_STAMP: u32 = 0x0001_00FC;
/// `NvAPI_GPU_PerfChangeSeqGetInfo` V1 struct size in bytes.
pub const NV_GPU_PERF_CHANGE_SEQ_GET_INFO_V1_SIZE: usize = 0xFC;

nvstruct! {
    /// `NvAPI_GPU_PerfChangeSeqGetInfo` V1 wire struct (0xFC = 252 bytes).
    ///
    /// Exact stamp [`NV_GPU_PERF_CHANGE_SEQ_GET_INFO_V1_STAMP`]. Payload is
    /// opaque.
    pub struct NV_GPU_PERF_CHANGE_SEQ_GET_INFO_V1 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0xF8]>,
    }
}

nvversion! { @=NV_GPU_PERF_CHANGE_SEQ_GET_INFO NV_GPU_PERF_CHANGE_SEQ_GET_INFO_V1(1) = 0xFC }

nvapi! {
    pub type GPU_PerfChangeSeqGetInfoFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_PERF_CHANGE_SEQ_GET_INFO) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_PerfChangeSeqGetInfo` (ID `0x55590bdb`; family `PerfChangeSeq`).
    ///
    /// 621.40 handler `0x18028ACC0`: `(hPhysicalGpu, pParams)`; version
    /// stamp at `+0` must be exactly V1 `0x100FC` (252 B), otherwise
    /// returns `-9`. Live/RE protocol: 09-gap-fill-1 §4.1 accepted
    /// `0x100fc` (v1/252 B); live GB10 status 0, RM `0x2080a0ab`.
    /// [`NV_GPU_PERF_CHANGE_SEQ_GET_INFO`] aliases V1 and its `Default`
    /// writes `0x100FC`; payload is opaque.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` is a valid handle, and `pParams` points to a writable
    /// `NV_GPU_PERF_CHANGE_SEQ_GET_INFO_V1` stamped `0x100FC`. No safe
    /// write contract is provided.
    pub unsafe fn NvAPI_GPU_PerfChangeSeqGetInfo;
}

// ---------------------------------------------------------------------------
// NvAPI_GPU_PerfChangeSeqGetStatus (ID 0x674D172F)
// ---------------------------------------------------------------------------

/// `NvAPI_GPU_PerfChangeSeqGetStatus` V1 stamp (version 1, size 0xB50 bytes).
pub const NV_GPU_PERF_CHANGE_SEQ_GET_STATUS_V1_STAMP: u32 = 0x0001_0B50;
/// `NvAPI_GPU_PerfChangeSeqGetStatus` V1 struct size in bytes.
pub const NV_GPU_PERF_CHANGE_SEQ_GET_STATUS_V1_SIZE: usize = 0x0B50;
/// `NvAPI_GPU_PerfChangeSeqGetStatus` V2 stamp (version 2, size 0xB560 bytes).
pub const NV_GPU_PERF_CHANGE_SEQ_GET_STATUS_V2_STAMP: u32 = 0x0002_B560;
/// `NvAPI_GPU_PerfChangeSeqGetStatus` V2 struct size in bytes.
pub const NV_GPU_PERF_CHANGE_SEQ_GET_STATUS_V2_SIZE: usize = 0xB560;

nvstruct! {
    /// `NvAPI_GPU_PerfChangeSeqGetStatus` V1 wire struct (0xB50 bytes).
    ///
    /// Exact stamp [`NV_GPU_PERF_CHANGE_SEQ_GET_STATUS_V1_STAMP`]. Payload
    /// is opaque.
    pub struct NV_GPU_PERF_CHANGE_SEQ_GET_STATUS_V1 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0xB4C]>,
    }
}

impl Default for NV_GPU_PERF_CHANGE_SEQ_GET_STATUS_V1 {
    fn default() -> Self {
        Self {
            version: NvVersion::with_version(NV_GPU_PERF_CHANGE_SEQ_GET_STATUS_V1_STAMP),
            payload: Padding::default(),
        }
    }
}

nvstruct! {
    /// `NvAPI_GPU_PerfChangeSeqGetStatus` V2 wire struct (0xB560 bytes).
    ///
    /// Exact stamp [`NV_GPU_PERF_CHANGE_SEQ_GET_STATUS_V2_STAMP`].
    /// Preferred/default tier; payload is opaque.
    pub struct NV_GPU_PERF_CHANGE_SEQ_GET_STATUS_V2 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0xB55C]>,
    }
}

nvversion! { NV_GPU_PERF_CHANGE_SEQ_GET_STATUS_V1(1) = 0xB50 }
nvversion! { @=NV_GPU_PERF_CHANGE_SEQ_GET_STATUS NV_GPU_PERF_CHANGE_SEQ_GET_STATUS_V2(2) = 0xB560 }

nvapi! {
    pub type GPU_PerfChangeSeqGetStatusFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_PERF_CHANGE_SEQ_GET_STATUS) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_PerfChangeSeqGetStatus` (ID `0x674d172f`; family `PerfChangeSeq`).
    ///
    /// 621.40 handler `0x18028B220`: `(hPhysicalGpu, pParams)`; version
    /// stamp at `+0` accepts exactly V1 `0x10B50` (0xB50 B) or V2
    /// `0x2B560` (0xB560 B), otherwise returns `-9`; the adapter path and
    /// repeated gates use the same pair. [`NV_GPU_PERF_CHANGE_SEQ_GET_STATUS`]
    /// is the V2 alias and its `Default` writes `0x2B560`; payloads are
    /// opaque.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` is a valid handle, and `pParams` points to a writable
    /// struct matching the supplied stamp/layout. No safe write contract is
    /// provided.
    pub unsafe fn NvAPI_GPU_PerfChangeSeqGetStatus;
}

// ---------------------------------------------------------------------------
// NvAPI_GPU_PerfChangeSeqSetControl (ID 0x375E26CC)
// ---------------------------------------------------------------------------

/// `NvAPI_GPU_PerfChangeSeqSetControl` V1 stamp (version 1, size 0x48 bytes).
pub const NV_GPU_PERF_CHANGE_SEQ_SET_CONTROL_V1_STAMP: u32 = 0x0001_0048;
/// `NvAPI_GPU_PerfChangeSeqSetControl` V1 struct size in bytes.
pub const NV_GPU_PERF_CHANGE_SEQ_SET_CONTROL_V1_SIZE: usize = 0x48;
/// `NvAPI_GPU_PerfChangeSeqSetControl` V2 stamp (version 2, size 0x121C bytes).
pub const NV_GPU_PERF_CHANGE_SEQ_SET_CONTROL_V2_STAMP: u32 = 0x0002_121C;
/// `NvAPI_GPU_PerfChangeSeqSetControl` V2 struct size in bytes.
pub const NV_GPU_PERF_CHANGE_SEQ_SET_CONTROL_V2_SIZE: usize = 0x121C;

nvstruct! {
    /// `NvAPI_GPU_PerfChangeSeqSetControl` V1 wire struct (0x48 bytes).
    ///
    /// Exact stamp [`NV_GPU_PERF_CHANGE_SEQ_SET_CONTROL_V1_STAMP`]. Payload
    /// is opaque.
    pub struct NV_GPU_PERF_CHANGE_SEQ_SET_CONTROL_V1 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0x44]>,
    }
}

impl Default for NV_GPU_PERF_CHANGE_SEQ_SET_CONTROL_V1 {
    fn default() -> Self {
        Self {
            version: NvVersion::with_version(NV_GPU_PERF_CHANGE_SEQ_SET_CONTROL_V1_STAMP),
            payload: Padding::default(),
        }
    }
}

nvstruct! {
    /// `NvAPI_GPU_PerfChangeSeqSetControl` V2 wire struct (0x121C bytes).
    ///
    /// Exact stamp [`NV_GPU_PERF_CHANGE_SEQ_SET_CONTROL_V2_STAMP`].
    /// Preferred/default tier; payload is opaque.
    pub struct NV_GPU_PERF_CHANGE_SEQ_SET_CONTROL_V2 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0x1218]>,
    }
}

nvversion! { NV_GPU_PERF_CHANGE_SEQ_SET_CONTROL_V1(1) = 0x48 }
nvversion! { @=NV_GPU_PERF_CHANGE_SEQ_SET_CONTROL NV_GPU_PERF_CHANGE_SEQ_SET_CONTROL_V2(2) = 0x121C }

nvapi! {
    pub type GPU_PerfChangeSeqSetControlFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_PERF_CHANGE_SEQ_SET_CONTROL) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_PerfChangeSeqSetControl` (ID `0x375e26cc`; family `PerfChangeSeq`).
    ///
    /// 621.40 handler `0x18028C5A0`: `(hPhysicalGpu, pParams)`; version
    /// stamp at `+0` accepts exactly V1 `0x10048` (0x48 B) or V2 `0x2121C`
    /// (0x121C B), otherwise returns `-9`. [`NV_GPU_PERF_CHANGE_SEQ_SET_CONTROL`]
    /// is the V2 alias and its `Default` writes `0x2121C`; payloads are
    /// opaque. This is a mutating wrapper.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` is a valid handle, and `pParams` points to a valid
    /// struct matching the supplied stamp/layout. No safe write contract is
    /// provided.
    pub unsafe fn NvAPI_GPU_PerfChangeSeqSetControl;
}

// ---------------------------------------------------------------------------
// NvAPI_GPU_PerfClientPerfCfControllerGetInfo (ID 0xDC530E6B)
// ---------------------------------------------------------------------------

/// `NvAPI_GPU_PerfClientPerfCfControllerGetInfo` V1 stamp (version 1, size 0x4508 bytes).
pub const NV_GPU_PERF_CLIENT_PERF_CF_CONTROLLER_GET_INFO_V1_STAMP: u32 = 0x0001_4508;
/// `NvAPI_GPU_PerfClientPerfCfControllerGetInfo` V1 struct size in bytes.
pub const NV_GPU_PERF_CLIENT_PERF_CF_CONTROLLER_GET_INFO_V1_SIZE: usize = 0x4508;

nvstruct! {
    /// `NvAPI_GPU_PerfClientPerfCfControllerGetInfo` V1 wire struct
    /// (0x4508 bytes).
    ///
    /// Exact stamp [`NV_GPU_PERF_CLIENT_PERF_CF_CONTROLLER_GET_INFO_V1_STAMP`].
    /// Payload is opaque.
    pub struct NV_GPU_PERF_CLIENT_PERF_CF_CONTROLLER_GET_INFO_V1 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0x4504]>,
    }
}

nvversion! { @=NV_GPU_PERF_CLIENT_PERF_CF_CONTROLLER_GET_INFO NV_GPU_PERF_CLIENT_PERF_CF_CONTROLLER_GET_INFO_V1(1) = 0x4508 }

nvapi! {
    pub type GPU_PerfClientPerfCfControllerGetInfoFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_PERF_CLIENT_PERF_CF_CONTROLLER_GET_INFO) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_PerfClientPerfCfControllerGetInfo` (ID `0xdc530e6b`; family `PerfClientPerfCf`).
    ///
    /// 621.40 handler `0x18028EAD0`: `(hPhysicalGpu, pParams)`; version
    /// stamp at `+0` must be exactly V1 `0x14508` (0x4508 B), otherwise
    /// returns `-9`. Live/RE protocol: 09-gap-fill-1 §4.1 accepted
    /// `0x14508`; live GB10 status 0 empty, RM `0x2080a0e5`.
    /// [`NV_GPU_PERF_CLIENT_PERF_CF_CONTROLLER_GET_INFO`] aliases V1 and its
    /// `Default` writes `0x14508`; payload is opaque.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` is a valid handle, and `pParams` points to a writable
    /// struct stamped `0x14508`. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_PerfClientPerfCfControllerGetInfo;
}

// ---------------------------------------------------------------------------
// NvAPI_GPU_PerfClientPerfCfControllerGetStatus (ID 0x97AA9BEF)
// ---------------------------------------------------------------------------

/// `NvAPI_GPU_PerfClientPerfCfControllerGetStatus` V1 stamp (version 1, size 0x510C bytes).
pub const NV_GPU_PERF_CLIENT_PERF_CF_CONTROLLER_GET_STATUS_V1_STAMP: u32 = 0x0001_510C;
/// `NvAPI_GPU_PerfClientPerfCfControllerGetStatus` V1 struct size in bytes.
pub const NV_GPU_PERF_CLIENT_PERF_CF_CONTROLLER_GET_STATUS_V1_SIZE: usize = 0x510C;

nvstruct! {
    /// `NvAPI_GPU_PerfClientPerfCfControllerGetStatus` V1 wire struct
    /// (0x510C bytes).
    ///
    /// Exact stamp [`NV_GPU_PERF_CLIENT_PERF_CF_CONTROLLER_GET_STATUS_V1_STAMP`].
    /// Payload is opaque.
    pub struct NV_GPU_PERF_CLIENT_PERF_CF_CONTROLLER_GET_STATUS_V1 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0x5108]>,
    }
}

nvversion! { @=NV_GPU_PERF_CLIENT_PERF_CF_CONTROLLER_GET_STATUS NV_GPU_PERF_CLIENT_PERF_CF_CONTROLLER_GET_STATUS_V1(1) = 0x510C }

nvapi! {
    pub type GPU_PerfClientPerfCfControllerGetStatusFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_PERF_CLIENT_PERF_CF_CONTROLLER_GET_STATUS) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_PerfClientPerfCfControllerGetStatus` (ID `0x97aa9bef`; family `PerfClientPerfCf`).
    ///
    /// 621.40 handler `0x18028F230`: `(hPhysicalGpu, pParams)`; version
    /// stamp at `+0` must be exactly V1 `0x1510C` (0x510C B), otherwise
    /// returns `-9`. [`NV_GPU_PERF_CLIENT_PERF_CF_CONTROLLER_GET_STATUS`]
    /// aliases V1 and its `Default` writes `0x1510C`; payload is opaque.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` is a valid handle, and `pParams` points to a writable
    /// struct stamped `0x1510C`. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_PerfClientPerfCfControllerGetStatus;
}

// ---------------------------------------------------------------------------
// NvAPI_GPU_PerfClientPerfCfPolicyGetInfo (ID 0x531594EB)
// ---------------------------------------------------------------------------

/// `NvAPI_GPU_PerfClientPerfCfPolicyGetInfo` V1 stamp (version 1, size 0x5148 bytes).
pub const NV_GPU_PERF_CLIENT_PERF_CF_POLICY_GET_INFO_V1_STAMP: u32 = 0x0001_5148;
/// `NvAPI_GPU_PerfClientPerfCfPolicyGetInfo` V1 struct size in bytes.
pub const NV_GPU_PERF_CLIENT_PERF_CF_POLICY_GET_INFO_V1_SIZE: usize = 0x5148;

nvstruct! {
    /// `NvAPI_GPU_PerfClientPerfCfPolicyGetInfo` V1 wire struct
    /// (0x5148 bytes).
    ///
    /// Exact stamp [`NV_GPU_PERF_CLIENT_PERF_CF_POLICY_GET_INFO_V1_STAMP`].
    /// Payload is opaque (live note mentions 8 mask dwords but their offsets
    /// and meanings are not decoded in the audit).
    pub struct NV_GPU_PERF_CLIENT_PERF_CF_POLICY_GET_INFO_V1 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0x5144]>,
    }
}

nvversion! { @=NV_GPU_PERF_CLIENT_PERF_CF_POLICY_GET_INFO NV_GPU_PERF_CLIENT_PERF_CF_POLICY_GET_INFO_V1(1) = 0x5148 }

nvapi! {
    pub type GPU_PerfClientPerfCfPolicyGetInfoFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_PERF_CLIENT_PERF_CF_POLICY_GET_INFO) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_PerfClientPerfCfPolicyGetInfo` (ID `0x531594eb`; family `PerfClientPerfCf`).
    ///
    /// 621.40 handler `0x18028F9B0`: `(hPhysicalGpu, pParams)`; version
    /// stamp at `+0` must be exactly V1 `0x15148` (0x5148 B), otherwise
    /// returns `-9`. Live/RE protocol: 09-gap-fill-1 §4.1 accepted
    /// `0x15148`; live GB10 status 0 (8 mask dwords), RM `0x2080a0e7`.
    /// [`NV_GPU_PERF_CLIENT_PERF_CF_POLICY_GET_INFO`] aliases V1 and its
    /// `Default` writes `0x15148`; payload is opaque.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` is a valid handle, and `pParams` points to a writable
    /// struct stamped `0x15148`. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_PerfClientPerfCfPolicyGetInfo;
}

// ---------------------------------------------------------------------------
// NvAPI_GPU_PerfClientPerfCfPolicyGetStatus (ID 0x1C21439A)
// ---------------------------------------------------------------------------

/// `NvAPI_GPU_PerfClientPerfCfPolicyGetStatus` V1 stamp (version 1, size 0x510C bytes).
pub const NV_GPU_PERF_CLIENT_PERF_CF_POLICY_GET_STATUS_V1_STAMP: u32 = 0x0001_510C;
/// `NvAPI_GPU_PerfClientPerfCfPolicyGetStatus` V1 struct size in bytes.
pub const NV_GPU_PERF_CLIENT_PERF_CF_POLICY_GET_STATUS_V1_SIZE: usize = 0x510C;

nvstruct! {
    /// `NvAPI_GPU_PerfClientPerfCfPolicyGetStatus` V1 wire struct
    /// (0x510C bytes).
    ///
    /// Exact stamp [`NV_GPU_PERF_CLIENT_PERF_CF_POLICY_GET_STATUS_V1_STAMP`].
    /// Payload is opaque.
    pub struct NV_GPU_PERF_CLIENT_PERF_CF_POLICY_GET_STATUS_V1 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0x5108]>,
    }
}

nvversion! { @=NV_GPU_PERF_CLIENT_PERF_CF_POLICY_GET_STATUS NV_GPU_PERF_CLIENT_PERF_CF_POLICY_GET_STATUS_V1(1) = 0x510C }

nvapi! {
    pub type GPU_PerfClientPerfCfPolicyGetStatusFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_PERF_CLIENT_PERF_CF_POLICY_GET_STATUS) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_PerfClientPerfCfPolicyGetStatus` (ID `0x1c21439a`; family `PerfClientPerfCf`).
    ///
    /// 621.40 handler `0x1802901B0`: `(hPhysicalGpu, pParams)`; version
    /// stamp at `+0` must be exactly V1 `0x1510C` (0x510C B), otherwise
    /// returns `-9`. [`NV_GPU_PERF_CLIENT_PERF_CF_POLICY_GET_STATUS`] aliases
    /// V1 and its `Default` writes `0x1510C`; payload is opaque.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` is a valid handle, and `pParams` points to a writable
    /// struct stamped `0x1510C`. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_PerfClientPerfCfPolicyGetStatus;
}

// ---------------------------------------------------------------------------
// NvAPI_GPU_PerfClientPerfCfPwrModelProfileGetInfo (ID 0xFB0B1709)
// ---------------------------------------------------------------------------

/// `NvAPI_GPU_PerfClientPerfCfPwrModelProfileGetInfo` V1 stamp
/// (version 1, size 0x7488 bytes).
pub const NV_GPU_PERF_CLIENT_PERF_CF_PWR_MODEL_PROFILE_GET_INFO_V1_STAMP: u32 = 0x0001_7488;
/// `NvAPI_GPU_PerfClientPerfCfPwrModelProfileGetInfo` V1 struct size in bytes.
pub const NV_GPU_PERF_CLIENT_PERF_CF_PWR_MODEL_PROFILE_GET_INFO_V1_SIZE: usize = 0x7488;

nvstruct! {
    /// `NvAPI_GPU_PerfClientPerfCfPwrModelProfileGetInfo` V1 wire struct
    /// (0x7488 bytes).
    ///
    /// Exact stamp
    /// [`NV_GPU_PERF_CLIENT_PERF_CF_PWR_MODEL_PROFILE_GET_INFO_V1_STAMP`].
    /// Payload is opaque.
    pub struct NV_GPU_PERF_CLIENT_PERF_CF_PWR_MODEL_PROFILE_GET_INFO_V1 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0x7484]>,
    }
}

nvversion! { @=NV_GPU_PERF_CLIENT_PERF_CF_PWR_MODEL_PROFILE_GET_INFO NV_GPU_PERF_CLIENT_PERF_CF_PWR_MODEL_PROFILE_GET_INFO_V1(1) = 0x7488 }

nvapi! {
    pub type GPU_PerfClientPerfCfPwrModelProfileGetInfoFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_PERF_CLIENT_PERF_CF_PWR_MODEL_PROFILE_GET_INFO) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_PerfClientPerfCfPwrModelProfileGetInfo` (ID `0xfb0b1709`; family `PerfClientPerfCf`).
    ///
    /// 621.40 handler `0x180290910`: `(hPhysicalGpu, pParams)`; version
    /// stamp at `+0` must be exactly V1 `0x17488` (0x7488 B), otherwise
    /// returns `-9`. Live/RE protocol: 09-gap-fill-1 §4.1 accepted
    /// `0x17488`; live GB10 status 0 empty, RM `0x2080a0d4`.
    /// [`NV_GPU_PERF_CLIENT_PERF_CF_PWR_MODEL_PROFILE_GET_INFO`] aliases V1
    /// and its `Default` writes `0x17488`; payload is opaque.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` is a valid handle, and `pParams` points to a writable
    /// struct stamped `0x17488`. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_PerfClientPerfCfPwrModelProfileGetInfo;
}

// ---------------------------------------------------------------------------
// NvAPI_GPU_PerfClientPerfCfPwrModelProfileScale (ID 0x5A513A89)
// ---------------------------------------------------------------------------

/// `NvAPI_GPU_PerfClientPerfCfPwrModelProfileScale` V1 stamp
/// (version 1, size 0x650 bytes).
pub const NV_GPU_PERF_CLIENT_PERF_CF_PWR_MODEL_PROFILE_SCALE_V1_STAMP: u32 = 0x0001_0650;
/// `NvAPI_GPU_PerfClientPerfCfPwrModelProfileScale` V1 struct size in bytes.
pub const NV_GPU_PERF_CLIENT_PERF_CF_PWR_MODEL_PROFILE_SCALE_V1_SIZE: usize = 0x0650;

nvstruct! {
    /// `NvAPI_GPU_PerfClientPerfCfPwrModelProfileScale` V1 wire struct
    /// (0x650 bytes).
    ///
    /// Exact stamp
    /// [`NV_GPU_PERF_CLIENT_PERF_CF_PWR_MODEL_PROFILE_SCALE_V1_STAMP`].
    /// Payload is opaque; the handler's `0xFE` comparison is field
    /// validation, not a version gate.
    pub struct NV_GPU_PERF_CLIENT_PERF_CF_PWR_MODEL_PROFILE_SCALE_V1 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0x64C]>,
    }
}

nvversion! { @=NV_GPU_PERF_CLIENT_PERF_CF_PWR_MODEL_PROFILE_SCALE NV_GPU_PERF_CLIENT_PERF_CF_PWR_MODEL_PROFILE_SCALE_V1(1) = 0x650 }

nvapi! {
    pub type GPU_PerfClientPerfCfPwrModelProfileScaleFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_PERF_CLIENT_PERF_CF_PWR_MODEL_PROFILE_SCALE) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_PerfClientPerfCfPwrModelProfileScale` (ID `0x5a513a89`; family `PerfClientPerfCf`).
    ///
    /// 621.40 handler `0x180291340`: `(hPhysicalGpu, pParams)`; version
    /// stamp at `+0` must be exactly V1 `0x10650` (0x650 B), otherwise
    /// returns `-9`; the later `0xFE` compare at `0x1802915D6` is payload
    /// field validation. [`NV_GPU_PERF_CLIENT_PERF_CF_PWR_MODEL_PROFILE_SCALE`]
    /// aliases V1 and its `Default` writes `0x10650`; payload is opaque.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` is a valid handle, and `pParams` points to a valid
    /// struct stamped `0x10650`. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_PerfClientPerfCfPwrModelProfileScale;
}

// ---------------------------------------------------------------------------
// NvAPI_GPU_PerfClientPerfCfPwrModelProfileScaleSetup (ID 0x71DECBA8)
// ---------------------------------------------------------------------------

/// `NvAPI_GPU_PerfClientPerfCfPwrModelProfileScaleSetup` V1 stamp
/// (version 1, size 0x1628 bytes).
pub const NV_GPU_PERF_CLIENT_PERF_CF_PWR_MODEL_PROFILE_SCALE_SETUP_V1_STAMP: u32 = 0x0001_1628;
/// `NvAPI_GPU_PerfClientPerfCfPwrModelProfileScaleSetup` V1 struct size in bytes.
pub const NV_GPU_PERF_CLIENT_PERF_CF_PWR_MODEL_PROFILE_SCALE_SETUP_V1_SIZE: usize = 0x1628;

nvstruct! {
    /// `NvAPI_GPU_PerfClientPerfCfPwrModelProfileScaleSetup` V1 wire struct
    /// (0x1628 bytes).
    ///
    /// Exact stamp
    /// [`NV_GPU_PERF_CLIENT_PERF_CF_PWR_MODEL_PROFILE_SCALE_SETUP_V1_STAMP`].
    /// Payload is opaque.
    pub struct NV_GPU_PERF_CLIENT_PERF_CF_PWR_MODEL_PROFILE_SCALE_SETUP_V1 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0x1624]>,
    }
}

nvversion! { @=NV_GPU_PERF_CLIENT_PERF_CF_PWR_MODEL_PROFILE_SCALE_SETUP NV_GPU_PERF_CLIENT_PERF_CF_PWR_MODEL_PROFILE_SCALE_SETUP_V1(1) = 0x1628 }

nvapi! {
    pub type GPU_PerfClientPerfCfPwrModelProfileScaleSetupFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_PERF_CLIENT_PERF_CF_PWR_MODEL_PROFILE_SCALE_SETUP) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_PerfClientPerfCfPwrModelProfileScaleSetup` (ID `0x71decba8`; family `PerfClientPerfCf`).
    ///
    /// 621.40 handler `0x180291BE0`: `(hPhysicalGpu, pParams)`; version
    /// stamp at `+0` must be exactly V1 `0x11628` (0x1628 B), otherwise
    /// returns `-9`. [`NV_GPU_PERF_CLIENT_PERF_CF_PWR_MODEL_PROFILE_SCALE_SETUP`]
    /// aliases V1 and its `Default` writes `0x11628`; payload is opaque.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` is a valid handle, and `pParams` points to a valid
    /// struct stamped `0x11628`. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_PerfClientPerfCfPwrModelProfileScaleSetup;
}

// ---------------------------------------------------------------------------
// NvAPI_GPU_PerfDebugModeGetControl (ID 0xF8D1A3BF)
// ---------------------------------------------------------------------------

/// `NvAPI_GPU_PerfDebugModeGetControl` V1 stamp (version 1, size 0x28 bytes).
pub const NV_GPU_PERF_DEBUG_MODE_GET_CONTROL_V1_STAMP: u32 = 0x0001_0028;
/// `NvAPI_GPU_PerfDebugModeGetControl` V1 struct size in bytes.
pub const NV_GPU_PERF_DEBUG_MODE_GET_CONTROL_V1_SIZE: usize = 0x28;

nvstruct! {
    /// `NvAPI_GPU_PerfDebugModeGetControl` V1 wire struct (0x28 bytes).
    ///
    /// Exact stamp [`NV_GPU_PERF_DEBUG_MODE_GET_CONTROL_V1_STAMP`]. Payload
    /// is opaque.
    pub struct NV_GPU_PERF_DEBUG_MODE_GET_CONTROL_V1 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0x24]>,
    }
}

nvversion! { @=NV_GPU_PERF_DEBUG_MODE_GET_CONTROL NV_GPU_PERF_DEBUG_MODE_GET_CONTROL_V1(1) = 0x28 }

nvapi! {
    pub type GPU_PerfDebugModeGetControlFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_PERF_DEBUG_MODE_GET_CONTROL) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_PerfDebugModeGetControl` (ID `0xf8d1a3bf`; family `PerfDebugMode`).
    ///
    /// 621.40 handler `0x1802922E0`: `(hPhysicalGpu, pParams)`; version
    /// stamp at `+0` must be exactly V1 `0x10028` (0x28 B), otherwise
    /// returns `-9`. [`NV_GPU_PERF_DEBUG_MODE_GET_CONTROL`] aliases V1 and
    /// its `Default` writes `0x10028`; payload is opaque.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` is a valid handle, and `pParams` points to a writable
    /// struct stamped `0x10028`. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_PerfDebugModeGetControl;
}

// ---------------------------------------------------------------------------
// NvAPI_GPU_PerfDebugModeGetControl_LEGACY (ID 0xF91F7F9B)
// ---------------------------------------------------------------------------

/// `NvAPI_GPU_PerfDebugModeGetControl_LEGACY` V1 stamp
/// (version 1, size 0x28 bytes).
pub const NV_GPU_PERF_DEBUG_MODE_GET_CONTROL_LEGACY_V1_STAMP: u32 = 0x0001_0028;
/// `NvAPI_GPU_PerfDebugModeGetControl_LEGACY` V1 struct size in bytes.
pub const NV_GPU_PERF_DEBUG_MODE_GET_CONTROL_LEGACY_V1_SIZE: usize = 0x28;

nvstruct! {
    /// `NvAPI_GPU_PerfDebugModeGetControl_LEGACY` V1 wire struct (0x28 bytes).
    ///
    /// Exact stamp
    /// [`NV_GPU_PERF_DEBUG_MODE_GET_CONTROL_LEGACY_V1_STAMP`]. Payload is
    /// opaque.
    pub struct NV_GPU_PERF_DEBUG_MODE_GET_CONTROL_LEGACY_V1 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0x24]>,
    }
}

nvversion! { @=NV_GPU_PERF_DEBUG_MODE_GET_CONTROL_LEGACY NV_GPU_PERF_DEBUG_MODE_GET_CONTROL_LEGACY_V1(1) = 0x28 }

nvapi! {
    pub type GPU_PerfDebugModeGetControl_LEGACYFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_PERF_DEBUG_MODE_GET_CONTROL_LEGACY) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_PerfDebugModeGetControl_LEGACY` (ID `0xf91f7f9b`; family `PerfDebugMode`).
    ///
    /// 621.40 handler `0x1802927F0`: `(hPhysicalGpu, pParams)`; version
    /// stamp at `+0` must be exactly V1 `0x10028` (0x28 B), otherwise
    /// returns `-9`. [`NV_GPU_PERF_DEBUG_MODE_GET_CONTROL_LEGACY`] aliases V1
    /// and its `Default` writes `0x10028`; payload is opaque.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` is a valid handle, and `pParams` points to a writable
    /// struct stamped `0x10028`. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_PerfDebugModeGetControl_LEGACY;
}

// ---------------------------------------------------------------------------
// NvAPI_GPU_PerfDebugModeGetControl_Wrapper (ID 0x9CD57B5F)
// ---------------------------------------------------------------------------

/// `NvAPI_GPU_PerfDebugModeGetControl_Wrapper` V1 stamp
/// (version 1, size 0x28 bytes).
pub const NV_GPU_PERF_DEBUG_MODE_GET_CONTROL_WRAPPER_V1_STAMP: u32 = 0x0001_0028;
/// `NvAPI_GPU_PerfDebugModeGetControl_Wrapper` V1 struct size in bytes.
pub const NV_GPU_PERF_DEBUG_MODE_GET_CONTROL_WRAPPER_V1_SIZE: usize = 0x28;

nvstruct! {
    /// `NvAPI_GPU_PerfDebugModeGetControl_Wrapper` V1 wire struct (0x28 bytes).
    ///
    /// Exact stamp
    /// [`NV_GPU_PERF_DEBUG_MODE_GET_CONTROL_WRAPPER_V1_STAMP`]. Payload is
    /// opaque.
    pub struct NV_GPU_PERF_DEBUG_MODE_GET_CONTROL_WRAPPER_V1 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0x24]>,
    }
}

nvversion! { @=NV_GPU_PERF_DEBUG_MODE_GET_CONTROL_WRAPPER NV_GPU_PERF_DEBUG_MODE_GET_CONTROL_WRAPPER_V1(1) = 0x28 }

nvapi! {
    pub type GPU_PerfDebugModeGetControl_WrapperFn = extern "C" fn(pParams: *mut NV_GPU_PERF_DEBUG_MODE_GET_CONTROL_WRAPPER) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_PerfDebugModeGetControl_Wrapper` (ID `0x9cd57b5f`; family `PerfDebugMode`).
    ///
    /// 621.40 handler `0x180292D00`: **single argument** — the versioned
    /// params pointer arrives in `rcx`/arg1 (moved to `r15` at
    /// `0x180292D32`); the handler never consumes `rdx` as a pointer and
    /// returns `-14` for a null params pointer. The previous
    /// `(hPhysicalGpu, pParams)` signature was wrong: the real pParams
    /// belongs in arg1, not arg2. Stamp at `+0` must be exactly V1
    /// `0x10028` (0x28 B), otherwise `-9`. The default alias
    /// [`NV_GPU_PERF_DEBUG_MODE_GET_CONTROL_WRAPPER`] writes `0x10028` via
    /// `Default`; payload is opaque.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized
    /// and `pParams` points to a writable struct stamped `0x10028`. No
    /// safe write contract is provided.
    pub unsafe fn NvAPI_GPU_PerfDebugModeGetControl_Wrapper;
}

// ---------------------------------------------------------------------------
// NvAPI_GPU_PerfDebugModeGetInfo (ID 0x1F7BC2B4)
// ---------------------------------------------------------------------------

/// `NvAPI_GPU_PerfDebugModeGetInfo` V1 stamp (version 1, size 0x28 bytes).
pub const NV_GPU_PERF_DEBUG_MODE_GET_INFO_V1_STAMP: u32 = 0x0001_0028;
/// `NvAPI_GPU_PerfDebugModeGetInfo` V1 struct size in bytes.
pub const NV_GPU_PERF_DEBUG_MODE_GET_INFO_V1_SIZE: usize = 0x28;

nvstruct! {
    /// `NvAPI_GPU_PerfDebugModeGetInfo` V1 wire struct (0x28 bytes).
    ///
    /// Exact stamp [`NV_GPU_PERF_DEBUG_MODE_GET_INFO_V1_STAMP`]. Live GB10
    /// observed `+4 = 0x101`; field semantics are not decoded, so the
    /// payload is opaque.
    pub struct NV_GPU_PERF_DEBUG_MODE_GET_INFO_V1 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0x24]>,
    }
}

nvversion! { @=NV_GPU_PERF_DEBUG_MODE_GET_INFO NV_GPU_PERF_DEBUG_MODE_GET_INFO_V1(1) = 0x28 }

nvapi! {
    pub type GPU_PerfDebugModeGetInfoFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_PERF_DEBUG_MODE_GET_INFO) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_PerfDebugModeGetInfo` (ID `0x1f7bc2b4`; family `PerfDebugMode`).
    ///
    /// 621.40 handler `0x1802933A0`: `(hPhysicalGpu, pParams)`; version
    /// stamp at `+0` must be exactly V1 `0x10028` (0x28 B), otherwise
    /// returns `-9`. Live/RE protocol: 09-gap-fill-1 §4.1 accepted
    /// `0x10028` (v1/40 B); live GB10 status 0 `+4=0x101`, RM
    /// `0x2080a0b9`. [`NV_GPU_PERF_DEBUG_MODE_GET_INFO`] aliases V1 and its
    /// `Default` writes `0x10028`; payload is opaque.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` is a valid handle, and `pParams` points to a writable
    /// struct stamped `0x10028`. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_PerfDebugModeGetInfo;
}

// ---------------------------------------------------------------------------
// NvAPI_GPU_PerfDebugModeGetInfo_Wrapper (ID 0xB3935CC2)
// ---------------------------------------------------------------------------

/// `NvAPI_GPU_PerfDebugModeGetInfo_Wrapper` V1 stamp
/// (version 1, size 0x28 bytes).
pub const NV_GPU_PERF_DEBUG_MODE_GET_INFO_WRAPPER_V1_STAMP: u32 = 0x0001_0028;
/// `NvAPI_GPU_PerfDebugModeGetInfo_Wrapper` V1 struct size in bytes.
pub const NV_GPU_PERF_DEBUG_MODE_GET_INFO_WRAPPER_V1_SIZE: usize = 0x28;

nvstruct! {
    /// `NvAPI_GPU_PerfDebugModeGetInfo_Wrapper` V1 wire struct (0x28 bytes).
    ///
    /// Exact stamp [`NV_GPU_PERF_DEBUG_MODE_GET_INFO_WRAPPER_V1_STAMP`].
    /// Payload is opaque.
    pub struct NV_GPU_PERF_DEBUG_MODE_GET_INFO_WRAPPER_V1 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0x24]>,
    }
}

nvversion! { @=NV_GPU_PERF_DEBUG_MODE_GET_INFO_WRAPPER NV_GPU_PERF_DEBUG_MODE_GET_INFO_WRAPPER_V1(1) = 0x28 }

nvapi! {
    pub type GPU_PerfDebugModeGetInfo_WrapperFn = extern "C" fn(pParams: *mut NV_GPU_PERF_DEBUG_MODE_GET_INFO_WRAPPER) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_PerfDebugModeGetInfo_Wrapper` (ID `0xb3935cc2`; family `PerfDebugMode`).
    ///
    /// 621.40 handler `0x1802938C0`: **single argument** — the versioned
    /// params pointer arrives in `rcx`/arg1 (moved to `rdi` at
    /// `0x1802938ED`); the handler never consumes `rdx` as a pointer and
    /// returns `-14` for a null params pointer. The previous
    /// `(hPhysicalGpu, pParams)` signature was wrong: the real pParams
    /// belongs in arg1, not arg2. Stamp at `+0` must be exactly V1
    /// `0x10028` (0x28 B), otherwise `-9`. The default alias
    /// [`NV_GPU_PERF_DEBUG_MODE_GET_INFO_WRAPPER`] writes `0x10028` via
    /// `Default`; payload is opaque.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized
    /// and `pParams` points to a writable struct stamped `0x10028`. No
    /// safe write contract is provided.
    pub unsafe fn NvAPI_GPU_PerfDebugModeGetInfo_Wrapper;
}

// ---------------------------------------------------------------------------
// NvAPI_GPU_PerfDebugModeGetStatus (ID 0x547F2BB0)
// ---------------------------------------------------------------------------

/// `NvAPI_GPU_PerfDebugModeGetStatus` V1 stamp (version 1, size 0x28 bytes).
pub const NV_GPU_PERF_DEBUG_MODE_GET_STATUS_V1_STAMP: u32 = 0x0001_0028;
/// `NvAPI_GPU_PerfDebugModeGetStatus` V1 struct size in bytes.
pub const NV_GPU_PERF_DEBUG_MODE_GET_STATUS_V1_SIZE: usize = 0x28;

nvstruct! {
    /// `NvAPI_GPU_PerfDebugModeGetStatus` V1 wire struct (0x28 bytes).
    ///
    /// Exact stamp [`NV_GPU_PERF_DEBUG_MODE_GET_STATUS_V1_STAMP`]. Payload
    /// is opaque.
    pub struct NV_GPU_PERF_DEBUG_MODE_GET_STATUS_V1 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0x24]>,
    }
}

nvversion! { @=NV_GPU_PERF_DEBUG_MODE_GET_STATUS NV_GPU_PERF_DEBUG_MODE_GET_STATUS_V1(1) = 0x28 }

nvapi! {
    pub type GPU_PerfDebugModeGetStatusFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_PERF_DEBUG_MODE_GET_STATUS) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_PerfDebugModeGetStatus` (ID `0x547f2bb0`; family `PerfDebugMode`).
    ///
    /// 621.40 handler `0x180293E00`: `(hPhysicalGpu, pParams)`; version
    /// stamp at `+0` must be exactly V1 `0x10028` (0x28 B), otherwise
    /// returns `-9`. [`NV_GPU_PERF_DEBUG_MODE_GET_STATUS`] aliases V1 and
    /// its `Default` writes `0x10028`; payload is opaque.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` is a valid handle, and `pParams` points to a writable
    /// struct stamped `0x10028`. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_PerfDebugModeGetStatus;
}

// ---------------------------------------------------------------------------
// NvAPI_GPU_PerfDebugModeGetStatus_LEGACY (ID 0xB16235C5)
// ---------------------------------------------------------------------------

/// `NvAPI_GPU_PerfDebugModeGetStatus_LEGACY` V1 stamp
/// (version 1, size 0x28 bytes).
pub const NV_GPU_PERF_DEBUG_MODE_GET_STATUS_LEGACY_V1_STAMP: u32 = 0x0001_0028;
/// `NvAPI_GPU_PerfDebugModeGetStatus_LEGACY` V1 struct size in bytes.
pub const NV_GPU_PERF_DEBUG_MODE_GET_STATUS_LEGACY_V1_SIZE: usize = 0x28;

nvstruct! {
    /// `NvAPI_GPU_PerfDebugModeGetStatus_LEGACY` V1 wire struct (0x28 bytes).
    ///
    /// Exact stamp
    /// [`NV_GPU_PERF_DEBUG_MODE_GET_STATUS_LEGACY_V1_STAMP`]. Payload is
    /// opaque.
    pub struct NV_GPU_PERF_DEBUG_MODE_GET_STATUS_LEGACY_V1 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0x24]>,
    }
}

nvversion! { @=NV_GPU_PERF_DEBUG_MODE_GET_STATUS_LEGACY NV_GPU_PERF_DEBUG_MODE_GET_STATUS_LEGACY_V1(1) = 0x28 }

nvapi! {
    pub type GPU_PerfDebugModeGetStatus_LEGACYFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_PERF_DEBUG_MODE_GET_STATUS_LEGACY) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_PerfDebugModeGetStatus_LEGACY` (ID `0xb16235c5`; family `PerfDebugMode`).
    ///
    /// 621.40 handler `0x180294310`: `(hPhysicalGpu, pParams)`; version
    /// stamp at `+0` must be exactly V1 `0x10028` (0x28 B), otherwise
    /// returns `-9`. [`NV_GPU_PERF_DEBUG_MODE_GET_STATUS_LEGACY`] aliases V1
    /// and its `Default` writes `0x10028`; payload is opaque.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` is a valid handle, and `pParams` points to a writable
    /// struct stamped `0x10028`. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_PerfDebugModeGetStatus_LEGACY;
}

// ---------------------------------------------------------------------------
// NvAPI_GPU_PerfDebugModeSetControl (ID 0xDC13F285)
// ---------------------------------------------------------------------------

/// `NvAPI_GPU_PerfDebugModeSetControl` V1 stamp (version 1, size 0x28 bytes).
pub const NV_GPU_PERF_DEBUG_MODE_SET_CONTROL_V1_STAMP: u32 = 0x0001_0028;
/// `NvAPI_GPU_PerfDebugModeSetControl` V1 struct size in bytes.
pub const NV_GPU_PERF_DEBUG_MODE_SET_CONTROL_V1_SIZE: usize = 0x28;

nvstruct! {
    /// `NvAPI_GPU_PerfDebugModeSetControl` V1 wire struct (0x28 bytes).
    ///
    /// Exact stamp [`NV_GPU_PERF_DEBUG_MODE_SET_CONTROL_V1_STAMP`]. Payload
    /// is opaque.
    pub struct NV_GPU_PERF_DEBUG_MODE_SET_CONTROL_V1 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0x24]>,
    }
}

nvversion! { @=NV_GPU_PERF_DEBUG_MODE_SET_CONTROL NV_GPU_PERF_DEBUG_MODE_SET_CONTROL_V1(1) = 0x28 }

nvapi! {
    pub type GPU_PerfDebugModeSetControlFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_PERF_DEBUG_MODE_SET_CONTROL) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_PerfDebugModeSetControl` (ID `0xdc13f285`; family `PerfDebugMode`).
    ///
    /// 621.40 handler `0x180294960`: `(hPhysicalGpu, pParams)`; version
    /// stamp at `+0` must be exactly V1 `0x10028` (0x28 B), otherwise
    /// returns `-9`. [`NV_GPU_PERF_DEBUG_MODE_SET_CONTROL`] aliases V1 and
    /// its `Default` writes `0x10028`; payload is opaque. Mutating wrapper.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` is a valid handle, and `pParams` points to a valid
    /// struct stamped `0x10028`. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_PerfDebugModeSetControl;
}

// ---------------------------------------------------------------------------
// NvAPI_GPU_PerfDebugModeSetControl_LEGACY (ID 0xDFA1B288)
// ---------------------------------------------------------------------------

/// `NvAPI_GPU_PerfDebugModeSetControl_LEGACY` V1 stamp
/// (version 1, size 0x28 bytes).
pub const NV_GPU_PERF_DEBUG_MODE_SET_CONTROL_LEGACY_V1_STAMP: u32 = 0x0001_0028;
/// `NvAPI_GPU_PerfDebugModeSetControl_LEGACY` V1 struct size in bytes.
pub const NV_GPU_PERF_DEBUG_MODE_SET_CONTROL_LEGACY_V1_SIZE: usize = 0x28;

nvstruct! {
    /// `NvAPI_GPU_PerfDebugModeSetControl_LEGACY` V1 wire struct (0x28 bytes).
    ///
    /// Exact stamp
    /// [`NV_GPU_PERF_DEBUG_MODE_SET_CONTROL_LEGACY_V1_STAMP`]. Payload is
    /// opaque; the handler validates a payload byte at `+4` (semantics not
    /// decoded).
    pub struct NV_GPU_PERF_DEBUG_MODE_SET_CONTROL_LEGACY_V1 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0x24]>,
    }
}

nvversion! { @=NV_GPU_PERF_DEBUG_MODE_SET_CONTROL_LEGACY NV_GPU_PERF_DEBUG_MODE_SET_CONTROL_LEGACY_V1(1) = 0x28 }

nvapi! {
    pub type GPU_PerfDebugModeSetControl_LEGACYFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_PERF_DEBUG_MODE_SET_CONTROL_LEGACY) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_PerfDebugModeSetControl_LEGACY` (ID `0xdfa1b288`; family `PerfDebugMode`).
    ///
    /// 621.40 handler `0x180294EC0`: `(hPhysicalGpu, pParams)`; version
    /// stamp at `+0` must be exactly V1 `0x10028` (0x28 B), otherwise
    /// returns `-9`; `cmp byte ptr [r15+4], 0` at `0x18029545A` is payload
    /// validation. [`NV_GPU_PERF_DEBUG_MODE_SET_CONTROL_LEGACY`] aliases V1
    /// and its `Default` writes `0x10028`; payload is opaque. Mutating
    /// wrapper.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` is a valid handle, and `pParams` points to a valid
    /// struct stamped `0x10028`. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_PerfDebugModeSetControl_LEGACY;
}

// ---------------------------------------------------------------------------
// NvAPI_GPU_PerfDebugModeSetControl_Wrapper (ID 0xA0BD930D)
// ---------------------------------------------------------------------------

/// `NvAPI_GPU_PerfDebugModeSetControl_Wrapper` V1 stamp
/// (version 1, size 0x28 bytes).
pub const NV_GPU_PERF_DEBUG_MODE_SET_CONTROL_WRAPPER_V1_STAMP: u32 = 0x0001_0028;
/// `NvAPI_GPU_PerfDebugModeSetControl_Wrapper` V1 struct size in bytes.
pub const NV_GPU_PERF_DEBUG_MODE_SET_CONTROL_WRAPPER_V1_SIZE: usize = 0x28;

nvstruct! {
    /// `NvAPI_GPU_PerfDebugModeSetControl_Wrapper` V1 wire struct (0x28 bytes).
    ///
    /// Exact stamp
    /// [`NV_GPU_PERF_DEBUG_MODE_SET_CONTROL_WRAPPER_V1_STAMP`]. Payload is
    /// opaque.
    pub struct NV_GPU_PERF_DEBUG_MODE_SET_CONTROL_WRAPPER_V1 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0x24]>,
    }
}

nvversion! { @=NV_GPU_PERF_DEBUG_MODE_SET_CONTROL_WRAPPER NV_GPU_PERF_DEBUG_MODE_SET_CONTROL_WRAPPER_V1(1) = 0x28 }

nvapi! {
    pub type GPU_PerfDebugModeSetControl_WrapperFn = extern "C" fn(pParams: *mut NV_GPU_PERF_DEBUG_MODE_SET_CONTROL_WRAPPER) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_PerfDebugModeSetControl_Wrapper` (ID `0xa0bd930d`; family `PerfDebugMode`).
    ///
    /// 621.40 handler `0x180295520`: **single argument** — the versioned
    /// params pointer arrives in `rcx`/arg1 (moved to `rbx` at
    /// `0x180295552`); the handler never consumes `rdx` as a pointer and
    /// returns `-14` for a null params pointer. The previous
    /// `(hPhysicalGpu, pParams)` signature was wrong: the real pParams
    /// belongs in arg1, not arg2. Stamp at `+0` must be exactly V1
    /// `0x10028` (0x28 B), otherwise `-9`. The default alias
    /// [`NV_GPU_PERF_DEBUG_MODE_SET_CONTROL_WRAPPER`] writes `0x10028` via
    /// `Default`; payload is opaque. Mutating wrapper.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized
    /// and `pParams` points to a valid struct stamped `0x10028`. No safe
    /// write contract is provided.
    pub unsafe fn NvAPI_GPU_PerfDebugModeSetControl_Wrapper;
}

// ---------------------------------------------------------------------------
// NvAPI_GPU_PerfGetOptpStatus (ID 0x614C2D7F)
// ---------------------------------------------------------------------------

/// `NvAPI_GPU_PerfGetOptpStatus` V1 stamp (version 1, size 0x5C8 bytes).
pub const NV_GPU_PERF_GET_OPTP_STATUS_V1_STAMP: u32 = 0x0001_05C8;
/// `NvAPI_GPU_PerfGetOptpStatus` V1 struct size in bytes.
pub const NV_GPU_PERF_GET_OPTP_STATUS_V1_SIZE: usize = 0x05C8;

nvstruct! {
    /// `NvAPI_GPU_PerfGetOptpStatus` V1 wire struct (0x5C8 bytes).
    ///
    /// Exact stamp [`NV_GPU_PERF_GET_OPTP_STATUS_V1_STAMP`]. Payload is
    /// opaque.
    pub struct NV_GPU_PERF_GET_OPTP_STATUS_V1 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0x5C4]>,
    }
}

nvversion! { @=NV_GPU_PERF_GET_OPTP_STATUS NV_GPU_PERF_GET_OPTP_STATUS_V1(1) = 0x5C8 }

nvapi! {
    pub type GPU_PerfGetOptpStatusFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_PERF_GET_OPTP_STATUS) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_PerfGetOptpStatus` (ID `0x614c2d7f`; family `GPU`).
    ///
    /// 621.40 handler `0x180295C00`: `(hPhysicalGpu, pParams)`; version
    /// stamp at `+0` must be exactly V1 `0x105C8` (0x5C8 B), otherwise
    /// returns `-9`. [`NV_GPU_PERF_GET_OPTP_STATUS`] aliases V1 and its
    /// `Default` writes `0x105C8`; payload is opaque.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` is a valid handle, and `pParams` points to a writable
    /// struct stamped `0x105C8`. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_PerfGetOptpStatus;
}

// ---------------------------------------------------------------------------
// NvAPI_GPU_PerfModeBoost (ID 0x7E237D59)
// ---------------------------------------------------------------------------

/// `NvAPI_GPU_PerfModeBoost` V1 stamp (version 1, size 0x0C bytes).
pub const NV_GPU_PERF_MODE_BOOST_V1_STAMP: u32 = 0x0001_000C;
/// `NvAPI_GPU_PerfModeBoost` V1 struct size in bytes.
pub const NV_GPU_PERF_MODE_BOOST_V1_SIZE: usize = 0x0C;

nvstruct! {
    /// `NvAPI_GPU_PerfModeBoost` V1 wire struct (0x0C bytes).
    ///
    /// Exact stamp [`NV_GPU_PERF_MODE_BOOST_V1_STAMP`]. The handler
    /// validates two opaque payload dwords (one at `+4` must be non-zero,
    /// one at `+8` compared against `0x1E`); field semantics are not
    /// decoded, so the 8-byte payload is opaque.
    pub struct NV_GPU_PERF_MODE_BOOST_V1 {
        pub version: NvVersion,
        pub payload: Padding<[u8; 8]>,
    }
}

nvversion! { @=NV_GPU_PERF_MODE_BOOST NV_GPU_PERF_MODE_BOOST_V1(1) = 0x0C }

nvapi! {
    pub type GPU_PerfModeBoostFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_PERF_MODE_BOOST) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_PerfModeBoost` (ID `0x7e237d59`; family `GPU`).
    ///
    /// 621.40 handler `0x180298AD0`: `(hPhysicalGpu, pParams)`; version
    /// stamp at `+0` must be exactly V1 `0x1000C` (0x0C B), otherwise
    /// returns `-9`; `cmp [rdi+4], 0` and `cmp [rdi+8], 0x1E` are payload
    /// checks. [`NV_GPU_PERF_MODE_BOOST`] aliases V1 and its `Default`
    /// writes `0x1000C`; payload is opaque. Mutating wrapper.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` is a valid handle, and `pParams` points to a valid
    /// struct stamped `0x1000C`. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_PerfModeBoost;
}

// ---------------------------------------------------------------------------
// NvAPI_GPU_PerfPerfCfControllerGetControl (ID 0x3BD390E8)
// ---------------------------------------------------------------------------

/// `NvAPI_GPU_PerfPerfCfControllerGetControl` V1 stamp
/// (version 1, size 0x14C8 bytes).
pub const NV_GPU_PERF_PERF_CF_CONTROLLER_GET_CONTROL_V1_STAMP: u32 = 0x0001_14C8;
/// `NvAPI_GPU_PerfPerfCfControllerGetControl` V1 struct size in bytes.
pub const NV_GPU_PERF_PERF_CF_CONTROLLER_GET_CONTROL_V1_SIZE: usize = 0x14C8;
/// `NvAPI_GPU_PerfPerfCfControllerGetControl` V7 stamp
/// (version 7, size 0x04C8 bytes).
pub const NV_GPU_PERF_PERF_CF_CONTROLLER_GET_CONTROL_V7_STAMP: u32 = 0x0007_04C8;
/// `NvAPI_GPU_PerfPerfCfControllerGetControl` V7 struct size in bytes.
pub const NV_GPU_PERF_PERF_CF_CONTROLLER_GET_CONTROL_V7_SIZE: usize = 0x04C8;

nvstruct! {
    /// `NvAPI_GPU_PerfPerfCfControllerGetControl` V1 wire struct
    /// (0x14C8 bytes).
    ///
    /// Exact stamp
    /// [`NV_GPU_PERF_PERF_CF_CONTROLLER_GET_CONTROL_V1_STAMP`]. Payload is
    /// opaque.
    pub struct NV_GPU_PERF_PERF_CF_CONTROLLER_GET_CONTROL_V1 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0x14C4]>,
    }
}

impl Default for NV_GPU_PERF_PERF_CF_CONTROLLER_GET_CONTROL_V1 {
    fn default() -> Self {
        Self {
            version: NvVersion::with_version(NV_GPU_PERF_PERF_CF_CONTROLLER_GET_CONTROL_V1_STAMP),
            payload: Padding::default(),
        }
    }
}

nvstruct! {
    /// `NvAPI_GPU_PerfPerfCfControllerGetControl` V7 wire struct
    /// (0x04C8 bytes).
    ///
    /// Exact stamp
    /// [`NV_GPU_PERF_PERF_CF_CONTROLLER_GET_CONTROL_V7_STAMP`].
    /// Preferred/default tier; payload is opaque.
    pub struct NV_GPU_PERF_PERF_CF_CONTROLLER_GET_CONTROL_V7 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0x4C4]>,
    }
}

nvversion! { NV_GPU_PERF_PERF_CF_CONTROLLER_GET_CONTROL_V1(1) = 0x14C8 }
nvversion! { @=NV_GPU_PERF_PERF_CF_CONTROLLER_GET_CONTROL NV_GPU_PERF_PERF_CF_CONTROLLER_GET_CONTROL_V7(7) = 0x4C8 }

nvapi! {
    pub type GPU_PerfPerfCfControllerGetControlFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_PERF_PERF_CF_CONTROLLER_GET_CONTROL) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_PerfPerfCfControllerGetControl` (ID `0x3bd390e8`; family `PerfPerfCf`).
    ///
    /// 621.40 handler `0x180298E30`: `(hPhysicalGpu, pParams)`; version
    /// stamp at `+0` accepts exactly V1 `0x114C8` (0x14C8 B) or V7
    /// `0x704C8` (0x04C8 B), otherwise returns `-9` (also accepted by the
    /// adapter helper `0x18026C800`). [`NV_GPU_PERF_PERF_CF_CONTROLLER_GET_CONTROL`]
    /// is the V7 default alias and its `Default` writes `0x704C8`; payloads
    /// are opaque.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` is a valid handle, and `pParams` points to a writable
    /// struct matching the supplied stamp/layout. No safe write contract is
    /// provided.
    pub unsafe fn NvAPI_GPU_PerfPerfCfControllerGetControl;
}

// ---------------------------------------------------------------------------
// NvAPI_GPU_PerfPerfCfControllerGetInfo (ID 0x153DE751)
// ---------------------------------------------------------------------------

/// `NvAPI_GPU_PerfPerfCfControllerGetInfo` V1 stamp
/// (version 1, size 0x154C bytes).
pub const NV_GPU_PERF_PERF_CF_CONTROLLER_GET_INFO_V1_STAMP: u32 = 0x0001_154C;
/// `NvAPI_GPU_PerfPerfCfControllerGetInfo` V1 struct size in bytes.
pub const NV_GPU_PERF_PERF_CF_CONTROLLER_GET_INFO_V1_SIZE: usize = 0x154C;
/// `NvAPI_GPU_PerfPerfCfControllerGetInfo` V7 stamp
/// (version 7, size 0x054C bytes).
pub const NV_GPU_PERF_PERF_CF_CONTROLLER_GET_INFO_V7_STAMP: u32 = 0x0007_054C;
/// `NvAPI_GPU_PerfPerfCfControllerGetInfo` V7 struct size in bytes.
pub const NV_GPU_PERF_PERF_CF_CONTROLLER_GET_INFO_V7_SIZE: usize = 0x054C;

nvstruct! {
    /// `NvAPI_GPU_PerfPerfCfControllerGetInfo` V1 wire struct (0x154C bytes).
    ///
    /// Exact stamp
    /// [`NV_GPU_PERF_PERF_CF_CONTROLLER_GET_INFO_V1_STAMP`]. Payload is
    /// opaque.
    pub struct NV_GPU_PERF_PERF_CF_CONTROLLER_GET_INFO_V1 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0x1548]>,
    }
}

impl Default for NV_GPU_PERF_PERF_CF_CONTROLLER_GET_INFO_V1 {
    fn default() -> Self {
        Self {
            version: NvVersion::with_version(NV_GPU_PERF_PERF_CF_CONTROLLER_GET_INFO_V1_STAMP),
            payload: Padding::default(),
        }
    }
}

nvstruct! {
    /// `NvAPI_GPU_PerfPerfCfControllerGetInfo` V7 wire struct (0x054C bytes).
    ///
    /// Exact stamp
    /// [`NV_GPU_PERF_PERF_CF_CONTROLLER_GET_INFO_V7_STAMP`]. Preferred/default
    /// tier; payload is opaque.
    pub struct NV_GPU_PERF_PERF_CF_CONTROLLER_GET_INFO_V7 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0x548]>,
    }
}

nvversion! { NV_GPU_PERF_PERF_CF_CONTROLLER_GET_INFO_V1(1) = 0x154C }
nvversion! { @=NV_GPU_PERF_PERF_CF_CONTROLLER_GET_INFO NV_GPU_PERF_PERF_CF_CONTROLLER_GET_INFO_V7(7) = 0x54C }

nvapi! {
    pub type GPU_PerfPerfCfControllerGetInfoFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_PERF_PERF_CF_CONTROLLER_GET_INFO) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_PerfPerfCfControllerGetInfo` (ID `0x153de751`; family `PerfPerfCf`).
    ///
    /// 621.40 handler `0x18029A0D0`: `(hPhysicalGpu, pParams)`; version
    /// stamp at `+0` accepts exactly V1 `0x1154C` (0x154C B) or V7
    /// `0x7054C` (0x054C B), otherwise returns `-9`; the adapter path
    /// checks `0x7054C`. Live/RE protocol: 09-gap-fill-1 §4.1 accepted
    /// `0x7054c` (v7/1356 B); live GB10 status 0, RM `0x2080a0c8`
    /// (27148 B). [`NV_GPU_PERF_PERF_CF_CONTROLLER_GET_INFO`] is the V7
    /// default alias and its `Default` writes `0x7054C`; payloads are
    /// opaque.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` is a valid handle, and `pParams` points to a writable
    /// struct matching the supplied stamp/layout. No safe write contract is
    /// provided.
    pub unsafe fn NvAPI_GPU_PerfPerfCfControllerGetInfo;
}

// ---------------------------------------------------------------------------
// NvAPI_GPU_PerfPerfCfControllerGetStatus (ID 0x7520CB28)
// ---------------------------------------------------------------------------

/// `NvAPI_GPU_PerfPerfCfControllerGetStatus` V1 stamp
/// (version 1, size 0xFD94 bytes).
pub const NV_GPU_PERF_PERF_CF_CONTROLLER_GET_STATUS_V1_STAMP: u32 = 0x0001_FD94;
/// `NvAPI_GPU_PerfPerfCfControllerGetStatus` V1 struct size in bytes.
pub const NV_GPU_PERF_PERF_CF_CONTROLLER_GET_STATUS_V1_SIZE: usize = 0xFD94;
/// `NvAPI_GPU_PerfPerfCfControllerGetStatus` V26 stamp
/// (version 26, size 0x0B18 bytes).
pub const NV_GPU_PERF_PERF_CF_CONTROLLER_GET_STATUS_V26_STAMP: u32 = 0x001A_0B18;
/// `NvAPI_GPU_PerfPerfCfControllerGetStatus` V26 struct size in bytes.
pub const NV_GPU_PERF_PERF_CF_CONTROLLER_GET_STATUS_V26_SIZE: usize = 0x0B18;
/// `NvAPI_GPU_PerfPerfCfControllerGetStatus` V27 stamp
/// (version 27, size 0x20D8 bytes).
pub const NV_GPU_PERF_PERF_CF_CONTROLLER_GET_STATUS_V27_STAMP: u32 = 0x001B_20D8;
/// `NvAPI_GPU_PerfPerfCfControllerGetStatus` V27 struct size in bytes.
pub const NV_GPU_PERF_PERF_CF_CONTROLLER_GET_STATUS_V27_SIZE: usize = 0x20D8;
/// `NvAPI_GPU_PerfPerfCfControllerGetStatus` V53 stamp
/// (version 53, size 0x24D0 bytes).
pub const NV_GPU_PERF_PERF_CF_CONTROLLER_GET_STATUS_V53_STAMP: u32 = 0x0035_24D0;
/// `NvAPI_GPU_PerfPerfCfControllerGetStatus` V53 struct size in bytes.
pub const NV_GPU_PERF_PERF_CF_CONTROLLER_GET_STATUS_V53_SIZE: usize = 0x24D0;

nvstruct! {
    /// `NvAPI_GPU_PerfPerfCfControllerGetStatus` V1 wire struct
    /// (0xFD94 bytes).
    ///
    /// Exact stamp
    /// [`NV_GPU_PERF_PERF_CF_CONTROLLER_GET_STATUS_V1_STAMP`]. Payload is
    /// opaque.
    pub struct NV_GPU_PERF_PERF_CF_CONTROLLER_GET_STATUS_V1 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0xFD90]>,
    }
}

impl Default for NV_GPU_PERF_PERF_CF_CONTROLLER_GET_STATUS_V1 {
    fn default() -> Self {
        Self {
            version: NvVersion::with_version(NV_GPU_PERF_PERF_CF_CONTROLLER_GET_STATUS_V1_STAMP),
            payload: Padding::default(),
        }
    }
}

nvstruct! {
    /// `NvAPI_GPU_PerfPerfCfControllerGetStatus` V26 wire struct
    /// (0x0B18 bytes).
    ///
    /// Exact stamp
    /// [`NV_GPU_PERF_PERF_CF_CONTROLLER_GET_STATUS_V26_STAMP`]. Payload is
    /// opaque.
    pub struct NV_GPU_PERF_PERF_CF_CONTROLLER_GET_STATUS_V26 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0x0B14]>,
    }
}

impl Default for NV_GPU_PERF_PERF_CF_CONTROLLER_GET_STATUS_V26 {
    fn default() -> Self {
        Self {
            version: NvVersion::with_version(NV_GPU_PERF_PERF_CF_CONTROLLER_GET_STATUS_V26_STAMP),
            payload: Padding::default(),
        }
    }
}

nvstruct! {
    /// `NvAPI_GPU_PerfPerfCfControllerGetStatus` V27 wire struct
    /// (0x20D8 bytes).
    ///
    /// Exact stamp
    /// [`NV_GPU_PERF_PERF_CF_CONTROLLER_GET_STATUS_V27_STAMP`]. Payload is
    /// opaque.
    pub struct NV_GPU_PERF_PERF_CF_CONTROLLER_GET_STATUS_V27 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0x20D4]>,
    }
}

impl Default for NV_GPU_PERF_PERF_CF_CONTROLLER_GET_STATUS_V27 {
    fn default() -> Self {
        Self {
            version: NvVersion::with_version(NV_GPU_PERF_PERF_CF_CONTROLLER_GET_STATUS_V27_STAMP),
            payload: Padding::default(),
        }
    }
}

nvstruct! {
    /// `NvAPI_GPU_PerfPerfCfControllerGetStatus` V53 wire struct
    /// (0x24D0 bytes).
    ///
    /// Exact stamp
    /// [`NV_GPU_PERF_PERF_CF_CONTROLLER_GET_STATUS_V53_STAMP`].
    /// Preferred/default tier (adapter gate checks this stamp); payload is
    /// opaque.
    pub struct NV_GPU_PERF_PERF_CF_CONTROLLER_GET_STATUS_V53 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0x24CC]>,
    }
}

nvversion! { NV_GPU_PERF_PERF_CF_CONTROLLER_GET_STATUS_V1(1) = 0xFD94 }
nvversion! { NV_GPU_PERF_PERF_CF_CONTROLLER_GET_STATUS_V26(26) = 0xB18 }
nvversion! { NV_GPU_PERF_PERF_CF_CONTROLLER_GET_STATUS_V27(27) = 0x20D8 }
nvversion! { @=NV_GPU_PERF_PERF_CF_CONTROLLER_GET_STATUS NV_GPU_PERF_PERF_CF_CONTROLLER_GET_STATUS_V53(53) = 0x24D0 }

nvapi! {
    pub type GPU_PerfPerfCfControllerGetStatusFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_PERF_PERF_CF_CONTROLLER_GET_STATUS) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_PerfPerfCfControllerGetStatus` (ID `0x7520cb28`; family `PerfPerfCf`).
    ///
    /// 621.40 handler `0x18029B620`: `(hPhysicalGpu, pParams)`; version
    /// stamp at `+0` accepts exactly four tiers (otherwise returns `-9`):
    /// V1 `0x1FD94` (0xFD94 B), V26 `0x1A0B18` (0x0B18 B), V27 `0x1B20D8`
    /// (0x20D8 B), and V53 `0x3524D0` (0x24D0 B). The adapter gate and
    /// repeated checks use the same four-tier set.
    /// [`NV_GPU_PERF_PERF_CF_CONTROLLER_GET_STATUS`] is the V53 default
    /// alias and its `Default` writes `0x3524D0`; payloads are opaque.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` is a valid handle, and `pParams` points to a writable
    /// struct matching the supplied stamp/layout. No safe write contract is
    /// provided.
    pub unsafe fn NvAPI_GPU_PerfPerfCfControllerGetStatus;
}

// ---------------------------------------------------------------------------
// NvAPI_GPU_PerfPerfCfControllerSetControl (ID 0x1F11C1D2)
// ---------------------------------------------------------------------------

/// `NvAPI_GPU_PerfPerfCfControllerSetControl` V1 stamp
/// (version 1, size 0x14C8 bytes).
pub const NV_GPU_PERF_PERF_CF_CONTROLLER_SET_CONTROL_V1_STAMP: u32 = 0x0001_14C8;
/// `NvAPI_GPU_PerfPerfCfControllerSetControl` V1 struct size in bytes.
pub const NV_GPU_PERF_PERF_CF_CONTROLLER_SET_CONTROL_V1_SIZE: usize = 0x14C8;
/// `NvAPI_GPU_PerfPerfCfControllerSetControl` V7 stamp
/// (version 7, size 0x04C8 bytes).
pub const NV_GPU_PERF_PERF_CF_CONTROLLER_SET_CONTROL_V7_STAMP: u32 = 0x0007_04C8;
/// `NvAPI_GPU_PerfPerfCfControllerSetControl` V7 struct size in bytes.
pub const NV_GPU_PERF_PERF_CF_CONTROLLER_SET_CONTROL_V7_SIZE: usize = 0x04C8;

nvstruct! {
    /// `NvAPI_GPU_PerfPerfCfControllerSetControl` V1 wire struct
    /// (0x14C8 bytes).
    ///
    /// Exact stamp
    /// [`NV_GPU_PERF_PERF_CF_CONTROLLER_SET_CONTROL_V1_STAMP`]. Payload is
    /// opaque.
    pub struct NV_GPU_PERF_PERF_CF_CONTROLLER_SET_CONTROL_V1 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0x14C4]>,
    }
}

impl Default for NV_GPU_PERF_PERF_CF_CONTROLLER_SET_CONTROL_V1 {
    fn default() -> Self {
        Self {
            version: NvVersion::with_version(NV_GPU_PERF_PERF_CF_CONTROLLER_SET_CONTROL_V1_STAMP),
            payload: Padding::default(),
        }
    }
}

nvstruct! {
    /// `NvAPI_GPU_PerfPerfCfControllerSetControl` V7 wire struct
    /// (0x04C8 bytes).
    ///
    /// Exact stamp
    /// [`NV_GPU_PERF_PERF_CF_CONTROLLER_SET_CONTROL_V7_STAMP`].
    /// Preferred/default tier; payload is opaque.
    pub struct NV_GPU_PERF_PERF_CF_CONTROLLER_SET_CONTROL_V7 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0x4C4]>,
    }
}

nvversion! { NV_GPU_PERF_PERF_CF_CONTROLLER_SET_CONTROL_V1(1) = 0x14C8 }
nvversion! { @=NV_GPU_PERF_PERF_CF_CONTROLLER_SET_CONTROL NV_GPU_PERF_PERF_CF_CONTROLLER_SET_CONTROL_V7(7) = 0x4C8 }

nvapi! {
    pub type GPU_PerfPerfCfControllerSetControlFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_PERF_PERF_CF_CONTROLLER_SET_CONTROL) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_PerfPerfCfControllerSetControl` (ID `0x1f11c1d2`; family `PerfPerfCf`).
    ///
    /// 621.40 handler `0x18029C660`: `(hPhysicalGpu, pParams)`; version
    /// stamp at `+0` accepts exactly V1 `0x114C8` (0x14C8 B) or V7
    /// `0x704C8` (0x04C8 B), otherwise returns `-9` (also accepted by the
    /// adapter helper `0x18026C800`). [`NV_GPU_PERF_PERF_CF_CONTROLLER_SET_CONTROL`]
    /// is the V7 default alias and its `Default` writes `0x704C8`; payloads
    /// are opaque. Mutating wrapper.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` is a valid handle, and `pParams` points to a valid
    /// struct matching the supplied stamp/layout. No safe write contract is
    /// provided.
    pub unsafe fn NvAPI_GPU_PerfPerfCfControllerSetControl;
}

// ---------------------------------------------------------------------------
// NvAPI_GPU_PerfPerfCfPmSensorGetInfo (ID 0x4FB05D81)
// ---------------------------------------------------------------------------

/// `NvAPI_GPU_PerfPerfCfPmSensorGetInfo` V1 stamp
/// (version 1, size 0x1CC8 bytes).
pub const NV_GPU_PERF_PERF_CF_PM_SENSOR_GET_INFO_V1_STAMP: u32 = 0x0001_1CC8;
/// `NvAPI_GPU_PerfPerfCfPmSensorGetInfo` V1 struct size in bytes.
pub const NV_GPU_PERF_PERF_CF_PM_SENSOR_GET_INFO_V1_SIZE: usize = 0x1CC8;
/// `NvAPI_GPU_PerfPerfCfPmSensorGetInfo` V2 stamp
/// (version 2, size 0x40C8 bytes).
pub const NV_GPU_PERF_PERF_CF_PM_SENSOR_GET_INFO_V2_STAMP: u32 = 0x0002_40C8;
/// `NvAPI_GPU_PerfPerfCfPmSensorGetInfo` V2 struct size in bytes.
pub const NV_GPU_PERF_PERF_CF_PM_SENSOR_GET_INFO_V2_SIZE: usize = 0x40C8;

nvstruct! {
    /// `NvAPI_GPU_PerfPerfCfPmSensorGetInfo` V1 wire struct
    /// (0x1CC8 bytes).
    ///
    /// Exact stamp [`NV_GPU_PERF_PERF_CF_PM_SENSOR_GET_INFO_V1_STAMP`].
    /// Payload is opaque.
    pub struct NV_GPU_PERF_PERF_CF_PM_SENSOR_GET_INFO_V1 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0x1CC4]>,
    }
}

impl Default for NV_GPU_PERF_PERF_CF_PM_SENSOR_GET_INFO_V1 {
    fn default() -> Self {
        Self {
            version: NvVersion::with_version(NV_GPU_PERF_PERF_CF_PM_SENSOR_GET_INFO_V1_STAMP),
            payload: Padding::default(),
        }
    }
}

nvstruct! {
    /// `NvAPI_GPU_PerfPerfCfPmSensorGetInfo` V2 wire struct
    /// (0x40C8 bytes).
    ///
    /// Exact stamp [`NV_GPU_PERF_PERF_CF_PM_SENSOR_GET_INFO_V2_STAMP`].
    /// Preferred/default tier; payload is opaque.
    pub struct NV_GPU_PERF_PERF_CF_PM_SENSOR_GET_INFO_V2 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0x40C4]>,
    }
}

nvversion! { NV_GPU_PERF_PERF_CF_PM_SENSOR_GET_INFO_V1(1) = 0x1CC8 }
nvversion! { @=NV_GPU_PERF_PERF_CF_PM_SENSOR_GET_INFO NV_GPU_PERF_PERF_CF_PM_SENSOR_GET_INFO_V2(2) = 0x40C8 }

nvapi! {
    pub type GPU_PerfPerfCfPmSensorGetInfoFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_PERF_PERF_CF_PM_SENSOR_GET_INFO) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_PerfPerfCfPmSensorGetInfo` (ID `0x4fb05d81`; family `PerfPerfCf`).
    ///
    /// 621.40 handler `0x18029EE90`: `(hPhysicalGpu, pParams)`; version
    /// stamp at `+0` accepts exactly V1 `0x11CC8` (0x1CC8 B) or V2
    /// `0x240C8` (0x40C8 B), otherwise returns `-9`; the adapter path
    /// checks `0x240C8`. Live/RE protocol: 09-gap-fill-1 §4.1 accepted
    /// `0x11cc8`, `0x240c8`; live GB10 `0x240c8` status 0 empty, RM
    /// `0x2080a0e0`. [`NV_GPU_PERF_PERF_CF_PM_SENSOR_GET_INFO`] is the V2
    /// default alias and its `Default` writes `0x240C8`; payloads are
    /// opaque.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` is a valid handle, and `pParams` points to a writable
    /// struct matching the supplied stamp/layout. No safe write contract is
    /// provided.
    pub unsafe fn NvAPI_GPU_PerfPerfCfPmSensorGetInfo;
}

// ---------------------------------------------------------------------------
// Static layout/stamp/wrapper-signature tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod perf_a_layout_tests {
    use super::*;
    use core::mem::{offset_of, size_of};

    fn assert_single_arg_getcontrol(
        f: GPU_PerfDebugModeGetControl_WrapperFn,
    ) -> extern "C" fn(*mut NV_GPU_PERF_DEBUG_MODE_GET_CONTROL_WRAPPER) -> NvAPI_Status {
        f
    }

    fn assert_single_arg_getinfo(
        f: GPU_PerfDebugModeGetInfo_WrapperFn,
    ) -> extern "C" fn(*mut NV_GPU_PERF_DEBUG_MODE_GET_INFO_WRAPPER) -> NvAPI_Status {
        f
    }

    fn assert_single_arg_setcontrol(
        f: GPU_PerfDebugModeSetControl_WrapperFn,
    ) -> extern "C" fn(*mut NV_GPU_PERF_DEBUG_MODE_SET_CONTROL_WRAPPER) -> NvAPI_Status {
        f
    }

    #[test]
    fn stamp_constants_pin_audit_values() {
        assert_eq!(NV_GPU_GET_GPU_INFO_V1_STAMP, 0x10008);
        assert_eq!(NV_GPU_GET_GPU_INFO_V2_STAMP, 0x20050);
        assert_eq!(NV_GPU_GET_GPU_INFO_INTERNAL_V1_STAMP, 0x1002C);
        assert_eq!(NV_GPU_GET_GSP_FEATURES_V1_STAMP, 0x10048);
        assert_eq!(NV_GPU_SKU_INFO_V1_STAMP, 0x10148);
        assert_eq!(NV_GPU_SKU_INFO_V2_STAMP, 0x20188);
        assert_eq!(NV_GPU_SKU_INFO_V3_STAMP, 0x301CC);
        assert_eq!(NV_GPU_PERF_CHANGE_SEQ_GET_CONTROL_V1_STAMP, 0x10048);
        assert_eq!(NV_GPU_PERF_CHANGE_SEQ_GET_CONTROL_V2_STAMP, 0x2121C);
        assert_eq!(NV_GPU_PERF_CHANGE_SEQ_GET_INFO_V1_STAMP, 0x100FC);
        assert_eq!(NV_GPU_PERF_CHANGE_SEQ_GET_STATUS_V1_STAMP, 0x10B50);
        assert_eq!(NV_GPU_PERF_CHANGE_SEQ_GET_STATUS_V2_STAMP, 0x2B560);
        assert_eq!(NV_GPU_PERF_CHANGE_SEQ_SET_CONTROL_V1_STAMP, 0x10048);
        assert_eq!(NV_GPU_PERF_CHANGE_SEQ_SET_CONTROL_V2_STAMP, 0x2121C);
        assert_eq!(
            NV_GPU_PERF_CLIENT_PERF_CF_CONTROLLER_GET_INFO_V1_STAMP,
            0x14508
        );
        assert_eq!(
            NV_GPU_PERF_CLIENT_PERF_CF_CONTROLLER_GET_STATUS_V1_STAMP,
            0x1510C
        );
        assert_eq!(NV_GPU_PERF_CLIENT_PERF_CF_POLICY_GET_INFO_V1_STAMP, 0x15148);
        assert_eq!(
            NV_GPU_PERF_CLIENT_PERF_CF_POLICY_GET_STATUS_V1_STAMP,
            0x1510C
        );
        assert_eq!(
            NV_GPU_PERF_CLIENT_PERF_CF_PWR_MODEL_PROFILE_GET_INFO_V1_STAMP,
            0x17488
        );
        assert_eq!(
            NV_GPU_PERF_CLIENT_PERF_CF_PWR_MODEL_PROFILE_SCALE_V1_STAMP,
            0x10650
        );
        assert_eq!(
            NV_GPU_PERF_CLIENT_PERF_CF_PWR_MODEL_PROFILE_SCALE_SETUP_V1_STAMP,
            0x11628
        );
        assert_eq!(NV_GPU_PERF_DEBUG_MODE_GET_CONTROL_V1_STAMP, 0x10028);
        assert_eq!(NV_GPU_PERF_DEBUG_MODE_GET_CONTROL_LEGACY_V1_STAMP, 0x10028);
        assert_eq!(NV_GPU_PERF_DEBUG_MODE_GET_CONTROL_WRAPPER_V1_STAMP, 0x10028);
        assert_eq!(NV_GPU_PERF_DEBUG_MODE_GET_INFO_V1_STAMP, 0x10028);
        assert_eq!(NV_GPU_PERF_DEBUG_MODE_GET_INFO_WRAPPER_V1_STAMP, 0x10028);
        assert_eq!(NV_GPU_PERF_DEBUG_MODE_GET_STATUS_V1_STAMP, 0x10028);
        assert_eq!(NV_GPU_PERF_DEBUG_MODE_GET_STATUS_LEGACY_V1_STAMP, 0x10028);
        assert_eq!(NV_GPU_PERF_DEBUG_MODE_SET_CONTROL_V1_STAMP, 0x10028);
        assert_eq!(NV_GPU_PERF_DEBUG_MODE_SET_CONTROL_LEGACY_V1_STAMP, 0x10028);
        assert_eq!(NV_GPU_PERF_DEBUG_MODE_SET_CONTROL_WRAPPER_V1_STAMP, 0x10028);
        assert_eq!(NV_GPU_PERF_GET_OPTP_STATUS_V1_STAMP, 0x105C8);
        assert_eq!(NV_GPU_PERF_MODE_BOOST_V1_STAMP, 0x1000C);
        assert_eq!(NV_GPU_PERF_PERF_CF_CONTROLLER_GET_CONTROL_V1_STAMP, 0x114C8);
        assert_eq!(NV_GPU_PERF_PERF_CF_CONTROLLER_GET_CONTROL_V7_STAMP, 0x704C8);
        assert_eq!(NV_GPU_PERF_PERF_CF_CONTROLLER_GET_INFO_V1_STAMP, 0x1154C);
        assert_eq!(NV_GPU_PERF_PERF_CF_CONTROLLER_GET_INFO_V7_STAMP, 0x7054C);
        assert_eq!(NV_GPU_PERF_PERF_CF_CONTROLLER_GET_STATUS_V1_STAMP, 0x1FD94);
        assert_eq!(
            NV_GPU_PERF_PERF_CF_CONTROLLER_GET_STATUS_V26_STAMP,
            0x1A0B18
        );
        assert_eq!(
            NV_GPU_PERF_PERF_CF_CONTROLLER_GET_STATUS_V27_STAMP,
            0x1B20D8
        );
        assert_eq!(
            NV_GPU_PERF_PERF_CF_CONTROLLER_GET_STATUS_V53_STAMP,
            0x3524D0
        );
        assert_eq!(NV_GPU_PERF_PERF_CF_CONTROLLER_SET_CONTROL_V1_STAMP, 0x114C8);
        assert_eq!(NV_GPU_PERF_PERF_CF_CONTROLLER_SET_CONTROL_V7_STAMP, 0x704C8);
        assert_eq!(NV_GPU_PERF_PERF_CF_PM_SENSOR_GET_INFO_V1_STAMP, 0x11CC8);
        assert_eq!(NV_GPU_PERF_PERF_CF_PM_SENSOR_GET_INFO_V2_STAMP, 0x240C8);
    }

    #[test]
    fn single_tier_sizes_offsets_and_defaults() {
        macro_rules! check_v1 {
            ($ty:ty, $size:expr, $stamp:expr) => {
                assert_eq!(size_of::<$ty>(), $size);
                assert_eq!(offset_of!($ty, version), 0);
                assert_eq!(offset_of!($ty, payload), 4);
                assert_eq!(<$ty as Default>::default().version.data, $stamp);
            };
        }

        check_v1!(NV_GPU_GET_GPU_INFO_INTERNAL_V1, 0x2C, 0x1002C);
        check_v1!(NV_GPU_PERF_CHANGE_SEQ_GET_INFO_V1, 0xFC, 0x100FC);
        check_v1!(
            NV_GPU_PERF_CLIENT_PERF_CF_CONTROLLER_GET_INFO_V1,
            0x4508,
            0x14508
        );
        check_v1!(
            NV_GPU_PERF_CLIENT_PERF_CF_CONTROLLER_GET_STATUS_V1,
            0x510C,
            0x1510C
        );
        check_v1!(
            NV_GPU_PERF_CLIENT_PERF_CF_POLICY_GET_INFO_V1,
            0x5148,
            0x15148
        );
        check_v1!(
            NV_GPU_PERF_CLIENT_PERF_CF_POLICY_GET_STATUS_V1,
            0x510C,
            0x1510C
        );
        check_v1!(
            NV_GPU_PERF_CLIENT_PERF_CF_PWR_MODEL_PROFILE_GET_INFO_V1,
            0x7488,
            0x17488
        );
        check_v1!(
            NV_GPU_PERF_CLIENT_PERF_CF_PWR_MODEL_PROFILE_SCALE_V1,
            0x650,
            0x10650
        );
        check_v1!(
            NV_GPU_PERF_CLIENT_PERF_CF_PWR_MODEL_PROFILE_SCALE_SETUP_V1,
            0x1628,
            0x11628
        );
        check_v1!(NV_GPU_PERF_DEBUG_MODE_GET_CONTROL_V1, 0x28, 0x10028);
        check_v1!(NV_GPU_PERF_DEBUG_MODE_GET_CONTROL_LEGACY_V1, 0x28, 0x10028);
        check_v1!(NV_GPU_PERF_DEBUG_MODE_GET_CONTROL_WRAPPER_V1, 0x28, 0x10028);
        check_v1!(NV_GPU_PERF_DEBUG_MODE_GET_INFO_V1, 0x28, 0x10028);
        check_v1!(NV_GPU_PERF_DEBUG_MODE_GET_INFO_WRAPPER_V1, 0x28, 0x10028);
        check_v1!(NV_GPU_PERF_DEBUG_MODE_GET_STATUS_V1, 0x28, 0x10028);
        check_v1!(NV_GPU_PERF_DEBUG_MODE_GET_STATUS_LEGACY_V1, 0x28, 0x10028);
        check_v1!(NV_GPU_PERF_DEBUG_MODE_SET_CONTROL_V1, 0x28, 0x10028);
        check_v1!(NV_GPU_PERF_DEBUG_MODE_SET_CONTROL_LEGACY_V1, 0x28, 0x10028);
        check_v1!(NV_GPU_PERF_DEBUG_MODE_SET_CONTROL_WRAPPER_V1, 0x28, 0x10028);
        check_v1!(NV_GPU_PERF_GET_OPTP_STATUS_V1, 0x5C8, 0x105C8);

        assert_eq!(size_of::<NV_GPU_GET_GSP_FEATURES_V1>(), 0x48);
        assert_eq!(offset_of!(NV_GPU_GET_GSP_FEATURES_V1, version), 0);
        assert_eq!(offset_of!(NV_GPU_GET_GSP_FEATURES_V1, features), 4);
        assert_eq!(offset_of!(NV_GPU_GET_GSP_FEATURES_V1, reserved), 0x44);
        assert_eq!(NV_GPU_GET_GSP_FEATURES_V1::default().version.data, 0x10048);

        assert_eq!(size_of::<NV_GPU_PERF_MODE_BOOST_V1>(), 0x0C);
        assert_eq!(offset_of!(NV_GPU_PERF_MODE_BOOST_V1, version), 0);
        assert_eq!(offset_of!(NV_GPU_PERF_MODE_BOOST_V1, payload), 4);
        assert_eq!(NV_GPU_PERF_MODE_BOOST_V1::default().version.data, 0x1000C);
    }

    #[test]
    fn multi_tier_sizes_offsets_and_defaults() {
        assert_eq!(size_of::<NV_GPU_GET_GPU_INFO_V1>(), 0x08);
        assert_eq!(size_of::<NV_GPU_GET_GPU_INFO_V2>(), 0x50);
        assert_eq!(offset_of!(NV_GPU_GET_GPU_INFO_V2, version), 0);
        assert_eq!(offset_of!(NV_GPU_GET_GPU_INFO_V2, payload), 4);
        assert_eq!(NV_GPU_GET_GPU_INFO_V1::default().version.data, 0x10008);
        assert_eq!(NV_GPU_GET_GPU_INFO::default().version.data, 0x20050);
        assert_eq!(
            NV_GPU_GET_GPU_INFO::default().version.data,
            NV_GPU_GET_GPU_INFO_V2_STAMP
        );

        assert_eq!(size_of::<NV_GPU_SKU_INFO_V1>(), 0x148);
        assert_eq!(size_of::<NV_GPU_SKU_INFO_V2>(), 0x188);
        assert_eq!(size_of::<NV_GPU_SKU_INFO_V3>(), 0x1CC);
        assert_eq!(NV_GPU_SKU_INFO_V1::default().version.data, 0x10148);
        assert_eq!(NV_GPU_SKU_INFO_V2::default().version.data, 0x20188);
        assert_eq!(NV_GPU_SKU_INFO::default().version.data, 0x301CC);

        assert_eq!(size_of::<NV_GPU_PERF_CHANGE_SEQ_GET_CONTROL_V1>(), 0x48);
        assert_eq!(size_of::<NV_GPU_PERF_CHANGE_SEQ_GET_CONTROL_V2>(), 0x121C);
        assert_eq!(
            NV_GPU_PERF_CHANGE_SEQ_GET_CONTROL_V1::default()
                .version
                .data,
            0x10048
        );
        assert_eq!(
            NV_GPU_PERF_CHANGE_SEQ_GET_CONTROL::default().version.data,
            0x2121C
        );

        assert_eq!(size_of::<NV_GPU_PERF_CHANGE_SEQ_GET_STATUS_V1>(), 0xB50);
        assert_eq!(size_of::<NV_GPU_PERF_CHANGE_SEQ_GET_STATUS_V2>(), 0xB560);
        assert_eq!(
            NV_GPU_PERF_CHANGE_SEQ_GET_STATUS_V1::default().version.data,
            0x10B50
        );
        assert_eq!(
            NV_GPU_PERF_CHANGE_SEQ_GET_STATUS::default().version.data,
            0x2B560
        );

        assert_eq!(size_of::<NV_GPU_PERF_CHANGE_SEQ_SET_CONTROL_V1>(), 0x48);
        assert_eq!(size_of::<NV_GPU_PERF_CHANGE_SEQ_SET_CONTROL_V2>(), 0x121C);
        assert_eq!(
            NV_GPU_PERF_CHANGE_SEQ_SET_CONTROL_V1::default()
                .version
                .data,
            0x10048
        );
        assert_eq!(
            NV_GPU_PERF_CHANGE_SEQ_SET_CONTROL::default().version.data,
            0x2121C
        );

        assert_eq!(
            size_of::<NV_GPU_PERF_PERF_CF_CONTROLLER_GET_CONTROL_V1>(),
            0x14C8
        );
        assert_eq!(
            size_of::<NV_GPU_PERF_PERF_CF_CONTROLLER_GET_CONTROL_V7>(),
            0x4C8
        );
        assert_eq!(
            NV_GPU_PERF_PERF_CF_CONTROLLER_GET_CONTROL_V1::default()
                .version
                .data,
            0x114C8
        );
        assert_eq!(
            NV_GPU_PERF_PERF_CF_CONTROLLER_GET_CONTROL::default()
                .version
                .data,
            0x704C8
        );

        assert_eq!(
            size_of::<NV_GPU_PERF_PERF_CF_CONTROLLER_GET_INFO_V1>(),
            0x154C
        );
        assert_eq!(
            size_of::<NV_GPU_PERF_PERF_CF_CONTROLLER_GET_INFO_V7>(),
            0x54C
        );
        assert_eq!(
            NV_GPU_PERF_PERF_CF_CONTROLLER_GET_INFO_V1::default()
                .version
                .data,
            0x1154C
        );
        assert_eq!(
            NV_GPU_PERF_PERF_CF_CONTROLLER_GET_INFO::default()
                .version
                .data,
            0x7054C
        );

        assert_eq!(
            size_of::<NV_GPU_PERF_PERF_CF_CONTROLLER_GET_STATUS_V1>(),
            0xFD94
        );
        assert_eq!(
            size_of::<NV_GPU_PERF_PERF_CF_CONTROLLER_GET_STATUS_V26>(),
            0xB18
        );
        assert_eq!(
            size_of::<NV_GPU_PERF_PERF_CF_CONTROLLER_GET_STATUS_V27>(),
            0x20D8
        );
        assert_eq!(
            size_of::<NV_GPU_PERF_PERF_CF_CONTROLLER_GET_STATUS_V53>(),
            0x24D0
        );
        assert_eq!(
            NV_GPU_PERF_PERF_CF_CONTROLLER_GET_STATUS_V1::default()
                .version
                .data,
            0x1FD94
        );
        assert_eq!(
            NV_GPU_PERF_PERF_CF_CONTROLLER_GET_STATUS_V26::default()
                .version
                .data,
            0x1A0B18
        );
        assert_eq!(
            NV_GPU_PERF_PERF_CF_CONTROLLER_GET_STATUS_V27::default()
                .version
                .data,
            0x1B20D8
        );
        assert_eq!(
            NV_GPU_PERF_PERF_CF_CONTROLLER_GET_STATUS::default()
                .version
                .data,
            0x3524D0
        );

        assert_eq!(
            size_of::<NV_GPU_PERF_PERF_CF_CONTROLLER_SET_CONTROL_V1>(),
            0x14C8
        );
        assert_eq!(
            size_of::<NV_GPU_PERF_PERF_CF_CONTROLLER_SET_CONTROL_V7>(),
            0x4C8
        );
        assert_eq!(
            NV_GPU_PERF_PERF_CF_CONTROLLER_SET_CONTROL_V1::default()
                .version
                .data,
            0x114C8
        );
        assert_eq!(
            NV_GPU_PERF_PERF_CF_CONTROLLER_SET_CONTROL::default()
                .version
                .data,
            0x704C8
        );

        assert_eq!(
            size_of::<NV_GPU_PERF_PERF_CF_PM_SENSOR_GET_INFO_V1>(),
            0x1CC8
        );
        assert_eq!(
            size_of::<NV_GPU_PERF_PERF_CF_PM_SENSOR_GET_INFO_V2>(),
            0x40C8
        );
        assert_eq!(
            NV_GPU_PERF_PERF_CF_PM_SENSOR_GET_INFO_V1::default()
                .version
                .data,
            0x11CC8
        );
        assert_eq!(
            NV_GPU_PERF_PERF_CF_PM_SENSOR_GET_INFO::default()
                .version
                .data,
            0x240C8
        );
    }

    #[test]
    fn multi_tier_every_tier_offsets_pin() {
        macro_rules! check {
            ($ty:ty, $size:expr, $stamp:expr) => {{
                assert_eq!(size_of::<$ty>(), $size);
                assert_eq!(offset_of!($ty, version), 0);
                assert_eq!(offset_of!($ty, payload), 4);
                assert_eq!(<$ty as Default>::default().version.data, $stamp);
            }};
        }

        check!(NV_GPU_GET_GPU_INFO_V1, 0x08, 0x10008);
        check!(NV_GPU_GET_GPU_INFO_V2, 0x50, 0x20050);
        check!(NV_GPU_SKU_INFO_V1, 0x148, 0x10148);
        check!(NV_GPU_SKU_INFO_V2, 0x188, 0x20188);
        check!(NV_GPU_SKU_INFO_V3, 0x1CC, 0x301CC);
        check!(NV_GPU_PERF_CHANGE_SEQ_GET_CONTROL_V1, 0x48, 0x10048);
        check!(NV_GPU_PERF_CHANGE_SEQ_GET_CONTROL_V2, 0x121C, 0x2121C);
        check!(NV_GPU_PERF_CHANGE_SEQ_GET_STATUS_V1, 0xB50, 0x10B50);
        check!(NV_GPU_PERF_CHANGE_SEQ_GET_STATUS_V2, 0xB560, 0x2B560);
        check!(NV_GPU_PERF_CHANGE_SEQ_SET_CONTROL_V1, 0x48, 0x10048);
        check!(NV_GPU_PERF_CHANGE_SEQ_SET_CONTROL_V2, 0x121C, 0x2121C);
        check!(
            NV_GPU_PERF_PERF_CF_CONTROLLER_GET_CONTROL_V1,
            0x14C8,
            0x114C8
        );
        check!(
            NV_GPU_PERF_PERF_CF_CONTROLLER_GET_CONTROL_V7,
            0x4C8,
            0x704C8
        );
        check!(NV_GPU_PERF_PERF_CF_CONTROLLER_GET_INFO_V1, 0x154C, 0x1154C);
        check!(NV_GPU_PERF_PERF_CF_CONTROLLER_GET_INFO_V7, 0x54C, 0x7054C);
        check!(
            NV_GPU_PERF_PERF_CF_CONTROLLER_GET_STATUS_V1,
            0xFD94,
            0x1FD94
        );
        check!(
            NV_GPU_PERF_PERF_CF_CONTROLLER_GET_STATUS_V26,
            0xB18,
            0x1A0B18
        );
        check!(
            NV_GPU_PERF_PERF_CF_CONTROLLER_GET_STATUS_V27,
            0x20D8,
            0x1B20D8
        );
        check!(
            NV_GPU_PERF_PERF_CF_CONTROLLER_GET_STATUS_V53,
            0x24D0,
            0x3524D0
        );
        check!(
            NV_GPU_PERF_PERF_CF_CONTROLLER_SET_CONTROL_V1,
            0x14C8,
            0x114C8
        );
        check!(
            NV_GPU_PERF_PERF_CF_CONTROLLER_SET_CONTROL_V7,
            0x4C8,
            0x704C8
        );
        check!(NV_GPU_PERF_PERF_CF_PM_SENSOR_GET_INFO_V1, 0x1CC8, 0x11CC8);
        check!(NV_GPU_PERF_PERF_CF_PM_SENSOR_GET_INFO_V2, 0x40C8, 0x240C8);
    }

    #[test]
    fn wrapper_types_follow_the_declared_abi() {
        // The three _Wrapper APIs are single-argument (pParams in rcx), and
        // the typed signatures must not regress to the old two-argument form.
        let _ = assert_single_arg_getcontrol;
        let _ = assert_single_arg_getinfo;
        let _ = assert_single_arg_setcontrol;

        // Confirm every untouched wrapper's type uses the typed struct
        // pointer rather than *mut c_void.
        fn _assert_getgpuinfo_binding(
            f: GPU_GetGPUInfoFn,
        ) -> extern "C" fn(NvPhysicalGpuHandle, *mut NV_GPU_GET_GPU_INFO) -> NvAPI_Status {
            f
        }
        fn _assert_getskuinfo_binding(
            f: GPU_GetSKUInfoFn,
        ) -> extern "C" fn(NvPhysicalGpuHandle, *mut NV_GPU_SKU_INFO) -> NvAPI_Status {
            f
        }
        let _ = _assert_getgpuinfo_binding;
        let _ = _assert_getskuinfo_binding;
    }
}
