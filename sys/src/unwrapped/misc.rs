//! Typed-wrapper implementation group split from `unwrapped.rs` during
//! the raw-version audit remediation batch. Each `nvapi!` block below
//! used to live in `unwrapped.rs`; the group file is owned by one
//! implementation agent so typed structs/stamps/tests can be added
//! without concurrent edits to `unwrapped.rs`.
//!
//! All handler VAs and accepted version stamps below were re-derived from
//! the Windows 621.40 `nvapi64_impl.dll` QI table/static disassembly
//! (2026 raw-version audit). Structs whose payload was not decoded keep an
//! opaque `Array<[u8; N]>` body sized so that `size_of::<Struct>()` equals
//! the stamp's low-16 size tier.

use crate::prelude_::*;

// ---------------------------------------------------------------------------
// GPU_ClearPCIELinkErrorInfo
// ---------------------------------------------------------------------------

nvstruct! {
    /// V1 request layout (12 B) accepted by `NvAPI_GPU_ClearPCIELinkErrorInfo`.
    ///
    /// The 621.40 handler accesses caller offsets +0/+4/+8 but field
    /// semantics were not decoded; bytes +4..+0xC are opaque.
    pub struct NV_GPU_CLEAR_PCIELINK_ERROR_INFO_V1 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0x08]>,
    }
}

nvstruct! {
    /// V2 request layout (16 B); extends V1 with the dword at +0xC.
    pub struct NV_GPU_CLEAR_PCIELINK_ERROR_INFO_V2 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0x08]>,
        pub extra: u32,
    }
}

/// V1 stamp (`version = 1`, size `0x0C`).
pub const NV_GPU_CLEAR_PCIELINK_ERROR_INFO_V1_STAMP: u32 = 0x0001_000C;
/// V2 stamp (`version = 2`, size `0x10`).
pub const NV_GPU_CLEAR_PCIELINK_ERROR_INFO_V2_STAMP: u32 = 0x0002_0010;

nvversion! { @NV_GPU_CLEAR_PCIELINK_ERROR_INFO_V1(1) = 0x0C }
nvversion! { @=NV_GPU_CLEAR_PCIELINK_ERROR_INFO NV_GPU_CLEAR_PCIELINK_ERROR_INFO_V2(2) = 0x10 }

nvapi! {
    pub type GPU_ClearPCIELinkErrorInfoFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_CLEAR_PCIELINK_ERROR_INFO) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_ClearPCIELinkErrorInfo` (ID `0x8456ff3d`; family `GPU`).
    ///
    /// Audit matrix: handler_va `0x1801870B0` (Windows 621.40);
    /// accepted_stamps `0x1000C|0x20010`; rm_cmd `undecoded`.
    ///
    /// ABI: `(hPhysicalGpu, pParams)`. Handler `0x1801870B0` accepts exact
    /// stamps `0x1000C` (V1, 12 B) and `0x20010` (V2, 16 B, extra dword at
    /// +0xC); any other stamp returns `NVAPI_INCOMPATIBLE_STRUCT_VERSION
    /// (-9)`. Default [`NV_GPU_CLEAR_PCIELINK_ERROR_INFO`] = V2 (`0x20010`).
    /// Payload bytes are not fully decoded (opaque).
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_ClearPCIELinkErrorInfo;
}

// ---------------------------------------------------------------------------
// GPU_ControlASPM
// ---------------------------------------------------------------------------

nvstruct! {
    /// V1 request layout (8 B) accepted by `NvAPI_GPU_ControlASPM`: version
    /// stamp at +0 and a control dword at +4.
    pub struct NV_GPU_CONTROL_ASPM_V1 {
        pub version: NvVersion,
        pub control: u32,
    }
}

/// V1 stamp (`version = 1`, size `0x08`).
pub const NV_GPU_CONTROL_ASPM_V1_STAMP: u32 = 0x0001_0008;

nvversion! { @=NV_GPU_CONTROL_ASPM NV_GPU_CONTROL_ASPM_V1(1) = 0x08 }

nvapi! {
    pub type GPU_ControlASPMFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_CONTROL_ASPM) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_ControlASPM` (ID `0x92a5a273`; family `GPU`).
    ///
    /// Audit matrix: handler_va `0x180187370` (Windows 621.40);
    /// accepted_stamps `0x10008`; rm_cmd `undecoded`.
    ///
    /// ABI: `(hPhysicalGpu, pParams)`; handler compares `[rdi]` with exact
    /// stamp `0x10008` and accesses the caller buffer at +0/+4, returning
    /// `NVAPI_INCOMPATIBLE_STRUCT_VERSION (-9)` otherwise.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_ControlASPM;
}

// ---------------------------------------------------------------------------
// GPU_DisableLicensedFeature
// ---------------------------------------------------------------------------

nvstruct! {
    /// V1 request layout (8 B) accepted by `NvAPI_GPU_DisableLicensedFeature`:
    /// version stamp at +0 and a feature dword at +4.
    pub struct NV_GPU_DISABLE_LICENSED_FEATURE_V1 {
        pub version: NvVersion,
        pub feature: u32,
    }
}

/// V1 stamp (`version = 1`, size `0x08`).
pub const NV_GPU_DISABLE_LICENSED_FEATURE_V1_STAMP: u32 = 0x0001_0008;

nvversion! { @=NV_GPU_DISABLE_LICENSED_FEATURE NV_GPU_DISABLE_LICENSED_FEATURE_V1(1) = 0x08 }

nvapi! {
    pub type GPU_DisableLicensedFeatureFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_DISABLE_LICENSED_FEATURE) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_DisableLicensedFeature` (ID `0x0188fff8`; family `GPU`).
    ///
    /// Audit matrix: handler_va `0x180187C40` (Windows 621.40);
    /// accepted_stamps `0x10008`; rm_cmd `undecoded`.
    ///
    /// ABI: `(hPhysicalGpu, pParams)`; exact stamp gate `0x10008` at +0 and
    /// feature comparison at +4; other stamps return
    /// `NVAPI_INCOMPATIBLE_STRUCT_VERSION (-9)`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_DisableLicensedFeature;
}

// ---------------------------------------------------------------------------
// GPU_FbPatchPbrForMining / FbSetReadLimit / FbSetRrd / FbSetWriteLimit
// ---------------------------------------------------------------------------

nvstruct! {
    /// V1 request layout (8 B) for `NvAPI_GPU_FbPatchPbrForMining`: version
    /// stamp at +0 plus an opaque payload dword at +4.
    pub struct NV_GPU_FB_PATCH_PBR_FOR_MINING_V1 {
        pub version: NvVersion,
        pub payload: u32,
    }
}

/// V1 stamp (`version = 1`, size `0x08`).
pub const NV_GPU_FB_PATCH_PBR_FOR_MINING_V1_STAMP: u32 = 0x0001_0008;
nvversion! { @=NV_GPU_FB_PATCH_PBR_FOR_MINING NV_GPU_FB_PATCH_PBR_FOR_MINING_V1(1) = 0x08 }

nvapi! {
    pub type GPU_FbPatchPbrForMiningFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_FB_PATCH_PBR_FOR_MINING) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_FbPatchPbrForMining` (ID `0xa8efef61`; family `GPU`).
    ///
    /// Audit matrix: handler_va `0x1801891D0` (Windows 621.40);
    /// accepted_stamps `0x10008`; rm_cmd `undecoded`.
    ///
    /// ABI: `(hPhysicalGpu, pParams)`; exact 8-byte stamp `0x10008` at +0,
    /// mismatch returns `NVAPI_INCOMPATIBLE_STRUCT_VERSION (-9)`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_FbPatchPbrForMining;
}

nvstruct! {
    /// V1 request layout (8 B) for `NvAPI_GPU_FbSetReadLimit`: version + an
    /// opaque payload dword at +4.
    pub struct NV_GPU_FB_SET_READ_LIMIT_V1 {
        pub version: NvVersion,
        pub payload: u32,
    }
}

/// V1 stamp (`version = 1`, size `0x08`).
pub const NV_GPU_FB_SET_READ_LIMIT_V1_STAMP: u32 = 0x0001_0008;
nvversion! { @=NV_GPU_FB_SET_READ_LIMIT NV_GPU_FB_SET_READ_LIMIT_V1(1) = 0x08 }

nvapi! {
    pub type GPU_FbSetReadLimitFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_FB_SET_READ_LIMIT) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_FbSetReadLimit` (ID `0x0518f782`; family `GPU`).
    ///
    /// Audit matrix: handler_va `0x1801894B0` (Windows 621.40);
    /// accepted_stamps `0x10008`; rm_cmd `undecoded`.
    ///
    /// ABI: `(hPhysicalGpu, pParams)`; exact 8-byte stamp `0x10008` at +0,
    /// mismatch returns `NVAPI_INCOMPATIBLE_STRUCT_VERSION (-9)`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_FbSetReadLimit;
}

nvstruct! {
    /// V1 request layout (8 B) for `NvAPI_GPU_FbSetRrd`: version + an opaque
    /// payload dword at +4.
    pub struct NV_GPU_FB_SET_RRD_V1 {
        pub version: NvVersion,
        pub payload: u32,
    }
}

/// V1 stamp (`version = 1`, size `0x08`).
pub const NV_GPU_FB_SET_RRD_V1_STAMP: u32 = 0x0001_0008;
nvversion! { @=NV_GPU_FB_SET_RRD NV_GPU_FB_SET_RRD_V1(1) = 0x08 }

nvapi! {
    pub type GPU_FbSetRrdFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_FB_SET_RRD) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_FbSetRrd` (ID `0x57c9f781`; family `GPU`).
    ///
    /// Audit matrix: handler_va `0x180189790` (Windows 621.40);
    /// accepted_stamps `0x10008`; rm_cmd `undecoded`.
    ///
    /// ABI: `(hPhysicalGpu, pParams)`; exact 8-byte stamp `0x10008` at +0,
    /// mismatch returns `NVAPI_INCOMPATIBLE_STRUCT_VERSION (-9)`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_FbSetRrd;
}

nvstruct! {
    /// V1 request layout (8 B) for `NvAPI_GPU_FbSetWriteLimit`: version + an
    /// opaque payload dword at +4.
    pub struct NV_GPU_FB_SET_WRITE_LIMIT_V1 {
        pub version: NvVersion,
        pub payload: u32,
    }
}

/// V1 stamp (`version = 1`, size `0x08`).
pub const NV_GPU_FB_SET_WRITE_LIMIT_V1_STAMP: u32 = 0x0001_0008;
nvversion! { @=NV_GPU_FB_SET_WRITE_LIMIT NV_GPU_FB_SET_WRITE_LIMIT_V1(1) = 0x08 }

nvapi! {
    pub type GPU_FbSetWriteLimitFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_FB_SET_WRITE_LIMIT) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_FbSetWriteLimit` (ID `0x8d1a4910`; family `GPU`).
    ///
    /// Audit matrix: handler_va `0x180189A70` (Windows 621.40);
    /// accepted_stamps `0x10008`; rm_cmd `undecoded`.
    ///
    /// ABI: `(hPhysicalGpu, pParams)`; exact 8-byte stamp `0x10008` at +0,
    /// mismatch returns `NVAPI_INCOMPATIBLE_STRUCT_VERSION (-9)`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_FbSetWriteLimit;
}

// ---------------------------------------------------------------------------
// GPU_GPIOQueryLegalPins / GPIOWriteToPin
// ---------------------------------------------------------------------------

nvstruct! {
    /// V1 buffer layout (0x88 B) for `NvAPI_GPU_GPIOQueryLegalPins`.
    ///
    /// Handler accesses fields at +0/+4/+8; the rest of the payload is not
    /// decoded and kept opaque.
    pub struct NV_GPU_GPIO_QUERY_LEGAL_PINS_V1 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0x84]>,
    }
}

/// V1 stamp (`version = 1`, size `0x88`).
pub const NV_GPU_GPIO_QUERY_LEGAL_PINS_V1_STAMP: u32 = 0x0001_0088;
nvversion! { @=NV_GPU_GPIO_QUERY_LEGAL_PINS NV_GPU_GPIO_QUERY_LEGAL_PINS_V1(1) = 0x88 }

nvapi! {
    pub type GPU_GPIOQueryLegalPinsFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_GPIO_QUERY_LEGAL_PINS) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_GPIOQueryLegalPins` (ID `0xfab69565`; family `GPU`).
    ///
    /// Audit matrix: handler_va `0x18018A450` (Windows 621.40);
    /// accepted_stamps `0x10088`; rm_cmd `undecoded`.
    ///
    /// ABI: `(hPhysicalGpu, pParams)`; exact stamp `0x10088` (V1, 0x88 B);
    /// handler accesses caller fields at +0/+4/+8; mismatch returns
    /// `NVAPI_INCOMPATIBLE_STRUCT_VERSION (-9)`. Layout beyond stamp/size is
    /// partially decoded and modeled as opaque.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_GPIOQueryLegalPins;
}

nvstruct! {
    /// V1 request layout (16 B) for `NvAPI_GPU_GPIOWriteToPin`; handler
    /// accesses caller offsets +0/+4/+8/+0xC; payload semantics not decoded.
    pub struct NV_GPU_GPIO_WRITE_TO_PIN_V1 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0x0C]>,
    }
}

/// V1 stamp (`version = 1`, size `0x10`).
pub const NV_GPU_GPIO_WRITE_TO_PIN_V1_STAMP: u32 = 0x0001_0010;
nvversion! { @=NV_GPU_GPIO_WRITE_TO_PIN NV_GPU_GPIO_WRITE_TO_PIN_V1(1) = 0x10 }

nvapi! {
    pub type GPU_GPIOWriteToPinFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_GPIO_WRITE_TO_PIN) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_GPIOWriteToPin` (ID `0xf3b11e68`; family `GPU`).
    ///
    /// Audit matrix: handler_va `0x18018A770` (Windows 621.40);
    /// accepted_stamps `0x10010`; rm_cmd `undecoded`.
    ///
    /// ABI: `(hPhysicalGpu, pParams)`; exact stamp `0x10010` (V1, 16 B);
    /// handler accesses caller fields at +0/+4/+8/+0xC; mismatch returns
    /// `NVAPI_INCOMPATIBLE_STRUCT_VERSION (-9)`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_GPIOWriteToPin;
}

// ---------------------------------------------------------------------------
// GPU_GetDeepIdleStatistics
// ---------------------------------------------------------------------------

nvstruct! {
    /// V1 output layout (0x28 B) for `NvAPI_GPU_GetDeepIdleStatistics`.
    ///
    /// Handler writes output fields at +4..+0x24; field meanings were not
    /// decoded, so the body is opaque.
    pub struct NV_GPU_GET_DEEP_IDLE_STATISTICS_V1 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0x24]>,
    }
}

/// V1 stamp (`version = 1`, size `0x28`).
pub const NV_GPU_GET_DEEP_IDLE_STATISTICS_V1_STAMP: u32 = 0x0001_0028;
nvversion! { @=NV_GPU_GET_DEEP_IDLE_STATISTICS NV_GPU_GET_DEEP_IDLE_STATISTICS_V1(1) = 0x28 }

nvapi! {
    pub type GPU_GetDeepIdleStatisticsFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_GET_DEEP_IDLE_STATISTICS) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_GetDeepIdleStatistics` (ID `0xf7fbca11`; family `Get`).
    ///
    /// Audit matrix: handler_va `0x180192C10` (Windows 621.40);
    /// accepted_stamps `0x10028`; rm_cmd `undecoded`.
    ///
    /// ABI: `(hPhysicalGpu, pParams)`; exact stamp `0x10028` (V1, 0x28 B);
    /// handler writes output fields at +4..+0x24; mismatch returns
    /// `NVAPI_INCOMPATIBLE_STRUCT_VERSION (-9)`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_GetDeepIdleStatistics;
}

// ---------------------------------------------------------------------------
// GPU_GetECCErrorInfoEx (3-argument ABI; reuses NV_GPU_ECC_ERROR_INFO)
// ---------------------------------------------------------------------------

/// Reused stamp of `crate::gpu::ecc::NV_GPU_ECC_ERROR_INFO` (`version = 1`,
/// size `0x28`) validated by `NvAPI_GPU_GetECCErrorInfoEx`.
pub const NV_GPU_ECC_ERROR_INFO_EX_V1_STAMP: u32 = 0x0001_0028;

nvapi! {
    pub type GPU_GetECCErrorInfoExFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, selector: u32, pParams: *mut crate::gpu::ecc::NV_GPU_ECC_ERROR_INFO) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_GetECCErrorInfoEx` (ID `0xea724b87`; family `Get`).
    ///
    /// Audit matrix: handler_va `0x1801941C0` (Windows 621.40);
    /// accepted_stamps `0x10028`; rm_cmd `undecoded`.
    ///
    /// # ABI CORRECTION (Windows 621.40 handler `0x1801941C0`)
    ///
    /// The handler expects a 3-argument ABI: `hPhysicalGpu` in `rcx`, a
    /// `u32` selector in `edx` (constrained by `cmp edi,1`; the exact
    /// meaning of selector values 0/1 is not proven statically), and the
    /// output struct in `r8`. The previous generic 2-argument wrapper could
    /// not pass the selector or place the struct in `r8`. The struct is the
    /// existing public [`crate::gpu::ecc::NV_GPU_ECC_ERROR_INFO`] whose
    /// version field at +0 must equal `0x10028`
    /// ([`NV_GPU_ECC_ERROR_INFO_EX_V1_STAMP`]); the handler writes
    /// fields/qwords at +8..+0x20 and returns
    /// `NVAPI_INCOMPATIBLE_STRUCT_VERSION (-9)` on stamp mismatch.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` is a valid handle, and `pParams` points to a valid
    /// versioned struct with the accepted stamp. No safe write contract is
    /// provided.
    pub unsafe fn NvAPI_GPU_GetECCErrorInfoEx;
}

// ---------------------------------------------------------------------------
// GPU_GetFrameBufferCalibrationLockFailures
// ---------------------------------------------------------------------------

nvstruct! {
    /// V1 output layout (0x18 B) for
    /// `NvAPI_GPU_GetFrameBufferCalibrationLockFailures`; handler writes
    /// dwords at +4..+0x14, semantics not decoded (opaque payload).
    pub struct NV_GPU_GET_FRAMEBUFFER_CALIBRATION_LOCK_FAILURES_V1 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0x14]>,
    }
}

/// V1 stamp (`version = 1`, size `0x18`).
pub const NV_GPU_GET_FRAMEBUFFER_CALIBRATION_LOCK_FAILURES_V1_STAMP: u32 = 0x0001_0018;
nvversion! { @=NV_GPU_GET_FRAMEBUFFER_CALIBRATION_LOCK_FAILURES NV_GPU_GET_FRAMEBUFFER_CALIBRATION_LOCK_FAILURES_V1(1) = 0x18 }

nvapi! {
    pub type GPU_GetFrameBufferCalibrationLockFailuresFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_GET_FRAMEBUFFER_CALIBRATION_LOCK_FAILURES) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_GetFrameBufferCalibrationLockFailures` (ID `0x524b9773`; family `Get`).
    ///
    /// Audit matrix: handler_va `0x180196060` (Windows 621.40);
    /// accepted_stamps `0x10018`; rm_cmd `undecoded`.
    ///
    /// ABI: `(hPhysicalGpu, pParams)`; exact stamp `0x10018` (V1, 0x18 B);
    /// handler writes dwords at +4..+0x14; mismatch returns
    /// `NVAPI_INCOMPATIBLE_STRUCT_VERSION (-9)`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_GetFrameBufferCalibrationLockFailures;
}

// ---------------------------------------------------------------------------
// GPU_GetGCXWakeUpReasonInfo
// ---------------------------------------------------------------------------

nvstruct! {
    /// V1 request/output layout (0x28 B) for
    /// `NvAPI_GPU_GetGCXWakeUpReasonInfo`.
    ///
    /// Input selector at +4 (must be non-zero; handler branches accept 1/2),
    /// output fields at +8..+0x24 (opaque in the audit).
    pub struct NV_GPU_GET_GCX_WAKEUP_REASON_INFO_V1 {
        pub version: NvVersion,
        pub selector: u32,
        pub payload: Array<[u8; 0x20]>,
    }
}

/// V1 stamp (`version = 1`, size `0x28`).
pub const NV_GPU_GET_GCX_WAKEUP_REASON_INFO_V1_STAMP: u32 = 0x0001_0028;
nvversion! { @=NV_GPU_GET_GCX_WAKEUP_REASON_INFO NV_GPU_GET_GCX_WAKEUP_REASON_INFO_V1(1) = 0x28 }

nvapi! {
    pub type GPU_GetGCXWakeUpReasonInfoFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_GET_GCX_WAKEUP_REASON_INFO) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_GetGCXWakeUpReasonInfo` (ID `0xf6f0454e`; family `Get`).
    ///
    /// Audit matrix: handler_va `0x1801988B0` (Windows 621.40);
    /// accepted_stamps `0x10028`; rm_cmd `undecoded`.
    ///
    /// ABI: `(hPhysicalGpu, pParams)`; exact stamp `0x10028` (V1, 0x28 B);
    /// input selector at +4 must be non-zero (values 1/2 branch paths); the
    /// handler writes output fields at +8..+0x24. Mismatch returns
    /// `NVAPI_INCOMPATIBLE_STRUCT_VERSION (-9)`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_GetGCXWakeUpReasonInfo;
}

// ---------------------------------------------------------------------------
// GPU_GetHDCPSupportStatus
// ---------------------------------------------------------------------------

nvstruct! {
    /// V1 output layout (0x10 B) for `NvAPI_GPU_GetHDCPSupportStatus`.
    ///
    /// Handler writes three dwords at +4, +8 and +0xC; semantic field names
    /// were not decoded, so they are opaque status slots.
    pub struct NV_GPU_GET_HDCP_SUPPORT_STATUS_V1 {
        pub version: NvVersion,
        pub status0: u32,
        pub status1: u32,
        pub status2: u32,
    }
}

/// V1 stamp (`version = 1`, size `0x10`).
pub const NV_GPU_GET_HDCP_SUPPORT_STATUS_V1_STAMP: u32 = 0x0001_0010;
nvversion! { @=NV_GPU_GET_HDCP_SUPPORT_STATUS NV_GPU_GET_HDCP_SUPPORT_STATUS_V1(1) = 0x10 }

nvapi! {
    pub type GPU_GetHDCPSupportStatusFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_GET_HDCP_SUPPORT_STATUS) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_GetHDCPSupportStatus` (ID `0xf089eef5`; family `Get`).
    ///
    /// Audit matrix: handler_va `0x18019A720` (Windows 621.40);
    /// accepted_stamps `0x10010`; rm_cmd `undecoded`.
    ///
    /// ABI: `(hPhysicalGpu, pParams)`; exact stamp `0x10010` (V1, 0x10 B);
    /// handler writes dwords at +4/+8/+0xC; mismatch returns
    /// `NVAPI_INCOMPATIBLE_STRUCT_VERSION (-9)`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_GetHDCPSupportStatus;
}

// ---------------------------------------------------------------------------
// GPU_GetInfoROMData
// ---------------------------------------------------------------------------

nvstruct! {
    /// V1 output layout (0x14 B) for `NvAPI_GPU_GetInfoROMData`: version at
    /// +0 followed by a 16-byte opaque InfoROM payload at +4.
    pub struct NV_GPU_GET_INFOROM_DATA_V1 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0x10]>,
    }
}

/// V1 stamp (`version = 1`, size `0x14`).
pub const NV_GPU_GET_INFOROM_DATA_V1_STAMP: u32 = 0x0001_0014;
nvversion! { @=NV_GPU_GET_INFOROM_DATA NV_GPU_GET_INFOROM_DATA_V1(1) = 0x14 }

nvapi! {
    pub type GPU_GetInfoROMDataFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_GET_INFOROM_DATA) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_GetInfoROMData` (ID `0x3526d9aa`; family `Get`).
    ///
    /// Audit matrix: handler_va `0x18019B300` (Windows 621.40);
    /// accepted_stamps `0x10014`; rm_cmd `undecoded`.
    ///
    /// ABI: `(hPhysicalGpu, pParams)`; exact stamp `0x10014` (V1, 0x14 B);
    /// handler writes/copies the 16-byte payload at +4; mismatch returns
    /// `NVAPI_INCOMPATIBLE_STRUCT_VERSION (-9)`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_GetInfoROMData;
}

// ---------------------------------------------------------------------------
// GPU_GetLicensableFeatures / GPU_GetLicensableFeaturesInternal
// ---------------------------------------------------------------------------

nvstruct! {
    /// V1 licensable-features layout (0x230 B); payload not decoded.
    pub struct NV_GPU_GET_LICENSABLE_FEATURES_V1 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0x22C]>,
    }
}

nvstruct! {
    /// V2 licensable-features layout (0x3B0 B); payload not decoded.
    pub struct NV_GPU_GET_LICENSABLE_FEATURES_V2 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0x3AC]>,
    }
}

nvstruct! {
    /// V3 licensable-features layout (0x3B0 B); payload not decoded.
    pub struct NV_GPU_GET_LICENSABLE_FEATURES_V3 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0x3AC]>,
    }
}

nvstruct! {
    /// V4 licensable-features layout (0x3E0 B); payload not decoded.
    /// Newest/preferred tier and the default
    /// [`NV_GPU_GET_LICENSABLE_FEATURES`] alias.
    pub struct NV_GPU_GET_LICENSABLE_FEATURES_V4 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0x3DC]>,
    }
}

/// V1 stamp (`version = 1`, size `0x230`).
pub const NV_GPU_GET_LICENSABLE_FEATURES_V1_STAMP: u32 = 0x0001_0230;
/// V2 stamp (`version = 2`, size `0x3B0`).
pub const NV_GPU_GET_LICENSABLE_FEATURES_V2_STAMP: u32 = 0x0002_03B0;
/// V3 stamp (`version = 3`, size `0x3B0`).
pub const NV_GPU_GET_LICENSABLE_FEATURES_V3_STAMP: u32 = 0x0003_03B0;
/// V4 stamp (`version = 4`, size `0x3E0`).
pub const NV_GPU_GET_LICENSABLE_FEATURES_V4_STAMP: u32 = 0x0004_03E0;

nvversion! { @NV_GPU_GET_LICENSABLE_FEATURES_V1(1) = 0x230 }
nvversion! { @NV_GPU_GET_LICENSABLE_FEATURES_V2(2) = 0x3B0 }
nvversion! { @NV_GPU_GET_LICENSABLE_FEATURES_V3(3) = 0x3B0 }
nvversion! { @=NV_GPU_GET_LICENSABLE_FEATURES NV_GPU_GET_LICENSABLE_FEATURES_V4(4) = 0x3E0 }

nvapi! {
    pub type GPU_GetLicensableFeaturesFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_GET_LICENSABLE_FEATURES) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_GetLicensableFeatures` (ID `0x3fc596aa`; family `Get`).
    ///
    /// Audit matrix: handler_va `0x18019BF70` (Windows 621.40, jmp thunk to
    /// shared body `0x1801778B0` with `r8d = 0`); accepted_stamps
    /// `0x10230|0x203B0|0x303B0|0x403E0`; rm_cmd `undecoded`.
    ///
    /// The shared body gate at `0x180177A10` compares the caller stamp with
    /// `0x10230` (V1, 0x230 B), `0x203B0` (V2, 0x3B0 B), `0x303B0` (V3,
    /// 0x3B0 B) and `0x403E0` (V4, 0x3E0 B), returning
    /// `NVAPI_INCOMPATIBLE_STRUCT_VERSION (-9)` on mismatch. The jmp thunk
    /// sets the shared body's external/internal flag (`r8d = 0` here;
    /// [`NvAPI_GPU_GetLicensableFeaturesInternal`] sets `r8b = 1`). Default
    /// [`NV_GPU_GET_LICENSABLE_FEATURES`] = V4 (`0x403E0`). Payloads are
    /// opaque (not decoded).
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_GetLicensableFeatures;
}

nvapi! {
    pub type GPU_GetLicensableFeaturesInternalFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_GET_LICENSABLE_FEATURES) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_GetLicensableFeaturesInternal` (ID `0xc703a5b3`; family `Get`).
    ///
    /// Audit matrix: handler_va `0x18019BF80` (Windows 621.40, jmp thunk to
    /// shared body `0x1801778B0` with `r8b = 1`); accepted_stamps
    /// `0x10230|0x203B0|0x303B0|0x403E0`; rm_cmd `undecoded`.
    ///
    /// Shares the stamped tier structs and gate (`0x180177A10`) with
    /// [`NvAPI_GPU_GetLicensableFeatures`]; only the internal flag passed to
    /// the shared body differs (`r8b = 1`). Mismatch returns
    /// `NVAPI_INCOMPATIBLE_STRUCT_VERSION (-9)`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_GetLicensableFeaturesInternal;
}

// ---------------------------------------------------------------------------
// GPU_GetManufacturingInfo
// ---------------------------------------------------------------------------

nvstruct! {
    /// V1 output layout (0x18 B) for `NvAPI_GPU_GetManufacturingInfo`.
    ///
    /// Handler writes qwords at +8 (0x1801AD174) and +0x10 (0x1801AD178);
    /// meanings are not decoded. +4 is unproven padding.
    pub struct NV_GPU_GET_MANUFACTURING_INFO_V1 {
        pub version: NvVersion,
        pub padding0: u32,
        pub value0: u64,
        pub value1: u64,
    }
}

/// V1 stamp (`version = 1`, size `0x18`).
pub const NV_GPU_GET_MANUFACTURING_INFO_V1_STAMP: u32 = 0x0001_0018;
nvversion! { @=NV_GPU_GET_MANUFACTURING_INFO NV_GPU_GET_MANUFACTURING_INFO_V1(1) = 0x18 }

nvapi! {
    pub type GPU_GetManufacturingInfoFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_GET_MANUFACTURING_INFO) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_GetManufacturingInfo` (ID `0xa4218928`; family `Get`).
    ///
    /// Audit matrix: handler_va `0x1801ACED0` (Windows 621.40);
    /// accepted_stamps `0x10018`; rm_cmd `undecoded`.
    ///
    /// ABI: `(hPhysicalGpu, pParams)`; exact stamp `0x10018` (V1, 0x18 B);
    /// handler writes qwords at +8 and +0x10; mismatch returns
    /// `NVAPI_INCOMPATIBLE_STRUCT_VERSION (-9)`.
    ///
    /// Reference comments:
    /// YOFOO alias: `NvAPI_GPU_ManufacturingInfo` (same ID 0xa4218928; name kept as RE'd above).
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_GetManufacturingInfo;
}

// ---------------------------------------------------------------------------
// GPU_GetP2PCapsData (single-argument ABI)
// ---------------------------------------------------------------------------

nvstruct! {
    /// Request/output layout (0x20 B) for `NvAPI_GPU_GetP2PCapsData`.
    ///
    /// Handler `0x18019EAB0` consumes this struct in `rcx` (arg0): version at
    /// +0 (`0x10020`), input dwords at +8 and +0x10 checked non-zero, output
    /// flags written at +0x18. Remaining slots are unproven padding.
    pub struct NV_GPU_P2P_CAPS_DATA_V1 {
        pub version: NvVersion,
        pub padding0: u32,
        pub input0: u32,
        pub padding1: u32,
        pub input1: u32,
        pub padding2: u32,
        pub outputFlags: u32,
        pub padding3: u32,
    }
}

/// V1 stamp (`version = 1`, size `0x20`).
pub const NV_GPU_P2P_CAPS_DATA_V1_STAMP: u32 = 0x0001_0020;
nvversion! { @=NV_GPU_P2P_CAPS_DATA NV_GPU_P2P_CAPS_DATA_V1(1) = 0x20 }

nvapi! {
    pub type GPU_GetP2PCapsDataFn = extern "C" fn(pParams: *mut NV_GPU_P2P_CAPS_DATA) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_GetP2PCapsData` (ID `0x141681e5`; family `Get`).
    ///
    /// Audit matrix: handler_va `0x18019EAB0` (Windows 621.40);
    /// accepted_stamps `0x10020`; rm_cmd `undecoded`.
    ///
    /// # ABI CORRECTION (Windows 621.40 handler `0x18019EAB0`)
    ///
    /// Static disassembly proves the handler consumes the 0x20-byte params
    /// struct from `rcx` (arg0) and never reads `rdx` (the old generic
    /// wrapper's `pParams` slot). The previous two-argument declaration
    /// `(hPhysicalGpu, pParams)` put the handle in `rcx` and the struct in
    /// `rdx`, which cannot reach this handler. The wrapper now takes the
    /// single typed 0x20-byte struct pointer: stamp `0x10020` at +0 (mismatch
    /// returns `NVAPI_INCOMPATIBLE_STRUCT_VERSION (-9)`), input fields at
    /// +8/+0x10 must be non-zero, and output flags are written at +0x18.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized and
    /// `pParams` points to a valid prototype-initialized 0x20-byte struct;
    /// no safe write contract is provided.
    pub unsafe fn NvAPI_GPU_GetP2PCapsData;
}

// ---------------------------------------------------------------------------
// GPU_GetPostTime
// ---------------------------------------------------------------------------

nvstruct! {
    /// V1 output layout (0x10 B) for `NvAPI_GPU_GetPostTime`: version at +0,
    /// unproven padding dword at +4, timestamp qword at +8.
    pub struct NV_GPU_GET_POST_TIME_V1 {
        pub version: NvVersion,
        pub padding0: u32,
        pub timestamp: u64,
    }
}

/// V1 stamp (`version = 1`, size `0x10`).
pub const NV_GPU_GET_POST_TIME_V1_STAMP: u32 = 0x0001_0010;
nvversion! { @=NV_GPU_GET_POST_TIME NV_GPU_GET_POST_TIME_V1(1) = 0x10 }

nvapi! {
    pub type GPU_GetPostTimeFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_GET_POST_TIME) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_GetPostTime` (ID `0xe515d18a`; family `Get`).
    ///
    /// Audit matrix: handler_va `0x1801A18B0` (Windows 621.40);
    /// accepted_stamps `0x10010`; rm_cmd `undecoded`.
    ///
    /// ABI: `(hPhysicalGpu, pParams)`; exact stamp `0x10010` (V1, 0x10 B);
    /// handler writes the timestamp qword at +8; mismatch returns
    /// `NVAPI_INCOMPATIBLE_STRUCT_VERSION (-9)`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_GetPostTime;
}

// ---------------------------------------------------------------------------
// GPU_GetVPRInfoData
// ---------------------------------------------------------------------------

nvstruct! {
    /// V1 layout (0x40 B) for `NvAPI_GPU_GetVPRInfoData`: version at +0,
    /// field at +4 compared against 1 by the handler, opaque 0x38-byte
    /// payload from +8 to +0x40.
    pub struct NV_GPU_GET_VPR_INFO_DATA_V1 {
        pub version: NvVersion,
        pub field4: u32,
        pub payload: Array<[u8; 0x38]>,
    }
}

/// V1 stamp (`version = 1`, size `0x40`).
pub const NV_GPU_GET_VPR_INFO_DATA_V1_STAMP: u32 = 0x0001_0040;
nvversion! { @=NV_GPU_GET_VPR_INFO_DATA NV_GPU_GET_VPR_INFO_DATA_V1(1) = 0x40 }

nvapi! {
    pub type GPU_GetVPRInfoDataFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_GET_VPR_INFO_DATA) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_GetVPRInfoData` (ID `0xf9bcb37f`; family `Get`).
    ///
    /// Audit matrix: handler_va `0x1801A8870` (Windows 621.40);
    /// accepted_stamps `0x10040`; rm_cmd `undecoded`.
    ///
    /// ABI: `(hPhysicalGpu, pParams)`; exact stamp `0x10040` (V1, 0x40 B);
    /// handler checks the dword at +4 against 1; mismatch returns
    /// `NVAPI_INCOMPATIBLE_STRUCT_VERSION (-9)`. Remaining fields are not
    /// decoded (opaque).
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_GetVPRInfoData;
}

// ---------------------------------------------------------------------------
// GPU_GetVRReadyData
// ---------------------------------------------------------------------------

nvstruct! {
    /// V1 layout (8 B) for `NvAPI_GPU_GetVRReadyData`; the 4-byte payload
    /// after the version stamp was not decoded (opaque).
    pub struct NV_GPU_GET_VR_READY_DATA_V1 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0x04]>,
    }
}

/// V1 stamp (`version = 1`, size `0x08`).
pub const NV_GPU_GET_VR_READY_DATA_V1_STAMP: u32 = 0x0001_0008;
nvversion! { @=NV_GPU_GET_VR_READY_DATA NV_GPU_GET_VR_READY_DATA_V1(1) = 0x08 }

nvapi! {
    pub type GPU_GetVRReadyDataFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_GET_VR_READY_DATA) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_GetVRReadyData` (ID `0x81d629c5`; family `Get`).
    ///
    /// Audit matrix: handler_va `0x1801A8F40` (Windows 621.40);
    /// accepted_stamps `0x10008`; rm_cmd `undecoded`.
    ///
    /// ABI: `(hPhysicalGpu, pParams)`; exact stamp `0x10008` (V1, 8 B);
    /// mismatch returns `NVAPI_INCOMPATIBLE_STRUCT_VERSION (-9)`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_GetVRReadyData;
}

// ---------------------------------------------------------------------------
// GPU_GetVbiosProjectInfo
// ---------------------------------------------------------------------------

nvstruct! {
    /// V1 layout (0x104 B) for `NvAPI_GPU_GetVbiosProjectInfo`; 0x100-byte
    /// opaque payload after the version stamp (not decoded).
    pub struct NV_GPU_GET_VBIOS_PROJECT_INFO_V1 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0x100]>,
    }
}

/// V1 stamp (`version = 1`, size `0x104`).
pub const NV_GPU_GET_VBIOS_PROJECT_INFO_V1_STAMP: u32 = 0x0001_0104;
nvversion! { @=NV_GPU_GET_VBIOS_PROJECT_INFO NV_GPU_GET_VBIOS_PROJECT_INFO_V1(1) = 0x104 }

nvapi! {
    pub type GPU_GetVbiosProjectInfoFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_GET_VBIOS_PROJECT_INFO) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_GetVbiosProjectInfo` (ID `0xdb66cada`; family `Get`).
    ///
    /// Audit matrix: handler_va `0x1801AA5C0` (Windows 621.40);
    /// accepted_stamps `0x10104`; rm_cmd `undecoded`.
    ///
    /// ABI: `(hPhysicalGpu, pParams)`; exact stamp `0x10104` (V1, 0x104 B);
    /// mismatch returns `NVAPI_INCOMPATIBLE_STRUCT_VERSION (-9)`. Payload is
    /// not decoded (opaque).
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_GetVbiosProjectInfo;
}

// ---------------------------------------------------------------------------
// GPU_GetVirtualizationInfo
// ---------------------------------------------------------------------------

nvstruct! {
    /// V1 layout (0x0C B) for `NvAPI_GPU_GetVirtualizationInfo`; 8-byte
    /// opaque payload after the version stamp (not decoded).
    pub struct NV_GPU_GET_VIRTUALIZATION_INFO_V1 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0x08]>,
    }
}

/// V1 stamp (`version = 1`, size `0x0C`).
pub const NV_GPU_GET_VIRTUALIZATION_INFO_V1_STAMP: u32 = 0x0001_000C;
nvversion! { @=NV_GPU_GET_VIRTUALIZATION_INFO NV_GPU_GET_VIRTUALIZATION_INFO_V1(1) = 0x0C }

nvapi! {
    pub type GPU_GetVirtualizationInfoFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_GET_VIRTUALIZATION_INFO) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_GetVirtualizationInfo` (ID `0x44e022a9`; family `Get`).
    ///
    /// Audit matrix: handler_va `0x1801AB4F0` (Windows 621.40);
    /// accepted_stamps `0x1000C`; rm_cmd `undecoded`.
    ///
    /// ABI: `(hPhysicalGpu, pParams)`; exact stamp `0x1000C` (V1, 0x0C B);
    /// mismatch returns `NVAPI_INCOMPATIBLE_STRUCT_VERSION (-9)`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_GetVirtualizationInfo;
}

// ---------------------------------------------------------------------------
// GPU_GetVoltagesInternal
// ---------------------------------------------------------------------------

nvstruct! {
    /// V1 layout (0x40CC B) for `NvAPI_GPU_GetVoltagesInternal`; the
    /// 0x40C8-byte payload after the version stamp is not decoded (opaque).
    pub struct NV_GPU_GET_VOLTAGES_INTERNAL_V1 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0x40C8]>,
    }
}

/// V1 stamp (`version = 1`, size `0x40CC` = 16588 B).
pub const NV_GPU_GET_VOLTAGES_INTERNAL_V1_STAMP: u32 = 0x0001_40CC;
nvversion! { @=NV_GPU_GET_VOLTAGES_INTERNAL NV_GPU_GET_VOLTAGES_INTERNAL_V1(1) = 0x40CC }

nvapi! {
    pub type GPU_GetVoltagesInternalFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_GET_VOLTAGES_INTERNAL) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_GetVoltagesInternal` (ID `0x1785b492`; family `Get`).
    ///
    /// Audit matrix: handler_va `0x1801CD810` (Windows 621.40);
    /// accepted_stamps `0x140CC`; rm_cmd `undecoded`.
    ///
    /// ABI: `(hPhysicalGpu, pParams)`; exact stamp `0x140CC` (V1, 0x40CC B);
    /// mismatch returns `NVAPI_INCOMPATIBLE_STRUCT_VERSION (-9)`. Payload is
    /// opaque in the audit (not decoded).
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_GetVoltagesInternal;
}

// ---------------------------------------------------------------------------
// GPU_Get_I2C_Ports_Info
// ---------------------------------------------------------------------------

nvstruct! {
    /// V1 layout (0x0C B) for `NvAPI_GPU_Get_I2C_Ports_Info`; 8-byte opaque
    /// payload after the version stamp (not decoded).
    pub struct NV_GPU_GET_I2C_PORTS_INFO_V1 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0x08]>,
    }
}

/// V1 stamp (`version = 1`, size `0x0C`).
pub const NV_GPU_GET_I2C_PORTS_INFO_V1_STAMP: u32 = 0x0001_000C;
nvversion! { @=NV_GPU_GET_I2C_PORTS_INFO NV_GPU_GET_I2C_PORTS_INFO_V1(1) = 0x0C }

nvapi! {
    pub type GPU_Get_I2C_Ports_InfoFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_GET_I2C_PORTS_INFO) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_Get_I2C_Ports_Info` (ID `0x5e4b36c3`; family `Get`).
    ///
    /// Audit matrix: handler_va `0x1801ABD80` (Windows 621.40);
    /// accepted_stamps `0x1000C`; rm_cmd `undecoded`.
    ///
    /// ABI: `(hPhysicalGpu, pParams)`; exact stamp `0x1000C` (V1, 0x0C B);
    /// mismatch returns `NVAPI_INCOMPATIBLE_STRUCT_VERSION (-9)`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_Get_I2C_Ports_Info;
}

// ---------------------------------------------------------------------------
// GPU_HandlePSI
// ---------------------------------------------------------------------------

nvstruct! {
    /// V1 PSI layout (0x18 B) accepted by `NvAPI_GPU_HandlePSI`.
    ///
    /// Helper `0x1801617B0` detects this stamp and copies fields at +4/+8
    /// into an allocated V2 buffer stamped `0x2002C`; the fields are not
    /// otherwise decoded (opaque).
    pub struct NV_GPU_HANDLE_PSI_V1 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0x14]>,
    }
}

nvstruct! {
    /// V2 PSI layout (0x2C B) accepted by `NvAPI_GPU_HandlePSI`; the
    /// helper's converted/native 0x2C-byte entry layout. Payload is opaque.
    pub struct NV_GPU_HANDLE_PSI_V2 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0x28]>,
    }
}

/// V1 stamp (`version = 1`, size `0x18`).
pub const NV_GPU_HANDLE_PSI_V1_STAMP: u32 = 0x0001_0018;
/// V2 stamp (`version = 2`, size `0x2C`).
pub const NV_GPU_HANDLE_PSI_V2_STAMP: u32 = 0x0002_002C;

nvversion! { @NV_GPU_HANDLE_PSI_V1(1) = 0x18 }
nvversion! { @=NV_GPU_HANDLE_PSI NV_GPU_HANDLE_PSI_V2(2) = 0x2C }

nvapi! {
    pub type GPU_HandlePSIFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_HANDLE_PSI) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_HandlePSI` (ID `0x83ef3a6d`; family `GPU`).
    ///
    /// Audit matrix: handler_va `0x1801AC610` (Windows 621.40);
    /// accepted_stamps `0x10018|0x2002C`; rm_cmd `undecoded`.
    ///
    /// ABI: `(hPhysicalGpu, pParams)`. Handler calls helper `0x1801617B0`,
    /// which passes a `0x2002C` caller buffer through directly and converts a
    /// `0x10018` (V1, 0x18 B) caller buffer into an allocated V2 buffer
    /// stamped `0x2002C`; the handler accepts exactly `0x10018` or `0x2002C`
    /// and returns `NVAPI_INCOMPATIBLE_STRUCT_VERSION (-9)` otherwise. Default
    /// [`NV_GPU_HANDLE_PSI`] = V2 (`0x2002C`).
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_HandlePSI;
}

// ---------------------------------------------------------------------------
// GPU_NneNneDescInference / DescsGetInfo / LayersGetInfo / VarsGetInfo
// ---------------------------------------------------------------------------

nvstruct! {
    /// V1 layout (0x6CE8 B) for `NvAPI_GPU_NneNneDescInference`; payload not
    /// decoded (opaque).
    pub struct NV_GPU_NNE_NNE_DESC_INFERENCE_V1 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0x6CE4]>,
    }
}

/// V1 stamp (`version = 7`, size `0x6CE8`; literal `0x76CE8`).
pub const NV_GPU_NNE_NNE_DESC_INFERENCE_V1_STAMP: u32 = 0x0007_6CE8;
nvversion! { @=NV_GPU_NNE_NNE_DESC_INFERENCE NV_GPU_NNE_NNE_DESC_INFERENCE_V1(7) = 0x6CE8 }

nvapi! {
    pub type GPU_NneNneDescInferenceFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_NNE_NNE_DESC_INFERENCE) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_NneNneDescInference` (ID `0x4c347c5f`; family `GPU`).
    ///
    /// Audit matrix: handler_va `0x1802C3DA0` (Windows 621.40);
    /// accepted_stamps `0x76CE8`; rm_cmd `undecoded`.
    ///
    /// ABI: `(hPhysicalGpu, pParams)`; helper `0x1802C2980` and the handler
    /// validate exact stamp `0x76CE8` (version 7, size 0x6CE8 B), returning
    /// `NVAPI_INCOMPATIBLE_STRUCT_VERSION (-9)` on mismatch and
    /// `NVAPI_INVALID_POINTER (-14)` for a null pointer. Payload is opaque
    /// (not decoded).
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_NneNneDescInference;
}

nvstruct! {
    /// V1 layout (0x39C4 B) for `NvAPI_GPU_NneNneDescsGetInfo`; payload not
    /// decoded (opaque).
    pub struct NV_GPU_NNE_NNE_DESCS_GET_INFO_V1 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0x39C0]>,
    }
}

/// V1 stamp (`version = 1`, size `0x39C4`; literal `0x139C4`).
pub const NV_GPU_NNE_NNE_DESCS_GET_INFO_V1_STAMP: u32 = 0x0001_39C4;
nvversion! { @=NV_GPU_NNE_NNE_DESCS_GET_INFO NV_GPU_NNE_NNE_DESCS_GET_INFO_V1(1) = 0x39C4 }

nvapi! {
    pub type GPU_NneNneDescsGetInfoFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_NNE_NNE_DESCS_GET_INFO) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_NneNneDescsGetInfo` (ID `0xcc86d85c`; family `GPU`).
    ///
    /// Audit matrix: handler_va `0x1802C44C0` (Windows 621.40);
    /// accepted_stamps `0x139C4`; rm_cmd `undecoded`.
    ///
    /// ABI: `(hPhysicalGpu, pParams)`; strict exact stamp validation `0x139C4`
    /// (version 1, size 0x39C4 B) repeated through the handler, returning
    /// `NVAPI_INCOMPATIBLE_STRUCT_VERSION (-9)` on mismatch and
    /// `NVAPI_INVALID_POINTER (-14)` for null. Payload is opaque (not decoded).
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_NneNneDescsGetInfo;
}

nvstruct! {
    /// V1 layout (0x6FF8 B) for `NvAPI_GPU_NneNneLayersGetInfo`; payload not
    /// decoded (opaque).
    pub struct NV_GPU_NNE_NNE_LAYERS_GET_INFO_V1 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0x6FF4]>,
    }
}

/// V1 stamp (`version = 3`, size `0x6FF8`; literal `0x36FF8`).
pub const NV_GPU_NNE_NNE_LAYERS_GET_INFO_V1_STAMP: u32 = 0x0003_6FF8;
nvversion! { @=NV_GPU_NNE_NNE_LAYERS_GET_INFO NV_GPU_NNE_NNE_LAYERS_GET_INFO_V1(3) = 0x6FF8 }

nvapi! {
    pub type GPU_NneNneLayersGetInfoFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_NNE_NNE_LAYERS_GET_INFO) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_NneNneLayersGetInfo` (ID `0x3c33fcea`; family `GPU`).
    ///
    /// Audit matrix: handler_va `0x1802C4FC0` (Windows 621.40);
    /// accepted_stamps `0x36FF8`; rm_cmd `undecoded`.
    ///
    /// ABI: `(hPhysicalGpu, pParams)`; strict exact stamp validation `0x36FF8`
    /// (version 3, size 0x6FF8 B), returning
    /// `NVAPI_INCOMPATIBLE_STRUCT_VERSION (-9)` on mismatch. Payload is opaque
    /// (not decoded).
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_NneNneLayersGetInfo;
}

nvstruct! {
    /// V1 layout (0x8884 B) for `NvAPI_GPU_NneNneVarsGetInfo`; payload not
    /// decoded (opaque).
    pub struct NV_GPU_NNE_NNE_VARS_GET_INFO_V1 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0x8880]>,
    }
}

/// V1 stamp (`version = 1`, size `0x8884`; literal `0x18884`).
pub const NV_GPU_NNE_NNE_VARS_GET_INFO_V1_STAMP: u32 = 0x0001_8884;
nvversion! { @=NV_GPU_NNE_NNE_VARS_GET_INFO NV_GPU_NNE_NNE_VARS_GET_INFO_V1(1) = 0x8884 }

nvapi! {
    pub type GPU_NneNneVarsGetInfoFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_NNE_NNE_VARS_GET_INFO) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_NneNneVarsGetInfo` (ID `0xdda13f96`; family `GPU`).
    ///
    /// Audit matrix: handler_va `0x1802C5880` (Windows 621.40);
    /// accepted_stamps `0x18884`; rm_cmd `undecoded`.
    ///
    /// ABI: `(hPhysicalGpu, pParams)`; strict exact stamp validation `0x18884`
    /// (version 1, size 0x8884 B), returning
    /// `NVAPI_INCOMPATIBLE_STRUCT_VERSION (-9)` on mismatch. Payload is opaque
    /// (not decoded).
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_NneNneVarsGetInfo;
}

// ---------------------------------------------------------------------------
// GPU_SetPCIELtrInfo (reuses NV_GPU_PCIE_LTR_INFO_V1)
// ---------------------------------------------------------------------------

/// Set-side accepted stamp, identical to
/// [`crate::gpu::NV_GPU_PCIE_LTR_INFO_V1_STAMP`] (`version = 1`, size `0x10`).
pub const NV_GPU_SET_PCIELTR_INFO_V1_STAMP: u32 = 0x0001_0010;

nvapi! {
    pub type GPU_SetPCIELtrInfoFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut crate::gpu::NV_GPU_PCIE_LTR_INFO_V1) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_SetPCIELtrInfo` (ID `0xa104ad45`; family `Set`).
    ///
    /// Audit matrix: handler_va `0x1801B4B60` (Windows 621.40);
    /// accepted_stamps `0x10010`; rm_cmd `undecoded`.
    ///
    /// ABI: `(hPhysicalGpu, pParams)`; the handler loads the caller struct
    /// pointer from `rdx` and requires exact stamp `0x10010` at +0
    /// ([`crate::gpu::NV_GPU_PCIE_LTR_INFO_V1_STAMP`]), returning
    /// `NVAPI_INCOMPATIBLE_STRUCT_VERSION (-9)` on mismatch. This wrapper is
    /// wired to the shared [`crate::gpu::NV_GPU_PCIE_LTR_INFO_V1`] wire struct
    /// (16 B, same layout as the Get sibling). Mutating entry point: raw only,
    /// no safe write contract is provided.
    pub unsafe fn NvAPI_GPU_SetPCIELtrInfo;
}

// ---------------------------------------------------------------------------
// SYS_GetCpuInfo
// ---------------------------------------------------------------------------

nvstruct! {
    /// V1 CPU-info layout (0x64 B) for `NvAPI_SYS_GetCpuInfo`.
    ///
    /// Handler `0x18037E370` fills four u64s from +4, a 52-byte CPU string
    /// starting at +0x24/+0x28 (stamp-dependent), and (for the 0x200C4 tier)
    /// extra fields at +0x68/+0x6C/+0x70. Because the field offsets are not
    /// fully proven per stamp, the payload stays opaque.
    pub struct NV_SYS_CPU_INFO_V1 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0x60]>,
    }
}

nvstruct! {
    /// V2 CPU-info layout (0x68 B); opaque payload (partial layout, see V1).
    pub struct NV_SYS_CPU_INFO_V2 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0x64]>,
    }
}

nvstruct! {
    /// V3 CPU-info layout (0xC4 = 196 B); extends V2 with fields written at
    /// +0x68/+0x6C/+0x70. Its stamp encodes version 2 + size 0xC4 (literal
    /// `0x200C4`), so `Default`/`StructVersion` are implemented manually
    /// instead of via `nvversion!`.
    pub struct NV_SYS_CPU_INFO_V3 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0xC0]>,
    }
}

impl Default for NV_SYS_CPU_INFO_V3 {
    fn default() -> Self {
        Self {
            version: NvVersion::with_version(NV_SYS_CPU_INFO_V3_STAMP),
            payload: Array::default(),
        }
    }
}

impl crate::nvapi::StructVersion<3> for NV_SYS_CPU_INFO_V3 {
    const NVAPI_VERSION: NvVersion = NvVersion::with_version(NV_SYS_CPU_INFO_V3_STAMP);
}

/// V1 stamp (`version = 1`, size `0x64` = 100 B).
pub const NV_SYS_CPU_INFO_V1_STAMP: u32 = 0x0001_0064;
/// V2 stamp (`version = 2`, size `0x68` = 104 B).
pub const NV_SYS_CPU_INFO_V2_STAMP: u32 = 0x0002_0068;
/// V3/compatibility stamp (`version = 2`, size `0xC4` = 196 B; literal
/// `0x200C4`). This is the preferred newest/default tier.
pub const NV_SYS_CPU_INFO_V3_STAMP: u32 = 0x0002_00C4;

nvversion! { @NV_SYS_CPU_INFO_V1(1) = 0x64 }
nvversion! { @NV_SYS_CPU_INFO_V2(2) = 0x68 }

/// Default alias for `NvAPI_SYS_GetCpuInfo`: preferred V3 (196 B) tier.
pub type NV_SYS_CPU_INFO = NV_SYS_CPU_INFO_V3;

nvapi! {
    pub type SYS_GetCpuInfoFn = extern "C" fn(pCpuInfo: *mut NV_SYS_CPU_INFO) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_SYS_GetCpuInfo` (ID `0x29fbc5ea`; family `SYS_`).
    ///
    /// Audit matrix: handler_va `0x18037E370` (Windows 621.40);
    /// accepted_stamps `0x10064|0x20068|0x200C4`; rm_cmd `undecoded`.
    ///
    /// ABI (621.40 handler `0x18037E370`): single versioned-struct pointer in
    /// `rcx`; no GPU handle. Accepted stamps: `0x10064` (V1, 0x64 B),
    /// `0x20068` (V2, 0x68 B) and `0x200C4` (196 B tier; stamp encodes version
    /// 2 + size 0xC4 — modeled as [`NV_SYS_CPU_INFO_V3`] with manual stamp).
    /// The handler fills four u64s from +4, a 52-byte CPU string near +0x24/
    /// +0x28 depending on stamp, and extra fields at +0x68/+0x6C/+0x70 for the
    /// 196 B tier; payload stays opaque (partial layout). Mismatch returns
    /// `NVAPI_INCOMPATIBLE_STRUCT_VERSION (-9)`. Default
    /// [`NV_SYS_CPU_INFO`] writes `0x200C4`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `pCpuInfo` is valid and carries an accepted stamp. No safe write
    /// contract is provided.
    pub unsafe fn NvAPI_SYS_GetCpuInfo;
}

// ---------------------------------------------------------------------------
// SYS_GetPowerStatus
// ---------------------------------------------------------------------------

nvstruct! {
    /// V1 entry layout (12 B) for the array referenced by
    /// [`NV_SYS_POWER_STATUS_V1`].
    ///
    /// Each entry must carry stamp `0x1000C` at +0; the handler rewrites byte
    /// +4 and dword +8 from RM control 0x99.
    pub struct NV_SYS_POWER_STATUS_ENTRY_V1 {
        pub version: NvVersion,
        pub outputByte: u8,
        pub padding0: Array<[u8; 0x03]>,
        pub outputDword: u32,
    }
}

nvstruct! {
    /// V1 outer layout (0x18 B) for `NvAPI_SYS_GetPowerStatus`.
    ///
    /// Version/stamp at +0 (`0x10018`), array pointer at +8, count at +0x10.
    /// +4/+0x14 are unproven padding. Raw pointer field requires
    /// `#[nv_unchecked]`.
    #[nv_unchecked]
    pub struct NV_SYS_POWER_STATUS_V1 {
        pub version: NvVersion,
        pub padding0: u32,
        pub pEntries: *mut NV_SYS_POWER_STATUS_ENTRY,
        pub entryCount: u32,
        pub padding1: u32,
    }
}

/// Outer V1 stamp (`version = 1`, size `0x18`).
pub const NV_SYS_POWER_STATUS_V1_STAMP: u32 = 0x0001_0018;
/// Entry V1 stamp (`version = 1`, size `0x0C`).
pub const NV_SYS_POWER_STATUS_ENTRY_V1_STAMP: u32 = 0x0001_000C;

nvversion! { @=NV_SYS_POWER_STATUS_ENTRY NV_SYS_POWER_STATUS_ENTRY_V1(1) = 0x0C }
nvversion! { @=NV_SYS_POWER_STATUS NV_SYS_POWER_STATUS_V1(1) = 0x18 }

nvapi! {
    pub type SYS_GetPowerStatusFn = extern "C" fn(pPowerStatus: *mut NV_SYS_POWER_STATUS) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_SYS_GetPowerStatus` (ID `0x45ba381b`; family `SYS_`).
    ///
    /// Audit matrix: handler_va `0x180382670` (Windows 621.40);
    /// accepted_stamps `0x10018|0x1000C`; rm_cmd `undecoded`.
    ///
    /// ABI (621.40 handler `0x180382670`): single versioned-struct pointer in
    /// `rcx`; no GPU handle. Outer stamp must be `0x10018` (V1, 0x18 B) with
    /// an array pointer at +8 and count at +0x10; each 12-byte entry must
    /// carry stamp `0x1000C` (V1, 0x0C B) with byte +4 and dword +8 rewritten
    /// from RM control `0x99`. Mismatch returns
    /// `NVAPI_INCOMPATIBLE_STRUCT_VERSION (-9)`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `pPowerStatus` points to a valid outer struct and entry array. No safe
    /// write contract is provided.
    pub unsafe fn NvAPI_SYS_GetPowerStatus;
}

// ---------------------------------------------------------------------------
// SYS_GetVGXInfo
// ---------------------------------------------------------------------------

nvstruct! {
    /// V1 layout (0x50C = 1292 B) for `NvAPI_SYS_GetVGXInfo`.
    ///
    /// Handler copies five 256-byte strings at +0x04, +0x104, +0x204, +0x304
    /// and +0x404 and a trailing 8-byte value at +0x504. The trailing value is
    /// modeled as opaque bytes to preserve its 4-byte-aligned +0x504 offset.
    pub struct NV_SYS_VGX_INFO_V1 {
        pub version: NvVersion,
        pub string0: Array<[u8; 0x100]>,
        pub string1: Array<[u8; 0x100]>,
        pub string2: Array<[u8; 0x100]>,
        pub string3: Array<[u8; 0x100]>,
        pub string4: Array<[u8; 0x100]>,
        pub trailing: Array<[u8; 0x08]>,
    }
}

/// V1 stamp (`version = 1`, size `0x50C` = 1292 B).
pub const NV_SYS_VGX_INFO_V1_STAMP: u32 = 0x0001_050C;
nvversion! { @=NV_SYS_VGX_INFO NV_SYS_VGX_INFO_V1(1) = 0x50C }

nvapi! {
    pub type SYS_GetVGXInfoFn = extern "C" fn(pVgxInfo: *mut NV_SYS_VGX_INFO) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_SYS_GetVGXInfo` (ID `0x0dec64e5`; family `SYS_`).
    ///
    /// Audit matrix: handler_va `0x180382E50` (Windows 621.40);
    /// accepted_stamps `0x1050C`; rm_cmd `undecoded`.
    ///
    /// ABI (621.40 handler `0x180382E50`): single versioned-struct pointer in
    /// `rcx`; no GPU handle. Stamp must be `0x1050C` (V1, 0x50C B); the
    /// handler copies five 256-byte strings at +0x04/+0x104/+0x204/+0x304/
    /// +0x404 and a trailing 8-byte value at +0x504. Mismatch returns
    /// `NVAPI_INCOMPATIBLE_STRUCT_VERSION (-9)`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `pVgxInfo` is valid and carries the accepted stamp. No safe write
    /// contract is provided.
    pub unsafe fn NvAPI_SYS_GetVGXInfo;
}

// ---------------------------------------------------------------------------
// SYS_SpbBatchControl
// ---------------------------------------------------------------------------

nvstruct! {
    /// One 12-byte opaque entry in [`NV_SYS_SPB_BATCH_CONTROL_V1`].
    pub struct NV_SYS_SPB_BATCH_ENTRY_V1 {
        pub payload: Array<[u8; 0x0C]>,
    }
}

nvstruct! {
    /// V1 batch layout (0xCC = 204 B) for `NvAPI_SYS_SpbBatchControl`.
    ///
    /// Version/stamp at +0 (`0x100CC`), count at +4 (must be <= 0x10), 12-byte
    /// entries of up to 16 entries starting at +0xC; +8..+0xC is unproven
    /// padding.
    pub struct NV_SYS_SPB_BATCH_CONTROL_V1 {
        pub version: NvVersion,
        pub count: u32,
        pub padding0: u32,
        pub entries: Array<[NV_SYS_SPB_BATCH_ENTRY_V1; 0x10]>,
    }
}

/// V1 stamp (`version = 1`, size `0xCC` = 204 B).
pub const NV_SYS_SPB_BATCH_CONTROL_V1_STAMP: u32 = 0x0001_00CC;
nvversion! { @=NV_SYS_SPB_BATCH_CONTROL NV_SYS_SPB_BATCH_CONTROL_V1(1) = 0xCC }

nvapi! {
    pub type SYS_SpbBatchControlFn = extern "C" fn(pBatch: *mut NV_SYS_SPB_BATCH_CONTROL) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_SYS_SpbBatchControl` (ID `0xc073cb58`; family `SYS_`).
    ///
    /// Audit matrix: handler_va `0x1803864C0` (Windows 621.40);
    /// accepted_stamps `0x100CC`; rm_cmd `undecoded`.
    ///
    /// ABI (621.40 handler `0x1803864C0`): single versioned-struct pointer in
    /// `rcx`; no GPU handle. Stamp must be `0x100CC` (V1, 0xCC B); count at
    /// +4 must be <= `0x10` and 12-byte entries start at +0xC. Control/action
    /// entry point: raw only, not exposed as a safe API. Mismatch returns
    /// `NVAPI_INCOMPATIBLE_STRUCT_VERSION (-9)`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `pBatch` is valid and carries the accepted stamp. No safe write
    /// contract is provided.
    pub unsafe fn NvAPI_SYS_SpbBatchControl;
}

#[cfg(test)]
mod misc_layout_tests {
    use super::*;
    use crate::gpu::NV_GPU_PCIE_LTR_INFO_V1;
    use crate::gpu::ecc::NV_GPU_ECC_ERROR_INFO;
    use crate::nvapi::StructVersion;
    use crate::status::NvAPI_Status;
    use core::mem::{offset_of, size_of};

    #[test]
    fn simple_8_to_16_byte_gpu_request_structs() {
        assert_eq!(size_of::<NV_GPU_CLEAR_PCIELINK_ERROR_INFO_V1>(), 0x0C);
        assert_eq!(offset_of!(NV_GPU_CLEAR_PCIELINK_ERROR_INFO_V1, version), 0);
        assert_eq!(offset_of!(NV_GPU_CLEAR_PCIELINK_ERROR_INFO_V1, payload), 4);
        assert_eq!(size_of::<NV_GPU_CLEAR_PCIELINK_ERROR_INFO_V2>(), 0x10);
        assert_eq!(offset_of!(NV_GPU_CLEAR_PCIELINK_ERROR_INFO_V2, extra), 0x0C);
        assert_eq!(size_of::<NV_GPU_CLEAR_PCIELINK_ERROR_INFO>(), 0x10);
        assert_eq!(NV_GPU_CLEAR_PCIELINK_ERROR_INFO_V1_STAMP, 0x0001_000C);
        assert_eq!(NV_GPU_CLEAR_PCIELINK_ERROR_INFO_V2_STAMP, 0x0002_0010);
        assert_eq!(
            NV_GPU_CLEAR_PCIELINK_ERROR_INFO::default().version.data,
            0x0002_0010
        );

        assert_eq!(size_of::<NV_GPU_CONTROL_ASPM>(), 0x08);
        assert_eq!(NV_GPU_CONTROL_ASPM::default().version.data, 0x10008);
        assert_eq!(size_of::<NV_GPU_DISABLE_LICENSED_FEATURE>(), 0x08);
        assert_eq!(
            NV_GPU_DISABLE_LICENSED_FEATURE::default().version.data,
            0x10008
        );
        assert_eq!(size_of::<NV_GPU_FB_PATCH_PBR_FOR_MINING>(), 0x08);
        assert_eq!(size_of::<NV_GPU_FB_SET_READ_LIMIT>(), 0x08);
        assert_eq!(size_of::<NV_GPU_FB_SET_RRD>(), 0x08);
        assert_eq!(size_of::<NV_GPU_FB_SET_WRITE_LIMIT>(), 0x08);
        assert_eq!(
            NV_GPU_FB_PATCH_PBR_FOR_MINING::default().version.data,
            0x10008
        );
        assert_eq!(NV_GPU_FB_SET_READ_LIMIT::default().version.data, 0x10008);
        assert_eq!(NV_GPU_FB_SET_RRD::default().version.data, 0x10008);
        assert_eq!(NV_GPU_FB_SET_WRITE_LIMIT::default().version.data, 0x10008);

        assert_eq!(size_of::<NV_GPU_GET_VR_READY_DATA>(), 0x08);
        assert_eq!(NV_GPU_GET_VR_READY_DATA::default().version.data, 0x10008);
        assert_eq!(size_of::<NV_GPU_GET_VIRTUALIZATION_INFO>(), 0x0C);
        assert_eq!(
            NV_GPU_GET_VIRTUALIZATION_INFO::default().version.data,
            0x1000C
        );
        assert_eq!(size_of::<NV_GPU_GET_I2C_PORTS_INFO>(), 0x0C);
        assert_eq!(NV_GPU_GET_I2C_PORTS_INFO::default().version.data, 0x1000C);
        assert_eq!(size_of::<NV_GPU_GET_INFOROM_DATA>(), 0x14);
        assert_eq!(NV_GPU_GET_INFOROM_DATA::default().version.data, 0x10014);
        assert_eq!(size_of::<NV_GPU_GET_VPR_INFO_DATA>(), 0x40);
        assert_eq!(offset_of!(NV_GPU_GET_VPR_INFO_DATA_V1, field4), 4);
        assert_eq!(NV_GPU_GET_VPR_INFO_DATA::default().version.data, 0x10040);
    }

    #[test]
    fn gpu_gpio_and_get_info_structs() {
        assert_eq!(size_of::<NV_GPU_GPIO_QUERY_LEGAL_PINS>(), 0x88);
        assert_eq!(
            NV_GPU_GPIO_QUERY_LEGAL_PINS::default().version.data,
            0x10088
        );
        assert_eq!(size_of::<NV_GPU_GPIO_WRITE_TO_PIN>(), 0x10);
        assert_eq!(NV_GPU_GPIO_WRITE_TO_PIN::default().version.data, 0x10010);

        assert_eq!(size_of::<NV_GPU_GET_DEEP_IDLE_STATISTICS>(), 0x28);
        assert_eq!(
            NV_GPU_GET_DEEP_IDLE_STATISTICS::default().version.data,
            0x10028
        );
        assert_eq!(
            size_of::<NV_GPU_GET_FRAMEBUFFER_CALIBRATION_LOCK_FAILURES>(),
            0x18
        );
        assert_eq!(
            NV_GPU_GET_FRAMEBUFFER_CALIBRATION_LOCK_FAILURES::default()
                .version
                .data,
            0x10018
        );
        assert_eq!(size_of::<NV_GPU_GET_GCX_WAKEUP_REASON_INFO>(), 0x28);
        assert_eq!(
            offset_of!(NV_GPU_GET_GCX_WAKEUP_REASON_INFO_V1, selector),
            4
        );
        assert_eq!(
            NV_GPU_GET_GCX_WAKEUP_REASON_INFO::default().version.data,
            0x10028
        );
        assert_eq!(size_of::<NV_GPU_GET_HDCP_SUPPORT_STATUS>(), 0x10);
        assert_eq!(offset_of!(NV_GPU_GET_HDCP_SUPPORT_STATUS_V1, status0), 4);
        assert_eq!(offset_of!(NV_GPU_GET_HDCP_SUPPORT_STATUS_V1, status1), 8);
        assert_eq!(offset_of!(NV_GPU_GET_HDCP_SUPPORT_STATUS_V1, status2), 0x0C);
        assert_eq!(
            NV_GPU_GET_HDCP_SUPPORT_STATUS::default().version.data,
            0x10010
        );
        assert_eq!(size_of::<NV_GPU_GET_MANUFACTURING_INFO>(), 0x18);
        assert_eq!(offset_of!(NV_GPU_GET_MANUFACTURING_INFO_V1, value0), 8);
        assert_eq!(offset_of!(NV_GPU_GET_MANUFACTURING_INFO_V1, value1), 0x10);
        assert_eq!(
            NV_GPU_GET_MANUFACTURING_INFO::default().version.data,
            0x10018
        );
        assert_eq!(size_of::<NV_GPU_GET_POST_TIME>(), 0x10);
        assert_eq!(offset_of!(NV_GPU_GET_POST_TIME_V1, timestamp), 8);
        assert_eq!(NV_GPU_GET_POST_TIME::default().version.data, 0x10010);
        assert_eq!(size_of::<NV_GPU_GET_VBIOS_PROJECT_INFO>(), 0x104);
        assert_eq!(
            NV_GPU_GET_VBIOS_PROJECT_INFO::default().version.data,
            0x10104
        );
        assert_eq!(size_of::<NV_GPU_GET_VOLTAGES_INTERNAL>(), 0x40CC);
        assert_eq!(
            NV_GPU_GET_VOLTAGES_INTERNAL::default().version.data,
            0x140CC
        );
    }

    #[test]
    fn licensable_feature_tiers_and_psi_tiers() {
        assert_eq!(size_of::<NV_GPU_GET_LICENSABLE_FEATURES_V1>(), 0x230);
        assert_eq!(size_of::<NV_GPU_GET_LICENSABLE_FEATURES_V2>(), 0x3B0);
        assert_eq!(size_of::<NV_GPU_GET_LICENSABLE_FEATURES_V3>(), 0x3B0);
        assert_eq!(size_of::<NV_GPU_GET_LICENSABLE_FEATURES_V4>(), 0x3E0);
        assert_eq!(size_of::<NV_GPU_GET_LICENSABLE_FEATURES>(), 0x3E0);
        assert_eq!(NV_GPU_GET_LICENSABLE_FEATURES_V1_STAMP, 0x0001_0230);
        assert_eq!(NV_GPU_GET_LICENSABLE_FEATURES_V2_STAMP, 0x0002_03B0);
        assert_eq!(NV_GPU_GET_LICENSABLE_FEATURES_V3_STAMP, 0x0003_03B0);
        assert_eq!(NV_GPU_GET_LICENSABLE_FEATURES_V4_STAMP, 0x0004_03E0);
        assert_eq!(
            <NV_GPU_GET_LICENSABLE_FEATURES_V1 as StructVersion<1>>::NVAPI_VERSION.data,
            0x0001_0230
        );
        assert_eq!(
            <NV_GPU_GET_LICENSABLE_FEATURES_V2 as StructVersion<2>>::NVAPI_VERSION.data,
            0x0002_03B0
        );
        assert_eq!(
            <NV_GPU_GET_LICENSABLE_FEATURES_V3 as StructVersion<3>>::NVAPI_VERSION.data,
            0x0003_03B0
        );
        assert_eq!(
            <NV_GPU_GET_LICENSABLE_FEATURES_V4 as StructVersion<4>>::NVAPI_VERSION.data,
            0x0004_03E0
        );
        assert_eq!(
            NV_GPU_GET_LICENSABLE_FEATURES::default().version.data,
            0x0004_03E0
        );

        assert_eq!(size_of::<NV_GPU_HANDLE_PSI_V1>(), 0x18);
        assert_eq!(size_of::<NV_GPU_HANDLE_PSI_V2>(), 0x2C);
        assert_eq!(size_of::<NV_GPU_HANDLE_PSI>(), 0x2C);
        assert_eq!(NV_GPU_HANDLE_PSI_V1_STAMP, 0x0001_0018);
        assert_eq!(NV_GPU_HANDLE_PSI_V2_STAMP, 0x0002_002C);
        assert_eq!(
            <NV_GPU_HANDLE_PSI_V1 as StructVersion<1>>::NVAPI_VERSION.data,
            0x0001_0018
        );
        assert_eq!(
            <NV_GPU_HANDLE_PSI_V2 as StructVersion<2>>::NVAPI_VERSION.data,
            0x0002_002C
        );
        assert_eq!(NV_GPU_HANDLE_PSI::default().version.data, 0x0002_002C);
    }

    #[test]
    fn p2p_post_and_nne_layouts() {
        assert_eq!(size_of::<NV_GPU_P2P_CAPS_DATA>(), 0x20);
        assert_eq!(offset_of!(NV_GPU_P2P_CAPS_DATA_V1, version), 0);
        assert_eq!(offset_of!(NV_GPU_P2P_CAPS_DATA_V1, input0), 8);
        assert_eq!(offset_of!(NV_GPU_P2P_CAPS_DATA_V1, input1), 0x10);
        assert_eq!(offset_of!(NV_GPU_P2P_CAPS_DATA_V1, outputFlags), 0x18);
        assert_eq!(NV_GPU_P2P_CAPS_DATA_V1_STAMP, 0x0001_0020);
        assert_eq!(NV_GPU_P2P_CAPS_DATA::default().version.data, 0x10020);

        assert_eq!(size_of::<NV_GPU_NNE_NNE_DESC_INFERENCE>(), 0x6CE8);
        assert_eq!(NV_GPU_NNE_NNE_DESC_INFERENCE_V1_STAMP, 0x0007_6CE8);
        assert_eq!(
            <NV_GPU_NNE_NNE_DESC_INFERENCE_V1 as StructVersion<7>>::NVAPI_VERSION.data,
            0x0007_6CE8
        );
        assert_eq!(
            NV_GPU_NNE_NNE_DESC_INFERENCE::default().version.data,
            0x76CE8
        );
        assert_eq!(size_of::<NV_GPU_NNE_NNE_DESCS_GET_INFO>(), 0x39C4);
        assert_eq!(NV_GPU_NNE_NNE_DESCS_GET_INFO_V1_STAMP, 0x0001_39C4);
        assert_eq!(
            NV_GPU_NNE_NNE_DESCS_GET_INFO::default().version.data,
            0x139C4
        );
        assert_eq!(size_of::<NV_GPU_NNE_NNE_LAYERS_GET_INFO>(), 0x6FF8);
        assert_eq!(NV_GPU_NNE_NNE_LAYERS_GET_INFO_V1_STAMP, 0x0003_6FF8);
        assert_eq!(
            NV_GPU_NNE_NNE_LAYERS_GET_INFO::default().version.data,
            0x36FF8
        );
        assert_eq!(size_of::<NV_GPU_NNE_NNE_VARS_GET_INFO>(), 0x8884);
        assert_eq!(NV_GPU_NNE_NNE_VARS_GET_INFO_V1_STAMP, 0x0001_8884);
        assert_eq!(
            NV_GPU_NNE_NNE_VARS_GET_INFO::default().version.data,
            0x18884
        );
    }

    #[test]
    fn sys_cpu_vgx_and_spb_layouts() {
        assert_eq!(size_of::<NV_SYS_CPU_INFO_V1>(), 0x64);
        assert_eq!(size_of::<NV_SYS_CPU_INFO_V2>(), 0x68);
        assert_eq!(size_of::<NV_SYS_CPU_INFO_V3>(), 0xC4);
        assert_eq!(size_of::<NV_SYS_CPU_INFO>(), 0xC4);
        assert_eq!(NV_SYS_CPU_INFO_V1_STAMP, 0x0001_0064);
        assert_eq!(NV_SYS_CPU_INFO_V2_STAMP, 0x0002_0068);
        assert_eq!(NV_SYS_CPU_INFO_V3_STAMP, 0x0002_00C4);
        assert_eq!(
            <NV_SYS_CPU_INFO_V1 as StructVersion<1>>::NVAPI_VERSION.data,
            0x0001_0064
        );
        assert_eq!(
            <NV_SYS_CPU_INFO_V2 as StructVersion<2>>::NVAPI_VERSION.data,
            0x0002_0068
        );
        assert_eq!(
            <NV_SYS_CPU_INFO_V3 as StructVersion<3>>::NVAPI_VERSION.data,
            0x0002_00C4
        );
        assert_eq!(NV_SYS_CPU_INFO_V3::default().version.data, 0x200C4);
        assert_eq!(NV_SYS_CPU_INFO::default().version.data, 0x200C4);

        assert_eq!(size_of::<NV_SYS_POWER_STATUS_ENTRY_V1>(), 0x0C);
        assert_eq!(offset_of!(NV_SYS_POWER_STATUS_ENTRY_V1, version), 0);
        assert_eq!(offset_of!(NV_SYS_POWER_STATUS_ENTRY_V1, outputByte), 4);
        assert_eq!(offset_of!(NV_SYS_POWER_STATUS_ENTRY_V1, outputDword), 8);
        assert_eq!(size_of::<NV_SYS_POWER_STATUS_V1>(), 0x18);
        assert_eq!(offset_of!(NV_SYS_POWER_STATUS_V1, version), 0);
        assert_eq!(offset_of!(NV_SYS_POWER_STATUS_V1, pEntries), 8);
        assert_eq!(offset_of!(NV_SYS_POWER_STATUS_V1, entryCount), 0x10);
        assert_eq!(NV_SYS_POWER_STATUS_V1_STAMP, 0x0001_0018);
        assert_eq!(NV_SYS_POWER_STATUS_ENTRY_V1_STAMP, 0x0001_000C);
        assert_eq!(NV_SYS_POWER_STATUS_ENTRY::default().version.data, 0x1000C);
        assert_eq!(NV_SYS_POWER_STATUS::default().version.data, 0x10018);

        assert_eq!(size_of::<NV_SYS_VGX_INFO_V1>(), 0x50C);
        assert_eq!(offset_of!(NV_SYS_VGX_INFO_V1, version), 0);
        assert_eq!(offset_of!(NV_SYS_VGX_INFO_V1, string0), 0x004);
        assert_eq!(offset_of!(NV_SYS_VGX_INFO_V1, string1), 0x104);
        assert_eq!(offset_of!(NV_SYS_VGX_INFO_V1, string2), 0x204);
        assert_eq!(offset_of!(NV_SYS_VGX_INFO_V1, string3), 0x304);
        assert_eq!(offset_of!(NV_SYS_VGX_INFO_V1, string4), 0x404);
        assert_eq!(offset_of!(NV_SYS_VGX_INFO_V1, trailing), 0x504);
        assert_eq!(NV_SYS_VGX_INFO_V1_STAMP, 0x0001_050C);
        assert_eq!(NV_SYS_VGX_INFO::default().version.data, 0x1050C);

        assert_eq!(size_of::<NV_SYS_SPB_BATCH_ENTRY_V1>(), 0x0C);
        assert_eq!(size_of::<NV_SYS_SPB_BATCH_CONTROL_V1>(), 0xCC);
        assert_eq!(offset_of!(NV_SYS_SPB_BATCH_CONTROL_V1, version), 0);
        assert_eq!(offset_of!(NV_SYS_SPB_BATCH_CONTROL_V1, count), 4);
        assert_eq!(offset_of!(NV_SYS_SPB_BATCH_CONTROL_V1, entries), 0x0C);
        assert_eq!(NV_SYS_SPB_BATCH_CONTROL_V1_STAMP, 0x0001_00CC);
        assert_eq!(NV_SYS_SPB_BATCH_CONTROL::default().version.data, 0x100CC);
    }

    #[test]
    fn reused_structs_and_abi_signatures_compile() {
        // GPU_GetECCErrorInfoEx reuses the existing 0x10028 ECC struct.
        assert_eq!(size_of::<NV_GPU_ECC_ERROR_INFO>(), 0x28);
        assert_eq!(NV_GPU_ECC_ERROR_INFO_EX_V1_STAMP, 0x0001_0028);
        assert_eq!(NV_GPU_ECC_ERROR_INFO::default().version.data, 0x10028);

        extern "C" fn ecc_ex_sig(
            _h: NvPhysicalGpuHandle,
            _selector: u32,
            _params: *mut NV_GPU_ECC_ERROR_INFO,
        ) -> NvAPI_Status {
            0
        }
        let _: GPU_GetECCErrorInfoExFn = ecc_ex_sig;

        // GPU_GetP2PCapsData takes the params struct as its single arg (rcx).
        extern "C" fn p2p_sig(_params: *mut NV_GPU_P2P_CAPS_DATA) -> NvAPI_Status {
            0
        }
        let _: GPU_GetP2PCapsDataFn = p2p_sig;

        // GPU_SetPCIELtrInfo reuses the 0x10010 Get sibling wire struct.
        assert_eq!(size_of::<NV_GPU_PCIE_LTR_INFO_V1>(), 0x10);
        assert_eq!(NV_GPU_SET_PCIELTR_INFO_V1_STAMP, 0x0001_0010);
        assert_eq!(
            NV_GPU_SET_PCIELTR_INFO_V1_STAMP,
            crate::gpu::NV_GPU_PCIE_LTR_INFO_V1_STAMP
        );
        assert_eq!(NV_GPU_PCIE_LTR_INFO_V1::default().version, 0x10010);
    }
}
