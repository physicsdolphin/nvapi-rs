//! Typed-wrapper implementation group split from `unwrapped.rs` during
//! the raw-version audit remediation batch. Each `nvapi!` block below
//! used to live in `unwrapped.rs`; the group file is owned by one
//! implementation agent so typed structs/stamps/tests can be added
//! without concurrent edits to `unwrapped.rs`.
//!
//! Windows 621.40 audit remediation (group 4): every wrapper in this file
//! gates on a caller-supplied version/stamp dword at struct offset 0. The
//! accepted stamps are modeled as explicit constants, `#[repr(C)]`
//! versioned structs (`version: NvVersion` at +0) with an opaque payload
//! sized from the stamp's low-16 size field, and stamped `Default`/`new()`
//! constructors. Layouts beyond the version header remain undecoded unless
//! noted per struct.

use crate::gpu::pstate::{NV_GPU_PSTATES_EX_V1, NV_GPU_PSTATES_EX_V1_STAMP};
use crate::prelude_::*;

// NvAPI_GPU_SetClocks is consumed by nvoc-core's legacy clock path, so its
// typed definitions live in the always-compiled `gpu::clock` module; keep
// re-exporting them here for the standalone `sys::unwrapped` surface.
pub use crate::gpu::clock::{
    GPU_SetClocksFn, NV_GPU_SET_CLOCKS, NV_GPU_SET_CLOCKS_V1, NV_GPU_SET_CLOCKS_V1_STAMP,
    NV_GPU_SET_CLOCKS_V2, NV_GPU_SET_CLOCKS_V2_STAMP, NvAPI_GPU_SetClocks,
};

/// Defines an opaque, non-default versioned task struct: total size `size`
/// bytes (4-byte `NvVersion` at +0 plus opaque payload), a public accepted
/// stamp constant, a compile-time stamp-encoding check, a size assertion via
/// `nvversion!`, and a `Default`/`new()` pinned to the exact accepted stamp.
macro_rules! opaque_tier {
    (
        $(#[$meta:meta])*
        $struct:ident,
        $const:ident,
        $version:literal,
        $size:literal,
        $stamp:literal
    ) => {
        nvstruct! {
            $(#[$meta])*
            pub struct $struct {
                /// NVAPI structure version/stamp at +0.
                pub version: NvVersion,
                /// Opaque payload (+4..total size); layout not decoded.
                pub rest: Array<[u8; $size - 4]>,
            }
        }

        /// Accepted caller-stamp constant for the matching tier struct.
        pub const $const: u32 = $stamp;

        const _: () = assert!(
            ($stamp as u32) == ((($version as u32) << 16) | ($size as u32)),
            "tier stamp literal must equal (version << 16) | size"
        );

        nvversion! { $struct($version) = $size }

        impl Default for $struct {
            fn default() -> Self {
                let mut value = Self::zeroed();
                value.version = NvVersion::with_version($stamp);
                value
            }
        }

        impl $struct {
            /// Returns a zeroed instance stamped with this tier's accepted stamp.
            pub fn new() -> Self {
                Self::default()
            }
        }
    };
}

/// Defines the preferred/default opaque versioned tier: same as
/// [`opaque_tier!`] but uses `nvversion!`'s `@` arm so the unversioned alias
/// `$alias` and `Default` are pinned to this accepted stamp.
macro_rules! opaque_default_tier {
    (
        $(#[$meta:meta])*
        $struct:ident,
        $const:ident,
        $alias:ident,
        $version:literal,
        $size:literal,
        $stamp:literal
    ) => {
        nvstruct! {
            $(#[$meta])*
            pub struct $struct {
                /// NVAPI structure version/stamp at +0.
                pub version: NvVersion,
                /// Opaque payload (+4..total size); layout not decoded.
                pub rest: Array<[u8; $size - 4]>,
            }
        }

        /// Accepted caller-stamp constant for the matching tier struct.
        pub const $const: u32 = $stamp;

        const _: () = assert!(
            ($stamp as u32) == ((($version as u32) << 16) | ($size as u32)),
            "tier stamp literal must equal (version << 16) | size"
        );

        nvversion! { @=$alias $struct($version) = $size }

        impl $struct {
            /// Returns a zeroed instance stamped with this tier's accepted stamp.
            pub fn new() -> Self {
                Self::default()
            }
        }
    };
}

// ---------------------------------------------------------------------------
// NvAPI_GPU_GetPerfSensorCounterInfo (0x9BE35455)
// ---------------------------------------------------------------------------

// GetPerfSensorCounterInfo V1 params (stamp `0x10104`, 0x104 B = 260 B).
// 621.40 handler `0x180289240`: version gate at +0 accepts `0x10104`; the
// `0x21004` tier branch clears 0x100 payload bytes after +4.
opaque_tier! {
    /// Opaque V1 member counter params (stamp `0x10104`, 260 B).
    NV_GPU_PERF_SENSOR_COUNTER_INFO_V1,
    NV_GPU_PERF_SENSOR_COUNTER_INFO_V1_STAMP,
    1,
    0x104,
    0x0001_0104
}

// GetPerfSensorCounterInfo V2 params (stamp `0x21004`, 0x1004 B = 4100 B).
// 621.40 handler `0x180289240` (`0x1802895C8` compares `[r15]` against
// `0x21004`): clears 0x1000 payload bytes after +4. Default tier.
opaque_default_tier! {
    /// Opaque V2 member counter params (stamp `0x21004`, 4100 B).
    NV_GPU_PERF_SENSOR_COUNTER_INFO_V2,
    NV_GPU_PERF_SENSOR_COUNTER_INFO_V2_STAMP,
    NV_GPU_PERF_SENSOR_COUNTER_INFO,
    2,
    0x1004,
    0x0002_1004
}

nvapi! {
    pub type GPU_GetPerfSensorCounterInfoFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_PERF_SENSOR_COUNTER_INFO) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_GetPerfSensorCounterInfo` (ID `0x9be35455`; family `Get`).
    ///
    /// 621.40 audit: handler VA `0x180289240`; caller-struct version gate at +0
    /// (`0x18028945A`/`0x18028945D`/`0x180289464`) accepts stamps
    /// `0x10104` (V1, 0x104 B) and `0x21004` (V2, 0x1004 B), mismatch `-9`.
    /// The tier branch at `0x1802895C8` selects payload clear sizes 0x100 vs
    /// 0x1000 bytes after +4. Layout beyond the stamped size is opaque; the
    /// typed structs model the proven header plus sized payload.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_GetPerfSensorCounterInfo;
}

// ---------------------------------------------------------------------------
// NvAPI_GPU_PerfPerfCfPmSensorGetStatus (0xEC9C8717)
// ---------------------------------------------------------------------------

// PerfPerfCfPmSensorGetStatus V1 params (stamp `0x51D48`, 0x1D48 B = 7496 B).
opaque_tier! {
    /// Opaque V1 PM sensor status params (stamp `0x51D48`, 7496 B).
    NV_GPU_PERF_CF_PM_SENSOR_GET_STATUS_V1,
    NV_GPU_PERF_CF_PM_SENSOR_GET_STATUS_V1_STAMP,
    5,
    0x1D48,
    0x0005_1D48
}

// PerfPerfCfPmSensorGetStatus V2 params (stamp `0xA4148`, 0x4148 B = 16712 B).
opaque_default_tier! {
    /// Opaque V2 PM sensor status params (stamp `0xA4148`, 16712 B).
    NV_GPU_PERF_CF_PM_SENSOR_GET_STATUS_V2,
    NV_GPU_PERF_CF_PM_SENSOR_GET_STATUS_V2_STAMP,
    NV_GPU_PERF_CF_PM_SENSOR_GET_STATUS,
    10,
    0x4148,
    0x000A_4148
}

nvapi! {
    pub type GPU_PerfPerfCfPmSensorGetStatusFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_PERF_CF_PM_SENSOR_GET_STATUS) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_PerfPerfCfPmSensorGetStatus` (ID `0xec9c8717`; family `PerfPerfCf`).
    ///
    /// 621.40 audit: handler VA `0x18029F5A0`; caller-struct version gate at +0
    /// (`0x18029F7C4`/`0x18029F7CB`, repeated at `0x18029FD0D`/`0x18029FD56`)
    /// and adapter helper `0x18026CB90` (`0x18026CBD2`/`0x18026CC88`) accept
    /// stamps `0x51D48` (V1, 0x1D48 B) and `0xA4148` (V2, 0x4148 B), mismatch
    /// `-9`. Layout beyond the stamped size is opaque.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_PerfPerfCfPmSensorGetStatus;
}

// ---------------------------------------------------------------------------
// NvAPI_GPU_PerfPerfCfPolicyGetControl (0x69DE2C54)
// ---------------------------------------------------------------------------

opaque_default_tier! {
    /// Opaque policy control params (stamp `0x11548`, 5448 B).
    NV_GPU_PERF_CF_POLICY_GET_CONTROL_V1,
    NV_GPU_PERF_CF_POLICY_GET_CONTROL_V1_STAMP,
    NV_GPU_PERF_CF_POLICY_GET_CONTROL,
    1,
    0x1548,
    0x0001_1548
}

nvapi! {
    pub type GPU_PerfPerfCfPolicyGetControlFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_PERF_CF_POLICY_GET_CONTROL) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_PerfPerfCfPolicyGetControl` (ID `0x69de2c54`; family `PerfPerfCf`).
    ///
    /// 621.40 audit: handler VA `0x1802A04C0`; caller-struct stamp gate at +0
    /// (`0x1802A0759` compares `[rax]` against `0x11548`, mismatch `-9`;
    /// adapter check `0x1802A0611`) accepts stamp `0x11548` (v1, 0x1548 B =
    /// 5448 B). Layout beyond the stamped size is opaque.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_PerfPerfCfPolicyGetControl;
}

// ---------------------------------------------------------------------------
// NvAPI_GPU_PerfPerfCfPolicyGetInfo (0x1CAC3865)
// ---------------------------------------------------------------------------

opaque_default_tier! {
    /// Opaque policy info params (stamp `0x1164C`, 5708 B).
    NV_GPU_PERF_CF_POLICY_GET_INFO_V1,
    NV_GPU_PERF_CF_POLICY_GET_INFO_V1_STAMP,
    NV_GPU_PERF_CF_POLICY_GET_INFO,
    1,
    0x164C,
    0x0001_164C
}

nvapi! {
    pub type GPU_PerfPerfCfPolicyGetInfoFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_PERF_CF_POLICY_GET_INFO) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_PerfPerfCfPolicyGetInfo` (ID `0x1cac3865`; family `PerfPerfCf`).
    ///
    /// 621.40 audit: handler VA `0x1802A0BF0`; caller-struct stamp gate at +0
    /// (`0x1802A0E78` compares `[rax]` against `0x1164C`, mismatch `-9`;
    /// adapter check `0x1802A0D3D`) accepts stamp `0x1164C` (v1, 0x164C B =
    /// 5708 B). Layout beyond the stamped size is opaque.
    ///
    /// Live/RE protocol: 09-gap-fill-1 §4.1: accepted `0x1164c` (v1/5708 B);
    /// live GB10 status 0, RM `0x2080a0cc` (560 B).
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_PerfPerfCfPolicyGetInfo;
}

// ---------------------------------------------------------------------------
// NvAPI_GPU_PerfPerfCfPolicyGetStatus (0xD3996F8F)
// ---------------------------------------------------------------------------

opaque_default_tier! {
    /// Opaque policy status params (stamp `0x11550`, 5456 B).
    NV_GPU_PERF_CF_POLICY_GET_STATUS_V1,
    NV_GPU_PERF_CF_POLICY_GET_STATUS_V1_STAMP,
    NV_GPU_PERF_CF_POLICY_GET_STATUS,
    1,
    0x1550,
    0x0001_1550
}

nvapi! {
    pub type GPU_PerfPerfCfPolicyGetStatusFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_PERF_CF_POLICY_GET_STATUS) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_PerfPerfCfPolicyGetStatus` (ID `0xd3996f8f`; family `PerfPerfCf`).
    ///
    /// 621.40 audit: handler VA `0x1802A1400`; caller-struct stamp gate at +0
    /// (`0x1802A1687` compares `[rax]` against `0x11550`, mismatch `-9`;
    /// adapter check `0x1802A154E`) accepts stamp `0x11550` (v1, 0x1550 B =
    /// 5456 B). Layout beyond the stamped size is opaque.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_PerfPerfCfPolicyGetStatus;
}

// ---------------------------------------------------------------------------
// NvAPI_GPU_PerfPerfCfPolicySetControl (0x4D1C7D6E)
// ---------------------------------------------------------------------------

opaque_default_tier! {
    /// Opaque policy set-control params (stamp `0x11548`, 5448 B).
    NV_GPU_PERF_CF_POLICY_SET_CONTROL_V1,
    NV_GPU_PERF_CF_POLICY_SET_CONTROL_V1_STAMP,
    NV_GPU_PERF_CF_POLICY_SET_CONTROL,
    1,
    0x1548,
    0x0001_1548
}

nvapi! {
    pub type GPU_PerfPerfCfPolicySetControlFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_PERF_CF_POLICY_SET_CONTROL) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_PerfPerfCfPolicySetControl` (ID `0x4d1c7d6e`; family `PerfPerfCf`).
    ///
    /// 621.40 audit: handler VA `0x1802A1C70`; caller-struct stamp gate at +0
    /// (`0x1802A1F37` compares `[r12]` against `0x11548`, mismatch `-9`;
    /// adapter check `0x1802A1DEE`) accepts stamp `0x11548` (v1, 0x1548 B =
    /// 5448 B). Layout beyond the stamped size is opaque. Mutating surface.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_PerfPerfCfPolicySetControl;
}

// ---------------------------------------------------------------------------
// NvAPI_GPU_PerfPerfCfPwrModelGetInfo (0x484F6825)
// ---------------------------------------------------------------------------

opaque_default_tier! {
    /// Opaque PWR model info params (stamp `0xA04C8`, 1224 B).
    NV_GPU_PERF_CF_PWR_MODEL_GET_INFO_V1,
    NV_GPU_PERF_CF_PWR_MODEL_GET_INFO_V1_STAMP,
    NV_GPU_PERF_CF_PWR_MODEL_GET_INFO,
    10,
    0x04C8,
    0x000A_04C8
}

nvapi! {
    pub type GPU_PerfPerfCfPwrModelGetInfoFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_PERF_CF_PWR_MODEL_GET_INFO) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_PerfPerfCfPwrModelGetInfo` (ID `0x484f6825`; family `PerfPerfCf`).
    ///
    /// 621.40 audit: handler VA `0x1802A23D0`; caller-struct stamp gate at +0
    /// (`0x1802A2646` compares `[r15]` against `0xA04C8`, mismatch `-9`;
    /// adapter check `0x1802A24FF`) accepts stamp `0xA04C8` (v10, 0x04C8 B =
    /// 1224 B). Layout beyond the stamped size is opaque.
    ///
    /// Live/RE protocol: 09-gap-fill-1 §4.1: accepted `0xa04c8` (v10/1224 B),
    /// `0x804c8` rejected live; live GB10 `0xa04c8` status 0 empty,
    /// RM `0x2080a0d0`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_PerfPerfCfPwrModelGetInfo;
}

// ---------------------------------------------------------------------------
// NvAPI_GPU_PerfPerfCfPwrModelScale (0xAA4E0EAB)
// ---------------------------------------------------------------------------

opaque_default_tier! {
    /// Opaque PWR model scale params (stamp `0xB2FE0`, 12256 B).
    NV_GPU_PERF_CF_PWR_MODEL_SCALE_V1,
    NV_GPU_PERF_CF_PWR_MODEL_SCALE_V1_STAMP,
    NV_GPU_PERF_CF_PWR_MODEL_SCALE,
    11,
    0x2FE0,
    0x000B_2FE0
}

nvapi! {
    pub type GPU_PerfPerfCfPwrModelScaleFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_PERF_CF_PWR_MODEL_SCALE) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_PerfPerfCfPwrModelScale` (ID `0xaa4e0eab`; family `PerfPerfCf`).
    ///
    /// 621.40 audit: handler VA `0x1802A2D10`; caller-struct stamp gate at +0
    /// (`0x1802A2F7E` compares `[r14]` against `0xB2FE0`, mismatch `-9`;
    /// adapter check `0x1802A2E47`) accepts stamp `0xB2FE0` (v11, 0x2FE0 B =
    /// 12256 B). Layout beyond the stamped size is opaque. Mutating surface.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_PerfPerfCfPwrModelScale;
}

// ---------------------------------------------------------------------------
// NvAPI_GPU_PerfPerfCfPwrModelsGetStatus (0x10E769C9)
// ---------------------------------------------------------------------------

opaque_default_tier! {
    /// Opaque PWR models status params (stamp `0x14548`, 17736 B).
    NV_GPU_PERF_CF_PWR_MODELS_GET_STATUS_V1,
    NV_GPU_PERF_CF_PWR_MODELS_GET_STATUS_V1_STAMP,
    NV_GPU_PERF_CF_PWR_MODELS_GET_STATUS,
    1,
    0x4548,
    0x0001_4548
}

nvapi! {
    pub type GPU_PerfPerfCfPwrModelsGetStatusFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_PERF_CF_PWR_MODELS_GET_STATUS) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_PerfPerfCfPwrModelsGetStatus` (ID `0x10e769c9`; family `PerfPerfCf`).
    ///
    /// 621.40 audit: handler VA `0x1802A34A0`; caller-struct stamp gate at +0
    /// (`0x1802A3721` compares `[r13]` against `0x14548`, mismatch `-9`;
    /// adapter check `0x1802A35DB`) accepts stamp `0x14548` (v1, 0x4548 B =
    /// 17736 B). Layout beyond the stamped size is opaque.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_PerfPerfCfPwrModelsGetStatus;
}

// ---------------------------------------------------------------------------
// NvAPI_GPU_PerfPerfCfSensorGetControl (0x1F9216FB)
// ---------------------------------------------------------------------------

opaque_tier! {
    /// Opaque V1 sensor control params (stamp `0x114C8`, 5320 B).
    NV_GPU_PERF_CF_SENSOR_GET_CONTROL_V1,
    NV_GPU_PERF_CF_SENSOR_GET_CONTROL_V1_STAMP,
    1,
    0x14C8,
    0x0001_14C8
}

opaque_default_tier! {
    /// Opaque V2 sensor control params (stamp `0x3198C`, 6540 B).
    NV_GPU_PERF_CF_SENSOR_GET_CONTROL_V2,
    NV_GPU_PERF_CF_SENSOR_GET_CONTROL_V2_STAMP,
    NV_GPU_PERF_CF_SENSOR_GET_CONTROL,
    3,
    0x198C,
    0x0003_198C
}

nvapi! {
    pub type GPU_PerfPerfCfSensorGetControlFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_PERF_CF_SENSOR_GET_CONTROL) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_PerfPerfCfSensorGetControl` (ID `0x1f9216fb`; family `PerfPerfCf`).
    ///
    /// 621.40 audit: handler VA `0x1802A3D40`; caller-struct version gate at +0
    /// (`0x1802A3F38`/`0x1802A3F3F`, repeated at `0x1802A430E`/`0x1802A435A`)
    /// and adapter helper `0x18026B1F0` (`0x18026B231`/`0x18026B2E5`) accept
    /// stamps `0x114C8` (V1, 0x14C8 B) and `0x3198C` (V2, 0x198C B), mismatch
    /// `-9`. Layout beyond the stamped size is opaque.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_PerfPerfCfSensorGetControl;
}

// ---------------------------------------------------------------------------
// NvAPI_GPU_PerfPerfCfSensorGetInfo (0xA84DE4CB)
// ---------------------------------------------------------------------------

opaque_tier! {
    /// Opaque V1 sensor info params (stamp `0x114C8`, 5320 B).
    NV_GPU_PERF_CF_SENSOR_GET_INFO_V1,
    NV_GPU_PERF_CF_SENSOR_GET_INFO_V1_STAMP,
    1,
    0x14C8,
    0x0001_14C8
}

opaque_default_tier! {
    /// Opaque V2 sensor info params (stamp `0x3198C`, 6540 B).
    NV_GPU_PERF_CF_SENSOR_GET_INFO_V2,
    NV_GPU_PERF_CF_SENSOR_GET_INFO_V2_STAMP,
    NV_GPU_PERF_CF_SENSOR_GET_INFO,
    3,
    0x198C,
    0x0003_198C
}

nvapi! {
    pub type GPU_PerfPerfCfSensorGetInfoFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_PERF_CF_SENSOR_GET_INFO) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_PerfPerfCfSensorGetInfo` (ID `0xa84de4cb`; family `PerfPerfCf`).
    ///
    /// 621.40 audit: handler VA `0x1802A43D0`; caller-struct version gate at +0
    /// (`0x1802A4645`/`0x1802A464C`, adapter check `0x1802A4501` for
    /// `0x3198C`; `0x1802A4A2D` compares `[rsi]` against `0x114C8` to select
    /// the V1 layout copy path) accepts stamps `0x114C8` (V1, 0x14C8 B) and
    /// `0x3198C` (V2, 0x198C B), mismatch `-9`. Layout beyond the stamped size
    /// is opaque.
    ///
    /// Live/RE protocol: 09-gap-fill-1 §4.1: accepted `0x114c8`, `0x3198c`
    /// (old doc line citing `0x1198c` was a typo/stale); live GB10 `0x3198c`
    /// status 0, RM `0x2080a0c0` (2188 B).
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_PerfPerfCfSensorGetInfo;
}

// ---------------------------------------------------------------------------
// NvAPI_GPU_PerfPerfCfSensorGetStatus (0x39050045)
// ---------------------------------------------------------------------------

opaque_tier! {
    /// Opaque V1 sensor status params (stamp `0x11648`, 5704 B).
    NV_GPU_PERF_CF_SENSOR_GET_STATUS_V1,
    NV_GPU_PERF_CF_SENSOR_GET_STATUS_V1_STAMP,
    1,
    0x1648,
    0x0001_1648
}

opaque_default_tier! {
    /// Opaque V2 sensor status params (stamp `0x32310`, 8976 B).
    NV_GPU_PERF_CF_SENSOR_GET_STATUS_V2,
    NV_GPU_PERF_CF_SENSOR_GET_STATUS_V2_STAMP,
    NV_GPU_PERF_CF_SENSOR_GET_STATUS,
    3,
    0x2310,
    0x0003_2310
}

nvapi! {
    pub type GPU_PerfPerfCfSensorGetStatusFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_PERF_CF_SENSOR_GET_STATUS) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_PerfPerfCfSensorGetStatus` (ID `0x39050045`; family `PerfPerfCf`).
    ///
    /// 621.40 audit: handler VA `0x1802A4B90`; caller-struct version gate at +0
    /// (`0x1802A4DA2`/`0x1802A4DA9`) accepts stamps `0x11648` (V1, 0x1648 B)
    /// and `0x32310` (V2, 0x2310 B), mismatch `-9`. Layout beyond the stamped
    /// size is opaque.
    ///
    /// Live/RE protocol: 09-gap-fill-1 §4.1: accepted `0x11648`, `0x32310`;
    /// live GB10 `0x32310` status 0 but RM `0x2080a0c1` returned 0x51 twice
    /// with `+4=0xff` sentinel (fake-OK warning).
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_PerfPerfCfSensorGetStatus;
}

// ---------------------------------------------------------------------------
// NvAPI_GPU_PerfPerfCfSensorSetControl (0x3B5047C1)
// ---------------------------------------------------------------------------

opaque_tier! {
    /// Opaque V1 sensor set-control params (stamp `0x114C8`, 5320 B).
    NV_GPU_PERF_CF_SENSOR_SET_CONTROL_V1,
    NV_GPU_PERF_CF_SENSOR_SET_CONTROL_V1_STAMP,
    1,
    0x14C8,
    0x0001_14C8
}

opaque_default_tier! {
    /// Opaque V2 sensor set-control params (stamp `0x3198C`, 6540 B).
    NV_GPU_PERF_CF_SENSOR_SET_CONTROL_V2,
    NV_GPU_PERF_CF_SENSOR_SET_CONTROL_V2_STAMP,
    NV_GPU_PERF_CF_SENSOR_SET_CONTROL,
    3,
    0x198C,
    0x0003_198C
}

nvapi! {
    pub type GPU_PerfPerfCfSensorSetControlFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_PERF_CF_SENSOR_SET_CONTROL) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_PerfPerfCfSensorSetControl` (ID `0x3b5047c1`; family `PerfPerfCf`).
    ///
    /// 621.40 audit: handler VA `0x1802A5350`; caller-struct version gate at +0
    /// (`0x1802A5591`/`0x1802A5598`) accepts stamps `0x114C8` (V1, 0x14C8 B)
    /// and `0x3198C` (V2, 0x198C B), mismatch `-9`. Layout beyond the stamped
    /// size is opaque. Mutating surface.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_PerfPerfCfSensorSetControl;
}

// ---------------------------------------------------------------------------
// NvAPI_GPU_PerfPerfCfTopologyGetControl (0x510E9195)
// ---------------------------------------------------------------------------

opaque_default_tier! {
    /// Opaque topology control params (stamp `0x114C8`, 5320 B).
    NV_GPU_PERF_CF_TOPOLOGY_GET_CONTROL_V1,
    NV_GPU_PERF_CF_TOPOLOGY_GET_CONTROL_V1_STAMP,
    NV_GPU_PERF_CF_TOPOLOGY_GET_CONTROL,
    1,
    0x14C8,
    0x0001_14C8
}

nvapi! {
    pub type GPU_PerfPerfCfTopologyGetControlFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_PERF_CF_TOPOLOGY_GET_CONTROL) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_PerfPerfCfTopologyGetControl` (ID `0x510e9195`; family `PerfPerfCf`).
    ///
    /// 621.40 audit: handler VA `0x1802A6160`; caller-struct stamp gate at +0
    /// (`0x1802A6287` compares `[r12]` against `0x114C8`) accepts stamp
    /// `0x114C8` (v1, 0x14C8 B = 5320 B), mismatch rejected. Layout beyond
    /// the stamped size is opaque.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_PerfPerfCfTopologyGetControl;
}

// ---------------------------------------------------------------------------
// NvAPI_GPU_PerfPerfCfTopologyGetInfo (0xAFF54A75)
// ---------------------------------------------------------------------------

opaque_default_tier! {
    /// Opaque topology info params (stamp `0x116CC`, 5836 B).
    NV_GPU_PERF_CF_TOPOLOGY_GET_INFO_V1,
    NV_GPU_PERF_CF_TOPOLOGY_GET_INFO_V1_STAMP,
    NV_GPU_PERF_CF_TOPOLOGY_GET_INFO,
    1,
    0x16CC,
    0x0001_16CC
}

nvapi! {
    pub type GPU_PerfPerfCfTopologyGetInfoFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_PERF_CF_TOPOLOGY_GET_INFO) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_PerfPerfCfTopologyGetInfo` (ID `0xaff54a75`; family `PerfPerfCf`).
    ///
    /// 621.40 audit: handler VA `0x1802A6840`; caller-struct stamp gate at +0
    /// (`0x1802A6977` compares `[r15]` against `0x116CC`) accepts stamp
    /// `0x116CC` (v1, 0x16CC B = 5836 B), mismatch rejected. Layout beyond
    /// the stamped size is opaque.
    ///
    /// Live/RE protocol: 09-gap-fill-1 §4.1: accepted `0x116cc` (v1/5836 B);
    /// live GB10 status 0, RM `0x2080a0c4` (332 B).
    ///
    /// Reference comments:
    /// `NvAPI_GPU_PerfPerfCfTopologyGetInfo` — GPUHandle::queryArchitecture - arch info query
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_PerfPerfCfTopologyGetInfo;
}

// ---------------------------------------------------------------------------
// NvAPI_GPU_PerfPerfCfTopologyGetStatus (0x3B421EF9)
// ---------------------------------------------------------------------------

opaque_default_tier! {
    /// Opaque topology status params (stamp `0x11748`, 5960 B).
    NV_GPU_PERF_CF_TOPOLOGY_GET_STATUS_V1,
    NV_GPU_PERF_CF_TOPOLOGY_GET_STATUS_V1_STAMP,
    NV_GPU_PERF_CF_TOPOLOGY_GET_STATUS,
    1,
    0x1748,
    0x0001_1748
}

nvapi! {
    pub type GPU_PerfPerfCfTopologyGetStatusFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_PERF_CF_TOPOLOGY_GET_STATUS) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_PerfPerfCfTopologyGetStatus` (ID `0x3b421ef9`; family `PerfPerfCf`).
    ///
    /// 621.40 audit: handler VA `0x1802A71E0`; caller-struct stamp gate at +0
    /// (`0x1802A7318` compares `[rsi]` against `0x11748`) accepts stamp
    /// `0x11748` (v1, 0x1748 B = 5960 B), mismatch rejected. Layout beyond
    /// the stamped size is opaque.
    ///
    /// Live/RE protocol: 09-gap-fill-1 §4.1: accepted `0x11748`; live GB10
    /// status 0 empty, RM `0x2080a0c5`.
    ///
    /// Reference comments:
    /// `NvAPI_GPU_PerfPerfCfTopologyGetStatus` — GPUHandle::pollPcieBandwidth - NVPCF status data (PCIE Rx/Tx bandwidth)
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_PerfPerfCfTopologyGetStatus;
}

// ---------------------------------------------------------------------------
// NvAPI_GPU_PerfPerfCfTopologySetControl (0x75CCC0AF)
// ---------------------------------------------------------------------------

opaque_default_tier! {
    /// Opaque topology set-control params (stamp `0x114C8`, 5320 B).
    NV_GPU_PERF_CF_TOPOLOGY_SET_CONTROL_V1,
    NV_GPU_PERF_CF_TOPOLOGY_SET_CONTROL_V1_STAMP,
    NV_GPU_PERF_CF_TOPOLOGY_SET_CONTROL,
    1,
    0x14C8,
    0x0001_14C8
}

nvapi! {
    pub type GPU_PerfPerfCfTopologySetControlFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_PERF_CF_TOPOLOGY_SET_CONTROL) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_PerfPerfCfTopologySetControl` (ID `0x75ccc0af`; family `PerfPerfCf`).
    ///
    /// 621.40 audit: handler VA `0x1802A7A10`; caller-struct stamp gate at +0
    /// (`0x1802A7B8A` compares `[r12]` against `0x114C8`) accepts stamp
    /// `0x114C8` (v1, 0x14C8 B = 5320 B), mismatch rejected. Layout beyond
    /// the stamped size is opaque. Mutating surface.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_PerfPerfCfTopologySetControl;
}

// ---------------------------------------------------------------------------
// NvAPI_GPU_PerfPerfLimitsGetControl (0xA59BE705)
// ---------------------------------------------------------------------------

opaque_default_tier! {
    /// Opaque V1 perf-limits control params (stamp `0x14EF8`, 20216 B).
    /// Linux 580 handler `0x72d40` accepts ONLY this exact stamp and rejects
    /// V2 `0xE60B0` with `-9`; 621.40 accepts both. The unversioned alias and
    /// `Default` are pinned here for compatibility with both drivers.
    NV_GPU_PERF_LIMITS_GET_CONTROL_V1,
    NV_GPU_PERF_LIMITS_GET_CONTROL_V1_STAMP,
    NV_GPU_PERF_LIMITS_GET_CONTROL,
    1,
    0x4EF8,
    0x0001_4EF8
}

opaque_tier! {
    /// Opaque V2 perf-limits control params (stamp `0xE60B0`, 24752 B).
    /// Accepted by 621.40; Linux 580 handler `0x72d40` rejects it with `-9`.
    NV_GPU_PERF_LIMITS_GET_CONTROL_V2,
    NV_GPU_PERF_LIMITS_GET_CONTROL_V2_STAMP,
    14,
    0x60B0,
    0x000E_60B0
}

nvapi! {
    pub type GPU_PerfPerfLimitsGetControlFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_PERF_LIMITS_GET_CONTROL) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_PerfPerfLimitsGetControl` (ID `0xa59be705`; family `PerfPerfLimits`).
    ///
    /// 621.40 audit: handler VA `0x1802A8150`; caller-struct version gate at +0
    /// (`0x1802A82D4`/`0x1802A82DB`) accepts stamps `0x14EF8` (V1, 0x4EF8 B =
    /// 20216 B) and `0xE60B0` (V2, 0x60B0 B = 24752 B), mismatch `-9`.
    /// Linux 580 audit: handler VA `0x72d40` accepts ONLY exact V1 `0x14EF8`
    /// and rejects V2 `0xE60B0` with `-9`. The unversioned alias/`Default`
    /// therefore stamp V1 so the same call works on both documented drivers;
    /// explicit V1/V2 structs and constants remain available.
    /// Layout beyond the stamped size is opaque.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_PerfPerfLimitsGetControl;
}

// ---------------------------------------------------------------------------
// NvAPI_GPU_PerfPerfLimitsGetInfo (0x4D2C0A9C)
// ---------------------------------------------------------------------------

opaque_default_tier! {
    /// Opaque V1 perf-limits info params (stamp `0x18FA4`, 36772 B).
    /// Linux 580 handler `0x724c0` accepts ONLY this exact stamp and rejects
    /// V2 `0x32308` with `-9`; 621.40 accepts both. The unversioned alias and
    /// `Default` are pinned here for compatibility with both drivers.
    NV_GPU_PERF_LIMITS_GET_INFO_V1,
    NV_GPU_PERF_LIMITS_GET_INFO_V1_STAMP,
    NV_GPU_PERF_LIMITS_GET_INFO,
    1,
    0x8FA4,
    0x0001_8FA4
}

opaque_tier! {
    /// Opaque V2 perf-limits info params (stamp `0x32308`, 8968 B).
    /// Accepted by 621.40; Linux 580 handler `0x724c0` rejects it with `-9`.
    NV_GPU_PERF_LIMITS_GET_INFO_V2,
    NV_GPU_PERF_LIMITS_GET_INFO_V2_STAMP,
    3,
    0x2308,
    0x0003_2308
}

nvapi! {
    pub type GPU_PerfPerfLimitsGetInfoFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_PERF_LIMITS_GET_INFO) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_PerfPerfLimitsGetInfo` (ID `0x4d2c0a9c`; family `PerfPerfLimits`).
    ///
    /// 621.40 audit: handler VA `0x1802A8A70`; caller-struct version gate at +0
    /// (`0x1802A8C64`/`0x1802A8C6B`, along with `0x1802A8B1A` for `0x32308`)
    /// accepts caller stamps `0x18FA4` (V1, 0x8FA4 B = 36772 B) and `0x32308`
    /// (V2, 0x2308 B = 8968 B), mismatch `-9`.
    /// Linux 580 audit: handler VA `0x724c0` accepts ONLY exact V1 `0x18FA4`
    /// and rejects V2 `0x32308` with `-9`. The unversioned alias/`Default`
    /// therefore stamp V1 so the same call works on both documented drivers;
    /// explicit V1/V2 structs and constants remain available.
    ///
    /// Internal allocation detail: `0x12308` (`0x1802A8B35` size stride) is an
    /// internal allocation stride, NOT a caller accepted stamp; `0x32308`
    /// (`0x1802A8B71`) is the internal copy header. The earlier doc line
    /// citing accepted `0x12308` was stale. Layout beyond the stamped size is
    /// opaque.
    ///
    /// Live/RE protocol: live GB10 `0x32308` status 0 rich data,
    /// RM `0x2080a022`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_PerfPerfLimitsGetInfo;
}

// ---------------------------------------------------------------------------
// NvAPI_GPU_PerfPerfLimitsGetStatus (0x0B62B9E2)
// ---------------------------------------------------------------------------

opaque_default_tier! {
    /// Opaque V1 perf-limits status params (stamp `0x33D34`, 15668 B).
    /// Linux 580 handler `0x72780` accepts ONLY this exact stamp and rejects
    /// V2 `0x227D90` with `-9`; 621.40 accepts both. The unversioned alias and
    /// `Default` are pinned here for compatibility with both drivers.
    NV_GPU_PERF_LIMITS_GET_STATUS_V1,
    NV_GPU_PERF_LIMITS_GET_STATUS_V1_STAMP,
    NV_GPU_PERF_LIMITS_GET_STATUS,
    3,
    0x3D34,
    0x0003_3D34
}

opaque_tier! {
    /// Opaque V2 perf-limits status params (stamp `0x227D90`, 32144 B).
    /// Accepted by 621.40; Linux 580 handler `0x72780` rejects it with `-9`.
    NV_GPU_PERF_LIMITS_GET_STATUS_V2,
    NV_GPU_PERF_LIMITS_GET_STATUS_V2_STAMP,
    34,
    0x7D90,
    0x0022_7D90
}

nvapi! {
    pub type GPU_PerfPerfLimitsGetStatusFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_PERF_LIMITS_GET_STATUS) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_PerfPerfLimitsGetStatus` (ID `0xb62b9e2`; family `PerfPerfLimits`).
    ///
    /// 621.40 audit: handler VA `0x1802A9870`; caller-struct version gate at +0
    /// (`0x1802A9972`, `0x1802A9913`, `0x1802A9ACF`/`0x1802A9AD6`) accepts
    /// caller stamps `0x33D34` (V1, 0x3D34 B = 15668 B) and `0x227D90` (V2,
    /// 0x7D90 B = 32144 B), mismatch `-9`.
    /// Linux 580 audit: handler VA `0x72780` accepts ONLY exact V1 `0x33D34`
    /// and rejects V2 `0x227D90` with `-9`. The unversioned alias/`Default`
    /// therefore stamp V1 so the same call works on both documented drivers;
    /// explicit V1/V2 structs and constants remain available.
    ///
    /// Internal buffer conversion detail: `0x207D90` (`0x1802A992D`) is an
    /// internal allocation stride (NOT an accepted stamp); `0x227D90`
    /// (`0x1802A996C`) is both an accepted caller stamp and the internal copy
    /// header. Layout beyond the stamped size is opaque.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_PerfPerfLimitsGetStatus;
}

// ---------------------------------------------------------------------------
// NvAPI_GPU_PerfPerfLimitsSetControl (0x8159B63F)
// ---------------------------------------------------------------------------

opaque_default_tier! {
    /// Opaque V1 perf-limits set-control params (stamp `0x14EF8`, 20216 B).
    /// Matches the sibling `PerfPerfLimitsGetControl/GetInfo/GetStatus` V1
    /// defaults and the 580-accepted V1 stamp family (`0x14EF8`); 621.40
    /// accepts V1 and V2, while the 580 handler rejects the V2 stamp with
    /// `-9`. The unversioned alias and `Default` are pinned here for
    /// compatibility with both drivers.
    NV_GPU_PERF_LIMITS_SET_CONTROL_V1,
    NV_GPU_PERF_LIMITS_SET_CONTROL_V1_STAMP,
    NV_GPU_PERF_LIMITS_SET_CONTROL,
    1,
    0x4EF8,
    0x0001_4EF8
}

opaque_tier! {
    /// Opaque V2 perf-limits set-control params (stamp `0xE60B0`, 24752 B).
    /// Accepted by 621.40; 580 rejects it with `-9`. Available as an explicit
    /// tier struct/constant only.
    NV_GPU_PERF_LIMITS_SET_CONTROL_V2,
    NV_GPU_PERF_LIMITS_SET_CONTROL_V2_STAMP,
    14,
    0x60B0,
    0x000E_60B0
}

nvapi! {
    pub type GPU_PerfPerfLimitsSetControlFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_PERF_LIMITS_SET_CONTROL) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_PerfPerfLimitsSetControl` (ID `0x8159b63f`; family `PerfPerfLimits`).
    ///
    /// 621.40 audit: handler VA `0x1802AA330`; caller-struct version gate at +0
    /// (`0x1802AA50C`/`0x1802AA513`) accepts stamps `0x14EF8` (V1, 0x4EF8 B)
    /// and `0xE60B0` (V2, 0x60B0 B), mismatch `-9`.
    /// Linux 580 audit: the sibling PerfPerfLimits Get* handlers accept ONLY
    /// their V1 stamps and reject V2 with `-9`; SetControl's V1 stamp shares
    /// the V1 `0x14EF8` layout with GetControl, so the unversioned alias /
    /// `Default` are pinned to V1 just like the Get* wrappers. Explicit V1/V2
    /// structs and constants remain available for 621.40 callers.
    /// Layout beyond the stamped size is opaque. Mutating surface.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_PerfPerfLimitsSetControl;
}

// ---------------------------------------------------------------------------
// NvAPI_GPU_PerfPmumonPerfCfPmSensorsGetSamples (0xF76DB8FB)
// ---------------------------------------------------------------------------

/// `PerfPmumonPerfCfPmSensorsGetSamples` V1 stamp (version 407, 0x1A08 B).
pub const NV_GPU_PERF_PMUMON_CF_PM_SENSORS_GET_SAMPLES_V1_STAMP: u32 = 0x0197_1A08;
/// `PerfPmumonPerfCfPmSensorsGetSamples` V2 stamp (version 807, 0x1A08 B).
pub const NV_GPU_PERF_PMUMON_CF_PM_SENSORS_GET_SAMPLES_V2_STAMP: u32 = 0x0327_1A08;

nvstruct! {
    /// Opaque PM sensor samples params shared by accepted stamps `0x1971A08`
    /// (version 407) and `0x3271A08` (version 807). Both stamps encode the
    /// same 0x1A08 B (6664 B) total size; layout beyond the version dword is
    /// opaque. Default/tier alias stamps version 807 (`0x3271A08`).
    pub struct NV_GPU_PERF_PMUMON_CF_PM_SENSORS_GET_SAMPLES_V1 {
        /// NVAPI structure version/stamp at +0.
        pub version: NvVersion,
        /// Opaque payload (+4..0x1A08); layout not decoded.
        pub rest: Array<[u8; 0x1A08 - 4]>,
    }
}

const _: () = {
    assert!(NV_GPU_PERF_PMUMON_CF_PM_SENSORS_GET_SAMPLES_V1_STAMP == ((407u32 << 16) | 0x1A08));
    assert!(NV_GPU_PERF_PMUMON_CF_PM_SENSORS_GET_SAMPLES_V2_STAMP == ((807u32 << 16) | 0x1A08));
};

nvversion! { NV_GPU_PERF_PMUMON_CF_PM_SENSORS_GET_SAMPLES_V1(407) = 0x1A08 }
nvversion! { @=NV_GPU_PERF_PMUMON_CF_PM_SENSORS_GET_SAMPLES NV_GPU_PERF_PMUMON_CF_PM_SENSORS_GET_SAMPLES_V1(807) = 0x1A08 }

impl NV_GPU_PERF_PMUMON_CF_PM_SENSORS_GET_SAMPLES_V1 {
    /// Returns a zeroed instance stamped with the preferred V2 stamp.
    pub fn new() -> Self {
        Self::default()
    }
}

nvapi! {
    pub type GPU_PerfPmumonPerfCfPmSensorsGetSamplesFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_PERF_PMUMON_CF_PM_SENSORS_GET_SAMPLES) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_PerfPmumonPerfCfPmSensorsGetSamples` (ID `0xf76db8fb`; family `GPU`).
    ///
    /// 621.40 audit: handler VA `0x1802AE800`; caller-struct version gate at +0
    /// (`0x1802AE986`/`0x1802AE98D`) accepts stamps `0x1971A08` (version 0x197,
    /// 0x1A08 B = 6664 B) and `0x3271A08` (version 0x327, same 0x1A08 B
    /// layout), mismatch `-9`. Layout beyond the version dword is opaque.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_PerfPmumonPerfCfPmSensorsGetSamples;
}

// ---------------------------------------------------------------------------
// NvAPI_GPU_PerfPmumonPerfCfTopologiesGetSamples (0xEE7E1290)
// ---------------------------------------------------------------------------

opaque_default_tier! {
    /// Opaque topology samples params (stamp `0x12168`, 8552 B).
    NV_GPU_PERF_PMUMON_CF_TOPOLOGIES_GET_SAMPLES_V1,
    NV_GPU_PERF_PMUMON_CF_TOPOLOGIES_GET_SAMPLES_V1_STAMP,
    NV_GPU_PERF_PMUMON_CF_TOPOLOGIES_GET_SAMPLES,
    1,
    0x2168,
    0x0001_2168
}

nvapi! {
    pub type GPU_PerfPmumonPerfCfTopologiesGetSamplesFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_PERF_PMUMON_CF_TOPOLOGIES_GET_SAMPLES) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_PerfPmumonPerfCfTopologiesGetSamples` (ID `0xee7e1290`; family `GPU`).
    ///
    /// 621.40 audit: handler VA `0x1802AF8B0`; caller-struct stamp gate at +0
    /// (`0x1802AF9E2` compares `[r14]` against `0x12168`) accepts stamp
    /// `0x12168` (v1, 0x2168 B = 8552 B), mismatch rejected. Layout beyond
    /// the stamped size is opaque.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_PerfPmumonPerfCfTopologiesGetSamples;
}

// ---------------------------------------------------------------------------
// NvAPI_GPU_PerfPmumonPerfPoliciesGetSamples (0xF5D85E57)
// ---------------------------------------------------------------------------

opaque_default_tier! {
    /// Opaque perf-policies samples params (stamp `0x12658`, 9816 B).
    NV_GPU_PERF_PMUMON_PERF_POLICIES_GET_SAMPLES_V1,
    NV_GPU_PERF_PMUMON_PERF_POLICIES_GET_SAMPLES_V1_STAMP,
    NV_GPU_PERF_PMUMON_PERF_POLICIES_GET_SAMPLES,
    1,
    0x2658,
    0x0001_2658
}

nvapi! {
    pub type GPU_PerfPmumonPerfPoliciesGetSamplesFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_PERF_PMUMON_PERF_POLICIES_GET_SAMPLES) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_PerfPmumonPerfPoliciesGetSamples` (ID `0xf5d85e57`; family `GPU`).
    ///
    /// 621.40 audit: handler VA `0x1802AFD30`; caller-struct stamp gate at +0
    /// (`0x1802AFE62` compares `[rsi]` against `0x12658`) accepts stamp
    /// `0x12658` (v1, 0x2658 B = 9816 B), mismatch rejected. Layout beyond
    /// the stamped size is opaque.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_PerfPmumonPerfPoliciesGetSamples;
}

// ---------------------------------------------------------------------------
// NvAPI_GPU_PerfPstatesGetControl (0x2BC18DBD)
// ---------------------------------------------------------------------------

opaque_tier! {
    /// Opaque V1 pstates control params (stamp `0x118C8`, 6344 B).
    NV_GPU_PERF_PSTATES_GET_CONTROL_V1,
    NV_GPU_PERF_PSTATES_GET_CONTROL_V1_STAMP,
    1,
    0x18C8,
    0x0001_18C8
}

opaque_tier! {
    /// Opaque V2 pstates control params (stamp `0x162A8`, 25256 B).
    NV_GPU_PERF_PSTATES_GET_CONTROL_V2,
    NV_GPU_PERF_PSTATES_GET_CONTROL_V2_STAMP,
    1,
    0x62A8,
    0x0001_62A8
}

opaque_tier! {
    /// Opaque V3 pstates control params (stamp `0x1E6C8`, 59080 B).
    NV_GPU_PERF_PSTATES_GET_CONTROL_V3,
    NV_GPU_PERF_PSTATES_GET_CONTROL_V3_STAMP,
    1,
    0xE6C8,
    0x0001_E6C8
}

opaque_tier! {
    /// Opaque V4 pstates control params (stamp `0x362A8`, 25256 B).
    NV_GPU_PERF_PSTATES_GET_CONTROL_V4,
    NV_GPU_PERF_PSTATES_GET_CONTROL_V4_STAMP,
    3,
    0x62A8,
    0x0003_62A8
}

opaque_tier! {
    /// Opaque V5 pstates control params (stamp `0x378A8`, 30888 B).
    NV_GPU_PERF_PSTATES_GET_CONTROL_V5,
    NV_GPU_PERF_PSTATES_GET_CONTROL_V5_STAMP,
    3,
    0x78A8,
    0x0003_78A8
}

opaque_default_tier! {
    /// Opaque V6 pstates control params (stamp `0x6314C`, 12620 B).
    NV_GPU_PERF_PSTATES_GET_CONTROL_V6,
    NV_GPU_PERF_PSTATES_GET_CONTROL_V6_STAMP,
    NV_GPU_PERF_PSTATES_GET_CONTROL,
    6,
    0x314C,
    0x0006_314C
}

nvapi! {
    pub type GPU_PerfPstatesGetControlFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_PERF_PSTATES_GET_CONTROL) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_PerfPstatesGetControl` (ID `0x2bc18dbd`; family `PerfPstates`).
    ///
    /// 621.40 audit: handler VA `0x1802B0930`; caller-struct version gate at +0
    /// (`0x1802B0B4D`..`0x1802B0B75`) accepts stamps `0x118C8` (v1, 0x18C8 B),
    /// `0x162A8` (v1, 0x62A8 B), `0x1E6C8` (v1, 0xE6C8 B), `0x362A8` (v3,
    /// 0x62A8 B), `0x378A8` (v3, 0x78A8 B), and `0x6314C` (v6, 0x314C B),
    /// mismatch `-9`. Layout beyond the stamped size is opaque; each distinct
    /// size is modeled as its own tier struct (V6 newest/default).
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_PerfPstatesGetControl;
}

// ---------------------------------------------------------------------------
// NvAPI_GPU_PerfPstatesGetStatus (0x03CAEB65)
// ---------------------------------------------------------------------------

opaque_tier! {
    /// Opaque V1 pstates status params (stamp `0x118C8`, 6344 B).
    NV_GPU_PERF_PSTATES_GET_STATUS_V1,
    NV_GPU_PERF_PSTATES_GET_STATUS_V1_STAMP,
    1,
    0x18C8,
    0x0001_18C8
}

opaque_tier! {
    /// Opaque V2 pstates status params (stamp `0x318C8`, 6344 B).
    NV_GPU_PERF_PSTATES_GET_STATUS_V2,
    NV_GPU_PERF_PSTATES_GET_STATUS_V2_STAMP,
    3,
    0x18C8,
    0x0003_18C8
}

opaque_tier! {
    /// Opaque V3 pstates status params (stamp `0x378C8`, 30920 B).
    NV_GPU_PERF_PSTATES_GET_STATUS_V3,
    NV_GPU_PERF_PSTATES_GET_STATUS_V3_STAMP,
    3,
    0x78C8,
    0x0003_78C8
}

opaque_default_tier! {
    /// Opaque V4 pstates status params (stamp `0xC314C`, 12620 B).
    NV_GPU_PERF_PSTATES_GET_STATUS_V4,
    NV_GPU_PERF_PSTATES_GET_STATUS_V4_STAMP,
    NV_GPU_PERF_PSTATES_GET_STATUS,
    12,
    0x314C,
    0x000C_314C
}

nvapi! {
    pub type GPU_PerfPstatesGetStatusFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_PERF_PSTATES_GET_STATUS) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_PerfPstatesGetStatus` (ID `0x3caeb65`; family `PerfPstates`).
    ///
    /// 621.40 audit: handler VA `0x1802B1CC0`; caller-struct version gate at +0
    /// (`0x1802B1EDD`..`0x1802B1EF5`) accepts all four stamps `0x118C8` (v1,
    /// 0x18C8 B), `0x318C8` (v3, 0x18C8 B), `0x378C8` (v3, 0x78C8 B; missing
    /// from earlier docs), and `0xC314C` (v12, 0x314C B), mismatch `-9`.
    /// Layout beyond the stamped size is opaque.
    ///
    /// Live/RE protocol: 09-gap-fill-1 §4.1: accepted `0x118c8`, `0x318c8`,
    /// `0x378c8`, `0xc314c`; live GB10 only `0xc314c` returns data (`+4=4`),
    /// RM `0x2080a0a8`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_PerfPstatesGetStatus;
}

// ---------------------------------------------------------------------------
// NvAPI_GPU_PerfPstatesSetControl (0x0F03DC87)
// ---------------------------------------------------------------------------

opaque_tier! {
    /// Opaque V1 pstates set-control params (stamp `0x118C8`, 6344 B).
    NV_GPU_PERF_PSTATES_SET_CONTROL_V1,
    NV_GPU_PERF_PSTATES_SET_CONTROL_V1_STAMP,
    1,
    0x18C8,
    0x0001_18C8
}

opaque_tier! {
    /// Opaque V2 pstates set-control params (stamp `0x162A8`, 25256 B).
    NV_GPU_PERF_PSTATES_SET_CONTROL_V2,
    NV_GPU_PERF_PSTATES_SET_CONTROL_V2_STAMP,
    1,
    0x62A8,
    0x0001_62A8
}

opaque_tier! {
    /// Opaque V3 pstates set-control params (stamp `0x1E6C8`, 59080 B).
    NV_GPU_PERF_PSTATES_SET_CONTROL_V3,
    NV_GPU_PERF_PSTATES_SET_CONTROL_V3_STAMP,
    1,
    0xE6C8,
    0x0001_E6C8
}

opaque_tier! {
    /// Opaque V4 pstates set-control params (stamp `0x362A8`, 25256 B).
    NV_GPU_PERF_PSTATES_SET_CONTROL_V4,
    NV_GPU_PERF_PSTATES_SET_CONTROL_V4_STAMP,
    3,
    0x62A8,
    0x0003_62A8
}

opaque_tier! {
    /// Opaque V5 pstates set-control params (stamp `0x378A8`, 30888 B).
    NV_GPU_PERF_PSTATES_SET_CONTROL_V5,
    NV_GPU_PERF_PSTATES_SET_CONTROL_V5_STAMP,
    3,
    0x78A8,
    0x0003_78A8
}

opaque_default_tier! {
    /// Opaque V6 pstates set-control params (stamp `0x6314C`, 12620 B).
    NV_GPU_PERF_PSTATES_SET_CONTROL_V6,
    NV_GPU_PERF_PSTATES_SET_CONTROL_V6_STAMP,
    NV_GPU_PERF_PSTATES_SET_CONTROL,
    6,
    0x314C,
    0x0006_314C
}

nvapi! {
    pub type GPU_PerfPstatesSetControlFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_PERF_PSTATES_SET_CONTROL) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_PerfPstatesSetControl` (ID `0xf03dc87`; family `PerfPstates`).
    ///
    /// 621.40 audit: handler VA `0x1802B2540`; caller-struct version gate at +0
    /// (`0x1802B27AA`..`0x1802B27D2`) accepts stamps `0x118C8` (v1, 0x18C8 B),
    /// `0x162A8` (v1, 0x62A8 B), `0x1E6C8` (v1, 0xE6C8 B), `0x362A8` (v3,
    /// 0x62A8 B), `0x378A8` (v3, 0x78A8 B), and `0x6314C` (v6, 0x314C B),
    /// mismatch `-9`. Layout beyond the stamped size is opaque; each distinct
    /// size is modeled as its own tier struct (V6 newest/default). Mutating
    /// surface.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_PerfPstatesSetControl;
}

// ---------------------------------------------------------------------------
// NvAPI_GPU_PerfVideoGetStatus (0x3D1B9E83)
// ---------------------------------------------------------------------------

opaque_default_tier! {
    /// Opaque video status params (stamp `0x1004C`, 76 B).
    NV_GPU_PERF_VIDEO_GET_STATUS_V1,
    NV_GPU_PERF_VIDEO_GET_STATUS_V1_STAMP,
    NV_GPU_PERF_VIDEO_GET_STATUS,
    1,
    0x004C,
    0x0001_004C
}

nvapi! {
    pub type GPU_PerfVideoGetStatusFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_PERF_VIDEO_GET_STATUS) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_PerfVideoGetStatus` (ID `0x3d1b9e83`; family `GPU`).
    ///
    /// 621.40 audit: handler VA `0x1802B8510`; caller-struct stamp gate at +0
    /// (`0x1802B8641` compares `[r12]` against `0x1004C`) accepts stamp
    /// `0x1004C` (v1, 0x004C B = 76 B), mismatch rejected. Layout beyond the
    /// stamped size is opaque.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_PerfVideoGetStatus;
}

// ---------------------------------------------------------------------------
// NvAPI_GPU_PerfVpstatesGetControl (0x4150FF5C)
// ---------------------------------------------------------------------------

opaque_tier! {
    /// Opaque V1 vpstates control params (stamp `0x1AEB8`, 44728 B).
    NV_GPU_PERF_VPSTATES_GET_CONTROL_V1,
    NV_GPU_PERF_VPSTATES_GET_CONTROL_V1_STAMP,
    1,
    0xAEB8,
    0x0001_AEB8
}

opaque_default_tier! {
    /// Opaque V2 vpstates control params (stamp `0x228464`, 33892 B).
    NV_GPU_PERF_VPSTATES_GET_CONTROL_V2,
    NV_GPU_PERF_VPSTATES_GET_CONTROL_V2_STAMP,
    NV_GPU_PERF_VPSTATES_GET_CONTROL,
    34,
    0x8464,
    0x0022_8464
}

nvapi! {
    pub type GPU_PerfVpstatesGetControlFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_PERF_VPSTATES_GET_CONTROL) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_PerfVpstatesGetControl` (ID `0x4150ff5c`; family `PerfVpstates`).
    ///
    /// 621.40 audit: handler VA `0x1802B8B60`; caller-struct version gate at +0
    /// (`0x1802B8D90`/`0x1802B8D97`) accepts stamps `0x1AEB8` (V1, 0xAEB8 B =
    /// 44728 B) and `0x228464` (V2, 0x8464 B = 33892 B), mismatch `-9`.
    /// Layout beyond the stamped size is opaque.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_PerfVpstatesGetControl;
}

// ---------------------------------------------------------------------------
// NvAPI_GPU_PerfVpstatesGetInfo (0x6D932EC7)
// ---------------------------------------------------------------------------

opaque_tier! {
    /// Opaque V1 vpstates info params (stamp `0x1AED4`, 44756 B).
    NV_GPU_PERF_VPSTATES_GET_INFO_V1,
    NV_GPU_PERF_VPSTATES_GET_INFO_V1_STAMP,
    1,
    0xAED4,
    0x0001_AED4
}

opaque_default_tier! {
    /// Opaque V2 vpstates info params (stamp `0x228498`, 33944 B).
    NV_GPU_PERF_VPSTATES_GET_INFO_V2,
    NV_GPU_PERF_VPSTATES_GET_INFO_V2_STAMP,
    NV_GPU_PERF_VPSTATES_GET_INFO,
    34,
    0x8498,
    0x0022_8498
}

nvapi! {
    pub type GPU_PerfVpstatesGetInfoFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_PERF_VPSTATES_GET_INFO) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_PerfVpstatesGetInfo` (ID `0x6d932ec7`; family `PerfVpstates`).
    ///
    /// 621.40 audit: handler VA `0x1802B98F0`; caller-struct version gate at +0
    /// (`0x1802B9C0D` for `0x1AED4`, `0x1802B9A48` for `0x228498`) accepts
    /// stamps `0x1AED4` (V1, 0xAED4 B = 44756 B) and `0x228498` (V2, 0x8498 B
    /// = 33944 B), mismatch `-9`. Layout beyond the stamped size is opaque.
    ///
    /// Live/RE protocol: 09-gap-fill-1 §4.1: accepted `0x1aed4`, `0x228498`;
    /// live GB10 `0x228498` status 0 (2418/2151 MHz rows), RM `0x2080a0a4`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_PerfVpstatesGetInfo;
}

// ---------------------------------------------------------------------------
// NvAPI_GPU_PerfVpstatesSetControl (0x6592AE66)
// ---------------------------------------------------------------------------

opaque_tier! {
    /// Opaque V1 vpstates set-control params (stamp `0x1AEB8`, 44728 B).
    NV_GPU_PERF_VPSTATES_SET_CONTROL_V1,
    NV_GPU_PERF_VPSTATES_SET_CONTROL_V1_STAMP,
    1,
    0xAEB8,
    0x0001_AEB8
}

opaque_default_tier! {
    /// Opaque V2 vpstates set-control params (stamp `0x228464`, 33892 B).
    NV_GPU_PERF_VPSTATES_SET_CONTROL_V2,
    NV_GPU_PERF_VPSTATES_SET_CONTROL_V2_STAMP,
    NV_GPU_PERF_VPSTATES_SET_CONTROL,
    34,
    0x8464,
    0x0022_8464
}

nvapi! {
    pub type GPU_PerfVpstatesSetControlFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_PERF_VPSTATES_SET_CONTROL) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_PerfVpstatesSetControl` (ID `0x6592ae66`; family `PerfVpstates`).
    ///
    /// 621.40 audit: handler VA `0x1802BA430`; caller-struct version gate at +0
    /// (`0x1802BA6A7`/`0x1802BA6AE`) accepts stamps `0x1AEB8` (V1, 0xAEB8 B)
    /// and `0x228464` (V2, 0x8464 B), mismatch `-9`. Layout beyond the stamped
    /// size is opaque. Mutating surface.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_PerfVpstatesSetControl;
}

// ---------------------------------------------------------------------------
// NvAPI_GPU_SetPstates (0x825DDF13) — reuses typed NV_GPU_PSTATES_EX_V1
// ---------------------------------------------------------------------------

/// Accepted caller stamp for `NvAPI_GPU_SetPstates` (handler `0x1801D9210`):
/// `0x0001_2494` (v1, 0x2494 B = 9364 B), shared with
/// [`crate::gpu::pstate::NV_GPU_PSTATES_EX_V1_STAMP`].
pub const NV_GPU_SET_PSTATES_STAMP: u32 = NV_GPU_PSTATES_EX_V1_STAMP;

const _: () = assert!(NV_GPU_SET_PSTATES_STAMP == 0x0001_2494);

nvapi! {
    pub type GPU_SetPstatesFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pStatesEx: *const NV_GPU_PSTATES_EX_V1) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_SetPstates` (ID `0x825ddf13`; family `Set`).
    ///
    /// 621.40 audit: handler VA `0x1801D9210`; `0x1801D923B` saves `RDX` into
    /// `RBP`, then `0x1801D934B` compares `dword ptr [rbp]` at offset 0 against
    /// `0x12494` (`0x1801D9352` accepts; mismatch `0x1801D9388` returns `-9`).
    /// The wrapper therefore stays 2-arg with the versioned struct pointer in
    /// `RDX` and is wired to the existing typed
    /// [`NV_GPU_PSTATES_EX_V1`] (stamp `0x12494`, 9364 B, `Default` stamps
    /// 0x12494); the earlier generic `*mut c_void` placeholder is removed.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` is a valid handle, and `pStatesEx` points to a zeroed
    /// `NV_GPU_PSTATES_EX_V1` prefixed with [`NV_GPU_SET_PSTATES_STAMP`]. No
    /// safe write contract is provided.
    pub unsafe fn NvAPI_GPU_SetPstates;
}

// Compile-time ABI pins for the two argument-order corrections in this file.
const _: unsafe fn(NvPhysicalGpuHandle, u32, *mut NV_GPU_SET_CLOCKS) -> NvAPI_Status =
    NvAPI_GPU_SetClocks;
const _: unsafe fn(NvPhysicalGpuHandle, *const NV_GPU_PSTATES_EX_V1) -> NvAPI_Status =
    NvAPI_GPU_SetPstates;

#[cfg(test)]
mod perf_b_typed_tests {
    use super::*;
    use core::mem::{offset_of, size_of};

    macro_rules! assert_stamp_tier {
        ($ty:ty, $const:ident, $stamp:literal, $size:literal) => {{
            assert_eq!($const, $stamp);
            assert_eq!(size_of::<$ty>(), $size);
            assert_eq!(offset_of!($ty, version), 0);
            assert_eq!(offset_of!($ty, rest), 4);
            assert_eq!(<$ty>::default().version.data, $stamp);
            assert_eq!(<$ty>::new().version.data, $stamp);
        }};
    }

    macro_rules! assert_default_alias {
        ($alias:ty, $stamp:expr, $size:literal) => {{
            let value: $alias = Default::default();
            assert_eq!(value.version.data, $stamp);
            assert_eq!(size_of::<$alias>(), $size);
        }};
    }

    #[test]
    fn sensor_counter_info_tiers() {
        assert_stamp_tier!(
            NV_GPU_PERF_SENSOR_COUNTER_INFO_V1,
            NV_GPU_PERF_SENSOR_COUNTER_INFO_V1_STAMP,
            0x0001_0104,
            0x104
        );
        assert_stamp_tier!(
            NV_GPU_PERF_SENSOR_COUNTER_INFO_V2,
            NV_GPU_PERF_SENSOR_COUNTER_INFO_V2_STAMP,
            0x0002_1004,
            0x1004
        );
        assert_default_alias!(
            NV_GPU_PERF_SENSOR_COUNTER_INFO,
            NV_GPU_PERF_SENSOR_COUNTER_INFO_V2_STAMP,
            0x1004
        );
        assert_eq!(NV_GPU_PERF_SENSOR_COUNTER_INFO_V1_STAMP, 0x10104);
        assert_eq!(NV_GPU_PERF_SENSOR_COUNTER_INFO_V2_STAMP, 0x21004);
    }

    #[test]
    fn pm_sensor_get_status_tiers() {
        assert_stamp_tier!(
            NV_GPU_PERF_CF_PM_SENSOR_GET_STATUS_V1,
            NV_GPU_PERF_CF_PM_SENSOR_GET_STATUS_V1_STAMP,
            0x0005_1D48,
            0x1D48
        );
        assert_stamp_tier!(
            NV_GPU_PERF_CF_PM_SENSOR_GET_STATUS_V2,
            NV_GPU_PERF_CF_PM_SENSOR_GET_STATUS_V2_STAMP,
            0x000A_4148,
            0x4148
        );
        assert_default_alias!(
            NV_GPU_PERF_CF_PM_SENSOR_GET_STATUS,
            NV_GPU_PERF_CF_PM_SENSOR_GET_STATUS_V2_STAMP,
            0x4148
        );
    }

    #[test]
    fn cf_policy_tiers() {
        assert_stamp_tier!(
            NV_GPU_PERF_CF_POLICY_GET_CONTROL_V1,
            NV_GPU_PERF_CF_POLICY_GET_CONTROL_V1_STAMP,
            0x0001_1548,
            0x1548
        );
        assert_stamp_tier!(
            NV_GPU_PERF_CF_POLICY_GET_INFO_V1,
            NV_GPU_PERF_CF_POLICY_GET_INFO_V1_STAMP,
            0x0001_164C,
            0x164C
        );
        assert_stamp_tier!(
            NV_GPU_PERF_CF_POLICY_GET_STATUS_V1,
            NV_GPU_PERF_CF_POLICY_GET_STATUS_V1_STAMP,
            0x0001_1550,
            0x1550
        );
        assert_stamp_tier!(
            NV_GPU_PERF_CF_POLICY_SET_CONTROL_V1,
            NV_GPU_PERF_CF_POLICY_SET_CONTROL_V1_STAMP,
            0x0001_1548,
            0x1548
        );
        assert_default_alias!(
            NV_GPU_PERF_CF_POLICY_GET_CONTROL,
            NV_GPU_PERF_CF_POLICY_GET_CONTROL_V1_STAMP,
            0x1548
        );
        assert_default_alias!(
            NV_GPU_PERF_CF_POLICY_GET_INFO,
            NV_GPU_PERF_CF_POLICY_GET_INFO_V1_STAMP,
            0x164C
        );
        assert_default_alias!(
            NV_GPU_PERF_CF_POLICY_GET_STATUS,
            NV_GPU_PERF_CF_POLICY_GET_STATUS_V1_STAMP,
            0x1550
        );
        assert_default_alias!(
            NV_GPU_PERF_CF_POLICY_SET_CONTROL,
            NV_GPU_PERF_CF_POLICY_SET_CONTROL_V1_STAMP,
            0x1548
        );
    }

    #[test]
    fn cf_pwr_model_tiers() {
        assert_stamp_tier!(
            NV_GPU_PERF_CF_PWR_MODEL_GET_INFO_V1,
            NV_GPU_PERF_CF_PWR_MODEL_GET_INFO_V1_STAMP,
            0x000A_04C8,
            0x04C8
        );
        assert_stamp_tier!(
            NV_GPU_PERF_CF_PWR_MODEL_SCALE_V1,
            NV_GPU_PERF_CF_PWR_MODEL_SCALE_V1_STAMP,
            0x000B_2FE0,
            0x2FE0
        );
        assert_stamp_tier!(
            NV_GPU_PERF_CF_PWR_MODELS_GET_STATUS_V1,
            NV_GPU_PERF_CF_PWR_MODELS_GET_STATUS_V1_STAMP,
            0x0001_4548,
            0x4548
        );
        assert_default_alias!(
            NV_GPU_PERF_CF_PWR_MODEL_GET_INFO,
            NV_GPU_PERF_CF_PWR_MODEL_GET_INFO_V1_STAMP,
            0x04C8
        );
        assert_default_alias!(
            NV_GPU_PERF_CF_PWR_MODEL_SCALE,
            NV_GPU_PERF_CF_PWR_MODEL_SCALE_V1_STAMP,
            0x2FE0
        );
        assert_default_alias!(
            NV_GPU_PERF_CF_PWR_MODELS_GET_STATUS,
            NV_GPU_PERF_CF_PWR_MODELS_GET_STATUS_V1_STAMP,
            0x4548
        );
    }

    #[test]
    fn cf_sensor_get_control_and_info_tiers() {
        assert_stamp_tier!(
            NV_GPU_PERF_CF_SENSOR_GET_CONTROL_V1,
            NV_GPU_PERF_CF_SENSOR_GET_CONTROL_V1_STAMP,
            0x0001_14C8,
            0x14C8
        );
        assert_stamp_tier!(
            NV_GPU_PERF_CF_SENSOR_GET_CONTROL_V2,
            NV_GPU_PERF_CF_SENSOR_GET_CONTROL_V2_STAMP,
            0x0003_198C,
            0x198C
        );
        assert_stamp_tier!(
            NV_GPU_PERF_CF_SENSOR_GET_INFO_V1,
            NV_GPU_PERF_CF_SENSOR_GET_INFO_V1_STAMP,
            0x0001_14C8,
            0x14C8
        );
        assert_stamp_tier!(
            NV_GPU_PERF_CF_SENSOR_GET_INFO_V2,
            NV_GPU_PERF_CF_SENSOR_GET_INFO_V2_STAMP,
            0x0003_198C,
            0x198C
        );
        assert_default_alias!(
            NV_GPU_PERF_CF_SENSOR_GET_CONTROL,
            NV_GPU_PERF_CF_SENSOR_GET_CONTROL_V2_STAMP,
            0x198C
        );
        assert_default_alias!(
            NV_GPU_PERF_CF_SENSOR_GET_INFO,
            NV_GPU_PERF_CF_SENSOR_GET_INFO_V2_STAMP,
            0x198C
        );
    }

    #[test]
    fn cf_sensor_get_status_and_set_control_tiers() {
        assert_stamp_tier!(
            NV_GPU_PERF_CF_SENSOR_GET_STATUS_V1,
            NV_GPU_PERF_CF_SENSOR_GET_STATUS_V1_STAMP,
            0x0001_1648,
            0x1648
        );
        assert_stamp_tier!(
            NV_GPU_PERF_CF_SENSOR_GET_STATUS_V2,
            NV_GPU_PERF_CF_SENSOR_GET_STATUS_V2_STAMP,
            0x0003_2310,
            0x2310
        );
        assert_stamp_tier!(
            NV_GPU_PERF_CF_SENSOR_SET_CONTROL_V1,
            NV_GPU_PERF_CF_SENSOR_SET_CONTROL_V1_STAMP,
            0x0001_14C8,
            0x14C8
        );
        assert_stamp_tier!(
            NV_GPU_PERF_CF_SENSOR_SET_CONTROL_V2,
            NV_GPU_PERF_CF_SENSOR_SET_CONTROL_V2_STAMP,
            0x0003_198C,
            0x198C
        );
        assert_default_alias!(
            NV_GPU_PERF_CF_SENSOR_GET_STATUS,
            NV_GPU_PERF_CF_SENSOR_GET_STATUS_V2_STAMP,
            0x2310
        );
        assert_default_alias!(
            NV_GPU_PERF_CF_SENSOR_SET_CONTROL,
            NV_GPU_PERF_CF_SENSOR_SET_CONTROL_V2_STAMP,
            0x198C
        );
    }

    #[test]
    fn cf_topology_tiers() {
        assert_stamp_tier!(
            NV_GPU_PERF_CF_TOPOLOGY_GET_CONTROL_V1,
            NV_GPU_PERF_CF_TOPOLOGY_GET_CONTROL_V1_STAMP,
            0x0001_14C8,
            0x14C8
        );
        assert_stamp_tier!(
            NV_GPU_PERF_CF_TOPOLOGY_GET_INFO_V1,
            NV_GPU_PERF_CF_TOPOLOGY_GET_INFO_V1_STAMP,
            0x0001_16CC,
            0x16CC
        );
        assert_stamp_tier!(
            NV_GPU_PERF_CF_TOPOLOGY_GET_STATUS_V1,
            NV_GPU_PERF_CF_TOPOLOGY_GET_STATUS_V1_STAMP,
            0x0001_1748,
            0x1748
        );
        assert_stamp_tier!(
            NV_GPU_PERF_CF_TOPOLOGY_SET_CONTROL_V1,
            NV_GPU_PERF_CF_TOPOLOGY_SET_CONTROL_V1_STAMP,
            0x0001_14C8,
            0x14C8
        );
        assert_default_alias!(
            NV_GPU_PERF_CF_TOPOLOGY_GET_CONTROL,
            NV_GPU_PERF_CF_TOPOLOGY_GET_CONTROL_V1_STAMP,
            0x14C8
        );
        assert_default_alias!(
            NV_GPU_PERF_CF_TOPOLOGY_GET_INFO,
            NV_GPU_PERF_CF_TOPOLOGY_GET_INFO_V1_STAMP,
            0x16CC
        );
        assert_default_alias!(
            NV_GPU_PERF_CF_TOPOLOGY_GET_STATUS,
            NV_GPU_PERF_CF_TOPOLOGY_GET_STATUS_V1_STAMP,
            0x1748
        );
        assert_default_alias!(
            NV_GPU_PERF_CF_TOPOLOGY_SET_CONTROL,
            NV_GPU_PERF_CF_TOPOLOGY_SET_CONTROL_V1_STAMP,
            0x14C8
        );
    }

    #[test]
    fn perf_limits_tiers() {
        assert_stamp_tier!(
            NV_GPU_PERF_LIMITS_GET_CONTROL_V1,
            NV_GPU_PERF_LIMITS_GET_CONTROL_V1_STAMP,
            0x0001_4EF8,
            0x4EF8
        );
        assert_stamp_tier!(
            NV_GPU_PERF_LIMITS_GET_CONTROL_V2,
            NV_GPU_PERF_LIMITS_GET_CONTROL_V2_STAMP,
            0x000E_60B0,
            0x60B0
        );
        assert_stamp_tier!(
            NV_GPU_PERF_LIMITS_GET_INFO_V1,
            NV_GPU_PERF_LIMITS_GET_INFO_V1_STAMP,
            0x0001_8FA4,
            0x8FA4
        );
        assert_stamp_tier!(
            NV_GPU_PERF_LIMITS_GET_INFO_V2,
            NV_GPU_PERF_LIMITS_GET_INFO_V2_STAMP,
            0x0003_2308,
            0x2308
        );
        assert_stamp_tier!(
            NV_GPU_PERF_LIMITS_GET_STATUS_V1,
            NV_GPU_PERF_LIMITS_GET_STATUS_V1_STAMP,
            0x0003_3D34,
            0x3D34
        );
        assert_stamp_tier!(
            NV_GPU_PERF_LIMITS_GET_STATUS_V2,
            NV_GPU_PERF_LIMITS_GET_STATUS_V2_STAMP,
            0x0022_7D90,
            0x7D90
        );
        assert_stamp_tier!(
            NV_GPU_PERF_LIMITS_SET_CONTROL_V1,
            NV_GPU_PERF_LIMITS_SET_CONTROL_V1_STAMP,
            0x0001_4EF8,
            0x4EF8
        );
        assert_stamp_tier!(
            NV_GPU_PERF_LIMITS_SET_CONTROL_V2,
            NV_GPU_PERF_LIMITS_SET_CONTROL_V2_STAMP,
            0x000E_60B0,
            0x60B0
        );
        assert_default_alias!(
            NV_GPU_PERF_LIMITS_GET_CONTROL,
            NV_GPU_PERF_LIMITS_GET_CONTROL_V1_STAMP,
            0x4EF8
        );
        assert_default_alias!(
            NV_GPU_PERF_LIMITS_GET_INFO,
            NV_GPU_PERF_LIMITS_GET_INFO_V1_STAMP,
            0x8FA4
        );
        assert_default_alias!(
            NV_GPU_PERF_LIMITS_GET_STATUS,
            NV_GPU_PERF_LIMITS_GET_STATUS_V1_STAMP,
            0x3D34
        );
        assert_default_alias!(
            NV_GPU_PERF_LIMITS_SET_CONTROL,
            NV_GPU_PERF_LIMITS_SET_CONTROL_V1_STAMP,
            0x4EF8
        );
        // Stale/incorrect internal constants must not be accepted stamps.
        assert_ne!(NV_GPU_PERF_LIMITS_GET_INFO_V1_STAMP, 0x0001_2308);
        assert_ne!(NV_GPU_PERF_LIMITS_GET_STATUS_V1_STAMP, 0x0020_7D90);
        assert_ne!(NV_GPU_PERF_LIMITS_GET_STATUS_V2_STAMP, 0x0020_7D90);
    }

    #[test]
    fn pmumon_pm_sensors_samples_shared_tiers() {
        assert_eq!(
            NV_GPU_PERF_PMUMON_CF_PM_SENSORS_GET_SAMPLES_V1_STAMP,
            0x0197_1A08
        );
        assert_eq!(
            NV_GPU_PERF_PMUMON_CF_PM_SENSORS_GET_SAMPLES_V2_STAMP,
            0x0327_1A08
        );
        assert_eq!(
            size_of::<NV_GPU_PERF_PMUMON_CF_PM_SENSORS_GET_SAMPLES_V1>(),
            0x1A08
        );
        assert_eq!(
            size_of::<NV_GPU_PERF_PMUMON_CF_PM_SENSORS_GET_SAMPLES>(),
            0x1A08
        );
        assert_eq!(
            offset_of!(NV_GPU_PERF_PMUMON_CF_PM_SENSORS_GET_SAMPLES_V1, version),
            0
        );
        assert_eq!(
            offset_of!(NV_GPU_PERF_PMUMON_CF_PM_SENSORS_GET_SAMPLES_V1, rest),
            4
        );
        assert_eq!(
            NV_GPU_PERF_PMUMON_CF_PM_SENSORS_GET_SAMPLES::default()
                .version
                .data,
            NV_GPU_PERF_PMUMON_CF_PM_SENSORS_GET_SAMPLES_V2_STAMP
        );
        assert_eq!(
            NV_GPU_PERF_PMUMON_CF_PM_SENSORS_GET_SAMPLES::new()
                .version
                .data,
            NV_GPU_PERF_PMUMON_CF_PM_SENSORS_GET_SAMPLES_V2_STAMP
        );
        assert_eq!(
            NvVersion::with_struct::<NV_GPU_PERF_PMUMON_CF_PM_SENSORS_GET_SAMPLES_V1>(407).data,
            NV_GPU_PERF_PMUMON_CF_PM_SENSORS_GET_SAMPLES_V1_STAMP
        );
        assert_eq!(
            NvVersion::with_struct::<NV_GPU_PERF_PMUMON_CF_PM_SENSORS_GET_SAMPLES_V1>(807).data,
            NV_GPU_PERF_PMUMON_CF_PM_SENSORS_GET_SAMPLES_V2_STAMP
        );
    }

    #[test]
    fn pmumon_topologies_and_policies_samples_tiers() {
        assert_stamp_tier!(
            NV_GPU_PERF_PMUMON_CF_TOPOLOGIES_GET_SAMPLES_V1,
            NV_GPU_PERF_PMUMON_CF_TOPOLOGIES_GET_SAMPLES_V1_STAMP,
            0x0001_2168,
            0x2168
        );
        assert_stamp_tier!(
            NV_GPU_PERF_PMUMON_PERF_POLICIES_GET_SAMPLES_V1,
            NV_GPU_PERF_PMUMON_PERF_POLICIES_GET_SAMPLES_V1_STAMP,
            0x0001_2658,
            0x2658
        );
        assert_default_alias!(
            NV_GPU_PERF_PMUMON_CF_TOPOLOGIES_GET_SAMPLES,
            NV_GPU_PERF_PMUMON_CF_TOPOLOGIES_GET_SAMPLES_V1_STAMP,
            0x2168
        );
        assert_default_alias!(
            NV_GPU_PERF_PMUMON_PERF_POLICIES_GET_SAMPLES,
            NV_GPU_PERF_PMUMON_PERF_POLICIES_GET_SAMPLES_V1_STAMP,
            0x2658
        );
    }

    #[test]
    fn perf_pstates_get_control_tiers() {
        assert_stamp_tier!(
            NV_GPU_PERF_PSTATES_GET_CONTROL_V1,
            NV_GPU_PERF_PSTATES_GET_CONTROL_V1_STAMP,
            0x0001_18C8,
            0x18C8
        );
        assert_stamp_tier!(
            NV_GPU_PERF_PSTATES_GET_CONTROL_V2,
            NV_GPU_PERF_PSTATES_GET_CONTROL_V2_STAMP,
            0x0001_62A8,
            0x62A8
        );
        assert_stamp_tier!(
            NV_GPU_PERF_PSTATES_GET_CONTROL_V3,
            NV_GPU_PERF_PSTATES_GET_CONTROL_V3_STAMP,
            0x0001_E6C8,
            0xE6C8
        );
        assert_stamp_tier!(
            NV_GPU_PERF_PSTATES_GET_CONTROL_V4,
            NV_GPU_PERF_PSTATES_GET_CONTROL_V4_STAMP,
            0x0003_62A8,
            0x62A8
        );
        assert_stamp_tier!(
            NV_GPU_PERF_PSTATES_GET_CONTROL_V5,
            NV_GPU_PERF_PSTATES_GET_CONTROL_V5_STAMP,
            0x0003_78A8,
            0x78A8
        );
        assert_stamp_tier!(
            NV_GPU_PERF_PSTATES_GET_CONTROL_V6,
            NV_GPU_PERF_PSTATES_GET_CONTROL_V6_STAMP,
            0x0006_314C,
            0x314C
        );
        assert_default_alias!(
            NV_GPU_PERF_PSTATES_GET_CONTROL,
            NV_GPU_PERF_PSTATES_GET_CONTROL_V6_STAMP,
            0x314C
        );
    }

    #[test]
    fn perf_pstates_get_status_tiers() {
        assert_stamp_tier!(
            NV_GPU_PERF_PSTATES_GET_STATUS_V1,
            NV_GPU_PERF_PSTATES_GET_STATUS_V1_STAMP,
            0x0001_18C8,
            0x18C8
        );
        assert_stamp_tier!(
            NV_GPU_PERF_PSTATES_GET_STATUS_V2,
            NV_GPU_PERF_PSTATES_GET_STATUS_V2_STAMP,
            0x0003_18C8,
            0x18C8
        );
        assert_stamp_tier!(
            NV_GPU_PERF_PSTATES_GET_STATUS_V3,
            NV_GPU_PERF_PSTATES_GET_STATUS_V3_STAMP,
            0x0003_78C8,
            0x78C8
        );
        assert_stamp_tier!(
            NV_GPU_PERF_PSTATES_GET_STATUS_V4,
            NV_GPU_PERF_PSTATES_GET_STATUS_V4_STAMP,
            0x000C_314C,
            0x314C
        );
        assert_default_alias!(
            NV_GPU_PERF_PSTATES_GET_STATUS,
            NV_GPU_PERF_PSTATES_GET_STATUS_V4_STAMP,
            0x314C
        );
    }

    #[test]
    fn perf_pstates_set_control_tiers() {
        assert_stamp_tier!(
            NV_GPU_PERF_PSTATES_SET_CONTROL_V1,
            NV_GPU_PERF_PSTATES_SET_CONTROL_V1_STAMP,
            0x0001_18C8,
            0x18C8
        );
        assert_stamp_tier!(
            NV_GPU_PERF_PSTATES_SET_CONTROL_V2,
            NV_GPU_PERF_PSTATES_SET_CONTROL_V2_STAMP,
            0x0001_62A8,
            0x62A8
        );
        assert_stamp_tier!(
            NV_GPU_PERF_PSTATES_SET_CONTROL_V3,
            NV_GPU_PERF_PSTATES_SET_CONTROL_V3_STAMP,
            0x0001_E6C8,
            0xE6C8
        );
        assert_stamp_tier!(
            NV_GPU_PERF_PSTATES_SET_CONTROL_V4,
            NV_GPU_PERF_PSTATES_SET_CONTROL_V4_STAMP,
            0x0003_62A8,
            0x62A8
        );
        assert_stamp_tier!(
            NV_GPU_PERF_PSTATES_SET_CONTROL_V5,
            NV_GPU_PERF_PSTATES_SET_CONTROL_V5_STAMP,
            0x0003_78A8,
            0x78A8
        );
        assert_stamp_tier!(
            NV_GPU_PERF_PSTATES_SET_CONTROL_V6,
            NV_GPU_PERF_PSTATES_SET_CONTROL_V6_STAMP,
            0x0006_314C,
            0x314C
        );
        assert_default_alias!(
            NV_GPU_PERF_PSTATES_SET_CONTROL,
            NV_GPU_PERF_PSTATES_SET_CONTROL_V6_STAMP,
            0x314C
        );
    }

    #[test]
    fn perf_video_get_status_tier() {
        assert_stamp_tier!(
            NV_GPU_PERF_VIDEO_GET_STATUS_V1,
            NV_GPU_PERF_VIDEO_GET_STATUS_V1_STAMP,
            0x0001_004C,
            0x004C
        );
        assert_default_alias!(
            NV_GPU_PERF_VIDEO_GET_STATUS,
            NV_GPU_PERF_VIDEO_GET_STATUS_V1_STAMP,
            0x004C
        );
    }

    #[test]
    fn perf_vpstates_tiers() {
        assert_stamp_tier!(
            NV_GPU_PERF_VPSTATES_GET_CONTROL_V1,
            NV_GPU_PERF_VPSTATES_GET_CONTROL_V1_STAMP,
            0x0001_AEB8,
            0xAEB8
        );
        assert_stamp_tier!(
            NV_GPU_PERF_VPSTATES_GET_CONTROL_V2,
            NV_GPU_PERF_VPSTATES_GET_CONTROL_V2_STAMP,
            0x0022_8464,
            0x8464
        );
        assert_stamp_tier!(
            NV_GPU_PERF_VPSTATES_GET_INFO_V1,
            NV_GPU_PERF_VPSTATES_GET_INFO_V1_STAMP,
            0x0001_AED4,
            0xAED4
        );
        assert_stamp_tier!(
            NV_GPU_PERF_VPSTATES_GET_INFO_V2,
            NV_GPU_PERF_VPSTATES_GET_INFO_V2_STAMP,
            0x0022_8498,
            0x8498
        );
        assert_stamp_tier!(
            NV_GPU_PERF_VPSTATES_SET_CONTROL_V1,
            NV_GPU_PERF_VPSTATES_SET_CONTROL_V1_STAMP,
            0x0001_AEB8,
            0xAEB8
        );
        assert_stamp_tier!(
            NV_GPU_PERF_VPSTATES_SET_CONTROL_V2,
            NV_GPU_PERF_VPSTATES_SET_CONTROL_V2_STAMP,
            0x0022_8464,
            0x8464
        );
        assert_default_alias!(
            NV_GPU_PERF_VPSTATES_GET_CONTROL,
            NV_GPU_PERF_VPSTATES_GET_CONTROL_V2_STAMP,
            0x8464
        );
        assert_default_alias!(
            NV_GPU_PERF_VPSTATES_GET_INFO,
            NV_GPU_PERF_VPSTATES_GET_INFO_V2_STAMP,
            0x8498
        );
        assert_default_alias!(
            NV_GPU_PERF_VPSTATES_SET_CONTROL,
            NV_GPU_PERF_VPSTATES_SET_CONTROL_V2_STAMP,
            0x8464
        );
    }

    #[test]
    fn set_clocks_tiers_and_abi() {
        assert_stamp_tier!(
            NV_GPU_SET_CLOCKS_V1,
            NV_GPU_SET_CLOCKS_V1_STAMP,
            0x0001_0104,
            0x104
        );
        assert_stamp_tier!(
            NV_GPU_SET_CLOCKS_V2,
            NV_GPU_SET_CLOCKS_V2_STAMP,
            0x0002_0484,
            0x0484
        );
        assert_default_alias!(NV_GPU_SET_CLOCKS, NV_GPU_SET_CLOCKS_V2_STAMP, 0x0484);
        // 3-arg ABI: handle in RCX, scalar/flags in EDX, typed params in R8.
        let _: unsafe fn(NvPhysicalGpuHandle, u32, *mut NV_GPU_SET_CLOCKS) -> NvAPI_Status =
            NvAPI_GPU_SetClocks;
    }

    #[test]
    fn set_pstates_reuses_legacy_ex_wire_struct() {
        assert_eq!(NV_GPU_SET_PSTATES_STAMP, 0x0001_2494);
        assert_eq!(NV_GPU_SET_PSTATES_STAMP, NV_GPU_PSTATES_EX_V1_STAMP);
        assert_eq!(size_of::<NV_GPU_PSTATES_EX_V1>(), 0x2494);
        assert_eq!(
            NV_GPU_PSTATES_EX_V1::default().version.data,
            NV_GPU_SET_PSTATES_STAMP
        );
        let _: unsafe fn(NvPhysicalGpuHandle, *const NV_GPU_PSTATES_EX_V1) -> NvAPI_Status =
            NvAPI_GPU_SetPstates;
    }

    #[test]
    fn wrapper_signatures_match_typed_structs() {
        let _: unsafe fn(
            NvPhysicalGpuHandle,
            *mut NV_GPU_PERF_SENSOR_COUNTER_INFO,
        ) -> NvAPI_Status = NvAPI_GPU_GetPerfSensorCounterInfo;
        let _: unsafe fn(
            NvPhysicalGpuHandle,
            *mut NV_GPU_PERF_CF_PM_SENSOR_GET_STATUS,
        ) -> NvAPI_Status = NvAPI_GPU_PerfPerfCfPmSensorGetStatus;
        let _: unsafe fn(
            NvPhysicalGpuHandle,
            *mut NV_GPU_PERF_CF_POLICY_GET_CONTROL,
        ) -> NvAPI_Status = NvAPI_GPU_PerfPerfCfPolicyGetControl;
        let _: unsafe fn(NvPhysicalGpuHandle, *mut NV_GPU_PERF_CF_POLICY_GET_INFO) -> NvAPI_Status =
            NvAPI_GPU_PerfPerfCfPolicyGetInfo;
        let _: unsafe fn(
            NvPhysicalGpuHandle,
            *mut NV_GPU_PERF_CF_POLICY_GET_STATUS,
        ) -> NvAPI_Status = NvAPI_GPU_PerfPerfCfPolicyGetStatus;
        let _: unsafe fn(
            NvPhysicalGpuHandle,
            *mut NV_GPU_PERF_CF_POLICY_SET_CONTROL,
        ) -> NvAPI_Status = NvAPI_GPU_PerfPerfCfPolicySetControl;
        let _: unsafe fn(
            NvPhysicalGpuHandle,
            *mut NV_GPU_PERF_CF_PWR_MODEL_GET_INFO,
        ) -> NvAPI_Status = NvAPI_GPU_PerfPerfCfPwrModelGetInfo;
        let _: unsafe fn(NvPhysicalGpuHandle, *mut NV_GPU_PERF_CF_PWR_MODEL_SCALE) -> NvAPI_Status =
            NvAPI_GPU_PerfPerfCfPwrModelScale;
        let _: unsafe fn(
            NvPhysicalGpuHandle,
            *mut NV_GPU_PERF_CF_PWR_MODELS_GET_STATUS,
        ) -> NvAPI_Status = NvAPI_GPU_PerfPerfCfPwrModelsGetStatus;
        let _: unsafe fn(
            NvPhysicalGpuHandle,
            *mut NV_GPU_PERF_CF_SENSOR_GET_CONTROL,
        ) -> NvAPI_Status = NvAPI_GPU_PerfPerfCfSensorGetControl;
        let _: unsafe fn(NvPhysicalGpuHandle, *mut NV_GPU_PERF_CF_SENSOR_GET_INFO) -> NvAPI_Status =
            NvAPI_GPU_PerfPerfCfSensorGetInfo;
        let _: unsafe fn(
            NvPhysicalGpuHandle,
            *mut NV_GPU_PERF_CF_SENSOR_GET_STATUS,
        ) -> NvAPI_Status = NvAPI_GPU_PerfPerfCfSensorGetStatus;
        let _: unsafe fn(
            NvPhysicalGpuHandle,
            *mut NV_GPU_PERF_CF_SENSOR_SET_CONTROL,
        ) -> NvAPI_Status = NvAPI_GPU_PerfPerfCfSensorSetControl;
        let _: unsafe fn(
            NvPhysicalGpuHandle,
            *mut NV_GPU_PERF_CF_TOPOLOGY_GET_CONTROL,
        ) -> NvAPI_Status = NvAPI_GPU_PerfPerfCfTopologyGetControl;
        let _: unsafe fn(
            NvPhysicalGpuHandle,
            *mut NV_GPU_PERF_CF_TOPOLOGY_GET_INFO,
        ) -> NvAPI_Status = NvAPI_GPU_PerfPerfCfTopologyGetInfo;
        let _: unsafe fn(
            NvPhysicalGpuHandle,
            *mut NV_GPU_PERF_CF_TOPOLOGY_GET_STATUS,
        ) -> NvAPI_Status = NvAPI_GPU_PerfPerfCfTopologyGetStatus;
        let _: unsafe fn(
            NvPhysicalGpuHandle,
            *mut NV_GPU_PERF_CF_TOPOLOGY_SET_CONTROL,
        ) -> NvAPI_Status = NvAPI_GPU_PerfPerfCfTopologySetControl;
        let _: unsafe fn(NvPhysicalGpuHandle, *mut NV_GPU_PERF_LIMITS_GET_CONTROL) -> NvAPI_Status =
            NvAPI_GPU_PerfPerfLimitsGetControl;
        let _: unsafe fn(NvPhysicalGpuHandle, *mut NV_GPU_PERF_LIMITS_GET_INFO) -> NvAPI_Status =
            NvAPI_GPU_PerfPerfLimitsGetInfo;
        let _: unsafe fn(NvPhysicalGpuHandle, *mut NV_GPU_PERF_LIMITS_GET_STATUS) -> NvAPI_Status =
            NvAPI_GPU_PerfPerfLimitsGetStatus;
        let _: unsafe fn(NvPhysicalGpuHandle, *mut NV_GPU_PERF_LIMITS_SET_CONTROL) -> NvAPI_Status =
            NvAPI_GPU_PerfPerfLimitsSetControl;
        let _: unsafe fn(
            NvPhysicalGpuHandle,
            *mut NV_GPU_PERF_PMUMON_CF_PM_SENSORS_GET_SAMPLES,
        ) -> NvAPI_Status = NvAPI_GPU_PerfPmumonPerfCfPmSensorsGetSamples;
        let _: unsafe fn(
            NvPhysicalGpuHandle,
            *mut NV_GPU_PERF_PMUMON_CF_TOPOLOGIES_GET_SAMPLES,
        ) -> NvAPI_Status = NvAPI_GPU_PerfPmumonPerfCfTopologiesGetSamples;
        let _: unsafe fn(
            NvPhysicalGpuHandle,
            *mut NV_GPU_PERF_PMUMON_PERF_POLICIES_GET_SAMPLES,
        ) -> NvAPI_Status = NvAPI_GPU_PerfPmumonPerfPoliciesGetSamples;
        let _: unsafe fn(
            NvPhysicalGpuHandle,
            *mut NV_GPU_PERF_PSTATES_GET_CONTROL,
        ) -> NvAPI_Status = NvAPI_GPU_PerfPstatesGetControl;
        let _: unsafe fn(NvPhysicalGpuHandle, *mut NV_GPU_PERF_PSTATES_GET_STATUS) -> NvAPI_Status =
            NvAPI_GPU_PerfPstatesGetStatus;
        let _: unsafe fn(
            NvPhysicalGpuHandle,
            *mut NV_GPU_PERF_PSTATES_SET_CONTROL,
        ) -> NvAPI_Status = NvAPI_GPU_PerfPstatesSetControl;
        let _: unsafe fn(NvPhysicalGpuHandle, *mut NV_GPU_PERF_VIDEO_GET_STATUS) -> NvAPI_Status =
            NvAPI_GPU_PerfVideoGetStatus;
        let _: unsafe fn(
            NvPhysicalGpuHandle,
            *mut NV_GPU_PERF_VPSTATES_GET_CONTROL,
        ) -> NvAPI_Status = NvAPI_GPU_PerfVpstatesGetControl;
        let _: unsafe fn(NvPhysicalGpuHandle, *mut NV_GPU_PERF_VPSTATES_GET_INFO) -> NvAPI_Status =
            NvAPI_GPU_PerfVpstatesGetInfo;
        let _: unsafe fn(
            NvPhysicalGpuHandle,
            *mut NV_GPU_PERF_VPSTATES_SET_CONTROL,
        ) -> NvAPI_Status = NvAPI_GPU_PerfVpstatesSetControl;
        let _: unsafe fn(NvPhysicalGpuHandle, u32, *mut NV_GPU_SET_CLOCKS) -> NvAPI_Status =
            NvAPI_GPU_SetClocks;
        let _: unsafe fn(NvPhysicalGpuHandle, *const NV_GPU_PSTATES_EX_V1) -> NvAPI_Status =
            NvAPI_GPU_SetPstates;
    }
}
