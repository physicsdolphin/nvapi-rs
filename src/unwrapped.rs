//! Safe read-only helpers for previously unwrapped NVAPI entry points whose
//! protocol and layout are established by the 620.73.04 audit evidence.
//!
//! All write/action entry points remain raw `unsafe` functions in
//! [`crate::sys::unwrapped`]. This module exposes only read-only GET surfaces:
//!
//! * [`driver_and_branch_version_ex`] — `NvAPI_SYS_GetDriverAndBranchVersionEx`
//!   (0xBF75A81E, Linux-only; exact 132-byte V1 layout, stamp `0x0001_0084`).
//! * [`PhysicalGpu::perf_clock_control`] — `NvAPI_GPU_GetPerfClockControl`
//!   (0x77D8F573; handler `(hGpu, out0*, out1*, out2*)`, no stamp gate; live
//!   GB10 outputs `(1, 1, 0)`). The companion `SetPerfClockControl` is raw-only.
//! * [`PhysicalGpu::power_connector_status`] —
//!   `NvAPI_GPU_GetPowerConnectorStatus` (0xBF739FFF; handler
//!   `(hGpu, out0*, out1*, out2*)`, optional pointers, no stamp gate; live GB10
//!   outputs zeros). Semantics remain undecoded.
//! * [`PhysicalGpu::perf_vf_tables_info`] — `NvAPI_GPU_PerfVfTablesGetInfo`
//!   (0x3F475F9B; V2 `0x2100C` → V1 `0x10A0C` stamp ladder). Only the two
//!   handler-written counts (+0x04, +0x408) are decoded; the raw output buffer
//!   is returned and entry record layouts remain unmodeled (`entries_decoded`
//!   is always `false`).
//!
//! The 24 probed Lpwr GETs, GPS/Diag/SwInstr/Clock/Perf-CF families, and all
//! `NvAPI_Unnamed_*` IDs stay raw-only in `nvapi_sys::unwrapped` because their
//! layouts/fields are not evidenced sufficiently for safe decoding.

use crate::PhysicalGpu;
use crate::sys;
use crate::sys::unwrapped::{
    NV_GPU_PERF_VF_TABLES_GET_INFO_V1_SIZE, NV_GPU_PERF_VF_TABLES_GET_INFO_V1_STAMP,
    NV_GPU_PERF_VF_TABLES_GET_INFO_V2_SIZE, NV_GPU_PERF_VF_TABLES_GET_INFO_V2_STAMP,
    NV_SYS_DRIVER_AND_BRANCH_VERSION_EX_V1,
};
use log::trace;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// Driver version and build-branch strings returned by
/// `NvAPI_SYS_GetDriverAndBranchVersionEx` (`0xbf75a81e`, Linux-only).
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Default, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DriverAndBranchVersionEx {
    /// Driver version string (V1 output at +0x04). Live Linux 620.73.04:
    /// `"620.73.04"`.
    pub driver_version: String,
    /// Driver build branch string (V1 output at +0x44). Live Linux 620.73.04:
    /// `"r621_20"`.
    pub build_branch: String,
}

/// Reads the driver version and build branch through
/// `NvAPI_SYS_GetDriverAndBranchVersionEx` (0xBF75A81E).
///
/// The Linux NVAPI shim exposes this ID (absent from every Windows nvapi64
/// table we hold); on platforms where QI resolution fails the call returns
/// `NVAPI_NO_IMPLEMENTATION (-3)`. The V1 layout (stamp `0x0001_0084`, 132
/// bytes, two 64-byte `NvAPI_ShortString` fields) is verified against the
/// 620.73.04 handler `0x7db00`; see `sys::unwrapped`.
pub fn driver_and_branch_version_ex() -> crate::NvapiResult<DriverAndBranchVersionEx> {
    trace!("driver_and_branch_version_ex()");
    let mut raw = NV_SYS_DRIVER_AND_BRANCH_VERSION_EX_V1::default();
    let status = unsafe { sys::api::NvAPI_SYS_GetDriverAndBranchVersionEx(&mut raw) };
    crate::status_result(sys::Api::NvAPI_SYS_GetDriverAndBranchVersionEx, status)?;
    Ok(DriverAndBranchVersionEx {
        driver_version: String::from(raw.driver_version),
        build_branch: String::from(raw.build_branch),
    })
}

/// Three raw output dwords from `NvAPI_GPU_GetPerfClockControl` (0x77D8F573).
///
/// The handler (620.73.04 `0x72890`) takes `(hGpu, out0*, out1*, out2*)` with
/// all outputs optional and no version stamp, issuing RM control `0x2080a020`
/// (4-byte GET, response 3 on GB10). Field semantics are not decoded; live
/// GB10 status 0 returned `(1, 1, 0)`.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PerfClockControlStatus {
    /// First output dword (live GB10: `1`).
    pub out0: u32,
    /// Second output dword (live GB10: `1`).
    pub out1: u32,
    /// Third output dword (live GB10: `0`).
    pub out2: u32,
}

impl PerfClockControlStatus {
    /// Raw output tuple as returned by the handler.
    pub const fn as_array(&self) -> [u32; 3] {
        [self.out0, self.out1, self.out2]
    }
}

/// Three raw output dwords from `NvAPI_GPU_GetPowerConnectorStatus`
/// (0xBF739FFF).
///
/// The handler (620.73.04 `0x54a60`) takes `(hGpu, out0*, out1*, out2*)` with
/// each output pointer optional and no version stamp, issuing RM control
/// `0x2080a020` variant `0x72` (20-byte internal request). Field semantics are
/// undecoded; live GB10 status 0 returned zeros for every output.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PowerConnectorStatus {
    /// First output dword (live GB10: `0`).
    pub out0: u32,
    /// Second output dword (live GB10: `0`).
    pub out1: u32,
    /// Third output dword (live GB10: `0`).
    pub out2: u32,
}

impl PowerConnectorStatus {
    /// Raw output tuple as returned by the handler.
    pub const fn as_array(&self) -> [u32; 3] {
        [self.out0, self.out1, self.out2]
    }
}

/// Structured raw result from `NvAPI_GPU_PerfVfTablesGetInfo` (0x3F475F9B).
///
/// The 620.73.04 handler `0x6dfa0` accepts V1 stamp `0x10a0c` (2572 B) and V2
/// stamp `0x2100c` (4108 B). It leaves the version dword untouched, writes the
/// primary entry count at +0x04 (capped at 64) and a secondary count at +0x408
/// (capped at 64 for V1 / 128 for V2). The entry record tables themselves are
/// not modeled, so only the stamps/counts are decoded and `raw` carries the
/// untouched bytes for later analysis.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct PerfVfTablesInfo {
    /// Accepted stamp sent to the handler (and echoed at output +0).
    pub stamp: u32,
    /// Primary entry count from output +0x04 (handler-capped at 64).
    pub count: u32,
    /// Secondary entry count from output +0x408 (handler-capped at 64 V1 /
    /// 128 V2).
    pub secondary_count: u32,
    /// Whether entry record tables were decoded. Always `false`: record
    /// layouts are unmodeled; only counts are decoded.
    pub entries_decoded: bool,
    /// Full raw output buffer (2572 B V1 / 4108 B V2).
    pub raw: Vec<u8>,
}

impl PhysicalGpu {
    /// Read-only helper for `NvAPI_GPU_GetPerfClockControl` (0x77D8F573).
    ///
    /// Safe wrapper around the handler-evidenced `(hGpu, out0*, out1*, out2*)`
    /// GET shape (620.73.04 handler `0x72890`; no version stamp gate; RM
    /// `0x2080a020`). Returns the three raw dwords; semantics are uninterpreted
    /// (live GB10 status 0: `(1, 1, 0)`).
    pub fn perf_clock_control(&self) -> crate::NvapiResult<PerfClockControlStatus> {
        trace!("gpu.perf_clock_control()");
        let mut out0 = 0u32;
        let mut out1 = 0u32;
        let mut out2 = 0u32;
        let status = unsafe {
            sys::api::NvAPI_GPU_GetPerfClockControl(*self.handle(), &mut out0, &mut out1, &mut out2)
        };
        crate::status_result(sys::Api::NvAPI_GPU_GetPerfClockControl, status)?;
        Ok(PerfClockControlStatus { out0, out1, out2 })
    }

    /// Read-only helper for `NvAPI_GPU_GetPowerConnectorStatus` (0xBF739FFF).
    ///
    /// Safe wrapper around the handler-evidenced `(hGpu, out0*, out1*, out2*)`
    /// GET shape (620.73.04 handler `0x54a60`; all outputs optional; no version
    /// stamp gate; RM control variant `0x72`). Returns the three raw dwords;
    /// semantics are undecoded (live GB10 status 0: all zeros).
    pub fn power_connector_status(&self) -> crate::NvapiResult<PowerConnectorStatus> {
        trace!("gpu.power_connector_status()");
        let mut out0 = 0u32;
        let mut out1 = 0u32;
        let mut out2 = 0u32;
        let status = unsafe {
            sys::api::NvAPI_GPU_GetPowerConnectorStatus(
                *self.handle(),
                &mut out0,
                &mut out1,
                &mut out2,
            )
        };
        crate::status_result(sys::Api::NvAPI_GPU_GetPowerConnectorStatus, status)?;
        Ok(PowerConnectorStatus { out0, out1, out2 })
    }

    /// Read-only structured helper for `NvAPI_GPU_PerfVfTablesGetInfo`
    /// (0x3F475F9B).
    ///
    /// Tries the V2 stamp `0x2100c` (4108 B) first, then falls back to V1
    /// `0x10a0c` (2572 B) on `NVAPI_INCOMPATIBLE_STRUCT_VERSION (-9)` (both are
    /// accepted by the 620.73.04 handler `0x6dfa0`; live GB10 returned status 0
    /// with empty tables for both, per `09-gap-fill-1.stage2a-archive.md`
    /// §4.1). Validates the echoed stamp and the handler's count caps (64
    /// primary; 64 V1 / 128 V2 secondary), and decodes only the counts written
    /// at +0x04 and +0x408 from the 620.73.04 shim handler disassembly; entry
    /// record tables remain opaque in `raw`. This is a read-only GET; no safe
    /// write API is exposed for this family.
    pub fn perf_vf_tables_info(&self) -> crate::NvapiResult<PerfVfTablesInfo> {
        trace!("gpu.perf_vf_tables_info()");
        let mut last_err = None;
        for (stamp, size) in [
            (
                NV_GPU_PERF_VF_TABLES_GET_INFO_V2_STAMP,
                NV_GPU_PERF_VF_TABLES_GET_INFO_V2_SIZE,
            ),
            (
                NV_GPU_PERF_VF_TABLES_GET_INFO_V1_STAMP,
                NV_GPU_PERF_VF_TABLES_GET_INFO_V1_SIZE,
            ),
        ] {
            let mut raw = vec![0u8; size];
            raw[0..4].copy_from_slice(&stamp.to_ne_bytes());
            let status = unsafe {
                sys::api::NvAPI_GPU_PerfVfTablesGetInfo(*self.handle(), raw.as_mut_ptr().cast())
            };
            match crate::status_result(sys::Api::NvAPI_GPU_PerfVfTablesGetInfo, status) {
                Ok(()) => {
                    let echoed = u32::from_ne_bytes([raw[0], raw[1], raw[2], raw[3]]);
                    if echoed != stamp {
                        last_err = Some(crate::NvapiError::new(
                            sys::Api::NvAPI_GPU_PerfVfTablesGetInfo,
                            sys::Status::IncompatibleStructVersion,
                        ));
                        continue;
                    }
                    let count = u32::from_ne_bytes([raw[4], raw[5], raw[6], raw[7]]);
                    let secondary_count =
                        u32::from_ne_bytes([raw[0x408], raw[0x409], raw[0x40a], raw[0x40b]]);
                    let max_secondary = if stamp == NV_GPU_PERF_VF_TABLES_GET_INFO_V2_STAMP {
                        128
                    } else {
                        64
                    };
                    if count > 64 || secondary_count > max_secondary {
                        return Err(crate::NvapiError::new(
                            sys::Api::NvAPI_GPU_PerfVfTablesGetInfo,
                            sys::Status::Error,
                        ));
                    }
                    return Ok(PerfVfTablesInfo {
                        stamp,
                        count,
                        secondary_count,
                        entries_decoded: false,
                        raw,
                    });
                }
                Err(err) if err.status == sys::Status::IncompatibleStructVersion => {
                    last_err = Some(err);
                }
                Err(err) => return Err(err),
            }
        }
        Err(last_err.unwrap_or_else(|| {
            crate::NvapiError::new(
                sys::Api::NvAPI_GPU_PerfVfTablesGetInfo,
                sys::Status::IncompatibleStructVersion,
            )
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn perf_vf_tables_layout_constants_pin_sizes_and_stamps() {
        assert_eq!(NV_GPU_PERF_VF_TABLES_GET_INFO_V1_STAMP, 0x0001_0A0C);
        assert_eq!(NV_GPU_PERF_VF_TABLES_GET_INFO_V1_SIZE, 0x0A0C);
        assert_eq!(NV_GPU_PERF_VF_TABLES_GET_INFO_V2_STAMP, 0x0002_100C);
        assert_eq!(NV_GPU_PERF_VF_TABLES_GET_INFO_V2_SIZE, 0x100C);
        // The high-level parser reads counts at +0x04 and +0x408; both tiers
        // must at least cover that header area (guards against size typos).
        assert!(NV_GPU_PERF_VF_TABLES_GET_INFO_V1_SIZE >= 0x40C);
        assert!(NV_GPU_PERF_VF_TABLES_GET_INFO_V2_SIZE >= 0x40C);
    }

    #[test]
    fn raw_status_structs_expose_array() {
        let p = PerfClockControlStatus {
            out0: 1,
            out1: 1,
            out2: 0,
        };
        assert_eq!(p.as_array(), [1, 1, 0]);
        let c = PowerConnectorStatus {
            out0: 0,
            out1: 0,
            out2: 0,
        };
        assert_eq!(c.as_array(), [0, 0, 0]);
    }
}
