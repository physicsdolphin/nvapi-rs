//! Typed raw-ABI wrappers for the 44 `NvAPI_GPU_Lpwr*` raw-version audit
//! gaps assigned to implementation group 5.
//!
//! Every handler in this module gates on a version dword at `pParams + 0`
//! (`version_stamp` gate) and returns `-9` (`NVAPI_INCOMPATIBLE_STRUCT_VERSION`,
//! raw `0xfffffff7`) for any stamp not listed on that entry. The 621.40 QI
//! handler VAs and accepted stamp tiers are taken from
//! `reverse/raw-version-audit` (group 5 records).
//!
//! # Layout confidence
//!
//! The accepted stamp(s), header offset (+0), and total struct size are
//! proven by each handler's stamp gate and the NVAPI version/size encoding.
//! Handler-side payload fields were not fully decoded: the audit recorded only
//! isolated offset checks (documented per wrapper) without field semantics, so
//! every payload below is an opaque `Padding<[u8; N]>` sized to keep
//! `size_of::<Struct>()` equal to the stamp's low-16 size. No semantic field
//! names are fabricated.
//!
//! Multi-tier handlers (`LpwrCgEnableMaskGet`, `LpwrCgEnableSet`,
//! `LpwrCgSupportGet`, `LpwrGetD3HotCyclesInfo`) have distinct V1/V2 sizes and
//! separate typedef structs; the unsuffixed default alias is pinned to the
//! newest accepted V2 stamp, and each V1/V2 struct has a `Default` that writes
//! its own accepted stamp. Single-tier wrappers expose a `_V1` struct plus an
//! unsuffixed alias with a `Default` pinned to the sole accepted stamp.
//!
//! These remain raw `unsafe` ABI entry points: callers must initialise the
//! struct with its stamped `Default` (or equivalent `NvVersion`), keep the
//! buffer valid for the handler's expected layout, and validate the call's
//! write safety themselves.

use crate::prelude_::*;

/// Accepted V1 stamp for `NvAPI_GPU_LpwrApGetEnable` (`0x1000C`; struct size 12 B = `0xC`).
pub const NV_GPU_LPWR_AP_GET_ENABLE_V1_STAMP: u32 = 0x1000C;

nvstruct! {
    /// Typed parameter struct for `NvAPI_GPU_LpwrApGetEnable` V1 (621.40 handler `0x180242C10`).
    ///
    /// Proven header: `version` (`NvVersion`) at +0 must equal [`NV_GPU_LPWR_AP_GET_ENABLE_V1_STAMP`]
    /// (`0x1000C`, 12 B = `0xC`). Bytes `+0x04..+0xC` are an
    /// opaque, not-fully-decoded payload.
    pub struct NV_GPU_LPWR_AP_GET_ENABLE_V1 {
        /// Handler-checked version/stamp dword at +0.
        pub version: NvVersion,
        /// Opaque payload covering struct bytes +0x04..+0xC; semantics undecoded.
        pub payload: Padding<[u8; 0x8]>,
    }
}

nvversion! { @=NV_GPU_LPWR_AP_GET_ENABLE NV_GPU_LPWR_AP_GET_ENABLE_V1(1) = 0xC }

nvapi! {
    pub type GPU_LpwrApGetEnableFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_LPWR_AP_GET_ENABLE) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_LpwrApGetEnable` (ID `0xd891bba8`; family `Lpwr`).
    ///
    /// 621.40 QI handler `0x180242C10` accepts exactly version stamp `0x1000C`
    /// at `pParams + 0` (`version_stamp` gate; any mismatch returns
    /// `0xfffffff7`, i.e. `-9 NVAPI_INCOMPATIBLE_STRUCT_VERSION`). Typed
    /// parameter struct: [`NV_GPU_LPWR_AP_GET_ENABLE_V1`] (12 B, `0xC`; default alias
    /// [`NV_GPU_LPWR_AP_GET_ENABLE`]) with proven `version` at +0 and an opaque, undecoded
    /// payload (8 B).
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_LpwrApGetEnable;
}

/// Accepted V1 stamp for `NvAPI_GPU_LpwrApGetStatistics` (`0x100C0`; struct size 192 B = `0xC0`).
pub const NV_GPU_LPWR_AP_GET_STATISTICS_V1_STAMP: u32 = 0x100C0;

nvstruct! {
    /// Typed parameter struct for `NvAPI_GPU_LpwrApGetStatistics` V1 (621.40 handler `0x180243060`).
    ///
    /// Proven header: `version` (`NvVersion`) at +0 must equal [`NV_GPU_LPWR_AP_GET_STATISTICS_V1_STAMP`]
    /// (`0x100C0`, 192 B = `0xC0`). Bytes `+0x04..+0xC0` are an
    /// opaque, not-fully-decoded payload.
    pub struct NV_GPU_LPWR_AP_GET_STATISTICS_V1 {
        /// Handler-checked version/stamp dword at +0.
        pub version: NvVersion,
        /// Opaque payload covering struct bytes +0x04..+0xC0; semantics undecoded.
        pub payload: Padding<[u8; 0xBC]>,
    }
}

nvversion! { @=NV_GPU_LPWR_AP_GET_STATISTICS NV_GPU_LPWR_AP_GET_STATISTICS_V1(1) = 0xC0 }

nvapi! {
    pub type GPU_LpwrApGetStatisticsFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_LPWR_AP_GET_STATISTICS) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_LpwrApGetStatistics` (ID `0x70de8252`; family `Lpwr`).
    ///
    /// 621.40 QI handler `0x180243060` accepts exactly version stamp `0x100C0`
    /// at `pParams + 0` (`version_stamp` gate; any mismatch returns
    /// `0xfffffff7`, i.e. `-9 NVAPI_INCOMPATIBLE_STRUCT_VERSION`). Typed
    /// parameter struct: [`NV_GPU_LPWR_AP_GET_STATISTICS_V1`] (192 B, `0xC0`; default alias
    /// [`NV_GPU_LPWR_AP_GET_STATISTICS`]) with proven `version` at +0 and an opaque, undecoded
    /// payload (188 B).
    ///
    /// Payload/layout note: The handler also compares the dword at `+0x4`
    /// against `0xa`; payload field semantics are undecoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_LpwrApGetStatistics;
}

/// Accepted V1 stamp for `NvAPI_GPU_LpwrApGetSupport` (`0x1001C`; struct size 28 B = `0x1C`).
pub const NV_GPU_LPWR_AP_GET_SUPPORT_V1_STAMP: u32 = 0x1001C;

nvstruct! {
    /// Typed parameter struct for `NvAPI_GPU_LpwrApGetSupport` V1 (621.40 handler `0x180244830`).
    ///
    /// Proven header: `version` (`NvVersion`) at +0 must equal [`NV_GPU_LPWR_AP_GET_SUPPORT_V1_STAMP`]
    /// (`0x1001C`, 28 B = `0x1C`). Bytes `+0x04..+0x1C` are an
    /// opaque, not-fully-decoded payload.
    pub struct NV_GPU_LPWR_AP_GET_SUPPORT_V1 {
        /// Handler-checked version/stamp dword at +0.
        pub version: NvVersion,
        /// Opaque payload covering struct bytes +0x04..+0x1C; semantics undecoded.
        pub payload: Padding<[u8; 0x18]>,
    }
}

nvversion! { @=NV_GPU_LPWR_AP_GET_SUPPORT NV_GPU_LPWR_AP_GET_SUPPORT_V1(1) = 0x1C }

nvapi! {
    pub type GPU_LpwrApGetSupportFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_LPWR_AP_GET_SUPPORT) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_LpwrApGetSupport` (ID `0x43707558`; family `Lpwr`).
    ///
    /// 621.40 QI handler `0x180244830` accepts exactly version stamp `0x1001C`
    /// at `pParams + 0` (`version_stamp` gate; any mismatch returns
    /// `0xfffffff7`, i.e. `-9 NVAPI_INCOMPATIBLE_STRUCT_VERSION`). Typed
    /// parameter struct: [`NV_GPU_LPWR_AP_GET_SUPPORT_V1`] (28 B, `0x1C`; default alias
    /// [`NV_GPU_LPWR_AP_GET_SUPPORT`]) with proven `version` at +0 and an opaque, undecoded
    /// payload (24 B).
    ///
    /// Payload/layout note: The handler also compares the dword at `+0x4`
    /// against `0xa`; payload field semantics are undecoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_LpwrApGetSupport;
}

/// Accepted V1 stamp for `NvAPI_GPU_LpwrApSetEnable` (`0x1000C`; struct size 12 B = `0xC`).
pub const NV_GPU_LPWR_AP_SET_ENABLE_V1_STAMP: u32 = 0x1000C;

nvstruct! {
    /// Typed parameter struct for `NvAPI_GPU_LpwrApSetEnable` V1 (621.40 handler `0x180244C80`).
    ///
    /// Proven header: `version` (`NvVersion`) at +0 must equal [`NV_GPU_LPWR_AP_SET_ENABLE_V1_STAMP`]
    /// (`0x1000C`, 12 B = `0xC`). Bytes `+0x04..+0xC` are an
    /// opaque, not-fully-decoded payload.
    pub struct NV_GPU_LPWR_AP_SET_ENABLE_V1 {
        /// Handler-checked version/stamp dword at +0.
        pub version: NvVersion,
        /// Opaque payload covering struct bytes +0x04..+0xC; semantics undecoded.
        pub payload: Padding<[u8; 0x8]>,
    }
}

nvversion! { @=NV_GPU_LPWR_AP_SET_ENABLE NV_GPU_LPWR_AP_SET_ENABLE_V1(1) = 0xC }

nvapi! {
    pub type GPU_LpwrApSetEnableFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_LPWR_AP_SET_ENABLE) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_LpwrApSetEnable` (ID `0x05952f34`; family `Lpwr`).
    ///
    /// 621.40 QI handler `0x180244C80` accepts exactly version stamp `0x1000C`
    /// at `pParams + 0` (`version_stamp` gate; any mismatch returns
    /// `0xfffffff7`, i.e. `-9 NVAPI_INCOMPATIBLE_STRUCT_VERSION`). Typed
    /// parameter struct: [`NV_GPU_LPWR_AP_SET_ENABLE_V1`] (12 B, `0xC`; default alias
    /// [`NV_GPU_LPWR_AP_SET_ENABLE`]) with proven `version` at +0 and an opaque, undecoded
    /// payload (8 B).
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_LpwrApSetEnable;
}

/// Accepted V1 stamp for `NvAPI_GPU_LpwrCacheEnable` (`0x10010`; struct size 16 B = `0x10`).
pub const NV_GPU_LPWR_CACHE_ENABLE_V1_STAMP: u32 = 0x10010;

nvstruct! {
    /// Typed parameter struct for `NvAPI_GPU_LpwrCacheEnable` V1 (621.40 handler `0x180245120`).
    ///
    /// Proven header: `version` (`NvVersion`) at +0 must equal [`NV_GPU_LPWR_CACHE_ENABLE_V1_STAMP`]
    /// (`0x10010`, 16 B = `0x10`). Bytes `+0x04..+0x10` are an
    /// opaque, not-fully-decoded payload.
    pub struct NV_GPU_LPWR_CACHE_ENABLE_V1 {
        /// Handler-checked version/stamp dword at +0.
        pub version: NvVersion,
        /// Opaque payload covering struct bytes +0x04..+0x10; semantics undecoded.
        pub payload: Padding<[u8; 0xC]>,
    }
}

nvversion! { @=NV_GPU_LPWR_CACHE_ENABLE NV_GPU_LPWR_CACHE_ENABLE_V1(1) = 0x10 }

nvapi! {
    pub type GPU_LpwrCacheEnableFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_LPWR_CACHE_ENABLE) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_LpwrCacheEnable` (ID `0x391eaa21`; family `Lpwr`).
    ///
    /// 621.40 QI handler `0x180245120` accepts exactly version stamp `0x10010`
    /// at `pParams + 0` (`version_stamp` gate; any mismatch returns
    /// `0xfffffff7`, i.e. `-9 NVAPI_INCOMPATIBLE_STRUCT_VERSION`). Typed
    /// parameter struct: [`NV_GPU_LPWR_CACHE_ENABLE_V1`] (16 B, `0x10`; default alias
    /// [`NV_GPU_LPWR_CACHE_ENABLE`]) with proven `version` at +0 and an opaque, undecoded
    /// payload (12 B).
    ///
    /// Payload/layout note: The handler also compares the dword at `+0x4`
    /// against `1`; payload field semantics are undecoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_LpwrCacheEnable;
}

/// Accepted V1 stamp for `NvAPI_GPU_LpwrCacheGetStatus` (`0x10010`; struct size 16 B = `0x10`).
pub const NV_GPU_LPWR_CACHE_GET_STATUS_V1_STAMP: u32 = 0x10010;

nvstruct! {
    /// Typed parameter struct for `NvAPI_GPU_LpwrCacheGetStatus` V1 (621.40 handler `0x180245540`).
    ///
    /// Proven header: `version` (`NvVersion`) at +0 must equal [`NV_GPU_LPWR_CACHE_GET_STATUS_V1_STAMP`]
    /// (`0x10010`, 16 B = `0x10`). Bytes `+0x04..+0x10` are an
    /// opaque, not-fully-decoded payload.
    pub struct NV_GPU_LPWR_CACHE_GET_STATUS_V1 {
        /// Handler-checked version/stamp dword at +0.
        pub version: NvVersion,
        /// Opaque payload covering struct bytes +0x04..+0x10; semantics undecoded.
        pub payload: Padding<[u8; 0xC]>,
    }
}

nvversion! { @=NV_GPU_LPWR_CACHE_GET_STATUS NV_GPU_LPWR_CACHE_GET_STATUS_V1(1) = 0x10 }

nvapi! {
    pub type GPU_LpwrCacheGetStatusFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_LPWR_CACHE_GET_STATUS) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_LpwrCacheGetStatus` (ID `0x8e29fc3d`; family `Lpwr`).
    ///
    /// 621.40 QI handler `0x180245540` accepts exactly version stamp `0x10010`
    /// at `pParams + 0` (`version_stamp` gate; any mismatch returns
    /// `0xfffffff7`, i.e. `-9 NVAPI_INCOMPATIBLE_STRUCT_VERSION`). Typed
    /// parameter struct: [`NV_GPU_LPWR_CACHE_GET_STATUS_V1`] (16 B, `0x10`; default alias
    /// [`NV_GPU_LPWR_CACHE_GET_STATUS`]) with proven `version` at +0 and an opaque, undecoded
    /// payload (12 B).
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_LpwrCacheGetStatus;
}

/// Accepted V1 stamp for `NvAPI_GPU_LpwrCgEnableMaskGet` (`0x10014`; struct size 20 B = `0x14`).
pub const NV_GPU_LPWR_CG_ENABLE_MASK_GET_V1_STAMP: u32 = 0x10014;

nvstruct! {
    /// Typed parameter struct for `NvAPI_GPU_LpwrCgEnableMaskGet` V1 (621.40 handler `0x1802463B0`).
    ///
    /// Proven header: `version` (`NvVersion`) at +0 must equal [`NV_GPU_LPWR_CG_ENABLE_MASK_GET_V1_STAMP`]
    /// (`0x10014`, 20 B = `0x14`). Bytes `+0x04..+0x14` are an
    /// opaque, not-fully-decoded payload.
    pub struct NV_GPU_LPWR_CG_ENABLE_MASK_GET_V1 {
        /// Handler-checked version/stamp dword at +0.
        pub version: NvVersion,
        /// Opaque payload covering struct bytes +0x04..+0x14; semantics undecoded.
        pub payload: Padding<[u8; 0x10]>,
    }
}

/// Accepted V2 stamp for `NvAPI_GPU_LpwrCgEnableMaskGet` (`0x20024`; struct size 36 B = `0x24`).
pub const NV_GPU_LPWR_CG_ENABLE_MASK_GET_V2_STAMP: u32 = 0x20024;

nvstruct! {
    /// Typed parameter struct for `NvAPI_GPU_LpwrCgEnableMaskGet` V2 (621.40 handler `0x1802463B0`).
    ///
    /// Proven header: `version` (`NvVersion`) at +0 must equal [`NV_GPU_LPWR_CG_ENABLE_MASK_GET_V2_STAMP`]
    /// (`0x20024`, 36 B = `0x24`). Bytes `+0x04..+0x24` are an
    /// opaque, not-fully-decoded payload.
    /// V2 gate (`stamp >= 0x20024`) enables a V2-only byte field read at `+0x11`;
    /// V1 paths use fallback values. Payload semantics remain undecoded.
    pub struct NV_GPU_LPWR_CG_ENABLE_MASK_GET_V2 {
        /// Handler-checked version/stamp dword at +0.
        pub version: NvVersion,
        /// Opaque payload covering struct bytes +0x04..+0x24; semantics undecoded.
        pub payload: Padding<[u8; 0x20]>,
    }
}

nvversion! { @NV_GPU_LPWR_CG_ENABLE_MASK_GET_V1(1) = 0x14 }
nvversion! { @=NV_GPU_LPWR_CG_ENABLE_MASK_GET NV_GPU_LPWR_CG_ENABLE_MASK_GET_V2(2) = 0x24 }

nvapi! {
    pub type GPU_LpwrCgEnableMaskGetFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_LPWR_CG_ENABLE_MASK_GET) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_LpwrCgEnableMaskGet` (ID `0x3dc16f5f`; family `Lpwr`).
    ///
    /// 621.40 QI handler `0x1802463B0` accepts exactly stamps `0x10014` (V1)
    /// and `0x20024` (V2) at `pParams + 0` (`version_stamp` gate; any mismatch
    /// returns `0xfffffff7`, i.e. `-9 NVAPI_INCOMPATIBLE_STRUCT_VERSION`).
    /// Distinct tier layouts: [`NV_GPU_LPWR_CG_ENABLE_MASK_GET_V1`] (20 B, `0x14`) and
    /// [`NV_GPU_LPWR_CG_ENABLE_MASK_GET_V2`] (36 B, `0x24`; default alias [`NV_GPU_LPWR_CG_ENABLE_MASK_GET`] pins
    /// the V2 stamp `0x20024`). Both have proven `version` at +0 and opaque,
    /// undecoded payloads.
    ///
    /// Payload/layout note: The handler also compares the dword at `+0x4`
    /// against `1`. Under `stamp >= 0x20024` it reads a V2-only byte at
    /// `+0x11`; V1 paths use fallback values. Payload field semantics are
    /// undecoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_LpwrCgEnableMaskGet;
}

/// Accepted V1 stamp for `NvAPI_GPU_LpwrCgEnableSet` (`0x10014`; struct size 20 B = `0x14`).
pub const NV_GPU_LPWR_CG_ENABLE_SET_V1_STAMP: u32 = 0x10014;

nvstruct! {
    /// Typed parameter struct for `NvAPI_GPU_LpwrCgEnableSet` V1 (621.40 handler `0x1802467F0`).
    ///
    /// Proven header: `version` (`NvVersion`) at +0 must equal [`NV_GPU_LPWR_CG_ENABLE_SET_V1_STAMP`]
    /// (`0x10014`, 20 B = `0x14`). Bytes `+0x04..+0x14` are an
    /// opaque, not-fully-decoded payload.
    pub struct NV_GPU_LPWR_CG_ENABLE_SET_V1 {
        /// Handler-checked version/stamp dword at +0.
        pub version: NvVersion,
        /// Opaque payload covering struct bytes +0x04..+0x14; semantics undecoded.
        pub payload: Padding<[u8; 0x10]>,
    }
}

/// Accepted V2 stamp for `NvAPI_GPU_LpwrCgEnableSet` (`0x20024`; struct size 36 B = `0x24`).
pub const NV_GPU_LPWR_CG_ENABLE_SET_V2_STAMP: u32 = 0x20024;

nvstruct! {
    /// Typed parameter struct for `NvAPI_GPU_LpwrCgEnableSet` V2 (621.40 handler `0x1802467F0`).
    ///
    /// Proven header: `version` (`NvVersion`) at +0 must equal [`NV_GPU_LPWR_CG_ENABLE_SET_V2_STAMP`]
    /// (`0x20024`, 36 B = `0x24`). Bytes `+0x04..+0x24` are an
    /// opaque, not-fully-decoded payload.
    /// V2 layout selects a word field at `+0x12`; V1 uses a dword field at
    /// `+0xc`. Payload semantics remain undecoded.
    pub struct NV_GPU_LPWR_CG_ENABLE_SET_V2 {
        /// Handler-checked version/stamp dword at +0.
        pub version: NvVersion,
        /// Opaque payload covering struct bytes +0x04..+0x24; semantics undecoded.
        pub payload: Padding<[u8; 0x20]>,
    }
}

nvversion! { @NV_GPU_LPWR_CG_ENABLE_SET_V1(1) = 0x14 }
nvversion! { @=NV_GPU_LPWR_CG_ENABLE_SET NV_GPU_LPWR_CG_ENABLE_SET_V2(2) = 0x24 }

nvapi! {
    pub type GPU_LpwrCgEnableSetFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_LPWR_CG_ENABLE_SET) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_LpwrCgEnableSet` (ID `0x361f4e22`; family `Lpwr`).
    ///
    /// 621.40 QI handler `0x1802467F0` accepts exactly stamps `0x10014` (V1)
    /// and `0x20024` (V2) at `pParams + 0` (`version_stamp` gate; any mismatch
    /// returns `0xfffffff7`, i.e. `-9 NVAPI_INCOMPATIBLE_STRUCT_VERSION`).
    /// Distinct tier layouts: [`NV_GPU_LPWR_CG_ENABLE_SET_V1`] (20 B, `0x14`) and
    /// [`NV_GPU_LPWR_CG_ENABLE_SET_V2`] (36 B, `0x24`; default alias [`NV_GPU_LPWR_CG_ENABLE_SET`] pins
    /// the V2 stamp `0x20024`). Both have proven `version` at +0 and opaque,
    /// undecoded payloads.
    ///
    /// Payload/layout note: The handler also compares the dword at `+0x4`
    /// against `1`. V2 selects a word field at `+0x12`; V1 uses a dword field
    /// at `+0xc`. Payload field semantics are undecoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_LpwrCgEnableSet;
}

/// Accepted V1 stamp for `NvAPI_GPU_LpwrCgSupportGet` (`0x10014`; struct size 20 B = `0x14`).
pub const NV_GPU_LPWR_CG_SUPPORT_GET_V1_STAMP: u32 = 0x10014;

nvstruct! {
    /// Typed parameter struct for `NvAPI_GPU_LpwrCgSupportGet` V1 (621.40 handler `0x180248360`).
    ///
    /// Proven header: `version` (`NvVersion`) at +0 must equal [`NV_GPU_LPWR_CG_SUPPORT_GET_V1_STAMP`]
    /// (`0x10014`, 20 B = `0x14`). Bytes `+0x04..+0x14` are an
    /// opaque, not-fully-decoded payload.
    pub struct NV_GPU_LPWR_CG_SUPPORT_GET_V1 {
        /// Handler-checked version/stamp dword at +0.
        pub version: NvVersion,
        /// Opaque payload covering struct bytes +0x04..+0x14; semantics undecoded.
        pub payload: Padding<[u8; 0x10]>,
    }
}

/// Accepted V2 stamp for `NvAPI_GPU_LpwrCgSupportGet` (`0x20024`; struct size 36 B = `0x24`).
pub const NV_GPU_LPWR_CG_SUPPORT_GET_V2_STAMP: u32 = 0x20024;

nvstruct! {
    /// Typed parameter struct for `NvAPI_GPU_LpwrCgSupportGet` V2 (621.40 handler `0x180248360`).
    ///
    /// Proven header: `version` (`NvVersion`) at +0 must equal [`NV_GPU_LPWR_CG_SUPPORT_GET_V2_STAMP`]
    /// (`0x20024`, 36 B = `0x24`). Bytes `+0x04..+0x24` are an
    /// opaque, not-fully-decoded payload.
    /// V2 gate (`stamp >= 0x20024`) enables a V2-only byte field read at `+0x11`;
    /// payload semantics remain undecoded.
    pub struct NV_GPU_LPWR_CG_SUPPORT_GET_V2 {
        /// Handler-checked version/stamp dword at +0.
        pub version: NvVersion,
        /// Opaque payload covering struct bytes +0x04..+0x24; semantics undecoded.
        pub payload: Padding<[u8; 0x20]>,
    }
}

nvversion! { @NV_GPU_LPWR_CG_SUPPORT_GET_V1(1) = 0x14 }
nvversion! { @=NV_GPU_LPWR_CG_SUPPORT_GET NV_GPU_LPWR_CG_SUPPORT_GET_V2(2) = 0x24 }

nvapi! {
    pub type GPU_LpwrCgSupportGetFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_LPWR_CG_SUPPORT_GET) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_LpwrCgSupportGet` (ID `0xe1339b20`; family `Lpwr`).
    ///
    /// 621.40 QI handler `0x180248360` accepts exactly stamps `0x10014` (V1)
    /// and `0x20024` (V2) at `pParams + 0` (`version_stamp` gate; any mismatch
    /// returns `0xfffffff7`, i.e. `-9 NVAPI_INCOMPATIBLE_STRUCT_VERSION`).
    /// Distinct tier layouts: [`NV_GPU_LPWR_CG_SUPPORT_GET_V1`] (20 B, `0x14`) and
    /// [`NV_GPU_LPWR_CG_SUPPORT_GET_V2`] (36 B, `0x24`; default alias [`NV_GPU_LPWR_CG_SUPPORT_GET`] pins
    /// the V2 stamp `0x20024`). Both have proven `version` at +0 and opaque,
    /// undecoded payloads.
    ///
    /// Payload/layout note: The handler also compares the dword at `+0x4`
    /// against `1`. Under `stamp >= 0x20024` it reads a V2-only byte at
    /// `+0x11`. Payload field semantics are undecoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_LpwrCgSupportGet;
}

/// Accepted V1 stamp for `NvAPI_GPU_LpwrDidleGetSupport` (`0x10128`; struct size 296 B = `0x128`).
pub const NV_GPU_LPWR_DIDLE_GET_SUPPORT_V1_STAMP: u32 = 0x10128;

nvstruct! {
    /// Typed parameter struct for `NvAPI_GPU_LpwrDidleGetSupport` V1 (621.40 handler `0x180249E80`).
    ///
    /// Proven header: `version` (`NvVersion`) at +0 must equal [`NV_GPU_LPWR_DIDLE_GET_SUPPORT_V1_STAMP`]
    /// (`0x10128`, 296 B = `0x128`). Bytes `+0x04..+0x128` are an
    /// opaque, not-fully-decoded payload.
    pub struct NV_GPU_LPWR_DIDLE_GET_SUPPORT_V1 {
        /// Handler-checked version/stamp dword at +0.
        pub version: NvVersion,
        /// Opaque payload covering struct bytes +0x04..+0x128; semantics undecoded.
        pub payload: Padding<[u8; 0x124]>,
    }
}

nvversion! { @=NV_GPU_LPWR_DIDLE_GET_SUPPORT NV_GPU_LPWR_DIDLE_GET_SUPPORT_V1(1) = 0x128 }

nvapi! {
    pub type GPU_LpwrDidleGetSupportFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_LPWR_DIDLE_GET_SUPPORT) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_LpwrDidleGetSupport` (ID `0xf0698fc9`; family `Lpwr`).
    ///
    /// 621.40 QI handler `0x180249E80` accepts exactly version stamp `0x10128`
    /// at `pParams + 0` (`version_stamp` gate; any mismatch returns
    /// `0xfffffff7`, i.e. `-9 NVAPI_INCOMPATIBLE_STRUCT_VERSION`). Typed
    /// parameter struct: [`NV_GPU_LPWR_DIDLE_GET_SUPPORT_V1`] (296 B, `0x128`; default alias
    /// [`NV_GPU_LPWR_DIDLE_GET_SUPPORT`]) with proven `version` at +0 and an opaque, undecoded
    /// payload (292 B).
    ///
    /// Payload/layout note: The handler also compares the dword at `+0x124`
    /// against `1`; payload field semantics are undecoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_LpwrDidleGetSupport;
}

/// Accepted V1 stamp for `NvAPI_GPU_LpwrGetD3HotCyclesInfo` (`0x10010`; struct size 16 B = `0x10`).
pub const NV_GPU_LPWR_GET_D3_HOT_CYCLES_INFO_V1_STAMP: u32 = 0x10010;

nvstruct! {
    /// Typed parameter struct for `NvAPI_GPU_LpwrGetD3HotCyclesInfo` V1 (621.40 handler `0x18024C1D0`).
    ///
    /// Proven header: `version` (`NvVersion`) at +0 must equal [`NV_GPU_LPWR_GET_D3_HOT_CYCLES_INFO_V1_STAMP`]
    /// (`0x10010`, 16 B = `0x10`). Bytes `+0x04..+0x10` are an
    /// opaque, not-fully-decoded payload.
    pub struct NV_GPU_LPWR_GET_D3_HOT_CYCLES_INFO_V1 {
        /// Handler-checked version/stamp dword at +0.
        pub version: NvVersion,
        /// Opaque payload covering struct bytes +0x04..+0x10; semantics undecoded.
        pub payload: Padding<[u8; 0xC]>,
    }
}

/// Accepted V2 stamp for `NvAPI_GPU_LpwrGetD3HotCyclesInfo` (`0x20034`; struct size 52 B = `0x34`).
pub const NV_GPU_LPWR_GET_D3_HOT_CYCLES_INFO_V2_STAMP: u32 = 0x20034;

nvstruct! {
    /// Typed parameter struct for `NvAPI_GPU_LpwrGetD3HotCyclesInfo` V2 (621.40 handler `0x18024C1D0`).
    ///
    /// Proven header: `version` (`NvVersion`) at +0 must equal [`NV_GPU_LPWR_GET_D3_HOT_CYCLES_INFO_V2_STAMP`]
    /// (`0x20034`, 52 B = `0x34`). Bytes `+0x04..+0x34` are an
    /// opaque, not-fully-decoded payload.
    /// V2 has a distinct size/layout from V1; payload semantics remain undecoded.
    pub struct NV_GPU_LPWR_GET_D3_HOT_CYCLES_INFO_V2 {
        /// Handler-checked version/stamp dword at +0.
        pub version: NvVersion,
        /// Opaque payload covering struct bytes +0x04..+0x34; semantics undecoded.
        pub payload: Padding<[u8; 0x30]>,
    }
}

nvversion! { @NV_GPU_LPWR_GET_D3_HOT_CYCLES_INFO_V1(1) = 0x10 }
nvversion! { @=NV_GPU_LPWR_GET_D3_HOT_CYCLES_INFO NV_GPU_LPWR_GET_D3_HOT_CYCLES_INFO_V2(2) = 0x34 }

nvapi! {
    pub type GPU_LpwrGetD3HotCyclesInfoFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_LPWR_GET_D3_HOT_CYCLES_INFO) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_LpwrGetD3HotCyclesInfo` (ID `0x7d7152c4`; family `Lpwr`).
    ///
    /// 621.40 QI handler `0x18024C1D0` accepts exactly stamps `0x10010` (V1)
    /// and `0x20034` (V2) at `pParams + 0` (`version_stamp` gate; any mismatch
    /// returns `0xfffffff7`, i.e. `-9 NVAPI_INCOMPATIBLE_STRUCT_VERSION`).
    /// Distinct tier layouts: [`NV_GPU_LPWR_GET_D3_HOT_CYCLES_INFO_V1`] (16 B, `0x10`) and
    /// [`NV_GPU_LPWR_GET_D3_HOT_CYCLES_INFO_V2`] (52 B, `0x34`; default alias [`NV_GPU_LPWR_GET_D3_HOT_CYCLES_INFO`] pins
    /// the V2 stamp `0x20034`). Both have proven `version` at +0 and opaque,
    /// undecoded payloads.
    ///
    /// Payload/layout note: Both accepted stamps jump to the same success
    /// path; V1 and V2 have distinct proven sizes/layouts.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_LpwrGetD3HotCyclesInfo;
}

/// Accepted V1 stamp for `NvAPI_GPU_LpwrGetModeSupportMask` (`0x1000C`; struct size 12 B = `0xC`).
pub const NV_GPU_LPWR_GET_MODE_SUPPORT_MASK_V1_STAMP: u32 = 0x1000C;

nvstruct! {
    /// Typed parameter struct for `NvAPI_GPU_LpwrGetModeSupportMask` V1 (621.40 handler `0x18024C640`).
    ///
    /// Proven header: `version` (`NvVersion`) at +0 must equal [`NV_GPU_LPWR_GET_MODE_SUPPORT_MASK_V1_STAMP`]
    /// (`0x1000C`, 12 B = `0xC`). Bytes `+0x04..+0xC` are an
    /// opaque, not-fully-decoded payload.
    pub struct NV_GPU_LPWR_GET_MODE_SUPPORT_MASK_V1 {
        /// Handler-checked version/stamp dword at +0.
        pub version: NvVersion,
        /// Opaque payload covering struct bytes +0x04..+0xC; semantics undecoded.
        pub payload: Padding<[u8; 0x8]>,
    }
}

nvversion! { @=NV_GPU_LPWR_GET_MODE_SUPPORT_MASK NV_GPU_LPWR_GET_MODE_SUPPORT_MASK_V1(1) = 0xC }

nvapi! {
    pub type GPU_LpwrGetModeSupportMaskFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_LPWR_GET_MODE_SUPPORT_MASK) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_LpwrGetModeSupportMask` (ID `0xd3c13143`; family `Lpwr`).
    ///
    /// 621.40 QI handler `0x18024C640` accepts exactly version stamp `0x1000C`
    /// at `pParams + 0` (`version_stamp` gate; any mismatch returns
    /// `0xfffffff7`, i.e. `-9 NVAPI_INCOMPATIBLE_STRUCT_VERSION`). Typed
    /// parameter struct: [`NV_GPU_LPWR_GET_MODE_SUPPORT_MASK_V1`] (12 B, `0xC`; default alias
    /// [`NV_GPU_LPWR_GET_MODE_SUPPORT_MASK`]) with proven `version` at +0 and an opaque, undecoded
    /// payload (8 B).
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_LpwrGetModeSupportMask;
}

/// Accepted V1 stamp for `NvAPI_GPU_LpwrPexFeatureEnableSet` (`0x10024`; struct size 36 B = `0x24`).
pub const NV_GPU_LPWR_PEX_FEATURE_ENABLE_SET_V1_STAMP: u32 = 0x10024;

nvstruct! {
    /// Typed parameter struct for `NvAPI_GPU_LpwrPexFeatureEnableSet` V1 (621.40 handler `0x18024C9C0`).
    ///
    /// Proven header: `version` (`NvVersion`) at +0 must equal [`NV_GPU_LPWR_PEX_FEATURE_ENABLE_SET_V1_STAMP`]
    /// (`0x10024`, 36 B = `0x24`). Bytes `+0x04..+0x24` are an
    /// opaque, not-fully-decoded payload.
    pub struct NV_GPU_LPWR_PEX_FEATURE_ENABLE_SET_V1 {
        /// Handler-checked version/stamp dword at +0.
        pub version: NvVersion,
        /// Opaque payload covering struct bytes +0x04..+0x24; semantics undecoded.
        pub payload: Padding<[u8; 0x20]>,
    }
}

nvversion! { @=NV_GPU_LPWR_PEX_FEATURE_ENABLE_SET NV_GPU_LPWR_PEX_FEATURE_ENABLE_SET_V1(1) = 0x24 }

nvapi! {
    pub type GPU_LpwrPexFeatureEnableSetFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_LPWR_PEX_FEATURE_ENABLE_SET) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_LpwrPexFeatureEnableSet` (ID `0xfcfafaba`; family `Lpwr`).
    ///
    /// 621.40 QI handler `0x18024C9C0` accepts exactly version stamp `0x10024`
    /// at `pParams + 0` (`version_stamp` gate; any mismatch returns
    /// `0xfffffff7`, i.e. `-9 NVAPI_INCOMPATIBLE_STRUCT_VERSION`). Typed
    /// parameter struct: [`NV_GPU_LPWR_PEX_FEATURE_ENABLE_SET_V1`] (36 B, `0x24`; default alias
    /// [`NV_GPU_LPWR_PEX_FEATURE_ENABLE_SET`]) with proven `version` at +0 and an opaque, undecoded
    /// payload (32 B).
    ///
    /// Payload/layout note: The handler also compares the dword at `+0x1c`
    /// against `6`; payload field semantics are undecoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_LpwrPexFeatureEnableSet;
}

/// Accepted V1 stamp for `NvAPI_GPU_LpwrPexGetEnableStatus` (`0x1000C`; struct size 12 B = `0xC`).
pub const NV_GPU_LPWR_PEX_GET_ENABLE_STATUS_V1_STAMP: u32 = 0x1000C;

nvstruct! {
    /// Typed parameter struct for `NvAPI_GPU_LpwrPexGetEnableStatus` V1 (621.40 handler `0x18024CE60`).
    ///
    /// Proven header: `version` (`NvVersion`) at +0 must equal [`NV_GPU_LPWR_PEX_GET_ENABLE_STATUS_V1_STAMP`]
    /// (`0x1000C`, 12 B = `0xC`). Bytes `+0x04..+0xC` are an
    /// opaque, not-fully-decoded payload.
    pub struct NV_GPU_LPWR_PEX_GET_ENABLE_STATUS_V1 {
        /// Handler-checked version/stamp dword at +0.
        pub version: NvVersion,
        /// Opaque payload covering struct bytes +0x04..+0xC; semantics undecoded.
        pub payload: Padding<[u8; 0x8]>,
    }
}

nvversion! { @=NV_GPU_LPWR_PEX_GET_ENABLE_STATUS NV_GPU_LPWR_PEX_GET_ENABLE_STATUS_V1(1) = 0xC }

nvapi! {
    pub type GPU_LpwrPexGetEnableStatusFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_LPWR_PEX_GET_ENABLE_STATUS) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_LpwrPexGetEnableStatus` (ID `0x9a1733fb`; family `Lpwr`).
    ///
    /// 621.40 QI handler `0x18024CE60` accepts exactly version stamp `0x1000C`
    /// at `pParams + 0` (`version_stamp` gate; any mismatch returns
    /// `0xfffffff7`, i.e. `-9 NVAPI_INCOMPATIBLE_STRUCT_VERSION`). Typed
    /// parameter struct: [`NV_GPU_LPWR_PEX_GET_ENABLE_STATUS_V1`] (12 B, `0xC`; default alias
    /// [`NV_GPU_LPWR_PEX_GET_ENABLE_STATUS`]) with proven `version` at +0 and an opaque, undecoded
    /// payload (8 B).
    ///
    /// Payload/layout note: The handler also compares the dword at `+0x4`
    /// against `1`; payload field semantics are undecoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_LpwrPexGetEnableStatus;
}

/// Accepted V1 stamp for `NvAPI_GPU_LpwrPexGetStatistics` (`0x10020`; struct size 32 B = `0x20`).
pub const NV_GPU_LPWR_PEX_GET_STATISTICS_V1_STAMP: u32 = 0x10020;

nvstruct! {
    /// Typed parameter struct for `NvAPI_GPU_LpwrPexGetStatistics` V1 (621.40 handler `0x18024D280`).
    ///
    /// Proven header: `version` (`NvVersion`) at +0 must equal [`NV_GPU_LPWR_PEX_GET_STATISTICS_V1_STAMP`]
    /// (`0x10020`, 32 B = `0x20`). Bytes `+0x04..+0x20` are an
    /// opaque, not-fully-decoded payload.
    pub struct NV_GPU_LPWR_PEX_GET_STATISTICS_V1 {
        /// Handler-checked version/stamp dword at +0.
        pub version: NvVersion,
        /// Opaque payload covering struct bytes +0x04..+0x20; semantics undecoded.
        pub payload: Padding<[u8; 0x1C]>,
    }
}

nvversion! { @=NV_GPU_LPWR_PEX_GET_STATISTICS NV_GPU_LPWR_PEX_GET_STATISTICS_V1(1) = 0x20 }

nvapi! {
    pub type GPU_LpwrPexGetStatisticsFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_LPWR_PEX_GET_STATISTICS) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_LpwrPexGetStatistics` (ID `0x5a3878f8`; family `Lpwr`).
    ///
    /// 621.40 QI handler `0x18024D280` accepts exactly version stamp `0x10020`
    /// at `pParams + 0` (`version_stamp` gate; any mismatch returns
    /// `0xfffffff7`, i.e. `-9 NVAPI_INCOMPATIBLE_STRUCT_VERSION`). Typed
    /// parameter struct: [`NV_GPU_LPWR_PEX_GET_STATISTICS_V1`] (32 B, `0x20`; default alias
    /// [`NV_GPU_LPWR_PEX_GET_STATISTICS`]) with proven `version` at +0 and an opaque, undecoded
    /// payload (28 B).
    ///
    /// Payload/layout note: The handler also compares the dword at `+0x4`
    /// against `1`; payload field semantics are undecoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_LpwrPexGetStatistics;
}

/// Accepted V1 stamp for `NvAPI_GPU_LpwrPexGetSupport` (`0x10010`; struct size 16 B = `0x10`).
pub const NV_GPU_LPWR_PEX_GET_SUPPORT_V1_STAMP: u32 = 0x10010;

nvstruct! {
    /// Typed parameter struct for `NvAPI_GPU_LpwrPexGetSupport` V1 (621.40 handler `0x18024D690`).
    ///
    /// Proven header: `version` (`NvVersion`) at +0 must equal [`NV_GPU_LPWR_PEX_GET_SUPPORT_V1_STAMP`]
    /// (`0x10010`, 16 B = `0x10`). Bytes `+0x04..+0x10` are an
    /// opaque, not-fully-decoded payload.
    pub struct NV_GPU_LPWR_PEX_GET_SUPPORT_V1 {
        /// Handler-checked version/stamp dword at +0.
        pub version: NvVersion,
        /// Opaque payload covering struct bytes +0x04..+0x10; semantics undecoded.
        pub payload: Padding<[u8; 0xC]>,
    }
}

nvversion! { @=NV_GPU_LPWR_PEX_GET_SUPPORT NV_GPU_LPWR_PEX_GET_SUPPORT_V1(1) = 0x10 }

nvapi! {
    pub type GPU_LpwrPexGetSupportFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_LPWR_PEX_GET_SUPPORT) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_LpwrPexGetSupport` (ID `0x75c1f45d`; family `Lpwr`).
    ///
    /// 621.40 QI handler `0x18024D690` accepts exactly version stamp `0x10010`
    /// at `pParams + 0` (`version_stamp` gate; any mismatch returns
    /// `0xfffffff7`, i.e. `-9 NVAPI_INCOMPATIBLE_STRUCT_VERSION`). Typed
    /// parameter struct: [`NV_GPU_LPWR_PEX_GET_SUPPORT_V1`] (16 B, `0x10`; default alias
    /// [`NV_GPU_LPWR_PEX_GET_SUPPORT`]) with proven `version` at +0 and an opaque, undecoded
    /// payload (12 B).
    ///
    /// Payload/layout note: The handler also compares the dword at `+0x4`
    /// against `1`; payload field semantics are undecoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_LpwrPexGetSupport;
}

/// Accepted V1 stamp for `NvAPI_GPU_LpwrPexResetStats` (`0x10020`; struct size 32 B = `0x20`).
pub const NV_GPU_LPWR_PEX_RESET_STATS_V1_STAMP: u32 = 0x10020;

nvstruct! {
    /// Typed parameter struct for `NvAPI_GPU_LpwrPexResetStats` V1 (621.40 handler `0x18024DAC0`).
    ///
    /// Proven header: `version` (`NvVersion`) at +0 must equal [`NV_GPU_LPWR_PEX_RESET_STATS_V1_STAMP`]
    /// (`0x10020`, 32 B = `0x20`). Bytes `+0x04..+0x20` are an
    /// opaque, not-fully-decoded payload.
    pub struct NV_GPU_LPWR_PEX_RESET_STATS_V1 {
        /// Handler-checked version/stamp dword at +0.
        pub version: NvVersion,
        /// Opaque payload covering struct bytes +0x04..+0x20; semantics undecoded.
        pub payload: Padding<[u8; 0x1C]>,
    }
}

nvversion! { @=NV_GPU_LPWR_PEX_RESET_STATS NV_GPU_LPWR_PEX_RESET_STATS_V1(1) = 0x20 }

nvapi! {
    pub type GPU_LpwrPexResetStatsFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_LPWR_PEX_RESET_STATS) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_LpwrPexResetStats` (ID `0x907bee3f`; family `Lpwr`).
    ///
    /// 621.40 QI handler `0x18024DAC0` accepts exactly version stamp `0x10020`
    /// at `pParams + 0` (`version_stamp` gate; any mismatch returns
    /// `0xfffffff7`, i.e. `-9 NVAPI_INCOMPATIBLE_STRUCT_VERSION`). Typed
    /// parameter struct: [`NV_GPU_LPWR_PEX_RESET_STATS_V1`] (32 B, `0x20`; default alias
    /// [`NV_GPU_LPWR_PEX_RESET_STATS`]) with proven `version` at +0 and an opaque, undecoded
    /// payload (28 B).
    ///
    /// Payload/layout note: The handler also compares the dword at `+0x1c`
    /// against `6`; payload field semantics are undecoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_LpwrPexResetStats;
}

/// Accepted V1 stamp for `NvAPI_GPU_LpwrPgEnable` (`0x10128`; struct size 296 B = `0x128`).
pub const NV_GPU_LPWR_PG_ENABLE_V1_STAMP: u32 = 0x10128;

nvstruct! {
    /// Typed parameter struct for `NvAPI_GPU_LpwrPgEnable` V1 (621.40 handler `0x18024DF50`).
    ///
    /// Proven header: `version` (`NvVersion`) at +0 must equal [`NV_GPU_LPWR_PG_ENABLE_V1_STAMP`]
    /// (`0x10128`, 296 B = `0x128`). Bytes `+0x04..+0x128` are an
    /// opaque, not-fully-decoded payload.
    pub struct NV_GPU_LPWR_PG_ENABLE_V1 {
        /// Handler-checked version/stamp dword at +0.
        pub version: NvVersion,
        /// Opaque payload covering struct bytes +0x04..+0x128; semantics undecoded.
        pub payload: Padding<[u8; 0x124]>,
    }
}

nvversion! { @=NV_GPU_LPWR_PG_ENABLE NV_GPU_LPWR_PG_ENABLE_V1(1) = 0x128 }

nvapi! {
    pub type GPU_LpwrPgEnableFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_LPWR_PG_ENABLE) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_LpwrPgEnable` (ID `0x5c1230b8`; family `Lpwr`).
    ///
    /// 621.40 QI handler `0x18024DF50` accepts exactly version stamp `0x10128`
    /// at `pParams + 0` (`version_stamp` gate; any mismatch returns
    /// `0xfffffff7`, i.e. `-9 NVAPI_INCOMPATIBLE_STRUCT_VERSION`). Typed
    /// parameter struct: [`NV_GPU_LPWR_PG_ENABLE_V1`] (296 B, `0x128`; default alias
    /// [`NV_GPU_LPWR_PG_ENABLE`]) with proven `version` at +0 and an opaque, undecoded
    /// payload (292 B).
    ///
    /// Payload/layout note: The handler also compares the dword at `+0x124`
    /// against `8`; payload field semantics are undecoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_LpwrPgEnable;
}

/// Accepted V1 stamp for `NvAPI_GPU_LpwrPgGetEnable` (`0x1000C`; struct size 12 B = `0xC`).
pub const NV_GPU_LPWR_PG_GET_ENABLE_V1_STAMP: u32 = 0x1000C;

nvstruct! {
    /// Typed parameter struct for `NvAPI_GPU_LpwrPgGetEnable` V1 (621.40 handler `0x18024E390`).
    ///
    /// Proven header: `version` (`NvVersion`) at +0 must equal [`NV_GPU_LPWR_PG_GET_ENABLE_V1_STAMP`]
    /// (`0x1000C`, 12 B = `0xC`). Bytes `+0x04..+0xC` are an
    /// opaque, not-fully-decoded payload.
    pub struct NV_GPU_LPWR_PG_GET_ENABLE_V1 {
        /// Handler-checked version/stamp dword at +0.
        pub version: NvVersion,
        /// Opaque payload covering struct bytes +0x04..+0xC; semantics undecoded.
        pub payload: Padding<[u8; 0x8]>,
    }
}

nvversion! { @=NV_GPU_LPWR_PG_GET_ENABLE NV_GPU_LPWR_PG_GET_ENABLE_V1(1) = 0xC }

nvapi! {
    pub type GPU_LpwrPgGetEnableFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_LPWR_PG_GET_ENABLE) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_LpwrPgGetEnable` (ID `0x2208533f`; family `Lpwr`).
    ///
    /// 621.40 QI handler `0x18024E390` accepts exactly version stamp `0x1000C`
    /// at `pParams + 0` (`version_stamp` gate; any mismatch returns
    /// `0xfffffff7`, i.e. `-9 NVAPI_INCOMPATIBLE_STRUCT_VERSION`). Typed
    /// parameter struct: [`NV_GPU_LPWR_PG_GET_ENABLE_V1`] (12 B, `0xC`; default alias
    /// [`NV_GPU_LPWR_PG_GET_ENABLE`]) with proven `version` at +0 and an opaque, undecoded
    /// payload (8 B).
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_LpwrPgGetEnable;
}

/// Accepted V1 stamp for `NvAPI_GPU_LpwrPgGetStatistics` (`0x10044`; struct size 68 B = `0x44`).
pub const NV_GPU_LPWR_PG_GET_STATISTICS_V1_STAMP: u32 = 0x10044;

nvstruct! {
    /// Typed parameter struct for `NvAPI_GPU_LpwrPgGetStatistics` V1 (621.40 handler `0x18024E750`).
    ///
    /// Proven header: `version` (`NvVersion`) at +0 must equal [`NV_GPU_LPWR_PG_GET_STATISTICS_V1_STAMP`]
    /// (`0x10044`, 68 B = `0x44`). Bytes `+0x04..+0x44` are an
    /// opaque, not-fully-decoded payload.
    pub struct NV_GPU_LPWR_PG_GET_STATISTICS_V1 {
        /// Handler-checked version/stamp dword at +0.
        pub version: NvVersion,
        /// Opaque payload covering struct bytes +0x04..+0x44; semantics undecoded.
        pub payload: Padding<[u8; 0x40]>,
    }
}

nvversion! { @=NV_GPU_LPWR_PG_GET_STATISTICS NV_GPU_LPWR_PG_GET_STATISTICS_V1(1) = 0x44 }

nvapi! {
    pub type GPU_LpwrPgGetStatisticsFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_LPWR_PG_GET_STATISTICS) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_LpwrPgGetStatistics` (ID `0xf39c1def`; family `Lpwr`).
    ///
    /// 621.40 QI handler `0x18024E750` accepts exactly version stamp `0x10044`
    /// at `pParams + 0` (`version_stamp` gate; any mismatch returns
    /// `0xfffffff7`, i.e. `-9 NVAPI_INCOMPATIBLE_STRUCT_VERSION`). Typed
    /// parameter struct: [`NV_GPU_LPWR_PG_GET_STATISTICS_V1`] (68 B, `0x44`; default alias
    /// [`NV_GPU_LPWR_PG_GET_STATISTICS`]) with proven `version` at +0 and an opaque, undecoded
    /// payload (64 B).
    ///
    /// Reference comments:
    /// `NvAPI_GPU_LpwrPgGetStatistics` — GPUHandle::pollDifrLayer1/2/3 - DIFR power-gating residency statistics
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_LpwrPgGetStatistics;
}

/// Accepted V1 stamp for `NvAPI_GPU_LpwrPgGetStatisticsExt` (`0x1002C`; struct size 44 B = `0x2C`).
pub const NV_GPU_LPWR_PG_GET_STATISTICS_EXT_V1_STAMP: u32 = 0x1002C;

nvstruct! {
    /// Typed parameter struct for `NvAPI_GPU_LpwrPgGetStatisticsExt` V1 (621.40 handler `0x18024ECC0`).
    ///
    /// Proven header: `version` (`NvVersion`) at +0 must equal [`NV_GPU_LPWR_PG_GET_STATISTICS_EXT_V1_STAMP`]
    /// (`0x1002C`, 44 B = `0x2C`). Bytes `+0x04..+0x2C` are an
    /// opaque, not-fully-decoded payload.
    pub struct NV_GPU_LPWR_PG_GET_STATISTICS_EXT_V1 {
        /// Handler-checked version/stamp dword at +0.
        pub version: NvVersion,
        /// Opaque payload covering struct bytes +0x04..+0x2C; semantics undecoded.
        pub payload: Padding<[u8; 0x28]>,
    }
}

nvversion! { @=NV_GPU_LPWR_PG_GET_STATISTICS_EXT NV_GPU_LPWR_PG_GET_STATISTICS_EXT_V1(1) = 0x2C }

nvapi! {
    pub type GPU_LpwrPgGetStatisticsExtFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_LPWR_PG_GET_STATISTICS_EXT) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_LpwrPgGetStatisticsExt` (ID `0x41a0e73e`; family `Lpwr`).
    ///
    /// 621.40 QI handler `0x18024ECC0` accepts exactly version stamp `0x1002C`
    /// at `pParams + 0` (`version_stamp` gate; any mismatch returns
    /// `0xfffffff7`, i.e. `-9 NVAPI_INCOMPATIBLE_STRUCT_VERSION`). Typed
    /// parameter struct: [`NV_GPU_LPWR_PG_GET_STATISTICS_EXT_V1`] (44 B, `0x2C`; default alias
    /// [`NV_GPU_LPWR_PG_GET_STATISTICS_EXT`]) with proven `version` at +0 and an opaque, undecoded
    /// payload (40 B).
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_LpwrPgGetStatisticsExt;
}

/// Accepted V1 stamp for `NvAPI_GPU_LpwrPgGetSubFeatureMask` (`0x1001C`; struct size 28 B = `0x1C`).
pub const NV_GPU_LPWR_PG_GET_SUB_FEATURE_MASK_V1_STAMP: u32 = 0x1001C;

nvstruct! {
    /// Typed parameter struct for `NvAPI_GPU_LpwrPgGetSubFeatureMask` V1 (621.40 handler `0x18024EFB0`).
    ///
    /// Proven header: `version` (`NvVersion`) at +0 must equal [`NV_GPU_LPWR_PG_GET_SUB_FEATURE_MASK_V1_STAMP`]
    /// (`0x1001C`, 28 B = `0x1C`). Bytes `+0x04..+0x1C` are an
    /// opaque, not-fully-decoded payload.
    pub struct NV_GPU_LPWR_PG_GET_SUB_FEATURE_MASK_V1 {
        /// Handler-checked version/stamp dword at +0.
        pub version: NvVersion,
        /// Opaque payload covering struct bytes +0x04..+0x1C; semantics undecoded.
        pub payload: Padding<[u8; 0x18]>,
    }
}

nvversion! { @=NV_GPU_LPWR_PG_GET_SUB_FEATURE_MASK NV_GPU_LPWR_PG_GET_SUB_FEATURE_MASK_V1(1) = 0x1C }

nvapi! {
    pub type GPU_LpwrPgGetSubFeatureMaskFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_LPWR_PG_GET_SUB_FEATURE_MASK) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_LpwrPgGetSubFeatureMask` (ID `0x5a23e845`; family `Lpwr`).
    ///
    /// 621.40 QI handler `0x18024EFB0` accepts exactly version stamp `0x1001C`
    /// at `pParams + 0` (`version_stamp` gate; any mismatch returns
    /// `0xfffffff7`, i.e. `-9 NVAPI_INCOMPATIBLE_STRUCT_VERSION`). Typed
    /// parameter struct: [`NV_GPU_LPWR_PG_GET_SUB_FEATURE_MASK_V1`] (28 B, `0x1C`; default alias
    /// [`NV_GPU_LPWR_PG_GET_SUB_FEATURE_MASK`]) with proven `version` at +0 and an opaque, undecoded
    /// payload (24 B).
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_LpwrPgGetSubFeatureMask;
}

/// Accepted V1 stamp for `NvAPI_GPU_LpwrPgGetSupport` (`0x1001C`; struct size 28 B = `0x1C`).
pub const NV_GPU_LPWR_PG_GET_SUPPORT_V1_STAMP: u32 = 0x1001C;

nvstruct! {
    /// Typed parameter struct for `NvAPI_GPU_LpwrPgGetSupport` V1 (621.40 handler `0x18024F360`).
    ///
    /// Proven header: `version` (`NvVersion`) at +0 must equal [`NV_GPU_LPWR_PG_GET_SUPPORT_V1_STAMP`]
    /// (`0x1001C`, 28 B = `0x1C`). Bytes `+0x04..+0x1C` are an
    /// opaque, not-fully-decoded payload.
    pub struct NV_GPU_LPWR_PG_GET_SUPPORT_V1 {
        /// Handler-checked version/stamp dword at +0.
        pub version: NvVersion,
        /// Opaque payload covering struct bytes +0x04..+0x1C; semantics undecoded.
        pub payload: Padding<[u8; 0x18]>,
    }
}

nvversion! { @=NV_GPU_LPWR_PG_GET_SUPPORT NV_GPU_LPWR_PG_GET_SUPPORT_V1(1) = 0x1C }

nvapi! {
    pub type GPU_LpwrPgGetSupportFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_LPWR_PG_GET_SUPPORT) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_LpwrPgGetSupport` (ID `0x7caac987`; family `Lpwr`).
    ///
    /// 621.40 QI handler `0x18024F360` accepts exactly version stamp `0x1001C`
    /// at `pParams + 0` (`version_stamp` gate; any mismatch returns
    /// `0xfffffff7`, i.e. `-9 NVAPI_INCOMPATIBLE_STRUCT_VERSION`). Typed
    /// parameter struct: [`NV_GPU_LPWR_PG_GET_SUPPORT_V1`] (28 B, `0x1C`; default alias
    /// [`NV_GPU_LPWR_PG_GET_SUPPORT`]) with proven `version` at +0 and an opaque, undecoded
    /// payload (24 B).
    ///
    /// Reference comments:
    /// `NvAPI_GPU_LpwrPgGetSupport` — GPUHandle::pollDifrLayer1/2/3 - DIFR power-gating support/statistics
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_LpwrPgGetSupport;
}

/// Accepted V1 stamp for `NvAPI_GPU_LpwrPgGetSupportExt` (`0x10010`; struct size 16 B = `0x10`).
pub const NV_GPU_LPWR_PG_GET_SUPPORT_EXT_V1_STAMP: u32 = 0x10010;

nvstruct! {
    /// Typed parameter struct for `NvAPI_GPU_LpwrPgGetSupportExt` V1 (621.40 handler `0x18024F740`).
    ///
    /// Proven header: `version` (`NvVersion`) at +0 must equal [`NV_GPU_LPWR_PG_GET_SUPPORT_EXT_V1_STAMP`]
    /// (`0x10010`, 16 B = `0x10`). Bytes `+0x04..+0x10` are an
    /// opaque, not-fully-decoded payload.
    pub struct NV_GPU_LPWR_PG_GET_SUPPORT_EXT_V1 {
        /// Handler-checked version/stamp dword at +0.
        pub version: NvVersion,
        /// Opaque payload covering struct bytes +0x04..+0x10; semantics undecoded.
        pub payload: Padding<[u8; 0xC]>,
    }
}

nvversion! { @=NV_GPU_LPWR_PG_GET_SUPPORT_EXT NV_GPU_LPWR_PG_GET_SUPPORT_EXT_V1(1) = 0x10 }

nvapi! {
    pub type GPU_LpwrPgGetSupportExtFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_LPWR_PG_GET_SUPPORT_EXT) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_LpwrPgGetSupportExt` (ID `0x1983a8b5`; family `Lpwr`).
    ///
    /// 621.40 QI handler `0x18024F740` accepts exactly version stamp `0x10010`
    /// at `pParams + 0` (`version_stamp` gate; any mismatch returns
    /// `0xfffffff7`, i.e. `-9 NVAPI_INCOMPATIBLE_STRUCT_VERSION`). Typed
    /// parameter struct: [`NV_GPU_LPWR_PG_GET_SUPPORT_EXT_V1`] (16 B, `0x10`; default alias
    /// [`NV_GPU_LPWR_PG_GET_SUPPORT_EXT`]) with proven `version` at +0 and an opaque, undecoded
    /// payload (12 B).
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_LpwrPgGetSupportExt;
}

/// Accepted V1 stamp for `NvAPI_GPU_LpwrPgResetStats` (`0x10020`; struct size 32 B = `0x20`).
pub const NV_GPU_LPWR_PG_RESET_STATS_V1_STAMP: u32 = 0x10020;

nvstruct! {
    /// Typed parameter struct for `NvAPI_GPU_LpwrPgResetStats` V1 (621.40 handler `0x18024FA00`).
    ///
    /// Proven header: `version` (`NvVersion`) at +0 must equal [`NV_GPU_LPWR_PG_RESET_STATS_V1_STAMP`]
    /// (`0x10020`, 32 B = `0x20`). Bytes `+0x04..+0x20` are an
    /// opaque, not-fully-decoded payload.
    pub struct NV_GPU_LPWR_PG_RESET_STATS_V1 {
        /// Handler-checked version/stamp dword at +0.
        pub version: NvVersion,
        /// Opaque payload covering struct bytes +0x04..+0x20; semantics undecoded.
        pub payload: Padding<[u8; 0x1C]>,
    }
}

nvversion! { @=NV_GPU_LPWR_PG_RESET_STATS NV_GPU_LPWR_PG_RESET_STATS_V1(1) = 0x20 }

nvapi! {
    pub type GPU_LpwrPgResetStatsFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_LPWR_PG_RESET_STATS) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_LpwrPgResetStats` (ID `0x9910d3e5`; family `Lpwr`).
    ///
    /// 621.40 QI handler `0x18024FA00` accepts exactly version stamp `0x10020`
    /// at `pParams + 0` (`version_stamp` gate; any mismatch returns
    /// `0xfffffff7`, i.e. `-9 NVAPI_INCOMPATIBLE_STRUCT_VERSION`). Typed
    /// parameter struct: [`NV_GPU_LPWR_PG_RESET_STATS_V1`] (32 B, `0x20`; default alias
    /// [`NV_GPU_LPWR_PG_RESET_STATS`]) with proven `version` at +0 and an opaque, undecoded
    /// payload (28 B).
    ///
    /// Payload/layout note: The handler also compares the dword at `+0x1c`
    /// against `6`; payload field semantics are undecoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_LpwrPgResetStats;
}

/// Accepted V1 stamp for `NvAPI_GPU_LpwrPgResetThreshold` (`0x10008`; struct size 8 B = `0x8`).
pub const NV_GPU_LPWR_PG_RESET_THRESHOLD_V1_STAMP: u32 = 0x10008;

nvstruct! {
    /// Typed parameter struct for `NvAPI_GPU_LpwrPgResetThreshold` V1 (621.40 handler `0x18024FE50`).
    ///
    /// Proven header: `version` (`NvVersion`) at +0 must equal [`NV_GPU_LPWR_PG_RESET_THRESHOLD_V1_STAMP`]
    /// (`0x10008`, 8 B = `0x8`). Bytes `+0x04..+0x8` are an
    /// opaque, not-fully-decoded payload.
    pub struct NV_GPU_LPWR_PG_RESET_THRESHOLD_V1 {
        /// Handler-checked version/stamp dword at +0.
        pub version: NvVersion,
        /// Opaque payload covering struct bytes +0x04..+0x8; semantics undecoded.
        pub payload: Padding<[u8; 0x4]>,
    }
}

nvversion! { @=NV_GPU_LPWR_PG_RESET_THRESHOLD NV_GPU_LPWR_PG_RESET_THRESHOLD_V1(1) = 0x8 }

nvapi! {
    pub type GPU_LpwrPgResetThresholdFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_LPWR_PG_RESET_THRESHOLD) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_LpwrPgResetThreshold` (ID `0xe9a1618e`; family `Lpwr`).
    ///
    /// 621.40 QI handler `0x18024FE50` accepts exactly version stamp `0x10008`
    /// at `pParams + 0` (`version_stamp` gate; any mismatch returns
    /// `0xfffffff7`, i.e. `-9 NVAPI_INCOMPATIBLE_STRUCT_VERSION`). Typed
    /// parameter struct: [`NV_GPU_LPWR_PG_RESET_THRESHOLD_V1`] (8 B, `0x8`; default alias
    /// [`NV_GPU_LPWR_PG_RESET_THRESHOLD`]) with proven `version` at +0 and an opaque, undecoded
    /// payload (4 B).
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_LpwrPgResetThreshold;
}

/// Accepted V1 stamp for `NvAPI_GPU_LpwrPgSetMinThreshold` (`0x10008`; struct size 8 B = `0x8`).
pub const NV_GPU_LPWR_PG_SET_MIN_THRESHOLD_V1_STAMP: u32 = 0x10008;

nvstruct! {
    /// Typed parameter struct for `NvAPI_GPU_LpwrPgSetMinThreshold` V1 (621.40 handler `0x180250270`).
    ///
    /// Proven header: `version` (`NvVersion`) at +0 must equal [`NV_GPU_LPWR_PG_SET_MIN_THRESHOLD_V1_STAMP`]
    /// (`0x10008`, 8 B = `0x8`). Bytes `+0x04..+0x8` are an
    /// opaque, not-fully-decoded payload.
    pub struct NV_GPU_LPWR_PG_SET_MIN_THRESHOLD_V1 {
        /// Handler-checked version/stamp dword at +0.
        pub version: NvVersion,
        /// Opaque payload covering struct bytes +0x04..+0x8; semantics undecoded.
        pub payload: Padding<[u8; 0x4]>,
    }
}

nvversion! { @=NV_GPU_LPWR_PG_SET_MIN_THRESHOLD NV_GPU_LPWR_PG_SET_MIN_THRESHOLD_V1(1) = 0x8 }

nvapi! {
    pub type GPU_LpwrPgSetMinThresholdFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_LPWR_PG_SET_MIN_THRESHOLD) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_LpwrPgSetMinThreshold` (ID `0x04a13397`; family `Lpwr`).
    ///
    /// 621.40 QI handler `0x180250270` accepts exactly version stamp `0x10008`
    /// at `pParams + 0` (`version_stamp` gate; any mismatch returns
    /// `0xfffffff7`, i.e. `-9 NVAPI_INCOMPATIBLE_STRUCT_VERSION`). Typed
    /// parameter struct: [`NV_GPU_LPWR_PG_SET_MIN_THRESHOLD_V1`] (8 B, `0x8`; default alias
    /// [`NV_GPU_LPWR_PG_SET_MIN_THRESHOLD`]) with proven `version` at +0 and an opaque, undecoded
    /// payload (4 B).
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_LpwrPgSetMinThreshold;
}

/// Accepted V1 stamp for `NvAPI_GPU_LpwrPgSetThreshold` (`0x10010`; struct size 16 B = `0x10`).
pub const NV_GPU_LPWR_PG_SET_THRESHOLD_V1_STAMP: u32 = 0x10010;

nvstruct! {
    /// Typed parameter struct for `NvAPI_GPU_LpwrPgSetThreshold` V1 (621.40 handler `0x180250560`).
    ///
    /// Proven header: `version` (`NvVersion`) at +0 must equal [`NV_GPU_LPWR_PG_SET_THRESHOLD_V1_STAMP`]
    /// (`0x10010`, 16 B = `0x10`). Bytes `+0x04..+0x10` are an
    /// opaque, not-fully-decoded payload.
    pub struct NV_GPU_LPWR_PG_SET_THRESHOLD_V1 {
        /// Handler-checked version/stamp dword at +0.
        pub version: NvVersion,
        /// Opaque payload covering struct bytes +0x04..+0x10; semantics undecoded.
        pub payload: Padding<[u8; 0xC]>,
    }
}

nvversion! { @=NV_GPU_LPWR_PG_SET_THRESHOLD NV_GPU_LPWR_PG_SET_THRESHOLD_V1(1) = 0x10 }

nvapi! {
    pub type GPU_LpwrPgSetThresholdFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_LPWR_PG_SET_THRESHOLD) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_LpwrPgSetThreshold` (ID `0xa6774433`; family `Lpwr`).
    ///
    /// 621.40 QI handler `0x180250560` accepts exactly version stamp `0x10010`
    /// at `pParams + 0` (`version_stamp` gate; any mismatch returns
    /// `0xfffffff7`, i.e. `-9 NVAPI_INCOMPATIBLE_STRUCT_VERSION`). Typed
    /// parameter struct: [`NV_GPU_LPWR_PG_SET_THRESHOLD_V1`] (16 B, `0x10`; default alias
    /// [`NV_GPU_LPWR_PG_SET_THRESHOLD`]) with proven `version` at +0 and an opaque, undecoded
    /// payload (12 B).
    ///
    /// Payload/layout note: The handler also compares the dword at `+0x8`
    /// against `1`; payload field semantics are undecoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_LpwrPgSetThreshold;
}

/// Accepted V1 stamp for `NvAPI_GPU_LpwrPgSubFeatureMaskSet` (`0x1001C`; struct size 28 B = `0x1C`).
pub const NV_GPU_LPWR_PG_SUB_FEATURE_MASK_SET_V1_STAMP: u32 = 0x1001C;

nvstruct! {
    /// Typed parameter struct for `NvAPI_GPU_LpwrPgSubFeatureMaskSet` V1 (621.40 handler `0x1802509D0`).
    ///
    /// Proven header: `version` (`NvVersion`) at +0 must equal [`NV_GPU_LPWR_PG_SUB_FEATURE_MASK_SET_V1_STAMP`]
    /// (`0x1001C`, 28 B = `0x1C`). Bytes `+0x04..+0x1C` are an
    /// opaque, not-fully-decoded payload.
    pub struct NV_GPU_LPWR_PG_SUB_FEATURE_MASK_SET_V1 {
        /// Handler-checked version/stamp dword at +0.
        pub version: NvVersion,
        /// Opaque payload covering struct bytes +0x04..+0x1C; semantics undecoded.
        pub payload: Padding<[u8; 0x18]>,
    }
}

nvversion! { @=NV_GPU_LPWR_PG_SUB_FEATURE_MASK_SET NV_GPU_LPWR_PG_SUB_FEATURE_MASK_SET_V1(1) = 0x1C }

nvapi! {
    pub type GPU_LpwrPgSubFeatureMaskSetFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_LPWR_PG_SUB_FEATURE_MASK_SET) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_LpwrPgSubFeatureMaskSet` (ID `0x98003511`; family `Lpwr`).
    ///
    /// 621.40 QI handler `0x1802509D0` accepts exactly version stamp `0x1001C`
    /// at `pParams + 0` (`version_stamp` gate; any mismatch returns
    /// `0xfffffff7`, i.e. `-9 NVAPI_INCOMPATIBLE_STRUCT_VERSION`). Typed
    /// parameter struct: [`NV_GPU_LPWR_PG_SUB_FEATURE_MASK_SET_V1`] (28 B, `0x1C`; default alias
    /// [`NV_GPU_LPWR_PG_SUB_FEATURE_MASK_SET`]) with proven `version` at +0 and an opaque, undecoded
    /// payload (24 B).
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_LpwrPgSubFeatureMaskSet;
}

/// Accepted V1 stamp for `NvAPI_GPU_LpwrPgislandGetStatistics` (`0x1004C`; struct size 76 B = `0x4C`).
pub const NV_GPU_LPWR_PGISLAND_GET_STATISTICS_V1_STAMP: u32 = 0x1004C;

nvstruct! {
    /// Typed parameter struct for `NvAPI_GPU_LpwrPgislandGetStatistics` V1 (621.40 handler `0x180250DF0`).
    ///
    /// Proven header: `version` (`NvVersion`) at +0 must equal [`NV_GPU_LPWR_PGISLAND_GET_STATISTICS_V1_STAMP`]
    /// (`0x1004C`, 76 B = `0x4C`). Bytes `+0x04..+0x4C` are an
    /// opaque, not-fully-decoded payload.
    pub struct NV_GPU_LPWR_PGISLAND_GET_STATISTICS_V1 {
        /// Handler-checked version/stamp dword at +0.
        pub version: NvVersion,
        /// Opaque payload covering struct bytes +0x04..+0x4C; semantics undecoded.
        pub payload: Padding<[u8; 0x48]>,
    }
}

nvversion! { @=NV_GPU_LPWR_PGISLAND_GET_STATISTICS NV_GPU_LPWR_PGISLAND_GET_STATISTICS_V1(1) = 0x4C }

nvapi! {
    pub type GPU_LpwrPgislandGetStatisticsFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_LPWR_PGISLAND_GET_STATISTICS) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_LpwrPgislandGetStatistics` (ID `0xe1825fa8`; family `Lpwr`).
    ///
    /// 621.40 QI handler `0x180250DF0` accepts exactly version stamp `0x1004C`
    /// at `pParams + 0` (`version_stamp` gate; any mismatch returns
    /// `0xfffffff7`, i.e. `-9 NVAPI_INCOMPATIBLE_STRUCT_VERSION`). Typed
    /// parameter struct: [`NV_GPU_LPWR_PGISLAND_GET_STATISTICS_V1`] (76 B, `0x4C`; default alias
    /// [`NV_GPU_LPWR_PGISLAND_GET_STATISTICS`]) with proven `version` at +0 and an opaque, undecoded
    /// payload (72 B).
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_LpwrPgislandGetStatistics;
}

/// Accepted V1 stamp for `NvAPI_GPU_LpwrPgislandGetSupport` (`0x10108`; struct size 264 B = `0x108`).
pub const NV_GPU_LPWR_PGISLAND_GET_SUPPORT_V1_STAMP: u32 = 0x10108;

nvstruct! {
    /// Typed parameter struct for `NvAPI_GPU_LpwrPgislandGetSupport` V1 (621.40 handler `0x1802511D0`).
    ///
    /// Proven header: `version` (`NvVersion`) at +0 must equal [`NV_GPU_LPWR_PGISLAND_GET_SUPPORT_V1_STAMP`]
    /// (`0x10108`, 264 B = `0x108`). Bytes `+0x04..+0x108` are an
    /// opaque, not-fully-decoded payload.
    pub struct NV_GPU_LPWR_PGISLAND_GET_SUPPORT_V1 {
        /// Handler-checked version/stamp dword at +0.
        pub version: NvVersion,
        /// Opaque payload covering struct bytes +0x04..+0x108; semantics undecoded.
        pub payload: Padding<[u8; 0x104]>,
    }
}

nvversion! { @=NV_GPU_LPWR_PGISLAND_GET_SUPPORT NV_GPU_LPWR_PGISLAND_GET_SUPPORT_V1(1) = 0x108 }

nvapi! {
    pub type GPU_LpwrPgislandGetSupportFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_LPWR_PGISLAND_GET_SUPPORT) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_LpwrPgislandGetSupport` (ID `0x2daecab7`; family `Lpwr`).
    ///
    /// 621.40 QI handler `0x1802511D0` accepts exactly version stamp `0x10108`
    /// at `pParams + 0` (`version_stamp` gate; any mismatch returns
    /// `0xfffffff7`, i.e. `-9 NVAPI_INCOMPATIBLE_STRUCT_VERSION`). Typed
    /// parameter struct: [`NV_GPU_LPWR_PGISLAND_GET_SUPPORT_V1`] (264 B, `0x108`; default alias
    /// [`NV_GPU_LPWR_PGISLAND_GET_SUPPORT`]) with proven `version` at +0 and an opaque, undecoded
    /// payload (260 B).
    ///
    /// Payload/layout note: The dword check at `+0x104` against `8` is
    /// payload array-count validation, not a version stamp; payload semantics
    /// are undecoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_LpwrPgislandGetSupport;
}

/// Accepted V1 stamp for `NvAPI_GPU_LpwrPsiCrossoverCurrrentSet` (`0x1002C`; struct size 44 B = `0x2C`).
pub const NV_GPU_LPWR_PSI_CROSSOVER_CURRRENT_SET_V1_STAMP: u32 = 0x1002C;

nvstruct! {
    /// Typed parameter struct for `NvAPI_GPU_LpwrPsiCrossoverCurrrentSet` V1 (621.40 handler `0x180251640`).
    ///
    /// Proven header: `version` (`NvVersion`) at +0 must equal [`NV_GPU_LPWR_PSI_CROSSOVER_CURRRENT_SET_V1_STAMP`]
    /// (`0x1002C`, 44 B = `0x2C`). Bytes `+0x04..+0x2C` are an
    /// opaque, not-fully-decoded payload.
    pub struct NV_GPU_LPWR_PSI_CROSSOVER_CURRRENT_SET_V1 {
        /// Handler-checked version/stamp dword at +0.
        pub version: NvVersion,
        /// Opaque payload covering struct bytes +0x04..+0x2C; semantics undecoded.
        pub payload: Padding<[u8; 0x28]>,
    }
}

nvversion! { @=NV_GPU_LPWR_PSI_CROSSOVER_CURRRENT_SET NV_GPU_LPWR_PSI_CROSSOVER_CURRRENT_SET_V1(1) = 0x2C }

nvapi! {
    pub type GPU_LpwrPsiCrossoverCurrrentSetFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_LPWR_PSI_CROSSOVER_CURRRENT_SET) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_LpwrPsiCrossoverCurrrentSet` (ID `0xe0a5f984`; family `Lpwr`).
    ///
    /// 621.40 QI handler `0x180251640` accepts exactly version stamp `0x1002C`
    /// at `pParams + 0` (`version_stamp` gate; any mismatch returns
    /// `0xfffffff7`, i.e. `-9 NVAPI_INCOMPATIBLE_STRUCT_VERSION`). Typed
    /// parameter struct: [`NV_GPU_LPWR_PSI_CROSSOVER_CURRRENT_SET_V1`] (44 B, `0x2C`; default alias
    /// [`NV_GPU_LPWR_PSI_CROSSOVER_CURRRENT_SET`]) with proven `version` at +0 and an opaque, undecoded
    /// payload (40 B).
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_LpwrPsiCrossoverCurrrentSet;
}

/// Accepted V1 stamp for `NvAPI_GPU_LpwrPsiEnableSet` (`0x1000C`; struct size 12 B = `0xC`).
pub const NV_GPU_LPWR_PSI_ENABLE_SET_V1_STAMP: u32 = 0x1000C;

nvstruct! {
    /// Typed parameter struct for `NvAPI_GPU_LpwrPsiEnableSet` V1 (621.40 handler `0x180251B70`).
    ///
    /// Proven header: `version` (`NvVersion`) at +0 must equal [`NV_GPU_LPWR_PSI_ENABLE_SET_V1_STAMP`]
    /// (`0x1000C`, 12 B = `0xC`). Bytes `+0x04..+0xC` are an
    /// opaque, not-fully-decoded payload.
    pub struct NV_GPU_LPWR_PSI_ENABLE_SET_V1 {
        /// Handler-checked version/stamp dword at +0.
        pub version: NvVersion,
        /// Opaque payload covering struct bytes +0x04..+0xC; semantics undecoded.
        pub payload: Padding<[u8; 0x8]>,
    }
}

nvversion! { @=NV_GPU_LPWR_PSI_ENABLE_SET NV_GPU_LPWR_PSI_ENABLE_SET_V1(1) = 0xC }

nvapi! {
    pub type GPU_LpwrPsiEnableSetFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_LPWR_PSI_ENABLE_SET) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_LpwrPsiEnableSet` (ID `0x7661a544`; family `Lpwr`).
    ///
    /// 621.40 QI handler `0x180251B70` accepts exactly version stamp `0x1000C`
    /// at `pParams + 0` (`version_stamp` gate; any mismatch returns
    /// `0xfffffff7`, i.e. `-9 NVAPI_INCOMPATIBLE_STRUCT_VERSION`). Typed
    /// parameter struct: [`NV_GPU_LPWR_PSI_ENABLE_SET_V1`] (12 B, `0xC`; default alias
    /// [`NV_GPU_LPWR_PSI_ENABLE_SET`]) with proven `version` at +0 and an opaque, undecoded
    /// payload (8 B).
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_LpwrPsiEnableSet;
}

/// Accepted V1 stamp for `NvAPI_GPU_LpwrPsiGetStatistics` (`0x1008C`; struct size 140 B = `0x8C`).
pub const NV_GPU_LPWR_PSI_GET_STATISTICS_V1_STAMP: u32 = 0x1008C;

nvstruct! {
    /// Typed parameter struct for `NvAPI_GPU_LpwrPsiGetStatistics` V1 (621.40 handler `0x180251F80`).
    ///
    /// Proven header: `version` (`NvVersion`) at +0 must equal [`NV_GPU_LPWR_PSI_GET_STATISTICS_V1_STAMP`]
    /// (`0x1008C`, 140 B = `0x8C`). Bytes `+0x04..+0x8C` are an
    /// opaque, not-fully-decoded payload.
    pub struct NV_GPU_LPWR_PSI_GET_STATISTICS_V1 {
        /// Handler-checked version/stamp dword at +0.
        pub version: NvVersion,
        /// Opaque payload covering struct bytes +0x04..+0x8C; semantics undecoded.
        pub payload: Padding<[u8; 0x88]>,
    }
}

nvversion! { @=NV_GPU_LPWR_PSI_GET_STATISTICS NV_GPU_LPWR_PSI_GET_STATISTICS_V1(1) = 0x8C }

nvapi! {
    pub type GPU_LpwrPsiGetStatisticsFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_LPWR_PSI_GET_STATISTICS) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_LpwrPsiGetStatistics` (ID `0x5726c144`; family `Lpwr`).
    ///
    /// 621.40 QI handler `0x180251F80` accepts exactly version stamp `0x1008C`
    /// at `pParams + 0` (`version_stamp` gate; any mismatch returns
    /// `0xfffffff7`, i.e. `-9 NVAPI_INCOMPATIBLE_STRUCT_VERSION`). Typed
    /// parameter struct: [`NV_GPU_LPWR_PSI_GET_STATISTICS_V1`] (140 B, `0x8C`; default alias
    /// [`NV_GPU_LPWR_PSI_GET_STATISTICS`]) with proven `version` at +0 and an opaque, undecoded
    /// payload (136 B).
    ///
    /// Payload/layout note: The dword check at `+0x88` against `0` happens
    /// before the stamp gate and is a payload field check; payload semantics
    /// are undecoded.
    ///
    /// Reference comments:
    /// `NvAPI_GPU_LpwrPsiGetStatistics` — GPUHandle::pollPsiGr/pollPsiMs - PSI residency statistics
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_LpwrPsiGetStatistics;
}

/// Accepted V1 stamp for `NvAPI_GPU_LpwrPsiGetSupport` (`0x1001C`; struct size 28 B = `0x1C`).
pub const NV_GPU_LPWR_PSI_GET_SUPPORT_V1_STAMP: u32 = 0x1001C;

nvstruct! {
    /// Typed parameter struct for `NvAPI_GPU_LpwrPsiGetSupport` V1 (621.40 handler `0x180252690`).
    ///
    /// Proven header: `version` (`NvVersion`) at +0 must equal [`NV_GPU_LPWR_PSI_GET_SUPPORT_V1_STAMP`]
    /// (`0x1001C`, 28 B = `0x1C`). Bytes `+0x04..+0x1C` are an
    /// opaque, not-fully-decoded payload.
    pub struct NV_GPU_LPWR_PSI_GET_SUPPORT_V1 {
        /// Handler-checked version/stamp dword at +0.
        pub version: NvVersion,
        /// Opaque payload covering struct bytes +0x04..+0x1C; semantics undecoded.
        pub payload: Padding<[u8; 0x18]>,
    }
}

nvversion! { @=NV_GPU_LPWR_PSI_GET_SUPPORT NV_GPU_LPWR_PSI_GET_SUPPORT_V1(1) = 0x1C }

nvapi! {
    pub type GPU_LpwrPsiGetSupportFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_LPWR_PSI_GET_SUPPORT) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_LpwrPsiGetSupport` (ID `0x41b2ca9a`; family `Lpwr`).
    ///
    /// 621.40 QI handler `0x180252690` accepts exactly version stamp `0x1001C`
    /// at `pParams + 0` (`version_stamp` gate; any mismatch returns
    /// `0xfffffff7`, i.e. `-9 NVAPI_INCOMPATIBLE_STRUCT_VERSION`). Typed
    /// parameter struct: [`NV_GPU_LPWR_PSI_GET_SUPPORT_V1`] (28 B, `0x1C`; default alias
    /// [`NV_GPU_LPWR_PSI_GET_SUPPORT`]) with proven `version` at +0 and an opaque, undecoded
    /// payload (24 B).
    ///
    /// Reference comments:
    /// `NvAPI_GPU_LpwrPsiGetSupport` — GPUHandle::pollPsiGr/pollPsiMs - PSI power-saving-idle support info
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_LpwrPsiGetSupport;
}

/// Accepted V1 stamp for `NvAPI_GPU_LpwrPsiResetStats` (`0x1000C`; struct size 12 B = `0xC`).
pub const NV_GPU_LPWR_PSI_RESET_STATS_V1_STAMP: u32 = 0x1000C;

nvstruct! {
    /// Typed parameter struct for `NvAPI_GPU_LpwrPsiResetStats` V1 (621.40 handler `0x180252AD0`).
    ///
    /// Proven header: `version` (`NvVersion`) at +0 must equal [`NV_GPU_LPWR_PSI_RESET_STATS_V1_STAMP`]
    /// (`0x1000C`, 12 B = `0xC`). Bytes `+0x04..+0xC` are an
    /// opaque, not-fully-decoded payload.
    pub struct NV_GPU_LPWR_PSI_RESET_STATS_V1 {
        /// Handler-checked version/stamp dword at +0.
        pub version: NvVersion,
        /// Opaque payload covering struct bytes +0x04..+0xC; semantics undecoded.
        pub payload: Padding<[u8; 0x8]>,
    }
}

nvversion! { @=NV_GPU_LPWR_PSI_RESET_STATS NV_GPU_LPWR_PSI_RESET_STATS_V1(1) = 0xC }

nvapi! {
    pub type GPU_LpwrPsiResetStatsFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_LPWR_PSI_RESET_STATS) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_LpwrPsiResetStats` (ID `0xa408d0f8`; family `Lpwr`).
    ///
    /// 621.40 QI handler `0x180252AD0` accepts exactly version stamp `0x1000C`
    /// at `pParams + 0` (`version_stamp` gate; any mismatch returns
    /// `0xfffffff7`, i.e. `-9 NVAPI_INCOMPATIBLE_STRUCT_VERSION`). Typed
    /// parameter struct: [`NV_GPU_LPWR_PSI_RESET_STATS_V1`] (12 B, `0xC`; default alias
    /// [`NV_GPU_LPWR_PSI_RESET_STATS`]) with proven `version` at +0 and an opaque, undecoded
    /// payload (8 B).
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_LpwrPsiResetStats;
}

/// Accepted V1 stamp for `NvAPI_GPU_LpwrRppgEnable` (`0x10024`; struct size 36 B = `0x24`).
pub const NV_GPU_LPWR_RPPG_ENABLE_V1_STAMP: u32 = 0x10024;

nvstruct! {
    /// Typed parameter struct for `NvAPI_GPU_LpwrRppgEnable` V1 (621.40 handler `0x180253300`).
    ///
    /// Proven header: `version` (`NvVersion`) at +0 must equal [`NV_GPU_LPWR_RPPG_ENABLE_V1_STAMP`]
    /// (`0x10024`, 36 B = `0x24`). Bytes `+0x04..+0x24` are an
    /// opaque, not-fully-decoded payload.
    pub struct NV_GPU_LPWR_RPPG_ENABLE_V1 {
        /// Handler-checked version/stamp dword at +0.
        pub version: NvVersion,
        /// Opaque payload covering struct bytes +0x04..+0x24; semantics undecoded.
        pub payload: Padding<[u8; 0x20]>,
    }
}

nvversion! { @=NV_GPU_LPWR_RPPG_ENABLE NV_GPU_LPWR_RPPG_ENABLE_V1(1) = 0x24 }

nvapi! {
    pub type GPU_LpwrRppgEnableFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_LPWR_RPPG_ENABLE) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_LpwrRppgEnable` (ID `0x0d723474`; family `Lpwr`).
    ///
    /// 621.40 QI handler `0x180253300` accepts exactly version stamp `0x10024`
    /// at `pParams + 0` (`version_stamp` gate; any mismatch returns
    /// `0xfffffff7`, i.e. `-9 NVAPI_INCOMPATIBLE_STRUCT_VERSION`). Typed
    /// parameter struct: [`NV_GPU_LPWR_RPPG_ENABLE_V1`] (36 B, `0x24`; default alias
    /// [`NV_GPU_LPWR_RPPG_ENABLE`]) with proven `version` at +0 and an opaque, undecoded
    /// payload (32 B).
    ///
    /// Payload/layout note: The dword check at `+0x1c` against `6` is a
    /// payload field check, not a version stamp; payload semantics are
    /// undecoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_LpwrRppgEnable;
}

/// Accepted V1 stamp for `NvAPI_GPU_LpwrRppgGetStatistics` (`0x10024`; struct size 36 B = `0x24`).
pub const NV_GPU_LPWR_RPPG_GET_STATISTICS_V1_STAMP: u32 = 0x10024;

nvstruct! {
    /// Typed parameter struct for `NvAPI_GPU_LpwrRppgGetStatistics` V1 (621.40 handler `0x180253780`).
    ///
    /// Proven header: `version` (`NvVersion`) at +0 must equal [`NV_GPU_LPWR_RPPG_GET_STATISTICS_V1_STAMP`]
    /// (`0x10024`, 36 B = `0x24`). Bytes `+0x04..+0x24` are an
    /// opaque, not-fully-decoded payload.
    pub struct NV_GPU_LPWR_RPPG_GET_STATISTICS_V1 {
        /// Handler-checked version/stamp dword at +0.
        pub version: NvVersion,
        /// Opaque payload covering struct bytes +0x04..+0x24; semantics undecoded.
        pub payload: Padding<[u8; 0x20]>,
    }
}

nvversion! { @=NV_GPU_LPWR_RPPG_GET_STATISTICS NV_GPU_LPWR_RPPG_GET_STATISTICS_V1(1) = 0x24 }

nvapi! {
    pub type GPU_LpwrRppgGetStatisticsFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_LPWR_RPPG_GET_STATISTICS) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_LpwrRppgGetStatistics` (ID `0xa4e81b74`; family `Lpwr`).
    ///
    /// 621.40 QI handler `0x180253780` accepts exactly version stamp `0x10024`
    /// at `pParams + 0` (`version_stamp` gate; any mismatch returns
    /// `0xfffffff7`, i.e. `-9 NVAPI_INCOMPATIBLE_STRUCT_VERSION`). Typed
    /// parameter struct: [`NV_GPU_LPWR_RPPG_GET_STATISTICS_V1`] (36 B, `0x24`; default alias
    /// [`NV_GPU_LPWR_RPPG_GET_STATISTICS`]) with proven `version` at +0 and an opaque, undecoded
    /// payload (32 B).
    ///
    /// Reference comments:
    /// `NvAPI_GPU_LpwrRppgGetStatistics` — GPUHandle::pollRppgMs - RPPG residency statistics
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_LpwrRppgGetStatistics;
}

/// Accepted V1 stamp for `NvAPI_GPU_LpwrRppgGetSupport` (`0x10018`; struct size 24 B = `0x18`).
pub const NV_GPU_LPWR_RPPG_GET_SUPPORT_V1_STAMP: u32 = 0x10018;

nvstruct! {
    /// Typed parameter struct for `NvAPI_GPU_LpwrRppgGetSupport` V1 (621.40 handler `0x180253B80`).
    ///
    /// Proven header: `version` (`NvVersion`) at +0 must equal [`NV_GPU_LPWR_RPPG_GET_SUPPORT_V1_STAMP`]
    /// (`0x10018`, 24 B = `0x18`). Bytes `+0x04..+0x18` are an
    /// opaque, not-fully-decoded payload.
    pub struct NV_GPU_LPWR_RPPG_GET_SUPPORT_V1 {
        /// Handler-checked version/stamp dword at +0.
        pub version: NvVersion,
        /// Opaque payload covering struct bytes +0x04..+0x18; semantics undecoded.
        pub payload: Padding<[u8; 0x14]>,
    }
}

nvversion! { @=NV_GPU_LPWR_RPPG_GET_SUPPORT NV_GPU_LPWR_RPPG_GET_SUPPORT_V1(1) = 0x18 }

nvapi! {
    pub type GPU_LpwrRppgGetSupportFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_LPWR_RPPG_GET_SUPPORT) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_LpwrRppgGetSupport` (ID `0xe65c75b2`; family `Lpwr`).
    ///
    /// 621.40 QI handler `0x180253B80` accepts exactly version stamp `0x10018`
    /// at `pParams + 0` (`version_stamp` gate; any mismatch returns
    /// `0xfffffff7`, i.e. `-9 NVAPI_INCOMPATIBLE_STRUCT_VERSION`). Typed
    /// parameter struct: [`NV_GPU_LPWR_RPPG_GET_SUPPORT_V1`] (24 B, `0x18`; default alias
    /// [`NV_GPU_LPWR_RPPG_GET_SUPPORT`]) with proven `version` at +0 and an opaque, undecoded
    /// payload (20 B).
    ///
    /// Reference comments:
    /// `NvAPI_GPU_LpwrRppgGetSupport` — GPUHandle::pollRppgMs - RPPG (SRAM low-power) support status
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_LpwrRppgGetSupport;
}

/// Accepted V1 stamp for `NvAPI_GPU_LpwrRppgResetStats` (`0x10020`; struct size 32 B = `0x20`).
pub const NV_GPU_LPWR_RPPG_RESET_STATS_V1_STAMP: u32 = 0x10020;

nvstruct! {
    /// Typed parameter struct for `NvAPI_GPU_LpwrRppgResetStats` V1 (621.40 handler `0x180253F80`).
    ///
    /// Proven header: `version` (`NvVersion`) at +0 must equal [`NV_GPU_LPWR_RPPG_RESET_STATS_V1_STAMP`]
    /// (`0x10020`, 32 B = `0x20`). Bytes `+0x04..+0x20` are an
    /// opaque, not-fully-decoded payload.
    pub struct NV_GPU_LPWR_RPPG_RESET_STATS_V1 {
        /// Handler-checked version/stamp dword at +0.
        pub version: NvVersion,
        /// Opaque payload covering struct bytes +0x04..+0x20; semantics undecoded.
        pub payload: Padding<[u8; 0x1C]>,
    }
}

nvversion! { @=NV_GPU_LPWR_RPPG_RESET_STATS NV_GPU_LPWR_RPPG_RESET_STATS_V1(1) = 0x20 }

nvapi! {
    pub type GPU_LpwrRppgResetStatsFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_LPWR_RPPG_RESET_STATS) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_LpwrRppgResetStats` (ID `0x03e66fd0`; family `Lpwr`).
    ///
    /// 621.40 QI handler `0x180253F80` accepts exactly version stamp `0x10020`
    /// at `pParams + 0` (`version_stamp` gate; any mismatch returns
    /// `0xfffffff7`, i.e. `-9 NVAPI_INCOMPATIBLE_STRUCT_VERSION`). Typed
    /// parameter struct: [`NV_GPU_LPWR_RPPG_RESET_STATS_V1`] (32 B, `0x20`; default alias
    /// [`NV_GPU_LPWR_RPPG_RESET_STATS`]) with proven `version` at +0 and an opaque, undecoded
    /// payload (28 B).
    ///
    /// Payload/layout note: The dword check at `+0x1c` against `6` is a
    /// payload field check; payload semantics are undecoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_LpwrRppgResetStats;
}

/// Accepted V1 stamp for `NvAPI_GPU_LpwrSetMode` (`0x1000C`; struct size 12 B = `0xC`).
pub const NV_GPU_LPWR_SET_MODE_V1_STAMP: u32 = 0x1000C;

nvstruct! {
    /// Typed parameter struct for `NvAPI_GPU_LpwrSetMode` V1 (621.40 handler `0x1802558B0`).
    ///
    /// Proven header: `version` (`NvVersion`) at +0 must equal [`NV_GPU_LPWR_SET_MODE_V1_STAMP`]
    /// (`0x1000C`, 12 B = `0xC`). Bytes `+0x04..+0xC` are an
    /// opaque, not-fully-decoded payload.
    pub struct NV_GPU_LPWR_SET_MODE_V1 {
        /// Handler-checked version/stamp dword at +0.
        pub version: NvVersion,
        /// Opaque payload covering struct bytes +0x04..+0xC; semantics undecoded.
        pub payload: Padding<[u8; 0x8]>,
    }
}

nvversion! { @=NV_GPU_LPWR_SET_MODE NV_GPU_LPWR_SET_MODE_V1(1) = 0xC }

nvapi! {
    pub type GPU_LpwrSetModeFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_LPWR_SET_MODE) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_LpwrSetMode` (ID `0x60f0b2dc`; family `Lpwr`).
    ///
    /// 621.40 QI handler `0x1802558B0` accepts exactly version stamp `0x1000C`
    /// at `pParams + 0` (`version_stamp` gate; any mismatch returns
    /// `0xfffffff7`, i.e. `-9 NVAPI_INCOMPATIBLE_STRUCT_VERSION`). Typed
    /// parameter struct: [`NV_GPU_LPWR_SET_MODE_V1`] (12 B, `0xC`; default alias
    /// [`NV_GPU_LPWR_SET_MODE`]) with proven `version` at +0 and an opaque, undecoded
    /// payload (8 B).
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_LpwrSetMode;
}

/// Accepted V1 stamp for `NvAPI_GPU_LpwrTestStart` (`0x1000C`; struct size 12 B = `0xC`).
pub const NV_GPU_LPWR_TEST_START_V1_STAMP: u32 = 0x1000C;

nvstruct! {
    /// Typed parameter struct for `NvAPI_GPU_LpwrTestStart` V1 (621.40 handler `0x180255C90`).
    ///
    /// Proven header: `version` (`NvVersion`) at +0 must equal [`NV_GPU_LPWR_TEST_START_V1_STAMP`]
    /// (`0x1000C`, 12 B = `0xC`). Bytes `+0x04..+0xC` are an
    /// opaque, not-fully-decoded payload.
    pub struct NV_GPU_LPWR_TEST_START_V1 {
        /// Handler-checked version/stamp dword at +0.
        pub version: NvVersion,
        /// Opaque payload covering struct bytes +0x04..+0xC; semantics undecoded.
        pub payload: Padding<[u8; 0x8]>,
    }
}

nvversion! { @=NV_GPU_LPWR_TEST_START NV_GPU_LPWR_TEST_START_V1(1) = 0xC }

nvapi! {
    pub type GPU_LpwrTestStartFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_LPWR_TEST_START) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_LpwrTestStart` (ID `0xb56c50ff`; family `Lpwr`).
    ///
    /// 621.40 QI handler `0x180255C90` accepts exactly version stamp `0x1000C`
    /// at `pParams + 0` (`version_stamp` gate; any mismatch returns
    /// `0xfffffff7`, i.e. `-9 NVAPI_INCOMPATIBLE_STRUCT_VERSION`). Typed
    /// parameter struct: [`NV_GPU_LPWR_TEST_START_V1`] (12 B, `0xC`; default alias
    /// [`NV_GPU_LPWR_TEST_START`]) with proven `version` at +0 and an opaque, undecoded
    /// payload (8 B).
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_LpwrTestStart;
}

/// Accepted V1 stamp for `NvAPI_GPU_LpwrTestStop` (`0x1000C`; struct size 12 B = `0xC`).
pub const NV_GPU_LPWR_TEST_STOP_V1_STAMP: u32 = 0x1000C;

nvstruct! {
    /// Typed parameter struct for `NvAPI_GPU_LpwrTestStop` V1 (621.40 handler `0x1802560D0`).
    ///
    /// Proven header: `version` (`NvVersion`) at +0 must equal [`NV_GPU_LPWR_TEST_STOP_V1_STAMP`]
    /// (`0x1000C`, 12 B = `0xC`). Bytes `+0x04..+0xC` are an
    /// opaque, not-fully-decoded payload.
    pub struct NV_GPU_LPWR_TEST_STOP_V1 {
        /// Handler-checked version/stamp dword at +0.
        pub version: NvVersion,
        /// Opaque payload covering struct bytes +0x04..+0xC; semantics undecoded.
        pub payload: Padding<[u8; 0x8]>,
    }
}

nvversion! { @=NV_GPU_LPWR_TEST_STOP NV_GPU_LPWR_TEST_STOP_V1(1) = 0xC }

nvapi! {
    pub type GPU_LpwrTestStopFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_LPWR_TEST_STOP) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_LpwrTestStop` (ID `0xeda9abca`; family `Lpwr`).
    ///
    /// 621.40 QI handler `0x1802560D0` accepts exactly version stamp `0x1000C`
    /// at `pParams + 0` (`version_stamp` gate; any mismatch returns
    /// `0xfffffff7`, i.e. `-9 NVAPI_INCOMPATIBLE_STRUCT_VERSION`). Typed
    /// parameter struct: [`NV_GPU_LPWR_TEST_STOP_V1`] (12 B, `0xC`; default alias
    /// [`NV_GPU_LPWR_TEST_STOP`]) with proven `version` at +0 and an opaque, undecoded
    /// payload (8 B).
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_LpwrTestStop;
}

/// Accepted V1 stamp for `NvAPI_GPU_LpwrToggleWakeupType` (`0x10024`; struct size 36 B = `0x24`).
pub const NV_GPU_LPWR_TOGGLE_WAKEUP_TYPE_V1_STAMP: u32 = 0x10024;

nvstruct! {
    /// Typed parameter struct for `NvAPI_GPU_LpwrToggleWakeupType` V1 (621.40 handler `0x180256510`).
    ///
    /// Proven header: `version` (`NvVersion`) at +0 must equal [`NV_GPU_LPWR_TOGGLE_WAKEUP_TYPE_V1_STAMP`]
    /// (`0x10024`, 36 B = `0x24`). Bytes `+0x04..+0x24` are an
    /// opaque, not-fully-decoded payload.
    pub struct NV_GPU_LPWR_TOGGLE_WAKEUP_TYPE_V1 {
        /// Handler-checked version/stamp dword at +0.
        pub version: NvVersion,
        /// Opaque payload covering struct bytes +0x04..+0x24; semantics undecoded.
        pub payload: Padding<[u8; 0x20]>,
    }
}

nvversion! { @=NV_GPU_LPWR_TOGGLE_WAKEUP_TYPE NV_GPU_LPWR_TOGGLE_WAKEUP_TYPE_V1(1) = 0x24 }

nvapi! {
    pub type GPU_LpwrToggleWakeupTypeFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_LPWR_TOGGLE_WAKEUP_TYPE) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_LpwrToggleWakeupType` (ID `0xde6902c1`; family `Lpwr`).
    ///
    /// 621.40 QI handler `0x180256510` accepts exactly version stamp `0x10024`
    /// at `pParams + 0` (`version_stamp` gate; any mismatch returns
    /// `0xfffffff7`, i.e. `-9 NVAPI_INCOMPATIBLE_STRUCT_VERSION`). Typed
    /// parameter struct: [`NV_GPU_LPWR_TOGGLE_WAKEUP_TYPE_V1`] (36 B, `0x24`; default alias
    /// [`NV_GPU_LPWR_TOGGLE_WAKEUP_TYPE`]) with proven `version` at +0 and an opaque, undecoded
    /// payload (32 B).
    ///
    /// Payload/layout note: The dword check at `+0x1c` against `6` is a
    /// payload field check; payload semantics are undecoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_LpwrToggleWakeupType;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::nvapi::{NvVersion, StructVersion};
    use core::mem::{offset_of, size_of};

    fn assert_stamp(version: NvVersion, stamp: u32) {
        assert_eq!(version, NvVersion::with_version(stamp));
        assert_eq!(version.data, stamp);
    }

    macro_rules! check_single {
        ($alias:ty, $v1:ty, $size:expr, $stamp_const:expr, $stamp:expr $(,)?) => {{
            assert_eq!($stamp_const, $stamp);
            assert_eq!(NvVersion::new($size, 1).data, $stamp);
            assert_eq!(size_of::<$alias>(), $size);
            assert_eq!(size_of::<$v1>(), $size);
            assert_eq!(offset_of!($alias, version), 0);
            assert_eq!(offset_of!($alias, payload), 4);
            assert_eq!(offset_of!($v1, version), 0);
            assert_eq!(offset_of!($v1, payload), 4);
            assert_eq!(
                <$v1 as StructVersion<1>>::NVAPI_VERSION,
                NvVersion::with_version($stamp)
            );
            assert_stamp(<$alias as Default>::default().version, $stamp);
            assert_stamp(<$v1 as Default>::default().version, $stamp);
        }};
    }

    macro_rules! check_tiered {
        ($alias:ty, $v1:ty, $v2:ty, $size1:expr, $size2:expr, $c1:expr, $c2:expr, $s1:expr, $s2:expr $(,)?) => {{
            assert_eq!($c1, $s1);
            assert_eq!($c2, $s2);
            assert_eq!(NvVersion::new($size1, 1).data, $s1);
            assert_eq!(NvVersion::new($size2, 2).data, $s2);
            assert_eq!(size_of::<$v1>(), $size1);
            assert_eq!(size_of::<$v2>(), $size2);
            assert_eq!(size_of::<$alias>(), $size2);
            assert_eq!(offset_of!($v1, version), 0);
            assert_eq!(offset_of!($v1, payload), 4);
            assert_eq!(offset_of!($v2, version), 0);
            assert_eq!(offset_of!($v2, payload), 4);
            assert_eq!(offset_of!($alias, version), 0);
            assert_eq!(offset_of!($alias, payload), 4);
            assert_eq!(
                <$v1 as StructVersion<1>>::NVAPI_VERSION,
                NvVersion::with_version($s1)
            );
            assert_eq!(
                <$v2 as StructVersion<2>>::NVAPI_VERSION,
                NvVersion::with_version($s2)
            );
            assert_stamp(<$v1 as Default>::default().version, $s1);
            assert_stamp(<$v2 as Default>::default().version, $s2);
            assert_stamp(<$alias as Default>::default().version, $s2);
        }};
    }

    #[test]
    fn single_tier_structs_pin_sizes_offsets_constants_and_defaults() {
        check_single!(
            NV_GPU_LPWR_AP_GET_ENABLE,
            NV_GPU_LPWR_AP_GET_ENABLE_V1,
            12,
            NV_GPU_LPWR_AP_GET_ENABLE_V1_STAMP,
            0x1000C
        );
        check_single!(
            NV_GPU_LPWR_AP_GET_STATISTICS,
            NV_GPU_LPWR_AP_GET_STATISTICS_V1,
            192,
            NV_GPU_LPWR_AP_GET_STATISTICS_V1_STAMP,
            0x100C0
        );
        check_single!(
            NV_GPU_LPWR_AP_GET_SUPPORT,
            NV_GPU_LPWR_AP_GET_SUPPORT_V1,
            28,
            NV_GPU_LPWR_AP_GET_SUPPORT_V1_STAMP,
            0x1001C
        );
        check_single!(
            NV_GPU_LPWR_AP_SET_ENABLE,
            NV_GPU_LPWR_AP_SET_ENABLE_V1,
            12,
            NV_GPU_LPWR_AP_SET_ENABLE_V1_STAMP,
            0x1000C
        );
        check_single!(
            NV_GPU_LPWR_CACHE_ENABLE,
            NV_GPU_LPWR_CACHE_ENABLE_V1,
            16,
            NV_GPU_LPWR_CACHE_ENABLE_V1_STAMP,
            0x10010
        );
        check_single!(
            NV_GPU_LPWR_CACHE_GET_STATUS,
            NV_GPU_LPWR_CACHE_GET_STATUS_V1,
            16,
            NV_GPU_LPWR_CACHE_GET_STATUS_V1_STAMP,
            0x10010
        );
        check_single!(
            NV_GPU_LPWR_DIDLE_GET_SUPPORT,
            NV_GPU_LPWR_DIDLE_GET_SUPPORT_V1,
            296,
            NV_GPU_LPWR_DIDLE_GET_SUPPORT_V1_STAMP,
            0x10128
        );
        check_single!(
            NV_GPU_LPWR_GET_MODE_SUPPORT_MASK,
            NV_GPU_LPWR_GET_MODE_SUPPORT_MASK_V1,
            12,
            NV_GPU_LPWR_GET_MODE_SUPPORT_MASK_V1_STAMP,
            0x1000C
        );
        check_single!(
            NV_GPU_LPWR_PEX_FEATURE_ENABLE_SET,
            NV_GPU_LPWR_PEX_FEATURE_ENABLE_SET_V1,
            36,
            NV_GPU_LPWR_PEX_FEATURE_ENABLE_SET_V1_STAMP,
            0x10024
        );
        check_single!(
            NV_GPU_LPWR_PEX_GET_ENABLE_STATUS,
            NV_GPU_LPWR_PEX_GET_ENABLE_STATUS_V1,
            12,
            NV_GPU_LPWR_PEX_GET_ENABLE_STATUS_V1_STAMP,
            0x1000C
        );
        check_single!(
            NV_GPU_LPWR_PEX_GET_STATISTICS,
            NV_GPU_LPWR_PEX_GET_STATISTICS_V1,
            32,
            NV_GPU_LPWR_PEX_GET_STATISTICS_V1_STAMP,
            0x10020
        );
        check_single!(
            NV_GPU_LPWR_PEX_GET_SUPPORT,
            NV_GPU_LPWR_PEX_GET_SUPPORT_V1,
            16,
            NV_GPU_LPWR_PEX_GET_SUPPORT_V1_STAMP,
            0x10010
        );
        check_single!(
            NV_GPU_LPWR_PEX_RESET_STATS,
            NV_GPU_LPWR_PEX_RESET_STATS_V1,
            32,
            NV_GPU_LPWR_PEX_RESET_STATS_V1_STAMP,
            0x10020
        );
        check_single!(
            NV_GPU_LPWR_PG_ENABLE,
            NV_GPU_LPWR_PG_ENABLE_V1,
            296,
            NV_GPU_LPWR_PG_ENABLE_V1_STAMP,
            0x10128
        );
        check_single!(
            NV_GPU_LPWR_PG_GET_ENABLE,
            NV_GPU_LPWR_PG_GET_ENABLE_V1,
            12,
            NV_GPU_LPWR_PG_GET_ENABLE_V1_STAMP,
            0x1000C
        );
        check_single!(
            NV_GPU_LPWR_PG_GET_STATISTICS,
            NV_GPU_LPWR_PG_GET_STATISTICS_V1,
            68,
            NV_GPU_LPWR_PG_GET_STATISTICS_V1_STAMP,
            0x10044
        );
        check_single!(
            NV_GPU_LPWR_PG_GET_STATISTICS_EXT,
            NV_GPU_LPWR_PG_GET_STATISTICS_EXT_V1,
            44,
            NV_GPU_LPWR_PG_GET_STATISTICS_EXT_V1_STAMP,
            0x1002C
        );
        check_single!(
            NV_GPU_LPWR_PG_GET_SUB_FEATURE_MASK,
            NV_GPU_LPWR_PG_GET_SUB_FEATURE_MASK_V1,
            28,
            NV_GPU_LPWR_PG_GET_SUB_FEATURE_MASK_V1_STAMP,
            0x1001C
        );
        check_single!(
            NV_GPU_LPWR_PG_GET_SUPPORT,
            NV_GPU_LPWR_PG_GET_SUPPORT_V1,
            28,
            NV_GPU_LPWR_PG_GET_SUPPORT_V1_STAMP,
            0x1001C
        );
        check_single!(
            NV_GPU_LPWR_PG_GET_SUPPORT_EXT,
            NV_GPU_LPWR_PG_GET_SUPPORT_EXT_V1,
            16,
            NV_GPU_LPWR_PG_GET_SUPPORT_EXT_V1_STAMP,
            0x10010
        );
        check_single!(
            NV_GPU_LPWR_PG_RESET_STATS,
            NV_GPU_LPWR_PG_RESET_STATS_V1,
            32,
            NV_GPU_LPWR_PG_RESET_STATS_V1_STAMP,
            0x10020
        );
        check_single!(
            NV_GPU_LPWR_PG_RESET_THRESHOLD,
            NV_GPU_LPWR_PG_RESET_THRESHOLD_V1,
            8,
            NV_GPU_LPWR_PG_RESET_THRESHOLD_V1_STAMP,
            0x10008
        );
        check_single!(
            NV_GPU_LPWR_PG_SET_MIN_THRESHOLD,
            NV_GPU_LPWR_PG_SET_MIN_THRESHOLD_V1,
            8,
            NV_GPU_LPWR_PG_SET_MIN_THRESHOLD_V1_STAMP,
            0x10008
        );
        check_single!(
            NV_GPU_LPWR_PG_SET_THRESHOLD,
            NV_GPU_LPWR_PG_SET_THRESHOLD_V1,
            16,
            NV_GPU_LPWR_PG_SET_THRESHOLD_V1_STAMP,
            0x10010
        );
        check_single!(
            NV_GPU_LPWR_PG_SUB_FEATURE_MASK_SET,
            NV_GPU_LPWR_PG_SUB_FEATURE_MASK_SET_V1,
            28,
            NV_GPU_LPWR_PG_SUB_FEATURE_MASK_SET_V1_STAMP,
            0x1001C
        );
        check_single!(
            NV_GPU_LPWR_PGISLAND_GET_STATISTICS,
            NV_GPU_LPWR_PGISLAND_GET_STATISTICS_V1,
            76,
            NV_GPU_LPWR_PGISLAND_GET_STATISTICS_V1_STAMP,
            0x1004C
        );
        check_single!(
            NV_GPU_LPWR_PGISLAND_GET_SUPPORT,
            NV_GPU_LPWR_PGISLAND_GET_SUPPORT_V1,
            264,
            NV_GPU_LPWR_PGISLAND_GET_SUPPORT_V1_STAMP,
            0x10108
        );
        check_single!(
            NV_GPU_LPWR_PSI_CROSSOVER_CURRRENT_SET,
            NV_GPU_LPWR_PSI_CROSSOVER_CURRRENT_SET_V1,
            44,
            NV_GPU_LPWR_PSI_CROSSOVER_CURRRENT_SET_V1_STAMP,
            0x1002C
        );
        check_single!(
            NV_GPU_LPWR_PSI_ENABLE_SET,
            NV_GPU_LPWR_PSI_ENABLE_SET_V1,
            12,
            NV_GPU_LPWR_PSI_ENABLE_SET_V1_STAMP,
            0x1000C
        );
        check_single!(
            NV_GPU_LPWR_PSI_GET_STATISTICS,
            NV_GPU_LPWR_PSI_GET_STATISTICS_V1,
            140,
            NV_GPU_LPWR_PSI_GET_STATISTICS_V1_STAMP,
            0x1008C
        );
        check_single!(
            NV_GPU_LPWR_PSI_GET_SUPPORT,
            NV_GPU_LPWR_PSI_GET_SUPPORT_V1,
            28,
            NV_GPU_LPWR_PSI_GET_SUPPORT_V1_STAMP,
            0x1001C
        );
        check_single!(
            NV_GPU_LPWR_PSI_RESET_STATS,
            NV_GPU_LPWR_PSI_RESET_STATS_V1,
            12,
            NV_GPU_LPWR_PSI_RESET_STATS_V1_STAMP,
            0x1000C
        );
        check_single!(
            NV_GPU_LPWR_RPPG_ENABLE,
            NV_GPU_LPWR_RPPG_ENABLE_V1,
            36,
            NV_GPU_LPWR_RPPG_ENABLE_V1_STAMP,
            0x10024
        );
        check_single!(
            NV_GPU_LPWR_RPPG_GET_STATISTICS,
            NV_GPU_LPWR_RPPG_GET_STATISTICS_V1,
            36,
            NV_GPU_LPWR_RPPG_GET_STATISTICS_V1_STAMP,
            0x10024
        );
        check_single!(
            NV_GPU_LPWR_RPPG_GET_SUPPORT,
            NV_GPU_LPWR_RPPG_GET_SUPPORT_V1,
            24,
            NV_GPU_LPWR_RPPG_GET_SUPPORT_V1_STAMP,
            0x10018
        );
        check_single!(
            NV_GPU_LPWR_RPPG_RESET_STATS,
            NV_GPU_LPWR_RPPG_RESET_STATS_V1,
            32,
            NV_GPU_LPWR_RPPG_RESET_STATS_V1_STAMP,
            0x10020
        );
        check_single!(
            NV_GPU_LPWR_SET_MODE,
            NV_GPU_LPWR_SET_MODE_V1,
            12,
            NV_GPU_LPWR_SET_MODE_V1_STAMP,
            0x1000C
        );
        check_single!(
            NV_GPU_LPWR_TEST_START,
            NV_GPU_LPWR_TEST_START_V1,
            12,
            NV_GPU_LPWR_TEST_START_V1_STAMP,
            0x1000C
        );
        check_single!(
            NV_GPU_LPWR_TEST_STOP,
            NV_GPU_LPWR_TEST_STOP_V1,
            12,
            NV_GPU_LPWR_TEST_STOP_V1_STAMP,
            0x1000C
        );
        check_single!(
            NV_GPU_LPWR_TOGGLE_WAKEUP_TYPE,
            NV_GPU_LPWR_TOGGLE_WAKEUP_TYPE_V1,
            36,
            NV_GPU_LPWR_TOGGLE_WAKEUP_TYPE_V1_STAMP,
            0x10024
        );
    }

    #[test]
    fn tiered_structs_pin_sizes_offsets_constants_and_defaults() {
        check_tiered!(
            NV_GPU_LPWR_CG_ENABLE_MASK_GET,
            NV_GPU_LPWR_CG_ENABLE_MASK_GET_V1,
            NV_GPU_LPWR_CG_ENABLE_MASK_GET_V2,
            20,
            36,
            NV_GPU_LPWR_CG_ENABLE_MASK_GET_V1_STAMP,
            NV_GPU_LPWR_CG_ENABLE_MASK_GET_V2_STAMP,
            0x10014,
            0x20024
        );
        check_tiered!(
            NV_GPU_LPWR_CG_ENABLE_SET,
            NV_GPU_LPWR_CG_ENABLE_SET_V1,
            NV_GPU_LPWR_CG_ENABLE_SET_V2,
            20,
            36,
            NV_GPU_LPWR_CG_ENABLE_SET_V1_STAMP,
            NV_GPU_LPWR_CG_ENABLE_SET_V2_STAMP,
            0x10014,
            0x20024
        );
        check_tiered!(
            NV_GPU_LPWR_CG_SUPPORT_GET,
            NV_GPU_LPWR_CG_SUPPORT_GET_V1,
            NV_GPU_LPWR_CG_SUPPORT_GET_V2,
            20,
            36,
            NV_GPU_LPWR_CG_SUPPORT_GET_V1_STAMP,
            NV_GPU_LPWR_CG_SUPPORT_GET_V2_STAMP,
            0x10014,
            0x20024
        );
        check_tiered!(
            NV_GPU_LPWR_GET_D3_HOT_CYCLES_INFO,
            NV_GPU_LPWR_GET_D3_HOT_CYCLES_INFO_V1,
            NV_GPU_LPWR_GET_D3_HOT_CYCLES_INFO_V2,
            16,
            52,
            NV_GPU_LPWR_GET_D3_HOT_CYCLES_INFO_V1_STAMP,
            NV_GPU_LPWR_GET_D3_HOT_CYCLES_INFO_V2_STAMP,
            0x10010,
            0x20034
        );
    }

    #[test]
    fn tiered_v1_and_v2_stamps_are_distinct() {
        assert_ne!(
            NV_GPU_LPWR_CG_ENABLE_MASK_GET_V1_STAMP,
            NV_GPU_LPWR_CG_ENABLE_MASK_GET_V2_STAMP
        );
        assert_ne!(
            NV_GPU_LPWR_CG_ENABLE_SET_V1_STAMP,
            NV_GPU_LPWR_CG_ENABLE_SET_V2_STAMP
        );
        assert_ne!(
            NV_GPU_LPWR_CG_SUPPORT_GET_V1_STAMP,
            NV_GPU_LPWR_CG_SUPPORT_GET_V2_STAMP
        );
        assert_ne!(
            NV_GPU_LPWR_GET_D3_HOT_CYCLES_INFO_V1_STAMP,
            NV_GPU_LPWR_GET_D3_HOT_CYCLES_INFO_V2_STAMP
        );
    }
}
