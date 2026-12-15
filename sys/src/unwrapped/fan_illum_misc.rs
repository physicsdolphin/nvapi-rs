//! Typed-wrapper implementation group split from `unwrapped.rs` during
//! the raw-version audit remediation batch. Each `nvapi!` block below
//! used to live in `unwrapped.rs`; the group file is owned by one
//! implementation agent so typed structs/stamps/tests can be added
//! without concurrent edits to `unwrapped.rs`.
//!
//! All records in this module are backed by the 621.40 handler disassembly
//! evidence in the raw-version audit (handler VAs cited per wrapper). Where
//! only the version/magic header, total size and a few field offsets are
//! proven, the remaining payload is modeled as an opaque `Array<[u8; N]>` and
//! documented as not fully decoded. Multi-tier APIs alias the newest accepted
//! tier as the default wrapper parameter type; callers that need a legacy
//! tier cast the pointer to the explicit `_V1`/`_V2` struct.

use crate::prelude_::*;

// ---------------------------------------------------------------------------
// DIAG family
// ---------------------------------------------------------------------------

/// Accepted version stamp for `NvAPI_DIAG_GetEDCInfo` (`0x10020`, V1, 32 B).
pub const NV_DIAG_EDC_INFO_V1_STAMP: u32 = 0x0001_0020;

nvstruct! {
    /// `NvAPI_DIAG_GetEDCInfo` V1 parameter struct (32 B).
    ///
    /// 621.40 handler `0x1803E5230` requires stamp `0x10020` at `+0` and
    /// rejects other stamps with `NVAPI_INCOMPATIBLE_STRUCT_VERSION` (-9);
    /// a NULL pointer returns `NVAPI_INVALID_POINTER` (-14). Only the header
    /// stamp and total size are proven by the audit; the 28-byte payload is
    /// opaque and not decoded.
    pub struct NV_DIAG_EDC_INFO_V1 {
        /// Structure version/stamp; use [`NV_DIAG_EDC_INFO_V1_STAMP`].
        pub version: NvVersion,
        /// Opaque payload (28 B); not decoded.
        pub payload: Array<[u8; 28]>,
    }
}

nvversion! { @=NV_DIAG_EDC_INFO NV_DIAG_EDC_INFO_V1(1) = 32 }

nvapi! {
    pub type DIAG_GetEDCInfoFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pInfo: *mut NV_DIAG_EDC_INFO, selector: u32) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_DIAG_GetEDCInfo` (ID `0x8afd39c0`; family `DIAG`).
    ///
    /// 621.40 handler `0x1803E5230` (355.4 GA shim handler `0x7c630` in the
    /// older 620.73.04 map): `(hPhysicalGpu, pInfo, selector)`; `pInfo` stamp
    /// must be `0x10020` (`NV_DIAG_EDC_INFO_V1_STAMP`, V1, 32 B) at `+0`,
    /// otherwise -9; NULL pInfo returns -14. Layout confidence: header stamp
    /// and size proven; payload opaque. The third scalar is packed next to
    /// the handle into an RM control `0xc5` request (40 B internal); its
    /// meaning is unverified.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_DIAG_GetEDCInfo;
}

/// Accepted version stamp for `NvAPI_DIAG_GetRcErrorData` (`0x1000C`, V1, 12 B).
pub const NV_DIAG_RC_ERROR_DATA_V1_STAMP: u32 = 0x0001_000C;

nvstruct! {
    /// `NvAPI_DIAG_GetRcErrorData` V1 parameter struct (12 B).
    ///
    /// 621.40 handler `0x1803E5610` requires stamp `0x1000C` at `+0`
    /// (mismatch returns -9). The 620/621 shim documents dword `+4` as a bit
    /// selector and dword `+8` as the output error data written from the RM
    /// reply; the audit re-proved the stamp gate and 12-byte size.
    pub struct NV_DIAG_RC_ERROR_DATA_V1 {
        /// Structure version/stamp; use [`NV_DIAG_RC_ERROR_DATA_V1_STAMP`].
        pub version: NvVersion,
        /// Input bit selector at `+4`.
        pub bit_selector: u32,
        /// Output error data at `+8` (written from the RM reply).
        pub error_data: u32,
    }
}

nvversion! { @=NV_DIAG_RC_ERROR_DATA NV_DIAG_RC_ERROR_DATA_V1(1) = 12 }

nvapi! {
    pub type DIAG_GetRcErrorDataFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pInfo: *mut NV_DIAG_RC_ERROR_DATA) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_DIAG_GetRcErrorData` (ID `0x9a60640c`; family `DIAG`).
    ///
    /// 621.40 handler `0x1803E5610` (620.73.04 shim handler `0x7c560`):
    /// `(hPhysicalGpu, pInfo)`; `pInfo` stamp must be `0x1000C`
    /// (`NV_DIAG_RC_ERROR_DATA_V1_STAMP`, V1, 12 B) at `+0`; mismatch returns
    /// -9. Dword `+4` carries a bit selector and output dword `+8` is written
    /// from the RM reply.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_DIAG_GetRcErrorData;
}

/// Accepted version stamp for `NvAPI_Diag_GetDiagnosticData` (`0x10078`, V1, 120 B).
pub const NV_DIAG_DIAGNOSTIC_DATA_V1_STAMP: u32 = 0x0001_0078;

nvstruct! {
    /// `NvAPI_Diag_GetDiagnosticData` V1 parameter struct (120 B).
    ///
    /// 621.40 handler `0x1803E5B90`:
    /// - `+0x00` stamp, must be `0x10078`;
    /// - `+0x04` mode, must be `1` (checked after the stamp gate);
    /// - `+0x08` size/status dword;
    /// - `+0x10` output buffer pointer (stored as `usize`; cast to `*mut u8`
    ///   at the call site, as zerocopy does not implement `FromBytes` for raw
    ///   pointers).
    /// The handler copies 0x504 bytes into the pointed-to buffer. Bytes
    /// `+0x18..+0x78` are opaque (not decoded).
    pub struct NV_DIAG_DIAGNOSTIC_DATA_V1 {
        /// Structure version/stamp; use [`NV_DIAG_DIAGNOSTIC_DATA_V1_STAMP`].
        pub version: NvVersion,
        /// Mode dword at `+4`; handler requires `1`.
        pub mode: u32,
        /// Size/status dword at `+8`.
        pub size: u32,
        /// Alignment pad at `+0x0C` before the pointer at `+0x10`.
        pub padding: Padding<[u32; 1]>,
        /// Output buffer pointer at `+0x10`, stored as `usize`; cast to
        /// `*mut u8` at the call site.
        pub buffer: usize,
        /// Opaque payload (`+0x18..+0x78`, 96 B); not decoded.
        pub payload: Array<[u8; 96]>,
    }
}

nvversion! { @=NV_DIAG_DIAGNOSTIC_DATA NV_DIAG_DIAGNOSTIC_DATA_V1(1) = 120 }

nvapi! {
    pub type Diag_GetDiagnosticDataFn = extern "C" fn(pData: *mut NV_DIAG_DIAGNOSTIC_DATA) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Diag_GetDiagnosticData` (ID `0x3c2e04e9`; family `Diag_`).
    ///
    /// 621.40 handler `0x1803E5B90` (620.73.04 shim handler `0x7c2d0`):
    /// single parameter, a versioned struct pointer (`pData` in `rcx`). Stamp
    /// must be `0x10078` (`NV_DIAG_DIAGNOSTIC_DATA_V1_STAMP`, V1, 120 B) at
    /// `+0`; `+4` must be `1`; `+0x10` carries the output buffer pointer and
    /// `+8` the size/status dword; the handler copies 0x504 bytes into the
    /// buffer. No GPU handle parameter in this entry point.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Diag_GetDiagnosticData;
}

/// Accepted V1 version stamp for `NvAPI_Diag_GetGC6DebugInfo` (`0x10008`, 8 B).
pub const NV_DIAG_GC6_DEBUG_INFO_V1_STAMP: u32 = 0x0001_0008;
/// Accepted V2 version stamp for `NvAPI_Diag_GetGC6DebugInfo` (`0x2000C`, 12 B).
pub const NV_DIAG_GC6_DEBUG_INFO_V2_STAMP: u32 = 0x0002_000C;

nvstruct! {
    /// `NvAPI_Diag_GetGC6DebugInfo` V1 parameter struct (8 B).
    ///
    /// 621.40 handler `0x1803E5D50` accepts stamp `0x10008` at `+0`; the
    /// 4-byte payload after the header is opaque.
    pub struct NV_DIAG_GC6_DEBUG_INFO_V1 {
        /// Structure version/stamp; use [`NV_DIAG_GC6_DEBUG_INFO_V1_STAMP`].
        pub version: NvVersion,
        /// Opaque payload (4 B); not decoded.
        pub payload: Array<[u8; 4]>,
    }
}

nvstruct! {
    /// `NvAPI_Diag_GetGC6DebugInfo` V2 parameter struct (12 B).
    ///
    /// 621.40 handler `0x1803E5D50` accepts stamp `0x2000C` at `+0` and, only
    /// on this V2 branch, writes an extra output dword at `+8` (`+4..+8` is
    /// opaque).
    pub struct NV_DIAG_GC6_DEBUG_INFO_V2 {
        /// Structure version/stamp; use [`NV_DIAG_GC6_DEBUG_INFO_V2_STAMP`].
        pub version: NvVersion,
        /// Opaque field at `+4` (4 B); not decoded.
        pub payload: Array<[u8; 4]>,
        /// Extra V2 output dword written at `+8` (V1 branch does not write it).
        pub extra_output: u32,
    }
}

nvversion! { NV_DIAG_GC6_DEBUG_INFO_V1(1) = 8 }
nvversion! { @=NV_DIAG_GC6_DEBUG_INFO NV_DIAG_GC6_DEBUG_INFO_V2(2) = 12 }

nvapi! {
    pub type Diag_GetGC6DebugInfoFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pInfo: *mut NV_DIAG_GC6_DEBUG_INFO) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Diag_GetGC6DebugInfo` (ID `0x7bf85571`; family `Diag_`).
    ///
    /// 621.40 handler `0x1803E5D50` (620.73.04 shim handler `0x7c140`):
    /// `(hPhysicalGpu, pInfo)`; accepted stamps `0x10008`
    /// (`NV_DIAG_GC6_DEBUG_INFO_V1_STAMP`, V1, 8 B) and `0x2000C`
    /// (`NV_DIAG_GC6_DEBUG_INFO_V2_STAMP`, V2, 12 B); other stamps return -9.
    /// The V2 branch writes an extra output dword at `+8`. The type alias
    /// [`NV_DIAG_GC6_DEBUG_INFO`] pins the preferred V2 layout. RM control
    /// `0x9c` (20 B internal). Live GB10: status 0 with zero flags.
    ///
    /// Reference comments:
    /// `NvAPI_Diag_GetGC6DebugInfo` — aggregator sub-call (used by pollCtac @0x14002c990)
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Diag_GetGC6DebugInfo;
}

/// Accepted version stamp for `NvAPI_Diag_GetInternalThermalSensorInfo`
/// (`0x10014`, V1, 20 B).
pub const NV_DIAG_INTERNAL_THERMAL_SENSOR_INFO_V1_STAMP: u32 = 0x0001_0014;

nvstruct! {
    /// `NvAPI_Diag_GetInternalThermalSensorInfo` V1 parameter struct (20 B).
    ///
    /// 621.40 handler `0x1803E61B0` requires stamp `0x10014` at `+0`; only
    /// this stamp is accepted. The stamp's low 16 bits encode 20 bytes (the
    /// earlier wrapper note of 28 B was stale). Payload after the header is
    /// opaque.
    pub struct NV_DIAG_INTERNAL_THERMAL_SENSOR_INFO_V1 {
        /// Structure version/stamp; use
        /// [`NV_DIAG_INTERNAL_THERMAL_SENSOR_INFO_V1_STAMP`].
        pub version: NvVersion,
        /// Opaque payload (16 B); not decoded.
        pub payload: Array<[u8; 16]>,
    }
}

nvversion! { @=NV_DIAG_INTERNAL_THERMAL_SENSOR_INFO NV_DIAG_INTERNAL_THERMAL_SENSOR_INFO_V1(1) = 20 }

nvapi! {
    pub type Diag_GetInternalThermalSensorInfoFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pInfo: *mut NV_DIAG_INTERNAL_THERMAL_SENSOR_INFO) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Diag_GetInternalThermalSensorInfo` (ID `0x7e2c4b7b`; family `Diag_`).
    ///
    /// 621.40 handler `0x1803E61B0` (620.73.04 shim handler `0x7c360`):
    /// `(hPhysicalGpu, pInfo)`; `pInfo` stamp must be `0x10014`
    /// (`NV_DIAG_INTERNAL_THERMAL_SENSOR_INFO_V1_STAMP`, V1, 20 B) at `+0`;
    /// mismatch returns -9. RM control `0x08` variant with internal selector
    /// 1370. Layout confidence: header stamp and size proven; payload opaque.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Diag_GetInternalThermalSensorInfo;
}

/// Accepted version stamp for `NvAPI_Diag_GetPexCounters` (`0x10050`, V1, 80 B).
pub const NV_DIAG_PEX_COUNTERS_V1_STAMP: u32 = 0x0001_0050;

nvstruct! {
    /// `NvAPI_Diag_GetPexCounters` V1 parameter struct (80 B).
    ///
    /// 621.40 handler `0x1803E6390` requires stamp `0x10050` at `+0`; only
    /// this stamp is accepted. Payload after the header is opaque.
    pub struct NV_DIAG_PEX_COUNTERS_V1 {
        /// Structure version/stamp; use [`NV_DIAG_PEX_COUNTERS_V1_STAMP`].
        pub version: NvVersion,
        /// Opaque payload (76 B); not decoded.
        pub payload: Array<[u8; 76]>,
    }
}

nvversion! { @=NV_DIAG_PEX_COUNTERS NV_DIAG_PEX_COUNTERS_V1(1) = 80 }

nvapi! {
    pub type Diag_GetPexCountersFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pInfo: *mut NV_DIAG_PEX_COUNTERS) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Diag_GetPexCounters` (ID `0xcbe4d53c`; family `Diag_`).
    ///
    /// 621.40 handler `0x1803E6390` (620.73.04 shim handler `0x7c7b0`):
    /// `(hPhysicalGpu, pInfo)`; `pInfo` stamp must be `0x10050`
    /// (`NV_DIAG_PEX_COUNTERS_V1_STAMP`, V1, 80 B) at `+0`; mismatch returns
    /// -9. RM control `0x98` (88 B internal). Layout confidence: header stamp
    /// and size proven; payload opaque.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Diag_GetPexCounters;
}

/// Accepted version stamp for `NvAPI_Diag_GetThermalSensorInfo`
/// (`0x1000C`, V1, 12 B).
pub const NV_DIAG_THERMAL_SENSOR_INFO_V1_STAMP: u32 = 0x0001_000C;

nvstruct! {
    /// `NvAPI_Diag_GetThermalSensorInfo` V1 parameter struct (12 B).
    ///
    /// 621.40 handler `0x1803E6710` requires stamp `0x1000C` at `+0`; only
    /// this stamp is accepted. The 620/621 shim documents `+4` as an input
    /// selector and `+8` as the output sensor dword written by RM control
    /// `0x08`; the audit re-proved the stamp gate and 12-byte size (the
    /// earlier 32 B note was stale).
    pub struct NV_DIAG_THERMAL_SENSOR_INFO_V1 {
        /// Structure version/stamp; use
        /// [`NV_DIAG_THERMAL_SENSOR_INFO_V1_STAMP`].
        pub version: NvVersion,
        /// Input selector dword at `+4`.
        pub selector: u32,
        /// Output sensor dword at `+8`.
        pub sensor_value: u32,
    }
}

nvversion! { @=NV_DIAG_THERMAL_SENSOR_INFO NV_DIAG_THERMAL_SENSOR_INFO_V1(1) = 12 }

nvapi! {
    pub type Diag_GetThermalSensorInfoFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pInfo: *mut NV_DIAG_THERMAL_SENSOR_INFO) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Diag_GetThermalSensorInfo` (ID `0x86bd66f9`; family `Diag_`).
    ///
    /// 621.40 handler `0x1803E6710` (620.73.04 shim handler `0x7c460`):
    /// `(hPhysicalGpu, pInfo)`; `pInfo` stamp must be `0x1000C`
    /// (`NV_DIAG_THERMAL_SENSOR_INFO_V1_STAMP`, V1, 12 B) at `+0`; mismatch
    /// returns -9. Input selector at `+4`; RM control `0x08` (1072 B
    /// internal) writes the output dword at `+8`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Diag_GetThermalSensorInfo;
}

// ---------------------------------------------------------------------------
// GPS family (DriverInvoker/global single-struct entry points; no GPU handle)
// ---------------------------------------------------------------------------

/// Accepted version stamp for `NvAPI_GPS_Ctrl` (`0x10020`, V1, 32 B).
pub const NV_GPS_CTRL_V1_STAMP: u32 = 0x0001_0020;

nvstruct! {
    /// `NvAPI_GPS_Ctrl` V1 parameter struct (32 B).
    ///
    /// 621.40 handler `0x180379490` requires stamp `0x10020` at `+0` and
    /// reads three input dwords at `+4/+8/+0x0C`; outputs are written as
    /// qwords at `+0x10` and `+0x18` (as documented by the 620.73.04 shim).
    pub struct NV_GPS_CTRL_V1 {
        /// Structure version/stamp; use [`NV_GPS_CTRL_V1_STAMP`].
        pub version: NvVersion,
        /// Three input dwords at `+4/+8/+0x0C` (proven accessed; meanings
        /// not decoded).
        pub input: Padding<[u32; 3]>,
        /// First output qword at `+0x10`.
        pub output0: u64,
        /// Second output qword at `+0x18`.
        pub output1: u64,
    }
}

nvversion! { @=NV_GPS_CTRL NV_GPS_CTRL_V1(1) = 32 }

nvapi! {
    pub type GPS_CtrlFn = extern "C" fn(pCtrl: *mut NV_GPS_CTRL) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPS_Ctrl` (ID `0xc74bfb78`; family `GPS`).
    ///
    /// 621.40 handler `0x180379490` (620.73.04 shim handler `0x7cc30`):
    /// single parameter, a versioned struct pointer (stamp `0x10020`,
    /// `NV_GPS_CTRL_V1_STAMP`, V1, 32 B) validated at `+0`; mismatch returns
    /// -9. Input fields at `+4/+8/+0x0C` are forwarded to RM control `0x0f`;
    /// outputs are written at `+0x10` and `+0x18` (u64). The three input
    /// dword lanes are proven accessed but their individual meanings remain
    /// undecoded. This is a control/action entry point: raw only, not exposed
    /// as a safe API.
    ///
    /// Reference comments:
    /// `NvAPI_GPS_Ctrl` — DriverInvoker::getThermalController/setThermalController - thermal controller enable/disable
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPS_Ctrl;
}

/// Accepted version stamp for `NvAPI_GPS_GetFrmData` (`0x10208`, V1, 520 B).
pub const NV_GPS_FRM_DATA_V1_STAMP: u32 = 0x0001_0208;

nvstruct! {
    /// `NvAPI_GPS_GetFrmData` V1 parameter struct (520 B).
    ///
    /// 621.40 handler `0x180379870` requires stamp `0x10208` at `+0`; only
    /// this stamp is accepted. The 620.73.04 shim documents the handler
    /// copying a byte at `+4` and 512 bytes at `+6` from its RM reply; the
    /// remaining bytes between `+0x206` and 520 are opaque tail padding.
    pub struct NV_GPS_FRM_DATA_V1 {
        /// Structure version/stamp; use [`NV_GPS_FRM_DATA_V1_STAMP`].
        pub version: NvVersion,
        /// Status/flag byte at `+4`.
        pub status_byte: u8,
        /// Alignment padding at `+5`.
        pub padding: Padding<[u8; 1]>,
        /// 512-byte RM reply payload copied at `+6`.
        pub frame_data: Array<[u8; 512]>,
        /// Opaque trailing bytes at `+0x206` (2 B).
        pub tail: Padding<[u8; 2]>,
    }
}

nvversion! { @=NV_GPS_FRM_DATA NV_GPS_FRM_DATA_V1(1) = 520 }

nvapi! {
    pub type GPS_GetFrmDataFn = extern "C" fn(pFrmData: *mut NV_GPS_FRM_DATA) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPS_GetFrmData` (ID `0xb16dc1a6`; family `GPS`).
    ///
    /// 621.40 handler `0x180379870` (620.73.04 shim handler `0x7cb50`):
    /// single parameter, a versioned struct pointer (stamp `0x10208`,
    /// `NV_GPS_FRM_DATA_V1_STAMP`, V1, 520 B) validated at `+0`; mismatch
    /// returns -9. The handler copies a byte at `+4` and 512 bytes at `+6`
    /// from its RM reply. Live GB10: status 0, only the echoed stamp /
    /// byte4=0 (empty). There is no GPU handle parameter in this
    /// DriverInvoker-level API.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPS_GetFrmData;
}

/// Accepted version stamp shared by `NvAPI_GPS_GetPerfSensors` and
/// `NvAPI_GPS_GetPerfSensorsInternal` (`0x10098`, V1, 152 B).
pub const NV_GPS_PERF_SENSORS_V1_STAMP: u32 = 0x0001_0098;

nvstruct! {
    /// `NvAPI_GPS_GetPerfSensors` / `NvAPI_GPS_GetPerfSensorsInternal` V1
    /// parameter struct (152 B).
    ///
    /// Both 621.40 handlers (`0x180379FF0` and `0x18037A450`) require stamp
    /// `0x10098` at `+0`; only this stamp is accepted. The 620.73.04 shim
    /// documents the input identity at `+4` (u32), `+8` (u16) and `+12`
    /// (u64), with the output block written from `+20`. Because a naturally
    /// aligned `u64` cannot sit at `+12`, the 64-bit input is modeled as two
    /// dwords at `+12`/`+16` to preserve the ABI offsets; the trailing
    /// 132-byte output block is opaque.
    pub struct NV_GPS_PERF_SENSORS_V1 {
        /// Structure version/stamp; use [`NV_GPS_PERF_SENSORS_V1_STAMP`].
        pub version: NvVersion,
        /// Input identity dword at `+4`.
        pub identity: u32,
        /// Input identity halfword at `+8`.
        pub identity_ext: u16,
        /// Alignment padding at `+10`.
        pub padding: Padding<[u8; 2]>,
        /// Low dword of the 64-bit input at `+12`.
        pub input_value_lo: u32,
        /// High dword of the 64-bit input at `+16`.
        pub input_value_hi: u32,
        /// Opaque output block at `+20` (132 B).
        pub output: Array<[u8; 132]>,
    }
}

nvversion! { @=NV_GPS_PERF_SENSORS NV_GPS_PERF_SENSORS_V1(1) = 152 }

nvapi! {
    pub type GPS_GetPerfSensorsFn = extern "C" fn(pSensors: *mut NV_GPS_PERF_SENSORS) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPS_GetPerfSensors` (ID `0x271c1109`; family `GPS`).
    ///
    /// 621.40 handler `0x180379FF0` (620.73.04 shim handler `0x7d1e0`):
    /// single parameter, a versioned struct pointer (stamp `0x10098`,
    /// `NV_GPS_PERF_SENSORS_V1_STAMP`, V1, 152 B) validated at `+0`; mismatch
    /// returns -9. Input identity at `+4` (u32), `+8` (u16), `+12` (u64);
    /// output block written from `+20`. Live GB10: status 0, echo only
    /// (empty). No GPU handle parameter.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPS_GetPerfSensors;
}

nvapi! {
    pub type GPS_GetPerfSensorsInternalFn = extern "C" fn(pSensors: *mut NV_GPS_PERF_SENSORS) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPS_GetPerfSensorsInternal` (ID `0xece69bce`; family `GPS`).
    ///
    /// 621.40 handler `0x18037A450` (620.73.04 shim handler `0x7cce0`):
    /// same V1 stamp `0x10098` (`NV_GPS_PERF_SENSORS_V1_STAMP`, 152 B)
    /// layout as `NvAPI_GPS_GetPerfSensors`, but internal RM selector `0x03`
    /// instead of `0x93`; only this stamp is accepted. Live GB10: status 0,
    /// echo only (empty). No GPU handle parameter.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPS_GetPerfSensorsInternal;
}

// ---------------------------------------------------------------------------
// GPU ClientFanPolicies / ClientIllum / Fan family
// ---------------------------------------------------------------------------

/// Structure magic for `NvAPI_GPU_ClientFanPoliciesGetStatus`
/// (`0x10038`; magic gate at `+0`).
pub const NV_GPU_CLIENT_FAN_POLICIES_STATUS_MAGIC: u32 = 0x0001_0038;
/// Exact table size of `NV_GPU_CLIENT_FAN_POLICIES_STATUS_V1` (60 B: 12-byte
/// header + 4 x 12-byte entries). The magic's low 16 bits (0x38 = 56) do not
/// bound the buffer, matching the legacy fan-policy table precedent.
pub const NV_GPU_CLIENT_FAN_POLICIES_STATUS_SIZE: usize = 60;

nvstruct! {
    /// One 12-byte entry of the ClientFanPolicies GetStatus table.
    ///
    /// 621.40 handler `0x1801F4FF0` copies 12-byte-stride entries from `+0x0C`
    /// and updates a per-entry flag dword (entry `+4`, first entry at table
    /// `+0x10`). `reserved` covers the remaining dword of the 12-byte stride.
    pub struct NV_GPU_CLIENT_FAN_POLICIES_STATUS_ENTRY_V1 {
        /// First dword of the entry (entry `+0`); meaning not decoded.
        pub value: u32,
        /// Per-entry flag dword (entry `+4`); handler updates this field.
        pub flags: u32,
        /// Reserved/opaque dword (entry `+8`).
        pub reserved: u32,
    }
}

nvstruct! {
    /// `NvAPI_GPU_ClientFanPoliciesGetStatus` parameter struct (60 B).
    ///
    /// 621.40 handler `0x1801F4FF0` requires structure magic `0x10038` at
    /// `+0` (mismatch returns -9), validates `count` at `+4` as a byte `<= 4`,
    /// fills `count` at `+4`, and writes up to four 12-byte entries starting
    /// at `+0x0C`. This is distinct from the 52-byte-slot legacy fan-policy
    /// control table in `gpu/cooler.rs` even though both use magic `0x10038`.
    pub struct NV_GPU_CLIENT_FAN_POLICIES_STATUS_V1 {
        /// Structure magic; use [`NV_GPU_CLIENT_FAN_POLICIES_STATUS_MAGIC`].
        pub version: u32,
        /// Entry count byte at `+4`; driver accepts `<= 4`.
        pub count: u8,
        /// Header padding `+5..+0x0C` (7 B).
        pub header: Padding<[u8; 7]>,
        /// Up to four 12-byte status entries at `+0x0C`.
        pub entries: Array<[NV_GPU_CLIENT_FAN_POLICIES_STATUS_ENTRY_V1; 4]>,
    }
}

impl NV_GPU_CLIENT_FAN_POLICIES_STATUS_V1 {
    /// The `0x10038` structure magic for ClientFanPoliciesGetStatus.
    pub const MAGIC: u32 = NV_GPU_CLIENT_FAN_POLICIES_STATUS_MAGIC;

    pub fn new() -> Self {
        let mut value = Self::zeroed();
        value.version = Self::MAGIC;
        value
    }
}

impl Default for NV_GPU_CLIENT_FAN_POLICIES_STATUS_V1 {
    fn default() -> Self {
        Self::new()
    }
}

/// Default alias for the ClientFanPolicies GetStatus table.
pub type NV_GPU_CLIENT_FAN_POLICIES_STATUS = NV_GPU_CLIENT_FAN_POLICIES_STATUS_V1;

nvapi! {
    pub type GPU_ClientFanPoliciesGetStatusFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_CLIENT_FAN_POLICIES_STATUS) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_ClientFanPoliciesGetStatus` (ID `0xcf6cef26`; family `GPU`).
    ///
    /// 621.40 handler `0x1801F4FF0` (magic gate): `+0` must be structure magic
    /// `0x10038` (`NV_GPU_CLIENT_FAN_POLICIES_STATUS_MAGIC`), else returns
    /// -9. The handler validates the count byte at `+4` `<= 4`, fills count
    /// at `+4`, copies 12-byte-stride entries at `+0x0C`, and updates a
    /// per-entry flag dword (entry `+4` / table `+0x10`). Layout total 60 B;
    /// the magic's low-16 size field does not bound the buffer. This is not
    /// the legacy 52-byte-slot fan-policy control struct in `gpu/cooler.rs`
    /// despite sharing magic `0x10038`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_ClientFanPoliciesGetStatus;
}

/// Accepted version stamp for `NvAPI_GPU_ClientIllumDevicesGetControl` and
/// `NvAPI_GPU_ClientIllumDevicesSetControl` (`0x11348`, V1, 0x1348 B).
pub const NV_GPU_CLIENT_ILLUM_DEVICES_CONTROL_V1_STAMP: u32 = 0x0001_1348;

nvstruct! {
    /// `NvAPI_GPU_ClientIllum*Devices*Control` V1 parameter struct (0x1348 B).
    ///
    /// 621.40 handlers `0x1802BC020` (Get) and `0x1802BC930` (Set) require
    /// stamp `0x11348` at `+0` (mismatch returns -9); Get also bounds the
    /// dword count at `+4 <= 0x20`. The remaining bytes are opaque.
    pub struct NV_GPU_CLIENT_ILLUM_DEVICES_CONTROL_V1 {
        /// Structure version/stamp; use
        /// [`NV_GPU_CLIENT_ILLUM_DEVICES_CONTROL_V1_STAMP`].
        pub version: NvVersion,
        /// Device count dword at `+4`; handler checks `<= 0x20`.
        pub count: u32,
        /// Opaque payload (`+8..+0x1348`, 0x1340 B); not decoded.
        pub payload: Array<[u8; 0x1348 - 8]>,
    }
}

nvversion! { @=NV_GPU_CLIENT_ILLUM_DEVICES_CONTROL NV_GPU_CLIENT_ILLUM_DEVICES_CONTROL_V1(1) = 0x1348 }

nvapi! {
    pub type GPU_ClientIllumDevicesGetControlFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_CLIENT_ILLUM_DEVICES_CONTROL) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_ClientIllumDevicesGetControl` (ID `0x73c01d58`; family `GPU`).
    ///
    /// 621.40 handler `0x1802BC020`: `(hPhysicalGpu, pParams)`; `pParams`
    /// must carry stamp `0x11348`
    /// (`NV_GPU_CLIENT_ILLUM_DEVICES_CONTROL_V1_STAMP`, V1, 0x1348 B) at `+0`
    /// (else -9) and a count dword at `+4` checked `<= 0x20`. Payload beyond
    /// the header is opaque. Pairs with `NvAPI_GPU_ClientIllumDevicesSetControl`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_ClientIllumDevicesGetControl;
}

/// Accepted version stamp for `NvAPI_GPU_ClientIllumDevicesGetInfo`
/// (`0x11148`, V1, 0x1148 B).
pub const NV_GPU_CLIENT_ILLUM_DEVICES_INFO_V1_STAMP: u32 = 0x0001_1148;

nvstruct! {
    /// `NvAPI_GPU_ClientIllumDevicesGetInfo` V1 parameter struct (0x1148 B).
    ///
    /// 621.40 handler `0x1802BC500` requires stamp `0x11148` at `+0`
    /// (mismatch returns -9) and checks the dword at `+4 <= 0x20`. Remaining
    /// bytes are opaque.
    pub struct NV_GPU_CLIENT_ILLUM_DEVICES_INFO_V1 {
        /// Structure version/stamp; use
        /// [`NV_GPU_CLIENT_ILLUM_DEVICES_INFO_V1_STAMP`].
        pub version: NvVersion,
        /// Device count dword at `+4`; handler checks `<= 0x20`.
        pub count: u32,
        /// Opaque payload (`+8..+0x1148`, 0x1140 B); not decoded.
        pub payload: Array<[u8; 0x1148 - 8]>,
    }
}

nvversion! { @=NV_GPU_CLIENT_ILLUM_DEVICES_INFO NV_GPU_CLIENT_ILLUM_DEVICES_INFO_V1(1) = 0x1148 }

nvapi! {
    pub type GPU_ClientIllumDevicesGetInfoFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_CLIENT_ILLUM_DEVICES_INFO) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_ClientIllumDevicesGetInfo` (ID `0xd4100e58`; family `GPU`).
    ///
    /// 621.40 handler `0x1802BC500`: `(hPhysicalGpu, pParams)`; `pParams`
    /// must carry stamp `0x11148`
    /// (`NV_GPU_CLIENT_ILLUM_DEVICES_INFO_V1_STAMP`, V1, 0x1148 B) at `+0`
    /// (else -9) and a dword at `+4` checked `<= 0x20`. Layout confidence:
    /// header/count proven; remaining payload opaque.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_ClientIllumDevicesGetInfo;
}

nvapi! {
    pub type GPU_ClientIllumDevicesSetControlFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *const NV_GPU_CLIENT_ILLUM_DEVICES_CONTROL) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_ClientIllumDevicesSetControl` (ID `0x57024c62`; family `GPU`).
    ///
    /// 621.40 handler `0x1802BC930`: `(hPhysicalGpu, pParams)`; `pParams`
    /// must carry stamp `0x11348`
    /// (`NV_GPU_CLIENT_ILLUM_DEVICES_CONTROL_V1_STAMP`, V1, 0x1348 B) at `+0`
    /// (else -9). Shares the typed control layout with
    /// `NvAPI_GPU_ClientIllumDevicesGetControl`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_ClientIllumDevicesSetControl;
}

/// Accepted version stamp for `NvAPI_GPU_ClientIllumZonesGetControl` and
/// `NvAPI_GPU_ClientIllumZonesSetControl` (`0x1194C`, V1, 0x194C B).
pub const NV_GPU_CLIENT_ILLUM_ZONES_CONTROL_V1_STAMP: u32 = 0x0001_194C;

nvstruct! {
    /// `NvAPI_GPU_ClientIllum*Zones*Control` V1 parameter struct (0x194C B).
    ///
    /// 621.40 handlers `0x1802BCCC0` (Get) and `0x1802BDC10` (Set) require
    /// stamp `0x1194C` at `+0` (mismatch returns -9). Get reads a count byte
    /// at `+4`, increments a dword at `+8`, and writes zone data at
    /// `+0x54 + count*4`; the 72-byte gap between `+0x0C` and `+0x54` and the
    /// remainder after `+0x54` are modeled opaque.
    pub struct NV_GPU_CLIENT_ILLUM_ZONES_CONTROL_V1 {
        /// Structure version/stamp; use
        /// [`NV_GPU_CLIENT_ILLUM_ZONES_CONTROL_V1_STAMP`].
        pub version: NvVersion,
        /// Count byte at `+4`.
        pub count: u8,
        /// Header padding `+5..+8` (3 B).
        pub padding: Padding<[u8; 3]>,
        /// Dword at `+8` incremented by the Get handler.
        pub counter: u32,
        /// Opaque header gap `+0x0C..+0x54` (0x48 B).
        pub header_padding: Padding<[u8; 0x48]>,
        /// Zone data starting at `+0x54` (`0x194C - 0x54` = 0x18F8 B);
        /// handler addresses `+0x54 + count*4`.
        pub data: Array<[u8; 0x194C - 0x54]>,
    }
}

nvversion! { @=NV_GPU_CLIENT_ILLUM_ZONES_CONTROL NV_GPU_CLIENT_ILLUM_ZONES_CONTROL_V1(1) = 0x194C }

nvapi! {
    pub type GPU_ClientIllumZonesGetControlFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_CLIENT_ILLUM_ZONES_CONTROL) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_ClientIllumZonesGetControl` (ID `0x3dbf5764`; family `GPU`).
    ///
    /// 621.40 handler `0x1802BCCC0`: `(hPhysicalGpu, pParams)`; `pParams`
    /// must carry stamp `0x1194C`
    /// (`NV_GPU_CLIENT_ILLUM_ZONES_CONTROL_V1_STAMP`, V1, 0x194C B) at `+0`
    /// (else -9). The handler reads the count byte at `+4`, increments the
    /// dword at `+8`, and writes zone data at `+0x54 + count*4`. Pairs with
    /// `NvAPI_GPU_ClientIllumZonesSetControl`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_ClientIllumZonesGetControl;
}

/// Accepted version stamp for `NvAPI_GPU_ClientIllumZonesGetInfo`
/// (`0x111C8`, V1, 0x11C8 B).
pub const NV_GPU_CLIENT_ILLUM_ZONES_INFO_V1_STAMP: u32 = 0x0001_11C8;

nvstruct! {
    /// `NvAPI_GPU_ClientIllumZonesGetInfo` V1 parameter struct (0x11C8 B).
    ///
    /// 621.40 handler `0x1802BD760` requires stamp `0x111C8` at `+0`
    /// (mismatch returns -9) and checks the dword at `+4 <= 0x20`. Remaining
    /// bytes are opaque.
    pub struct NV_GPU_CLIENT_ILLUM_ZONES_INFO_V1 {
        /// Structure version/stamp; use
        /// [`NV_GPU_CLIENT_ILLUM_ZONES_INFO_V1_STAMP`].
        pub version: NvVersion,
        /// Zone count dword at `+4`; handler checks `<= 0x20`.
        pub count: u32,
        /// Opaque payload (`+8..+0x11C8`, 0x11C0 B); not decoded.
        pub payload: Array<[u8; 0x11C8 - 8]>,
    }
}

nvversion! { @=NV_GPU_CLIENT_ILLUM_ZONES_INFO NV_GPU_CLIENT_ILLUM_ZONES_INFO_V1(1) = 0x11C8 }

nvapi! {
    pub type GPU_ClientIllumZonesGetInfoFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_CLIENT_ILLUM_ZONES_INFO) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_ClientIllumZonesGetInfo` (ID `0x4b81241b`; family `GPU`).
    ///
    /// 621.40 handler `0x1802BD760`: `(hPhysicalGpu, pParams)`; `pParams`
    /// must carry stamp `0x111C8`
    /// (`NV_GPU_CLIENT_ILLUM_ZONES_INFO_V1_STAMP`, V1, 0x11C8 B) at `+0`
    /// (else -9) and a dword at `+4` checked `<= 0x20`. Layout confidence:
    /// header/count proven; remaining payload opaque.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_ClientIllumZonesGetInfo;
}

nvapi! {
    pub type GPU_ClientIllumZonesSetControlFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *const NV_GPU_CLIENT_ILLUM_ZONES_CONTROL) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_ClientIllumZonesSetControl` (ID `0x197d065e`; family `GPU`).
    ///
    /// 621.40 handler `0x1802BDC10`: `(hPhysicalGpu, pParams)`; `pParams`
    /// must carry stamp `0x1194C`
    /// (`NV_GPU_CLIENT_ILLUM_ZONES_CONTROL_V1_STAMP`, V1, 0x194C B) at `+0`
    /// (else -9). Shares the typed control layout with
    /// `NvAPI_GPU_ClientIllumZonesGetControl`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_ClientIllumZonesSetControl;
}

/// Accepted version stamp for `NvAPI_GPU_FanArbiterGetInfo` (`0x10AA8`, V1,
/// 0xAA8 B).
pub const NV_GPU_FAN_ARBITER_INFO_V1_STAMP: u32 = 0x0001_0AA8;

nvstruct! {
    /// `NvAPI_GPU_FanArbiterGetInfo` V1 parameter struct (0xAA8 B).
    ///
    /// 621.40 handler `0x1801F6550` requires stamp `0x10AA8` at `+0`
    /// (mismatch returns -9); caller fields at `+0`/`+4` are accessed. Only
    /// the header stamp and total size are proven; the payload is opaque.
    /// This is distinct from the public `NV_GPU_CLIENT_FAN_ARBITERS_INFO_V1`
    /// family in `gpu/cooler.rs` (different API and stamp).
    pub struct NV_GPU_FAN_ARBITER_INFO_V1 {
        /// Structure version/stamp; use [`NV_GPU_FAN_ARBITER_INFO_V1_STAMP`].
        pub version: NvVersion,
        /// Opaque payload (`+4..+0xAA8`, 0xAA4 B); not decoded.
        pub payload: Array<[u8; 0xAA8 - 4]>,
    }
}

nvversion! { @=NV_GPU_FAN_ARBITER_INFO NV_GPU_FAN_ARBITER_INFO_V1(1) = 0xAA8 }

nvapi! {
    pub type GPU_FanArbiterGetInfoFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_FAN_ARBITER_INFO) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_FanArbiterGetInfo` (ID `0x10741a55`; family `Fan`).
    ///
    /// 621.40 handler `0x1801F6550`: `(hPhysicalGpu, pParams)`; `pParams`
    /// must carry stamp `0x10AA8` (`NV_GPU_FAN_ARBITER_INFO_V1_STAMP`, V1,
    /// 0xAA8 B) at `+0` (else -9). Live/RE protocol: accepted `0x10aa8`;
    /// live GB10 status 0 empty, RM `0x20808547`. Layout confidence: header
    /// stamp and size proven; payload opaque.
    ///
    /// Reference comments:
    /// `NvAPI_GPU_FanArbiterGetInfo` — GPUHandle::pollFanArbiter - ClientFanArbiters info/status
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_FanArbiterGetInfo;
}

/// Accepted version stamp for `NvAPI_GPU_FanArbiterGetStatus` (`0x10AA8`,
/// V1, 0xAA8 B).
pub const NV_GPU_FAN_ARBITER_STATUS_V1_STAMP: u32 = 0x0001_0AA8;

nvstruct! {
    /// `NvAPI_GPU_FanArbiterGetStatus` V1 parameter struct (0xAA8 B).
    ///
    /// 621.40 handler `0x1801F6A50` requires stamp `0x10AA8` at `+0`
    /// (mismatch returns -9); caller fields at `+0`/`+4` are accessed. Only
    /// the header stamp and total size are proven; the payload is opaque.
    pub struct NV_GPU_FAN_ARBITER_STATUS_V1 {
        /// Structure version/stamp; use [`NV_GPU_FAN_ARBITER_STATUS_V1_STAMP`].
        pub version: NvVersion,
        /// Opaque payload (`+4..+0xAA8`, 0xAA4 B); not decoded.
        pub payload: Array<[u8; 0xAA8 - 4]>,
    }
}

nvversion! { @=NV_GPU_FAN_ARBITER_STATUS NV_GPU_FAN_ARBITER_STATUS_V1(1) = 0xAA8 }

nvapi! {
    pub type GPU_FanArbiterGetStatusFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_FAN_ARBITER_STATUS) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_FanArbiterGetStatus` (ID `0x956ab25`; family `Fan`).
    ///
    /// 621.40 handler `0x1801F6A50`: `(hPhysicalGpu, pParams)`; `pParams`
    /// must carry stamp `0x10AA8` (`NV_GPU_FAN_ARBITER_STATUS_V1_STAMP`, V1,
    /// 0xAA8 B) at `+0` (else -9). Layout confidence: header stamp and size
    /// proven; payload opaque.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_FanArbiterGetStatus;
}

/// Accepted version stamp for `NvAPI_GPU_FanPmumonFanCoolersGetSamples`
/// (`0x1DEB8`, V1, 0xDEB8 B).
pub const NV_GPU_FAN_PMUMON_FAN_COOLERS_SAMPLES_V1_STAMP: u32 = 0x0001_DEB8;

nvstruct! {
    /// `NvAPI_GPU_FanPmumonFanCoolersGetSamples` V1 parameter struct
    /// (0xDEB8 B).
    ///
    /// 621.40 handler `0x1801F86C0` requires stamp `0x1DEB8` at `+0`
    /// (mismatch returns -9) and compares the dword count at `+0x10` against
    /// `0x32`. The header bytes `+4..+0x10` and remaining payload are opaque.
    pub struct NV_GPU_FAN_PMUMON_FAN_COOLERS_SAMPLES_V1 {
        /// Structure version/stamp; use
        /// [`NV_GPU_FAN_PMUMON_FAN_COOLERS_SAMPLES_V1_STAMP`].
        pub version: NvVersion,
        /// Opaque header bytes `+4..+0x10` (12 B).
        pub header: Padding<[u8; 12]>,
        /// Sample count dword at `+0x10` (compared against `0x32`).
        pub count: u32,
        /// Opaque payload (`+0x14..+0xDEB8`, 0xDEA4 B); not decoded.
        pub payload: Array<[u8; 0xDEB8 - 0x14]>,
    }
}

nvversion! { @=NV_GPU_FAN_PMUMON_FAN_COOLERS_SAMPLES NV_GPU_FAN_PMUMON_FAN_COOLERS_SAMPLES_V1(1) = 0xDEB8 }

nvapi! {
    pub type GPU_FanPmumonFanCoolersGetSamplesFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_FAN_PMUMON_FAN_COOLERS_SAMPLES) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_FanPmumonFanCoolersGetSamples` (ID `0x41716ac2`; family `Fan`).
    ///
    /// 621.40 handler `0x1801F86C0`: `(hPhysicalGpu, pParams)`; `pParams`
    /// must carry stamp `0x1DEB8`
    /// (`NV_GPU_FAN_PMUMON_FAN_COOLERS_SAMPLES_V1_STAMP`, V1, 0xDEB8 B) at
    /// `+0` (else -9) and a count dword at `+0x10` compared against `0x32`.
    /// Layout confidence: stamp, size and count offset proven; remainder
    /// opaque.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_FanPmumonFanCoolersGetSamples;
}

/// Accepted version stamp for `NvAPI_GPU_FanPolicyGetInfo` (`0x10928`, V1,
/// 0x928 B).
pub const NV_GPU_FAN_POLICY_INFO_V1_STAMP: u32 = 0x0001_0928;

nvstruct! {
    /// `NvAPI_GPU_FanPolicyGetInfo` V1 parameter struct (0x928 B).
    ///
    /// 621.40 handler `0x1801F9460` requires stamp `0x10928` at `+0`
    /// (mismatch returns -9); the handler also accesses fields at `+4`, `+8`
    /// and `+0x28`, which are modeled opaque. This is unrelated to the public
    /// clock-domain stamp that happens to share the `0x10928` numeric value.
    pub struct NV_GPU_FAN_POLICY_INFO_V1 {
        /// Structure version/stamp; use [`NV_GPU_FAN_POLICY_INFO_V1_STAMP`].
        pub version: NvVersion,
        /// Opaque payload (`+4..+0x928`, 0x924 B); handler accesses `+4`,
        /// `+8` and `+0x28` but field meanings are not decoded.
        pub payload: Array<[u8; 0x928 - 4]>,
    }
}

nvversion! { @=NV_GPU_FAN_POLICY_INFO NV_GPU_FAN_POLICY_INFO_V1(1) = 0x928 }

nvapi! {
    pub type GPU_FanPolicyGetInfoFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_FAN_POLICY_INFO) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_FanPolicyGetInfo` (ID `0x76a38d54`; family `Fan`).
    ///
    /// 621.40 handler `0x1801F9460`: `(hPhysicalGpu, pParams)`; `pParams`
    /// must carry stamp `0x10928` (`NV_GPU_FAN_POLICY_INFO_V1_STAMP`, V1,
    /// 0x928 B) at `+0` (else -9). Live/RE protocol: accepted `0x10928`
    /// (2344 B); live GB10 status 0, RM `0x20808532`. Layout confidence:
    /// stamp and size proven; payload opaque.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_FanPolicyGetInfo;
}

/// Accepted version stamp for `NvAPI_GPU_FanPolicyGetStatus` (`0x108A8`,
/// V1, 0x8A8 B).
pub const NV_GPU_FAN_POLICY_STATUS_V1_STAMP: u32 = 0x0001_08A8;

nvstruct! {
    /// `NvAPI_GPU_FanPolicyGetStatus` V1 parameter struct (0x8A8 B).
    ///
    /// 621.40 handler `0x1801F99B0` requires stamp `0x108A8` at `+0`
    /// (mismatch returns -9) and tests a flag field at `+4`; the rest of the
    /// payload is opaque. Distinct from the FanCooler info struct that shares
    /// magic `0x108A8`.
    pub struct NV_GPU_FAN_POLICY_STATUS_V1 {
        /// Structure version/stamp; use [`NV_GPU_FAN_POLICY_STATUS_V1_STAMP`].
        pub version: NvVersion,
        /// Flag dword at `+4` tested by the handler.
        pub flags: u32,
        /// Opaque payload (`+8..+0x8A8`, 0x8A0 B); not decoded.
        pub payload: Array<[u8; 0x8A8 - 8]>,
    }
}

nvversion! { @=NV_GPU_FAN_POLICY_STATUS NV_GPU_FAN_POLICY_STATUS_V1(1) = 0x8A8 }

nvapi! {
    pub type GPU_FanPolicyGetStatusFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_FAN_POLICY_STATUS) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_FanPolicyGetStatus` (ID `0x15b85505`; family `Fan`).
    ///
    /// 621.40 handler `0x1801F99B0`: `(hPhysicalGpu, pParams)`; `pParams`
    /// must carry stamp `0x108A8` (`NV_GPU_FAN_POLICY_STATUS_V1_STAMP`, V1,
    /// 0x8A8 B) at `+0` (else -9) and a flag field at `+4`. Layout
    /// confidence: stamp/size/flag offset proven; remainder opaque.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_FanPolicyGetStatus;
}

/// Accepted version stamp for `NvAPI_GPU_FanTestGetInfo` (`0x108A8`, V1,
/// 0x8A8 B).
pub const NV_GPU_FAN_TEST_INFO_V1_STAMP: u32 = 0x0001_08A8;

nvstruct! {
    /// `NvAPI_GPU_FanTestGetInfo` V1 parameter struct (0x8A8 B).
    ///
    /// 621.40 handler `0x1801FAA00` requires stamp `0x108A8` at `+0`
    /// (mismatch returns -9). Only the header stamp and size are proven; the
    /// payload is opaque.
    pub struct NV_GPU_FAN_TEST_INFO_V1 {
        /// Structure version/stamp; use [`NV_GPU_FAN_TEST_INFO_V1_STAMP`].
        pub version: NvVersion,
        /// Opaque payload (`+4..+0x8A8`, 0x8A4 B); not decoded.
        pub payload: Array<[u8; 0x8A8 - 4]>,
    }
}

nvversion! { @=NV_GPU_FAN_TEST_INFO NV_GPU_FAN_TEST_INFO_V1(1) = 0x8A8 }

nvapi! {
    pub type GPU_FanTestGetInfoFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_FAN_TEST_INFO) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_FanTestGetInfo` (ID `0x98a4411a`; family `Fan`).
    ///
    /// 621.40 handler `0x1801FAA00`: `(hPhysicalGpu, pParams)`; `pParams`
    /// must carry stamp `0x108A8` (`NV_GPU_FAN_TEST_INFO_V1_STAMP`, V1,
    /// 0x8A8 B) at `+0` (else -9). Layout confidence: stamp and size proven;
    /// payload opaque.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_FanTestGetInfo;
}

// ---------------------------------------------------------------------------
// GPU Illum (non-Client) family
// ---------------------------------------------------------------------------

/// Accepted version stamp for `NvAPI_GPU_IllumDevicesGetControl` and
/// `NvAPI_GPU_IllumDevicesSetControl` (`0x10B48`, V1, 0xB48 B).
pub const NV_GPU_ILLUM_DEVICES_CONTROL_V1_STAMP: u32 = 0x0001_0B48;

nvstruct! {
    /// `NvAPI_GPU_Illum*Devices*Control` V1 parameter struct (0xB48 B).
    ///
    /// 621.40 handlers `0x1802BE920` (Get) and `0x1802BF4C0` (Set) require
    /// stamp `0x10B48` at `+0` (mismatch returns -9) and test bit 0 of the
    /// dword at `+4`. Remaining payload is opaque.
    pub struct NV_GPU_ILLUM_DEVICES_CONTROL_V1 {
        /// Structure version/stamp; use
        /// [`NV_GPU_ILLUM_DEVICES_CONTROL_V1_STAMP`].
        pub version: NvVersion,
        /// Flags dword at `+4`; handlers test bit 0 (`test r8b/r9b, 1`).
        pub flags: u32,
        /// Opaque payload (`+8..+0xB48`, 0xB40 B); not decoded.
        pub payload: Array<[u8; 0xB48 - 8]>,
    }
}

nvversion! { @=NV_GPU_ILLUM_DEVICES_CONTROL NV_GPU_ILLUM_DEVICES_CONTROL_V1(1) = 0xB48 }

nvapi! {
    pub type GPU_IllumDevicesGetControlFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_ILLUM_DEVICES_CONTROL) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_IllumDevicesGetControl` (ID `0x89396bf8`; family `GPU`).
    ///
    /// 621.40 handler `0x1802BE920`: `(hPhysicalGpu, pParams)`; `pParams`
    /// must carry stamp `0x10B48`
    /// (`NV_GPU_ILLUM_DEVICES_CONTROL_V1_STAMP`, V1, 0xB48 B) at `+0`
    /// (else -9) and bit 0 of the dword at `+4` is tested. Pairs with
    /// `NvAPI_GPU_IllumDevicesSetControl`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_IllumDevicesGetControl;
}

/// Accepted version stamp for `NvAPI_GPU_IllumDevicesGetInfo` (`0x11148`,
/// V1, 0x1148 B).
pub const NV_GPU_ILLUM_DEVICES_INFO_V1_STAMP: u32 = 0x0001_1148;

nvstruct! {
    /// `NvAPI_GPU_IllumDevicesGetInfo` V1 parameter struct (0x1148 B).
    ///
    /// 621.40 handler `0x1802BEE90` requires stamp `0x11148` at `+0`
    /// (mismatch returns -9). Only the header stamp and total size are
    /// proven; the payload is opaque.
    pub struct NV_GPU_ILLUM_DEVICES_INFO_V1 {
        /// Structure version/stamp; use [`NV_GPU_ILLUM_DEVICES_INFO_V1_STAMP`].
        pub version: NvVersion,
        /// Opaque payload (`+4..+0x1148`, 0x1144 B); not decoded.
        pub payload: Array<[u8; 0x1148 - 4]>,
    }
}

nvversion! { @=NV_GPU_ILLUM_DEVICES_INFO NV_GPU_ILLUM_DEVICES_INFO_V1(1) = 0x1148 }

nvapi! {
    pub type GPU_IllumDevicesGetInfoFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_ILLUM_DEVICES_INFO) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_IllumDevicesGetInfo` (ID `0x92d70a37`; family `GPU`).
    ///
    /// 621.40 handler `0x1802BEE90`: `(hPhysicalGpu, pParams)`; `pParams`
    /// must carry stamp `0x11148` (`NV_GPU_ILLUM_DEVICES_INFO_V1_STAMP`, V1,
    /// 0x1148 B) at `+0` (else -9). Layout confidence: stamp and size proven;
    /// payload opaque.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_IllumDevicesGetInfo;
}

nvapi! {
    pub type GPU_IllumDevicesSetControlFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *const NV_GPU_ILLUM_DEVICES_CONTROL) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_IllumDevicesSetControl` (ID `0xadfb3ac2`; family `GPU`).
    ///
    /// 621.40 handler `0x1802BF4C0`: `(hPhysicalGpu, pParams)`; `pParams`
    /// must carry stamp `0x10B48`
    /// (`NV_GPU_ILLUM_DEVICES_CONTROL_V1_STAMP`, V1, 0xB48 B) at `+0`
    /// (else -9) and bit 0 of the dword at `+4` is tested. Shares the typed
    /// control layout with `NvAPI_GPU_IllumDevicesGetControl`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_IllumDevicesSetControl;
}

/// Accepted version stamp for `NvAPI_GPU_IllumZonesGetControl` and
/// `NvAPI_GPU_IllumZonesSetControl` (`0x1194C`, V1, 0x194C B).
pub const NV_GPU_ILLUM_ZONES_CONTROL_V1_STAMP: u32 = 0x0001_194C;

nvstruct! {
    /// `NvAPI_GPU_Illum*Zones*Control` V1 parameter struct (0x194C B).
    ///
    /// 621.40 handlers `0x1802BFC40` (Get) and `0x1802C0E00` (Set) require
    /// stamp `0x1194C` at `+0` (mismatch returns -9) and test bit 0 of the
    /// dword at `+4`. Remaining payload is opaque.
    pub struct NV_GPU_ILLUM_ZONES_CONTROL_V1 {
        /// Structure version/stamp; use
        /// [`NV_GPU_ILLUM_ZONES_CONTROL_V1_STAMP`].
        pub version: NvVersion,
        /// Flags dword at `+4`; handlers test bit 0 (`test r9b/r10b, 1`).
        pub flags: u32,
        /// Opaque payload (`+8..+0x194C`, 0x1944 B); not decoded.
        pub payload: Array<[u8; 0x194C - 8]>,
    }
}

nvversion! { @=NV_GPU_ILLUM_ZONES_CONTROL NV_GPU_ILLUM_ZONES_CONTROL_V1(1) = 0x194C }

nvapi! {
    pub type GPU_IllumZonesGetControlFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_ILLUM_ZONES_CONTROL) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_IllumZonesGetControl` (ID `0xd4bb05a1`; family `GPU`).
    ///
    /// 621.40 handler `0x1802BFC40`: `(hPhysicalGpu, pParams)`; `pParams`
    /// must carry stamp `0x1194C`
    /// (`NV_GPU_ILLUM_ZONES_CONTROL_V1_STAMP`, V1, 0x194C B) at `+0`
    /// (else -9) and bit 0 of the dword at `+4` is tested. Pairs with
    /// `NvAPI_GPU_IllumZonesSetControl`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_IllumZonesGetControl;
}

/// Accepted version stamp for `NvAPI_GPU_IllumZonesGetInfo` (`0x111C8`,
/// V1, 0x11C8 B).
pub const NV_GPU_ILLUM_ZONES_INFO_V1_STAMP: u32 = 0x0001_11C8;

nvstruct! {
    /// `NvAPI_GPU_IllumZonesGetInfo` V1 parameter struct (0x11C8 B).
    ///
    /// 621.40 handler `0x1802C0820` requires stamp `0x111C8` at `+0`
    /// (mismatch returns -9). Only the header stamp and total size are
    /// proven; the payload is opaque.
    pub struct NV_GPU_ILLUM_ZONES_INFO_V1 {
        /// Structure version/stamp; use [`NV_GPU_ILLUM_ZONES_INFO_V1_STAMP`].
        pub version: NvVersion,
        /// Opaque payload (`+4..+0x11C8`, 0x11C4 B); not decoded.
        pub payload: Array<[u8; 0x11C8 - 4]>,
    }
}

nvversion! { @=NV_GPU_ILLUM_ZONES_INFO NV_GPU_ILLUM_ZONES_INFO_V1(1) = 0x11C8 }

nvapi! {
    pub type GPU_IllumZonesGetInfoFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_ILLUM_ZONES_INFO) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_IllumZonesGetInfo` (ID `0x8b773228`; family `GPU`).
    ///
    /// 621.40 handler `0x1802C0820`: `(hPhysicalGpu, pParams)`; `pParams`
    /// must carry stamp `0x111C8` (`NV_GPU_ILLUM_ZONES_INFO_V1_STAMP`, V1,
    /// 0x11C8 B) at `+0` (else -9). Layout confidence: stamp and size proven;
    /// payload opaque.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_IllumZonesGetInfo;
}

nvapi! {
    pub type GPU_IllumZonesSetControlFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *const NV_GPU_ILLUM_ZONES_CONTROL) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_IllumZonesSetControl` (ID `0xf079549b`; family `GPU`).
    ///
    /// 621.40 handler `0x1802C0E00`: `(hPhysicalGpu, pParams)`; `pParams`
    /// must carry stamp `0x1194C`
    /// (`NV_GPU_ILLUM_ZONES_CONTROL_V1_STAMP`, V1, 0x194C B) at `+0`
    /// (else -9) and bit 0 of the dword at `+4` is tested. Shares the typed
    /// control layout with `NvAPI_GPU_IllumZonesGetControl`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_IllumZonesSetControl;
}

// ---------------------------------------------------------------------------
// GPU NVLINK family (two accepted tiers per API; V1/V2 payloads copied
// between layouts by the 621.40 handlers)
// ---------------------------------------------------------------------------

/// Accepted V1 stamp for `NvAPI_GPU_NVLINK_ClearCounters` (`0x10018`, 24 B).
pub const NV_GPU_NVLINK_CLEAR_COUNTERS_V1_STAMP: u32 = 0x0001_0018;
/// Accepted V2 stamp for `NvAPI_GPU_NVLINK_ClearCounters` (`0x20420`, 1056 B).
pub const NV_GPU_NVLINK_CLEAR_COUNTERS_V2_STAMP: u32 = 0x0002_0420;

nvstruct! {
    /// `NvAPI_GPU_NVLINK_ClearCounters` V1 parameter struct (24 B).
    ///
    /// 621.40 handler `0x1801C4DF0` accepts stamp `0x10018` and copies its
    /// payload into the `0x20420` V2 layout. Only the header stamp and total
    /// size are proven; the payload is opaque.
    pub struct NV_GPU_NVLINK_CLEAR_COUNTERS_V1 {
        /// Structure version/stamp; use [`NV_GPU_NVLINK_CLEAR_COUNTERS_V1_STAMP`].
        pub version: NvVersion,
        /// Opaque payload (20 B); not decoded.
        pub payload: Array<[u8; 20]>,
    }
}

nvstruct! {
    /// `NvAPI_GPU_NVLINK_ClearCounters` V2 parameter struct (1056 B).
    ///
    /// 621.40 handler `0x1801C4DF0` accepts stamp `0x20420` and copies V1
    /// payloads into this layout. Only the header stamp and total size are
    /// proven; the payload is opaque.
    pub struct NV_GPU_NVLINK_CLEAR_COUNTERS_V2 {
        /// Structure version/stamp; use [`NV_GPU_NVLINK_CLEAR_COUNTERS_V2_STAMP`].
        pub version: NvVersion,
        /// Opaque payload (`+4..+0x420`, 0x41C B); not decoded.
        pub payload: Array<[u8; 0x420 - 4]>,
    }
}

nvversion! { NV_GPU_NVLINK_CLEAR_COUNTERS_V1(1) = 24 }
nvversion! { @=NV_GPU_NVLINK_CLEAR_COUNTERS NV_GPU_NVLINK_CLEAR_COUNTERS_V2(2) = 1056 }

nvapi! {
    pub type GPU_NVLINK_ClearCountersFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_NVLINK_CLEAR_COUNTERS) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_NVLINK_ClearCounters` (ID `0x4a0e1abc`; family `GPU`).
    ///
    /// 621.40 handler `0x1801C4DF0`: `(hPhysicalGpu, pParams)`; accepts both
    /// stamps `0x10018` (`NV_GPU_NVLINK_CLEAR_COUNTERS_V1_STAMP`, V1, 24 B)
    /// and `0x20420` (`NV_GPU_NVLINK_CLEAR_COUNTERS_V2_STAMP`, V2, 1056 B)
    /// at `+0`; other stamps return -9. The handler copies V1 payloads into
    /// the V2 layout and strictly re-checks the tier at multiple points. The
    /// default alias [`NV_GPU_NVLINK_CLEAR_COUNTERS`] pins V2.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_NVLINK_ClearCounters;
}

/// Accepted version stamp for `NvAPI_GPU_NVLINK_GetBridgeEEPROMStatus`
/// (`0x10054`, V1, 84 B).
pub const NV_GPU_NVLINK_BRIDGE_EEPROM_STATUS_V1_STAMP: u32 = 0x0001_0054;

nvstruct! {
    /// `NvAPI_GPU_NVLINK_GetBridgeEEPROMStatus` V1 parameter struct (84 B).
    ///
    /// 621.40 handler `0x1801C5FA0` requires stamp `0x10054` at `+0`
    /// (mismatch returns -9). Only the header stamp and total size are
    /// proven; the payload is opaque.
    pub struct NV_GPU_NVLINK_BRIDGE_EEPROM_STATUS_V1 {
        /// Structure version/stamp; use
        /// [`NV_GPU_NVLINK_BRIDGE_EEPROM_STATUS_V1_STAMP`].
        pub version: NvVersion,
        /// Opaque payload (80 B); not decoded.
        pub payload: Array<[u8; 80]>,
    }
}

nvversion! { @=NV_GPU_NVLINK_BRIDGE_EEPROM_STATUS NV_GPU_NVLINK_BRIDGE_EEPROM_STATUS_V1(1) = 84 }

nvapi! {
    pub type GPU_NVLINK_GetBridgeEEPROMStatusFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_NVLINK_BRIDGE_EEPROM_STATUS) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_NVLINK_GetBridgeEEPROMStatus` (ID `0x4b698cdd`; family `GPU`).
    ///
    /// 621.40 handler `0x1801C5FA0`: `(hPhysicalGpu, pParams)`; `pParams`
    /// must carry stamp `0x10054`
    /// (`NV_GPU_NVLINK_BRIDGE_EEPROM_STATUS_V1_STAMP`, V1, 84 B) at `+0`
    /// (else -9). Layout confidence: stamp and size proven; payload opaque.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_NVLINK_GetBridgeEEPROMStatus;
}

/// Accepted V1 stamp for `NvAPI_GPU_NVLINK_GetCaps` (`0x10010`, 16 B).
pub const NV_GPU_NVLINK_CAPS_V1_STAMP: u32 = 0x0001_0010;
/// Accepted V2 stamp for `NvAPI_GPU_NVLINK_GetCaps` (`0x10420`, 1056 B).
/// Both tiers encode struct version 1; the tier suffix distinguishes size.
pub const NV_GPU_NVLINK_CAPS_V2_STAMP: u32 = 0x0001_0420;

nvstruct! {
    /// `NvAPI_GPU_NVLINK_GetCaps` V1 parameter struct (16 B, stamp `0x10010`).
    ///
    /// 621.40 handler `0x1801C6440` delegates to helper `0x1801C4350`, which
    /// accepts stamps `0x10010` and `0x10420` (other stamps return -9) and
    /// re-checks the pair. Only the header stamp and total size are proven;
    /// the payload is opaque.
    pub struct NV_GPU_NVLINK_CAPS_V1 {
        /// Structure version/stamp; use [`NV_GPU_NVLINK_CAPS_V1_STAMP`].
        pub version: NvVersion,
        /// Opaque payload (12 B); not decoded.
        pub payload: Array<[u8; 12]>,
    }
}

nvstruct! {
    /// `NvAPI_GPU_NVLINK_GetCaps` V2 parameter struct (1056 B, stamp `0x10420`).
    ///
    /// Both accepted stamps encode version 1; this tier is the larger
    /// 0x420-byte layout. Only the header stamp and total size are proven;
    /// the payload is opaque.
    pub struct NV_GPU_NVLINK_CAPS_V2 {
        /// Structure version/stamp; use [`NV_GPU_NVLINK_CAPS_V2_STAMP`].
        pub version: NvVersion,
        /// Opaque payload (`+4..+0x420`, 0x41C B); not decoded.
        pub payload: Array<[u8; 0x420 - 4]>,
    }
}

nvversion! { NV_GPU_NVLINK_CAPS_V1(1) = 16 }
nvversion! { @=NV_GPU_NVLINK_CAPS NV_GPU_NVLINK_CAPS_V2(1) = 1056 }

nvapi! {
    pub type GPU_NVLINK_GetCapsFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_NVLINK_CAPS) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_NVLINK_GetCaps` (ID `0xbef1119d`; family `GPU`).
    ///
    /// 621.40 handler `0x1801C6440` forwards `pParams` and its stamp to
    /// helper `0x1801C4350`, which accepts both `0x10010`
    /// (`NV_GPU_NVLINK_CAPS_V1_STAMP`, 16 B) and `0x10420`
    /// (`NV_GPU_NVLINK_CAPS_V2_STAMP`, 1056 B) at `+0`; other stamps return
    /// -9. Both tiers encode struct version 1; the default alias
    /// [`NV_GPU_NVLINK_CAPS`] pins the larger V2 layout.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_NVLINK_GetCaps;
}

/// Accepted V1 stamp for `NvAPI_GPU_NVLINK_GetCounters` (`0x12110`, 8464 B).
pub const NV_GPU_NVLINK_COUNTERS_V1_STAMP: u32 = 0x0001_2110;
/// Accepted V2 stamp for `NvAPI_GPU_NVLINK_GetCounters` (`0x28818`, 34840 B).
pub const NV_GPU_NVLINK_COUNTERS_V2_STAMP: u32 = 0x0002_8818;

nvstruct! {
    /// `NvAPI_GPU_NVLINK_GetCounters` V1 parameter struct (8464 B).
    ///
    /// 621.40 handler `0x1801C6620` accepts stamps `0x12110` and `0x28818`
    /// (other stamps return -9) and copies payloads between the two tiers.
    /// Only the header stamp and total size are proven; payload opaque.
    pub struct NV_GPU_NVLINK_COUNTERS_V1 {
        /// Structure version/stamp; use [`NV_GPU_NVLINK_COUNTERS_V1_STAMP`].
        pub version: NvVersion,
        /// Opaque payload (`+4..+0x2110`, 0x210C B); not decoded.
        pub payload: Array<[u8; 0x2110 - 4]>,
    }
}

nvstruct! {
    /// `NvAPI_GPU_NVLINK_GetCounters` V2 parameter struct (34840 B).
    ///
    /// 621.40 handler `0x1801C6620` accepts stamp `0x28818` and copies
    /// payloads between the two tiers. Only the header stamp and total size
    /// are proven; payload opaque.
    pub struct NV_GPU_NVLINK_COUNTERS_V2 {
        /// Structure version/stamp; use [`NV_GPU_NVLINK_COUNTERS_V2_STAMP`].
        pub version: NvVersion,
        /// Opaque payload (`+4..+0x8818`, 0x8814 B); not decoded.
        pub payload: Array<[u8; 0x8818 - 4]>,
    }
}

nvversion! { NV_GPU_NVLINK_COUNTERS_V1(1) = 8464 }
nvversion! { @=NV_GPU_NVLINK_COUNTERS NV_GPU_NVLINK_COUNTERS_V2(2) = 34840 }

nvapi! {
    pub type GPU_NVLINK_GetCountersFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_NVLINK_COUNTERS) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_NVLINK_GetCounters` (ID `0x1e284692`; family `GPU`).
    ///
    /// 621.40 handler `0x1801C6620`: `(hPhysicalGpu, pParams)`; accepts stamps
    /// `0x12110` (`NV_GPU_NVLINK_COUNTERS_V1_STAMP`, V1, 8464 B) and
    /// `0x28818` (`NV_GPU_NVLINK_COUNTERS_V2_STAMP`, V2, 34840 B) at `+0`;
    /// other stamps return -9. Adapter paths copy payloads between the tiers
    /// and strict checks repeat. The default alias pins V2.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_NVLINK_GetCounters;
}

/// Accepted V1 stamp for `NvAPI_GPU_NVLINK_GetErrorInfo` (`0x10288`, 648 B).
pub const NV_GPU_NVLINK_ERROR_INFO_V1_STAMP: u32 = 0x0001_0288;
/// Accepted V2 stamp for `NvAPI_GPU_NVLINK_GetErrorInfo` (`0x20E10`, 3600 B).
pub const NV_GPU_NVLINK_ERROR_INFO_V2_STAMP: u32 = 0x0002_0E10;

nvstruct! {
    /// `NvAPI_GPU_NVLINK_GetErrorInfo` V1 parameter struct (648 B).
    ///
    /// 621.40 handler `0x1801C7860` accepts stamps `0x10288` and `0x20E10`
    /// (other stamps return -9) and copies payloads between the tiers. Only
    /// the header stamp and total size are proven; payload opaque.
    pub struct NV_GPU_NVLINK_ERROR_INFO_V1 {
        /// Structure version/stamp; use [`NV_GPU_NVLINK_ERROR_INFO_V1_STAMP`].
        pub version: NvVersion,
        /// Opaque payload (`+4..+0x288`, 0x284 B); not decoded.
        pub payload: Array<[u8; 0x288 - 4]>,
    }
}

nvstruct! {
    /// `NvAPI_GPU_NVLINK_GetErrorInfo` V2 parameter struct (3600 B).
    ///
    /// 621.40 handler `0x1801C7860` accepts stamp `0x20E10` and copies
    /// payloads between the tiers. Only the header stamp and total size are
    /// proven; payload opaque.
    pub struct NV_GPU_NVLINK_ERROR_INFO_V2 {
        /// Structure version/stamp; use [`NV_GPU_NVLINK_ERROR_INFO_V2_STAMP`].
        pub version: NvVersion,
        /// Opaque payload (`+4..+0xE10`, 0xE0C B); not decoded.
        pub payload: Array<[u8; 0xE10 - 4]>,
    }
}

nvversion! { NV_GPU_NVLINK_ERROR_INFO_V1(1) = 648 }
nvversion! { @=NV_GPU_NVLINK_ERROR_INFO NV_GPU_NVLINK_ERROR_INFO_V2(2) = 3600 }

nvapi! {
    pub type GPU_NVLINK_GetErrorInfoFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_NVLINK_ERROR_INFO) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_NVLINK_GetErrorInfo` (ID `0xade26f6c`; family `GPU`).
    ///
    /// 621.40 handler `0x1801C7860`: `(hPhysicalGpu, pParams)`; accepts stamps
    /// `0x10288` (`NV_GPU_NVLINK_ERROR_INFO_V1_STAMP`, V1, 648 B) and
    /// `0x20E10` (`NV_GPU_NVLINK_ERROR_INFO_V2_STAMP`, V2, 3600 B) at `+0`;
    /// other stamps return -9. Repeated tier checks cover both layouts. The
    /// default alias pins V2.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_NVLINK_GetErrorInfo;
}

/// Accepted version stamp for `NvAPI_GPU_NVLINK_GetFatalErrorsCount`
/// (`0x1001C`, V1, 28 B).
pub const NV_GPU_NVLINK_FATAL_ERRORS_COUNT_V1_STAMP: u32 = 0x0001_001C;

nvstruct! {
    /// `NvAPI_GPU_NVLINK_GetFatalErrorsCount` V1 parameter struct (28 B).
    ///
    /// 621.40 handler `0x1801C8970` requires stamp `0x1001C` at `+0`
    /// (mismatch returns -9). Only the header stamp and total size are
    /// proven; the payload is opaque.
    pub struct NV_GPU_NVLINK_FATAL_ERRORS_COUNT_V1 {
        /// Structure version/stamp; use
        /// [`NV_GPU_NVLINK_FATAL_ERRORS_COUNT_V1_STAMP`].
        pub version: NvVersion,
        /// Opaque payload (24 B); not decoded.
        pub payload: Array<[u8; 24]>,
    }
}

nvversion! { @=NV_GPU_NVLINK_FATAL_ERRORS_COUNT NV_GPU_NVLINK_FATAL_ERRORS_COUNT_V1(1) = 28 }

nvapi! {
    pub type GPU_NVLINK_GetFatalErrorsCountFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_NVLINK_FATAL_ERRORS_COUNT) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_NVLINK_GetFatalErrorsCount` (ID `0xda6ab68b`; family `GPU`).
    ///
    /// 621.40 handler `0x1801C8970`: `(hPhysicalGpu, pParams)`; `pParams`
    /// must carry stamp `0x1001C`
    /// (`NV_GPU_NVLINK_FATAL_ERRORS_COUNT_V1_STAMP`, V1, 28 B) at `+0`
    /// (else -9). Layout confidence: stamp and size proven; payload opaque.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_NVLINK_GetFatalErrorsCount;
}

/// Accepted V1 stamp for `NvAPI_GPU_NVLINK_GetStatus` (`0x10B08`, 2824 B).
pub const NV_GPU_NVLINK_STATUS_V1_STAMP: u32 = 0x0001_0B08;
/// Accepted V2 stamp for `NvAPI_GPU_NVLINK_GetStatus` (`0x21608`, 5640 B).
pub const NV_GPU_NVLINK_STATUS_V2_STAMP: u32 = 0x0002_1608;

nvstruct! {
    /// `NvAPI_GPU_NVLINK_GetStatus` V1 parameter struct (2824 B).
    ///
    /// 621.40 handler `0x1801C9310` accepts stamps `0x10B08` and `0x21608`
    /// (other stamps return -9); both tiers branch at offset `+0`. Only the
    /// header stamp and total size are proven; payload opaque.
    pub struct NV_GPU_NVLINK_STATUS_V1 {
        /// Structure version/stamp; use [`NV_GPU_NVLINK_STATUS_V1_STAMP`].
        pub version: NvVersion,
        /// Opaque payload (`+4..+0xB08`, 0xB04 B); not decoded.
        pub payload: Array<[u8; 0xB08 - 4]>,
    }
}

nvstruct! {
    /// `NvAPI_GPU_NVLINK_GetStatus` V2 parameter struct (5640 B).
    ///
    /// 621.40 handler `0x1801C9310` accepts stamp `0x21608`. Only the header
    /// stamp and total size are proven; payload opaque.
    pub struct NV_GPU_NVLINK_STATUS_V2 {
        /// Structure version/stamp; use [`NV_GPU_NVLINK_STATUS_V2_STAMP`].
        pub version: NvVersion,
        /// Opaque payload (`+4..+0x1608`, 0x1604 B); not decoded.
        pub payload: Array<[u8; 0x1608 - 4]>,
    }
}

nvversion! { NV_GPU_NVLINK_STATUS_V1(1) = 2824 }
nvversion! { @=NV_GPU_NVLINK_STATUS NV_GPU_NVLINK_STATUS_V2(2) = 5640 }

nvapi! {
    pub type GPU_NVLINK_GetStatusFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_NVLINK_STATUS) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_NVLINK_GetStatus` (ID `0xc72a38e3`; family `GPU`).
    ///
    /// 621.40 handler `0x1801C9310`: `(hPhysicalGpu, pParams)`; accepts stamps
    /// `0x10B08` (`NV_GPU_NVLINK_STATUS_V1_STAMP`, V1, 2824 B) and `0x21608`
    /// (`NV_GPU_NVLINK_STATUS_V2_STAMP`, V2, 5640 B) at `+0`; other stamps
    /// return -9. Both tiers are accepted at offset 0 and the handler has a
    /// second layout path for the V1 stamp. The default alias pins V2.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_NVLINK_GetStatus;
}

// ---------------------------------------------------------------------------
// GPU QueryFanSpinSenseSupport (corrected 3-argument ABI)
// ---------------------------------------------------------------------------

/// Accepted version stamp for `NvAPI_GPU_QueryFanSpinSenseSupport`
/// (`0x10058`, V1, 88 B).
pub const NV_GPU_QUERY_FAN_SPIN_SENSE_SUPPORT_V1_STAMP: u32 = 0x0001_0058;

nvstruct! {
    /// `NvAPI_GPU_QueryFanSpinSenseSupport` V1 parameter struct (88 B).
    ///
    /// 621.40 handler `0x1801FBD40` requires stamp `0x10058` at `+0`
    /// (mismatch returns -9) and writes an output dword at `+4`; the
    /// remaining 80 bytes are opaque.
    pub struct NV_GPU_QUERY_FAN_SPIN_SENSE_SUPPORT_V1 {
        /// Structure version/stamp; use
        /// [`NV_GPU_QUERY_FAN_SPIN_SENSE_SUPPORT_V1_STAMP`].
        pub version: NvVersion,
        /// Output dword written at `+4`; semantics not further decoded.
        pub output: u32,
        /// Opaque payload (80 B); not decoded.
        pub payload: Array<[u8; 80]>,
    }
}

nvversion! { @=NV_GPU_QUERY_FAN_SPIN_SENSE_SUPPORT NV_GPU_QUERY_FAN_SPIN_SENSE_SUPPORT_V1(1) = 88 }

nvapi! {
    pub type GPU_QueryFanSpinSenseSupportFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, scalar: u32, pParams: *mut NV_GPU_QUERY_FAN_SPIN_SENSE_SUPPORT) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_QueryFanSpinSenseSupport` (ID `0xfd871348`; family `GPU`).
    ///
    /// 621.40 handler `0x1801FBD40`: ABI corrected from static handler
    /// evidence. The handler maps `r8` to `pParams`, `edx` to a scalar input
    /// and `rcx` to the physical GPU handle, i.e. it takes three arguments
    /// `(hPhysicalGpu, scalar: u32, pParams)`; the earlier 2-argument generic
    /// wrapper would have passed `pParams` in `rdx` and misstated the ABI.
    /// `pParams` stamp must be `0x10058`
    /// (`NV_GPU_QUERY_FAN_SPIN_SENSE_SUPPORT_V1_STAMP`, V1, 88 B) at `+0`
    /// (else -9); the handler writes output at `+4`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_QueryFanSpinSenseSupport;
}

// ---------------------------------------------------------------------------
// NGX family
// ---------------------------------------------------------------------------

/// Accepted version stamp for `NvAPI_NGX_GetDriverFeatureSupport`
/// (`0x10120`, V1, 288 B).
pub const NV_NGX_DRIVER_FEATURE_SUPPORT_V1_STAMP: u32 = 0x0001_0120;
/// Feature ID compared against `entry+0` by the 621.40 handler (not a header
/// magic gate; the header gate is the version stamp `0x10120`).
pub const NV_NGX_FEATURE_ID_836AF07B: u32 = 0x836A_F07B;
/// Feature ID compared against `entry+0` by the 621.40 handler.
pub const NV_NGX_FEATURE_ID_343DCF: u32 = 0x0034_3DCF;
/// Feature ID compared against `entry+0` by the 621.40 handler.
pub const NV_NGX_FEATURE_ID_429A2D34: u32 = 0x429A_2D34;

nvstruct! {
    /// One 16-byte feature entry of `NvAPI_NGX_GetDriverFeatureSupport`.
    ///
    /// 621.40 handler `0x18037BA90` compares the feature ID at entry `+0`
    /// (table `+8` for entry 0) against the queried feature IDs and sets bit 0
    /// of the result flags at entry `+4` (table `+0xC` for entry 0) when the
    /// feature is supported.
    pub struct NV_NGX_DRIVER_FEATURE_SUPPORT_ENTRY_V1 {
        /// Queried feature ID (entry `+0` / table `+8`).
        pub feature_id: u32,
        /// Result flags (entry `+4` / table `+0xC`); handler sets bit 0 for
        /// a supported feature.
        pub result_flags: u32,
        /// Reserved/opaque dword pair (entry `+8..+0x10`).
        pub reserved: Padding<[u8; 8]>,
    }
}

nvstruct! {
    /// `NvAPI_NGX_GetDriverFeatureSupport` V1 parameter struct (288 B).
    ///
    /// 621.40 handler `0x18037BA90` requires stamp `0x10120` at `+0`
    /// (mismatch returns -9), requires `count` at `+4` `<= 0x10`, and processes
    /// 16-byte feature entries starting at `+8` (feature ID at `+8`, result
    /// flags at `+0xC`). The 24 trailing bytes after the 16-entry capacity
    /// (`+0x108..+0x120`) are opaque padding. The magic-looking values
    /// `0x836AF07B`, `0x343DCF` and `0x429A2D34` are queried feature IDs, not
    /// a header magic gate.
    pub struct NV_NGX_DRIVER_FEATURE_SUPPORT_V1 {
        /// Structure version/stamp; use
        /// [`NV_NGX_DRIVER_FEATURE_SUPPORT_V1_STAMP`].
        pub version: NvVersion,
        /// Entry count dword at `+4`; handler requires `<= 0x10`.
        pub count: u32,
        /// Up to 16 16-byte feature entries starting at `+8`.
        pub entries: Array<[NV_NGX_DRIVER_FEATURE_SUPPORT_ENTRY_V1; 16]>,
        /// Opaque trailing bytes (`+0x108..+0x120`, 24 B).
        pub tail: Padding<[u8; 24]>,
    }
}

nvversion! { @=NV_NGX_DRIVER_FEATURE_SUPPORT NV_NGX_DRIVER_FEATURE_SUPPORT_V1(1) = 288 }

nvapi! {
    pub type NGX_GetDriverFeatureSupportFn = extern "C" fn(pSupport: *mut NV_NGX_DRIVER_FEATURE_SUPPORT) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_NGX_GetDriverFeatureSupport` (ID `0x6194b19d`; family `NGX`).
    ///
    /// 621.40 handler `0x18037BA90` (620.73.04 shim handler `0x7ddc0`):
    /// single parameter, a versioned struct pointer; stamp must be `0x10120`
    /// (`NV_NGX_DRIVER_FEATURE_SUPPORT_V1_STAMP`, V1, 288 B) at `+0`
    /// (mismatch returns -9). Count at `+4` must be `<= 16`; each 16-byte
    /// feature entry starts at `+8` (feature ID at entry `+0`, result flags at
    /// entry `+4`). The queried feature IDs `0x836AF07B`, `0x343DCF` and
    /// `0x429A2D34` are compared against entry feature IDs and set bit 0 of
    /// the matching entry's result flags; they are not a header magic gate.
    /// No GPU handle parameter.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_NGX_GetDriverFeatureSupport;
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::{offset_of, size_of};

    #[test]
    fn diag_struct_sizes_offsets_stamps_and_defaults() {
        assert_eq!(size_of::<NV_DIAG_EDC_INFO>(), 32);
        assert_eq!(offset_of!(NV_DIAG_EDC_INFO, version), 0);
        assert_eq!(NV_DIAG_EDC_INFO_V1_STAMP, 0x10020);
        assert_eq!(
            NvVersion::new(size_of::<NV_DIAG_EDC_INFO>(), 1).data,
            NV_DIAG_EDC_INFO_V1_STAMP
        );
        assert_eq!(
            NV_DIAG_EDC_INFO::default().version.data,
            NV_DIAG_EDC_INFO_V1_STAMP
        );

        assert_eq!(size_of::<NV_DIAG_RC_ERROR_DATA>(), 12);
        assert_eq!(offset_of!(NV_DIAG_RC_ERROR_DATA, version), 0);
        assert_eq!(offset_of!(NV_DIAG_RC_ERROR_DATA, bit_selector), 4);
        assert_eq!(offset_of!(NV_DIAG_RC_ERROR_DATA, error_data), 8);
        assert_eq!(NV_DIAG_RC_ERROR_DATA_V1_STAMP, 0x1000C);
        assert_eq!(
            NV_DIAG_RC_ERROR_DATA::default().version.data,
            NV_DIAG_RC_ERROR_DATA_V1_STAMP
        );

        assert_eq!(size_of::<NV_DIAG_DIAGNOSTIC_DATA>(), 120);
        assert_eq!(offset_of!(NV_DIAG_DIAGNOSTIC_DATA, version), 0);
        assert_eq!(offset_of!(NV_DIAG_DIAGNOSTIC_DATA, mode), 4);
        assert_eq!(offset_of!(NV_DIAG_DIAGNOSTIC_DATA, size), 8);
        assert_eq!(offset_of!(NV_DIAG_DIAGNOSTIC_DATA, buffer), 0x10);
        assert_eq!(NV_DIAG_DIAGNOSTIC_DATA_V1_STAMP, 0x10078);
        assert_eq!(
            NV_DIAG_DIAGNOSTIC_DATA::default().version.data,
            NV_DIAG_DIAGNOSTIC_DATA_V1_STAMP
        );

        assert_eq!(size_of::<NV_DIAG_GC6_DEBUG_INFO_V1>(), 8);
        assert_eq!(size_of::<NV_DIAG_GC6_DEBUG_INFO_V2>(), 12);
        assert_eq!(offset_of!(NV_DIAG_GC6_DEBUG_INFO_V2, extra_output), 8);
        assert_eq!(NV_DIAG_GC6_DEBUG_INFO_V1_STAMP, 0x10008);
        assert_eq!(NV_DIAG_GC6_DEBUG_INFO_V2_STAMP, 0x2000C);
        assert_eq!(
            NvVersion::new(size_of::<NV_DIAG_GC6_DEBUG_INFO_V1>(), 1).data,
            NV_DIAG_GC6_DEBUG_INFO_V1_STAMP
        );
        assert_eq!(NV_DIAG_GC6_DEBUG_INFO::default().version.data, 0x2000C);

        assert_eq!(size_of::<NV_DIAG_INTERNAL_THERMAL_SENSOR_INFO>(), 20);
        assert_eq!(NV_DIAG_INTERNAL_THERMAL_SENSOR_INFO_V1_STAMP, 0x10014);
        assert_eq!(
            NV_DIAG_INTERNAL_THERMAL_SENSOR_INFO::default().version.data,
            NV_DIAG_INTERNAL_THERMAL_SENSOR_INFO_V1_STAMP
        );

        assert_eq!(size_of::<NV_DIAG_PEX_COUNTERS>(), 80);
        assert_eq!(NV_DIAG_PEX_COUNTERS_V1_STAMP, 0x10050);
        assert_eq!(
            NV_DIAG_PEX_COUNTERS::default().version.data,
            NV_DIAG_PEX_COUNTERS_V1_STAMP
        );

        assert_eq!(size_of::<NV_DIAG_THERMAL_SENSOR_INFO>(), 12);
        assert_eq!(offset_of!(NV_DIAG_THERMAL_SENSOR_INFO, selector), 4);
        assert_eq!(offset_of!(NV_DIAG_THERMAL_SENSOR_INFO, sensor_value), 8);
        assert_eq!(NV_DIAG_THERMAL_SENSOR_INFO_V1_STAMP, 0x1000C);
        assert_eq!(
            NV_DIAG_THERMAL_SENSOR_INFO::default().version.data,
            NV_DIAG_THERMAL_SENSOR_INFO_V1_STAMP
        );
    }

    #[test]
    fn gps_struct_sizes_offsets_stamps_and_defaults() {
        assert_eq!(size_of::<NV_GPS_CTRL>(), 32);
        assert_eq!(offset_of!(NV_GPS_CTRL, version), 0);
        assert_eq!(offset_of!(NV_GPS_CTRL, input), 4);
        assert_eq!(offset_of!(NV_GPS_CTRL, output0), 0x10);
        assert_eq!(offset_of!(NV_GPS_CTRL, output1), 0x18);
        assert_eq!(NV_GPS_CTRL_V1_STAMP, 0x10020);
        assert_eq!(NV_GPS_CTRL::default().version.data, NV_GPS_CTRL_V1_STAMP);

        assert_eq!(size_of::<NV_GPS_FRM_DATA>(), 520);
        assert_eq!(offset_of!(NV_GPS_FRM_DATA, version), 0);
        assert_eq!(offset_of!(NV_GPS_FRM_DATA, status_byte), 4);
        assert_eq!(offset_of!(NV_GPS_FRM_DATA, frame_data), 6);
        assert_eq!(NV_GPS_FRM_DATA_V1_STAMP, 0x10208);
        assert_eq!(
            NV_GPS_FRM_DATA::default().version.data,
            NV_GPS_FRM_DATA_V1_STAMP
        );

        assert_eq!(size_of::<NV_GPS_PERF_SENSORS>(), 152);
        assert_eq!(offset_of!(NV_GPS_PERF_SENSORS, version), 0);
        assert_eq!(offset_of!(NV_GPS_PERF_SENSORS, identity), 4);
        assert_eq!(offset_of!(NV_GPS_PERF_SENSORS, identity_ext), 8);
        assert_eq!(offset_of!(NV_GPS_PERF_SENSORS, input_value_lo), 12);
        assert_eq!(offset_of!(NV_GPS_PERF_SENSORS, input_value_hi), 16);
        assert_eq!(offset_of!(NV_GPS_PERF_SENSORS, output), 20);
        assert_eq!(NV_GPS_PERF_SENSORS_V1_STAMP, 0x10098);
        assert_eq!(
            NV_GPS_PERF_SENSORS::default().version.data,
            NV_GPS_PERF_SENSORS_V1_STAMP
        );
    }

    #[test]
    fn gpu_client_and_fan_struct_sizes_offsets_stamps_and_defaults() {
        // Magic-gated ClientFanPoliciesGetStatus table (60 B; low-16 magic
        // does not bound the 12-byte-entry table).
        assert_eq!(size_of::<NV_GPU_CLIENT_FAN_POLICIES_STATUS_ENTRY_V1>(), 12);
        assert_eq!(size_of::<NV_GPU_CLIENT_FAN_POLICIES_STATUS>(), 60);
        assert_eq!(offset_of!(NV_GPU_CLIENT_FAN_POLICIES_STATUS, version), 0);
        assert_eq!(offset_of!(NV_GPU_CLIENT_FAN_POLICIES_STATUS, count), 4);
        assert_eq!(offset_of!(NV_GPU_CLIENT_FAN_POLICIES_STATUS, entries), 0x0C);
        assert_eq!(NV_GPU_CLIENT_FAN_POLICIES_STATUS_MAGIC, 0x10038);
        assert_eq!(NV_GPU_CLIENT_FAN_POLICIES_STATUS_SIZE, 60);
        assert_eq!(NV_GPU_CLIENT_FAN_POLICIES_STATUS::MAGIC, 0x10038);
        assert_eq!(
            NV_GPU_CLIENT_FAN_POLICIES_STATUS::default().version,
            0x10038
        );
        assert_eq!(
            NV_GPU_CLIENT_FAN_POLICIES_STATUS::default().version,
            NV_GPU_CLIENT_FAN_POLICIES_STATUS_MAGIC
        );

        assert_eq!(size_of::<NV_GPU_CLIENT_ILLUM_DEVICES_CONTROL>(), 0x1348);
        assert_eq!(offset_of!(NV_GPU_CLIENT_ILLUM_DEVICES_CONTROL, count), 4);
        assert_eq!(NV_GPU_CLIENT_ILLUM_DEVICES_CONTROL_V1_STAMP, 0x11348);
        assert_eq!(
            NV_GPU_CLIENT_ILLUM_DEVICES_CONTROL::default().version.data,
            0x11348
        );

        assert_eq!(size_of::<NV_GPU_CLIENT_ILLUM_DEVICES_INFO>(), 0x1148);
        assert_eq!(offset_of!(NV_GPU_CLIENT_ILLUM_DEVICES_INFO, count), 4);
        assert_eq!(NV_GPU_CLIENT_ILLUM_DEVICES_INFO_V1_STAMP, 0x11148);
        assert_eq!(
            NV_GPU_CLIENT_ILLUM_DEVICES_INFO::default().version.data,
            0x11148
        );

        assert_eq!(size_of::<NV_GPU_CLIENT_ILLUM_ZONES_CONTROL>(), 0x194C);
        assert_eq!(offset_of!(NV_GPU_CLIENT_ILLUM_ZONES_CONTROL, count), 4);
        assert_eq!(offset_of!(NV_GPU_CLIENT_ILLUM_ZONES_CONTROL, counter), 8);
        assert_eq!(offset_of!(NV_GPU_CLIENT_ILLUM_ZONES_CONTROL, data), 0x54);
        assert_eq!(NV_GPU_CLIENT_ILLUM_ZONES_CONTROL_V1_STAMP, 0x1194C);
        assert_eq!(
            NV_GPU_CLIENT_ILLUM_ZONES_CONTROL::default().version.data,
            0x1194C
        );

        assert_eq!(size_of::<NV_GPU_CLIENT_ILLUM_ZONES_INFO>(), 0x11C8);
        assert_eq!(offset_of!(NV_GPU_CLIENT_ILLUM_ZONES_INFO, count), 4);
        assert_eq!(NV_GPU_CLIENT_ILLUM_ZONES_INFO_V1_STAMP, 0x111C8);
        assert_eq!(
            NV_GPU_CLIENT_ILLUM_ZONES_INFO::default().version.data,
            0x111C8
        );

        assert_eq!(size_of::<NV_GPU_FAN_ARBITER_INFO>(), 0xAA8);
        assert_eq!(NV_GPU_FAN_ARBITER_INFO_V1_STAMP, 0x10AA8);
        assert_eq!(NV_GPU_FAN_ARBITER_INFO::default().version.data, 0x10AA8);

        assert_eq!(size_of::<NV_GPU_FAN_ARBITER_STATUS>(), 0xAA8);
        assert_eq!(NV_GPU_FAN_ARBITER_STATUS_V1_STAMP, 0x10AA8);
        assert_eq!(NV_GPU_FAN_ARBITER_STATUS::default().version.data, 0x10AA8);

        assert_eq!(size_of::<NV_GPU_FAN_PMUMON_FAN_COOLERS_SAMPLES>(), 0xDEB8);
        assert_eq!(
            offset_of!(NV_GPU_FAN_PMUMON_FAN_COOLERS_SAMPLES, count),
            0x10
        );
        assert_eq!(NV_GPU_FAN_PMUMON_FAN_COOLERS_SAMPLES_V1_STAMP, 0x1DEB8);
        assert_eq!(
            NV_GPU_FAN_PMUMON_FAN_COOLERS_SAMPLES::default()
                .version
                .data,
            0x1DEB8
        );

        assert_eq!(size_of::<NV_GPU_FAN_POLICY_INFO>(), 0x928);
        assert_eq!(NV_GPU_FAN_POLICY_INFO_V1_STAMP, 0x10928);
        assert_eq!(NV_GPU_FAN_POLICY_INFO::default().version.data, 0x10928);

        assert_eq!(size_of::<NV_GPU_FAN_POLICY_STATUS>(), 0x8A8);
        assert_eq!(offset_of!(NV_GPU_FAN_POLICY_STATUS, flags), 4);
        assert_eq!(NV_GPU_FAN_POLICY_STATUS_V1_STAMP, 0x108A8);
        assert_eq!(NV_GPU_FAN_POLICY_STATUS::default().version.data, 0x108A8);

        assert_eq!(size_of::<NV_GPU_FAN_TEST_INFO>(), 0x8A8);
        assert_eq!(NV_GPU_FAN_TEST_INFO_V1_STAMP, 0x108A8);
        assert_eq!(NV_GPU_FAN_TEST_INFO::default().version.data, 0x108A8);
    }

    #[test]
    fn gpu_illum_and_nvlink_struct_sizes_offsets_stamps_and_defaults() {
        assert_eq!(size_of::<NV_GPU_ILLUM_DEVICES_CONTROL>(), 0xB48);
        assert_eq!(offset_of!(NV_GPU_ILLUM_DEVICES_CONTROL, flags), 4);
        assert_eq!(NV_GPU_ILLUM_DEVICES_CONTROL_V1_STAMP, 0x10B48);
        assert_eq!(
            NV_GPU_ILLUM_DEVICES_CONTROL::default().version.data,
            0x10B48
        );

        assert_eq!(size_of::<NV_GPU_ILLUM_DEVICES_INFO>(), 0x1148);
        assert_eq!(NV_GPU_ILLUM_DEVICES_INFO_V1_STAMP, 0x11148);
        assert_eq!(NV_GPU_ILLUM_DEVICES_INFO::default().version.data, 0x11148);

        assert_eq!(size_of::<NV_GPU_ILLUM_ZONES_CONTROL>(), 0x194C);
        assert_eq!(offset_of!(NV_GPU_ILLUM_ZONES_CONTROL, flags), 4);
        assert_eq!(NV_GPU_ILLUM_ZONES_CONTROL_V1_STAMP, 0x1194C);
        assert_eq!(NV_GPU_ILLUM_ZONES_CONTROL::default().version.data, 0x1194C);

        assert_eq!(size_of::<NV_GPU_ILLUM_ZONES_INFO>(), 0x11C8);
        assert_eq!(NV_GPU_ILLUM_ZONES_INFO_V1_STAMP, 0x111C8);
        assert_eq!(NV_GPU_ILLUM_ZONES_INFO::default().version.data, 0x111C8);

        assert_eq!(size_of::<NV_GPU_NVLINK_CLEAR_COUNTERS_V1>(), 24);
        assert_eq!(size_of::<NV_GPU_NVLINK_CLEAR_COUNTERS_V2>(), 1056);
        assert_eq!(NV_GPU_NVLINK_CLEAR_COUNTERS_V1_STAMP, 0x10018);
        assert_eq!(NV_GPU_NVLINK_CLEAR_COUNTERS_V2_STAMP, 0x20420);
        assert_eq!(
            NvVersion::new(size_of::<NV_GPU_NVLINK_CLEAR_COUNTERS_V1>(), 1).data,
            NV_GPU_NVLINK_CLEAR_COUNTERS_V1_STAMP
        );
        assert_eq!(
            NV_GPU_NVLINK_CLEAR_COUNTERS::default().version.data,
            0x20420
        );

        assert_eq!(size_of::<NV_GPU_NVLINK_BRIDGE_EEPROM_STATUS>(), 0x54);
        assert_eq!(NV_GPU_NVLINK_BRIDGE_EEPROM_STATUS_V1_STAMP, 0x10054);
        assert_eq!(
            NV_GPU_NVLINK_BRIDGE_EEPROM_STATUS::default().version.data,
            0x10054
        );

        assert_eq!(size_of::<NV_GPU_NVLINK_CAPS_V1>(), 16);
        assert_eq!(size_of::<NV_GPU_NVLINK_CAPS_V2>(), 1056);
        assert_eq!(NV_GPU_NVLINK_CAPS_V1_STAMP, 0x10010);
        assert_eq!(NV_GPU_NVLINK_CAPS_V2_STAMP, 0x10420);
        assert_eq!(
            NvVersion::new(size_of::<NV_GPU_NVLINK_CAPS_V1>(), 1).data,
            NV_GPU_NVLINK_CAPS_V1_STAMP
        );
        assert_eq!(NV_GPU_NVLINK_CAPS::default().version.data, 0x10420);
        // Both tiers encode structural version 1; only the size differs.
        assert_eq!(
            NvVersion::new(size_of::<NV_GPU_NVLINK_CAPS_V1>(), 1).version(),
            1
        );
        assert_eq!(NV_GPU_NVLINK_CAPS_V2::default().version.version(), 1);

        assert_eq!(size_of::<NV_GPU_NVLINK_COUNTERS_V1>(), 8464);
        assert_eq!(size_of::<NV_GPU_NVLINK_COUNTERS_V2>(), 34840);
        assert_eq!(NV_GPU_NVLINK_COUNTERS_V1_STAMP, 0x12110);
        assert_eq!(NV_GPU_NVLINK_COUNTERS_V2_STAMP, 0x28818);
        assert_eq!(
            NvVersion::new(size_of::<NV_GPU_NVLINK_COUNTERS_V1>(), 1).data,
            NV_GPU_NVLINK_COUNTERS_V1_STAMP
        );
        assert_eq!(NV_GPU_NVLINK_COUNTERS::default().version.data, 0x28818);

        assert_eq!(size_of::<NV_GPU_NVLINK_ERROR_INFO_V1>(), 648);
        assert_eq!(size_of::<NV_GPU_NVLINK_ERROR_INFO_V2>(), 3600);
        assert_eq!(NV_GPU_NVLINK_ERROR_INFO_V1_STAMP, 0x10288);
        assert_eq!(NV_GPU_NVLINK_ERROR_INFO_V2_STAMP, 0x20E10);
        assert_eq!(
            NvVersion::new(size_of::<NV_GPU_NVLINK_ERROR_INFO_V1>(), 1).data,
            NV_GPU_NVLINK_ERROR_INFO_V1_STAMP
        );
        assert_eq!(NV_GPU_NVLINK_ERROR_INFO::default().version.data, 0x20E10);

        assert_eq!(size_of::<NV_GPU_NVLINK_FATAL_ERRORS_COUNT>(), 28);
        assert_eq!(NV_GPU_NVLINK_FATAL_ERRORS_COUNT_V1_STAMP, 0x1001C);
        assert_eq!(
            NV_GPU_NVLINK_FATAL_ERRORS_COUNT::default().version.data,
            0x1001C
        );

        assert_eq!(size_of::<NV_GPU_NVLINK_STATUS_V1>(), 2824);
        assert_eq!(size_of::<NV_GPU_NVLINK_STATUS_V2>(), 5640);
        assert_eq!(NV_GPU_NVLINK_STATUS_V1_STAMP, 0x10B08);
        assert_eq!(NV_GPU_NVLINK_STATUS_V2_STAMP, 0x21608);
        assert_eq!(
            NvVersion::new(size_of::<NV_GPU_NVLINK_STATUS_V1>(), 1).data,
            NV_GPU_NVLINK_STATUS_V1_STAMP
        );
        assert_eq!(NV_GPU_NVLINK_STATUS::default().version.data, 0x21608);
    }

    #[test]
    fn query_fan_spin_sense_and_ngx_structs_and_abis() {
        assert_eq!(size_of::<NV_GPU_QUERY_FAN_SPIN_SENSE_SUPPORT>(), 88);
        assert_eq!(offset_of!(NV_GPU_QUERY_FAN_SPIN_SENSE_SUPPORT, version), 0);
        assert_eq!(offset_of!(NV_GPU_QUERY_FAN_SPIN_SENSE_SUPPORT, output), 4);
        assert_eq!(NV_GPU_QUERY_FAN_SPIN_SENSE_SUPPORT_V1_STAMP, 0x10058);
        assert_eq!(
            NV_GPU_QUERY_FAN_SPIN_SENSE_SUPPORT::default().version.data,
            0x10058
        );

        // Corrected 3-argument handler ABI: (handle, scalar in edx, pParams in r8).
        extern "C" fn dummy(
            _h: NvPhysicalGpuHandle,
            _scalar: u32,
            _params: *mut NV_GPU_QUERY_FAN_SPIN_SENSE_SUPPORT,
        ) -> NvAPI_Status {
            0
        }
        let _: GPU_QueryFanSpinSenseSupportFn = dummy;
        let _: unsafe fn(
            NvPhysicalGpuHandle,
            u32,
            *mut NV_GPU_QUERY_FAN_SPIN_SENSE_SUPPORT,
        ) -> NvAPI_Status = NvAPI_GPU_QueryFanSpinSenseSupport;

        assert_eq!(size_of::<NV_NGX_DRIVER_FEATURE_SUPPORT_ENTRY_V1>(), 16);
        assert_eq!(size_of::<NV_NGX_DRIVER_FEATURE_SUPPORT>(), 288);
        assert_eq!(offset_of!(NV_NGX_DRIVER_FEATURE_SUPPORT, version), 0);
        assert_eq!(offset_of!(NV_NGX_DRIVER_FEATURE_SUPPORT, count), 4);
        assert_eq!(offset_of!(NV_NGX_DRIVER_FEATURE_SUPPORT, entries), 8);
        assert_eq!(offset_of!(NV_NGX_DRIVER_FEATURE_SUPPORT, tail), 0x108);
        assert_eq!(
            offset_of!(NV_NGX_DRIVER_FEATURE_SUPPORT_ENTRY_V1, feature_id),
            0
        );
        assert_eq!(
            offset_of!(NV_NGX_DRIVER_FEATURE_SUPPORT_ENTRY_V1, result_flags),
            4
        );
        assert_eq!(NV_NGX_DRIVER_FEATURE_SUPPORT_V1_STAMP, 0x10120);
        assert_eq!(
            NV_NGX_DRIVER_FEATURE_SUPPORT::default().version.data,
            0x10120
        );
        assert_eq!(NV_NGX_FEATURE_ID_836AF07B, 0x836AF07B);
        assert_eq!(NV_NGX_FEATURE_ID_343DCF, 0x00343DCF);
        assert_eq!(NV_NGX_FEATURE_ID_429A2D34, 0x429A2D34);
    }
}
