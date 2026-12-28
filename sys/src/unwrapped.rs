//! Raw ABI bindings for the 400 Linux-shim-resolved NVAPI IDs that had no
//! `nvapi-sys` wrapper at the time of the 620.73.04 QI coverage audit
//! (`09-gap-fill-2-qi-matrix`, remediation `qi_unwrapped.json`), updated by the
//! 2026 621.40 raw-version audit remediation.
//!
//! # Coverage and remediation state
//!
//! * **400** Linux-620 QI IDs are inventoried in [`UNWRAPPED_APIS`].
//! * **334** wrappers that had missing/partial version/magic packaging were
//!   split into the `unwrapped::*` group modules and now carry typed caller
//!   structs, stamp/magic constants, multi-tier defaults and tests derived from
//!   the 621.40 handler audit. Their payload fields are modeled only as far as
//!   documented there (many `NvAPI_Unnamed_*` payloads are intentionally
//!   opaque; a typed header is not a claim that field semantics are decoded).
//! * **45** raw wrappers remain in this file; all are `NOT_APPLICABLE` in that
//!   audit (621.40 stub/shared stub or no caller-struct version/magic gate).
//!   They remain raw placeholders — many still have opaque payload semantics.
//! * **5** `Unknown_*` IDs have QI resolution constants/helpers only
//!   ([`UNKNOWN_API_ENTRIES`], [`query_unknown_api`]); no call signature is
//!   fabricated for them.
//!
//! # Raw ABI contract (not a safe API)
//!
//! These are **raw ABI entry points**, not high-level safe APIs. The caller
//! supplies any version-stamped parameter struct, validates bounds, and is
//! responsible for checking the handler's version/stamp acceptance; acceptance
//! varies by ID and driver generation. None of these wrappers is exposed as a
//! safe write API. In particular, `Set*`, `Reset*`, `Enable*`, `*Inject`,
//! `Test*`, `SetControl`, `SpbControl`, `GPS_Ctrl`/`GPS_SetPM1Available` and
//! similar entries are raw/mutating surfaces and remain unqualified.
//!
//! ## Declared signature policy
//!
//! * `NvAPI_GPU_*` (and the 113 opaque `NvAPI_Unnamed_*` IDs) default to the
//!   standard device convention
//!   `extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut c_void) -> NvAPI_Status`.
//!   This is a raw placeholder for a version-stamped/opaque parameter struct.
//! * Handlers whose 620.73.04 shim disassembly proves a different shape use the
//!   exact observed signature and are documented per entry:
//!   `NvAPI_GPU_GetPerfClockControl` (`h, out0*, out1*, out2*`),
//!   `NvAPI_GPU_SetPerfClockControl` (`h, u32, u32, u32`),
//!   `NvAPI_GPU_GetPerfFstate` (`h, out_byte0*, out_byte1*, out_dword*`),
//!   `NvAPI_GPU_GetPstatesEx` (`h, params*, flags`),
//!   `NvAPI_GPU_GetPowerConnectorStatus` (`h, out0*, out1*, out2*`),
//!   the 6 `NvAPI_GPS_*` DriverInvoker/global entries (no GPU handle),
//!   all 9 `NvAPI_SYS_*` entries (single versioned struct pointer except
//!   `SYS_SpbControl`'s `(u32, u32, *mut c_void)`),
//!   the `NvAPI_Diag_*`/`NvAPI_DIAG_*` entries (1, 2 or 3 args as documented),
//!   `NvAPI_NGX_GetDriverFeatureSupport` (single pointer), and
//!   `NvAPI_EnumPhysicalGPUsInternal` (handle array + count pointer).
//! * `NvAPI_SwInstr_*` handlers are all `-104` stubs on 620.73.04 with no
//!   argument access; a single opaque `*mut c_void` placeholder is declared and
//!   the unknown signature is explicitly documented.
//! * The 5 `Unknown_*` entries expose only [`UNKNOWN_API_ENTRIES`] and
//!   [`query_unknown_api`]/per-ID helpers. They are not given call signatures.
//!
//! The 9 `NvAPI_SYS_*` signatures and the GPS/Diag/NGX/Enum overrides were
//! derived from the 620.73.04 `libnvidia-api.so.1` handler disassembly captured
//! by the audit (handler VAs cited per entry; the 09-gap-fill-2/3 reports do
//! not publish full SYS argument lists). In particular the 6 `NvAPI_GPS_*`
//! handlers are DriverInvoker/global single-argument APIs and do **not** take
//! an `NvPhysicalGpuHandle`; declaring a handle there would misstate the ABI,
//! so their exact observed single-argument signatures are used instead of the
//! generic GPU convention. All unlisted `NvAPI_GPU_*` / `NvAPI_Unnamed_*`
//! entries keep the generic `(hPhysicalGpu, pParams)` placeholder. See
//! `docs/reverse-engineering/nvapi/linux-version-coverage-audit.md` §4 for the
//! Linux-only IDs (`0xBF75A81E`, `0x4E0B05ED`, `0x7B9681DA`).
//!
//! All wrapper doc comments cite the audit matrix fields
//! (`handler_va`, `accepted_stamps`, `rm_cmd`); high-value live handler results
//! from `09-gap-fill-1.stage2a-archive.md` §4.1 and `09-gap-fill-2.md` §2.2 are
//! called out where they change the safety/callability assessment.
//!
//! # High-level structured read-only helpers
//!
//! The companion `nvapi` crate exposes safe read-only helpers only for entry
//! points whose protocol is established:
//! High-level crate (`nvapi`) read-only helpers:
//! `nvapi::driver_and_branch_version_ex`,
//! `nvapi::PhysicalGpu::perf_clock_control`,
//! `nvapi::PhysicalGpu::power_connector_status`,
//! `nvapi::PhysicalGpu::perf_vf_tables_info` (raw counts + raw buffer; record
//! entry layouts remain unmodeled),
//! `nvapi::PhysicalGpu::pcie_info` / `pcie_ltr_info` /
//! `pcie_link_switch_error_info`,
//! `nvapi::PhysicalGpu::vbios_oem_info` / `vbios_mxm_version`, and
//! `nvapi::PhysicalGpu::volt_policies_info` / `volt_policies_status`.
//! The 24 probed Lpwr GETs are mixed-status and
//! have no modeled struct layouts, so they stay raw-only here (see
//! `09-gap-fill-2.md` §2.2).
//!
//! # Audit references
//!
//! * `09-gap-fill-2-qi-matrix.json` / `09-gap-fill-2-qi-matrix.tsv`
//! * `09-gap-fill-1.stage2a-archive.md` §4.1
//! * `09-gap-fill-2.md` §2.2/§3 and `09-gap-fill-3.md`
//! * `08-interface-matrix.md` §1.2.2/§3.1
//! * `docs/reverse-engineering/nvapi/linux-version-coverage-audit.md` §4
//! * `docs/reverse-engineering/nvapi/oc-surface-audit.md`

use crate::handles::NvPhysicalGpuHandle;
use crate::status::NvAPI_Status;
use crate::types::NVAPI_MAX_PHYSICAL_GPUS;
use std::os::raw::c_void;

/// Number of Linux-620 QI IDs with a generated raw `unsafe fn` wrapper.
pub const UNWRAPPED_RAW_WRAPPER_COUNT: usize = 395;
/// Number of Linux-620 QI IDs represented by QI resolution helpers only.
pub const UNWRAPPED_QI_ONLY_COUNT: usize = 5;
/// Total Linux-620 QI IDs covered by this module (395 + 5).
pub const UNWRAPPED_TOTAL_COUNT: usize = 400;

const _: () =
    assert!(UNWRAPPED_RAW_WRAPPER_COUNT + UNWRAPPED_QI_ONLY_COUNT == UNWRAPPED_TOTAL_COUNT);

// ---------------------------------------------------------------------------
// Unknown_* IDs: QI resolution constants/helpers only (no fabricated signature)
// ---------------------------------------------------------------------------

/// The five Linux-620 QI IDs whose semantic name is unknown.
///
/// Each ID already exists as an `Unknown_*` variant in [`crate::nvid::Api`];
/// this table just provides stable QI resolution metadata and helpers. No
/// call signature is declared for these IDs.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct UnknownApiEntry {
    /// Stable variant in [`crate::nvid::Api`].
    pub api: crate::nvid::Api,
    /// QI ID (same as `api.id()`).
    pub id: u32,
    /// Audit/registry name.
    pub name: &'static str,
    /// Linux 620.73.04 shim handler VA from the audit matrix.
    pub handler_va: u32,
    /// Audit matrix note/caveat.
    pub note: &'static str,
}

/// Inventory of the 5 `Unknown_*` QI IDs.
pub const UNKNOWN_API_ENTRIES: [UnknownApiEntry; 5] = [
    UnknownApiEntry {
        api: crate::nvid::Api::Unknown_2AD3DBAB_PowerMonitorGetStatusV45,
        id: 0x2ad3dbab,
        name: "Unknown_2AD3DBAB_PowerMonitorGetStatusV45",
        handler_va: 0x75fb0,
        note: "Name is historical: local 620.70.10 handler 0x83750 accepts ONLY stamp 0x50188 (0x40188 rejected -9); RM 0x2080A036; not a V4/V5 sibling of 0xF40238EF",
    },
    UnknownApiEntry {
        api: crate::nvid::Api::Unknown_4E0B05ED,
        id: 0x4e0b05ed,
        name: "Unknown_4E0B05ED",
        handler_va: 0x56ee0,
        note: "Linux-only GET-shaped 610 selector 0xC4; 620.70.10 main dispatcher -23 then fallback dispatcher 0x9d8e0 implements 0xC4 (0x9da20), so may be live; local handler VA 0x61ca0; keep QI-only until ABI verified",
    },
    UnknownApiEntry {
        api: crate::nvid::Api::Unknown_7457CAB5,
        id: 0x7457cab5,
        name: "Unknown_7457CAB5",
        handler_va: 0x56ff0,
        note: "MEASURED not a live power/voltage read; returns NVAPI_INVALID_USER_PRIVILEGE / static 32-byte payload",
    },
    UnknownApiEntry {
        api: crate::nvid::Api::Unknown_7B9681DA,
        id: 0x7b9681da,
        name: "Unknown_7B9681DA",
        handler_va: 0x111d0,
        note: "Linux-only SET/action 610 selector 0xC0; 620.70.10 main dispatcher -23 then fallback dispatcher 0x9d8e0 implements 0xC0 (0x9dc00); local handler VA 0x12ff0; do not call",
    },
    UnknownApiEntry {
        api: crate::nvid::Api::Unknown_F9D60904,
        id: 0xf9d60904,
        name: "Unknown_F9D60904",
        handler_va: 0x56de0,
        note: "GPUHandle::pollPowerState - power supply state (AC/DC) read; signature unverified",
    },
];

/// QI ID for `Unknown_2AD3DBAB_PowerMonitorGetStatusV45` from the Linux 620 audit matrix (handler_va `0x75fb0`).
pub const UNKNOWN_2AD3DBAB_POWER_MONITOR_GET_STATUS_V45_ID: u32 = 0x2ad3dbab;
/// Stable [`crate::nvid::Api`] variant for `Unknown_2AD3DBAB_PowerMonitorGetStatusV45`.
pub const UNKNOWN_2AD3DBAB_POWER_MONITOR_GET_STATUS_V45_API: crate::nvid::Api =
    crate::nvid::Api::Unknown_2AD3DBAB_PowerMonitorGetStatusV45;

/// Resolve the QI function pointer for `Unknown_2AD3DBAB_PowerMonitorGetStatusV45` without declaring a call signature.
pub fn query_unknown_2ad3dbab_power_monitor_get_status_v45() -> crate::Result<*mut c_void> {
    query_unknown_api(UNKNOWN_2AD3DBAB_POWER_MONITOR_GET_STATUS_V45_API)
}

/// QI ID for `Unknown_4E0B05ED` from the Linux 620 audit matrix (handler_va `0x56ee0`).
pub const UNKNOWN_4E0B05ED_ID: u32 = 0x4e0b05ed;
/// Stable [`crate::nvid::Api`] variant for `Unknown_4E0B05ED`.
pub const UNKNOWN_4E0B05ED_API: crate::nvid::Api = crate::nvid::Api::Unknown_4E0B05ED;

/// Resolve the QI function pointer for `Unknown_4E0B05ED` without declaring a call signature.
pub fn query_unknown_4e0b05ed() -> crate::Result<*mut c_void> {
    query_unknown_api(UNKNOWN_4E0B05ED_API)
}

/// QI ID for `Unknown_7457CAB5` from the Linux 620 audit matrix (handler_va `0x56ff0`).
pub const UNKNOWN_7457CAB5_ID: u32 = 0x7457cab5;
/// Stable [`crate::nvid::Api`] variant for `Unknown_7457CAB5`.
pub const UNKNOWN_7457CAB5_API: crate::nvid::Api = crate::nvid::Api::Unknown_7457CAB5;

/// Resolve the QI function pointer for `Unknown_7457CAB5` without declaring a call signature.
pub fn query_unknown_7457cab5() -> crate::Result<*mut c_void> {
    query_unknown_api(UNKNOWN_7457CAB5_API)
}

/// QI ID for `Unknown_7B9681DA` from the Linux 620 audit matrix (handler_va `0x111d0`).
pub const UNKNOWN_7B9681DA_ID: u32 = 0x7b9681da;
/// Stable [`crate::nvid::Api`] variant for `Unknown_7B9681DA`.
pub const UNKNOWN_7B9681DA_API: crate::nvid::Api = crate::nvid::Api::Unknown_7B9681DA;

/// Resolve the QI function pointer for `Unknown_7B9681DA` without declaring a call signature.
pub fn query_unknown_7b9681da() -> crate::Result<*mut c_void> {
    query_unknown_api(UNKNOWN_7B9681DA_API)
}

/// QI ID for `Unknown_F9D60904` from the Linux 620 audit matrix (handler_va `0x56de0`).
pub const UNKNOWN_F9D60904_ID: u32 = 0xf9d60904;
/// Stable [`crate::nvid::Api`] variant for `Unknown_F9D60904`.
pub const UNKNOWN_F9D60904_API: crate::nvid::Api = crate::nvid::Api::Unknown_F9D60904;

/// Resolve the QI function pointer for `Unknown_F9D60904` without declaring a call signature.
pub fn query_unknown_f9d60904() -> crate::Result<*mut c_void> {
    query_unknown_api(UNKNOWN_F9D60904_API)
}

/// Resolve a raw QI function pointer for one of [`UNKNOWN_API_ENTRIES`].
///
/// This helper performs only `nvapi_QueryInterface` resolution; the caller must
/// establish the real ABI (if any) from handler disassembly before calling the
/// returned pointer.
pub fn query_unknown_api(api: crate::nvid::Api) -> crate::Result<*mut c_void> {
    crate::nvapi::nvapi_QueryInterface(api.id())
}

// ---------------------------------------------------------------------------
// Compile-checked 400-entry inventory (also usable by outer capability tooling)
// ---------------------------------------------------------------------------

/// How an ID in [`UNWRAPPED_APIS`] is represented by this module.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum UnwrappedKind {
    /// A raw `pub unsafe fn NvAPI_*` wrapper is declared in this module.
    RawWrapper,
    /// Only QI resolution constants/helpers are provided (no call signature).
    QueryInterfaceOnly,
}

/// One Linux-620 QI ID from the audit matrix (`qi_unwrapped.json`).
#[derive(Debug, Copy, Clone)]
pub struct UnwrappedApi {
    /// Registry name (matches [`crate::nvid::Api`]).
    pub name: &'static str,
    /// QI ID (same as `api.id()`).
    pub id: u32,
    /// Matching [`crate::nvid::Api`] variant.
    pub api: crate::nvid::Api,
    /// Audit family label.
    pub family: &'static str,
    /// Reference Linux 620.73.04 shim handler VA (local x86_64 620.70.10
    /// handler addresses differ; do not treat as portable).
    pub handler_va: u32,
    /// Audit matrix `accepted_stamps` field.
    pub accepted_stamps: &'static str,
    /// Audit matrix `rm_cmd` field.
    pub rm_cmd: &'static str,
    /// Coverage kind.
    pub kind: UnwrappedKind,
}

/// Complete inventory of the 400 Linux-620 QI IDs covered by this module.
///
/// The fixed array length plus the `const` assertions below verify the
/// 395 raw wrappers + 5 QI-only entries = 400 coverage target at compile time.
#[allow(clippy::large_const_arrays)]
pub const UNWRAPPED_APIS: [UnwrappedApi; UNWRAPPED_TOTAL_COUNT] = [
    UnwrappedApi {
        name: "NvAPI_DIAG_GetEDCInfo",
        id: 0x8afd39c0,
        api: crate::nvid::Api::NvAPI_DIAG_GetEDCInfo,
        family: "DIAG",
        handler_va: 0x7c630,
        accepted_stamps: "621.40: 0x10020",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_DIAG_GetRcErrorData",
        id: 0x9a60640c,
        api: crate::nvid::Api::NvAPI_DIAG_GetRcErrorData,
        family: "DIAG",
        handler_va: 0x7c560,
        accepted_stamps: "621.40: 0x1000C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_DIAG_ModeRestrictInfo",
        id: 0x361bf51c,
        api: crate::nvid::Api::NvAPI_DIAG_ModeRestrictInfo,
        family: "DIAG",
        handler_va: 0x7c700,
        // ModeRestrictInfo is a 2-arg DIAG wrapper around RM control 0x26 —
        // it takes no versioned struct, so it has no accepted stamp. The
        // "0x50188 / 0x2080A036" pair belongs to
        // Unknown_2AD3DBAB_PowerMonitorGetStatusV45, not this API.
        accepted_stamps: "none (no versioned struct; RM 0x26, 12 B internal)",
        rm_cmd: "0x26",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Diag_GetDiagnosticData",
        id: 0x3c2e04e9,
        api: crate::nvid::Api::NvAPI_Diag_GetDiagnosticData,
        family: "Diag_",
        handler_va: 0x7c2d0,
        accepted_stamps: "621.40: 0x10078",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Diag_GetGC6DebugInfo",
        id: 0x7bf85571,
        api: crate::nvid::Api::NvAPI_Diag_GetGC6DebugInfo,
        family: "Diag_",
        handler_va: 0x7c140,
        accepted_stamps: "621.40: 0x10008|0x2000C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Diag_GetInternalThermalSensorInfo",
        id: 0x7e2c4b7b,
        api: crate::nvid::Api::NvAPI_Diag_GetInternalThermalSensorInfo,
        family: "Diag_",
        handler_va: 0x7c360,
        accepted_stamps: "621.40: 0x10014",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Diag_GetPexCounters",
        id: 0xcbe4d53c,
        api: crate::nvid::Api::NvAPI_Diag_GetPexCounters,
        family: "Diag_",
        handler_va: 0x7c7b0,
        accepted_stamps: "621.40: 0x10050",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Diag_GetThermalSensorInfo",
        id: 0x86bd66f9,
        api: crate::nvid::Api::NvAPI_Diag_GetThermalSensorInfo,
        family: "Diag_",
        handler_va: 0x7c460,
        accepted_stamps: "621.40: 0x1000C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Diag_ResetPexCounters",
        id: 0x9e724364,
        api: crate::nvid::Api::NvAPI_Diag_ResetPexCounters,
        family: "Diag_",
        handler_va: 0x7c8e0,
        accepted_stamps: "none (h, w1 scalar)",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_EnumPhysicalGPUsInternal",
        id: 0x264c5763,
        api: crate::nvid::Api::NvAPI_EnumPhysicalGPUsInternal,
        family: "EnumPhysicalGPUsInternal",
        handler_va: 0xb430,
        accepted_stamps: "none (pHandles, pCount)",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPS_Ctrl",
        id: 0xc74bfb78,
        api: crate::nvid::Api::NvAPI_GPS_Ctrl,
        family: "GPS",
        handler_va: 0x7cc30,
        accepted_stamps: "621.40: 0x10020",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPS_GetFrmData",
        id: 0xb16dc1a6,
        api: crate::nvid::Api::NvAPI_GPS_GetFrmData,
        family: "GPS",
        handler_va: 0x7cb50,
        accepted_stamps: "621.40: 0x10208",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPS_GetPM1Available",
        id: 0x7a2d309e,
        api: crate::nvid::Api::NvAPI_GPS_GetPM1Available,
        family: "GPS",
        handler_va: 0x7da00,
        accepted_stamps: "none (single *mut u32 out)",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPS_GetPerfSensors",
        id: 0x271c1109,
        api: crate::nvid::Api::NvAPI_GPS_GetPerfSensors,
        family: "GPS",
        handler_va: 0x7d1e0,
        accepted_stamps: "621.40: 0x10098",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPS_GetPerfSensorsInternal",
        id: 0xece69bce,
        api: crate::nvid::Api::NvAPI_GPS_GetPerfSensorsInternal,
        family: "GPS",
        handler_va: 0x7cce0,
        accepted_stamps: "621.40: 0x10098",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPS_SetPM1Available",
        id: 0xe262027c,
        api: crate::nvid::Api::NvAPI_GPS_SetPM1Available,
        family: "GPS",
        handler_va: 0x7da90,
        accepted_stamps: "none (single u32)",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_ClearPCIELinkAERInfo",
        id: 0x521566bb,
        api: crate::nvid::Api::NvAPI_GPU_ClearPCIELinkAERInfo,
        family: "GPU",
        handler_va: 0xff20,
        accepted_stamps: "undecoded",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_ClearPCIELinkErrorInfo",
        id: 0x8456ff3d,
        api: crate::nvid::Api::NvAPI_GPU_ClearPCIELinkErrorInfo,
        family: "GPU",
        handler_va: 0xfd40,
        accepted_stamps: "621.40: 0x1000C|0x20010",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_ClientFanPoliciesGetStatus",
        id: 0xcf6cef26,
        api: crate::nvid::Api::NvAPI_GPU_ClientFanPoliciesGetStatus,
        family: "GPU",
        handler_va: 0x28430,
        accepted_stamps: "621.40: 0x10038",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_ClientIllumDevicesGetControl",
        id: 0x73c01d58,
        api: crate::nvid::Api::NvAPI_GPU_ClientIllumDevicesGetControl,
        family: "GPU",
        handler_va: 0x794f0,
        accepted_stamps: "621.40: 0x11348",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_ClientIllumDevicesGetInfo",
        id: 0xd4100e58,
        api: crate::nvid::Api::NvAPI_GPU_ClientIllumDevicesGetInfo,
        family: "GPU",
        handler_va: 0x79330,
        accepted_stamps: "621.40: 0x11148",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_ClientIllumDevicesSetControl",
        id: 0x57024c62,
        api: crate::nvid::Api::NvAPI_GPU_ClientIllumDevicesSetControl,
        family: "GPU",
        handler_va: 0x79700,
        accepted_stamps: "621.40: 0x11348",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_ClientIllumZonesGetControl",
        id: 0x3dbf5764,
        api: crate::nvid::Api::NvAPI_GPU_ClientIllumZonesGetControl,
        family: "GPU",
        handler_va: 0x79a70,
        accepted_stamps: "621.40: 0x1194C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_ClientIllumZonesGetInfo",
        id: 0x4b81241b,
        api: crate::nvid::Api::NvAPI_GPU_ClientIllumZonesGetInfo,
        family: "GPU",
        handler_va: 0x79850,
        accepted_stamps: "621.40: 0x111C8",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_ClientIllumZonesSetControl",
        id: 0x197d065e,
        api: crate::nvid::Api::NvAPI_GPU_ClientIllumZonesSetControl,
        family: "GPU",
        handler_va: 0x79e20,
        accepted_stamps: "621.40: 0x1194C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_ClientPwrPoliciesGetInfo",
        id: 0x54924bf5,
        api: crate::nvid::Api::NvAPI_GPU_ClientPwrPoliciesGetInfo,
        family: "ClientPwr",
        handler_va: 0x54b80,
        accepted_stamps: "621.40: 0x10728",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_ClientPwrPoliciesGetStatus",
        id: 0x83bb8d0b,
        api: crate::nvid::Api::NvAPI_GPU_ClientPwrPoliciesGetStatus,
        family: "ClientPwr",
        handler_va: 0x54d90,
        accepted_stamps: "621.40: 0x10528",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_ClockAdcDevicesGetControl",
        id: 0xc1ef2ca,
        api: crate::nvid::Api::NvAPI_GPU_ClockAdcDevicesGetControl,
        family: "Clock",
        handler_va: 0x34790,
        accepted_stamps: "621.40: 0x102F4|0x208CC",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_ClockAdcDevicesSetControl",
        id: 0x28dca3f0,
        api: crate::nvid::Api::NvAPI_GPU_ClockAdcDevicesSetControl,
        family: "Clock",
        handler_va: 0x34ab0,
        accepted_stamps: "621.40: 0x102F4|0x208CC",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_ClockClkDomainRpc",
        id: 0x1391cfd6,
        api: crate::nvid::Api::NvAPI_GPU_ClockClkDomainRpc,
        family: "Clock",
        handler_va: 0x2e690,
        accepted_stamps: "621.40: 0x10054",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_ClockClkDomainsGetFreqInfo",
        id: 0xd2fc1b34,
        api: crate::nvid::Api::NvAPI_GPU_ClockClkDomainsGetFreqInfo,
        family: "Clock",
        handler_va: 0x37730,
        accepted_stamps: "621.40: 0x102CC|0x20B4C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_ClockClkFreqControllersGetControl",
        id: 0xfd7c0ac3,
        api: crate::nvid::Api::NvAPI_GPU_ClockClkFreqControllersGetControl,
        family: "Clock",
        handler_va: 0x36ae0,
        accepted_stamps: "621.40: 0x10D48",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_ClockClkFreqControllersSetControl",
        id: 0xd9be5bf9,
        api: crate::nvid::Api::NvAPI_GPU_ClockClkFreqControllersSetControl,
        family: "Clock",
        handler_va: 0x36c90,
        accepted_stamps: "621.40: 0x10D48",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_ClockClkProgsGetControl",
        id: 0xb135da0c,
        api: crate::nvid::Api::NvAPI_GPU_ClockClkProgsGetControl,
        family: "Clock",
        handler_va: 0x2f7d0,
        accepted_stamps: "621.40: 0x16004|0x32340",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_ClockClkProgsGetStatus",
        id: 0xfbffaf22,
        api: crate::nvid::Api::NvAPI_GPU_ClockClkProgsGetStatus,
        family: "Clock",
        handler_va: 0x2f640,
        accepted_stamps: "621.40: 0x183E0",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_ClockClkProgsSetControl",
        id: 0x95f78b36,
        api: crate::nvid::Api::NvAPI_GPU_ClockClkProgsSetControl,
        family: "Clock",
        handler_va: 0x2fc30,
        accepted_stamps: "621.40: 0x16004|0x32340",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_ClockClkPropRegimesSetControl",
        id: 0x6bd3bb9e,
        api: crate::nvid::Api::NvAPI_GPU_ClockClkPropRegimesSetControl,
        family: "Clock",
        handler_va: 0x32de0,
        accepted_stamps: "621.40: 0x12148",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_ClockClkPropTopsGetControl",
        id: 0x725a4552,
        api: crate::nvid::Api::NvAPI_GPU_ClockClkPropTopsGetControl,
        family: "Clock",
        handler_va: 0x33270,
        accepted_stamps: "621.40: 0x120CC",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_ClockClkPropTopsGetStatus",
        id: 0x2a299aeb,
        api: crate::nvid::Api::NvAPI_GPU_ClockClkPropTopsGetStatus,
        family: "Clock",
        handler_va: 0x33110,
        accepted_stamps: "621.40: 0x120CC",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_ClockClkPropTopsSetControl",
        id: 0x56981468,
        api: crate::nvid::Api::NvAPI_GPU_ClockClkPropTopsSetControl,
        family: "Clock",
        handler_va: 0x333d0,
        accepted_stamps: "621.40: 0x120CC",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_ClockClkVfRelsGetStatus",
        id: 0xe51c215a,
        api: crate::nvid::Api::NvAPI_GPU_ClockClkVfRelsGetStatus,
        family: "Clock",
        handler_va: 0x30c30,
        accepted_stamps: "621.40: 0x1081C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_ClockClkVfRelsSetControl",
        id: 0x6e6884c,
        api: crate::nvid::Api::NvAPI_GPU_ClockClkVfRelsSetControl,
        family: "Clock",
        handler_va: 0x31060,
        accepted_stamps: "621.40: 0x5E33C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_ClockNafllDevicesGetControl",
        id: 0x811819d7,
        api: crate::nvid::Api::NvAPI_GPU_ClockNafllDevicesGetControl,
        family: "Clock",
        handler_va: 0x35be0,
        accepted_stamps: "621.40: 0x10458|0x20D48",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_ClockNafllDevicesSetControl",
        id: 0xa5da48ed,
        api: crate::nvid::Api::NvAPI_GPU_ClockNafllDevicesSetControl,
        family: "Clock",
        handler_va: 0x35f40,
        accepted_stamps: "621.40: 0x10458|0x20D48",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_ClockPmumonClkDomainsGetSamples",
        id: 0x7c955ac0,
        api: crate::nvid::Api::NvAPI_GPU_ClockPmumonClkDomainsGetSamples,
        family: "Clock",
        handler_va: 0x3b0d0,
        accepted_stamps: "621.40: 0x11E48",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_ControlASPM",
        id: 0x92a5a273,
        api: crate::nvid::Api::NvAPI_GPU_ControlASPM,
        family: "GPU",
        handler_va: 0x109a0,
        accepted_stamps: "621.40: 0x10008",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_DisableLicensedFeature",
        id: 0x188fff8,
        api: crate::nvid::Api::NvAPI_GPU_DisableLicensedFeature,
        family: "GPU",
        handler_va: 0xe5a0,
        accepted_stamps: "621.40: 0x10008",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_FanArbiterGetInfo",
        id: 0x10741a55,
        api: crate::nvid::Api::NvAPI_GPU_FanArbiterGetInfo,
        family: "Fan",
        handler_va: 0x2a2b0,
        accepted_stamps: "621.40: 0x10AA8",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_FanArbiterGetStatus",
        id: 0x956ab25,
        api: crate::nvid::Api::NvAPI_GPU_FanArbiterGetStatus,
        family: "Fan",
        handler_va: 0x2a440,
        accepted_stamps: "621.40: 0x10AA8",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_FanPmumonFanCoolersGetSamples",
        id: 0x41716ac2,
        api: crate::nvid::Api::NvAPI_GPU_FanPmumonFanCoolersGetSamples,
        family: "Fan",
        handler_va: 0x2a5f0,
        accepted_stamps: "621.40: 0x1DEB8",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_FanPolicyGetInfo",
        id: 0x76a38d54,
        api: crate::nvid::Api::NvAPI_GPU_FanPolicyGetInfo,
        family: "Fan",
        handler_va: 0x29e90,
        accepted_stamps: "621.40: 0x10928",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_FanPolicyGetStatus",
        id: 0x15b85505,
        api: crate::nvid::Api::NvAPI_GPU_FanPolicyGetStatus,
        family: "Fan",
        handler_va: 0x27700,
        accepted_stamps: "621.40: 0x108A8",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_FanTestGetInfo",
        id: 0x98a4411a,
        api: crate::nvid::Api::NvAPI_GPU_FanTestGetInfo,
        family: "Fan",
        handler_va: 0x28000,
        accepted_stamps: "621.40: 0x108A8",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_FbPatchPbrForMining",
        id: 0xa8efef61,
        api: crate::nvid::Api::NvAPI_GPU_FbPatchPbrForMining,
        family: "GPU",
        handler_va: 0x10740,
        accepted_stamps: "621.40: 0x10008",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_FbSetReadLimit",
        id: 0x518f782,
        api: crate::nvid::Api::NvAPI_GPU_FbSetReadLimit,
        family: "GPU",
        handler_va: 0x10560,
        accepted_stamps: "621.40: 0x10008",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_FbSetRrd",
        id: 0x57c9f781,
        api: crate::nvid::Api::NvAPI_GPU_FbSetRrd,
        family: "GPU",
        handler_va: 0x10470,
        accepted_stamps: "621.40: 0x10008",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_FbSetWriteLimit",
        id: 0x8d1a4910,
        api: crate::nvid::Api::NvAPI_GPU_FbSetWriteLimit,
        family: "GPU",
        handler_va: 0x10650,
        accepted_stamps: "621.40: 0x10008",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_GPIOQueryLegalPins",
        id: 0xfab69565,
        api: crate::nvid::Api::NvAPI_GPU_GPIOQueryLegalPins,
        family: "GPU",
        handler_va: 0xf750,
        accepted_stamps: "621.40: 0x10088",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_GPIOWriteToPin",
        id: 0xf3b11e68,
        api: crate::nvid::Api::NvAPI_GPU_GPIOWriteToPin,
        family: "GPU",
        handler_va: 0xf850,
        accepted_stamps: "621.40: 0x10010",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_GetAllGpusOnSameBoard",
        id: 0x4db019e6,
        api: crate::nvid::Api::NvAPI_GPU_GetAllGpusOnSameBoard,
        family: "Get",
        handler_va: 0xd300,
        accepted_stamps: "undecoded",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_GetBrandType",
        id: 0x52d0709,
        api: crate::nvid::Api::NvAPI_GPU_GetBrandType,
        family: "Get",
        handler_va: 0x10830,
        accepted_stamps: "undecoded",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_GetComputePrecisionInfo",
        id: 0x8f01b624,
        api: crate::nvid::Api::NvAPI_GPU_GetComputePrecisionInfo,
        family: "Get",
        handler_va: 0xe870,
        accepted_stamps: "undecoded",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_GetDeepIdleStatistics",
        id: 0xf7fbca11,
        api: crate::nvid::Api::NvAPI_GPU_GetDeepIdleStatistics,
        family: "Get",
        handler_va: 0xc190,
        accepted_stamps: "621.40: 0x10028",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_GetECCErrorInfoEx",
        id: 0xea724b87,
        api: crate::nvid::Api::NvAPI_GPU_GetECCErrorInfoEx,
        family: "Get",
        handler_va: 0xed30,
        accepted_stamps: "621.40: 0x10028",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_GetExtendedMinorRevision",
        id: 0x25f17421,
        api: crate::nvid::Api::NvAPI_GPU_GetExtendedMinorRevision,
        family: "Get",
        handler_va: 0xd9d0,
        accepted_stamps: "undecoded",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_GetFrameBufferCalibrationLockFailures",
        id: 0x524b9773,
        api: crate::nvid::Api::NvAPI_GPU_GetFrameBufferCalibrationLockFailures,
        family: "Get",
        handler_va: 0xf900,
        accepted_stamps: "621.40: 0x10018",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_GetGCXWakeUpReasonInfo",
        id: 0xf6f0454e,
        api: crate::nvid::Api::NvAPI_GPU_GetGCXWakeUpReasonInfo,
        family: "Get",
        handler_va: 0xe950,
        accepted_stamps: "621.40: 0x10028",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_GetGPCMask",
        id: 0x7dbe90ab,
        api: crate::nvid::Api::NvAPI_GPU_GetGPCMask,
        family: "Get",
        handler_va: 0xdc20,
        accepted_stamps: "undecoded",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_GetGPUInfo",
        id: 0xafd1b02c,
        api: crate::nvid::Api::NvAPI_GPU_GetGPUInfo,
        family: "Get",
        handler_va: 0x10a80,
        accepted_stamps: "621.40: 0x10008|0x20050",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_GetGPUInfoInternal",
        id: 0x41fdf198,
        api: crate::nvid::Api::NvAPI_GPU_GetGPUInfoInternal,
        family: "Get",
        handler_va: 0x10f60,
        accepted_stamps: "621.40: 0x1002C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_GetGspFeatures",
        id: 0x581c4391,
        api: crate::nvid::Api::NvAPI_GPU_GetGspFeatures,
        family: "Get",
        handler_va: 0x112b0,
        accepted_stamps: "621.40: 0x10048",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_GetHDCPSupportStatus",
        id: 0xf089eef5,
        api: crate::nvid::Api::NvAPI_GPU_GetHDCPSupportStatus,
        family: "Get",
        handler_va: 0xe260,
        accepted_stamps: "621.40: 0x10010",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_GetHardwareQualType",
        id: 0xf91e777b,
        api: crate::nvid::Api::NvAPI_GPU_GetHardwareQualType,
        family: "Get",
        handler_va: 0xdb40,
        accepted_stamps: "undecoded",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_GetInfoROMData",
        id: 0x3526d9aa,
        api: crate::nvid::Api::NvAPI_GPU_GetInfoROMData,
        family: "Get",
        handler_va: 0xe880,
        accepted_stamps: "621.40: 0x10014",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_GetInternalDisplays",
        id: 0x11fbd838,
        api: crate::nvid::Api::NvAPI_GPU_GetInternalDisplays,
        family: "Get",
        handler_va: 0xada0,
        accepted_stamps: "undecoded",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_GetLicensableFeatures",
        id: 0x3fc596aa,
        api: crate::nvid::Api::NvAPI_GPU_GetLicensableFeatures,
        family: "Get",
        handler_va: 0xe670,
        accepted_stamps: "621.40: 0x10230|0x203B0|0x303B0|0x403E0",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_GetLicensableFeaturesInternal",
        id: 0xc703a5b3,
        api: crate::nvid::Api::NvAPI_GPU_GetLicensableFeaturesInternal,
        family: "Get",
        handler_va: 0xe680,
        accepted_stamps: "621.40: 0x10230|0x203B0|0x303B0|0x403E0",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_GetLpwrStatistics",
        id: 0xd62044b0,
        api: crate::nvid::Api::NvAPI_GPU_GetLpwrStatistics,
        family: "Get",
        handler_va: 0x55fb0,
        accepted_stamps: "undecoded",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_GetManufacturingInfo",
        id: 0xa4218928,
        api: crate::nvid::Api::NvAPI_GPU_GetManufacturingInfo,
        family: "Get",
        handler_va: 0xcbb0,
        accepted_stamps: "621.40: 0x10018",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_GetMemPartitionMask",
        id: 0x329d77cd,
        api: crate::nvid::Api::NvAPI_GPU_GetMemPartitionMask,
        family: "Get",
        handler_va: 0xdd90,
        accepted_stamps: "undecoded",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_GetP2PCapsData",
        id: 0x141681e5,
        api: crate::nvid::Api::NvAPI_GPU_GetP2PCapsData,
        family: "Get",
        handler_va: 0x10cd0,
        accepted_stamps: "621.40: 0x10020",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_GetPCIEInfo",
        id: 0xe3795199,
        api: crate::nvid::Api::NvAPI_GPU_GetPCIEInfo,
        family: "Get",
        handler_va: 0xb990,
        accepted_stamps: "0x10064|0x200A4|0x300B0|0x400B4",
        rm_cmd: "0x7000023 -> RM 0x20801823 (indices 0x0A,06,08,04,07,03,17,16,30,2D) + gdi32!D3DKMTEscape (byte+0x38=1)",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_GetPCIELinkSwitchErrorInfo",
        id: 0xa96bddf9,
        api: crate::nvid::Api::NvAPI_GPU_GetPCIELinkSwitchErrorInfo,
        family: "Get",
        handler_va: 0x100c0,
        accepted_stamps: "0x1000C",
        rm_cmd: "0x7000023 -> RM 0x20801823 (0x1A4, subcmd 0x1A then 0x19)",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_GetPCIELtrInfo",
        id: 0xd662113a,
        api: crate::nvid::Api::NvAPI_GPU_GetPCIELtrInfo,
        family: "Get",
        handler_va: 0xe770,
        accepted_stamps: "0x10010",
        rm_cmd: "0x700018E -> RM 0x20801817 (0xC)",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_GetPerfClockControl",
        id: 0x77d8f573,
        api: crate::nvid::Api::NvAPI_GPU_GetPerfClockControl,
        family: "Get",
        handler_va: 0x72890,
        accepted_stamps: "none (h, out0*, out1*, out2*)",
        rm_cmd: "0x2080A020",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_GetPerfFstate",
        id: 0xc68c3e8d,
        api: crate::nvid::Api::NvAPI_GPU_GetPerfFstate,
        family: "Get",
        handler_va: 0x6f730,
        accepted_stamps: "none (4 args; raw u32 out x3)",
        rm_cmd: "0x70000142 -> RM 0x2080A015",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_GetPerfSensorCounterInfo",
        id: 0x9be35455,
        api: crate::nvid::Api::NvAPI_GPU_GetPerfSensorCounterInfo,
        family: "Get",
        handler_va: 0x6d2e0,
        accepted_stamps: "621.40: 0x10104|0x21004",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_GetPmuFanControlBlock",
        id: 0xc3adab77,
        api: crate::nvid::Api::NvAPI_GPU_GetPmuFanControlBlock,
        family: "Get",
        handler_va: 0x26c80,
        accepted_stamps: "undecoded",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_GetPostTime",
        id: 0xe515d18a,
        api: crate::nvid::Api::NvAPI_GPU_GetPostTime,
        family: "Get",
        handler_va: 0xd920,
        accepted_stamps: "621.40: 0x10010",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_GetPowerConnectorStatus",
        id: 0xbf739fff,
        api: crate::nvid::Api::NvAPI_GPU_GetPowerConnectorStatus,
        family: "Get",
        handler_va: 0x54a60,
        accepted_stamps: "none (h, out0*, out1*, out2*)",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_GetPstateLimitsInfo",
        id: 0x4af0011d,
        api: crate::nvid::Api::NvAPI_GPU_GetPstateLimitsInfo,
        family: "Get",
        handler_va: 0x1a630,
        accepted_stamps: "Win621.40: 0x10088",
        rm_cmd: "Win621.40: 0x07000091 -> internal 0x238",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_GetPstates",
        id: 0xa69f8e29,
        api: crate::nvid::Api::NvAPI_GPU_GetPstates,
        family: "Get",
        handler_va: 0x1b210,
        accepted_stamps: "Win621.40: 0x12494",
        rm_cmd: "Win621.40: delegates GetPstatesEx(flags=0)",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_GetPstatesEx",
        id: 0x3b0d30df,
        api: crate::nvid::Api::NvAPI_GPU_GetPstatesEx,
        family: "Get",
        handler_va: 0x1ae30,
        accepted_stamps: "0x12494 (3 args: h, params, flags)",
        rm_cmd: "0x70000054 -> internal 0x64C8",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_GetPstatesInfo",
        id: 0xba94c56e,
        api: crate::nvid::Api::NvAPI_GPU_GetPstatesInfo,
        family: "Get",
        handler_va: 0x1c720,
        accepted_stamps: "Win621.40: 0x11890|0x22494|0x32494",
        rm_cmd: "Win621.40: trampoline GetPstatesInfoEx(flags=0)",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_GetRamConfigStrap",
        id: 0x51ccdb2a,
        api: crate::nvid::Api::NvAPI_GPU_GetRamConfigStrap,
        family: "Get",
        handler_va: 0xd6c0,
        accepted_stamps: "undecoded",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_GetSKUInfo",
        id: 0x32464c6c,
        api: crate::nvid::Api::NvAPI_GPU_GetSKUInfo,
        family: "Get",
        handler_va: 0xeb00,
        accepted_stamps: "621.40: 0x10148|0x20188|0x301CC",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_GetSMMask",
        id: 0xeb7af173,
        api: crate::nvid::Api::NvAPI_GPU_GetSMMask,
        family: "Get",
        handler_va: 0xdd80,
        accepted_stamps: "undecoded",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_GetSampleType",
        id: 0x32e1d697,
        api: crate::nvid::Api::NvAPI_GPU_GetSampleType,
        family: "Get",
        handler_va: 0xda70,
        accepted_stamps: "undecoded",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_GetTPCMask",
        id: 0x4a35df54,
        api: crate::nvid::Api::NvAPI_GPU_GetTPCMask,
        family: "Get",
        handler_va: 0xdd70,
        accepted_stamps: "undecoded",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_GetTPCMaskOnGPC",
        id: 0xed74af30,
        api: crate::nvid::Api::NvAPI_GPU_GetTPCMaskOnGPC,
        family: "Get",
        handler_va: 0xdcc0,
        accepted_stamps: "undecoded",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_GetVPRInfoData",
        id: 0xf9bcb37f,
        api: crate::nvid::Api::NvAPI_GPU_GetVPRInfoData,
        family: "Get",
        handler_va: 0x10e40,
        accepted_stamps: "621.40: 0x10040",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_GetVRReadyData",
        id: 0x81d629c5,
        api: crate::nvid::Api::NvAPI_GPU_GetVRReadyData,
        family: "Get",
        handler_va: 0x110d0,
        accepted_stamps: "621.40: 0x10008",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_GetVbiosMxmVersion",
        id: 0xe1d5daba,
        api: crate::nvid::Api::NvAPI_GPU_GetVbiosMxmVersion,
        family: "Get",
        handler_va: 0xd010,
        accepted_stamps: "Win621.40: none (raw u32 out)",
        rm_cmd: "0x70000020 -> RM 0x20800802 BIOS_GET_INFO index 6",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_GetVbiosOemInfo",
        id: 0xbca92ad5,
        api: crate::nvid::Api::NvAPI_GPU_GetVbiosOemInfo,
        family: "Get",
        handler_va: 0xcea0,
        accepted_stamps: "0x100C4",
        rm_cmd: "0x70000DF -> RM 0x20800807 (0x100)",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_GetVbiosProjectInfo",
        id: 0xdb66cada,
        api: crate::nvid::Api::NvAPI_GPU_GetVbiosProjectInfo,
        family: "Get",
        handler_va: 0xb280,
        accepted_stamps: "621.40: 0x10104",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_GetVirtualizationInfo",
        id: 0x44e022a9,
        api: crate::nvid::Api::NvAPI_GPU_GetVirtualizationInfo,
        family: "Get",
        handler_va: 0xb8c0,
        accepted_stamps: "621.40: 0x1000C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_GetVoltagesInternal",
        id: 0x1785b492,
        api: crate::nvid::Api::NvAPI_GPU_GetVoltagesInternal,
        family: "Get",
        handler_va: 0x16110,
        accepted_stamps: "621.40: 0x140CC",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_Get_I2C_Ports_Info",
        id: 0x5e4b36c3,
        api: crate::nvid::Api::NvAPI_GPU_Get_I2C_Ports_Info,
        family: "Get",
        handler_va: 0xc7f0,
        accepted_stamps: "621.40: 0x1000C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_HandleAELPG",
        id: 0x48ec6e45,
        api: crate::nvid::Api::NvAPI_GPU_HandleAELPG,
        family: "GPU",
        handler_va: 0xef40,
        accepted_stamps: "undecoded",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_HandlePSI",
        id: 0x83ef3a6d,
        api: crate::nvid::Api::NvAPI_GPU_HandlePSI,
        family: "GPU",
        handler_va: 0xef50,
        accepted_stamps: "621.40: 0x10018|0x2002C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_IllumDevicesGetControl",
        id: 0x89396bf8,
        api: crate::nvid::Api::NvAPI_GPU_IllumDevicesGetControl,
        family: "GPU",
        handler_va: 0x781b0,
        accepted_stamps: "621.40: 0x10B48",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_IllumDevicesGetInfo",
        id: 0x92d70a37,
        api: crate::nvid::Api::NvAPI_GPU_IllumDevicesGetInfo,
        family: "GPU",
        handler_va: 0x77fb0,
        accepted_stamps: "621.40: 0x11148",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_IllumDevicesSetControl",
        id: 0xadfb3ac2,
        api: crate::nvid::Api::NvAPI_GPU_IllumDevicesSetControl,
        family: "GPU",
        handler_va: 0x78360,
        accepted_stamps: "621.40: 0x10B48",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_IllumZonesGetControl",
        id: 0xd4bb05a1,
        api: crate::nvid::Api::NvAPI_GPU_IllumZonesGetControl,
        family: "GPU",
        handler_va: 0x787b0,
        accepted_stamps: "621.40: 0x1194C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_IllumZonesGetInfo",
        id: 0x8b773228,
        api: crate::nvid::Api::NvAPI_GPU_IllumZonesGetInfo,
        family: "GPU",
        handler_va: 0x78560,
        accepted_stamps: "621.40: 0x111C8",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_IllumZonesSetControl",
        id: 0xf079549b,
        api: crate::nvid::Api::NvAPI_GPU_IllumZonesSetControl,
        family: "GPU",
        handler_va: 0x78c70,
        accepted_stamps: "621.40: 0x1194C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_LpwrApGetEnable",
        id: 0xd891bba8,
        api: crate::nvid::Api::NvAPI_GPU_LpwrApGetEnable,
        family: "Lpwr",
        handler_va: 0x50f10,
        accepted_stamps: "621.40: 0x1000C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_LpwrApGetStatistics",
        id: 0x70de8252,
        api: crate::nvid::Api::NvAPI_GPU_LpwrApGetStatistics,
        family: "Lpwr",
        handler_va: 0x508e0,
        accepted_stamps: "621.40: 0x100C0",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_LpwrApGetSupport",
        id: 0x43707558,
        api: crate::nvid::Api::NvAPI_GPU_LpwrApGetSupport,
        family: "Lpwr",
        handler_va: 0x50750,
        accepted_stamps: "621.40: 0x1001C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_LpwrApSetEnable",
        id: 0x5952f34,
        api: crate::nvid::Api::NvAPI_GPU_LpwrApSetEnable,
        family: "Lpwr",
        handler_va: 0x510a0,
        accepted_stamps: "621.40: 0x1000C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_LpwrCacheEnable",
        id: 0x391eaa21,
        api: crate::nvid::Api::NvAPI_GPU_LpwrCacheEnable,
        family: "Lpwr",
        handler_va: 0x560c0,
        accepted_stamps: "621.40: 0x10010",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_LpwrCacheGetStatus",
        id: 0x8e29fc3d,
        api: crate::nvid::Api::NvAPI_GPU_LpwrCacheGetStatus,
        family: "Lpwr",
        handler_va: 0x561d0,
        accepted_stamps: "621.40: 0x10010",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_LpwrCgEnableMaskGet",
        id: 0x3dc16f5f,
        api: crate::nvid::Api::NvAPI_GPU_LpwrCgEnableMaskGet,
        family: "Lpwr",
        handler_va: 0x52ad0,
        accepted_stamps: "621.40: 0x10014|0x20024",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_LpwrCgEnableSet",
        id: 0x361f4e22,
        api: crate::nvid::Api::NvAPI_GPU_LpwrCgEnableSet,
        family: "Lpwr",
        handler_va: 0x52c10,
        accepted_stamps: "621.40: 0x10014|0x20024",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_LpwrCgSupportGet",
        id: 0xe1339b20,
        api: crate::nvid::Api::NvAPI_GPU_LpwrCgSupportGet,
        family: "Lpwr",
        handler_va: 0x529a0,
        accepted_stamps: "621.40: 0x10014|0x20024",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_LpwrDidleGetSupport",
        id: 0xf0698fc9,
        api: crate::nvid::Api::NvAPI_GPU_LpwrDidleGetSupport,
        family: "Lpwr",
        handler_va: 0x514b0,
        accepted_stamps: "621.40: 0x10128",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_LpwrGetD3HotCyclesInfo",
        id: 0x7d7152c4,
        api: crate::nvid::Api::NvAPI_GPU_LpwrGetD3HotCyclesInfo,
        family: "Lpwr",
        handler_va: 0x55fc0,
        accepted_stamps: "621.40: 0x10010|0x20034",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_LpwrGetModeSupportMask",
        id: 0xd3c13143,
        api: crate::nvid::Api::NvAPI_GPU_LpwrGetModeSupportMask,
        family: "Lpwr",
        handler_va: 0x562e0,
        accepted_stamps: "621.40: 0x1000C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_LpwrPexFeatureEnableSet",
        id: 0xfcfafaba,
        api: crate::nvid::Api::NvAPI_GPU_LpwrPexFeatureEnableSet,
        family: "Lpwr",
        handler_va: 0x52730,
        accepted_stamps: "621.40: 0x10024",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_LpwrPexGetEnableStatus",
        id: 0x9a1733fb,
        api: crate::nvid::Api::NvAPI_GPU_LpwrPexGetEnableStatus,
        family: "Lpwr",
        handler_va: 0x52880,
        accepted_stamps: "621.40: 0x1000C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_LpwrPexGetStatistics",
        id: 0x5a3878f8,
        api: crate::nvid::Api::NvAPI_GPU_LpwrPexGetStatistics,
        family: "Lpwr",
        handler_va: 0x524e0,
        accepted_stamps: "621.40: 0x10020",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_LpwrPexGetSupport",
        id: 0x75c1f45d,
        api: crate::nvid::Api::NvAPI_GPU_LpwrPexGetSupport,
        family: "Lpwr",
        handler_va: 0x523b0,
        accepted_stamps: "621.40: 0x10010",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_LpwrPexResetStats",
        id: 0x907bee3f,
        api: crate::nvid::Api::NvAPI_GPU_LpwrPexResetStats,
        family: "Lpwr",
        handler_va: 0x525f0,
        accepted_stamps: "621.40: 0x10020",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_LpwrPgEnable",
        id: 0x5c1230b8,
        api: crate::nvid::Api::NvAPI_GPU_LpwrPgEnable,
        family: "Lpwr",
        handler_va: 0x50040,
        accepted_stamps: "621.40: 0x10128",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_LpwrPgGetEnable",
        id: 0x2208533f,
        api: crate::nvid::Api::NvAPI_GPU_LpwrPgGetEnable,
        family: "Lpwr",
        handler_va: 0x4fce0,
        accepted_stamps: "621.40: 0x1000C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_LpwrPgGetStatistics",
        id: 0xf39c1def,
        api: crate::nvid::Api::NvAPI_GPU_LpwrPgGetStatistics,
        family: "Lpwr",
        handler_va: 0x4fa00,
        accepted_stamps: "621.40: 0x10044",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_LpwrPgGetStatisticsExt",
        id: 0x41a0e73e,
        api: crate::nvid::Api::NvAPI_GPU_LpwrPgGetStatisticsExt,
        family: "Lpwr",
        handler_va: 0x4fbf0,
        accepted_stamps: "621.40: 0x1002C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_LpwrPgGetSubFeatureMask",
        id: 0x5a23e845,
        api: crate::nvid::Api::NvAPI_GPU_LpwrPgGetSubFeatureMask,
        family: "Lpwr",
        handler_va: 0x4fe00,
        accepted_stamps: "621.40: 0x1001C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_LpwrPgGetSupport",
        id: 0x7caac987,
        api: crate::nvid::Api::NvAPI_GPU_LpwrPgGetSupport,
        family: "Lpwr",
        handler_va: 0x4f800,
        accepted_stamps: "621.40: 0x1001C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_LpwrPgGetSupportExt",
        id: 0x1983a8b5,
        api: crate::nvid::Api::NvAPI_GPU_LpwrPgGetSupportExt,
        family: "Lpwr",
        handler_va: 0x4f930,
        accepted_stamps: "621.40: 0x10010",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_LpwrPgResetStats",
        id: 0x9910d3e5,
        api: crate::nvid::Api::NvAPI_GPU_LpwrPgResetStats,
        family: "Lpwr",
        handler_va: 0x501a0,
        accepted_stamps: "621.40: 0x10020",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_LpwrPgResetThreshold",
        id: 0xe9a1618e,
        api: crate::nvid::Api::NvAPI_GPU_LpwrPgResetThreshold,
        family: "Lpwr",
        handler_va: 0x504e0,
        accepted_stamps: "621.40: 0x10008",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_LpwrPgSetMinThreshold",
        id: 0x4a13397,
        api: crate::nvid::Api::NvAPI_GPU_LpwrPgSetMinThreshold,
        family: "Lpwr",
        handler_va: 0x50430,
        accepted_stamps: "621.40: 0x10008",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_LpwrPgSetThreshold",
        id: 0xa6774433,
        api: crate::nvid::Api::NvAPI_GPU_LpwrPgSetThreshold,
        family: "Lpwr",
        handler_va: 0x50300,
        accepted_stamps: "621.40: 0x10010",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_LpwrPgSubFeatureMaskSet",
        id: 0x98003511,
        api: crate::nvid::Api::NvAPI_GPU_LpwrPgSubFeatureMaskSet,
        family: "Lpwr",
        handler_va: 0x4ff30,
        accepted_stamps: "621.40: 0x1001C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_LpwrPgislandGetStatistics",
        id: 0xe1825fa8,
        api: crate::nvid::Api::NvAPI_GPU_LpwrPgislandGetStatistics,
        family: "Lpwr",
        handler_va: 0x513a0,
        accepted_stamps: "621.40: 0x1004C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_LpwrPgislandGetSupport",
        id: 0x2daecab7,
        api: crate::nvid::Api::NvAPI_GPU_LpwrPgislandGetSupport,
        family: "Lpwr",
        handler_va: 0x51220,
        accepted_stamps: "621.40: 0x10108",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_LpwrPsiCrossoverCurrrentSet",
        id: 0xe0a5f984,
        api: crate::nvid::Api::NvAPI_GPU_LpwrPsiCrossoverCurrrentSet,
        family: "Lpwr",
        handler_va: 0x52200,
        accepted_stamps: "621.40: 0x1002C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_LpwrPsiEnableSet",
        id: 0x7661a544,
        api: crate::nvid::Api::NvAPI_GPU_LpwrPsiEnableSet,
        family: "Lpwr",
        handler_va: 0x520d0,
        accepted_stamps: "621.40: 0x1000C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_LpwrPsiGetStatistics",
        id: 0x5726c144,
        api: crate::nvid::Api::NvAPI_GPU_LpwrPsiGetStatistics,
        family: "Lpwr",
        handler_va: 0x51ce0,
        accepted_stamps: "621.40: 0x1008C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_LpwrPsiGetSupport",
        id: 0x41b2ca9a,
        api: crate::nvid::Api::NvAPI_GPU_LpwrPsiGetSupport,
        family: "Lpwr",
        handler_va: 0x51b70,
        accepted_stamps: "621.40: 0x1001C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_LpwrPsiResetStats",
        id: 0xa408d0f8,
        api: crate::nvid::Api::NvAPI_GPU_LpwrPsiResetStats,
        family: "Lpwr",
        handler_va: 0x51f30,
        accepted_stamps: "621.40: 0x1000C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_LpwrResetMode",
        id: 0x4a397f86,
        api: crate::nvid::Api::NvAPI_GPU_LpwrResetMode,
        family: "Lpwr",
        handler_va: 0x564c0,
        accepted_stamps: "undecoded",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_LpwrRppgEnable",
        id: 0xd723474,
        api: crate::nvid::Api::NvAPI_GPU_LpwrRppgEnable,
        family: "Lpwr",
        handler_va: 0x51a10,
        accepted_stamps: "621.40: 0x10024",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_LpwrRppgGetStatistics",
        id: 0xa4e81b74,
        api: crate::nvid::Api::NvAPI_GPU_LpwrRppgGetStatistics,
        family: "Lpwr",
        handler_va: 0x51790,
        accepted_stamps: "621.40: 0x10024",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_LpwrRppgGetSupport",
        id: 0xe65c75b2,
        api: crate::nvid::Api::NvAPI_GPU_LpwrRppgGetSupport,
        family: "Lpwr",
        handler_va: 0x51660,
        accepted_stamps: "621.40: 0x10018",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_LpwrRppgResetStats",
        id: 0x3e66fd0,
        api: crate::nvid::Api::NvAPI_GPU_LpwrRppgResetStats,
        family: "Lpwr",
        handler_va: 0x518c0,
        accepted_stamps: "621.40: 0x10020",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_LpwrSetMode",
        id: 0x60f0b2dc,
        api: crate::nvid::Api::NvAPI_GPU_LpwrSetMode,
        family: "Lpwr",
        handler_va: 0x563d0,
        accepted_stamps: "621.40: 0x1000C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_LpwrTestStart",
        id: 0xb56c50ff,
        api: crate::nvid::Api::NvAPI_GPU_LpwrTestStart,
        family: "Lpwr",
        handler_va: 0x56580,
        accepted_stamps: "621.40: 0x1000C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_LpwrTestStop",
        id: 0xeda9abca,
        api: crate::nvid::Api::NvAPI_GPU_LpwrTestStop,
        family: "Lpwr",
        handler_va: 0x566a0,
        accepted_stamps: "621.40: 0x1000C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_LpwrToggleWakeupType",
        id: 0xde6902c1,
        api: crate::nvid::Api::NvAPI_GPU_LpwrToggleWakeupType,
        family: "Lpwr",
        handler_va: 0x505f0,
        accepted_stamps: "621.40: 0x10024",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_NVLINK_ClearCounters",
        id: 0x4a0e1abc,
        api: crate::nvid::Api::NvAPI_GPU_NVLINK_ClearCounters,
        family: "GPU",
        handler_va: 0x11fc0,
        accepted_stamps: "621.40: 0x10018|0x20420",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_NVLINK_GetBridgeEEPROMStatus",
        id: 0x4b698cdd,
        api: crate::nvid::Api::NvAPI_GPU_NVLINK_GetBridgeEEPROMStatus,
        family: "GPU",
        handler_va: 0x13ca0,
        accepted_stamps: "621.40: 0x10054",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_NVLINK_GetCaps",
        id: 0xbef1119d,
        api: crate::nvid::Api::NvAPI_GPU_NVLINK_GetCaps,
        family: "GPU",
        handler_va: 0x13160,
        accepted_stamps: "621.40: 0x10010|0x10420",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_NVLINK_GetCounters",
        id: 0x1e284692,
        api: crate::nvid::Api::NvAPI_GPU_NVLINK_GetCounters,
        family: "GPU",
        handler_va: 0x12180,
        accepted_stamps: "621.40: 0x12110|0x28818",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_NVLINK_GetErrorInfo",
        id: 0xade26f6c,
        api: crate::nvid::Api::NvAPI_GPU_NVLINK_GetErrorInfo,
        family: "GPU",
        handler_va: 0x13940,
        accepted_stamps: "621.40: 0x10288|0x20E10",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_NVLINK_GetFatalErrorsCount",
        id: 0xda6ab68b,
        api: crate::nvid::Api::NvAPI_GPU_NVLINK_GetFatalErrorsCount,
        family: "GPU",
        handler_va: 0x13ba0,
        accepted_stamps: "621.40: 0x1001C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_NVLINK_GetStatus",
        id: 0xc72a38e3,
        api: crate::nvid::Api::NvAPI_GPU_NVLINK_GetStatus,
        family: "GPU",
        handler_va: 0x13670,
        accepted_stamps: "621.40: 0x10B08|0x21608",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_NVLINK_ReserveCounters",
        id: 0xbcc45de1,
        api: crate::nvid::Api::NvAPI_GPU_NVLINK_ReserveCounters,
        family: "GPU",
        handler_va: 0x13b90,
        accepted_stamps: "undecoded",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_NneNneDescInference",
        id: 0x4c347c5f,
        api: crate::nvid::Api::NvAPI_GPU_NneNneDescInference,
        family: "GPU",
        handler_va: 0x7ac50,
        accepted_stamps: "621.40: 0x76CE8",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_NneNneDescsGetInfo",
        id: 0xcc86d85c,
        api: crate::nvid::Api::NvAPI_GPU_NneNneDescsGetInfo,
        family: "GPU",
        handler_va: 0x7a880,
        accepted_stamps: "621.40: 0x139C4",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_NneNneLayersGetInfo",
        id: 0x3c33fcea,
        api: crate::nvid::Api::NvAPI_GPU_NneNneLayersGetInfo,
        family: "GPU",
        handler_va: 0x7a5a0,
        accepted_stamps: "621.40: 0x36FF8",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_NneNneVarsGetInfo",
        id: 0xdda13f96,
        api: crate::nvid::Api::NvAPI_GPU_NneNneVarsGetInfo,
        family: "GPU",
        handler_va: 0x7a360,
        accepted_stamps: "621.40: 0x18884",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_PerfChangeSeqGetControl",
        id: 0x139c77f6,
        api: crate::nvid::Api::NvAPI_GPU_PerfChangeSeqGetControl,
        family: "PerfChangeSeq",
        handler_va: 0x6e8c0,
        accepted_stamps: "621.40: 0x10048|0x2121C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_PerfChangeSeqGetInfo",
        id: 0x55590bdb,
        api: crate::nvid::Api::NvAPI_GPU_PerfChangeSeqGetInfo,
        family: "PerfChangeSeq",
        handler_va: 0x6e7a0,
        accepted_stamps: "621.40: 0x100FC",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_PerfChangeSeqGetStatus",
        id: 0x674d172f,
        api: crate::nvid::Api::NvAPI_GPU_PerfChangeSeqGetStatus,
        family: "PerfChangeSeq",
        handler_va: 0x71240,
        accepted_stamps: "621.40: 0x10B50|0x2B560",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_PerfChangeSeqSetControl",
        id: 0x375e26cc,
        api: crate::nvid::Api::NvAPI_GPU_PerfChangeSeqSetControl,
        family: "PerfChangeSeq",
        handler_va: 0x6eb70,
        accepted_stamps: "621.40: 0x10048|0x2121C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_PerfClientPerfCfControllerGetInfo",
        id: 0xdc530e6b,
        api: crate::nvid::Api::NvAPI_GPU_PerfClientPerfCfControllerGetInfo,
        family: "PerfClientPerfCf",
        handler_va: 0x6c4f0,
        accepted_stamps: "621.40: 0x14508",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_PerfClientPerfCfControllerGetStatus",
        id: 0x97aa9bef,
        api: crate::nvid::Api::NvAPI_GPU_PerfClientPerfCfControllerGetStatus,
        family: "PerfClientPerfCf",
        handler_va: 0x6c6b0,
        accepted_stamps: "621.40: 0x1510C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_PerfClientPerfCfPolicyGetInfo",
        id: 0x531594eb,
        api: crate::nvid::Api::NvAPI_GPU_PerfClientPerfCfPolicyGetInfo,
        family: "PerfClientPerfCf",
        handler_va: 0x6c880,
        accepted_stamps: "621.40: 0x15148",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_PerfClientPerfCfPolicyGetStatus",
        id: 0x1c21439a,
        api: crate::nvid::Api::NvAPI_GPU_PerfClientPerfCfPolicyGetStatus,
        family: "PerfClientPerfCf",
        handler_va: 0x6ca90,
        accepted_stamps: "621.40: 0x1510C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_PerfClientPerfCfPwrModelProfileGetInfo",
        id: 0xfb0b1709,
        api: crate::nvid::Api::NvAPI_GPU_PerfClientPerfCfPwrModelProfileGetInfo,
        family: "PerfClientPerfCf",
        handler_va: 0x67d10,
        accepted_stamps: "621.40: 0x17488",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_PerfClientPerfCfPwrModelProfileScale",
        id: 0x5a513a89,
        api: crate::nvid::Api::NvAPI_GPU_PerfClientPerfCfPwrModelProfileScale,
        family: "PerfClientPerfCf",
        handler_va: 0x67fc0,
        accepted_stamps: "621.40: 0x10650",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_PerfClientPerfCfPwrModelProfileScaleSetup",
        id: 0x71decba8,
        api: crate::nvid::Api::NvAPI_GPU_PerfClientPerfCfPwrModelProfileScaleSetup,
        family: "PerfClientPerfCf",
        handler_va: 0x68250,
        accepted_stamps: "621.40: 0x11628",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_PerfDebugModeGetControl",
        id: 0xf8d1a3bf,
        api: crate::nvid::Api::NvAPI_GPU_PerfDebugModeGetControl,
        family: "PerfDebugMode",
        handler_va: 0x6fea0,
        accepted_stamps: "621.40: 0x10028",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_PerfDebugModeGetControl_LEGACY",
        id: 0xf91f7f9b,
        api: crate::nvid::Api::NvAPI_GPU_PerfDebugModeGetControl_LEGACY,
        family: "PerfDebugMode",
        handler_va: 0x6f9d0,
        accepted_stamps: "621.40: 0x10028",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_PerfDebugModeGetControl_Wrapper",
        id: 0x9cd57b5f,
        api: crate::nvid::Api::NvAPI_GPU_PerfDebugModeGetControl_Wrapper,
        family: "PerfDebugMode",
        handler_va: 0x6ff90,
        accepted_stamps: "621.40: 0x10028",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_PerfDebugModeGetInfo",
        id: 0x1f7bc2b4,
        api: crate::nvid::Api::NvAPI_GPU_PerfDebugModeGetInfo,
        family: "PerfDebugMode",
        handler_va: 0x6fab0,
        accepted_stamps: "621.40: 0x10028",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_PerfDebugModeGetInfo_Wrapper",
        id: 0xb3935cc2,
        api: crate::nvid::Api::NvAPI_GPU_PerfDebugModeGetInfo_Wrapper,
        family: "PerfDebugMode",
        handler_va: 0x6fbb0,
        accepted_stamps: "621.40: 0x10028",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_PerfDebugModeGetStatus",
        id: 0x547f2bb0,
        api: crate::nvid::Api::NvAPI_GPU_PerfDebugModeGetStatus,
        family: "PerfDebugMode",
        handler_va: 0x6fdb0,
        accepted_stamps: "621.40: 0x10028",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_PerfDebugModeGetStatus_LEGACY",
        id: 0xb16235c5,
        api: crate::nvid::Api::NvAPI_GPU_PerfDebugModeGetStatus_LEGACY,
        family: "PerfDebugMode",
        handler_va: 0x6f7f0,
        accepted_stamps: "621.40: 0x10028",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_PerfDebugModeSetControl",
        id: 0xdc13f285,
        api: crate::nvid::Api::NvAPI_GPU_PerfDebugModeSetControl,
        family: "PerfDebugMode",
        handler_va: 0x70230,
        accepted_stamps: "621.40: 0x10028",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_PerfDebugModeSetControl_LEGACY",
        id: 0xdfa1b288,
        api: crate::nvid::Api::NvAPI_GPU_PerfDebugModeSetControl_LEGACY,
        family: "PerfDebugMode",
        handler_va: 0x746f0,
        accepted_stamps: "621.40: 0x10028",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_PerfDebugModeSetControl_Wrapper",
        id: 0xa0bd930d,
        api: crate::nvid::Api::NvAPI_GPU_PerfDebugModeSetControl_Wrapper,
        family: "PerfDebugMode",
        handler_va: 0x74850,
        accepted_stamps: "621.40: 0x10028",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_PerfGetOptpStatus",
        id: 0x614c2d7f,
        api: crate::nvid::Api::NvAPI_GPU_PerfGetOptpStatus,
        family: "GPU",
        handler_va: 0x638d0,
        accepted_stamps: "621.40: 0x105C8",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_PerfModeBoost",
        id: 0x7e237d59,
        api: crate::nvid::Api::NvAPI_GPU_PerfModeBoost,
        family: "GPU",
        handler_va: 0x6de90,
        accepted_stamps: "621.40: 0x1000C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_PerfPerfCfControllerGetControl",
        id: 0x3bd390e8,
        api: crate::nvid::Api::NvAPI_GPU_PerfPerfCfControllerGetControl,
        family: "PerfPerfCf",
        handler_va: 0x6a700,
        accepted_stamps: "621.40: 0x114C8|0x704C8",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_PerfPerfCfControllerGetInfo",
        id: 0x153de751,
        api: crate::nvid::Api::NvAPI_GPU_PerfPerfCfControllerGetInfo,
        family: "PerfPerfCf",
        handler_va: 0x68440,
        accepted_stamps: "621.40: 0x1154C|0x7054C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_PerfPerfCfControllerGetStatus",
        id: 0x7520cb28,
        api: crate::nvid::Api::NvAPI_GPU_PerfPerfCfControllerGetStatus,
        family: "PerfPerfCf",
        handler_va: 0x68fc0,
        accepted_stamps: "621.40: 0x1FD94|0x1A0B18|0x1B20D8|0x3524D0",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_PerfPerfCfControllerSetControl",
        id: 0x1f11c1d2,
        api: crate::nvid::Api::NvAPI_GPU_PerfPerfCfControllerSetControl,
        family: "PerfPerfCf",
        handler_va: 0x6afc0,
        accepted_stamps: "621.40: 0x114C8|0x704C8",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_PerfPerfCfPmSensorGetInfo",
        id: 0x4fb05d81,
        api: crate::nvid::Api::NvAPI_GPU_PerfPerfCfPmSensorGetInfo,
        family: "PerfPerfCf",
        handler_va: 0x65380,
        accepted_stamps: "621.40: 0x11CC8|0x240C8",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_PerfPerfCfPmSensorGetStatus",
        id: 0xec9c8717,
        api: crate::nvid::Api::NvAPI_GPU_PerfPerfCfPmSensorGetStatus,
        family: "PerfPerfCf",
        handler_va: 0x65670,
        accepted_stamps: "621.40: 0x51D48|0xA4148",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_PerfPerfCfPolicyGetControl",
        id: 0x69de2c54,
        api: crate::nvid::Api::NvAPI_GPU_PerfPerfCfPolicyGetControl,
        family: "PerfPerfCf",
        handler_va: 0x6bf80,
        accepted_stamps: "621.40: 0x11548",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_PerfPerfCfPolicyGetInfo",
        id: 0x1cac3865,
        api: crate::nvid::Api::NvAPI_GPU_PerfPerfCfPolicyGetInfo,
        family: "PerfPerfCf",
        handler_va: 0x6bab0,
        accepted_stamps: "621.40: 0x1164C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_PerfPerfCfPolicyGetStatus",
        id: 0xd3996f8f,
        api: crate::nvid::Api::NvAPI_GPU_PerfPerfCfPolicyGetStatus,
        family: "PerfPerfCf",
        handler_va: 0x6bd00,
        accepted_stamps: "621.40: 0x11550",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_PerfPerfCfPolicySetControl",
        id: 0x4d1c7d6e,
        api: crate::nvid::Api::NvAPI_GPU_PerfPerfCfPolicySetControl,
        family: "PerfPerfCf",
        handler_va: 0x6c140,
        accepted_stamps: "621.40: 0x11548",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_PerfPerfCfPwrModelGetInfo",
        id: 0x484f6825,
        api: crate::nvid::Api::NvAPI_GPU_PerfPerfCfPwrModelGetInfo,
        family: "PerfPerfCf",
        handler_va: 0x665f0,
        accepted_stamps: "621.40: 0xA04C8",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_PerfPerfCfPwrModelScale",
        id: 0xaa4e0eab,
        api: crate::nvid::Api::NvAPI_GPU_PerfPerfCfPwrModelScale,
        family: "PerfPerfCf",
        handler_va: 0x66ca0,
        accepted_stamps: "621.40: 0xB2FE0",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_PerfPerfCfPwrModelsGetStatus",
        id: 0x10e769c9,
        api: crate::nvid::Api::NvAPI_GPU_PerfPerfCfPwrModelsGetStatus,
        family: "PerfPerfCf",
        handler_va: 0x669e0,
        accepted_stamps: "621.40: 0x14548",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_PerfPerfCfSensorGetControl",
        id: 0x1f9216fb,
        api: crate::nvid::Api::NvAPI_GPU_PerfPerfCfSensorGetControl,
        family: "PerfPerfCf",
        handler_va: 0x646e0,
        accepted_stamps: "621.40: 0x114C8|0x3198C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_PerfPerfCfSensorGetInfo",
        id: 0xa84de4cb,
        api: crate::nvid::Api::NvAPI_GPU_PerfPerfCfSensorGetInfo,
        family: "PerfPerfCf",
        handler_va: 0x63c30,
        accepted_stamps: "621.40: 0x114C8|0x3198C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_PerfPerfCfSensorGetStatus",
        id: 0x39050045,
        api: crate::nvid::Api::NvAPI_GPU_PerfPerfCfSensorGetStatus,
        family: "PerfPerfCf",
        handler_va: 0x64250,
        accepted_stamps: "621.40: 0x11648|0x32310",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_PerfPerfCfSensorSetControl",
        id: 0x3b5047c1,
        api: crate::nvid::Api::NvAPI_GPU_PerfPerfCfSensorSetControl,
        family: "PerfPerfCf",
        handler_va: 0x64ae0,
        accepted_stamps: "621.40: 0x114C8|0x3198C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_PerfPerfCfTopologyGetControl",
        id: 0x510e9195,
        api: crate::nvid::Api::NvAPI_GPU_PerfPerfCfTopologyGetControl,
        family: "PerfPerfCf",
        handler_va: 0x66210,
        accepted_stamps: "621.40: 0x114C8",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_PerfPerfCfTopologyGetInfo",
        id: 0xaff54a75,
        api: crate::nvid::Api::NvAPI_GPU_PerfPerfCfTopologyGetInfo,
        family: "PerfPerfCf",
        handler_va: 0x65b80,
        accepted_stamps: "621.40: 0x116CC",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_PerfPerfCfTopologyGetStatus",
        id: 0x3b421ef9,
        api: crate::nvid::Api::NvAPI_GPU_PerfPerfCfTopologyGetStatus,
        family: "PerfPerfCf",
        handler_va: 0x65f20,
        accepted_stamps: "621.40: 0x11748",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_PerfPerfCfTopologySetControl",
        id: 0x75ccc0af,
        api: crate::nvid::Api::NvAPI_GPU_PerfPerfCfTopologySetControl,
        family: "PerfPerfCf",
        handler_va: 0x663f0,
        accepted_stamps: "621.40: 0x114C8",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_PerfPerfLimitsGetControl",
        id: 0xa59be705,
        api: crate::nvid::Api::NvAPI_GPU_PerfPerfLimitsGetControl,
        family: "PerfPerfLimits",
        handler_va: 0x73b60,
        accepted_stamps: "621.40: 0x14EF8|0xE60B0",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_PerfPerfLimitsGetInfo",
        id: 0x4d2c0a9c,
        api: crate::nvid::Api::NvAPI_GPU_PerfPerfLimitsGetInfo,
        family: "PerfPerfLimits",
        handler_va: 0x72fb0,
        accepted_stamps: "621.40: 0x18FA4|0x32308",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_PerfPerfLimitsGetStatus",
        id: 0xb62b9e2,
        api: crate::nvid::Api::NvAPI_GPU_PerfPerfLimitsGetStatus,
        family: "PerfPerfLimits",
        handler_va: 0x734a0,
        accepted_stamps: "621.40: 0x33D34|0x227D90",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_PerfPerfLimitsSetControl",
        id: 0x8159b63f,
        api: crate::nvid::Api::NvAPI_GPU_PerfPerfLimitsSetControl,
        family: "PerfPerfLimits",
        handler_va: 0x73f10,
        accepted_stamps: "621.40: 0x14EF8|0xE60B0",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_PerfPmumonPerfCfPmSensorsGetSamples",
        id: 0xf76db8fb,
        api: crate::nvid::Api::NvAPI_GPU_PerfPmumonPerfCfPmSensorsGetSamples,
        family: "GPU",
        handler_va: 0x74c90,
        accepted_stamps: "621.40: 0x1971A08|0x3271A08",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_PerfPmumonPerfCfTopologiesGetSamples",
        id: 0xee7e1290,
        api: crate::nvid::Api::NvAPI_GPU_PerfPmumonPerfCfTopologiesGetSamples,
        family: "GPU",
        handler_va: 0x74ab0,
        accepted_stamps: "621.40: 0x12168",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_PerfPmumonPerfPoliciesGetSamples",
        id: 0xf5d85e57,
        api: crate::nvid::Api::NvAPI_GPU_PerfPmumonPerfPoliciesGetSamples,
        family: "GPU",
        handler_va: 0x75570,
        accepted_stamps: "621.40: 0x12658",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_PerfPstatesGetControl",
        id: 0x2bc18dbd,
        api: crate::nvid::Api::NvAPI_GPU_PerfPstatesGetControl,
        family: "PerfPstates",
        handler_va: 0x6d540,
        accepted_stamps: "621.40: 0x118C8|0x1E6C8|0x162A8|0x362A8|0x378A8|0x6314C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_PerfPstatesGetStatus",
        id: 0x3caeb65,
        api: crate::nvid::Api::NvAPI_GPU_PerfPstatesGetStatus,
        family: "PerfPstates",
        handler_va: 0x6cc60,
        accepted_stamps: "621.40: 0x118C8|0x318C8|0x378C8|0xC314C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_PerfPstatesSetControl",
        id: 0xf03dc87,
        api: crate::nvid::Api::NvAPI_GPU_PerfPstatesSetControl,
        family: "PerfPstates",
        handler_va: 0x60cd0,
        accepted_stamps: "621.40: 0x118C8|0x1E6C8|0x162A8|0x362A8|0x378A8|0x6314C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_PerfVfChangeInject",
        id: 0xf0939208,
        api: crate::nvid::Api::NvAPI_GPU_PerfVfChangeInject,
        family: "PerfVf",
        handler_va: 0x71230,
        accepted_stamps: "undecoded",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_PerfVfTablesGetInfo",
        id: 0x3f475f9b,
        api: crate::nvid::Api::NvAPI_GPU_PerfVfTablesGetInfo,
        family: "PerfVf",
        handler_va: 0x6dfa0,
        accepted_stamps: "Win621.40: 0x10A0C|0x2100C",
        rm_cmd: "undecoded (RM candidates 0x2080a0a0/0x2080a0a1)",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_PerfVideoGetStatus",
        id: 0x3d1b9e83,
        api: crate::nvid::Api::NvAPI_GPU_PerfVideoGetStatus,
        family: "GPU",
        handler_va: 0x63ab0,
        accepted_stamps: "621.40: 0x1004C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_PerfVpstatesGetControl",
        id: 0x4150ff5c,
        api: crate::nvid::Api::NvAPI_GPU_PerfVpstatesGetControl,
        family: "PerfVpstates",
        handler_va: 0x77460,
        accepted_stamps: "621.40: 0x1AEB8|0x228464",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_PerfVpstatesGetInfo",
        id: 0x6d932ec7,
        api: crate::nvid::Api::NvAPI_GPU_PerfVpstatesGetInfo,
        family: "PerfVpstates",
        handler_va: 0x6edf0,
        accepted_stamps: "621.40: 0x1AED4|0x228498",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_PerfVpstatesSetControl",
        id: 0x6592ae66,
        api: crate::nvid::Api::NvAPI_GPU_PerfVpstatesSetControl,
        family: "PerfVpstates",
        handler_va: 0x77900,
        accepted_stamps: "621.40: 0x1AEB8|0x228464",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_PowerDeviceGetInfo",
        id: 0xdb9ed906,
        api: crate::nvid::Api::NvAPI_GPU_PowerDeviceGetInfo,
        family: "Power",
        handler_va: 0x478b0,
        accepted_stamps: "621.40: 0x10048|0x10AA8|0x30DA8|0x44FA8|0x704A8",
        rm_cmd: "0x2080A610",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_PowerDeviceGetStatus",
        id: 0x1b4ff3df,
        api: crate::nvid::Api::NvAPI_GPU_PowerDeviceGetStatus,
        family: "Power",
        handler_va: 0x4ed60,
        accepted_stamps: "621.40: 0x10188|0x24128|0x38528|0x5B528|0x73628",
        rm_cmd: "0x2080A611",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_PowerEquationGetInfo",
        id: 0xd1f035d,
        api: crate::nvid::Api::NvAPI_GPU_PowerEquationGetInfo,
        family: "Power",
        handler_va: 0x4a4c0,
        accepted_stamps: "621.40: 0x106A4",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_PowerLeakageGetInfo",
        id: 0xd6b6d3e4,
        api: crate::nvid::Api::NvAPI_GPU_PowerLeakageGetInfo,
        family: "Power",
        handler_va: 0x4a760,
        accepted_stamps: "621.40: 0x10104|0x10724",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_PowerPolicyGetStatus",
        id: 0x31b7a4cd,
        api: crate::nvid::Api::NvAPI_GPU_PowerPolicyGetStatus,
        family: "Power",
        handler_va: 0x4bcc0,
        accepted_stamps: "621.40: 0x143C8|0x106E0|0x10B74|0x10CB4|0x10FB4|0x11888|0x19218|0x74020|0xB00B8|0xB40B8|0x4B3850",
        rm_cmd: "0x2080A619",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_PwrPmumonPwrChannelsGetSamples",
        id: 0x16d63ee2,
        api: crate::nvid::Api::NvAPI_GPU_PwrPmumonPwrChannelsGetSamples,
        family: "GPU",
        handler_va: 0x567c0,
        accepted_stamps: "621.40: 0x35258|0x3AA18",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_QueryFanSpinSenseSupport",
        id: 0xfd871348,
        api: crate::nvid::Api::NvAPI_GPU_QueryFanSpinSenseSupport,
        family: "GPU",
        handler_va: 0x29c90,
        accepted_stamps: "621.40: 0x10058",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_SetClocks",
        id: 0x6f151055,
        api: crate::nvid::Api::NvAPI_GPU_SetClocks,
        family: "Set",
        handler_va: 0x2e4d0,
        accepted_stamps: "621.40: 0x10104|0x20484",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_SetDeepIdleStatisticsMode",
        id: 0xd81420bc,
        api: crate::nvid::Api::NvAPI_GPU_SetDeepIdleStatisticsMode,
        family: "Set",
        handler_va: 0xc0c0,
        accepted_stamps: "undecoded",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_SetPCIELtrInfo",
        id: 0xa104ad45,
        api: crate::nvid::Api::NvAPI_GPU_SetPCIELtrInfo,
        family: "Set",
        handler_va: 0xe690,
        accepted_stamps: "621.40: 0x10010",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_SetPerfClockControl",
        id: 0xfe0e5187,
        api: crate::nvid::Api::NvAPI_GPU_SetPerfClockControl,
        family: "Set",
        handler_va: 0x72800,
        accepted_stamps: "none (h, u32 x3)",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_SetPmuFanControlBlock",
        id: 0xb699f73a,
        api: crate::nvid::Api::NvAPI_GPU_SetPmuFanControlBlock,
        family: "Set",
        handler_va: 0x26c90,
        accepted_stamps: "undecoded",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_SetPstates",
        id: 0x825ddf13,
        api: crate::nvid::Api::NvAPI_GPU_SetPstates,
        family: "Set",
        handler_va: 0x1a920,
        accepted_stamps: "621.40: 0x12494",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_SetThermalSlowdownState",
        id: 0x1b71d425,
        api: crate::nvid::Api::NvAPI_GPU_SetThermalSlowdownState,
        family: "Set",
        handler_va: 0x21830,
        accepted_stamps: "undecoded",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_ThermHwFsSlowdownAmountGet",
        id: 0x661aa3af,
        api: crate::nvid::Api::NvAPI_GPU_ThermHwFsSlowdownAmountGet,
        family: "Therm",
        handler_va: 0x238b0,
        accepted_stamps: "621.40: 0x10030",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_ThermMonitorsGetInfo",
        id: 0xb2c9d666,
        api: crate::nvid::Api::NvAPI_GPU_ThermMonitorsGetInfo,
        family: "Therm",
        handler_va: 0x23380,
        accepted_stamps: "621.40: 0x1094C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_ThermMonitorsGetStatus",
        id: 0x4b4bd039,
        api: crate::nvid::Api::NvAPI_GPU_ThermMonitorsGetStatus,
        family: "Therm",
        handler_va: 0x234e0,
        accepted_stamps: "621.40: 0x10A48",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_ThermalHwFsSetInfo",
        id: 0xcbc9361b,
        api: crate::nvid::Api::NvAPI_GPU_ThermalHwFsSetInfo,
        family: "Thermal",
        handler_va: 0x23780,
        accepted_stamps: "621.40: 0x10034",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_ThermalPmumonThermChannelsGetSamples",
        id: 0xa7f97cf3,
        api: crate::nvid::Api::NvAPI_GPU_ThermalPmumonThermChannelsGetSamples,
        family: "Thermal",
        handler_va: 0x24030,
        accepted_stamps: "621.40: 0x135B8|0x32338",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_ThermalPolicyGetStatus",
        id: 0x1b4f669b,
        api: crate::nvid::Api::NvAPI_GPU_ThermalPolicyGetStatus,
        family: "Thermal",
        handler_va: 0x21f20,
        accepted_stamps: "621.40: 0x102D8|0x202D8|0x36C90",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_VdtEntriesGetInfo",
        id: 0xf4233ac1,
        api: crate::nvid::Api::NvAPI_GPU_VdtEntriesGetInfo,
        family: "GPU",
        handler_va: 0xc360,
        accepted_stamps: "621.40: 0x11C08",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_VdtEntriesSetInfo",
        id: 0x2bcd70fe,
        api: crate::nvid::Api::NvAPI_GPU_VdtEntriesSetInfo,
        family: "GPU",
        handler_va: 0xc620,
        accepted_stamps: "621.40: 0x11C08",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_VdtGetInfo",
        id: 0x11a04cb1,
        api: crate::nvid::Api::NvAPI_GPU_VdtGetInfo,
        family: "GPU",
        handler_va: 0xc260,
        accepted_stamps: "621.40: 0x10018",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_VoltPmumonVoltRailsGetSamples",
        id: 0x54f67bbf,
        api: crate::nvid::Api::NvAPI_GPU_VoltPmumonVoltRailsGetSamples,
        family: "Volt",
        handler_va: 0x18350,
        accepted_stamps: "621.40: 0x11E48",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_VoltVoltDevicesGetControl",
        id: 0x2533065,
        api: crate::nvid::Api::NvAPI_GPU_VoltVoltDevicesGetControl,
        family: "Volt",
        handler_va: 0x164d0,
        accepted_stamps: "621.40: 0x10948",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_VoltVoltDevicesSetControl",
        id: 0x2691615f,
        api: crate::nvid::Api::NvAPI_GPU_VoltVoltDevicesSetControl,
        family: "Volt",
        handler_va: 0x166a0,
        accepted_stamps: "621.40: 0x10948",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_VoltVoltPoliciesGetControl",
        id: 0x33d32759,
        api: crate::nvid::Api::NvAPI_GPU_VoltVoltPoliciesGetControl,
        family: "Volt",
        handler_va: 0x168a0,
        accepted_stamps: "621.40: 0x11248",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_VoltVoltPoliciesGetInfo",
        id: 0xd57b3b,
        api: crate::nvid::Api::NvAPI_GPU_VoltVoltPoliciesGetInfo,
        family: "Volt",
        handler_va: 0x17b80,
        accepted_stamps: "0x1114C",
        rm_cmd: "0x70000191 -> RM 0x2080B209",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_VoltVoltPoliciesGetStatus",
        id: 0x8d877b8f,
        api: crate::nvid::Api::NvAPI_GPU_VoltVoltPoliciesGetStatus,
        family: "Volt",
        handler_va: 0x17760,
        accepted_stamps: "0x11248|0x21B48|0x35248",
        rm_cmd: "0x70000191 -> RM 0x2080B210",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_GPU_VoltVoltPoliciesSetControl",
        id: 0x17117663,
        api: crate::nvid::Api::NvAPI_GPU_VoltVoltPoliciesSetControl,
        family: "Volt",
        handler_va: 0x16a50,
        accepted_stamps: "621.40: 0x11248",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_NGX_GetDriverFeatureSupport",
        id: 0x6194b19d,
        api: crate::nvid::Api::NvAPI_NGX_GetDriverFeatureSupport,
        family: "NGX",
        handler_va: 0x7ddc0,
        accepted_stamps: "621.40: 0x10120|0x836AF07B|0x343DCF|0x429A2D34",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_SYS_CheckIfDriverHackedForSLI",
        id: 0x79e4d097,
        api: crate::nvid::Api::NvAPI_SYS_CheckIfDriverHackedForSLI,
        family: "SYS_",
        handler_va: 0x7cdf0,
        accepted_stamps: "none (single output byte*)",
        rm_cmd: "0xaf",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_SYS_GetChipSetTopologyStatus",
        id: 0x8a50f126,
        api: crate::nvid::Api::NvAPI_SYS_GetChipSetTopologyStatus,
        family: "SYS_",
        handler_va: 0x7ce70,
        accepted_stamps: "none (-104 bare stub)",
        rm_cmd: "none (-104 stub)",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_SYS_GetCpuInfo",
        id: 0x29fbc5ea,
        api: crate::nvid::Api::NvAPI_SYS_GetCpuInfo,
        family: "SYS_",
        handler_va: 0x7c9a0,
        accepted_stamps: "621.40: 0x10064|0x20068|0x200C4",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_SYS_GetDisplayPowerSavingState",
        id: 0xd8bf768c,
        api: crate::nvid::Api::NvAPI_SYS_GetDisplayPowerSavingState,
        family: "SYS_",
        handler_va: 0x7d2f0,
        accepted_stamps: "none (-104 bare stub)",
        rm_cmd: "none (-104 stub)",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_SYS_GetDriverAndBranchVersionEx",
        id: 0xbf75a81e,
        api: crate::nvid::Api::NvAPI_SYS_GetDriverAndBranchVersionEx,
        family: "SYS_",
        handler_va: 0x7db00,
        accepted_stamps: "Linux-only: 0x10084",
        rm_cmd: "handler 0x7db00",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_SYS_GetPowerStatus",
        id: 0x45ba381b,
        api: crate::nvid::Api::NvAPI_SYS_GetPowerStatus,
        family: "SYS_",
        handler_va: 0x7d050,
        accepted_stamps: "621.40: 0x10018|0x1000C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_SYS_GetVGXInfo",
        id: 0xdec64e5,
        api: crate::nvid::Api::NvAPI_SYS_GetVGXInfo,
        family: "SYS_",
        handler_va: 0x7ce80,
        accepted_stamps: "621.40: 0x1050C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_SYS_SpbBatchControl",
        id: 0xc073cb58,
        api: crate::nvid::Api::NvAPI_SYS_SpbBatchControl,
        family: "SYS_",
        handler_va: 0x7d700,
        accepted_stamps: "621.40: 0x100CC",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_SYS_SpbControl",
        id: 0x60a56701,
        api: crate::nvid::Api::NvAPI_SYS_SpbControl,
        family: "SYS_",
        handler_va: 0x7d8f0,
        accepted_stamps: "none ((u32, u32, *mut c_void))",
        rm_cmd: "0x7f",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_SwInstr_CloseCaptureSession",
        id: 0x7def8998,
        api: crate::nvid::Api::NvAPI_SwInstr_CloseCaptureSession,
        family: "SwInstr",
        handler_va: 0xb650,
        accepted_stamps: "none (-104 stub)",
        rm_cmd: "none (-104 stub)",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_SwInstr_GetCapabilities",
        id: 0xc0c4c680,
        api: crate::nvid::Api::NvAPI_SwInstr_GetCapabilities,
        family: "SwInstr",
        handler_va: 0xb630,
        accepted_stamps: "none (-104 stub)",
        rm_cmd: "none (-104 stub)",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_SwInstr_GetCaptureData",
        id: 0xfb90bdc1,
        api: crate::nvid::Api::NvAPI_SwInstr_GetCaptureData,
        family: "SwInstr",
        handler_va: 0xb680,
        accepted_stamps: "none (-104 stub)",
        rm_cmd: "none (-104 stub)",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_SwInstr_GetInterfaceRevision",
        id: 0x55a45ad2,
        api: crate::nvid::Api::NvAPI_SwInstr_GetInterfaceRevision,
        family: "SwInstr",
        handler_va: 0xb610,
        accepted_stamps: "none (-104 stub)",
        rm_cmd: "none (-104 stub)",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_SwInstr_GetSensorPoints",
        id: 0x8b8c90e4,
        api: crate::nvid::Api::NvAPI_SwInstr_GetSensorPoints,
        family: "SwInstr",
        handler_va: 0xb620,
        accepted_stamps: "none (-104 stub)",
        rm_cmd: "none (-104 stub)",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_SwInstr_GetSnapshot",
        id: 0xfa66ed29,
        api: crate::nvid::Api::NvAPI_SwInstr_GetSnapshot,
        family: "SwInstr",
        handler_va: 0xb690,
        accepted_stamps: "none (-104 stub)",
        rm_cmd: "none (-104 stub)",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_SwInstr_OpenCaptureSession",
        id: 0xacce03f4,
        api: crate::nvid::Api::NvAPI_SwInstr_OpenCaptureSession,
        family: "SwInstr",
        handler_va: 0xb640,
        accepted_stamps: "none (-104 stub)",
        rm_cmd: "none (-104 stub)",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_SwInstr_StartCaptureSession",
        id: 0x29e0a109,
        api: crate::nvid::Api::NvAPI_SwInstr_StartCaptureSession,
        family: "SwInstr",
        handler_va: 0xb660,
        accepted_stamps: "none (-104 stub)",
        rm_cmd: "none (-104 stub)",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_SwInstr_StopCaptureSession",
        id: 0x25abda26,
        api: crate::nvid::Api::NvAPI_SwInstr_StopCaptureSession,
        family: "SwInstr",
        handler_va: 0xb670,
        accepted_stamps: "none (-104 stub)",
        rm_cmd: "none (-104 stub)",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_022A5282",
        id: 0x22a5282,
        api: crate::nvid::Api::NvAPI_Unnamed_022A5282,
        family: "Unnamed",
        handler_va: 0x145a0,
        accepted_stamps: "621.40: 0x10108",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_049F7595",
        id: 0x49f7595,
        api: crate::nvid::Api::NvAPI_Unnamed_049F7595,
        family: "Unnamed",
        handler_va: 0x53ac0,
        accepted_stamps: "621.40: 0x1000C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_0872690D",
        id: 0x872690d,
        api: crate::nvid::Api::NvAPI_Unnamed_0872690D,
        family: "Unnamed",
        handler_va: 0x373e0,
        accepted_stamps: "621.40: 0x102CC|0x20B4C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_0B14A837",
        id: 0xb14a837,
        api: crate::nvid::Api::NvAPI_Unnamed_0B14A837,
        family: "Unnamed",
        handler_va: 0x53e40,
        accepted_stamps: "621.40: 0x1000C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_0B4B33D7",
        id: 0xb4b33d7,
        api: crate::nvid::Api::NvAPI_Unnamed_0B4B33D7,
        family: "Unnamed",
        handler_va: 0x552f0,
        accepted_stamps: "621.40: 0x10028",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_0E23D347",
        id: 0xe23d347,
        api: crate::nvid::Api::NvAPI_Unnamed_0E23D347,
        family: "Unnamed",
        handler_va: 0x4e0e0,
        accepted_stamps: "621.40: 0x18908",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_0EF68E1F",
        id: 0xef68e1f,
        api: crate::nvid::Api::NvAPI_Unnamed_0EF68E1F,
        family: "Unnamed",
        handler_va: 0x7ef70,
        accepted_stamps: "621.40: 0x1A188",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_0FDEE285",
        id: 0xfdee285,
        api: crate::nvid::Api::NvAPI_Unnamed_0FDEE285,
        family: "Unnamed",
        handler_va: 0x33cd0,
        accepted_stamps: "621.40: 0x12340",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_103701A6",
        id: 0x103701a6,
        api: crate::nvid::Api::NvAPI_Unnamed_103701A6,
        family: "Unnamed",
        handler_va: 0x54940,
        accepted_stamps: "621.40: 0x1000C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_115A8DFE",
        id: 0x115a8dfe,
        api: crate::nvid::Api::NvAPI_Unnamed_115A8DFE,
        family: "Unnamed",
        handler_va: 0x54060,
        accepted_stamps: "621.40: 0x1000C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_15D9BFB9",
        id: 0x15d9bfb9,
        api: crate::nvid::Api::NvAPI_Unnamed_15D9BFB9,
        family: "Unnamed",
        handler_va: 0x70540,
        accepted_stamps: "621.40: 0x1008C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_15E6FA94",
        id: 0x15e6fa94,
        api: crate::nvid::Api::NvAPI_Unnamed_15E6FA94,
        family: "Unnamed",
        handler_va: 0x55b10,
        accepted_stamps: "621.40: 0x1110C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_1A102DFB",
        id: 0x1a102dfb,
        api: crate::nvid::Api::NvAPI_Unnamed_1A102DFB,
        family: "Unnamed",
        handler_va: 0x8c7c0,
        accepted_stamps: "621.40: 0x10014",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_1B7AC7DD",
        id: 0x1b7ac7dd,
        api: crate::nvid::Api::NvAPI_Unnamed_1B7AC7DD,
        family: "Unnamed",
        handler_va: 0x54540,
        accepted_stamps: "621.40: 0x10014",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_1C926993",
        id: 0x1c926993,
        api: crate::nvid::Api::NvAPI_Unnamed_1C926993,
        family: "Unnamed",
        handler_va: 0xde40,
        accepted_stamps: "621.40: 0x10038",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_26E803B8",
        id: 0x26e803b8,
        api: crate::nvid::Api::NvAPI_Unnamed_26E803B8,
        family: "Unnamed",
        handler_va: 0x14750,
        accepted_stamps: "621.40: 0x10108",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_27A77671",
        id: 0x27a77671,
        api: crate::nvid::Api::NvAPI_Unnamed_27A77671,
        family: "Unnamed",
        handler_va: 0x8c5f0,
        accepted_stamps: "621.40: 0x10010",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_29575DC3",
        id: 0x29575dc3,
        api: crate::nvid::Api::NvAPI_Unnamed_29575DC3,
        family: "Unnamed",
        handler_va: 0x766f0,
        accepted_stamps: "621.40: 0x1300C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_2A34DF25",
        id: 0x2a34df25,
        api: crate::nvid::Api::NvAPI_Unnamed_2A34DF25,
        family: "Unnamed",
        handler_va: 0x7ed80,
        accepted_stamps: "621.40: 0x1A188",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_2C5A2275",
        id: 0x2c5a2275,
        api: crate::nvid::Api::NvAPI_Unnamed_2C5A2275,
        family: "Unnamed",
        handler_va: 0x7e950,
        accepted_stamps: "621.40: 0x1A388",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_2D6CA891",
        id: 0x2d6ca891,
        api: crate::nvid::Api::NvAPI_Unnamed_2D6CA891,
        family: "Unnamed",
        handler_va: 0x64e20,
        accepted_stamps: "621.40: 0x11B10",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_311BEE83",
        id: 0x311bee83,
        api: crate::nvid::Api::NvAPI_Unnamed_311BEE83,
        family: "Unnamed",
        handler_va: 0x70440,
        accepted_stamps: "621.40: 0x1008C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_3124ABAE",
        id: 0x3124abae,
        api: crate::nvid::Api::NvAPI_Unnamed_3124ABAE,
        family: "Unnamed",
        handler_va: 0x55d70,
        accepted_stamps: "621.40: 0x1110C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_32EA3B65",
        id: 0x32ea3b65,
        api: crate::nvid::Api::NvAPI_Unnamed_32EA3B65,
        family: "Unnamed",
        handler_va: 0x4dc30,
        accepted_stamps: "621.40: 0x1950C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_39545A7D",
        id: 0x39545a7d,
        api: crate::nvid::Api::NvAPI_Unnamed_39545A7D,
        family: "Unnamed",
        handler_va: 0x7b7a0,
        accepted_stamps: "621.40: 0x1334C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_3BB50E77",
        id: 0x3bb50e77,
        api: crate::nvid::Api::NvAPI_Unnamed_3BB50E77,
        family: "Unnamed",
        handler_va: 0x7f3c0,
        accepted_stamps: "621.40: 0x1A38C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_3FC4D4C8",
        id: 0x3fc4d4c8,
        api: crate::nvid::Api::NvAPI_Unnamed_3FC4D4C8,
        family: "Unnamed",
        handler_va: 0x18530,
        accepted_stamps: "621.40: 0x10D48",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_41361E43",
        id: 0x41361e43,
        api: crate::nvid::Api::NvAPI_Unnamed_41361E43,
        family: "Unnamed",
        handler_va: 0x14bc0,
        accepted_stamps: "621.40: 0x10108",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_42405CB3",
        id: 0x42405cb3,
        api: crate::nvid::Api::NvAPI_Unnamed_42405CB3,
        family: "Unnamed",
        handler_va: 0x530a0,
        accepted_stamps: "621.40: 0x10018",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_44E31823",
        id: 0x44e31823,
        api: crate::nvid::Api::NvAPI_Unnamed_44E31823,
        family: "Unnamed",
        handler_va: 0x116f0,
        accepted_stamps: "621.40: 0x1000C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_45E70678",
        id: 0x45e70678,
        api: crate::nvid::Api::NvAPI_Unnamed_45E70678,
        family: "Unnamed",
        handler_va: 0x6c300,
        accepted_stamps: "621.40: 0x10014",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_479BC143",
        id: 0x479bc143,
        api: crate::nvid::Api::NvAPI_Unnamed_479BC143,
        family: "Unnamed",
        handler_va: 0x24660,
        accepted_stamps: "621.40: 0x10028",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_48201EE3",
        id: 0x48201ee3,
        api: crate::nvid::Api::NvAPI_Unnamed_48201EE3,
        family: "Unnamed",
        handler_va: 0x7f190,
        accepted_stamps: "621.40: 0x10188",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_48A36529",
        id: 0x48a36529,
        api: crate::nvid::Api::NvAPI_Unnamed_48A36529,
        family: "Unnamed",
        handler_va: 0x23a10,
        accepted_stamps: "621.40: 0x10200",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_4A1F6712",
        id: 0x4a1f6712,
        api: crate::nvid::Api::NvAPI_Unnamed_4A1F6712,
        family: "Unnamed",
        handler_va: 0x3ae30,
        accepted_stamps: "621.40: 0x10048",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_4B545875",
        id: 0x4b545875,
        api: crate::nvid::Api::NvAPI_Unnamed_4B545875,
        family: "Unnamed",
        handler_va: 0x7e5f0,
        accepted_stamps: "621.40: 0x113288",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_5023CE11",
        id: 0x5023ce11,
        api: crate::nvid::Api::NvAPI_Unnamed_5023CE11,
        family: "Unnamed",
        handler_va: 0x54170,
        accepted_stamps: "621.40: 0x1001C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_53B22C68",
        id: 0x53b22c68,
        api: crate::nvid::Api::NvAPI_Unnamed_53B22C68,
        family: "Unnamed",
        handler_va: 0x53680,
        accepted_stamps: "621.40: 0x10020",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_5448648A",
        id: 0x5448648a,
        api: crate::nvid::Api::NvAPI_Unnamed_5448648A,
        family: "Unnamed",
        handler_va: 0x55430,
        accepted_stamps: "621.40: 0x11190",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_56C6B129",
        id: 0x56c6b129,
        api: crate::nvid::Api::NvAPI_Unnamed_56C6B129,
        family: "Unnamed",
        handler_va: 0x14fa0,
        accepted_stamps: "621.40: 0x10108",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_5AD9E0F6",
        id: 0x5ad9e0f6,
        api: crate::nvid::Api::NvAPI_Unnamed_5AD9E0F6,
        family: "Unnamed",
        handler_va: 0x8c6d0,
        accepted_stamps: "621.40: 0x10014",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_5D73BB2F",
        id: 0x5d73bb2f,
        api: crate::nvid::Api::NvAPI_Unnamed_5D73BB2F,
        family: "Unnamed",
        handler_va: 0x24760,
        accepted_stamps: "621.40: 0x10028",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_5DA882DE",
        id: 0x5da882de,
        api: crate::nvid::Api::NvAPI_Unnamed_5DA882DE,
        family: "Unnamed",
        handler_va: 0x33ff0,
        accepted_stamps: "621.40: 0x177EC",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_5E903070",
        id: 0x5e903070,
        api: crate::nvid::Api::NvAPI_Unnamed_5E903070,
        family: "Unnamed",
        handler_va: 0x12f10,
        accepted_stamps: "621.40: 0x1000C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_5ECA7EE0",
        id: 0x5eca7ee0,
        api: crate::nvid::Api::NvAPI_Unnamed_5ECA7EE0,
        family: "Unnamed",
        handler_va: 0x52d90,
        accepted_stamps: "621.40: 0x10014",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_5FE7C031",
        id: 0x5fe7c031,
        api: crate::nvid::Api::NvAPI_Unnamed_5FE7C031,
        family: "Unnamed",
        handler_va: 0x53300,
        accepted_stamps: "621.40: 0x10018",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_62FEDDDF",
        id: 0x62fedddf,
        api: crate::nvid::Api::NvAPI_Unnamed_62FEDDDF,
        family: "Unnamed",
        handler_va: 0x11ed0,
        accepted_stamps: "undecoded",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_653987ED",
        id: 0x653987ed,
        api: crate::nvid::Api::NvAPI_Unnamed_653987ED,
        family: "Unnamed",
        handler_va: 0x757a0,
        accepted_stamps: "621.40: 0x50B18",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_65AF1E25",
        id: 0x65af1e25,
        api: crate::nvid::Api::NvAPI_Unnamed_65AF1E25,
        family: "Unnamed",
        handler_va: 0x39a80,
        accepted_stamps: "621.40: 0x1101C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_66BC2DE4",
        id: 0x66bc2de4,
        api: crate::nvid::Api::NvAPI_Unnamed_66BC2DE4,
        family: "Unnamed",
        handler_va: 0x117d0,
        accepted_stamps: "621.40: 0x1000C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_6788D350",
        id: 0x6788d350,
        api: crate::nvid::Api::NvAPI_Unnamed_6788D350,
        family: "Unnamed",
        handler_va: 0x148d0,
        accepted_stamps: "621.40: 0x10108",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_68F9DB5B",
        id: 0x68f9db5b,
        api: crate::nvid::Api::NvAPI_Unnamed_68F9DB5B,
        family: "Unnamed",
        handler_va: 0x12620,
        accepted_stamps: "621.40: 0x13820|0x2E428",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_6A457201",
        id: 0x6a457201,
        api: crate::nvid::Api::NvAPI_Unnamed_6A457201,
        family: "Unnamed",
        handler_va: 0x7eba0,
        accepted_stamps: "621.40: 0x1A188",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_6A7179AC",
        id: 0x6a7179ac,
        api: crate::nvid::Api::NvAPI_Unnamed_6A7179AC,
        family: "Unnamed",
        handler_va: 0x14d30,
        accepted_stamps: "621.40: 0x10108",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_7174AB29",
        id: 0x7174ab29,
        api: crate::nvid::Api::NvAPI_Unnamed_7174AB29,
        family: "Unnamed",
        handler_va: 0x54420,
        accepted_stamps: "621.40: 0x1000C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_772C7C8D",
        id: 0x772c7c8d,
        api: crate::nvid::Api::NvAPI_Unnamed_772C7C8D,
        family: "Unnamed",
        handler_va: 0x75a90,
        accepted_stamps: "621.40: 0x7CCC0",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_796AD3E4",
        id: 0x796ad3e4,
        api: crate::nvid::Api::NvAPI_Unnamed_796AD3E4,
        family: "Unnamed",
        handler_va: 0x33e80,
        accepted_stamps: "621.40: 0x177EC",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_799F1266",
        id: 0x799f1266,
        api: crate::nvid::Api::NvAPI_Unnamed_799F1266,
        family: "Unnamed",
        handler_va: 0x531b0,
        accepted_stamps: "621.40: 0x10018",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_7D2F8A70",
        id: 0x7d2f8a70,
        api: crate::nvid::Api::NvAPI_Unnamed_7D2F8A70,
        family: "Unnamed",
        handler_va: 0x52fa0,
        accepted_stamps: "621.40: 0x10014",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_86A328A1",
        id: 0x86a328a1,
        api: crate::nvid::Api::NvAPI_Unnamed_86A328A1,
        family: "Unnamed",
        handler_va: 0x11ec0,
        accepted_stamps: "undecoded",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_881B0552",
        id: 0x881b0552,
        api: crate::nvid::Api::NvAPI_Unnamed_881B0552,
        family: "Unnamed",
        handler_va: 0x761e0,
        accepted_stamps: "621.40: 0x50120",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_88A81174",
        id: 0x88a81174,
        api: crate::nvid::Api::NvAPI_Unnamed_88A81174,
        family: "Unnamed",
        handler_va: 0x53f50,
        accepted_stamps: "621.40: 0x10014",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_9034C146",
        id: 0x9034c146,
        api: crate::nvid::Api::NvAPI_Unnamed_9034C146,
        family: "Unnamed",
        handler_va: 0x24340,
        accepted_stamps: "621.40: 0x102A8|0x207C4",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_9268BFF6",
        id: 0x9268bff6,
        api: crate::nvid::Api::NvAPI_Unnamed_9268BFF6,
        family: "Unnamed",
        handler_va: 0x56ae0,
        accepted_stamps: "621.40: 0x2B8088",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_92D51034",
        id: 0x92d51034,
        api: crate::nvid::Api::NvAPI_Unnamed_92D51034,
        family: "Unnamed",
        handler_va: 0x55730,
        accepted_stamps: "621.40: 0x11190|0x71190",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_92FF0307",
        id: 0x92ff0307,
        api: crate::nvid::Api::NvAPI_Unnamed_92FF0307,
        family: "Unnamed",
        handler_va: 0x70320,
        accepted_stamps: "621.40: 0x1010C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_94281DD4",
        id: 0x94281dd4,
        api: crate::nvid::Api::NvAPI_Unnamed_94281DD4,
        family: "Unnamed",
        handler_va: 0x12e00,
        accepted_stamps: "621.40: 0x1004C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_94C04D7C",
        id: 0x94c04d7c,
        api: crate::nvid::Api::NvAPI_Unnamed_94C04D7C,
        family: "Unnamed",
        handler_va: 0x137e0,
        accepted_stamps: "621.40: 0x15C10",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_95C7F488",
        id: 0x95c7f488,
        api: crate::nvid::Api::NvAPI_Unnamed_95C7F488,
        family: "Unnamed",
        handler_va: 0x14260,
        accepted_stamps: "621.40: 0x10108",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_991E343D",
        id: 0x991e343d,
        api: crate::nvid::Api::NvAPI_Unnamed_991E343D,
        family: "Unnamed",
        handler_va: 0x2ef00,
        accepted_stamps: "621.40: 0x144CC|0x24510",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_9C3F0CAC",
        id: 0x9c3f0cac,
        api: crate::nvid::Api::NvAPI_Unnamed_9C3F0CAC,
        family: "Unnamed",
        handler_va: 0x7f680,
        accepted_stamps: "621.40: 0x1A18C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_9F862880",
        id: 0x9f862880,
        api: crate::nvid::Api::NvAPI_Unnamed_9F862880,
        family: "Unnamed",
        handler_va: 0x8c8b0,
        accepted_stamps: "undecoded",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_A241F6FF",
        id: 0xa241f6ff,
        api: crate::nvid::Api::NvAPI_Unnamed_A241F6FF,
        family: "Unnamed",
        handler_va: 0x12460,
        accepted_stamps: "621.40: 0x10020|0x20428",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_A24985C3",
        id: 0xa24985c3,
        api: crate::nvid::Api::NvAPI_Unnamed_A24985C3,
        family: "Unnamed",
        handler_va: 0x53be0,
        accepted_stamps: "621.40: 0x10028",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_AAAB7A56",
        id: 0xaaab7a56,
        api: crate::nvid::Api::NvAPI_Unnamed_AAAB7A56,
        family: "Unnamed",
        handler_va: 0x54790,
        accepted_stamps: "621.40: 0x10020",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_ACD95468",
        id: 0xacd95468,
        api: crate::nvid::Api::NvAPI_Unnamed_ACD95468,
        family: "Unnamed",
        handler_va: 0x763c0,
        accepted_stamps: "621.40: 0x50120",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_AE8B8E03",
        id: 0xae8b8e03,
        api: crate::nvid::Api::NvAPI_Unnamed_AE8B8E03,
        family: "Unnamed",
        handler_va: 0x13180,
        accepted_stamps: "621.40: 0x10010|0x10420",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_B98C28BC",
        id: 0xb98c28bc,
        api: crate::nvid::Api::NvAPI_Unnamed_B98C28BC,
        family: "Unnamed",
        handler_va: 0x76590,
        accepted_stamps: "621.40: 0x13008",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_BD7DC1FB",
        id: 0xbd7dc1fb,
        api: crate::nvid::Api::NvAPI_Unnamed_BD7DC1FB,
        family: "Unnamed",
        handler_va: 0x53990,
        accepted_stamps: "621.40: 0x10020",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_BE48BDAB",
        id: 0xbe48bdab,
        api: crate::nvid::Api::NvAPI_Unnamed_BE48BDAB,
        family: "Unnamed",
        handler_va: 0x113a0,
        accepted_stamps: "621.40: 0x10118|0x20120",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_BE94281E",
        id: 0xbe94281e,
        api: crate::nvid::Api::NvAPI_Unnamed_BE94281E,
        family: "Unnamed",
        handler_va: 0x18f70,
        accepted_stamps: "621.40: 0x1C0C8",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_BEDE983E",
        id: 0xbede983e,
        api: crate::nvid::Api::NvAPI_Unnamed_BEDE983E,
        family: "Unnamed",
        handler_va: 0x53cd0,
        accepted_stamps: "621.40: 0x1001C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_C268BC22",
        id: 0xc268bc22,
        api: crate::nvid::Api::NvAPI_Unnamed_C268BC22,
        family: "Unnamed",
        handler_va: 0x18cd0,
        accepted_stamps: "621.40: 0x12348",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_C3282B80",
        id: 0xc3282b80,
        api: crate::nvid::Api::NvAPI_Unnamed_C3282B80,
        family: "Unnamed",
        handler_va: 0x76a70,
        accepted_stamps: "621.40: 0xD2810",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_C374C29E",
        id: 0xc374c29e,
        api: crate::nvid::Api::NvAPI_Unnamed_C374C29E,
        family: "Unnamed",
        handler_va: 0x7f850,
        accepted_stamps: "621.40: 0x1A188",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_C570AE07",
        id: 0xc570ae07,
        api: crate::nvid::Api::NvAPI_Unnamed_C570AE07,
        family: "Unnamed",
        handler_va: 0x53870,
        accepted_stamps: "621.40: 0x10020",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_C78AB939",
        id: 0xc78ab939,
        api: crate::nvid::Api::NvAPI_Unnamed_C78AB939,
        family: "Unnamed",
        handler_va: 0x7e460,
        accepted_stamps: "621.40: 0x1A188",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_CC16585C",
        id: 0xcc16585c,
        api: crate::nvid::Api::NvAPI_Unnamed_CC16585C,
        family: "Unnamed",
        handler_va: 0x7deb0,
        accepted_stamps: "621.40: 0x1A308",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_D0823634",
        id: 0xd0823634,
        api: crate::nvid::Api::NvAPI_Unnamed_D0823634,
        family: "Unnamed",
        handler_va: 0x2dfa0,
        accepted_stamps: "621.40: 0x1000C|0x20028",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_D36EE85C",
        id: 0xd36ee85c,
        api: crate::nvid::Api::NvAPI_Unnamed_D36EE85C,
        family: "Unnamed",
        handler_va: 0x128d0,
        accepted_stamps: "621.40: 0x10198|0x20A20",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_D5CC9797",
        id: 0xd5cc9797,
        api: crate::nvid::Api::NvAPI_Unnamed_D5CC9797,
        family: "Unnamed",
        handler_va: 0x4dde0,
        accepted_stamps: "621.40: 0x1948C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_D663DFFB",
        id: 0xd663dffb,
        api: crate::nvid::Api::NvAPI_Unnamed_D663DFFB,
        family: "Unnamed",
        handler_va: 0x54320,
        accepted_stamps: "621.40: 0x1000C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_D974E707",
        id: 0xd974e707,
        api: crate::nvid::Api::NvAPI_Unnamed_D974E707,
        family: "Unnamed",
        handler_va: 0x118a0,
        accepted_stamps: "621.40: 0x1A900",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_D977E2C0",
        id: 0xd977e2c0,
        api: crate::nvid::Api::NvAPI_Unnamed_D977E2C0,
        family: "Unnamed",
        handler_va: 0x24ab0,
        accepted_stamps: "621.40: 0x109D0",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_DC3E2E7A",
        id: 0xdc3e2e7a,
        api: crate::nvid::Api::NvAPI_Unnamed_DC3E2E7A,
        family: "Unnamed",
        handler_va: 0x75d40,
        accepted_stamps: "621.40: 0xD1814",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_DCB10EB4",
        id: 0xdcb10eb4,
        api: crate::nvid::Api::NvAPI_Unnamed_DCB10EB4,
        family: "Unnamed",
        handler_va: 0x13e20,
        accepted_stamps: "621.40: 0x10108",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_DFB987FB",
        id: 0xdfb987fb,
        api: crate::nvid::Api::NvAPI_Unnamed_DFB987FB,
        family: "Unnamed",
        handler_va: 0x53520,
        accepted_stamps: "621.40: 0x10020",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_E348E803",
        id: 0xe348e803,
        api: crate::nvid::Api::NvAPI_Unnamed_E348E803,
        family: "Unnamed",
        handler_va: 0x7e2e0,
        accepted_stamps: "621.40: 0x1A188",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_E5EF574D",
        id: 0xe5ef574d,
        api: crate::nvid::Api::NvAPI_Unnamed_E5EF574D,
        family: "Unnamed",
        handler_va: 0x54670,
        accepted_stamps: "621.40: 0x1000C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_E6AAED18",
        id: 0xe6aaed18,
        api: crate::nvid::Api::NvAPI_Unnamed_E6AAED18,
        family: "Unnamed",
        handler_va: 0x18a80,
        accepted_stamps: "621.40: 0x12348",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_E6B95925",
        id: 0xe6b95925,
        api: crate::nvid::Api::NvAPI_Unnamed_E6B95925,
        family: "Unnamed",
        handler_va: 0x53410,
        accepted_stamps: "621.40: 0x10018",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_E7278182",
        id: 0xe7278182,
        api: crate::nvid::Api::NvAPI_Unnamed_E7278182,
        family: "Unnamed",
        handler_va: 0x4e280,
        accepted_stamps: "621.40: 0x11AF14",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_E7B693A4",
        id: 0xe7b693a4,
        api: crate::nvid::Api::NvAPI_Unnamed_E7B693A4,
        family: "Unnamed",
        handler_va: 0x7fae0,
        accepted_stamps: "621.40: 0x1A188",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_E7D12D55",
        id: 0xe7d12d55,
        api: crate::nvid::Api::NvAPI_Unnamed_E7D12D55,
        family: "Unnamed",
        handler_va: 0x18870,
        accepted_stamps: "621.40: 0x137C8",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_EDF47247",
        id: 0xedf47247,
        api: crate::nvid::Api::NvAPI_Unnamed_EDF47247,
        family: "Unnamed",
        handler_va: 0x52ea0,
        accepted_stamps: "621.40: 0x10014",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_EF5D7395",
        id: 0xef5d7395,
        api: crate::nvid::Api::NvAPI_Unnamed_EF5D7395,
        family: "Unnamed",
        handler_va: 0x7fda0,
        accepted_stamps: "621.40: 0x18208",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_F10EC6AD",
        id: 0xf10ec6ad,
        api: crate::nvid::Api::NvAPI_Unnamed_F10EC6AD,
        family: "Unnamed",
        handler_va: 0x4df70,
        accepted_stamps: "621.40: 0x1948C",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_F28F1BE0",
        id: 0xf28f1be0,
        api: crate::nvid::Api::NvAPI_Unnamed_F28F1BE0,
        family: "Unnamed",
        handler_va: 0x7e160,
        accepted_stamps: "621.40: 0x1A188",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_F43D76F2",
        id: 0xf43d76f2,
        api: crate::nvid::Api::NvAPI_Unnamed_F43D76F2,
        family: "Unnamed",
        handler_va: 0x76890,
        accepted_stamps: "621.40: 0x10284",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_F5D0254F",
        id: 0xf5d0254f,
        api: crate::nvid::Api::NvAPI_Unnamed_F5D0254F,
        family: "Unnamed",
        handler_va: 0x12b60,
        accepted_stamps: "621.40: 0x10198|0x20A20",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_FDB5B3FA",
        id: 0xfdb5b3fa,
        api: crate::nvid::Api::NvAPI_Unnamed_FDB5B3FA,
        family: "Unnamed",
        handler_va: 0x24860,
        accepted_stamps: "621.40: 0x109D0",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_FDB7AA2D",
        id: 0xfdb7aa2d,
        api: crate::nvid::Api::NvAPI_Unnamed_FDB7AA2D,
        family: "Unnamed",
        handler_va: 0x75250,
        accepted_stamps: "621.40: 0x16BA8",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    UnwrappedApi {
        name: "NvAPI_Unnamed_FDCF2BC1",
        id: 0xfdcf2bc1,
        api: crate::nvid::Api::NvAPI_Unnamed_FDCF2BC1,
        family: "Unnamed",
        handler_va: 0x8c970,
        accepted_stamps: "621.40: 0x122B0",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::RawWrapper,
    },
    // Historical name only: this is NOT a V4/V5 sibling of 0xF40238EF.
    // Local Linux 620.70.10 handler 0x83750 accepts ONLY stamp 0x50188
    // (0x40188 rejected -9) and forwards RM control 0x2080A036. The
    // 0x75fb0 handler_va is the 620.73.04 audit-matrix reference VA (local
    // 620.70.10 handler 0x83750); keep both locations documented rather than
    // conflating them.
    UnwrappedApi {
        name: "Unknown_2AD3DBAB_PowerMonitorGetStatusV45",
        id: 0x2ad3dbab,
        api: crate::nvid::Api::Unknown_2AD3DBAB_PowerMonitorGetStatusV45,
        family: "Unknown",
        handler_va: 0x75fb0,
        accepted_stamps: "620.70.10 local @0x83750: 0x50188 only (0x40188 rejected -9)",
        rm_cmd: "0x2080A036",
        kind: UnwrappedKind::QueryInterfaceOnly,
    },
    UnwrappedApi {
        name: "Unknown_4E0B05ED",
        id: 0x4e0b05ed,
        api: crate::nvid::Api::Unknown_4E0B05ED,
        family: "Unknown",
        handler_va: 0x56ee0,
        accepted_stamps: "V1/52B out (610 doc)",
        rm_cmd: "selector 0xC4 (610)",
        kind: UnwrappedKind::QueryInterfaceOnly,
    },
    UnwrappedApi {
        name: "Unknown_7457CAB5",
        id: 0x7457cab5,
        api: crate::nvid::Api::Unknown_7457CAB5,
        family: "Unknown",
        handler_va: 0x56ff0,
        accepted_stamps: "undecoded",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::QueryInterfaceOnly,
    },
    UnwrappedApi {
        name: "Unknown_7B9681DA",
        id: 0x7b9681da,
        api: crate::nvid::Api::Unknown_7B9681DA,
        family: "Unknown",
        handler_va: 0x111d0,
        accepted_stamps: "V1/8B in (610 doc)",
        rm_cmd: "selector 0xC0 (610)",
        kind: UnwrappedKind::QueryInterfaceOnly,
    },
    UnwrappedApi {
        name: "Unknown_F9D60904",
        id: 0xf9d60904,
        api: crate::nvid::Api::Unknown_F9D60904,
        family: "Unknown",
        handler_va: 0x56de0,
        accepted_stamps: "undecoded",
        rm_cmd: "undecoded",
        kind: UnwrappedKind::QueryInterfaceOnly,
    },
];

const _: () = {
    let mut raw = 0usize;
    let mut qi_only = 0usize;
    let mut i = 0usize;
    while i < UNWRAPPED_APIS.len() {
        match UNWRAPPED_APIS[i].kind {
            UnwrappedKind::RawWrapper => raw += 1,
            UnwrappedKind::QueryInterfaceOnly => qi_only += 1,
        }
        i += 1;
    }
    assert!(raw == UNWRAPPED_RAW_WRAPPER_COUNT);
    assert!(qi_only == UNWRAPPED_QI_ONLY_COUNT);
};

// ---------------------------------------------------------------------------
// Raw wrappers (395; non-gap leftovers)
// ---------------------------------------------------------------------------

// Typed-wrapper implementation groups (audit remediation). Wrapper blocks
// for the 334 MISSING/PARTIAL audit APIs were split into these files; all
// names remain re-exported here so `crate::api::*` coverage is unchanged.
mod clock_power;
mod fan_illum_misc;
mod lpwr;
mod misc;
mod perf_a;
mod perf_b;
mod unnamed_a;
mod unnamed_b;
pub use clock_power::*;
pub use fan_illum_misc::*;
pub use lpwr::*;
pub use misc::*;
pub use perf_a::*;
pub use perf_b::*;
pub use unnamed_a::*;
pub use unnamed_b::*;

nvapi! {
    pub type DIAG_ModeRestrictInfoFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pInfo: *mut c_void) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_DIAG_ModeRestrictInfo` (ID `0x361bf51c`; family `DIAG`).
    ///
    /// Audit matrix: handler_va `0x7c700`; no versioned struct (the
    /// `0x50188`/`0x2080A036` stamps belong to
    /// `Unknown_2AD3DBAB_PowerMonitorGetStatusV45`, not this DIAG API).
    ///
    /// ABI (620.73.04 shim handler `0x7c700`): `(hPhysicalGpu, pInfo)`; RM
    /// control `0x26` (12 B internal) writes bit0 into pInfo dword +4.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_DIAG_ModeRestrictInfo;
}

nvapi! {
    pub type Diag_ResetPexCountersFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, flags: u32) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Diag_ResetPexCounters` (ID `0x9e724364`; family `Diag_`).
    ///
    /// Audit matrix: handler_va `0x7c8e0`; accepted_stamps `none (h, w1 scalar)`; rm_cmd `undecoded`.
    ///
    /// ABI (620.73.04 shim handler `0x7c8e0`): `(hPhysicalGpu, w1)`; the second
    /// argument is a 32-bit scalar stored in the RM request (+12), not a pointer.
    /// Mutating reset entry point: raw only, not qualified, NOT a safe API.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Diag_ResetPexCounters;
}

nvapi! {
    pub type EnumPhysicalGPUsInternalFn = extern "C" fn(nvGPUHandle: *mut [NvPhysicalGpuHandle; NVAPI_MAX_PHYSICAL_GPUS], pGpuCount: *mut u32) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_EnumPhysicalGPUsInternal` (ID `0x264c5763`; family `EnumPhysicalGPUsInternal`).
    ///
    /// Audit matrix: handler_va `0xb430`; accepted_stamps `none (pHandles, pCount)`; rm_cmd `undecoded`.
    ///
    /// ABI (620.73.04 shim handler `0xb430`): `(pHandles, pCount)`, same shape as
    /// `NvAPI_EnumPhysicalGPUs`: writes 8-byte opaque handles into the array and
    /// the count into `*pGpuCount` from RM control `0x02`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_EnumPhysicalGPUsInternal;
}

nvapi! {
    pub type GPS_GetPM1AvailableFn = extern "C" fn(pAvailable: *mut u32) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPS_GetPM1Available` (ID `0x7a2d309e`; family `GPS`).
    ///
    /// Audit matrix: handler_va `0x7da00`; accepted_stamps `none (single *mut u32 out)`; rm_cmd `undecoded`.
    ///
    /// ABI (620.73.04 shim handler `0x7da00`): single output `*mut u32`, no
    /// version stamp. Live GB10: `NVAPI_NOT_SUPPORTED (-104)`. No GPU handle
    /// parameter.
    ///
    /// Reference comments:
    /// `NvAPI_GPS_GetPM1Available` — DriverInvoker::getBoostClock - get PM1 availability (boost-clock status)
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPS_GetPM1Available;
}

nvapi! {
    pub type GPS_SetPM1AvailableFn = extern "C" fn(available: u32) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPS_SetPM1Available` (ID `0xe262027c`; family `GPS`).
    ///
    /// Audit matrix: handler_va `0x7da90`; accepted_stamps `none (single u32)`; rm_cmd `undecoded`.
    ///
    /// ABI (620.73.04 shim handler `0x7da90`): single 32-bit value in w0
    /// (RM selector `0x2e` with value). Mutating / action entry point: raw
    /// only, not qualified, and intentionally NOT exposed as a safe API.
    ///
    /// Reference comments:
    /// `NvAPI_GPS_SetPM1Available` — DriverInvoker::setBoostClock - set PM1 availability
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPS_SetPM1Available;
}

nvapi! {
    pub type GPU_ClearPCIELinkAERInfoFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut c_void) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_ClearPCIELinkAERInfo` (ID `0x521566bb`; family `GPU`).
    ///
    /// Audit matrix: handler_va `0xff20`; accepted_stamps `undecoded`; rm_cmd `undecoded`.
    ///
    /// ABI placeholder (generic device convention `(hPhysicalGpu, pParams)`)
    /// for a version-stamped/opaque parameter struct; handler/version
    /// acceptance varies by ID. Verify the handler ABI before calling; the
    /// module-level override list documents handlers with different shapes.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_ClearPCIELinkAERInfo;
}

nvapi! {
    pub type GPU_GetAllGpusOnSameBoardFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut c_void) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_GetAllGpusOnSameBoard` (ID `0x4db019e6`; family `Get`).
    ///
    /// Audit matrix: handler_va `0xd300`; accepted_stamps `undecoded`; rm_cmd `undecoded`.
    ///
    /// ABI placeholder (generic device convention `(hPhysicalGpu, pParams)`)
    /// for a version-stamped/opaque parameter struct; handler/version
    /// acceptance varies by ID. Verify the handler ABI before calling; the
    /// module-level override list documents handlers with different shapes.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_GetAllGpusOnSameBoard;
}

nvapi! {
    pub type GPU_GetBrandTypeFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut c_void) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_GetBrandType` (ID `0x52d0709`; family `Get`).
    ///
    /// Audit matrix: handler_va `0x10830`; accepted_stamps `undecoded`; rm_cmd `undecoded`.
    ///
    /// ABI placeholder (generic device convention `(hPhysicalGpu, pParams)`)
    /// for a version-stamped/opaque parameter struct; handler/version
    /// acceptance varies by ID. Verify the handler ABI before calling; the
    /// module-level override list documents handlers with different shapes.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_GetBrandType;
}

nvapi! {
    pub type GPU_GetComputePrecisionInfoFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut c_void) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_GetComputePrecisionInfo` (ID `0x8f01b624`; family `Get`).
    ///
    /// Audit matrix: handler_va `0xe870`; accepted_stamps `undecoded`; rm_cmd `undecoded`.
    ///
    /// ABI placeholder (generic device convention `(hPhysicalGpu, pParams)`)
    /// for a version-stamped/opaque parameter struct; handler/version
    /// acceptance varies by ID. Verify the handler ABI before calling; the
    /// module-level override list documents handlers with different shapes.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_GetComputePrecisionInfo;
}

nvapi! {
    pub type GPU_GetExtendedMinorRevisionFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut c_void) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_GetExtendedMinorRevision` (ID `0x25f17421`; family `Get`).
    ///
    /// Audit matrix: handler_va `0xd9d0`; accepted_stamps `undecoded`; rm_cmd `undecoded`.
    ///
    /// ABI placeholder (generic device convention `(hPhysicalGpu, pParams)`)
    /// for a version-stamped/opaque parameter struct; handler/version
    /// acceptance varies by ID. Verify the handler ABI before calling; the
    /// module-level override list documents handlers with different shapes.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_GetExtendedMinorRevision;
}

nvapi! {
    pub type GPU_GetGPCMaskFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut c_void) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_GetGPCMask` (ID `0x7dbe90ab`; family `Get`).
    ///
    /// Audit matrix: handler_va `0xdc20`; accepted_stamps `undecoded`; rm_cmd `undecoded`.
    ///
    /// ABI placeholder (generic device convention `(hPhysicalGpu, pParams)`)
    /// for a version-stamped/opaque parameter struct; handler/version
    /// acceptance varies by ID. Verify the handler ABI before calling; the
    /// module-level override list documents handlers with different shapes.
    ///
    /// Reference comments:
    /// `NvAPI_GPU_GetGPCMask` — GPUHandle::queryArchitecture - system/GPU-type query
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_GetGPCMask;
}

nvapi! {
    pub type GPU_GetHardwareQualTypeFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut c_void) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_GetHardwareQualType` (ID `0xf91e777b`; family `Get`).
    ///
    /// Audit matrix: handler_va `0xdb40`; accepted_stamps `undecoded`; rm_cmd `undecoded`.
    ///
    /// ABI placeholder (generic device convention `(hPhysicalGpu, pParams)`)
    /// for a version-stamped/opaque parameter struct; handler/version
    /// acceptance varies by ID. Verify the handler ABI before calling; the
    /// module-level override list documents handlers with different shapes.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_GetHardwareQualType;
}

nvapi! {
    pub type GPU_GetInternalDisplaysFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut c_void) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_GetInternalDisplays` (ID `0x11fbd838`; family `Get`).
    ///
    /// Audit matrix: handler_va `0xada0`; accepted_stamps `undecoded`; rm_cmd `undecoded`.
    ///
    /// ABI placeholder (generic device convention `(hPhysicalGpu, pParams)`)
    /// for a version-stamped/opaque parameter struct; handler/version
    /// acceptance varies by ID. Verify the handler ABI before calling; the
    /// module-level override list documents handlers with different shapes.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_GetInternalDisplays;
}

nvapi! {
    pub type GPU_GetLpwrStatisticsFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut c_void) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_GetLpwrStatistics` (ID `0xd62044b0`; family `Get`).
    ///
    /// Audit matrix: handler_va `0x55fb0`; accepted_stamps `undecoded`; rm_cmd `undecoded`.
    /// Live/RE protocol: 09-gap-fill-2 §2.2 / G58: live GB10 explicit NVAPI_NOT_SUPPORTED (-104) stub.
    ///
    /// ABI placeholder (generic device convention `(hPhysicalGpu, pParams)`)
    /// for a version-stamped/opaque parameter struct; handler/version
    /// acceptance varies by ID. Verify the handler ABI before calling; the
    /// module-level override list documents handlers with different shapes.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_GetLpwrStatistics;
}

nvapi! {
    pub type GPU_GetMemPartitionMaskFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut c_void) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_GetMemPartitionMask` (ID `0x329d77cd`; family `Get`).
    ///
    /// Audit matrix: handler_va `0xdd90`; accepted_stamps `undecoded`; rm_cmd `undecoded`.
    ///
    /// ABI placeholder (generic device convention `(hPhysicalGpu, pParams)`)
    /// for a version-stamped/opaque parameter struct; handler/version
    /// acceptance varies by ID. Verify the handler ABI before calling; the
    /// module-level override list documents handlers with different shapes.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_GetMemPartitionMask;
}

nvapi! {
    pub type GPU_GetPmuFanControlBlockFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut c_void) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_GetPmuFanControlBlock` (ID `0xc3adab77`; family `Get`).
    ///
    /// Audit matrix: handler_va `0x26c80`; accepted_stamps `undecoded`; rm_cmd `undecoded`.
    ///
    /// ABI placeholder (generic device convention `(hPhysicalGpu, pParams)`)
    /// for a version-stamped/opaque parameter struct; handler/version
    /// acceptance varies by ID. Verify the handler ABI before calling; the
    /// module-level override list documents handlers with different shapes.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_GetPmuFanControlBlock;
}

nvapi! {
    pub type GPU_GetRamConfigStrapFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut c_void) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_GetRamConfigStrap` (ID `0x51ccdb2a`; family `Get`).
    ///
    /// Audit matrix: handler_va `0xd6c0`; accepted_stamps `undecoded`; rm_cmd `undecoded`.
    ///
    /// ABI placeholder (generic device convention `(hPhysicalGpu, pParams)`)
    /// for a version-stamped/opaque parameter struct; handler/version
    /// acceptance varies by ID. Verify the handler ABI before calling; the
    /// module-level override list documents handlers with different shapes.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_GetRamConfigStrap;
}

nvapi! {
    pub type GPU_GetSMMaskFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut c_void) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_GetSMMask` (ID `0xeb7af173`; family `Get`).
    ///
    /// Audit matrix: handler_va `0xdd80`; accepted_stamps `undecoded`; rm_cmd `undecoded`.
    ///
    /// ABI placeholder (generic device convention `(hPhysicalGpu, pParams)`)
    /// for a version-stamped/opaque parameter struct; handler/version
    /// acceptance varies by ID. Verify the handler ABI before calling; the
    /// module-level override list documents handlers with different shapes.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_GetSMMask;
}

nvapi! {
    pub type GPU_GetSampleTypeFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut c_void) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_GetSampleType` (ID `0x32e1d697`; family `Get`).
    ///
    /// Audit matrix: handler_va `0xda70`; accepted_stamps `undecoded`; rm_cmd `undecoded`.
    ///
    /// ABI placeholder (generic device convention `(hPhysicalGpu, pParams)`)
    /// for a version-stamped/opaque parameter struct; handler/version
    /// acceptance varies by ID. Verify the handler ABI before calling; the
    /// module-level override list documents handlers with different shapes.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_GetSampleType;
}

nvapi! {
    pub type GPU_GetTPCMaskFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut c_void) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_GetTPCMask` (ID `0x4a35df54`; family `Get`).
    ///
    /// Audit matrix: handler_va `0xdd70`; accepted_stamps `undecoded`; rm_cmd `undecoded`.
    ///
    /// ABI placeholder (generic device convention `(hPhysicalGpu, pParams)`)
    /// for a version-stamped/opaque parameter struct; handler/version
    /// acceptance varies by ID. Verify the handler ABI before calling; the
    /// module-level override list documents handlers with different shapes.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_GetTPCMask;
}

nvapi! {
    pub type GPU_GetTPCMaskOnGPCFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut c_void) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_GetTPCMaskOnGPC` (ID `0xed74af30`; family `Get`).
    ///
    /// Audit matrix: handler_va `0xdcc0`; accepted_stamps `undecoded`; rm_cmd `undecoded`.
    ///
    /// ABI placeholder (generic device convention `(hPhysicalGpu, pParams)`)
    /// for a version-stamped/opaque parameter struct; handler/version
    /// acceptance varies by ID. Verify the handler ABI before calling; the
    /// module-level override list documents handlers with different shapes.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_GetTPCMaskOnGPC;
}

nvapi! {
    pub type GPU_HandleAELPGFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut c_void) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_HandleAELPG` (ID `0x48ec6e45`; family `GPU`).
    ///
    /// Audit matrix: handler_va `0xef40`; accepted_stamps `undecoded`; rm_cmd `undecoded`.
    ///
    /// ABI placeholder (generic device convention `(hPhysicalGpu, pParams)`)
    /// for a version-stamped/opaque parameter struct; handler/version
    /// acceptance varies by ID. Verify the handler ABI before calling; the
    /// module-level override list documents handlers with different shapes.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_HandleAELPG;
}

nvapi! {
    pub type GPU_LpwrResetModeFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut c_void) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_LpwrResetMode` (ID `0x4a397f86`; family `Lpwr`).
    ///
    /// Audit matrix: handler_va `0x564c0`; accepted_stamps `undecoded`; rm_cmd `undecoded`.
    ///
    /// ABI placeholder (generic device convention `(hPhysicalGpu, pParams)`)
    /// for a version-stamped/opaque parameter struct; handler/version
    /// acceptance varies by ID. Verify the handler ABI before calling; the
    /// module-level override list documents handlers with different shapes.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_LpwrResetMode;
}

nvapi! {
    pub type GPU_NVLINK_ReserveCountersFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut c_void) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_NVLINK_ReserveCounters` (ID `0xbcc45de1`; family `GPU`).
    ///
    /// Audit matrix: handler_va `0x13b90`; accepted_stamps `undecoded`; rm_cmd `undecoded`.
    ///
    /// ABI placeholder (generic device convention `(hPhysicalGpu, pParams)`)
    /// for a version-stamped/opaque parameter struct; handler/version
    /// acceptance varies by ID. Verify the handler ABI before calling; the
    /// module-level override list documents handlers with different shapes.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_NVLINK_ReserveCounters;
}

nvapi! {
    pub type GPU_PerfVfChangeInjectFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut c_void) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_PerfVfChangeInject` (ID `0xf0939208`; family `PerfVf`).
    ///
    /// Audit matrix: handler_va `0x71230`; accepted_stamps `undecoded`; rm_cmd `undecoded`.
    ///
    /// ABI placeholder (default device convention) for an entry whose 620.73.04
    /// shim handler `0x71230` is `mov w0, #-3; ret` (NVAPI_NO_IMPLEMENTATION stub
    /// with no argument access). It is not a live write on Linux; raw only.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_PerfVfChangeInject;
}

nvapi! {
    pub type GPU_SetDeepIdleStatisticsModeFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut c_void) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_SetDeepIdleStatisticsMode` (ID `0xd81420bc`; family `Set`).
    ///
    /// Audit matrix: handler_va `0xc0c0`; accepted_stamps `undecoded`; rm_cmd `undecoded`.
    ///
    /// ABI placeholder (generic device convention `(hPhysicalGpu, pParams)`)
    /// for a version-stamped/opaque parameter struct; handler/version
    /// acceptance varies by ID. Verify the handler ABI before calling; the
    /// module-level override list documents handlers with different shapes.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_SetDeepIdleStatisticsMode;
}

nvapi! {
    pub type GPU_SetPerfClockControlFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, param0: u32, param1: u32, param2: u32) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_SetPerfClockControl` (ID `0xfe0e5187`; family `Set`).
    ///
    /// Audit matrix: handler_va `0x72800`; accepted_stamps `none (h, u32 x3)`; rm_cmd `undecoded`.
    ///
    /// ABI (620.73.04 shim handler `0x72800`): `(hPhysicalGpu, w1, w2, w3)`.
    /// The three scalar dwords are packed with the handle into an RM control
    /// request (`RM 0x62`; GET sibling `0x63`). This is a mutating / action entry
    /// point: raw only, not qualified, and intentionally NOT exposed as a safe API.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_SetPerfClockControl;
}

nvapi! {
    pub type GPU_SetPmuFanControlBlockFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut c_void) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_SetPmuFanControlBlock` (ID `0xb699f73a`; family `Set`).
    ///
    /// Audit matrix: handler_va `0x26c90`; accepted_stamps `undecoded`; rm_cmd `undecoded`.
    ///
    /// ABI placeholder (generic device convention `(hPhysicalGpu, pParams)`)
    /// for a version-stamped/opaque parameter struct; handler/version
    /// acceptance varies by ID. Verify the handler ABI before calling; the
    /// module-level override list documents handlers with different shapes.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_SetPmuFanControlBlock;
}

nvapi! {
    pub type GPU_SetThermalSlowdownStateFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut c_void) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_SetThermalSlowdownState` (ID `0x1b71d425`; family `Set`).
    ///
    /// Audit matrix: handler_va `0x21830`; accepted_stamps `undecoded`; rm_cmd `undecoded`.
    ///
    /// ABI placeholder (generic device convention `(hPhysicalGpu, pParams)`)
    /// for a version-stamped/opaque parameter struct; handler/version
    /// acceptance varies by ID. Verify the handler ABI before calling; the
    /// module-level override list documents handlers with different shapes.
    ///
    /// Reference comments:
    /// `NvAPI_GPU_SetThermalSlowdownState` — GPUHandle::setThermalSlowdown - ClientThermalSlowdownSetStatus (enable/disable 0xFFFF)
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_SetThermalSlowdownState;
}

nvapi! {
    pub type SYS_CheckIfDriverHackedForSLIFn = extern "C" fn(pResult: *mut u8) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_SYS_CheckIfDriverHackedForSLI` (ID `0x79e4d097`; family `SYS_`).
    ///
    /// Audit matrix: handler_va `0x7cdf0`; accepted_stamps `none (single output byte*)`; rm_cmd `0xaf`.
    ///
    /// ABI (620.73.04 shim handler `0x7cdf0`): single output byte pointer; no
    /// version stamp. Issues RM control `0xaf` (8 B) and writes the low byte of
    /// the reply to `*pResult`. No GPU handle parameter.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_SYS_CheckIfDriverHackedForSLI;
}

nvapi! {
    pub type SYS_GetChipSetTopologyStatusFn = extern "C" fn(pStatus: *mut c_void) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_SYS_GetChipSetTopologyStatus` (ID `0x8a50f126`; family `SYS_`).
    ///
    /// Audit matrix: handler_va `0x7ce70`; accepted_stamps `none (-104 bare stub)`; rm_cmd `none (-104 stub)`.
    ///
    /// ABI placeholder: the Linux 620.73.04 handler `0x7ce70` is a bare
    /// `mov w0, #-104; ret` (NVAPI_NOT_SUPPORTED) stub with no argument access.
    /// A single output/status pointer is declared from the API name only;
    /// argument shape and layout are unverified.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_SYS_GetChipSetTopologyStatus;
}

nvapi! {
    pub type SYS_GetDisplayPowerSavingStateFn = extern "C" fn(pState: *mut c_void) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_SYS_GetDisplayPowerSavingState` (ID `0xd8bf768c`; family `SYS_`).
    ///
    /// Audit matrix: handler_va `0x7d2f0`; accepted_stamps `none (-104 bare stub)`; rm_cmd `none (-104 stub)`.
    ///
    /// ABI placeholder: the Linux 620.73.04 handler `0x7d2f0` is a bare
    /// `mov w0, #-104; ret` (NVAPI_NOT_SUPPORTED) stub with no argument access.
    /// A single output/status pointer is declared from the API name only;
    /// argument shape and layout are unverified.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_SYS_GetDisplayPowerSavingState;
}

nvapi! {
    pub type SYS_SpbControlFn = extern "C" fn(selector: u32, param: u32, pData: *mut c_void) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_SYS_SpbControl` (ID `0x60a56701`; family `SYS_`).
    ///
    /// Audit matrix: handler_va `0x7d8f0`; accepted_stamps `none ((u32, u32, *mut c_void))`; rm_cmd `0x7f`.
    ///
    /// ABI (620.73.04 shim handler `0x7d8f0`): `(w0, w1, x2)`; the handler
    /// checks `selector <= 0x1ff`, `param` bounds and non-NULL `pData`, reads an
    /// input dword from `*pData`, and dispatches RM control `0x7f` (16 B).
    /// Selector/parameter semantics unverified; control/action entry point,
    /// raw only and not exposed as a safe API.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_SYS_SpbControl;
}

nvapi! {
    pub type SwInstr_CloseCaptureSessionFn = extern "C" fn(pParams: *mut c_void) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_SwInstr_CloseCaptureSession` (ID `0x7def8998`; family `SwInstr`).
    ///
    /// Audit matrix: handler_va `0xb650`; accepted_stamps `none (-104 stub)`; rm_cmd `none (-104 stub)`.
    ///
    /// ABI placeholder: the Linux 620.73.04 shim handlers for all 9
    /// `NvAPI_SwInstr_*` IDs (`0xb610`..`0xb690`) are bare
    /// `mov w0, #-104; ret` (NVAPI_NOT_SUPPORTED) stubs with no argument
    /// access. The real argument list is unverified; a single opaque pointer
    /// is declared only to keep a callable raw symbol.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_SwInstr_CloseCaptureSession;
}

nvapi! {
    pub type SwInstr_GetCapabilitiesFn = extern "C" fn(pParams: *mut c_void) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_SwInstr_GetCapabilities` (ID `0xc0c4c680`; family `SwInstr`).
    ///
    /// Audit matrix: handler_va `0xb630`; accepted_stamps `none (-104 stub)`; rm_cmd `none (-104 stub)`.
    ///
    /// ABI placeholder: the Linux 620.73.04 shim handlers for all 9
    /// `NvAPI_SwInstr_*` IDs (`0xb610`..`0xb690`) are bare
    /// `mov w0, #-104; ret` (NVAPI_NOT_SUPPORTED) stubs with no argument
    /// access. The real argument list is unverified; a single opaque pointer
    /// is declared only to keep a callable raw symbol.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_SwInstr_GetCapabilities;
}

nvapi! {
    pub type SwInstr_GetCaptureDataFn = extern "C" fn(pParams: *mut c_void) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_SwInstr_GetCaptureData` (ID `0xfb90bdc1`; family `SwInstr`).
    ///
    /// Audit matrix: handler_va `0xb680`; accepted_stamps `none (-104 stub)`; rm_cmd `none (-104 stub)`.
    ///
    /// ABI placeholder: the Linux 620.73.04 shim handlers for all 9
    /// `NvAPI_SwInstr_*` IDs (`0xb610`..`0xb690`) are bare
    /// `mov w0, #-104; ret` (NVAPI_NOT_SUPPORTED) stubs with no argument
    /// access. The real argument list is unverified; a single opaque pointer
    /// is declared only to keep a callable raw symbol.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_SwInstr_GetCaptureData;
}

nvapi! {
    pub type SwInstr_GetInterfaceRevisionFn = extern "C" fn(pParams: *mut c_void) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_SwInstr_GetInterfaceRevision` (ID `0x55a45ad2`; family `SwInstr`).
    ///
    /// Audit matrix: handler_va `0xb610`; accepted_stamps `none (-104 stub)`; rm_cmd `none (-104 stub)`.
    ///
    /// ABI placeholder: the Linux 620.73.04 shim handlers for all 9
    /// `NvAPI_SwInstr_*` IDs (`0xb610`..`0xb690`) are bare
    /// `mov w0, #-104; ret` (NVAPI_NOT_SUPPORTED) stubs with no argument
    /// access. The real argument list is unverified; a single opaque pointer
    /// is declared only to keep a callable raw symbol.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_SwInstr_GetInterfaceRevision;
}

nvapi! {
    pub type SwInstr_GetSensorPointsFn = extern "C" fn(pParams: *mut c_void) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_SwInstr_GetSensorPoints` (ID `0x8b8c90e4`; family `SwInstr`).
    ///
    /// Audit matrix: handler_va `0xb620`; accepted_stamps `none (-104 stub)`; rm_cmd `none (-104 stub)`.
    ///
    /// ABI placeholder: the Linux 620.73.04 shim handlers for all 9
    /// `NvAPI_SwInstr_*` IDs (`0xb610`..`0xb690`) are bare
    /// `mov w0, #-104; ret` (NVAPI_NOT_SUPPORTED) stubs with no argument
    /// access. The real argument list is unverified; a single opaque pointer
    /// is declared only to keep a callable raw symbol.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_SwInstr_GetSensorPoints;
}

nvapi! {
    pub type SwInstr_GetSnapshotFn = extern "C" fn(pParams: *mut c_void) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_SwInstr_GetSnapshot` (ID `0xfa66ed29`; family `SwInstr`).
    ///
    /// Audit matrix: handler_va `0xb690`; accepted_stamps `none (-104 stub)`; rm_cmd `none (-104 stub)`.
    ///
    /// ABI placeholder: the Linux 620.73.04 shim handlers for all 9
    /// `NvAPI_SwInstr_*` IDs (`0xb610`..`0xb690`) are bare
    /// `mov w0, #-104; ret` (NVAPI_NOT_SUPPORTED) stubs with no argument
    /// access. The real argument list is unverified; a single opaque pointer
    /// is declared only to keep a callable raw symbol.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_SwInstr_GetSnapshot;
}

nvapi! {
    pub type SwInstr_OpenCaptureSessionFn = extern "C" fn(pParams: *mut c_void) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_SwInstr_OpenCaptureSession` (ID `0xacce03f4`; family `SwInstr`).
    ///
    /// Audit matrix: handler_va `0xb640`; accepted_stamps `none (-104 stub)`; rm_cmd `none (-104 stub)`.
    ///
    /// ABI placeholder: the Linux 620.73.04 shim handlers for all 9
    /// `NvAPI_SwInstr_*` IDs (`0xb610`..`0xb690`) are bare
    /// `mov w0, #-104; ret` (NVAPI_NOT_SUPPORTED) stubs with no argument
    /// access. The real argument list is unverified; a single opaque pointer
    /// is declared only to keep a callable raw symbol.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_SwInstr_OpenCaptureSession;
}

nvapi! {
    pub type SwInstr_StartCaptureSessionFn = extern "C" fn(pParams: *mut c_void) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_SwInstr_StartCaptureSession` (ID `0x29e0a109`; family `SwInstr`).
    ///
    /// Audit matrix: handler_va `0xb660`; accepted_stamps `none (-104 stub)`; rm_cmd `none (-104 stub)`.
    ///
    /// ABI placeholder: the Linux 620.73.04 shim handlers for all 9
    /// `NvAPI_SwInstr_*` IDs (`0xb610`..`0xb690`) are bare
    /// `mov w0, #-104; ret` (NVAPI_NOT_SUPPORTED) stubs with no argument
    /// access. The real argument list is unverified; a single opaque pointer
    /// is declared only to keep a callable raw symbol.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_SwInstr_StartCaptureSession;
}

nvapi! {
    pub type SwInstr_StopCaptureSessionFn = extern "C" fn(pParams: *mut c_void) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_SwInstr_StopCaptureSession` (ID `0x25abda26`; family `SwInstr`).
    ///
    /// Audit matrix: handler_va `0xb670`; accepted_stamps `none (-104 stub)`; rm_cmd `none (-104 stub)`.
    ///
    /// ABI placeholder: the Linux 620.73.04 shim handlers for all 9
    /// `NvAPI_SwInstr_*` IDs (`0xb610`..`0xb690`) are bare
    /// `mov w0, #-104; ret` (NVAPI_NOT_SUPPORTED) stubs with no argument
    /// access. The real argument list is unverified; a single opaque pointer
    /// is declared only to keep a callable raw symbol.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_SwInstr_StopCaptureSession;
}

nvapi! {
    pub type Unnamed_62FEDDDFFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut c_void) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_62FEDDDF` (ID `0x62fedddf`; family `Unnamed`).
    ///
    /// Audit matrix: handler_va `0x11ed0`; accepted_stamps `undecoded`; rm_cmd `undecoded`.
    ///
    /// ABI placeholder (generic device convention `(hPhysicalGpu, pParams)`)
    /// for an opaque/unidentified QI ID: semantics, versioned-struct layout and
    /// exact argument list are unverified. Do not assume acceptance or safety.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_62FEDDDF;
}

nvapi! {
    pub type Unnamed_86A328A1Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut c_void) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_86A328A1` (ID `0x86a328a1`; family `Unnamed`).
    ///
    /// Audit matrix: handler_va `0x11ec0`; accepted_stamps `undecoded`; rm_cmd `undecoded`.
    ///
    /// ABI placeholder (generic device convention `(hPhysicalGpu, pParams)`)
    /// for an opaque/unidentified QI ID: semantics, versioned-struct layout and
    /// exact argument list are unverified. Do not assume acceptance or safety.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_86A328A1;
}

nvapi! {
    pub type Unnamed_9F862880Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut c_void) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_9F862880` (ID `0x9f862880`; family `Unnamed`).
    ///
    /// Audit matrix: handler_va `0x8c8b0`; accepted_stamps `undecoded`; rm_cmd `undecoded`.
    ///
    /// ABI placeholder (generic device convention `(hPhysicalGpu, pParams)`)
    /// for an opaque/unidentified QI ID: semantics, versioned-struct layout and
    /// exact argument list are unverified. Do not assume acceptance or safety.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_9F862880;
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    /// Compile-checked wrapper coverage: every inventory `RawWrapper` name must
    /// resolve to a `pub unsafe fn` symbol (staged here or promoted into a
    /// canonical family module and re-exported through `sys::api`).
    #[test]
    fn wrapper_coverage_matches_395_400_matrix() {
        use crate::api::*;

        let mut wrapper_symbols = 0usize;
        macro_rules! touch_wrappers {
            ($($f:ident),* $(,)?) => {
                $(
                    let _ = $f;
                    wrapper_symbols += 1;
                )*
            };
        }
        touch_wrappers!(
            NvAPI_DIAG_GetEDCInfo,
            NvAPI_DIAG_GetRcErrorData,
            NvAPI_DIAG_ModeRestrictInfo,
            NvAPI_Diag_GetDiagnosticData,
            NvAPI_Diag_GetGC6DebugInfo,
            NvAPI_Diag_GetInternalThermalSensorInfo,
            NvAPI_Diag_GetPexCounters,
            NvAPI_Diag_GetThermalSensorInfo,
            NvAPI_Diag_ResetPexCounters,
            NvAPI_EnumPhysicalGPUsInternal,
            NvAPI_GPS_Ctrl,
            NvAPI_GPS_GetFrmData,
            NvAPI_GPS_GetPM1Available,
            NvAPI_GPS_GetPerfSensors,
            NvAPI_GPS_GetPerfSensorsInternal,
            NvAPI_GPS_SetPM1Available,
            NvAPI_GPU_ClearPCIELinkAERInfo,
            NvAPI_GPU_ClearPCIELinkErrorInfo,
            NvAPI_GPU_ClientFanPoliciesGetStatus,
            NvAPI_GPU_ClientIllumDevicesGetControl,
            NvAPI_GPU_ClientIllumDevicesGetInfo,
            NvAPI_GPU_ClientIllumDevicesSetControl,
            NvAPI_GPU_ClientIllumZonesGetControl,
            NvAPI_GPU_ClientIllumZonesGetInfo,
            NvAPI_GPU_ClientIllumZonesSetControl,
            NvAPI_GPU_ClientPwrPoliciesGetInfo,
            NvAPI_GPU_ClientPwrPoliciesGetStatus,
            NvAPI_GPU_ClockAdcDevicesGetControl,
            NvAPI_GPU_ClockAdcDevicesSetControl,
            NvAPI_GPU_ClockClkDomainRpc,
            NvAPI_GPU_ClockClkDomainsGetFreqInfo,
            NvAPI_GPU_ClockClkFreqControllersGetControl,
            NvAPI_GPU_ClockClkFreqControllersSetControl,
            NvAPI_GPU_ClockClkProgsGetControl,
            NvAPI_GPU_ClockClkProgsGetStatus,
            NvAPI_GPU_ClockClkProgsSetControl,
            NvAPI_GPU_ClockClkPropRegimesSetControl,
            NvAPI_GPU_ClockClkPropTopsGetControl,
            NvAPI_GPU_ClockClkPropTopsGetStatus,
            NvAPI_GPU_ClockClkPropTopsSetControl,
            NvAPI_GPU_ClockClkVfRelsGetStatus,
            NvAPI_GPU_ClockClkVfRelsSetControl,
            NvAPI_GPU_ClockNafllDevicesGetControl,
            NvAPI_GPU_ClockNafllDevicesSetControl,
            NvAPI_GPU_ClockPmumonClkDomainsGetSamples,
            NvAPI_GPU_ControlASPM,
            NvAPI_GPU_DisableLicensedFeature,
            NvAPI_GPU_FanArbiterGetInfo,
            NvAPI_GPU_FanArbiterGetStatus,
            NvAPI_GPU_FanPmumonFanCoolersGetSamples,
            NvAPI_GPU_FanPolicyGetInfo,
            NvAPI_GPU_FanPolicyGetStatus,
            NvAPI_GPU_FanTestGetInfo,
            NvAPI_GPU_FbPatchPbrForMining,
            NvAPI_GPU_FbSetReadLimit,
            NvAPI_GPU_FbSetRrd,
            NvAPI_GPU_FbSetWriteLimit,
            NvAPI_GPU_GPIOQueryLegalPins,
            NvAPI_GPU_GPIOWriteToPin,
            NvAPI_GPU_GetAllGpusOnSameBoard,
            NvAPI_GPU_GetBrandType,
            NvAPI_GPU_GetComputePrecisionInfo,
            NvAPI_GPU_GetDeepIdleStatistics,
            NvAPI_GPU_GetECCErrorInfoEx,
            NvAPI_GPU_GetExtendedMinorRevision,
            NvAPI_GPU_GetFrameBufferCalibrationLockFailures,
            NvAPI_GPU_GetGCXWakeUpReasonInfo,
            NvAPI_GPU_GetGPCMask,
            NvAPI_GPU_GetGPUInfo,
            NvAPI_GPU_GetGPUInfoInternal,
            NvAPI_GPU_GetGspFeatures,
            NvAPI_GPU_GetHDCPSupportStatus,
            NvAPI_GPU_GetHardwareQualType,
            NvAPI_GPU_GetInfoROMData,
            NvAPI_GPU_GetInternalDisplays,
            NvAPI_GPU_GetLicensableFeatures,
            NvAPI_GPU_GetLicensableFeaturesInternal,
            NvAPI_GPU_GetLpwrStatistics,
            NvAPI_GPU_GetManufacturingInfo,
            NvAPI_GPU_GetMemPartitionMask,
            NvAPI_GPU_GetP2PCapsData,
            NvAPI_GPU_GetPCIEInfo,
            NvAPI_GPU_GetPCIELinkSwitchErrorInfo,
            NvAPI_GPU_GetPCIELtrInfo,
            NvAPI_GPU_GetPerfClockControl,
            NvAPI_GPU_GetPerfFstate,
            NvAPI_GPU_GetPerfSensorCounterInfo,
            NvAPI_GPU_GetPmuFanControlBlock,
            NvAPI_GPU_GetPostTime,
            NvAPI_GPU_GetPowerConnectorStatus,
            NvAPI_GPU_GetPstateLimitsInfo,
            NvAPI_GPU_GetPstates,
            NvAPI_GPU_GetPstatesEx,
            NvAPI_GPU_GetPstatesInfo,
            NvAPI_GPU_GetRamConfigStrap,
            NvAPI_GPU_GetSKUInfo,
            NvAPI_GPU_GetSMMask,
            NvAPI_GPU_GetSampleType,
            NvAPI_GPU_GetTPCMask,
            NvAPI_GPU_GetTPCMaskOnGPC,
            NvAPI_GPU_GetVPRInfoData,
            NvAPI_GPU_GetVRReadyData,
            NvAPI_GPU_GetVbiosMxmVersion,
            NvAPI_GPU_GetVbiosOemInfo,
            NvAPI_GPU_GetVbiosProjectInfo,
            NvAPI_GPU_GetVirtualizationInfo,
            NvAPI_GPU_GetVoltagesInternal,
            NvAPI_GPU_Get_I2C_Ports_Info,
            NvAPI_GPU_HandleAELPG,
            NvAPI_GPU_HandlePSI,
            NvAPI_GPU_IllumDevicesGetControl,
            NvAPI_GPU_IllumDevicesGetInfo,
            NvAPI_GPU_IllumDevicesSetControl,
            NvAPI_GPU_IllumZonesGetControl,
            NvAPI_GPU_IllumZonesGetInfo,
            NvAPI_GPU_IllumZonesSetControl,
            NvAPI_GPU_LpwrApGetEnable,
            NvAPI_GPU_LpwrApGetStatistics,
            NvAPI_GPU_LpwrApGetSupport,
            NvAPI_GPU_LpwrApSetEnable,
            NvAPI_GPU_LpwrCacheEnable,
            NvAPI_GPU_LpwrCacheGetStatus,
            NvAPI_GPU_LpwrCgEnableMaskGet,
            NvAPI_GPU_LpwrCgEnableSet,
            NvAPI_GPU_LpwrCgSupportGet,
            NvAPI_GPU_LpwrDidleGetSupport,
            NvAPI_GPU_LpwrGetD3HotCyclesInfo,
            NvAPI_GPU_LpwrGetModeSupportMask,
            NvAPI_GPU_LpwrPexFeatureEnableSet,
            NvAPI_GPU_LpwrPexGetEnableStatus,
            NvAPI_GPU_LpwrPexGetStatistics,
            NvAPI_GPU_LpwrPexGetSupport,
            NvAPI_GPU_LpwrPexResetStats,
            NvAPI_GPU_LpwrPgEnable,
            NvAPI_GPU_LpwrPgGetEnable,
            NvAPI_GPU_LpwrPgGetStatistics,
            NvAPI_GPU_LpwrPgGetStatisticsExt,
            NvAPI_GPU_LpwrPgGetSubFeatureMask,
            NvAPI_GPU_LpwrPgGetSupport,
            NvAPI_GPU_LpwrPgGetSupportExt,
            NvAPI_GPU_LpwrPgResetStats,
            NvAPI_GPU_LpwrPgResetThreshold,
            NvAPI_GPU_LpwrPgSetMinThreshold,
            NvAPI_GPU_LpwrPgSetThreshold,
            NvAPI_GPU_LpwrPgSubFeatureMaskSet,
            NvAPI_GPU_LpwrPgislandGetStatistics,
            NvAPI_GPU_LpwrPgislandGetSupport,
            NvAPI_GPU_LpwrPsiCrossoverCurrrentSet,
            NvAPI_GPU_LpwrPsiEnableSet,
            NvAPI_GPU_LpwrPsiGetStatistics,
            NvAPI_GPU_LpwrPsiGetSupport,
            NvAPI_GPU_LpwrPsiResetStats,
            NvAPI_GPU_LpwrResetMode,
            NvAPI_GPU_LpwrRppgEnable,
            NvAPI_GPU_LpwrRppgGetStatistics,
            NvAPI_GPU_LpwrRppgGetSupport,
            NvAPI_GPU_LpwrRppgResetStats,
            NvAPI_GPU_LpwrSetMode,
            NvAPI_GPU_LpwrTestStart,
            NvAPI_GPU_LpwrTestStop,
            NvAPI_GPU_LpwrToggleWakeupType,
            NvAPI_GPU_NVLINK_ClearCounters,
            NvAPI_GPU_NVLINK_GetBridgeEEPROMStatus,
            NvAPI_GPU_NVLINK_GetCaps,
            NvAPI_GPU_NVLINK_GetCounters,
            NvAPI_GPU_NVLINK_GetErrorInfo,
            NvAPI_GPU_NVLINK_GetFatalErrorsCount,
            NvAPI_GPU_NVLINK_GetStatus,
            NvAPI_GPU_NVLINK_ReserveCounters,
            NvAPI_GPU_NneNneDescInference,
            NvAPI_GPU_NneNneDescsGetInfo,
            NvAPI_GPU_NneNneLayersGetInfo,
            NvAPI_GPU_NneNneVarsGetInfo,
            NvAPI_GPU_PerfChangeSeqGetControl,
            NvAPI_GPU_PerfChangeSeqGetInfo,
            NvAPI_GPU_PerfChangeSeqGetStatus,
            NvAPI_GPU_PerfChangeSeqSetControl,
            NvAPI_GPU_PerfClientPerfCfControllerGetInfo,
            NvAPI_GPU_PerfClientPerfCfControllerGetStatus,
            NvAPI_GPU_PerfClientPerfCfPolicyGetInfo,
            NvAPI_GPU_PerfClientPerfCfPolicyGetStatus,
            NvAPI_GPU_PerfClientPerfCfPwrModelProfileGetInfo,
            NvAPI_GPU_PerfClientPerfCfPwrModelProfileScale,
            NvAPI_GPU_PerfClientPerfCfPwrModelProfileScaleSetup,
            NvAPI_GPU_PerfDebugModeGetControl,
            NvAPI_GPU_PerfDebugModeGetControl_LEGACY,
            NvAPI_GPU_PerfDebugModeGetControl_Wrapper,
            NvAPI_GPU_PerfDebugModeGetInfo,
            NvAPI_GPU_PerfDebugModeGetInfo_Wrapper,
            NvAPI_GPU_PerfDebugModeGetStatus,
            NvAPI_GPU_PerfDebugModeGetStatus_LEGACY,
            NvAPI_GPU_PerfDebugModeSetControl,
            NvAPI_GPU_PerfDebugModeSetControl_LEGACY,
            NvAPI_GPU_PerfDebugModeSetControl_Wrapper,
            NvAPI_GPU_PerfGetOptpStatus,
            NvAPI_GPU_PerfModeBoost,
            NvAPI_GPU_PerfPerfCfControllerGetControl,
            NvAPI_GPU_PerfPerfCfControllerGetInfo,
            NvAPI_GPU_PerfPerfCfControllerGetStatus,
            NvAPI_GPU_PerfPerfCfControllerSetControl,
            NvAPI_GPU_PerfPerfCfPmSensorGetInfo,
            NvAPI_GPU_PerfPerfCfPmSensorGetStatus,
            NvAPI_GPU_PerfPerfCfPolicyGetControl,
            NvAPI_GPU_PerfPerfCfPolicyGetInfo,
            NvAPI_GPU_PerfPerfCfPolicyGetStatus,
            NvAPI_GPU_PerfPerfCfPolicySetControl,
            NvAPI_GPU_PerfPerfCfPwrModelGetInfo,
            NvAPI_GPU_PerfPerfCfPwrModelScale,
            NvAPI_GPU_PerfPerfCfPwrModelsGetStatus,
            NvAPI_GPU_PerfPerfCfSensorGetControl,
            NvAPI_GPU_PerfPerfCfSensorGetInfo,
            NvAPI_GPU_PerfPerfCfSensorGetStatus,
            NvAPI_GPU_PerfPerfCfSensorSetControl,
            NvAPI_GPU_PerfPerfCfTopologyGetControl,
            NvAPI_GPU_PerfPerfCfTopologyGetInfo,
            NvAPI_GPU_PerfPerfCfTopologyGetStatus,
            NvAPI_GPU_PerfPerfCfTopologySetControl,
            NvAPI_GPU_PerfPerfLimitsGetControl,
            NvAPI_GPU_PerfPerfLimitsGetInfo,
            NvAPI_GPU_PerfPerfLimitsGetStatus,
            NvAPI_GPU_PerfPerfLimitsSetControl,
            NvAPI_GPU_PerfPmumonPerfCfPmSensorsGetSamples,
            NvAPI_GPU_PerfPmumonPerfCfTopologiesGetSamples,
            NvAPI_GPU_PerfPmumonPerfPoliciesGetSamples,
            NvAPI_GPU_PerfPstatesGetControl,
            NvAPI_GPU_PerfPstatesGetStatus,
            NvAPI_GPU_PerfPstatesSetControl,
            NvAPI_GPU_PerfVfChangeInject,
            NvAPI_GPU_PerfVfTablesGetInfo,
            NvAPI_GPU_PerfVideoGetStatus,
            NvAPI_GPU_PerfVpstatesGetControl,
            NvAPI_GPU_PerfVpstatesGetInfo,
            NvAPI_GPU_PerfVpstatesSetControl,
            NvAPI_GPU_PowerDeviceGetInfo,
            NvAPI_GPU_PowerDeviceGetStatus,
            NvAPI_GPU_PowerEquationGetInfo,
            NvAPI_GPU_PowerLeakageGetInfo,
            NvAPI_GPU_PowerPolicyGetStatus,
            NvAPI_GPU_PwrPmumonPwrChannelsGetSamples,
            NvAPI_GPU_QueryFanSpinSenseSupport,
            NvAPI_GPU_SetClocks,
            NvAPI_GPU_SetDeepIdleStatisticsMode,
            NvAPI_GPU_SetPCIELtrInfo,
            NvAPI_GPU_SetPerfClockControl,
            NvAPI_GPU_SetPmuFanControlBlock,
            NvAPI_GPU_SetPstates,
            NvAPI_GPU_SetThermalSlowdownState,
            NvAPI_GPU_ThermHwFsSlowdownAmountGet,
            NvAPI_GPU_ThermMonitorsGetInfo,
            NvAPI_GPU_ThermMonitorsGetStatus,
            NvAPI_GPU_ThermalHwFsSetInfo,
            NvAPI_GPU_ThermalPmumonThermChannelsGetSamples,
            NvAPI_GPU_ThermalPolicyGetStatus,
            NvAPI_GPU_VdtEntriesGetInfo,
            NvAPI_GPU_VdtEntriesSetInfo,
            NvAPI_GPU_VdtGetInfo,
            NvAPI_GPU_VoltPmumonVoltRailsGetSamples,
            NvAPI_GPU_VoltVoltDevicesGetControl,
            NvAPI_GPU_VoltVoltDevicesSetControl,
            NvAPI_GPU_VoltVoltPoliciesGetControl,
            NvAPI_GPU_VoltVoltPoliciesGetInfo,
            NvAPI_GPU_VoltVoltPoliciesGetStatus,
            NvAPI_GPU_VoltVoltPoliciesSetControl,
            NvAPI_NGX_GetDriverFeatureSupport,
            NvAPI_SYS_CheckIfDriverHackedForSLI,
            NvAPI_SYS_GetChipSetTopologyStatus,
            NvAPI_SYS_GetCpuInfo,
            NvAPI_SYS_GetDisplayPowerSavingState,
            NvAPI_SYS_GetDriverAndBranchVersionEx,
            NvAPI_SYS_GetPowerStatus,
            NvAPI_SYS_GetVGXInfo,
            NvAPI_SYS_SpbBatchControl,
            NvAPI_SYS_SpbControl,
            NvAPI_SwInstr_CloseCaptureSession,
            NvAPI_SwInstr_GetCapabilities,
            NvAPI_SwInstr_GetCaptureData,
            NvAPI_SwInstr_GetInterfaceRevision,
            NvAPI_SwInstr_GetSensorPoints,
            NvAPI_SwInstr_GetSnapshot,
            NvAPI_SwInstr_OpenCaptureSession,
            NvAPI_SwInstr_StartCaptureSession,
            NvAPI_SwInstr_StopCaptureSession,
            NvAPI_Unnamed_022A5282,
            NvAPI_Unnamed_049F7595,
            NvAPI_Unnamed_0872690D,
            NvAPI_Unnamed_0B14A837,
            NvAPI_Unnamed_0B4B33D7,
            NvAPI_Unnamed_0E23D347,
            NvAPI_Unnamed_0EF68E1F,
            NvAPI_Unnamed_0FDEE285,
            NvAPI_Unnamed_103701A6,
            NvAPI_Unnamed_115A8DFE,
            NvAPI_Unnamed_15D9BFB9,
            NvAPI_Unnamed_15E6FA94,
            NvAPI_Unnamed_1A102DFB,
            NvAPI_Unnamed_1B7AC7DD,
            NvAPI_Unnamed_1C926993,
            NvAPI_Unnamed_26E803B8,
            NvAPI_Unnamed_27A77671,
            NvAPI_Unnamed_29575DC3,
            NvAPI_Unnamed_2A34DF25,
            NvAPI_Unnamed_2C5A2275,
            NvAPI_Unnamed_2D6CA891,
            NvAPI_Unnamed_311BEE83,
            NvAPI_Unnamed_3124ABAE,
            NvAPI_Unnamed_32EA3B65,
            NvAPI_Unnamed_39545A7D,
            NvAPI_Unnamed_3BB50E77,
            NvAPI_Unnamed_3FC4D4C8,
            NvAPI_Unnamed_41361E43,
            NvAPI_Unnamed_42405CB3,
            NvAPI_Unnamed_44E31823,
            NvAPI_Unnamed_45E70678,
            NvAPI_Unnamed_479BC143,
            NvAPI_Unnamed_48201EE3,
            NvAPI_Unnamed_48A36529,
            NvAPI_Unnamed_4A1F6712,
            NvAPI_Unnamed_4B545875,
            NvAPI_Unnamed_5023CE11,
            NvAPI_Unnamed_53B22C68,
            NvAPI_Unnamed_5448648A,
            NvAPI_Unnamed_56C6B129,
            NvAPI_Unnamed_5AD9E0F6,
            NvAPI_Unnamed_5D73BB2F,
            NvAPI_Unnamed_5DA882DE,
            NvAPI_Unnamed_5E903070,
            NvAPI_Unnamed_5ECA7EE0,
            NvAPI_Unnamed_5FE7C031,
            NvAPI_Unnamed_62FEDDDF,
            NvAPI_Unnamed_653987ED,
            NvAPI_Unnamed_65AF1E25,
            NvAPI_Unnamed_66BC2DE4,
            NvAPI_Unnamed_6788D350,
            NvAPI_Unnamed_68F9DB5B,
            NvAPI_Unnamed_6A457201,
            NvAPI_Unnamed_6A7179AC,
            NvAPI_Unnamed_7174AB29,
            NvAPI_Unnamed_772C7C8D,
            NvAPI_Unnamed_796AD3E4,
            NvAPI_Unnamed_799F1266,
            NvAPI_Unnamed_7D2F8A70,
            NvAPI_Unnamed_86A328A1,
            NvAPI_Unnamed_881B0552,
            NvAPI_Unnamed_88A81174,
            NvAPI_Unnamed_9034C146,
            NvAPI_Unnamed_9268BFF6,
            NvAPI_Unnamed_92D51034,
            NvAPI_Unnamed_92FF0307,
            NvAPI_Unnamed_94281DD4,
            NvAPI_Unnamed_94C04D7C,
            NvAPI_Unnamed_95C7F488,
            NvAPI_Unnamed_991E343D,
            NvAPI_Unnamed_9C3F0CAC,
            NvAPI_Unnamed_9F862880,
            NvAPI_Unnamed_A241F6FF,
            NvAPI_Unnamed_A24985C3,
            NvAPI_Unnamed_AAAB7A56,
            NvAPI_Unnamed_ACD95468,
            NvAPI_Unnamed_AE8B8E03,
            NvAPI_Unnamed_B98C28BC,
            NvAPI_Unnamed_BD7DC1FB,
            NvAPI_Unnamed_BE48BDAB,
            NvAPI_Unnamed_BE94281E,
            NvAPI_Unnamed_BEDE983E,
            NvAPI_Unnamed_C268BC22,
            NvAPI_Unnamed_C3282B80,
            NvAPI_Unnamed_C374C29E,
            NvAPI_Unnamed_C570AE07,
            NvAPI_Unnamed_C78AB939,
            NvAPI_Unnamed_CC16585C,
            NvAPI_Unnamed_D0823634,
            NvAPI_Unnamed_D36EE85C,
            NvAPI_Unnamed_D5CC9797,
            NvAPI_Unnamed_D663DFFB,
            NvAPI_Unnamed_D974E707,
            NvAPI_Unnamed_D977E2C0,
            NvAPI_Unnamed_DC3E2E7A,
            NvAPI_Unnamed_DCB10EB4,
            NvAPI_Unnamed_DFB987FB,
            NvAPI_Unnamed_E348E803,
            NvAPI_Unnamed_E5EF574D,
            NvAPI_Unnamed_E6AAED18,
            NvAPI_Unnamed_E6B95925,
            NvAPI_Unnamed_E7278182,
            NvAPI_Unnamed_E7B693A4,
            NvAPI_Unnamed_E7D12D55,
            NvAPI_Unnamed_EDF47247,
            NvAPI_Unnamed_EF5D7395,
            NvAPI_Unnamed_F10EC6AD,
            NvAPI_Unnamed_F28F1BE0,
            NvAPI_Unnamed_F43D76F2,
            NvAPI_Unnamed_F5D0254F,
            NvAPI_Unnamed_FDB5B3FA,
            NvAPI_Unnamed_FDB7AA2D,
            NvAPI_Unnamed_FDCF2BC1,
        );
        assert_eq!(wrapper_symbols, UNWRAPPED_RAW_WRAPPER_COUNT);
        assert_eq!(UNWRAPPED_RAW_WRAPPER_COUNT, 395);
        assert_eq!(UNWRAPPED_QI_ONLY_COUNT, 5);
        assert_eq!(UNWRAPPED_TOTAL_COUNT, 400);
        assert_eq!(UNWRAPPED_APIS.len(), 400);

        let mut raw_entries = 0usize;
        let mut qi_entries = 0usize;
        let mut ids = HashSet::new();
        let mut names = HashSet::new();
        for entry in &UNWRAPPED_APIS {
            assert!(ids.insert(entry.id), "duplicate id {:#x}", entry.id);
            assert!(names.insert(entry.name), "duplicate name {}", entry.name);
            assert_eq!(
                entry.api.id(),
                entry.id,
                "Api/id mismatch for {}",
                entry.name
            );
            assert_eq!(
                crate::nvid::Api::from_id(entry.id).expect("inventory id must be registered"),
                entry.api,
                "Api::from_id mismatch for {}",
                entry.name
            );
            match entry.kind {
                UnwrappedKind::RawWrapper => {
                    raw_entries += 1;
                    assert!(
                        entry.name.starts_with("NvAPI_"),
                        "raw wrapper without NvAPI_ name"
                    );
                }
                UnwrappedKind::QueryInterfaceOnly => {
                    qi_entries += 1;
                    assert!(
                        entry.name.starts_with("Unknown_"),
                        "QI-only entry must be Unknown_"
                    );
                }
            }
        }
        assert_eq!(raw_entries, 395);
        assert_eq!(qi_entries, 5);
        assert_eq!(UNKNOWN_API_ENTRIES.len(), 5);
        for entry in &UNKNOWN_API_ENTRIES {
            assert_eq!(entry.api.id(), entry.id);
            assert!(
                UNWRAPPED_APIS
                    .iter()
                    .any(|e| e.id == entry.id && e.name == entry.name)
            );
            assert_eq!(
                crate::nvid::Api::from_id(entry.id).expect("unknown id registered"),
                entry.api
            );
        }
    }
}
