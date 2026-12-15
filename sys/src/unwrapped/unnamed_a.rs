//! Typed-wrapper implementation group split from `unwrapped.rs` during
//! the raw-version audit remediation batch. Each `nvapi!` block below
//! used to live in `unwrapped.rs`; the group file is owned by one
//! implementation agent so typed structs/stamps/tests can be added
//! without concurrent edits to `unwrapped.rs`.
//!
//! Group 1 (raw-version audit remediation): all 55 wrappers below are
//! `version_stamp` handlers proven on the 621.40 shim. Each parameter
//! struct carries the accepted `NvVersion` stamp at offset `0`; bytes not
//! decoded by the audit stay opaque payloads.

use crate::prelude_::*;

/// 621.40 QI handler `0x18042A570` accepted version stamp for `NvAPI_Unnamed_022A5282` V1
/// (`0x108` bytes total).
pub const NVAPI_UNNAMED_022A5282_V1_STAMP: u32 = 0x0001_0108;

nvstruct! {
    /// `NvAPI_Unnamed_022A5282` V1 parameter struct (`0x108` bytes).
    ///
    /// Only the version stamp at `+0` (`0x10108`) is proven; the
    /// `0x104`-byte payload is opaque and not decoded.
    pub struct NVAPI_UNNAMED_022A5282_V1 {
        /// Structure version/stamp; use
        /// [`NVAPI_UNNAMED_022A5282_V1_STAMP`] (`0x10108`).
        pub version: NvVersion,
        /// Opaque payload (`0x104` bytes); not decoded.
        pub payload: Array<[u8; 0x104]>,
    }
}

nvversion! { @=NVAPI_UNNAMED_022A5282 NVAPI_UNNAMED_022A5282_V1(1) = 0x108 }

nvapi! {
    pub type Unnamed_022A5282Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_022A5282) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_022A5282` (ID `0x022a5282`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x18042A570` gates on version stamp `0x10108`
    /// (`NVAPI_UNNAMED_022A5282_V1_STAMP`, V1, `0x108` bytes) at `+0`; other stamps are
    /// rejected. Layout confidence: header stamp and total size proven;
    /// payload beyond the stamp is opaque and not decoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_022A5282;
}

/// 621.40 QI handler `0x1802547E0` accepted version stamp for `NvAPI_Unnamed_049F7595` V1
/// (`0xC` bytes total).
pub const NVAPI_UNNAMED_049F7595_V1_STAMP: u32 = 0x0001_000C;

nvstruct! {
    /// `NvAPI_Unnamed_049F7595` V1 parameter struct (`0xC` bytes).
    ///
    /// Only the version stamp at `+0` (`0x1000C`) is proven; the
    /// `0x8`-byte payload is opaque and not decoded.
    pub struct NVAPI_UNNAMED_049F7595_V1 {
        /// Structure version/stamp; use
        /// [`NVAPI_UNNAMED_049F7595_V1_STAMP`] (`0x1000C`).
        pub version: NvVersion,
        /// Opaque payload (`0x8` bytes); not decoded.
        pub payload: Array<[u8; 0x8]>,
    }
}

nvversion! { @=NVAPI_UNNAMED_049F7595 NVAPI_UNNAMED_049F7595_V1(1) = 0xC }

nvapi! {
    pub type Unnamed_049F7595Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_049F7595) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_049F7595` (ID `0x049f7595`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x1802547E0` gates on version stamp `0x1000C`
    /// (`NVAPI_UNNAMED_049F7595_V1_STAMP`, V1, `0xC` bytes) at `+0`; other stamps are
    /// rejected. Layout confidence: header stamp and total size proven;
    /// payload beyond the stamp is opaque and not decoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_049F7595;
}

/// 621.40 QI handler `0x180213700` accepted V1 (legacy) version stamp.
pub const NVAPI_UNNAMED_0872690D_V1_STAMP: u32 = 0x0001_02CC;
/// 621.40 QI handler `0x180213700` accepted V2 (current) version stamp.
pub const NVAPI_UNNAMED_0872690D_V2_STAMP: u32 = 0x0002_0B4C;

nvstruct! {
    /// Opaque V1 record slot (`0x14` bytes) at `+0x4C + i*0x14`.
    pub struct NVAPI_UNNAMED_0872690D_V1_RECORD {
        pub data: Padding<[u8; 0x14]>,
    }
}

nvstruct! {
    /// Opaque V2 record slot (`0x58` bytes) at `+0x4C + i*0x58`.
    pub struct NVAPI_UNNAMED_0872690D_V2_RECORD {
        pub data: Padding<[u8; 0x58]>,
    }
}

nvstruct! {
    /// `NvAPI_Unnamed_0872690D` V1 parameter struct (`0x2CC` bytes).
    ///
    /// Header `+0x04..+0x4C` and the 0x14-byte record internals are opaque/undecoded.
    pub struct NVAPI_UNNAMED_0872690D_V1 {
        /// Structure version/stamp.
        pub version: NvVersion,
        /// Opaque header bytes `+0x04..+0x4C`; not decoded.
        pub header: Padding<[u8; 0x48]>,
        /// 32 x `0x14`-byte records starting at `+0x4C`.
        pub records: Array<[NVAPI_UNNAMED_0872690D_V1_RECORD; 32]>,
    }
}

nvstruct! {
    /// `NvAPI_Unnamed_0872690D` V2 parameter struct (`0xB4C` bytes).
    ///
    /// Header `+0x04..+0x4C` and the 0x58-byte record internals are opaque/undecoded.
    pub struct NVAPI_UNNAMED_0872690D_V2 {
        /// Structure version/stamp.
        pub version: NvVersion,
        /// Opaque header bytes `+0x04..+0x4C`; not decoded.
        pub header: Padding<[u8; 0x48]>,
        /// 32 x `0x58`-byte records starting at `+0x4C`.
        pub records: Array<[NVAPI_UNNAMED_0872690D_V2_RECORD; 32]>,
    }
}

nvversion! { NVAPI_UNNAMED_0872690D_V1(1) = 0x2CC }
nvversion! { @=NVAPI_UNNAMED_0872690D NVAPI_UNNAMED_0872690D_V2(2) = 0xB4C }

nvapi! {
    pub type Unnamed_0872690DFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_0872690D) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_0872690D` (ID `0x0872690d`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x180213700` accepts stamps `0x102CC` (V1 legacy,
    /// `0x2CC` bytes; `NVAPI_UNNAMED_0872690D_V1_STAMP`) and `0x20B4C` (V2
    /// current, `0xB4C` bytes; `NVAPI_UNNAMED_0872690D_V2_STAMP`) at `+0`; any
    /// other stamp is rejected with `-9`. Both tiers carry a `0x4C`-byte header
    /// followed by 32 records: `0x14`-byte V1 records at `+0x4C + i*0x14`, which
    /// the upgrade helper (`0x1801FCD80`) widens into `0x58`-byte V2 records at
    /// `+0x4C + i*0x58` in an allocated `0xB4C`-byte V2 buffer; cleanup
    /// (`0x1801FCF10`) copies V2 results back into the V1 layout. Default writes
    /// the V2 stamp `0x20B4C`.
    ///
    /// Layout confidence: both tier sizes, record count/sizes, header boundary
    /// `+0x4C` and the V1/V2 conversion path are proven; record internals and
    /// the remaining header bytes are not decoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_0872690D;
}

/// 621.40 QI handler `0x1802487B0` accepted version stamp for `NvAPI_Unnamed_0B14A837` V1
/// (`0xC` bytes total).
pub const NVAPI_UNNAMED_0B14A837_V1_STAMP: u32 = 0x0001_000C;

nvstruct! {
    /// `NvAPI_Unnamed_0B14A837` V1 parameter struct (`0xC` bytes).
    ///
    /// Only the version stamp at `+0` (`0x1000C`) is proven; the
    /// `0x8`-byte payload is opaque and not decoded.
    pub struct NVAPI_UNNAMED_0B14A837_V1 {
        /// Structure version/stamp; use
        /// [`NVAPI_UNNAMED_0B14A837_V1_STAMP`] (`0x1000C`).
        pub version: NvVersion,
        /// Opaque payload (`0x8` bytes); not decoded.
        pub payload: Array<[u8; 0x8]>,
    }
}

nvversion! { @=NVAPI_UNNAMED_0B14A837 NVAPI_UNNAMED_0B14A837_V1(1) = 0xC }

nvapi! {
    pub type Unnamed_0B14A837Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_0B14A837) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_0B14A837` (ID `0x0b14a837`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x1802487B0` gates on version stamp `0x1000C`
    /// (`NVAPI_UNNAMED_0B14A837_V1_STAMP`, V1, `0xC` bytes) at `+0`; other stamps are
    /// rejected. Layout confidence: header stamp and total size proven;
    /// payload beyond the stamp is opaque and not decoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_0B14A837;
}

/// 621.40 QI handler `0x18026A700` accepted version stamp for `NvAPI_Unnamed_0B4B33D7` V1
/// (`0x28` bytes total).
pub const NVAPI_UNNAMED_0B4B33D7_V1_STAMP: u32 = 0x0001_0028;

nvstruct! {
    /// `NvAPI_Unnamed_0B4B33D7` V1 parameter struct (`0x28` bytes).
    ///
    /// Only the version stamp at `+0` (`0x10028`) is proven; the
    /// `0x24`-byte payload is opaque and not decoded.
    pub struct NVAPI_UNNAMED_0B4B33D7_V1 {
        /// Structure version/stamp; use
        /// [`NVAPI_UNNAMED_0B4B33D7_V1_STAMP`] (`0x10028`).
        pub version: NvVersion,
        /// Opaque payload (`0x24` bytes); not decoded.
        pub payload: Array<[u8; 0x24]>,
    }
}

nvversion! { @=NVAPI_UNNAMED_0B4B33D7 NVAPI_UNNAMED_0B4B33D7_V1(1) = 0x28 }

nvapi! {
    pub type Unnamed_0B4B33D7Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_0B4B33D7) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_0B4B33D7` (ID `0x0b4b33d7`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x18026A700` gates on version stamp `0x10028`
    /// (`NVAPI_UNNAMED_0B4B33D7_V1_STAMP`, V1, `0x28` bytes) at `+0`; other stamps are
    /// rejected. Layout confidence: header stamp and total size proven;
    /// payload beyond the stamp is opaque and not decoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_0B4B33D7;
}

/// 621.40 QI handler `0x18023E920` accepted version stamp for `NvAPI_Unnamed_0E23D347` V1
/// (`0x8908` bytes total).
pub const NVAPI_UNNAMED_0E23D347_V1_STAMP: u32 = 0x0001_8908;

nvstruct! {
    /// `NvAPI_Unnamed_0E23D347` V1 parameter struct (`0x8908` bytes).
    ///
    /// Only the version stamp at `+0` (`0x18908`) is proven; the
    /// `0x8904`-byte payload is opaque and not decoded.
    pub struct NVAPI_UNNAMED_0E23D347_V1 {
        /// Structure version/stamp; use
        /// [`NVAPI_UNNAMED_0E23D347_V1_STAMP`] (`0x18908`).
        pub version: NvVersion,
        /// Opaque payload (`0x8904` bytes); not decoded.
        pub payload: Array<[u8; 0x8904]>,
    }
}

nvversion! { @=NVAPI_UNNAMED_0E23D347 NVAPI_UNNAMED_0E23D347_V1(1) = 0x8908 }

nvapi! {
    pub type Unnamed_0E23D347Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_0E23D347) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_0E23D347` (ID `0x0e23d347`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x18023E920` gates on version stamp `0x18908`
    /// (`NVAPI_UNNAMED_0E23D347_V1_STAMP`, V1, `0x8908` bytes) at `+0`; other stamps are
    /// rejected. Layout confidence: header stamp and total size proven;
    /// payload beyond the stamp is opaque and not decoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_0E23D347;
}

/// 621.40 QI handler `0x18033C2C0` accepted version stamp for `NvAPI_Unnamed_0EF68E1F` V1
/// (`0xA188` bytes total).
pub const NVAPI_UNNAMED_0EF68E1F_V1_STAMP: u32 = 0x0001_A188;

nvstruct! {
    /// `NvAPI_Unnamed_0EF68E1F` V1 parameter struct (`0xA188` bytes).
    ///
    /// Only the version stamp at `+0` (`0x1A188`) is proven; the
    /// `0xA184`-byte payload is opaque and not decoded.
    pub struct NVAPI_UNNAMED_0EF68E1F_V1 {
        /// Structure version/stamp; use
        /// [`NVAPI_UNNAMED_0EF68E1F_V1_STAMP`] (`0x1A188`).
        pub version: NvVersion,
        /// Opaque payload (`0xA184` bytes); not decoded.
        pub payload: Array<[u8; 0xA184]>,
    }
}

nvversion! { @=NVAPI_UNNAMED_0EF68E1F NVAPI_UNNAMED_0EF68E1F_V1(1) = 0xA188 }

nvapi! {
    pub type Unnamed_0EF68E1FFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_0EF68E1F) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_0EF68E1F` (ID `0x0ef68e1f`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x18033C2C0` gates on version stamp `0x1A188`
    /// (`NVAPI_UNNAMED_0EF68E1F_V1_STAMP`, V1, `0xA188` bytes) at `+0`; other stamps are
    /// rejected. Layout confidence: header stamp and total size proven;
    /// payload beyond the stamp is opaque and not decoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_0EF68E1F;
}

/// 621.40 QI handler `0x18021FD90` accepted version stamp for `NvAPI_Unnamed_0FDEE285` V1
/// (`0x2340` bytes total).
pub const NVAPI_UNNAMED_0FDEE285_V1_STAMP: u32 = 0x0001_2340;

nvstruct! {
    /// `NvAPI_Unnamed_0FDEE285` V1 parameter struct (`0x2340` bytes).
    ///
    /// Only the version stamp at `+0` (`0x12340`) is proven; the
    /// `0x233C`-byte payload is opaque and not decoded.
    pub struct NVAPI_UNNAMED_0FDEE285_V1 {
        /// Structure version/stamp; use
        /// [`NVAPI_UNNAMED_0FDEE285_V1_STAMP`] (`0x12340`).
        pub version: NvVersion,
        /// Opaque payload (`0x233C` bytes); not decoded.
        pub payload: Array<[u8; 0x233C]>,
    }
}

nvversion! { @=NVAPI_UNNAMED_0FDEE285 NVAPI_UNNAMED_0FDEE285_V1(1) = 0x2340 }

nvapi! {
    pub type Unnamed_0FDEE285Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_0FDEE285) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_0FDEE285` (ID `0x0fdee285`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x18021FD90` gates on version stamp `0x12340`
    /// (`NVAPI_UNNAMED_0FDEE285_V1_STAMP`, V1, `0x2340` bytes) at `+0`; other stamps are
    /// rejected. Layout confidence: header stamp and total size proven;
    /// payload beyond the stamp is opaque and not decoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_0FDEE285;
}

/// 621.40 QI handler `0x180247A50` accepted version stamp for `NvAPI_Unnamed_103701A6` V1
/// (`0xC` bytes total).
pub const NVAPI_UNNAMED_103701A6_V1_STAMP: u32 = 0x0001_000C;

nvstruct! {
    /// `NvAPI_Unnamed_103701A6` V1 parameter struct (`0xC` bytes).
    ///
    /// Stamp at `+0` and the listed field offsets are proven; undescribed
    /// bytes are opaque/undecoded.
    pub struct NVAPI_UNNAMED_103701A6_V1 {
        /// Structure version/stamp.
        pub version: NvVersion,
        /// +0x04 dword compared to 0/1 in the handler; semantics not decoded.
        pub field_04: u32,
        /// Trailing `+0x08..+0x0C` bytes; not decoded.
        pub reserved_08: Padding<[u8; 0x04]>,
    }
}

nvversion! { @=NVAPI_UNNAMED_103701A6 NVAPI_UNNAMED_103701A6_V1(1) = 0xC }

nvapi! {
    pub type Unnamed_103701A6Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_103701A6) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_103701A6` (ID `0x103701a6`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x180247A50` gates on version stamp `0x1000C`
    /// (`NVAPI_UNNAMED_103701A6_V1_STAMP`, V1, `0xC` bytes) at `+0`; other stamps
    /// are rejected. The dword at `+0x04` is compared against 0/1.
    ///
    /// Layout confidence: stamp/size and the `+0x04` dword offset are proven;
    /// field semantics and the remaining 4 bytes are not decoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_103701A6;
}

/// 621.40 QI handler `0x180248C20` accepted version stamp for `NvAPI_Unnamed_115A8DFE` V1
/// (`0xC` bytes total).
pub const NVAPI_UNNAMED_115A8DFE_V1_STAMP: u32 = 0x0001_000C;

nvstruct! {
    /// `NvAPI_Unnamed_115A8DFE` V1 parameter struct (`0xC` bytes).
    ///
    /// Only the version stamp at `+0` (`0x1000C`) is proven; the
    /// `0x8`-byte payload is opaque and not decoded.
    pub struct NVAPI_UNNAMED_115A8DFE_V1 {
        /// Structure version/stamp; use
        /// [`NVAPI_UNNAMED_115A8DFE_V1_STAMP`] (`0x1000C`).
        pub version: NvVersion,
        /// Opaque payload (`0x8` bytes); not decoded.
        pub payload: Array<[u8; 0x8]>,
    }
}

nvversion! { @=NVAPI_UNNAMED_115A8DFE NVAPI_UNNAMED_115A8DFE_V1(1) = 0xC }

nvapi! {
    pub type Unnamed_115A8DFEFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_115A8DFE) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_115A8DFE` (ID `0x115a8dfe`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x180248C20` gates on version stamp `0x1000C`
    /// (`NVAPI_UNNAMED_115A8DFE_V1_STAMP`, V1, `0xC` bytes) at `+0`; other stamps are
    /// rejected. Layout confidence: header stamp and total size proven;
    /// payload beyond the stamp is opaque and not decoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_115A8DFE;
}

/// 621.40 QI handler `0x180298780` accepted version stamp for `NvAPI_Unnamed_15D9BFB9` V1
/// (`0x8C` bytes total).
pub const NVAPI_UNNAMED_15D9BFB9_V1_STAMP: u32 = 0x0001_008C;

nvstruct! {
    /// `NvAPI_Unnamed_15D9BFB9` V1 parameter struct (`0x8C` bytes).
    ///
    /// Only the version stamp at `+0` (`0x1008C`) is proven; the
    /// `0x88`-byte payload is opaque and not decoded.
    pub struct NVAPI_UNNAMED_15D9BFB9_V1 {
        /// Structure version/stamp; use
        /// [`NVAPI_UNNAMED_15D9BFB9_V1_STAMP`] (`0x1008C`).
        pub version: NvVersion,
        /// Opaque payload (`0x88` bytes); not decoded.
        pub payload: Array<[u8; 0x88]>,
    }
}

nvversion! { @=NVAPI_UNNAMED_15D9BFB9 NVAPI_UNNAMED_15D9BFB9_V1(1) = 0x8C }

nvapi! {
    pub type Unnamed_15D9BFB9Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_15D9BFB9) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_15D9BFB9` (ID `0x15d9bfb9`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x180298780` gates on version stamp `0x1008C`
    /// (`NVAPI_UNNAMED_15D9BFB9_V1_STAMP`, V1, `0x8C` bytes) at `+0`; other stamps are
    /// rejected. Layout confidence: header stamp and total size proven;
    /// payload beyond the stamp is opaque and not decoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_15D9BFB9;
}

/// 621.40 QI handler `0x180267330` accepted version stamp for `NvAPI_Unnamed_15E6FA94` V1
/// (`0x110C` bytes total).
pub const NVAPI_UNNAMED_15E6FA94_V1_STAMP: u32 = 0x0001_110C;

nvstruct! {
    /// `NvAPI_Unnamed_15E6FA94` V1 parameter struct (`0x110C` bytes).
    ///
    /// Only the version stamp at `+0` (`0x1110C`) is proven; the
    /// `0x1108`-byte payload is opaque and not decoded.
    pub struct NVAPI_UNNAMED_15E6FA94_V1 {
        /// Structure version/stamp; use
        /// [`NVAPI_UNNAMED_15E6FA94_V1_STAMP`] (`0x1110C`).
        pub version: NvVersion,
        /// Opaque payload (`0x1108` bytes); not decoded.
        pub payload: Array<[u8; 0x1108]>,
    }
}

nvversion! { @=NVAPI_UNNAMED_15E6FA94 NVAPI_UNNAMED_15E6FA94_V1(1) = 0x110C }

nvapi! {
    pub type Unnamed_15E6FA94Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_15E6FA94) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_15E6FA94` (ID `0x15e6fa94`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x180267330` gates on version stamp `0x1110C`
    /// (`NVAPI_UNNAMED_15E6FA94_V1_STAMP`, V1, `0x110C` bytes) at `+0`; other stamps are
    /// rejected. Layout confidence: header stamp and total size proven;
    /// payload beyond the stamp is opaque and not decoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_15E6FA94;
}

/// 621.40 QI handler `0x18042DB70` accepted version stamp for `NvAPI_Unnamed_1A102DFB` V1
/// (`0x14` bytes total).
pub const NVAPI_UNNAMED_1A102DFB_V1_STAMP: u32 = 0x0001_0014;

nvstruct! {
    /// `NvAPI_Unnamed_1A102DFB` V1 parameter struct (`0x14` bytes).
    ///
    /// Only the version stamp at `+0` (`0x10014`) is proven; the
    /// `0x10`-byte payload is opaque and not decoded.
    pub struct NVAPI_UNNAMED_1A102DFB_V1 {
        /// Structure version/stamp; use
        /// [`NVAPI_UNNAMED_1A102DFB_V1_STAMP`] (`0x10014`).
        pub version: NvVersion,
        /// Opaque payload (`0x10` bytes); not decoded.
        pub payload: Array<[u8; 0x10]>,
    }
}

nvversion! { @=NVAPI_UNNAMED_1A102DFB NVAPI_UNNAMED_1A102DFB_V1(1) = 0x14 }

nvapi! {
    pub type Unnamed_1A102DFBFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_1A102DFB) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_1A102DFB` (ID `0x1a102dfb`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x18042DB70` gates on version stamp `0x10014`
    /// (`NVAPI_UNNAMED_1A102DFB_V1_STAMP`, V1, `0x14` bytes) at `+0`; other stamps are
    /// rejected. Layout confidence: header stamp and total size proven;
    /// payload beyond the stamp is opaque and not decoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_1A102DFB;
}

/// 621.40 QI handler `0x180247EB0` accepted version stamp for `NvAPI_Unnamed_1B7AC7DD` V1
/// (`0x14` bytes total).
pub const NVAPI_UNNAMED_1B7AC7DD_V1_STAMP: u32 = 0x0001_0014;

nvstruct! {
    /// `NvAPI_Unnamed_1B7AC7DD` V1 parameter struct (`0x14` bytes).
    ///
    /// Stamp at `+0` and the listed field offsets are proven; undescribed
    /// bytes are opaque/undecoded.
    pub struct NVAPI_UNNAMED_1B7AC7DD_V1 {
        /// Structure version/stamp.
        pub version: NvVersion,
        /// +0x04 dword compared to 0/1 in the handler; semantics not decoded.
        pub field_04: u32,
        /// +0x08 dword compared to 0/1 in the handler; semantics not decoded.
        pub field_08: u32,
        /// Trailing `+0x0C..+0x14` bytes; not decoded.
        pub reserved_0C: Padding<[u8; 0x08]>,
    }
}

nvversion! { @=NVAPI_UNNAMED_1B7AC7DD NVAPI_UNNAMED_1B7AC7DD_V1(1) = 0x14 }

nvapi! {
    pub type Unnamed_1B7AC7DDFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_1B7AC7DD) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_1B7AC7DD` (ID `0x1b7ac7dd`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x180247EB0` gates on version stamp `0x10014`
    /// (`NVAPI_UNNAMED_1B7AC7DD_V1_STAMP`, V1, `0x14` bytes) at `+0`; other stamps
    /// are rejected. The dwords at `+0x04` and `+0x08` are compared against 0/1.
    ///
    /// Layout confidence: stamp/size and the `+0x04`/`+0x08` dword offsets are
    /// proven; field semantics and the trailing 8 bytes are not decoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_1B7AC7DD;
}

/// 621.40 QI handler `0x18019CAA0` accepted version stamp for `NvAPI_Unnamed_1C926993` V1
/// (`0x38` bytes total).
pub const NVAPI_UNNAMED_1C926993_V1_STAMP: u32 = 0x0001_0038;

nvstruct! {
    /// `NvAPI_Unnamed_1C926993` V1 parameter struct (`0x38` bytes).
    ///
    /// Only the version stamp at `+0` (`0x10038`) is proven; the
    /// `0x34`-byte payload is opaque and not decoded.
    pub struct NVAPI_UNNAMED_1C926993_V1 {
        /// Structure version/stamp; use
        /// [`NVAPI_UNNAMED_1C926993_V1_STAMP`] (`0x10038`).
        pub version: NvVersion,
        /// Opaque payload (`0x34` bytes); not decoded.
        pub payload: Array<[u8; 0x34]>,
    }
}

nvversion! { @=NVAPI_UNNAMED_1C926993 NVAPI_UNNAMED_1C926993_V1(1) = 0x38 }

nvapi! {
    pub type Unnamed_1C926993Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_1C926993) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_1C926993` (ID `0x1c926993`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x18019CAA0` gates on version stamp `0x10038`
    /// (`NVAPI_UNNAMED_1C926993_V1_STAMP`, V1, `0x38` bytes) at `+0`; other stamps are
    /// rejected. Layout confidence: header stamp and total size proven;
    /// payload beyond the stamp is opaque and not decoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_1C926993;
}

/// 621.40 QI handler `0x18042C240` accepted version stamp for `NvAPI_Unnamed_26E803B8` V1
/// (`0x108` bytes total).
pub const NVAPI_UNNAMED_26E803B8_V1_STAMP: u32 = 0x0001_0108;

nvstruct! {
    /// `NvAPI_Unnamed_26E803B8` V1 parameter struct (`0x108` bytes).
    ///
    /// Only the version stamp at `+0` (`0x10108`) is proven; the
    /// `0x104`-byte payload is opaque and not decoded.
    pub struct NVAPI_UNNAMED_26E803B8_V1 {
        /// Structure version/stamp; use
        /// [`NVAPI_UNNAMED_26E803B8_V1_STAMP`] (`0x10108`).
        pub version: NvVersion,
        /// Opaque payload (`0x104` bytes); not decoded.
        pub payload: Array<[u8; 0x104]>,
    }
}

nvversion! { @=NVAPI_UNNAMED_26E803B8 NVAPI_UNNAMED_26E803B8_V1(1) = 0x108 }

nvapi! {
    pub type Unnamed_26E803B8Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_26E803B8) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_26E803B8` (ID `0x26e803b8`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x18042C240` gates on version stamp `0x10108`
    /// (`NVAPI_UNNAMED_26E803B8_V1_STAMP`, V1, `0x108` bytes) at `+0`; other stamps are
    /// rejected. Layout confidence: header stamp and total size proven;
    /// payload beyond the stamp is opaque and not decoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_26E803B8;
}

/// 621.40 QI handler `0x18042D240` accepted version stamp for `NvAPI_Unnamed_27A77671` V1
/// (`0x10` bytes total).
pub const NVAPI_UNNAMED_27A77671_V1_STAMP: u32 = 0x0001_0010;

nvstruct! {
    /// `NvAPI_Unnamed_27A77671` V1 parameter struct (`0x10` bytes).
    ///
    /// Only the version stamp at `+0` (`0x10010`) is proven; the
    /// `0xC`-byte payload is opaque and not decoded.
    pub struct NVAPI_UNNAMED_27A77671_V1 {
        /// Structure version/stamp; use
        /// [`NVAPI_UNNAMED_27A77671_V1_STAMP`] (`0x10010`).
        pub version: NvVersion,
        /// Opaque payload (`0xC` bytes); not decoded.
        pub payload: Array<[u8; 0xC]>,
    }
}

nvversion! { @=NVAPI_UNNAMED_27A77671 NVAPI_UNNAMED_27A77671_V1(1) = 0x10 }

nvapi! {
    pub type Unnamed_27A77671Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_27A77671) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_27A77671` (ID `0x27a77671`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x18042D240` gates on version stamp `0x10010`
    /// (`NVAPI_UNNAMED_27A77671_V1_STAMP`, V1, `0x10` bytes) at `+0`; other stamps are
    /// rejected. Layout confidence: header stamp and total size proven;
    /// payload beyond the stamp is opaque and not decoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_27A77671;
}

/// 621.40 QI handler `0x1802AE390` accepted version stamp for `NvAPI_Unnamed_29575DC3` V1
/// (`0x300C` bytes total).
pub const NVAPI_UNNAMED_29575DC3_V1_STAMP: u32 = 0x0001_300C;

nvstruct! {
    /// `NvAPI_Unnamed_29575DC3` V1 parameter struct (`0x300C` bytes).
    ///
    /// Only the version stamp at `+0` (`0x1300C`) is proven; the
    /// `0x3008`-byte payload is opaque and not decoded.
    pub struct NVAPI_UNNAMED_29575DC3_V1 {
        /// Structure version/stamp; use
        /// [`NVAPI_UNNAMED_29575DC3_V1_STAMP`] (`0x1300C`).
        pub version: NvVersion,
        /// Opaque payload (`0x3008` bytes); not decoded.
        pub payload: Array<[u8; 0x3008]>,
    }
}

nvversion! { @=NVAPI_UNNAMED_29575DC3 NVAPI_UNNAMED_29575DC3_V1(1) = 0x300C }

nvapi! {
    pub type Unnamed_29575DC3Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_29575DC3) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_29575DC3` (ID `0x29575dc3`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x1802AE390` gates on version stamp `0x1300C`
    /// (`NVAPI_UNNAMED_29575DC3_V1_STAMP`, V1, `0x300C` bytes) at `+0`; other stamps are
    /// rejected. Layout confidence: header stamp and total size proven;
    /// payload beyond the stamp is opaque and not decoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_29575DC3;
}

/// 621.40 QI handler `0x180339AE0` accepted version stamp for `NvAPI_Unnamed_2A34DF25` V1
/// (`0xA188` bytes total).
pub const NVAPI_UNNAMED_2A34DF25_V1_STAMP: u32 = 0x0001_A188;

nvstruct! {
    /// `NvAPI_Unnamed_2A34DF25` V1 parameter struct (`0xA188` bytes).
    ///
    /// Only the version stamp at `+0` (`0x1A188`) is proven; the
    /// `0xA184`-byte payload is opaque and not decoded.
    pub struct NVAPI_UNNAMED_2A34DF25_V1 {
        /// Structure version/stamp; use
        /// [`NVAPI_UNNAMED_2A34DF25_V1_STAMP`] (`0x1A188`).
        pub version: NvVersion,
        /// Opaque payload (`0xA184` bytes); not decoded.
        pub payload: Array<[u8; 0xA184]>,
    }
}

nvversion! { @=NVAPI_UNNAMED_2A34DF25 NVAPI_UNNAMED_2A34DF25_V1(1) = 0xA188 }

nvapi! {
    pub type Unnamed_2A34DF25Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_2A34DF25) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_2A34DF25` (ID `0x2a34df25`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x180339AE0` gates on version stamp `0x1A188`
    /// (`NVAPI_UNNAMED_2A34DF25_V1_STAMP`, V1, `0xA188` bytes) at `+0`; other stamps are
    /// rejected. Layout confidence: header stamp and total size proven;
    /// payload beyond the stamp is opaque and not decoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_2A34DF25;
}

/// 621.40 QI handler `0x18033A380` accepted version stamp for `NvAPI_Unnamed_2C5A2275` V1
/// (`0xA388` bytes total).
pub const NVAPI_UNNAMED_2C5A2275_V1_STAMP: u32 = 0x0001_A388;

nvstruct! {
    /// `NvAPI_Unnamed_2C5A2275` V1 parameter struct (`0xA388` bytes).
    ///
    /// Only the version stamp at `+0` (`0x1A388`) is proven; the
    /// `0xA384`-byte payload is opaque and not decoded.
    pub struct NVAPI_UNNAMED_2C5A2275_V1 {
        /// Structure version/stamp; use
        /// [`NVAPI_UNNAMED_2C5A2275_V1_STAMP`] (`0x1A388`).
        pub version: NvVersion,
        /// Opaque payload (`0xA384` bytes); not decoded.
        pub payload: Array<[u8; 0xA384]>,
    }
}

nvversion! { @=NVAPI_UNNAMED_2C5A2275 NVAPI_UNNAMED_2C5A2275_V1(1) = 0xA388 }

nvapi! {
    pub type Unnamed_2C5A2275Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_2C5A2275) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_2C5A2275` (ID `0x2c5a2275`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x18033A380` gates on version stamp `0x1A388`
    /// (`NVAPI_UNNAMED_2C5A2275_V1_STAMP`, V1, `0xA388` bytes) at `+0`; other stamps are
    /// rejected. Layout confidence: header stamp and total size proven;
    /// payload beyond the stamp is opaque and not decoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_2C5A2275;
}

/// 621.40 QI handler `0x1802A59E0` accepted version stamp for `NvAPI_Unnamed_2D6CA891` V1
/// (`0x1B10` bytes total).
pub const NVAPI_UNNAMED_2D6CA891_V1_STAMP: u32 = 0x0001_1B10;

nvstruct! {
    /// `NvAPI_Unnamed_2D6CA891` V1 parameter struct (`0x1B10` bytes).
    ///
    /// Only the version stamp at `+0` (`0x11B10`) is proven; the
    /// `0x1B0C`-byte payload is opaque and not decoded.
    pub struct NVAPI_UNNAMED_2D6CA891_V1 {
        /// Structure version/stamp; use
        /// [`NVAPI_UNNAMED_2D6CA891_V1_STAMP`] (`0x11B10`).
        pub version: NvVersion,
        /// Opaque payload (`0x1B0C` bytes); not decoded.
        pub payload: Array<[u8; 0x1B0C]>,
    }
}

nvversion! { @=NVAPI_UNNAMED_2D6CA891 NVAPI_UNNAMED_2D6CA891_V1(1) = 0x1B10 }

nvapi! {
    pub type Unnamed_2D6CA891Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_2D6CA891) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_2D6CA891` (ID `0x2d6ca891`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x1802A59E0` gates on version stamp `0x11B10`
    /// (`NVAPI_UNNAMED_2D6CA891_V1_STAMP`, V1, `0x1B10` bytes) at `+0`; other stamps are
    /// rejected. Layout confidence: header stamp and total size proven;
    /// payload beyond the stamp is opaque and not decoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_2D6CA891;
}

/// 621.40 QI handler `0x1802980F0` accepted version stamp for `NvAPI_Unnamed_311BEE83` V1
/// (`0x8C` bytes total).
pub const NVAPI_UNNAMED_311BEE83_V1_STAMP: u32 = 0x0001_008C;

nvstruct! {
    /// `NvAPI_Unnamed_311BEE83` V1 parameter struct (`0x8C` bytes).
    ///
    /// Only the version stamp at `+0` (`0x1008C`) is proven; the
    /// `0x88`-byte payload is opaque and not decoded.
    pub struct NVAPI_UNNAMED_311BEE83_V1 {
        /// Structure version/stamp; use
        /// [`NVAPI_UNNAMED_311BEE83_V1_STAMP`] (`0x1008C`).
        pub version: NvVersion,
        /// Opaque payload (`0x88` bytes); not decoded.
        pub payload: Array<[u8; 0x88]>,
    }
}

nvversion! { @=NVAPI_UNNAMED_311BEE83 NVAPI_UNNAMED_311BEE83_V1(1) = 0x8C }

nvapi! {
    pub type Unnamed_311BEE83Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_311BEE83) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_311BEE83` (ID `0x311bee83`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x1802980F0` gates on version stamp `0x1008C`
    /// (`NVAPI_UNNAMED_311BEE83_V1_STAMP`, V1, `0x8C` bytes) at `+0`; other stamps are
    /// rejected. Layout confidence: header stamp and total size proven;
    /// payload beyond the stamp is opaque and not decoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_311BEE83;
}

/// 621.40 QI handler `0x180268BC0` accepted version stamp for `NvAPI_Unnamed_3124ABAE` V1
/// (`0x110C` bytes total).
pub const NVAPI_UNNAMED_3124ABAE_V1_STAMP: u32 = 0x0001_110C;

nvstruct! {
    /// `NvAPI_Unnamed_3124ABAE` V1 parameter struct (`0x110C` bytes).
    ///
    /// Only the version stamp at `+0` (`0x1110C`) is proven; the
    /// `0x1108`-byte payload is opaque and not decoded.
    pub struct NVAPI_UNNAMED_3124ABAE_V1 {
        /// Structure version/stamp; use
        /// [`NVAPI_UNNAMED_3124ABAE_V1_STAMP`] (`0x1110C`).
        pub version: NvVersion,
        /// Opaque payload (`0x1108` bytes); not decoded.
        pub payload: Array<[u8; 0x1108]>,
    }
}

nvversion! { @=NVAPI_UNNAMED_3124ABAE NVAPI_UNNAMED_3124ABAE_V1(1) = 0x110C }

nvapi! {
    pub type Unnamed_3124ABAEFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_3124ABAE) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_3124ABAE` (ID `0x3124abae`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x180268BC0` gates on version stamp `0x1110C`
    /// (`NVAPI_UNNAMED_3124ABAE_V1_STAMP`, V1, `0x110C` bytes) at `+0`; other stamps are
    /// rejected. Layout confidence: header stamp and total size proven;
    /// payload beyond the stamp is opaque and not decoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_3124ABAE;
}

/// 621.40 QI handler `0x18025FA80` accepted version stamp for `NvAPI_Unnamed_32EA3B65` V1
/// (`0x950C` bytes total).
pub const NVAPI_UNNAMED_32EA3B65_V1_STAMP: u32 = 0x0001_950C;

nvstruct! {
    /// `NvAPI_Unnamed_32EA3B65` V1 parameter struct (`0x950C` bytes).
    ///
    /// Only the version stamp at `+0` (`0x1950C`) is proven; the
    /// `0x9508`-byte payload is opaque and not decoded.
    pub struct NVAPI_UNNAMED_32EA3B65_V1 {
        /// Structure version/stamp; use
        /// [`NVAPI_UNNAMED_32EA3B65_V1_STAMP`] (`0x1950C`).
        pub version: NvVersion,
        /// Opaque payload (`0x9508` bytes); not decoded.
        pub payload: Array<[u8; 0x9508]>,
    }
}

nvversion! { @=NVAPI_UNNAMED_32EA3B65 NVAPI_UNNAMED_32EA3B65_V1(1) = 0x950C }

nvapi! {
    pub type Unnamed_32EA3B65Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_32EA3B65) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_32EA3B65` (ID `0x32ea3b65`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x18025FA80` gates on version stamp `0x1950C`
    /// (`NVAPI_UNNAMED_32EA3B65_V1_STAMP`, V1, `0x950C` bytes) at `+0`; other stamps are
    /// rejected. Layout confidence: header stamp and total size proven;
    /// payload beyond the stamp is opaque and not decoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_32EA3B65;
}

/// 621.40 QI handler `0x1802C60F0` accepted version stamp for `NvAPI_Unnamed_39545A7D` V1
/// (`0x334C` bytes total).
pub const NVAPI_UNNAMED_39545A7D_V1_STAMP: u32 = 0x0001_334C;

nvstruct! {
    /// `NvAPI_Unnamed_39545A7D` V1 parameter struct (`0x334C` bytes).
    ///
    /// Only the version stamp at `+0` (`0x1334C`) is proven; the
    /// `0x3348`-byte payload is opaque and not decoded.
    pub struct NVAPI_UNNAMED_39545A7D_V1 {
        /// Structure version/stamp; use
        /// [`NVAPI_UNNAMED_39545A7D_V1_STAMP`] (`0x1334C`).
        pub version: NvVersion,
        /// Opaque payload (`0x3348` bytes); not decoded.
        pub payload: Array<[u8; 0x3348]>,
    }
}

nvversion! { @=NVAPI_UNNAMED_39545A7D NVAPI_UNNAMED_39545A7D_V1(1) = 0x334C }

nvapi! {
    pub type Unnamed_39545A7DFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_39545A7D) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_39545A7D` (ID `0x39545a7d`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x1802C60F0` gates on version stamp `0x1334C`
    /// (`NVAPI_UNNAMED_39545A7D_V1_STAMP`, V1, `0x334C` bytes) at `+0`; other stamps are
    /// rejected. Layout confidence: header stamp and total size proven;
    /// payload beyond the stamp is opaque and not decoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_39545A7D;
}

/// 621.40 QI handler `0x1803361B0` accepted version stamp for `NvAPI_Unnamed_3BB50E77` V1
/// (`0xA38C` bytes total).
pub const NVAPI_UNNAMED_3BB50E77_V1_STAMP: u32 = 0x0001_A38C;

nvstruct! {
    /// `NvAPI_Unnamed_3BB50E77` V1 parameter struct (`0xA38C` bytes).
    ///
    /// Only the version stamp at `+0` (`0x1A38C`) is proven; the
    /// `0xA388`-byte payload is opaque and not decoded.
    pub struct NVAPI_UNNAMED_3BB50E77_V1 {
        /// Structure version/stamp; use
        /// [`NVAPI_UNNAMED_3BB50E77_V1_STAMP`] (`0x1A38C`).
        pub version: NvVersion,
        /// Opaque payload (`0xA388` bytes); not decoded.
        pub payload: Array<[u8; 0xA388]>,
    }
}

nvversion! { @=NVAPI_UNNAMED_3BB50E77 NVAPI_UNNAMED_3BB50E77_V1(1) = 0xA38C }

nvapi! {
    pub type Unnamed_3BB50E77Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_3BB50E77) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_3BB50E77` (ID `0x3bb50e77`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x1803361B0` gates on version stamp `0x1A38C`
    /// (`NVAPI_UNNAMED_3BB50E77_V1_STAMP`, V1, `0xA38C` bytes) at `+0`; other stamps are
    /// rejected. Layout confidence: header stamp and total size proven;
    /// payload beyond the stamp is opaque and not decoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_3BB50E77;
}

/// 621.40 QI handler `0x1801CEDB0` accepted version stamp for `NvAPI_Unnamed_3FC4D4C8` V1
/// (`0xD48` bytes total).
pub const NVAPI_UNNAMED_3FC4D4C8_V1_STAMP: u32 = 0x0001_0D48;

nvstruct! {
    /// `NvAPI_Unnamed_3FC4D4C8` V1 parameter struct (`0xD48` bytes).
    ///
    /// Only the version stamp at `+0` (`0x10D48`) is proven; the
    /// `0xD44`-byte payload is opaque and not decoded.
    pub struct NVAPI_UNNAMED_3FC4D4C8_V1 {
        /// Structure version/stamp; use
        /// [`NVAPI_UNNAMED_3FC4D4C8_V1_STAMP`] (`0x10D48`).
        pub version: NvVersion,
        /// Opaque payload (`0xD44` bytes); not decoded.
        pub payload: Array<[u8; 0xD44]>,
    }
}

nvversion! { @=NVAPI_UNNAMED_3FC4D4C8 NVAPI_UNNAMED_3FC4D4C8_V1(1) = 0xD48 }

nvapi! {
    pub type Unnamed_3FC4D4C8Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_3FC4D4C8) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_3FC4D4C8` (ID `0x3fc4d4c8`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x1801CEDB0` gates on version stamp `0x10D48`
    /// (`NVAPI_UNNAMED_3FC4D4C8_V1_STAMP`, V1, `0xD48` bytes) at `+0`; other stamps are
    /// rejected. Layout confidence: header stamp and total size proven;
    /// payload beyond the stamp is opaque and not decoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_3FC4D4C8;
}

/// 621.40 QI handler `0x18042BD50` accepted version stamp for `NvAPI_Unnamed_41361E43` V1
/// (`0x108` bytes total).
pub const NVAPI_UNNAMED_41361E43_V1_STAMP: u32 = 0x0001_0108;

nvstruct! {
    /// `NvAPI_Unnamed_41361E43` V1 parameter struct (`0x108` bytes).
    ///
    /// Only the version stamp at `+0` (`0x10108`) is proven; the
    /// `0x104`-byte payload is opaque and not decoded.
    pub struct NVAPI_UNNAMED_41361E43_V1 {
        /// Structure version/stamp; use
        /// [`NVAPI_UNNAMED_41361E43_V1_STAMP`] (`0x10108`).
        pub version: NvVersion,
        /// Opaque payload (`0x104` bytes); not decoded.
        pub payload: Array<[u8; 0x104]>,
    }
}

nvversion! { @=NVAPI_UNNAMED_41361E43 NVAPI_UNNAMED_41361E43_V1(1) = 0x108 }

nvapi! {
    pub type Unnamed_41361E43Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_41361E43) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_41361E43` (ID `0x41361e43`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x18042BD50` gates on version stamp `0x10108`
    /// (`NVAPI_UNNAMED_41361E43_V1_STAMP`, V1, `0x108` bytes) at `+0`; other stamps are
    /// rejected. Layout confidence: header stamp and total size proven;
    /// payload beyond the stamp is opaque and not decoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_41361E43;
}

/// 621.40 QI handler `0x18024B2B0` accepted version stamp for `NvAPI_Unnamed_42405CB3` V1
/// (`0x18` bytes total).
pub const NVAPI_UNNAMED_42405CB3_V1_STAMP: u32 = 0x0001_0018;

nvstruct! {
    /// `NvAPI_Unnamed_42405CB3` V1 parameter struct (`0x18` bytes).
    ///
    /// Stamp at `+0` and the listed field offsets are proven; undescribed
    /// bytes are opaque/undecoded.
    pub struct NVAPI_UNNAMED_42405CB3_V1 {
        /// Structure version/stamp.
        pub version: NvVersion,
        /// +0x04 dword compared to 1 in the handler; semantics not decoded.
        pub field_04: u32,
        /// Trailing `+0x08..+0x18` payload; not decoded.
        pub payload: Array<[u8; 0x10]>,
    }
}

nvversion! { @=NVAPI_UNNAMED_42405CB3 NVAPI_UNNAMED_42405CB3_V1(1) = 0x18 }

nvapi! {
    pub type Unnamed_42405CB3Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_42405CB3) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_42405CB3` (ID `0x42405cb3`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x18024B2B0` gates on version stamp `0x10018`
    /// (`NVAPI_UNNAMED_42405CB3_V1_STAMP`, V1, `0x18` bytes) at `+0`; other stamps
    /// are rejected. The dword at `+0x04` is compared to 1.
    ///
    /// Layout confidence: stamp/size and the `+0x04` dword offset are proven;
    /// field semantics and the trailing payload are not decoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_42405CB3;
}

/// 621.40 QI handler `0x180185FF0` accepted version stamp for `NvAPI_Unnamed_44E31823` V1
/// (`0xC` bytes total).
pub const NVAPI_UNNAMED_44E31823_V1_STAMP: u32 = 0x0001_000C;

nvstruct! {
    /// `NvAPI_Unnamed_44E31823` V1 parameter struct (`0xC` bytes).
    ///
    /// Only the version stamp at `+0` (`0x1000C`) is proven; the
    /// `0x8`-byte payload is opaque and not decoded.
    pub struct NVAPI_UNNAMED_44E31823_V1 {
        /// Structure version/stamp; use
        /// [`NVAPI_UNNAMED_44E31823_V1_STAMP`] (`0x1000C`).
        pub version: NvVersion,
        /// Opaque payload (`0x8` bytes); not decoded.
        pub payload: Array<[u8; 0x8]>,
    }
}

nvversion! { @=NVAPI_UNNAMED_44E31823 NVAPI_UNNAMED_44E31823_V1(1) = 0xC }

nvapi! {
    pub type Unnamed_44E31823Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_44E31823) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_44E31823` (ID `0x44e31823`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x180185FF0` gates on version stamp `0x1000C`
    /// (`NVAPI_UNNAMED_44E31823_V1_STAMP`, V1, `0xC` bytes) at `+0`; other stamps are
    /// rejected. Layout confidence: header stamp and total size proven;
    /// payload beyond the stamp is opaque and not decoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_44E31823;
}

/// 621.40 QI handler `0x18029FE40` accepted version stamp for `NvAPI_Unnamed_45E70678` V1
/// (`0x14` bytes total).
pub const NVAPI_UNNAMED_45E70678_V1_STAMP: u32 = 0x0001_0014;

nvstruct! {
    /// `NvAPI_Unnamed_45E70678` V1 parameter struct (`0x14` bytes).
    ///
    /// Stamp at `+0` and the listed field offsets are proven; undescribed
    /// bytes are opaque/undecoded.
    pub struct NVAPI_UNNAMED_45E70678_V1 {
        /// Structure version/stamp.
        pub version: NvVersion,
        /// Opaque `0x10`-byte payload; not decoded.
        pub payload: Array<[u8; 0x10]>,
    }
}

nvversion! { @=NVAPI_UNNAMED_45E70678 NVAPI_UNNAMED_45E70678_V1(1) = 0x14 }

nvapi! {
    pub type Unnamed_45E70678Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_45E70678) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_45E70678` (ID `0x45e70678`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x18029FE40` gates on version stamp `0x10014`
    /// (`NVAPI_UNNAMED_45E70678_V1_STAMP`, V1, `0x14` bytes) at `+0`. A
    /// non-matching stamp does not error: the handler allocates a zeroed local
    /// `0x14`-byte default struct stamped `0x10014` and proceeds with defaults;
    /// only `0x10014` selects the caller's struct.
    ///
    /// Layout confidence: stamp/size and the fallback behavior are proven; the
    /// payload beyond the stamp is not decoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_45E70678;
}

/// 621.40 QI handler `0x1801E9810` accepted version stamp for `NvAPI_Unnamed_479BC143` V1
/// (`0x28` bytes total).
pub const NVAPI_UNNAMED_479BC143_V1_STAMP: u32 = 0x0001_0028;

nvstruct! {
    /// `NvAPI_Unnamed_479BC143` V1 parameter struct (`0x28` bytes).
    ///
    /// Only the version stamp at `+0` (`0x10028`) is proven; the
    /// `0x24`-byte payload is opaque and not decoded.
    pub struct NVAPI_UNNAMED_479BC143_V1 {
        /// Structure version/stamp; use
        /// [`NVAPI_UNNAMED_479BC143_V1_STAMP`] (`0x10028`).
        pub version: NvVersion,
        /// Opaque payload (`0x24` bytes); not decoded.
        pub payload: Array<[u8; 0x24]>,
    }
}

nvversion! { @=NVAPI_UNNAMED_479BC143 NVAPI_UNNAMED_479BC143_V1(1) = 0x28 }

nvapi! {
    pub type Unnamed_479BC143Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_479BC143) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_479BC143` (ID `0x479bc143`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x1801E9810` gates on version stamp `0x10028`
    /// (`NVAPI_UNNAMED_479BC143_V1_STAMP`, V1, `0x28` bytes) at `+0`; other stamps are
    /// rejected. Layout confidence: header stamp and total size proven;
    /// payload beyond the stamp is opaque and not decoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_479BC143;
}

/// 621.40 QI handler `0x18033ACE0` accepted version stamp for `NvAPI_Unnamed_48201EE3` V1
/// (`0x188` bytes total).
pub const NVAPI_UNNAMED_48201EE3_V1_STAMP: u32 = 0x0001_0188;

nvstruct! {
    /// `NvAPI_Unnamed_48201EE3` V1 parameter struct (`0x188` bytes).
    ///
    /// Only the version stamp at `+0` (`0x10188`) is proven; the
    /// `0x184`-byte payload is opaque and not decoded.
    pub struct NVAPI_UNNAMED_48201EE3_V1 {
        /// Structure version/stamp; use
        /// [`NVAPI_UNNAMED_48201EE3_V1_STAMP`] (`0x10188`).
        pub version: NvVersion,
        /// Opaque payload (`0x184` bytes); not decoded.
        pub payload: Array<[u8; 0x184]>,
    }
}

nvversion! { @=NVAPI_UNNAMED_48201EE3 NVAPI_UNNAMED_48201EE3_V1(1) = 0x188 }

nvapi! {
    pub type Unnamed_48201EE3Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_48201EE3) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_48201EE3` (ID `0x48201ee3`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x18033ACE0` gates on version stamp `0x10188`
    /// (`NVAPI_UNNAMED_48201EE3_V1_STAMP`, V1, `0x188` bytes) at `+0`; other stamps are
    /// rejected. Layout confidence: header stamp and total size proven;
    /// payload beyond the stamp is opaque and not decoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_48201EE3;
}

/// 621.40 QI handler `0x1801EA520` accepted version stamp for `NvAPI_Unnamed_48A36529` V1
/// (`0x200` bytes total).
pub const NVAPI_UNNAMED_48A36529_V1_STAMP: u32 = 0x0001_0200;

nvstruct! {
    /// `NvAPI_Unnamed_48A36529` V1 parameter struct (`0x200` bytes).
    ///
    /// Only the version stamp at `+0` (`0x10200`) is proven; the
    /// `0x1FC`-byte payload is opaque and not decoded.
    pub struct NVAPI_UNNAMED_48A36529_V1 {
        /// Structure version/stamp; use
        /// [`NVAPI_UNNAMED_48A36529_V1_STAMP`] (`0x10200`).
        pub version: NvVersion,
        /// Opaque payload (`0x1FC` bytes); not decoded.
        pub payload: Array<[u8; 0x1FC]>,
    }
}

nvversion! { @=NVAPI_UNNAMED_48A36529 NVAPI_UNNAMED_48A36529_V1(1) = 0x200 }

nvapi! {
    pub type Unnamed_48A36529Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_48A36529) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_48A36529` (ID `0x48a36529`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x1801EA520` gates on version stamp `0x10200`
    /// (`NVAPI_UNNAMED_48A36529_V1_STAMP`, V1, `0x200` bytes) at `+0`; other stamps are
    /// rejected. Layout confidence: header stamp and total size proven;
    /// payload beyond the stamp is opaque and not decoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_48A36529;
}

/// 621.40 QI handler `0x180226D60` accepted version stamp for `NvAPI_Unnamed_4A1F6712` V1
/// (`0x48` bytes total).
pub const NVAPI_UNNAMED_4A1F6712_V1_STAMP: u32 = 0x0001_0048;

nvstruct! {
    /// `NvAPI_Unnamed_4A1F6712` V1 parameter struct (`0x48` bytes).
    ///
    /// Stamp at `+0` and the listed field offsets are proven; undescribed
    /// bytes are opaque/undecoded.
    pub struct NVAPI_UNNAMED_4A1F6712_V1 {
        /// Structure version/stamp.
        pub version: NvVersion,
        /// +0x04 byte tested with `test byte ptr [ptr + 4], 1`; other bits/semantics not decoded.
        pub flags: u8,
        /// Trailing `+0x05..+0x48` bytes; not decoded.
        pub reserved_05: Padding<[u8; 0x43]>,
    }
}

nvversion! { @=NVAPI_UNNAMED_4A1F6712 NVAPI_UNNAMED_4A1F6712_V1(1) = 0x48 }

nvapi! {
    pub type Unnamed_4A1F6712Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_4A1F6712) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_4A1F6712` (ID `0x4a1f6712`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x180226D60` gates on version stamp `0x10048`
    /// (`NVAPI_UNNAMED_4A1F6712_V1_STAMP`, V1, `0x48` bytes) at `+0`; other stamps
    /// are rejected. The byte at `+0x04` is tested for bit 0 (`test byte ptr [r15 + 4], 1`).
    ///
    /// Layout confidence: stamp/size and the `+0x04` byte flag are proven; the
    /// flag semantics and remaining 0x43 bytes are not decoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_4A1F6712;
}

/// 621.40 QI handler `0x18033DD40` accepted version stamp for `NvAPI_Unnamed_4B545875` V1
/// (`0x3288` bytes total).
pub const NVAPI_UNNAMED_4B545875_V1_STAMP: u32 = 0x0011_3288;

nvstruct! {
    /// `NvAPI_Unnamed_4B545875` V1 parameter struct (`0x3288` bytes).
    ///
    /// Only the version stamp at `+0` (`0x113288`) is proven; the
    /// `0x3284`-byte payload is opaque and not decoded.
    pub struct NVAPI_UNNAMED_4B545875_V1 {
        /// Structure version/stamp; use
        /// [`NVAPI_UNNAMED_4B545875_V1_STAMP`] (`0x113288`).
        pub version: NvVersion,
        /// Opaque payload (`0x3284` bytes); not decoded.
        pub payload: Array<[u8; 0x3284]>,
    }
}

nvversion! { @=NVAPI_UNNAMED_4B545875 NVAPI_UNNAMED_4B545875_V1(17) = 0x3288 }

nvapi! {
    pub type Unnamed_4B545875Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_4B545875) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_4B545875` (ID `0x4b545875`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x18033DD40` gates on version stamp `0x113288`
    /// (`NVAPI_UNNAMED_4B545875_V1_STAMP`, V17, `0x3288` bytes) at `+0`; other stamps are
    /// rejected. Layout confidence: header stamp and total size proven;
    /// payload beyond the stamp is opaque and not decoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_4B545875;
}

/// 621.40 QI handler `0x180249090` accepted version stamp for `NvAPI_Unnamed_5023CE11` V1
/// (`0x1C` bytes total).
pub const NVAPI_UNNAMED_5023CE11_V1_STAMP: u32 = 0x0001_001C;

nvstruct! {
    /// `NvAPI_Unnamed_5023CE11` V1 parameter struct (`0x1C` bytes).
    ///
    /// Only the version stamp at `+0` (`0x1001C`) is proven; the
    /// `0x18`-byte payload is opaque and not decoded.
    pub struct NVAPI_UNNAMED_5023CE11_V1 {
        /// Structure version/stamp; use
        /// [`NVAPI_UNNAMED_5023CE11_V1_STAMP`] (`0x1001C`).
        pub version: NvVersion,
        /// Opaque payload (`0x18` bytes); not decoded.
        pub payload: Array<[u8; 0x18]>,
    }
}

nvversion! { @=NVAPI_UNNAMED_5023CE11 NVAPI_UNNAMED_5023CE11_V1(1) = 0x1C }

nvapi! {
    pub type Unnamed_5023CE11Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_5023CE11) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_5023CE11` (ID `0x5023ce11`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x180249090` gates on version stamp `0x1001C`
    /// (`NVAPI_UNNAMED_5023CE11_V1_STAMP`, V1, `0x1C` bytes) at `+0`; other stamps are
    /// rejected. Layout confidence: header stamp and total size proven;
    /// payload beyond the stamp is opaque and not decoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_5023CE11;
}

/// 621.40 QI handler `0x180254C10` accepted version stamp for `NvAPI_Unnamed_53B22C68` V1
/// (`0x20` bytes total).
pub const NVAPI_UNNAMED_53B22C68_V1_STAMP: u32 = 0x0001_0020;

nvstruct! {
    /// `NvAPI_Unnamed_53B22C68` V1 parameter struct (`0x20` bytes).
    ///
    /// Only the version stamp at `+0` (`0x10020`) is proven; the
    /// `0x1C`-byte payload is opaque and not decoded.
    pub struct NVAPI_UNNAMED_53B22C68_V1 {
        /// Structure version/stamp; use
        /// [`NVAPI_UNNAMED_53B22C68_V1_STAMP`] (`0x10020`).
        pub version: NvVersion,
        /// Opaque payload (`0x1C` bytes); not decoded.
        pub payload: Array<[u8; 0x1C]>,
    }
}

nvversion! { @=NVAPI_UNNAMED_53B22C68 NVAPI_UNNAMED_53B22C68_V1(1) = 0x20 }

nvapi! {
    pub type Unnamed_53B22C68Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_53B22C68) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_53B22C68` (ID `0x53b22c68`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x180254C10` gates on version stamp `0x10020`
    /// (`NVAPI_UNNAMED_53B22C68_V1_STAMP`, V1, `0x20` bytes) at `+0`; other stamps are
    /// rejected. Layout confidence: header stamp and total size proven;
    /// payload beyond the stamp is opaque and not decoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_53B22C68;
}

/// 621.40 QI handler `0x180267A30` accepted version stamp for `NvAPI_Unnamed_5448648A` V1
/// (`0x1190` bytes total).
pub const NVAPI_UNNAMED_5448648A_V1_STAMP: u32 = 0x0001_1190;

nvstruct! {
    /// `NvAPI_Unnamed_5448648A` V1 parameter struct (`0x1190` bytes).
    ///
    /// Only the version stamp at `+0` (`0x11190`) is proven; the
    /// `0x118C`-byte payload is opaque and not decoded.
    pub struct NVAPI_UNNAMED_5448648A_V1 {
        /// Structure version/stamp; use
        /// [`NVAPI_UNNAMED_5448648A_V1_STAMP`] (`0x11190`).
        pub version: NvVersion,
        /// Opaque payload (`0x118C` bytes); not decoded.
        pub payload: Array<[u8; 0x118C]>,
    }
}

nvversion! { @=NVAPI_UNNAMED_5448648A NVAPI_UNNAMED_5448648A_V1(1) = 0x1190 }

nvapi! {
    pub type Unnamed_5448648AFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_5448648A) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_5448648A` (ID `0x5448648a`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x180267A30` gates on version stamp `0x11190`
    /// (`NVAPI_UNNAMED_5448648A_V1_STAMP`, V1, `0x1190` bytes) at `+0`; other stamps are
    /// rejected. Layout confidence: header stamp and total size proven;
    /// payload beyond the stamp is opaque and not decoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_5448648A;
}

/// 621.40 QI handler `0x18042AA40` accepted version stamp for `NvAPI_Unnamed_56C6B129` V1
/// (`0x108` bytes total).
pub const NVAPI_UNNAMED_56C6B129_V1_STAMP: u32 = 0x0001_0108;

nvstruct! {
    /// `NvAPI_Unnamed_56C6B129` V1 parameter struct (`0x108` bytes).
    ///
    /// Only the version stamp at `+0` (`0x10108`) is proven; the
    /// `0x104`-byte payload is opaque and not decoded.
    pub struct NVAPI_UNNAMED_56C6B129_V1 {
        /// Structure version/stamp; use
        /// [`NVAPI_UNNAMED_56C6B129_V1_STAMP`] (`0x10108`).
        pub version: NvVersion,
        /// Opaque payload (`0x104` bytes); not decoded.
        pub payload: Array<[u8; 0x104]>,
    }
}

nvversion! { @=NVAPI_UNNAMED_56C6B129 NVAPI_UNNAMED_56C6B129_V1(1) = 0x108 }

nvapi! {
    pub type Unnamed_56C6B129Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_56C6B129) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_56C6B129` (ID `0x56c6b129`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x18042AA40` gates on version stamp `0x10108`
    /// (`NVAPI_UNNAMED_56C6B129_V1_STAMP`, V1, `0x108` bytes) at `+0`; other stamps are
    /// rejected. Layout confidence: header stamp and total size proven;
    /// payload beyond the stamp is opaque and not decoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_56C6B129;
}

/// 621.40 QI handler `0x18042CED0` accepted version stamp for `NvAPI_Unnamed_5AD9E0F6` V1
/// (`0x14` bytes total).
pub const NVAPI_UNNAMED_5AD9E0F6_V1_STAMP: u32 = 0x0001_0014;

nvstruct! {
    /// `NvAPI_Unnamed_5AD9E0F6` V1 parameter struct (`0x14` bytes).
    ///
    /// Only the version stamp at `+0` (`0x10014`) is proven; the
    /// `0x10`-byte payload is opaque and not decoded.
    pub struct NVAPI_UNNAMED_5AD9E0F6_V1 {
        /// Structure version/stamp; use
        /// [`NVAPI_UNNAMED_5AD9E0F6_V1_STAMP`] (`0x10014`).
        pub version: NvVersion,
        /// Opaque payload (`0x10` bytes); not decoded.
        pub payload: Array<[u8; 0x10]>,
    }
}

nvversion! { @=NVAPI_UNNAMED_5AD9E0F6 NVAPI_UNNAMED_5AD9E0F6_V1(1) = 0x14 }

nvapi! {
    pub type Unnamed_5AD9E0F6Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_5AD9E0F6) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_5AD9E0F6` (ID `0x5ad9e0f6`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x18042CED0` gates on version stamp `0x10014`
    /// (`NVAPI_UNNAMED_5AD9E0F6_V1_STAMP`, V1, `0x14` bytes) at `+0`; other stamps are
    /// rejected. Layout confidence: header stamp and total size proven;
    /// payload beyond the stamp is opaque and not decoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_5AD9E0F6;
}

/// 621.40 QI handler `0x1801E9C70` accepted version stamp for `NvAPI_Unnamed_5D73BB2F` V1
/// (`0x28` bytes total).
pub const NVAPI_UNNAMED_5D73BB2F_V1_STAMP: u32 = 0x0001_0028;

nvstruct! {
    /// `NvAPI_Unnamed_5D73BB2F` V1 parameter struct (`0x28` bytes).
    ///
    /// Only the version stamp at `+0` (`0x10028`) is proven; the
    /// `0x24`-byte payload is opaque and not decoded.
    pub struct NVAPI_UNNAMED_5D73BB2F_V1 {
        /// Structure version/stamp; use
        /// [`NVAPI_UNNAMED_5D73BB2F_V1_STAMP`] (`0x10028`).
        pub version: NvVersion,
        /// Opaque payload (`0x24` bytes); not decoded.
        pub payload: Array<[u8; 0x24]>,
    }
}

nvversion! { @=NVAPI_UNNAMED_5D73BB2F NVAPI_UNNAMED_5D73BB2F_V1(1) = 0x28 }

nvapi! {
    pub type Unnamed_5D73BB2FFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_5D73BB2F) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_5D73BB2F` (ID `0x5d73bb2f`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x1801E9C70` gates on version stamp `0x10028`
    /// (`NVAPI_UNNAMED_5D73BB2F_V1_STAMP`, V1, `0x28` bytes) at `+0`; other stamps are
    /// rejected. Layout confidence: header stamp and total size proven;
    /// payload beyond the stamp is opaque and not decoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_5D73BB2F;
}

/// 621.40 QI handler `0x1802204C0` accepted version stamp for `NvAPI_Unnamed_5DA882DE` V1
/// (`0x77EC` bytes total).
pub const NVAPI_UNNAMED_5DA882DE_V1_STAMP: u32 = 0x0001_77EC;

nvstruct! {
    /// `NvAPI_Unnamed_5DA882DE` V1 parameter struct (`0x77EC` bytes).
    ///
    /// Only the version stamp at `+0` (`0x177EC`) is proven; the
    /// `0x77E8`-byte payload is opaque and not decoded.
    pub struct NVAPI_UNNAMED_5DA882DE_V1 {
        /// Structure version/stamp; use
        /// [`NVAPI_UNNAMED_5DA882DE_V1_STAMP`] (`0x177EC`).
        pub version: NvVersion,
        /// Opaque payload (`0x77E8` bytes); not decoded.
        pub payload: Array<[u8; 0x77E8]>,
    }
}

nvversion! { @=NVAPI_UNNAMED_5DA882DE NVAPI_UNNAMED_5DA882DE_V1(1) = 0x77EC }

nvapi! {
    pub type Unnamed_5DA882DEFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_5DA882DE) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_5DA882DE` (ID `0x5da882de`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x1802204C0` gates on version stamp `0x177EC`
    /// (`NVAPI_UNNAMED_5DA882DE_V1_STAMP`, V1, `0x77EC` bytes) at `+0`; other stamps are
    /// rejected. Layout confidence: header stamp and total size proven;
    /// payload beyond the stamp is opaque and not decoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_5DA882DE;
}

/// 621.40 QI handler `0x1801C5B10` accepted version stamp for `NvAPI_Unnamed_5E903070` V1
/// (`0xC` bytes total).
pub const NVAPI_UNNAMED_5E903070_V1_STAMP: u32 = 0x0001_000C;

nvstruct! {
    /// `NvAPI_Unnamed_5E903070` V1 parameter struct (`0xC` bytes).
    ///
    /// Only the version stamp at `+0` (`0x1000C`) is proven; the
    /// `0x8`-byte payload is opaque and not decoded.
    pub struct NVAPI_UNNAMED_5E903070_V1 {
        /// Structure version/stamp; use
        /// [`NVAPI_UNNAMED_5E903070_V1_STAMP`] (`0x1000C`).
        pub version: NvVersion,
        /// Opaque payload (`0x8` bytes); not decoded.
        pub payload: Array<[u8; 0x8]>,
    }
}

nvversion! { @=NVAPI_UNNAMED_5E903070 NVAPI_UNNAMED_5E903070_V1(1) = 0xC }

nvapi! {
    pub type Unnamed_5E903070Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_5E903070) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_5E903070` (ID `0x5e903070`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x1801C5B10` gates on version stamp `0x1000C`
    /// (`NVAPI_UNNAMED_5E903070_V1_STAMP`, V1, `0xC` bytes) at `+0`; other stamps are
    /// rejected. Layout confidence: header stamp and total size proven;
    /// payload beyond the stamp is opaque and not decoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_5E903070;
}

/// 621.40 QI handler `0x180245C70` accepted version stamp for `NvAPI_Unnamed_5ECA7EE0` V1
/// (`0x14` bytes total).
pub const NVAPI_UNNAMED_5ECA7EE0_V1_STAMP: u32 = 0x0001_0014;

nvstruct! {
    /// `NvAPI_Unnamed_5ECA7EE0` V1 parameter struct (`0x14` bytes).
    ///
    /// Stamp at `+0` and the listed field offsets are proven; undescribed
    /// bytes are opaque/undecoded.
    pub struct NVAPI_UNNAMED_5ECA7EE0_V1 {
        /// Structure version/stamp.
        pub version: NvVersion,
        /// +0x04 dword compared to 1 in the handler; semantics not decoded.
        pub field_04: u32,
        /// Trailing `+0x08..+0x14` bytes; not decoded.
        pub reserved_08: Padding<[u8; 0x0C]>,
    }
}

nvversion! { @=NVAPI_UNNAMED_5ECA7EE0 NVAPI_UNNAMED_5ECA7EE0_V1(1) = 0x14 }

nvapi! {
    pub type Unnamed_5ECA7EE0Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_5ECA7EE0) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_5ECA7EE0` (ID `0x5eca7ee0`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x180245C70` gates on version stamp `0x10014`
    /// (`NVAPI_UNNAMED_5ECA7EE0_V1_STAMP`, V1, `0x14` bytes) at `+0`; other stamps
    /// are rejected. The dword at `+0x04` is compared to 1.
    ///
    /// Layout confidence: stamp/size and the `+0x04` dword offset are proven;
    /// field semantics and the trailing 12 bytes are not decoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_5ECA7EE0;
}

/// 621.40 QI handler `0x18024AA80` accepted version stamp for `NvAPI_Unnamed_5FE7C031` V1
/// (`0x18` bytes total).
pub const NVAPI_UNNAMED_5FE7C031_V1_STAMP: u32 = 0x0001_0018;

nvstruct! {
    /// `NvAPI_Unnamed_5FE7C031` V1 parameter struct (`0x18` bytes).
    ///
    /// Stamp at `+0` and the listed field offsets are proven; undescribed
    /// bytes are opaque/undecoded.
    pub struct NVAPI_UNNAMED_5FE7C031_V1 {
        /// Structure version/stamp.
        pub version: NvVersion,
        /// +0x04 dword compared to 1 in the handler; semantics not decoded.
        pub field_04: u32,
        /// Trailing `+0x08..+0x18` bytes; not decoded.
        pub reserved_08: Padding<[u8; 0x10]>,
    }
}

nvversion! { @=NVAPI_UNNAMED_5FE7C031 NVAPI_UNNAMED_5FE7C031_V1(1) = 0x18 }

nvapi! {
    pub type Unnamed_5FE7C031Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_5FE7C031) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_5FE7C031` (ID `0x5fe7c031`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x18024AA80` gates on version stamp `0x10018`
    /// (`NVAPI_UNNAMED_5FE7C031_V1_STAMP`, V1, `0x18` bytes) at `+0`; other stamps
    /// are rejected. The dword at `+0x04` is compared to 1.
    ///
    /// Layout confidence: stamp/size and the `+0x04` dword offset are proven;
    /// field semantics and the trailing 16 bytes are not decoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_5FE7C031;
}

/// 621.40 QI handler `0x1802AAF40` accepted version stamp for `NvAPI_Unnamed_653987ED` V1
/// (`0xB18` bytes total).
pub const NVAPI_UNNAMED_653987ED_V1_STAMP: u32 = 0x0005_0B18;

nvstruct! {
    /// `NvAPI_Unnamed_653987ED` V1 parameter struct (`0xB18` bytes).
    ///
    /// Only the version stamp at `+0` (`0x50B18`) is proven; the
    /// `0xB14`-byte payload is opaque and not decoded.
    pub struct NVAPI_UNNAMED_653987ED_V1 {
        /// Structure version/stamp; use
        /// [`NVAPI_UNNAMED_653987ED_V1_STAMP`] (`0x50B18`).
        pub version: NvVersion,
        /// Opaque payload (`0xB14` bytes); not decoded.
        pub payload: Array<[u8; 0xB14]>,
    }
}

nvversion! { @=NVAPI_UNNAMED_653987ED NVAPI_UNNAMED_653987ED_V1(5) = 0xB18 }

nvapi! {
    pub type Unnamed_653987EDFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_653987ED) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_653987ED` (ID `0x653987ed`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x1802AAF40` gates on version stamp `0x50B18`
    /// (`NVAPI_UNNAMED_653987ED_V1_STAMP`, V5, `0xB18` bytes) at `+0`; other stamps are
    /// rejected. Layout confidence: header stamp and total size proven;
    /// payload beyond the stamp is opaque and not decoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_653987ED;
}

/// 621.40 QI handler `0x18020CD90` accepted version stamp for `NvAPI_Unnamed_65AF1E25` V1
/// (`0x101C` bytes total).
pub const NVAPI_UNNAMED_65AF1E25_V1_STAMP: u32 = 0x0001_101C;

nvstruct! {
    /// `NvAPI_Unnamed_65AF1E25` V1 parameter struct (`0x101C` bytes).
    ///
    /// Only the version stamp at `+0` (`0x1101C`) is proven; the
    /// `0x1018`-byte payload is opaque and not decoded.
    pub struct NVAPI_UNNAMED_65AF1E25_V1 {
        /// Structure version/stamp; use
        /// [`NVAPI_UNNAMED_65AF1E25_V1_STAMP`] (`0x1101C`).
        pub version: NvVersion,
        /// Opaque payload (`0x1018` bytes); not decoded.
        pub payload: Array<[u8; 0x1018]>,
    }
}

nvversion! { @=NVAPI_UNNAMED_65AF1E25 NVAPI_UNNAMED_65AF1E25_V1(1) = 0x101C }

nvapi! {
    pub type Unnamed_65AF1E25Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_65AF1E25) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_65AF1E25` (ID `0x65af1e25`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x18020CD90` gates on version stamp `0x1101C`
    /// (`NVAPI_UNNAMED_65AF1E25_V1_STAMP`, V1, `0x101C` bytes) at `+0`; other stamps are
    /// rejected. Layout confidence: header stamp and total size proven;
    /// payload beyond the stamp is opaque and not decoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_65AF1E25;
}

/// 621.40 QI handler `0x180186A70` accepted version stamp for `NvAPI_Unnamed_66BC2DE4` V1
/// (`0xC` bytes total).
pub const NVAPI_UNNAMED_66BC2DE4_V1_STAMP: u32 = 0x0001_000C;

nvstruct! {
    /// `NvAPI_Unnamed_66BC2DE4` V1 parameter struct (`0xC` bytes).
    ///
    /// Only the version stamp at `+0` (`0x1000C`) is proven; the
    /// `0x8`-byte payload is opaque and not decoded.
    pub struct NVAPI_UNNAMED_66BC2DE4_V1 {
        /// Structure version/stamp; use
        /// [`NVAPI_UNNAMED_66BC2DE4_V1_STAMP`] (`0x1000C`).
        pub version: NvVersion,
        /// Opaque payload (`0x8` bytes); not decoded.
        pub payload: Array<[u8; 0x8]>,
    }
}

nvversion! { @=NVAPI_UNNAMED_66BC2DE4 NVAPI_UNNAMED_66BC2DE4_V1(1) = 0xC }

nvapi! {
    pub type Unnamed_66BC2DE4Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_66BC2DE4) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_66BC2DE4` (ID `0x66bc2de4`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x180186A70` gates on version stamp `0x1000C`
    /// (`NVAPI_UNNAMED_66BC2DE4_V1_STAMP`, V1, `0xC` bytes) at `+0`; other stamps are
    /// rejected. Layout confidence: header stamp and total size proven;
    /// payload beyond the stamp is opaque and not decoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_66BC2DE4;
}

/// 621.40 QI handler `0x180429F40` accepted version stamp for `NvAPI_Unnamed_6788D350` V1
/// (`0x108` bytes total).
pub const NVAPI_UNNAMED_6788D350_V1_STAMP: u32 = 0x0001_0108;

nvstruct! {
    /// `NvAPI_Unnamed_6788D350` V1 parameter struct (`0x108` bytes).
    ///
    /// Only the version stamp at `+0` (`0x10108`) is proven; the
    /// `0x104`-byte payload is opaque and not decoded.
    pub struct NVAPI_UNNAMED_6788D350_V1 {
        /// Structure version/stamp; use
        /// [`NVAPI_UNNAMED_6788D350_V1_STAMP`] (`0x10108`).
        pub version: NvVersion,
        /// Opaque payload (`0x104` bytes); not decoded.
        pub payload: Array<[u8; 0x104]>,
    }
}

nvversion! { @=NVAPI_UNNAMED_6788D350 NVAPI_UNNAMED_6788D350_V1(1) = 0x108 }

nvapi! {
    pub type Unnamed_6788D350Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_6788D350) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_6788D350` (ID `0x6788d350`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x180429F40` gates on version stamp `0x10108`
    /// (`NVAPI_UNNAMED_6788D350_V1_STAMP`, V1, `0x108` bytes) at `+0`; other stamps are
    /// rejected. Layout confidence: header stamp and total size proven;
    /// payload beyond the stamp is opaque and not decoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_6788D350;
}

/// 621.40 QI handler `0x1801C6E80` accepted V1 (legacy) version stamp.
pub const NVAPI_UNNAMED_68F9DB5B_V1_STAMP: u32 = 0x0001_3820;
/// 621.40 QI handler `0x1801C6E80` accepted V2 (current) version stamp.
pub const NVAPI_UNNAMED_68F9DB5B_V2_STAMP: u32 = 0x0002_E428;

nvstruct! {
    /// `NvAPI_Unnamed_68F9DB5B` V1 legacy parameter struct (`0x3820` bytes).
    ///
    /// Only the stamp and the copied prefix fields (`+0x08`, `+0x10..+0x1F`)
    /// are proven; the remaining payload is opaque/undecoded.
    pub struct NVAPI_UNNAMED_68F9DB5B_V1 {
        /// Structure version/stamp.
        pub version: NvVersion,
        /// Opaque `+0x04..+0x08` header bytes.
        pub reserved_04: Padding<[u8; 0x04]>,
        /// +0x08 dword; copied to V2 `+0xE028` during the legacy upgrade.
        pub field_08: u32,
        /// Opaque `+0x0C..+0x10` header bytes.
        pub reserved_0C: Padding<[u8; 0x04]>,
        /// +0x10..+0x20 bytes; copied during the legacy upgrade.
        pub field_10: Array<[u8; 0x10]>,
        /// Opaque legacy tail `+0x20..+0x3820`.
        pub tail: Padding<[u8; 0x3800]>,
    }
}

nvstruct! {
    /// `NvAPI_Unnamed_68F9DB5B` V2 current parameter struct (`0xE428` bytes).
    ///
    /// Stamp, copied prefix fields, the `+0xE020` count check and the
    /// `+0xE028` upgrade target are proven; remaining bytes are opaque.
    pub struct NVAPI_UNNAMED_68F9DB5B_V2 {
        /// Structure version/stamp.
        pub version: NvVersion,
        /// Opaque `+0x04..+0x08` header bytes.
        pub reserved_04: Padding<[u8; 0x04]>,
        /// +0x08 dword; copied from V1 `+0x08` during the legacy upgrade.
        pub field_08: u32,
        /// Opaque `+0x0C..+0x10` header bytes.
        pub reserved_0C: Padding<[u8; 0x04]>,
        /// +0x10..+0x20 bytes; copied from V1 during the legacy upgrade.
        pub field_10: Array<[u8; 0x10]>,
        /// Opaque body `+0x20..+0xE020`.
        pub body: Padding<[u8; 0xE000]>,
        /// +0xE020 count; V2 requires `1..=0x80`; set to 1 during V1 upgrade.
        pub count_E020: u32,
        /// Opaque `+0xE024` dword.
        pub reserved_E024: u32,
        /// +0xE028 dword; receives V1 `+0x08` during the legacy upgrade.
        pub field_E028: u32,
        /// Opaque tail `+0xE02C..+0xE428`.
        pub tail: Padding<[u8; 0x3FC]>,
    }
}

nvversion! { NVAPI_UNNAMED_68F9DB5B_V1(1) = 0x3820 }
nvversion! { @=NVAPI_UNNAMED_68F9DB5B NVAPI_UNNAMED_68F9DB5B_V2(2) = 0xE428 }

nvapi! {
    pub type Unnamed_68F9DB5BFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_68F9DB5B) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_68F9DB5B` (ID `0x68f9db5b`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x1801C6E80` accepts stamps `0x13820` (V1 legacy,
    /// `0x3820` bytes; `NVAPI_UNNAMED_68F9DB5B_V1_STAMP`) and `0x2E428` (V2
    /// current, `0xE428` bytes; `NVAPI_UNNAMED_68F9DB5B_V2_STAMP`) at `+0`;
    /// other stamps error. A V1 call is upgraded into a zeroed `0xE428`-byte V2
    /// buffer: stamp at `+0`, V1 fields `+8` and `+0x10..+0x1F` copied, V2
    /// `+0xE020` set to 1 and `+0xE028` set from V1 `+8`. For V2 the dword at
    /// `+0xE020` is validated as a count in `1..=0x80`; V1 skips that check.
    /// Default writes the V2 stamp `0x2E428`.
    ///
    /// Layout confidence: both tier sizes, the observed field offsets (`+8`,
    /// `+0x10..+0x1F`, `+0xE020`, `+0xE028`) and the legacy upgrade are proven;
    /// the copied field meanings and the remaining payload are not decoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_68F9DB5B;
}

/// 621.40 QI handler `0x18033BA40` accepted version stamp for `NvAPI_Unnamed_6A457201` V1
/// (`0xA188` bytes total).
pub const NVAPI_UNNAMED_6A457201_V1_STAMP: u32 = 0x0001_A188;

nvstruct! {
    /// `NvAPI_Unnamed_6A457201` V1 parameter struct (`0xA188` bytes).
    ///
    /// Only the version stamp at `+0` (`0x1A188`) is proven; the
    /// `0xA184`-byte payload is opaque and not decoded.
    pub struct NVAPI_UNNAMED_6A457201_V1 {
        /// Structure version/stamp; use
        /// [`NVAPI_UNNAMED_6A457201_V1_STAMP`] (`0x1A188`).
        pub version: NvVersion,
        /// Opaque payload (`0xA184` bytes); not decoded.
        pub payload: Array<[u8; 0xA184]>,
    }
}

nvversion! { @=NVAPI_UNNAMED_6A457201 NVAPI_UNNAMED_6A457201_V1(1) = 0xA188 }

nvapi! {
    pub type Unnamed_6A457201Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_6A457201) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_6A457201` (ID `0x6a457201`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x18033BA40` gates on version stamp `0x1A188`
    /// (`NVAPI_UNNAMED_6A457201_V1_STAMP`, V1, `0xA188` bytes) at `+0`; other stamps are
    /// rejected. Layout confidence: header stamp and total size proven;
    /// payload beyond the stamp is opaque and not decoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_6A457201;
}

/// 621.40 QI handler `0x180429990` accepted version stamp for `NvAPI_Unnamed_6A7179AC` V1
/// (`0x108` bytes total).
pub const NVAPI_UNNAMED_6A7179AC_V1_STAMP: u32 = 0x0001_0108;

nvstruct! {
    /// `NvAPI_Unnamed_6A7179AC` V1 parameter struct (`0x108` bytes).
    ///
    /// Only the version stamp at `+0` (`0x10108`) is proven; the
    /// `0x104`-byte payload is opaque and not decoded.
    pub struct NVAPI_UNNAMED_6A7179AC_V1 {
        /// Structure version/stamp; use
        /// [`NVAPI_UNNAMED_6A7179AC_V1_STAMP`] (`0x10108`).
        pub version: NvVersion,
        /// Opaque payload (`0x104` bytes); not decoded.
        pub payload: Array<[u8; 0x104]>,
    }
}

nvversion! { @=NVAPI_UNNAMED_6A7179AC NVAPI_UNNAMED_6A7179AC_V1(1) = 0x108 }

nvapi! {
    pub type Unnamed_6A7179ACFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_6A7179AC) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_6A7179AC` (ID `0x6a7179ac`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x180429990` gates on version stamp `0x10108`
    /// (`NVAPI_UNNAMED_6A7179AC_V1_STAMP`, V1, `0x108` bytes) at `+0`; other stamps are
    /// rejected. Layout confidence: header stamp and total size proven;
    /// payload beyond the stamp is opaque and not decoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_6A7179AC;
}

/// 621.40 QI handler `0x180246CC0` accepted version stamp for `NvAPI_Unnamed_7174AB29` V1
/// (`0xC` bytes total).
pub const NVAPI_UNNAMED_7174AB29_V1_STAMP: u32 = 0x0001_000C;

nvstruct! {
    /// `NvAPI_Unnamed_7174AB29` V1 parameter struct (`0xC` bytes).
    ///
    /// Only the version stamp at `+0` (`0x1000C`) is proven; the
    /// `0x8`-byte payload is opaque and not decoded.
    pub struct NVAPI_UNNAMED_7174AB29_V1 {
        /// Structure version/stamp; use
        /// [`NVAPI_UNNAMED_7174AB29_V1_STAMP`] (`0x1000C`).
        pub version: NvVersion,
        /// Opaque payload (`0x8` bytes); not decoded.
        pub payload: Array<[u8; 0x8]>,
    }
}

nvversion! { @=NVAPI_UNNAMED_7174AB29 NVAPI_UNNAMED_7174AB29_V1(1) = 0xC }

nvapi! {
    pub type Unnamed_7174AB29Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_7174AB29) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_7174AB29` (ID `0x7174ab29`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x180246CC0` gates on version stamp `0x1000C`
    /// (`NVAPI_UNNAMED_7174AB29_V1_STAMP`, V1, `0xC` bytes) at `+0`; other stamps are
    /// rejected. Layout confidence: header stamp and total size proven;
    /// payload beyond the stamp is opaque and not decoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_7174AB29;
}

/// 621.40 QI handler `0x1802AB7A0` accepted version stamp for `NvAPI_Unnamed_772C7C8D` V1
/// (`0xCCC0` bytes total).
pub const NVAPI_UNNAMED_772C7C8D_V1_STAMP: u32 = 0x0007_CCC0;

nvstruct! {
    /// `NvAPI_Unnamed_772C7C8D` V1 parameter struct (`0xCCC0` bytes).
    ///
    /// Only the version stamp at `+0` (`0x7CCC0`) is proven; the
    /// `0xCCBC`-byte payload is opaque and not decoded.
    pub struct NVAPI_UNNAMED_772C7C8D_V1 {
        /// Structure version/stamp; use
        /// [`NVAPI_UNNAMED_772C7C8D_V1_STAMP`] (`0x7CCC0`).
        pub version: NvVersion,
        /// Opaque payload (`0xCCBC` bytes); not decoded.
        pub payload: Array<[u8; 0xCCBC]>,
    }
}

nvversion! { @=NVAPI_UNNAMED_772C7C8D NVAPI_UNNAMED_772C7C8D_V1(7) = 0xCCC0 }

nvapi! {
    pub type Unnamed_772C7C8DFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_772C7C8D) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_772C7C8D` (ID `0x772c7c8d`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x1802AB7A0` gates on version stamp `0x7CCC0`
    /// (`NVAPI_UNNAMED_772C7C8D_V1_STAMP`, V7, `0xCCC0` bytes) at `+0`; other stamps are
    /// rejected. Layout confidence: header stamp and total size proven;
    /// payload beyond the stamp is opaque and not decoded.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_772C7C8D;
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::{offset_of, size_of};

    #[test]
    fn single_tier_stamps_sizes_and_defaults() {
        assert_eq!(size_of::<NVAPI_UNNAMED_022A5282>(), 0x108);
        assert_eq!(offset_of!(NVAPI_UNNAMED_022A5282, version), 0);
        assert_eq!(NVAPI_UNNAMED_022A5282_V1_STAMP, 0x0001_0108);
        assert_eq!(
            NvVersion::new(size_of::<NVAPI_UNNAMED_022A5282>(), 1).data,
            NVAPI_UNNAMED_022A5282_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_022A5282::default().version.data,
            NVAPI_UNNAMED_022A5282_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_049F7595>(), 0xC);
        assert_eq!(offset_of!(NVAPI_UNNAMED_049F7595, version), 0);
        assert_eq!(NVAPI_UNNAMED_049F7595_V1_STAMP, 0x0001_000C);
        assert_eq!(
            NvVersion::new(size_of::<NVAPI_UNNAMED_049F7595>(), 1).data,
            NVAPI_UNNAMED_049F7595_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_049F7595::default().version.data,
            NVAPI_UNNAMED_049F7595_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_0B14A837>(), 0xC);
        assert_eq!(offset_of!(NVAPI_UNNAMED_0B14A837, version), 0);
        assert_eq!(NVAPI_UNNAMED_0B14A837_V1_STAMP, 0x0001_000C);
        assert_eq!(
            NvVersion::new(size_of::<NVAPI_UNNAMED_0B14A837>(), 1).data,
            NVAPI_UNNAMED_0B14A837_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_0B14A837::default().version.data,
            NVAPI_UNNAMED_0B14A837_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_0B4B33D7>(), 0x28);
        assert_eq!(offset_of!(NVAPI_UNNAMED_0B4B33D7, version), 0);
        assert_eq!(NVAPI_UNNAMED_0B4B33D7_V1_STAMP, 0x0001_0028);
        assert_eq!(
            NvVersion::new(size_of::<NVAPI_UNNAMED_0B4B33D7>(), 1).data,
            NVAPI_UNNAMED_0B4B33D7_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_0B4B33D7::default().version.data,
            NVAPI_UNNAMED_0B4B33D7_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_0E23D347>(), 0x8908);
        assert_eq!(offset_of!(NVAPI_UNNAMED_0E23D347, version), 0);
        assert_eq!(NVAPI_UNNAMED_0E23D347_V1_STAMP, 0x0001_8908);
        assert_eq!(
            NvVersion::new(size_of::<NVAPI_UNNAMED_0E23D347>(), 1).data,
            NVAPI_UNNAMED_0E23D347_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_0E23D347::default().version.data,
            NVAPI_UNNAMED_0E23D347_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_0EF68E1F>(), 0xA188);
        assert_eq!(offset_of!(NVAPI_UNNAMED_0EF68E1F, version), 0);
        assert_eq!(NVAPI_UNNAMED_0EF68E1F_V1_STAMP, 0x0001_A188);
        assert_eq!(
            NvVersion::new(size_of::<NVAPI_UNNAMED_0EF68E1F>(), 1).data,
            NVAPI_UNNAMED_0EF68E1F_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_0EF68E1F::default().version.data,
            NVAPI_UNNAMED_0EF68E1F_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_0FDEE285>(), 0x2340);
        assert_eq!(offset_of!(NVAPI_UNNAMED_0FDEE285, version), 0);
        assert_eq!(NVAPI_UNNAMED_0FDEE285_V1_STAMP, 0x0001_2340);
        assert_eq!(
            NvVersion::new(size_of::<NVAPI_UNNAMED_0FDEE285>(), 1).data,
            NVAPI_UNNAMED_0FDEE285_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_0FDEE285::default().version.data,
            NVAPI_UNNAMED_0FDEE285_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_115A8DFE>(), 0xC);
        assert_eq!(offset_of!(NVAPI_UNNAMED_115A8DFE, version), 0);
        assert_eq!(NVAPI_UNNAMED_115A8DFE_V1_STAMP, 0x0001_000C);
        assert_eq!(
            NvVersion::new(size_of::<NVAPI_UNNAMED_115A8DFE>(), 1).data,
            NVAPI_UNNAMED_115A8DFE_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_115A8DFE::default().version.data,
            NVAPI_UNNAMED_115A8DFE_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_15D9BFB9>(), 0x8C);
        assert_eq!(offset_of!(NVAPI_UNNAMED_15D9BFB9, version), 0);
        assert_eq!(NVAPI_UNNAMED_15D9BFB9_V1_STAMP, 0x0001_008C);
        assert_eq!(
            NvVersion::new(size_of::<NVAPI_UNNAMED_15D9BFB9>(), 1).data,
            NVAPI_UNNAMED_15D9BFB9_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_15D9BFB9::default().version.data,
            NVAPI_UNNAMED_15D9BFB9_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_15E6FA94>(), 0x110C);
        assert_eq!(offset_of!(NVAPI_UNNAMED_15E6FA94, version), 0);
        assert_eq!(NVAPI_UNNAMED_15E6FA94_V1_STAMP, 0x0001_110C);
        assert_eq!(
            NvVersion::new(size_of::<NVAPI_UNNAMED_15E6FA94>(), 1).data,
            NVAPI_UNNAMED_15E6FA94_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_15E6FA94::default().version.data,
            NVAPI_UNNAMED_15E6FA94_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_1A102DFB>(), 0x14);
        assert_eq!(offset_of!(NVAPI_UNNAMED_1A102DFB, version), 0);
        assert_eq!(NVAPI_UNNAMED_1A102DFB_V1_STAMP, 0x0001_0014);
        assert_eq!(
            NvVersion::new(size_of::<NVAPI_UNNAMED_1A102DFB>(), 1).data,
            NVAPI_UNNAMED_1A102DFB_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_1A102DFB::default().version.data,
            NVAPI_UNNAMED_1A102DFB_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_1C926993>(), 0x38);
        assert_eq!(offset_of!(NVAPI_UNNAMED_1C926993, version), 0);
        assert_eq!(NVAPI_UNNAMED_1C926993_V1_STAMP, 0x0001_0038);
        assert_eq!(
            NvVersion::new(size_of::<NVAPI_UNNAMED_1C926993>(), 1).data,
            NVAPI_UNNAMED_1C926993_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_1C926993::default().version.data,
            NVAPI_UNNAMED_1C926993_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_26E803B8>(), 0x108);
        assert_eq!(offset_of!(NVAPI_UNNAMED_26E803B8, version), 0);
        assert_eq!(NVAPI_UNNAMED_26E803B8_V1_STAMP, 0x0001_0108);
        assert_eq!(
            NvVersion::new(size_of::<NVAPI_UNNAMED_26E803B8>(), 1).data,
            NVAPI_UNNAMED_26E803B8_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_26E803B8::default().version.data,
            NVAPI_UNNAMED_26E803B8_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_27A77671>(), 0x10);
        assert_eq!(offset_of!(NVAPI_UNNAMED_27A77671, version), 0);
        assert_eq!(NVAPI_UNNAMED_27A77671_V1_STAMP, 0x0001_0010);
        assert_eq!(
            NvVersion::new(size_of::<NVAPI_UNNAMED_27A77671>(), 1).data,
            NVAPI_UNNAMED_27A77671_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_27A77671::default().version.data,
            NVAPI_UNNAMED_27A77671_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_29575DC3>(), 0x300C);
        assert_eq!(offset_of!(NVAPI_UNNAMED_29575DC3, version), 0);
        assert_eq!(NVAPI_UNNAMED_29575DC3_V1_STAMP, 0x0001_300C);
        assert_eq!(
            NvVersion::new(size_of::<NVAPI_UNNAMED_29575DC3>(), 1).data,
            NVAPI_UNNAMED_29575DC3_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_29575DC3::default().version.data,
            NVAPI_UNNAMED_29575DC3_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_2A34DF25>(), 0xA188);
        assert_eq!(offset_of!(NVAPI_UNNAMED_2A34DF25, version), 0);
        assert_eq!(NVAPI_UNNAMED_2A34DF25_V1_STAMP, 0x0001_A188);
        assert_eq!(
            NvVersion::new(size_of::<NVAPI_UNNAMED_2A34DF25>(), 1).data,
            NVAPI_UNNAMED_2A34DF25_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_2A34DF25::default().version.data,
            NVAPI_UNNAMED_2A34DF25_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_2C5A2275>(), 0xA388);
        assert_eq!(offset_of!(NVAPI_UNNAMED_2C5A2275, version), 0);
        assert_eq!(NVAPI_UNNAMED_2C5A2275_V1_STAMP, 0x0001_A388);
        assert_eq!(
            NvVersion::new(size_of::<NVAPI_UNNAMED_2C5A2275>(), 1).data,
            NVAPI_UNNAMED_2C5A2275_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_2C5A2275::default().version.data,
            NVAPI_UNNAMED_2C5A2275_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_2D6CA891>(), 0x1B10);
        assert_eq!(offset_of!(NVAPI_UNNAMED_2D6CA891, version), 0);
        assert_eq!(NVAPI_UNNAMED_2D6CA891_V1_STAMP, 0x0001_1B10);
        assert_eq!(
            NvVersion::new(size_of::<NVAPI_UNNAMED_2D6CA891>(), 1).data,
            NVAPI_UNNAMED_2D6CA891_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_2D6CA891::default().version.data,
            NVAPI_UNNAMED_2D6CA891_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_311BEE83>(), 0x8C);
        assert_eq!(offset_of!(NVAPI_UNNAMED_311BEE83, version), 0);
        assert_eq!(NVAPI_UNNAMED_311BEE83_V1_STAMP, 0x0001_008C);
        assert_eq!(
            NvVersion::new(size_of::<NVAPI_UNNAMED_311BEE83>(), 1).data,
            NVAPI_UNNAMED_311BEE83_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_311BEE83::default().version.data,
            NVAPI_UNNAMED_311BEE83_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_3124ABAE>(), 0x110C);
        assert_eq!(offset_of!(NVAPI_UNNAMED_3124ABAE, version), 0);
        assert_eq!(NVAPI_UNNAMED_3124ABAE_V1_STAMP, 0x0001_110C);
        assert_eq!(
            NvVersion::new(size_of::<NVAPI_UNNAMED_3124ABAE>(), 1).data,
            NVAPI_UNNAMED_3124ABAE_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_3124ABAE::default().version.data,
            NVAPI_UNNAMED_3124ABAE_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_32EA3B65>(), 0x950C);
        assert_eq!(offset_of!(NVAPI_UNNAMED_32EA3B65, version), 0);
        assert_eq!(NVAPI_UNNAMED_32EA3B65_V1_STAMP, 0x0001_950C);
        assert_eq!(
            NvVersion::new(size_of::<NVAPI_UNNAMED_32EA3B65>(), 1).data,
            NVAPI_UNNAMED_32EA3B65_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_32EA3B65::default().version.data,
            NVAPI_UNNAMED_32EA3B65_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_39545A7D>(), 0x334C);
        assert_eq!(offset_of!(NVAPI_UNNAMED_39545A7D, version), 0);
        assert_eq!(NVAPI_UNNAMED_39545A7D_V1_STAMP, 0x0001_334C);
        assert_eq!(
            NvVersion::new(size_of::<NVAPI_UNNAMED_39545A7D>(), 1).data,
            NVAPI_UNNAMED_39545A7D_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_39545A7D::default().version.data,
            NVAPI_UNNAMED_39545A7D_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_3BB50E77>(), 0xA38C);
        assert_eq!(offset_of!(NVAPI_UNNAMED_3BB50E77, version), 0);
        assert_eq!(NVAPI_UNNAMED_3BB50E77_V1_STAMP, 0x0001_A38C);
        assert_eq!(
            NvVersion::new(size_of::<NVAPI_UNNAMED_3BB50E77>(), 1).data,
            NVAPI_UNNAMED_3BB50E77_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_3BB50E77::default().version.data,
            NVAPI_UNNAMED_3BB50E77_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_3FC4D4C8>(), 0xD48);
        assert_eq!(offset_of!(NVAPI_UNNAMED_3FC4D4C8, version), 0);
        assert_eq!(NVAPI_UNNAMED_3FC4D4C8_V1_STAMP, 0x0001_0D48);
        assert_eq!(
            NvVersion::new(size_of::<NVAPI_UNNAMED_3FC4D4C8>(), 1).data,
            NVAPI_UNNAMED_3FC4D4C8_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_3FC4D4C8::default().version.data,
            NVAPI_UNNAMED_3FC4D4C8_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_41361E43>(), 0x108);
        assert_eq!(offset_of!(NVAPI_UNNAMED_41361E43, version), 0);
        assert_eq!(NVAPI_UNNAMED_41361E43_V1_STAMP, 0x0001_0108);
        assert_eq!(
            NvVersion::new(size_of::<NVAPI_UNNAMED_41361E43>(), 1).data,
            NVAPI_UNNAMED_41361E43_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_41361E43::default().version.data,
            NVAPI_UNNAMED_41361E43_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_44E31823>(), 0xC);
        assert_eq!(offset_of!(NVAPI_UNNAMED_44E31823, version), 0);
        assert_eq!(NVAPI_UNNAMED_44E31823_V1_STAMP, 0x0001_000C);
        assert_eq!(
            NvVersion::new(size_of::<NVAPI_UNNAMED_44E31823>(), 1).data,
            NVAPI_UNNAMED_44E31823_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_44E31823::default().version.data,
            NVAPI_UNNAMED_44E31823_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_479BC143>(), 0x28);
        assert_eq!(offset_of!(NVAPI_UNNAMED_479BC143, version), 0);
        assert_eq!(NVAPI_UNNAMED_479BC143_V1_STAMP, 0x0001_0028);
        assert_eq!(
            NvVersion::new(size_of::<NVAPI_UNNAMED_479BC143>(), 1).data,
            NVAPI_UNNAMED_479BC143_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_479BC143::default().version.data,
            NVAPI_UNNAMED_479BC143_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_48201EE3>(), 0x188);
        assert_eq!(offset_of!(NVAPI_UNNAMED_48201EE3, version), 0);
        assert_eq!(NVAPI_UNNAMED_48201EE3_V1_STAMP, 0x0001_0188);
        assert_eq!(
            NvVersion::new(size_of::<NVAPI_UNNAMED_48201EE3>(), 1).data,
            NVAPI_UNNAMED_48201EE3_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_48201EE3::default().version.data,
            NVAPI_UNNAMED_48201EE3_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_48A36529>(), 0x200);
        assert_eq!(offset_of!(NVAPI_UNNAMED_48A36529, version), 0);
        assert_eq!(NVAPI_UNNAMED_48A36529_V1_STAMP, 0x0001_0200);
        assert_eq!(
            NvVersion::new(size_of::<NVAPI_UNNAMED_48A36529>(), 1).data,
            NVAPI_UNNAMED_48A36529_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_48A36529::default().version.data,
            NVAPI_UNNAMED_48A36529_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_4B545875>(), 0x3288);
        assert_eq!(offset_of!(NVAPI_UNNAMED_4B545875, version), 0);
        assert_eq!(NVAPI_UNNAMED_4B545875_V1_STAMP, 0x0011_3288);
        assert_eq!(
            NvVersion::new(size_of::<NVAPI_UNNAMED_4B545875>(), 17).data,
            NVAPI_UNNAMED_4B545875_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_4B545875::default().version.data,
            NVAPI_UNNAMED_4B545875_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_5023CE11>(), 0x1C);
        assert_eq!(offset_of!(NVAPI_UNNAMED_5023CE11, version), 0);
        assert_eq!(NVAPI_UNNAMED_5023CE11_V1_STAMP, 0x0001_001C);
        assert_eq!(
            NvVersion::new(size_of::<NVAPI_UNNAMED_5023CE11>(), 1).data,
            NVAPI_UNNAMED_5023CE11_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_5023CE11::default().version.data,
            NVAPI_UNNAMED_5023CE11_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_53B22C68>(), 0x20);
        assert_eq!(offset_of!(NVAPI_UNNAMED_53B22C68, version), 0);
        assert_eq!(NVAPI_UNNAMED_53B22C68_V1_STAMP, 0x0001_0020);
        assert_eq!(
            NvVersion::new(size_of::<NVAPI_UNNAMED_53B22C68>(), 1).data,
            NVAPI_UNNAMED_53B22C68_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_53B22C68::default().version.data,
            NVAPI_UNNAMED_53B22C68_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_5448648A>(), 0x1190);
        assert_eq!(offset_of!(NVAPI_UNNAMED_5448648A, version), 0);
        assert_eq!(NVAPI_UNNAMED_5448648A_V1_STAMP, 0x0001_1190);
        assert_eq!(
            NvVersion::new(size_of::<NVAPI_UNNAMED_5448648A>(), 1).data,
            NVAPI_UNNAMED_5448648A_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_5448648A::default().version.data,
            NVAPI_UNNAMED_5448648A_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_56C6B129>(), 0x108);
        assert_eq!(offset_of!(NVAPI_UNNAMED_56C6B129, version), 0);
        assert_eq!(NVAPI_UNNAMED_56C6B129_V1_STAMP, 0x0001_0108);
        assert_eq!(
            NvVersion::new(size_of::<NVAPI_UNNAMED_56C6B129>(), 1).data,
            NVAPI_UNNAMED_56C6B129_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_56C6B129::default().version.data,
            NVAPI_UNNAMED_56C6B129_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_5AD9E0F6>(), 0x14);
        assert_eq!(offset_of!(NVAPI_UNNAMED_5AD9E0F6, version), 0);
        assert_eq!(NVAPI_UNNAMED_5AD9E0F6_V1_STAMP, 0x0001_0014);
        assert_eq!(
            NvVersion::new(size_of::<NVAPI_UNNAMED_5AD9E0F6>(), 1).data,
            NVAPI_UNNAMED_5AD9E0F6_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_5AD9E0F6::default().version.data,
            NVAPI_UNNAMED_5AD9E0F6_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_5D73BB2F>(), 0x28);
        assert_eq!(offset_of!(NVAPI_UNNAMED_5D73BB2F, version), 0);
        assert_eq!(NVAPI_UNNAMED_5D73BB2F_V1_STAMP, 0x0001_0028);
        assert_eq!(
            NvVersion::new(size_of::<NVAPI_UNNAMED_5D73BB2F>(), 1).data,
            NVAPI_UNNAMED_5D73BB2F_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_5D73BB2F::default().version.data,
            NVAPI_UNNAMED_5D73BB2F_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_5DA882DE>(), 0x77EC);
        assert_eq!(offset_of!(NVAPI_UNNAMED_5DA882DE, version), 0);
        assert_eq!(NVAPI_UNNAMED_5DA882DE_V1_STAMP, 0x0001_77EC);
        assert_eq!(
            NvVersion::new(size_of::<NVAPI_UNNAMED_5DA882DE>(), 1).data,
            NVAPI_UNNAMED_5DA882DE_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_5DA882DE::default().version.data,
            NVAPI_UNNAMED_5DA882DE_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_5E903070>(), 0xC);
        assert_eq!(offset_of!(NVAPI_UNNAMED_5E903070, version), 0);
        assert_eq!(NVAPI_UNNAMED_5E903070_V1_STAMP, 0x0001_000C);
        assert_eq!(
            NvVersion::new(size_of::<NVAPI_UNNAMED_5E903070>(), 1).data,
            NVAPI_UNNAMED_5E903070_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_5E903070::default().version.data,
            NVAPI_UNNAMED_5E903070_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_653987ED>(), 0xB18);
        assert_eq!(offset_of!(NVAPI_UNNAMED_653987ED, version), 0);
        assert_eq!(NVAPI_UNNAMED_653987ED_V1_STAMP, 0x0005_0B18);
        assert_eq!(
            NvVersion::new(size_of::<NVAPI_UNNAMED_653987ED>(), 5).data,
            NVAPI_UNNAMED_653987ED_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_653987ED::default().version.data,
            NVAPI_UNNAMED_653987ED_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_65AF1E25>(), 0x101C);
        assert_eq!(offset_of!(NVAPI_UNNAMED_65AF1E25, version), 0);
        assert_eq!(NVAPI_UNNAMED_65AF1E25_V1_STAMP, 0x0001_101C);
        assert_eq!(
            NvVersion::new(size_of::<NVAPI_UNNAMED_65AF1E25>(), 1).data,
            NVAPI_UNNAMED_65AF1E25_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_65AF1E25::default().version.data,
            NVAPI_UNNAMED_65AF1E25_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_66BC2DE4>(), 0xC);
        assert_eq!(offset_of!(NVAPI_UNNAMED_66BC2DE4, version), 0);
        assert_eq!(NVAPI_UNNAMED_66BC2DE4_V1_STAMP, 0x0001_000C);
        assert_eq!(
            NvVersion::new(size_of::<NVAPI_UNNAMED_66BC2DE4>(), 1).data,
            NVAPI_UNNAMED_66BC2DE4_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_66BC2DE4::default().version.data,
            NVAPI_UNNAMED_66BC2DE4_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_6788D350>(), 0x108);
        assert_eq!(offset_of!(NVAPI_UNNAMED_6788D350, version), 0);
        assert_eq!(NVAPI_UNNAMED_6788D350_V1_STAMP, 0x0001_0108);
        assert_eq!(
            NvVersion::new(size_of::<NVAPI_UNNAMED_6788D350>(), 1).data,
            NVAPI_UNNAMED_6788D350_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_6788D350::default().version.data,
            NVAPI_UNNAMED_6788D350_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_6A457201>(), 0xA188);
        assert_eq!(offset_of!(NVAPI_UNNAMED_6A457201, version), 0);
        assert_eq!(NVAPI_UNNAMED_6A457201_V1_STAMP, 0x0001_A188);
        assert_eq!(
            NvVersion::new(size_of::<NVAPI_UNNAMED_6A457201>(), 1).data,
            NVAPI_UNNAMED_6A457201_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_6A457201::default().version.data,
            NVAPI_UNNAMED_6A457201_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_6A7179AC>(), 0x108);
        assert_eq!(offset_of!(NVAPI_UNNAMED_6A7179AC, version), 0);
        assert_eq!(NVAPI_UNNAMED_6A7179AC_V1_STAMP, 0x0001_0108);
        assert_eq!(
            NvVersion::new(size_of::<NVAPI_UNNAMED_6A7179AC>(), 1).data,
            NVAPI_UNNAMED_6A7179AC_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_6A7179AC::default().version.data,
            NVAPI_UNNAMED_6A7179AC_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_7174AB29>(), 0xC);
        assert_eq!(offset_of!(NVAPI_UNNAMED_7174AB29, version), 0);
        assert_eq!(NVAPI_UNNAMED_7174AB29_V1_STAMP, 0x0001_000C);
        assert_eq!(
            NvVersion::new(size_of::<NVAPI_UNNAMED_7174AB29>(), 1).data,
            NVAPI_UNNAMED_7174AB29_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_7174AB29::default().version.data,
            NVAPI_UNNAMED_7174AB29_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_772C7C8D>(), 0xCCC0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_772C7C8D, version), 0);
        assert_eq!(NVAPI_UNNAMED_772C7C8D_V1_STAMP, 0x0007_CCC0);
        assert_eq!(
            NvVersion::new(size_of::<NVAPI_UNNAMED_772C7C8D>(), 7).data,
            NVAPI_UNNAMED_772C7C8D_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_772C7C8D::default().version.data,
            NVAPI_UNNAMED_772C7C8D_V1_STAMP
        );
    }

    #[test]
    fn extra_field_stamps_sizes_offsets_and_defaults() {
        assert_eq!(size_of::<NVAPI_UNNAMED_103701A6>(), 0xC);
        assert_eq!(offset_of!(NVAPI_UNNAMED_103701A6, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_103701A6, field_04), 0x4);
        assert_eq!(NVAPI_UNNAMED_103701A6_V1_STAMP, 0x0001_000C);
        assert_eq!(
            NvVersion::new(size_of::<NVAPI_UNNAMED_103701A6>(), 1).data,
            NVAPI_UNNAMED_103701A6_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_103701A6::default().version.data,
            NVAPI_UNNAMED_103701A6_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_1B7AC7DD>(), 0x14);
        assert_eq!(offset_of!(NVAPI_UNNAMED_1B7AC7DD, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_1B7AC7DD, field_04), 0x4);
        assert_eq!(offset_of!(NVAPI_UNNAMED_1B7AC7DD, field_08), 0x8);
        assert_eq!(NVAPI_UNNAMED_1B7AC7DD_V1_STAMP, 0x0001_0014);
        assert_eq!(
            NvVersion::new(size_of::<NVAPI_UNNAMED_1B7AC7DD>(), 1).data,
            NVAPI_UNNAMED_1B7AC7DD_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_1B7AC7DD::default().version.data,
            NVAPI_UNNAMED_1B7AC7DD_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_42405CB3>(), 0x18);
        assert_eq!(offset_of!(NVAPI_UNNAMED_42405CB3, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_42405CB3, field_04), 0x4);
        assert_eq!(NVAPI_UNNAMED_42405CB3_V1_STAMP, 0x0001_0018);
        assert_eq!(
            NvVersion::new(size_of::<NVAPI_UNNAMED_42405CB3>(), 1).data,
            NVAPI_UNNAMED_42405CB3_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_42405CB3::default().version.data,
            NVAPI_UNNAMED_42405CB3_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_45E70678>(), 0x14);
        assert_eq!(offset_of!(NVAPI_UNNAMED_45E70678, version), 0);
        assert_eq!(NVAPI_UNNAMED_45E70678_V1_STAMP, 0x0001_0014);
        assert_eq!(
            NvVersion::new(size_of::<NVAPI_UNNAMED_45E70678>(), 1).data,
            NVAPI_UNNAMED_45E70678_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_45E70678::default().version.data,
            NVAPI_UNNAMED_45E70678_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_4A1F6712>(), 0x48);
        assert_eq!(offset_of!(NVAPI_UNNAMED_4A1F6712, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_4A1F6712, flags), 0x4);
        assert_eq!(NVAPI_UNNAMED_4A1F6712_V1_STAMP, 0x0001_0048);
        assert_eq!(
            NvVersion::new(size_of::<NVAPI_UNNAMED_4A1F6712>(), 1).data,
            NVAPI_UNNAMED_4A1F6712_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_4A1F6712::default().version.data,
            NVAPI_UNNAMED_4A1F6712_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_5ECA7EE0>(), 0x14);
        assert_eq!(offset_of!(NVAPI_UNNAMED_5ECA7EE0, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_5ECA7EE0, field_04), 0x4);
        assert_eq!(NVAPI_UNNAMED_5ECA7EE0_V1_STAMP, 0x0001_0014);
        assert_eq!(
            NvVersion::new(size_of::<NVAPI_UNNAMED_5ECA7EE0>(), 1).data,
            NVAPI_UNNAMED_5ECA7EE0_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_5ECA7EE0::default().version.data,
            NVAPI_UNNAMED_5ECA7EE0_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_5FE7C031>(), 0x18);
        assert_eq!(offset_of!(NVAPI_UNNAMED_5FE7C031, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_5FE7C031, field_04), 0x4);
        assert_eq!(NVAPI_UNNAMED_5FE7C031_V1_STAMP, 0x0001_0018);
        assert_eq!(
            NvVersion::new(size_of::<NVAPI_UNNAMED_5FE7C031>(), 1).data,
            NVAPI_UNNAMED_5FE7C031_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_5FE7C031::default().version.data,
            NVAPI_UNNAMED_5FE7C031_V1_STAMP
        );
    }

    #[test]
    fn multi_tier_stamps_sizes_offsets_and_defaults() {
        assert_eq!(size_of::<NVAPI_UNNAMED_0872690D_V1_RECORD>(), 0x14);
        assert_eq!(size_of::<NVAPI_UNNAMED_0872690D_V2_RECORD>(), 0x58);
        assert_eq!(size_of::<NVAPI_UNNAMED_0872690D_V1>(), 0x2CC);
        assert_eq!(size_of::<NVAPI_UNNAMED_0872690D_V2>(), 0xB4C);
        assert_eq!(offset_of!(NVAPI_UNNAMED_0872690D_V1, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_0872690D_V1, records), 0x4C);
        assert_eq!(offset_of!(NVAPI_UNNAMED_0872690D_V2, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_0872690D_V2, records), 0x4C);
        assert_eq!(NVAPI_UNNAMED_0872690D_V1_STAMP, 0x0001_02CC);
        assert_eq!(NVAPI_UNNAMED_0872690D_V2_STAMP, 0x0002_0B4C);
        assert_eq!(
            NvVersion::new(size_of::<NVAPI_UNNAMED_0872690D_V1>(), 1).data,
            NVAPI_UNNAMED_0872690D_V1_STAMP
        );
        assert_eq!(
            NvVersion::new(size_of::<NVAPI_UNNAMED_0872690D_V2>(), 2).data,
            NVAPI_UNNAMED_0872690D_V2_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_0872690D::default().version.data,
            NVAPI_UNNAMED_0872690D_V2_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_68F9DB5B_V1>(), 0x3820);
        assert_eq!(size_of::<NVAPI_UNNAMED_68F9DB5B_V2>(), 0xE428);
        assert_eq!(offset_of!(NVAPI_UNNAMED_68F9DB5B_V1, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_68F9DB5B_V1, field_08), 0x08);
        assert_eq!(offset_of!(NVAPI_UNNAMED_68F9DB5B_V1, field_10), 0x10);
        assert_eq!(offset_of!(NVAPI_UNNAMED_68F9DB5B_V2, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_68F9DB5B_V2, field_08), 0x08);
        assert_eq!(offset_of!(NVAPI_UNNAMED_68F9DB5B_V2, field_10), 0x10);
        assert_eq!(offset_of!(NVAPI_UNNAMED_68F9DB5B_V2, count_E020), 0xE020);
        assert_eq!(offset_of!(NVAPI_UNNAMED_68F9DB5B_V2, field_E028), 0xE028);
        assert_eq!(NVAPI_UNNAMED_68F9DB5B_V1_STAMP, 0x0001_3820);
        assert_eq!(NVAPI_UNNAMED_68F9DB5B_V2_STAMP, 0x0002_E428);
        assert_eq!(
            NvVersion::new(size_of::<NVAPI_UNNAMED_68F9DB5B_V1>(), 1).data,
            NVAPI_UNNAMED_68F9DB5B_V1_STAMP
        );
        assert_eq!(
            NvVersion::new(size_of::<NVAPI_UNNAMED_68F9DB5B_V2>(), 2).data,
            NVAPI_UNNAMED_68F9DB5B_V2_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_68F9DB5B::default().version.data,
            NVAPI_UNNAMED_68F9DB5B_V2_STAMP
        );
    }
}
