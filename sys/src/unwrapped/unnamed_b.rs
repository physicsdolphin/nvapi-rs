//! Typed-wrapper implementation group split from `unwrapped.rs` during
//! the raw-version audit remediation batch. Each `nvapi!` block below
//! used to live in `unwrapped.rs`; the group file is owned by one
//! implementation agent so typed structs/stamps/tests can be added
//! without concurrent edits to `unwrapped.rs`.
//!
//! Every wrapper in this file belongs to unnamed audit group 7 (plus
//! `NvAPI_Unnamed_796AD3E4` from group 6): the 621.40 QI handlers gate on
//! a 32-bit version stamp at `pParams+0x00`. Layouts below pin the exact
//! accepted stamps/sizes; payload bytes beyond proven field offsets stay
//! opaque and are documented as not decoded.

use crate::prelude_::*;

/// `NvAPI_Unnamed_796AD3E4` accepted V1 stamp (version 1, size `0x77EC` = 30700 B).
pub const NVAPI_UNNAMED_796AD3E4_V1_STAMP: u32 = 0x0001_77EC;
/// `NvAPI_Unnamed_796AD3E4` V1 buffer size in bytes.
pub const NVAPI_UNNAMED_796AD3E4_V1_SIZE: usize = 0x77EC;

nvstruct! {
    /// `NvAPI_Unnamed_796AD3E4` V1 parameter struct (stamp `0x0001_77EC`, 30700 B;
    /// 621.40 handler `0x18021f690`).
    ///
    /// Layout confidence: the handler proves the dword version-stamp
    /// gate at `+0x00` and the total size encoded in the stamp; the
    /// remaining payload is opaque and not decoded.
    ///
    /// This is the preferred/default tier: `Default` writes stamp
    /// `0x0001_77EC`.
    pub struct NVAPI_UNNAMED_796AD3E4_V1 {
        /// +0x00: version stamp; must equal the accepted stamp.
        pub version: NvVersion,
        /// Opaque payload bytes (+0x04..); layout not decoded.
        pub payload: Array<[u8; NVAPI_UNNAMED_796AD3E4_V1_SIZE - 4]>,
    }
}
nvversion! { @=NVAPI_UNNAMED_796AD3E4 NVAPI_UNNAMED_796AD3E4_V1(1) = 0x77EC }

nvapi! {
    pub type Unnamed_796AD3E4Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_796AD3E4) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_796AD3E4` (ID `0x796ad3e4`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x18021f690` gates on the dword version stamp at
    /// `pParams+0x00`: accepts `0x0001_77EC` (V1, `0x77EC` = 30700 B).
    /// Layout confidence: header stamp/size proven; payload opaque/undecoded.
    /// `Default` writes the accepted V1 stamp `0x0001_77EC`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_796AD3E4;
}

/// `NvAPI_Unnamed_799F1266` accepted V1 stamp (version 1, size `0x18` = 24 B).
pub const NVAPI_UNNAMED_799F1266_V1_STAMP: u32 = 0x0001_0018;
/// `NvAPI_Unnamed_799F1266` V1 buffer size in bytes.
pub const NVAPI_UNNAMED_799F1266_V1_SIZE: usize = 0x18;

nvstruct! {
    /// `NvAPI_Unnamed_799F1266` V1 parameter struct (stamp `0x0001_0018`, 24 B;
    /// 621.40 handler `0x18024aea0`).
    ///
    /// Layout confidence: header stamp/size and the listed offset
    /// constraints are proven by static handler disassembly; the
    /// remaining payload is opaque and not decoded.
    ///
    /// This is the preferred/default tier: `Default` writes stamp
    /// `0x0001_0018`.
    pub struct NVAPI_UNNAMED_799F1266_V1 {
        /// +0x00: version stamp; must equal the accepted stamp.
        pub version: NvVersion,
        /// +0x04: mode field; the handler requires `mode == 1`
        /// (`cmp dword ptr [rsi + 4], 1`; the loop rejects/aborts otherwise).
        pub mode: u32,
        /// Opaque trailing bytes (+0x08..+0x18); not decoded.
        pub payload: Array<[u8; NVAPI_UNNAMED_799F1266_V1_SIZE - 0x8]>,
    }
}
nvversion! { @=NVAPI_UNNAMED_799F1266 NVAPI_UNNAMED_799F1266_V1(1) = 0x18 }

nvapi! {
    pub type Unnamed_799F1266Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_799F1266) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_799F1266` (ID `0x799f1266`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x18024aea0` gates on the dword version stamp at
    /// `pParams+0x00`: accepts `0x0001_0018` (V1, `0x18` = 24 B).
    /// Layout confidence: header stamp/size and listed field offsets are proven;
    /// remaining payload is opaque (see the typed structs).
    /// Extra constraint: dword at `+0x04` (`mode`) must be `1`.
    /// `Default` writes the accepted V1 stamp `0x0001_0018`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_799F1266;
}

/// `NvAPI_Unnamed_7D2F8A70` accepted V1 stamp (version 1, size `0x14` = 20 B).
pub const NVAPI_UNNAMED_7D2F8A70_V1_STAMP: u32 = 0x0001_0014;
/// `NvAPI_Unnamed_7D2F8A70` V1 buffer size in bytes.
pub const NVAPI_UNNAMED_7D2F8A70_V1_SIZE: usize = 0x14;

nvstruct! {
    /// `NvAPI_Unnamed_7D2F8A70` V1 parameter struct (stamp `0x0001_0014`, 20 B;
    /// 621.40 handler `0x1802458e0`).
    ///
    /// Layout confidence: header stamp/size and the listed offset
    /// constraints are proven by static handler disassembly; the
    /// remaining payload is opaque and not decoded.
    ///
    /// This is the preferred/default tier: `Default` writes stamp
    /// `0x0001_0014`.
    pub struct NVAPI_UNNAMED_7D2F8A70_V1 {
        /// +0x00: version stamp; must equal the accepted stamp.
        pub version: NvVersion,
        /// +0x04: mode field; the V1 loader requires `mode == 1`
        /// (`cmp dword ptr [rsi + 4], 1`).
        pub mode: u32,
        /// Opaque trailing bytes (+0x08..+0x14); not decoded.
        pub payload: Array<[u8; NVAPI_UNNAMED_7D2F8A70_V1_SIZE - 0x8]>,
    }
}
nvversion! { @=NVAPI_UNNAMED_7D2F8A70 NVAPI_UNNAMED_7D2F8A70_V1(1) = 0x14 }

nvapi! {
    pub type Unnamed_7D2F8A70Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_7D2F8A70) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_7D2F8A70` (ID `0x7d2f8a70`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x1802458e0` gates on the dword version stamp at
    /// `pParams+0x00`: accepts `0x0001_0014` (V1, `0x14` = 20 B).
    /// Layout confidence: header stamp/size and listed field offsets are proven;
    /// remaining payload is opaque (see the typed structs).
    /// Extra constraint: dword at `+0x04` (`mode`) must be `1`.
    /// `Default` writes the accepted V1 stamp `0x0001_0014`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_7D2F8A70;
}

/// `NvAPI_Unnamed_881B0552` accepted V1 stamp (version 5, size `0x120` = 288 B).
pub const NVAPI_UNNAMED_881B0552_V1_STAMP: u32 = 0x0005_0120;
/// `NvAPI_Unnamed_881B0552` V1 buffer size in bytes.
pub const NVAPI_UNNAMED_881B0552_V1_SIZE: usize = 0x120;

nvstruct! {
    /// `NvAPI_Unnamed_881B0552` V1 parameter struct (stamp `0x0005_0120`, 288 B;
    /// 621.40 handler `0x1802ac030`).
    ///
    /// Layout confidence: the handler proves the dword version-stamp
    /// gate at `+0x00` and the total size encoded in the stamp; the
    /// remaining payload is opaque and not decoded.
    ///
    /// This is the preferred/default tier: `Default` writes stamp
    /// `0x0005_0120`.
    pub struct NVAPI_UNNAMED_881B0552_V1 {
        /// +0x00: version stamp; must equal the accepted stamp.
        pub version: NvVersion,
        /// Opaque payload bytes (+0x04..); layout not decoded.
        pub payload: Array<[u8; NVAPI_UNNAMED_881B0552_V1_SIZE - 4]>,
    }
}
nvversion! { @=NVAPI_UNNAMED_881B0552 NVAPI_UNNAMED_881B0552_V1(5) = 0x120 }

nvapi! {
    pub type Unnamed_881B0552Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_881B0552) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_881B0552` (ID `0x881b0552`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x1802ac030` gates on the dword version stamp at
    /// `pParams+0x00`: accepts `0x0005_0120` (V1, `0x120` = 288 B).
    /// Layout confidence: header stamp/size proven; payload opaque/undecoded.
    /// `Default` writes the accepted V1 stamp `0x0005_0120`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_881B0552;
}

/// `NvAPI_Unnamed_88A81174` accepted V1 stamp (version 1, size `0x14` = 20 B).
pub const NVAPI_UNNAMED_88A81174_V1_STAMP: u32 = 0x0001_0014;
/// `NvAPI_Unnamed_88A81174` V1 buffer size in bytes.
pub const NVAPI_UNNAMED_88A81174_V1_SIZE: usize = 0x14;

nvstruct! {
    /// `NvAPI_Unnamed_88A81174` V1 parameter struct (stamp `0x0001_0014`, 20 B;
    /// 621.40 handler `0x1802499c0`).
    ///
    /// Layout confidence: header stamp/size and the listed offset
    /// constraints are proven by static handler disassembly; the
    /// remaining payload is opaque and not decoded.
    ///
    /// This is the preferred/default tier: `Default` writes stamp
    /// `0x0001_0014`.
    pub struct NVAPI_UNNAMED_88A81174_V1 {
        /// +0x00: version stamp; must equal the accepted stamp.
        pub version: NvVersion,
        /// Unknown bytes (+0x04..+0x08).
        pub reserved0: Padding<[u8; 4]>,
        /// +0x08: handler rejects a nonzero input dword
        /// (`cmp dword ptr [rbx + 8], 0`).
        pub must_be_zero: u32,
        /// Opaque trailing bytes (+0x0C..+0x14); not decoded.
        pub payload: Array<[u8; NVAPI_UNNAMED_88A81174_V1_SIZE - 0xC]>,
    }
}
nvversion! { @=NVAPI_UNNAMED_88A81174 NVAPI_UNNAMED_88A81174_V1(1) = 0x14 }

nvapi! {
    pub type Unnamed_88A81174Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_88A81174) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_88A81174` (ID `0x88a81174`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x1802499c0` gates on the dword version stamp at
    /// `pParams+0x00`: accepts `0x0001_0014` (V1, `0x14` = 20 B).
    /// Layout confidence: header stamp/size and listed field offsets are proven;
    /// remaining payload is opaque (see the typed structs).
    /// Extra constraint: dword at `+0x08` must be `0`.
    /// `Default` writes the accepted V1 stamp `0x0001_0014`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_88A81174;
}

/// `NvAPI_Unnamed_9034C146` accepted V1 stamp (version 1, size `0x2A8` = 680 B).
pub const NVAPI_UNNAMED_9034C146_V1_STAMP: u32 = 0x0001_02A8;
/// `NvAPI_Unnamed_9034C146` V1 buffer size in bytes.
pub const NVAPI_UNNAMED_9034C146_V1_SIZE: usize = 0x2A8;
/// `NvAPI_Unnamed_9034C146` accepted V2 stamp (version 2, size `0x7C4` = 1988 B). Preferred/default tier.
pub const NVAPI_UNNAMED_9034C146_V2_STAMP: u32 = 0x0002_07C4;
/// `NvAPI_Unnamed_9034C146` V2 buffer size in bytes.
pub const NVAPI_UNNAMED_9034C146_V2_SIZE: usize = 0x7C4;

nvstruct! {
    /// `NvAPI_Unnamed_9034C146` V1 parameter struct (stamp `0x0001_02A8`, 680 B;
    /// 621.40 handler `0x1801e72a0`).
    ///
    /// Layout confidence: the handler proves the dword version-stamp
    /// gate at `+0x00` and the total size encoded in the stamp; the
    /// remaining payload is opaque and not decoded.
    pub struct NVAPI_UNNAMED_9034C146_V1 {
        /// +0x00: version stamp; must equal the accepted stamp.
        pub version: NvVersion,
        /// Opaque payload bytes (+0x04..); layout not decoded.
        pub payload: Array<[u8; NVAPI_UNNAMED_9034C146_V1_SIZE - 4]>,
    }
}
nvversion! { NVAPI_UNNAMED_9034C146_V1(1) = 0x2A8 }

nvstruct! {
    /// `NvAPI_Unnamed_9034C146` V2 parameter struct (stamp `0x0002_07C4`, 1988 B;
    /// 621.40 handler `0x1801e72a0`).
    ///
    /// Layout confidence: the handler proves the dword version-stamp
    /// gate at `+0x00` and the total size encoded in the stamp; the
    /// remaining payload is opaque and not decoded.
    ///
    /// This is the preferred/default tier: `Default` writes stamp
    /// `0x0002_07C4`.
    pub struct NVAPI_UNNAMED_9034C146_V2 {
        /// +0x00: version stamp; must equal the accepted stamp.
        pub version: NvVersion,
        /// Opaque payload bytes (+0x04..); layout not decoded.
        pub payload: Array<[u8; NVAPI_UNNAMED_9034C146_V2_SIZE - 4]>,
    }
}
nvversion! { @=NVAPI_UNNAMED_9034C146 NVAPI_UNNAMED_9034C146_V2(2) = 0x7C4 }

nvapi! {
    pub type Unnamed_9034C146Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_9034C146) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_9034C146` (ID `0x9034c146`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x1801e72a0` gates on the dword version stamp at
    /// `pParams+0x00`: accepts `0x0001_02A8` (V1, `0x2A8` = 680 B) and `0x0002_07C4` (V2, `0x7C4` = 1988 B).
    /// Layout confidence: header stamp/size proven; payload opaque/undecoded.
    /// Use `NVAPI_UNNAMED_9034C146_V1` with a pointer cast for the V1 tier; `Default`
    /// writes the preferred V2 stamp `0x0002_07C4`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_9034C146;
}

/// `NvAPI_Unnamed_9268BFF6` accepted V1 stamp (version 43, size `0x8088` = 32904 B).
pub const NVAPI_UNNAMED_9268BFF6_V1_STAMP: u32 = 0x002B_8088;
/// `NvAPI_Unnamed_9268BFF6` V1 buffer size in bytes.
pub const NVAPI_UNNAMED_9268BFF6_V1_SIZE: usize = 0x8088;

nvstruct! {
    /// `NvAPI_Unnamed_9268BFF6` V1 parameter struct (stamp `0x002B_8088`, 32904 B;
    /// 621.40 handler `0x180269880`).
    ///
    /// Layout confidence: header stamp/size and the listed offset
    /// constraints are proven by static handler disassembly; the
    /// remaining payload is opaque and not decoded.
    ///
    /// This is the preferred/default tier: `Default` writes stamp
    /// `0x002B_8088`.
    pub struct NVAPI_UNNAMED_9268BFF6_V1 {
        /// +0x00: version stamp; must equal the accepted stamp.
        pub version: NvVersion,
        /// Unknown bytes (+0x04..+0x10).
        pub reserved0: Padding<[u8; 12]>,
        /// +0x10: count read and compared/clamped against `0x32` (50)
        /// (`mov eax, [rsi + 0x10]; cmp eax, 0x32`).
        pub count: u32,
        /// Opaque trailing bytes (+0x14..+0x8088); not decoded.
        pub payload: Array<[u8; NVAPI_UNNAMED_9268BFF6_V1_SIZE - 0x14]>,
    }
}
nvversion! { @=NVAPI_UNNAMED_9268BFF6 NVAPI_UNNAMED_9268BFF6_V1(43) = 0x8088 }

nvapi! {
    pub type Unnamed_9268BFF6Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_9268BFF6) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_9268BFF6` (ID `0x9268bff6`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x180269880` gates on the dword version stamp at
    /// `pParams+0x00`: accepts `0x002B_8088` (V1, `0x8088` = 32904 B).
    /// Layout confidence: header stamp/size and listed field offsets are proven;
    /// remaining payload is opaque (see the typed structs).
    /// Extra constraint: dword count at `+0x10` is compared/clamped to `0x32`.
    /// `Default` writes the accepted V1 stamp `0x002B_8088`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_9268BFF6;
}

/// `NvAPI_Unnamed_92D51034` accepted V1 stamp (version 1, size `0x1190` = 4496 B).
pub const NVAPI_UNNAMED_92D51034_V1_STAMP: u32 = 0x0001_1190;
/// `NvAPI_Unnamed_92D51034` V1 buffer size in bytes.
pub const NVAPI_UNNAMED_92D51034_V1_SIZE: usize = 0x1190;
/// `NvAPI_Unnamed_92D51034` second accepted stamp (stamp version 7, size `0x1190` = 4496 B; same proven `4496`-byte layout as `_V1`).
pub const NVAPI_UNNAMED_92D51034_V2_STAMP: u32 = 0x0007_1190;
/// `NvAPI_Unnamed_92D51034` V2 buffer size in bytes.
pub const NVAPI_UNNAMED_92D51034_V2_SIZE: usize = 0x1190;

nvstruct! {
    /// `NvAPI_Unnamed_92D51034` V1 parameter struct (shared-layout tiers `0x0001_1190` / `0x0007_1190`, 4496 B;
    /// 621.40 handler `0x1802680d0`).
    ///
    /// Layout confidence: header stamp/size and the listed offset
    /// constraints are proven by static handler disassembly; the
    /// remaining payload is opaque and not decoded.
    ///
    /// This is the preferred/default tier: `Default` writes stamp
    /// `0x0007_1190`.
    pub struct NVAPI_UNNAMED_92D51034_V1 {
        /// +0x00: version stamp; must equal the accepted stamp.
        pub version: NvVersion,
        /// +0x04: handler requires this byte == 0
        /// (`cmp byte ptr [rsi + 4], 0`).
        pub must_be_zero: u8,
        pub padding0: Padding<[u8; 3]>,
        /// Opaque trailing bytes (+0x08..+0x1190); not decoded.
        pub payload: Array<[u8; NVAPI_UNNAMED_92D51034_V1_SIZE - 0x8]>,
    }
}
nvversion! { NVAPI_UNNAMED_92D51034_V1(1) = 0x1190 }
nvversion! { @=NVAPI_UNNAMED_92D51034 NVAPI_UNNAMED_92D51034_V1(7) = 0x1190 }

nvapi! {
    pub type Unnamed_92D51034Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_92D51034) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_92D51034` (ID `0x92d51034`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x1802680d0` gates on the dword version stamp at
    /// `pParams+0x00`: accepts `0x0001_1190` (V1, `0x1190` = 4496 B) and `0x0007_1190` (V2, `0x1190` = 4496 B; stamp version 7).
    /// Layout confidence: header stamp/size and the byte `+0x04` check are
    /// proven; both tiers share the same `0x1190`-byte layout, payload opaque.
    /// Extra constraint: byte at `+0x04` must be `0`.
    /// Default (`Default::default()`) writes the preferred/native stamp
    /// `0x0007_1190`; both accepted stamps share `NVAPI_UNNAMED_92D51034_V1`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_92D51034;
}

/// `NvAPI_Unnamed_92FF0307` accepted V1 stamp (version 1, size `0x10C` = 268 B).
pub const NVAPI_UNNAMED_92FF0307_V1_STAMP: u32 = 0x0001_010C;
/// `NvAPI_Unnamed_92FF0307` V1 buffer size in bytes.
pub const NVAPI_UNNAMED_92FF0307_V1_SIZE: usize = 0x10C;

nvstruct! {
    /// `NvAPI_Unnamed_92FF0307` V1 parameter struct (stamp `0x0001_010C`, 268 B;
    /// 621.40 handler `0x1802983f0`).
    ///
    /// Layout confidence: the handler proves the dword version-stamp
    /// gate at `+0x00` and the total size encoded in the stamp; the
    /// remaining payload is opaque and not decoded.
    ///
    /// This is the preferred/default tier: `Default` writes stamp
    /// `0x0001_010C`.
    pub struct NVAPI_UNNAMED_92FF0307_V1 {
        /// +0x00: version stamp; must equal the accepted stamp.
        pub version: NvVersion,
        /// Opaque payload bytes (+0x04..); layout not decoded.
        pub payload: Array<[u8; NVAPI_UNNAMED_92FF0307_V1_SIZE - 4]>,
    }
}
nvversion! { @=NVAPI_UNNAMED_92FF0307 NVAPI_UNNAMED_92FF0307_V1(1) = 0x10C }

nvapi! {
    pub type Unnamed_92FF0307Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_92FF0307) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_92FF0307` (ID `0x92ff0307`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x1802983f0` gates on the dword version stamp at
    /// `pParams+0x00`: accepts `0x0001_010C` (V1, `0x10C` = 268 B).
    /// Layout confidence: header stamp/size proven; payload opaque/undecoded.
    /// `Default` writes the accepted V1 stamp `0x0001_010C`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_92FF0307;
}

/// `NvAPI_Unnamed_94281DD4` accepted V1 stamp (version 1, size `0x4C` = 76 B).
pub const NVAPI_UNNAMED_94281DD4_V1_STAMP: u32 = 0x0001_004C;
/// `NvAPI_Unnamed_94281DD4` V1 buffer size in bytes.
pub const NVAPI_UNNAMED_94281DD4_V1_SIZE: usize = 0x4C;

nvstruct! {
    /// `NvAPI_Unnamed_94281DD4` V1 parameter struct (stamp `0x0001_004C`, 76 B;
    /// 621.40 handler `0x1801c8e50`).
    ///
    /// Layout confidence: the handler proves the dword version-stamp
    /// gate at `+0x00` and the total size encoded in the stamp; the
    /// remaining payload is opaque and not decoded.
    ///
    /// This is the preferred/default tier: `Default` writes stamp
    /// `0x0001_004C`.
    pub struct NVAPI_UNNAMED_94281DD4_V1 {
        /// +0x00: version stamp; must equal the accepted stamp.
        pub version: NvVersion,
        /// Opaque payload bytes (+0x04..); layout not decoded.
        pub payload: Array<[u8; NVAPI_UNNAMED_94281DD4_V1_SIZE - 4]>,
    }
}
nvversion! { @=NVAPI_UNNAMED_94281DD4 NVAPI_UNNAMED_94281DD4_V1(1) = 0x4C }

nvapi! {
    pub type Unnamed_94281DD4Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_94281DD4) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_94281DD4` (ID `0x94281dd4`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x1801c8e50` gates on the dword version stamp at
    /// `pParams+0x00`: accepts `0x0001_004C` (V1, `0x4C` = 76 B).
    /// Layout confidence: header stamp/size proven; payload opaque/undecoded.
    /// `Default` writes the accepted V1 stamp `0x0001_004C`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_94281DD4;
}

/// `NvAPI_Unnamed_94C04D7C` accepted V1 stamp (version 1, size `0x5C10` = 23568 B).
pub const NVAPI_UNNAMED_94C04D7C_V1_STAMP: u32 = 0x0001_5C10;
/// `NvAPI_Unnamed_94C04D7C` V1 buffer size in bytes.
pub const NVAPI_UNNAMED_94C04D7C_V1_SIZE: usize = 0x5C10;

nvstruct! {
    /// `NvAPI_Unnamed_94C04D7C` V1 parameter struct (stamp `0x0001_5C10`, 23568 B;
    /// 621.40 handler `0x1801c9800`).
    ///
    /// Layout confidence: the handler proves the dword version-stamp
    /// gate at `+0x00` and the total size encoded in the stamp; the
    /// remaining payload is opaque and not decoded.
    ///
    /// This is the preferred/default tier: `Default` writes stamp
    /// `0x0001_5C10`.
    pub struct NVAPI_UNNAMED_94C04D7C_V1 {
        /// +0x00: version stamp; must equal the accepted stamp.
        pub version: NvVersion,
        /// Opaque payload bytes (+0x04..); layout not decoded.
        pub payload: Array<[u8; NVAPI_UNNAMED_94C04D7C_V1_SIZE - 4]>,
    }
}
nvversion! { @=NVAPI_UNNAMED_94C04D7C NVAPI_UNNAMED_94C04D7C_V1(1) = 0x5C10 }

nvapi! {
    pub type Unnamed_94C04D7CFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_94C04D7C) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_94C04D7C` (ID `0x94c04d7c`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x1801c9800` gates on the dword version stamp at
    /// `pParams+0x00`: accepts `0x0001_5C10` (V1, `0x5C10` = 23568 B).
    /// Layout confidence: header stamp/size proven; payload opaque/undecoded.
    /// `Default` writes the accepted V1 stamp `0x0001_5C10`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_94C04D7C;
}

/// `NvAPI_Unnamed_95C7F488` accepted V1 stamp (version 1, size `0x108` = 264 B).
pub const NVAPI_UNNAMED_95C7F488_V1_STAMP: u32 = 0x0001_0108;
/// `NvAPI_Unnamed_95C7F488` V1 buffer size in bytes.
pub const NVAPI_UNNAMED_95C7F488_V1_SIZE: usize = 0x108;

nvstruct! {
    /// `NvAPI_Unnamed_95C7F488` V1 parameter struct (stamp `0x0001_0108`, 264 B;
    /// 621.40 handler `0x18042b690`).
    ///
    /// Layout confidence: the handler proves the dword version-stamp
    /// gate at `+0x00` and the total size encoded in the stamp; the
    /// remaining payload is opaque and not decoded.
    ///
    /// This is the preferred/default tier: `Default` writes stamp
    /// `0x0001_0108`.
    pub struct NVAPI_UNNAMED_95C7F488_V1 {
        /// +0x00: version stamp; must equal the accepted stamp.
        pub version: NvVersion,
        /// Opaque payload bytes (+0x04..); layout not decoded.
        pub payload: Array<[u8; NVAPI_UNNAMED_95C7F488_V1_SIZE - 4]>,
    }
}
nvversion! { @=NVAPI_UNNAMED_95C7F488 NVAPI_UNNAMED_95C7F488_V1(1) = 0x108 }

nvapi! {
    pub type Unnamed_95C7F488Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_95C7F488) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_95C7F488` (ID `0x95c7f488`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x18042b690` gates on the dword version stamp at
    /// `pParams+0x00`: accepts `0x0001_0108` (V1, `0x108` = 264 B).
    /// Layout confidence: header stamp/size proven; payload opaque/undecoded.
    /// `Default` writes the accepted V1 stamp `0x0001_0108`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_95C7F488;
}

/// `NvAPI_Unnamed_991E343D` accepted V1 stamp (version 1, size `0x44CC` = 17612 B).
pub const NVAPI_UNNAMED_991E343D_V1_STAMP: u32 = 0x0001_44CC;
/// `NvAPI_Unnamed_991E343D` V1 buffer size in bytes.
pub const NVAPI_UNNAMED_991E343D_V1_SIZE: usize = 0x44CC;
/// `NvAPI_Unnamed_991E343D` accepted V2 stamp (version 2, size `0x4510` = 17680 B). Preferred/default tier.
pub const NVAPI_UNNAMED_991E343D_V2_STAMP: u32 = 0x0002_4510;
/// `NvAPI_Unnamed_991E343D` V2 buffer size in bytes.
pub const NVAPI_UNNAMED_991E343D_V2_SIZE: usize = 0x4510;

nvstruct! {
    /// `NvAPI_Unnamed_991E343D` V1 parameter struct (stamp `0x0001_44CC`, 17612 B;
    /// 621.40 handler `0x1802100c0`).
    ///
    /// Layout confidence: the handler proves the dword version-stamp
    /// gate at `+0x00` and the total size encoded in the stamp; the
    /// remaining payload is opaque and not decoded.
    pub struct NVAPI_UNNAMED_991E343D_V1 {
        /// +0x00: version stamp; must equal the accepted stamp.
        pub version: NvVersion,
        /// Opaque payload bytes (+0x04..); layout not decoded.
        pub payload: Array<[u8; NVAPI_UNNAMED_991E343D_V1_SIZE - 4]>,
    }
}
nvversion! { NVAPI_UNNAMED_991E343D_V1(1) = 0x44CC }

nvstruct! {
    /// `NvAPI_Unnamed_991E343D` V2 parameter struct (stamp `0x0002_4510`, 17680 B;
    /// 621.40 handler `0x1802100c0`).
    ///
    /// Layout confidence: header stamp/size and the listed offset
    /// constraints are proven by static handler disassembly; the
    /// remaining payload is opaque and not decoded.
    ///
    /// This is the preferred/default tier: `Default` writes stamp
    /// `0x0002_4510`.
    pub struct NVAPI_UNNAMED_991E343D_V2 {
        /// +0x00: version stamp; must equal the accepted stamp.
        pub version: NvVersion,
        /// +0x04: V2 handler requires this dword == `0x50`
        /// (`cmp dword ptr [rdi + 4], 0x50`).
        pub field_0x04: u32,
        /// Opaque trailing bytes (+0x08..+0x4510); not decoded.
        pub payload: Array<[u8; NVAPI_UNNAMED_991E343D_V2_SIZE - 0x8]>,
    }
}
nvversion! { @=NVAPI_UNNAMED_991E343D NVAPI_UNNAMED_991E343D_V2(2) = 0x4510 }

nvapi! {
    pub type Unnamed_991E343DFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_991E343D) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_991E343D` (ID `0x991e343d`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x1802100c0` gates on the dword version stamp at
    /// `pParams+0x00`: accepts `0x0001_44CC` (V1, `0x44CC` = 17612 B) and `0x0002_4510` (V2, `0x4510` = 17680 B).
    /// Layout confidence: header stamp/size and listed field offsets are proven;
    /// remaining payload is opaque (see the typed structs).
    /// Extra constraint: V2 (`0x24510`) requires dword at `+0x04` == `0x50`.
    /// Use `NVAPI_UNNAMED_991E343D_V1` with a pointer cast for the V1 tier; `Default`
    /// writes the preferred V2 stamp `0x0002_4510`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_991E343D;
}

/// `NvAPI_Unnamed_9C3F0CAC` accepted V1 stamp (version 1, size `0xA18C` = 41356 B).
pub const NVAPI_UNNAMED_9C3F0CAC_V1_STAMP: u32 = 0x0001_A18C;
/// `NvAPI_Unnamed_9C3F0CAC` V1 buffer size in bytes.
pub const NVAPI_UNNAMED_9C3F0CAC_V1_SIZE: usize = 0xA18C;

nvstruct! {
    /// `NvAPI_Unnamed_9C3F0CAC` V1 parameter struct (stamp `0x0001_A18C`, 41356 B;
    /// 621.40 handler `0x180338870`).
    ///
    /// Layout confidence: the handler proves the dword version-stamp
    /// gate at `+0x00` and the total size encoded in the stamp; the
    /// remaining payload is opaque and not decoded.
    ///
    /// This is the preferred/default tier: `Default` writes stamp
    /// `0x0001_A18C`.
    pub struct NVAPI_UNNAMED_9C3F0CAC_V1 {
        /// +0x00: version stamp; must equal the accepted stamp.
        pub version: NvVersion,
        /// Opaque payload bytes (+0x04..); layout not decoded.
        pub payload: Array<[u8; NVAPI_UNNAMED_9C3F0CAC_V1_SIZE - 4]>,
    }
}
nvversion! { @=NVAPI_UNNAMED_9C3F0CAC NVAPI_UNNAMED_9C3F0CAC_V1(1) = 0xA18C }

nvapi! {
    pub type Unnamed_9C3F0CACFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_9C3F0CAC) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_9C3F0CAC` (ID `0x9c3f0cac`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x180338870` gates on the dword version stamp at
    /// `pParams+0x00`: accepts `0x0001_A18C` (V1, `0xA18C` = 41356 B).
    /// Layout confidence: header stamp/size proven; payload opaque/undecoded.
    /// `Default` writes the accepted V1 stamp `0x0001_A18C`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_9C3F0CAC;
}

/// `NvAPI_Unnamed_A241F6FF` accepted V1 stamp (version 1, size `0x20` = 32 B).
pub const NVAPI_UNNAMED_A241F6FF_V1_STAMP: u32 = 0x0001_0020;
/// `NvAPI_Unnamed_A241F6FF` V1 buffer size in bytes.
pub const NVAPI_UNNAMED_A241F6FF_V1_SIZE: usize = 0x20;
/// `NvAPI_Unnamed_A241F6FF` accepted V2 stamp (version 2, size `0x428` = 1064 B). Preferred/default tier.
pub const NVAPI_UNNAMED_A241F6FF_V2_STAMP: u32 = 0x0002_0428;
/// `NvAPI_Unnamed_A241F6FF` V2 buffer size in bytes.
pub const NVAPI_UNNAMED_A241F6FF_V2_SIZE: usize = 0x428;

nvstruct! {
    /// `NvAPI_Unnamed_A241F6FF` V1 parameter struct (stamp `0x0001_0020`, 32 B;
    /// 621.40 handler `0x1801c5470`).
    ///
    /// Layout confidence: the handler proves the dword version-stamp
    /// gate at `+0x00` and the total size encoded in the stamp; the
    /// remaining payload is opaque and not decoded.
    pub struct NVAPI_UNNAMED_A241F6FF_V1 {
        /// +0x00: version stamp; must equal the accepted stamp.
        pub version: NvVersion,
        /// Opaque payload bytes (+0x04..); layout not decoded.
        pub payload: Array<[u8; NVAPI_UNNAMED_A241F6FF_V1_SIZE - 4]>,
    }
}
nvversion! { NVAPI_UNNAMED_A241F6FF_V1(1) = 0x20 }

nvstruct! {
    /// `NvAPI_Unnamed_A241F6FF` V2 parameter struct (stamp `0x0002_0428`, 1064 B;
    /// 621.40 handler `0x1801c5470`).
    ///
    /// Layout confidence: header stamp/size and the listed offset
    /// constraints are proven by static handler disassembly; the
    /// remaining payload is opaque and not decoded.
    ///
    /// This is the preferred/default tier: `Default` writes stamp
    /// `0x0002_0428`.
    pub struct NVAPI_UNNAMED_A241F6FF_V2 {
        /// +0x00: version stamp; must equal the accepted stamp.
        pub version: NvVersion,
        /// Opaque bytes (+0x04..+0x20).
        pub reserved0: Padding<[u8; 28]>,
        /// +0x20: V2 count validated by the handler to `1..=128`
        /// (`mov eax, [rsi + 0x20]`).
        pub count: u32,
        /// Opaque trailing bytes (+0x24..+0x428); not decoded.
        pub payload: Array<[u8; NVAPI_UNNAMED_A241F6FF_V2_SIZE - 0x24]>,
    }
}
nvversion! { @=NVAPI_UNNAMED_A241F6FF NVAPI_UNNAMED_A241F6FF_V2(2) = 0x428 }

nvapi! {
    pub type Unnamed_A241F6FFFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_A241F6FF) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_A241F6FF` (ID `0xa241f6ff`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x1801c5470` gates on the dword version stamp at
    /// `pParams+0x00`: accepts `0x0001_0020` (V1, `0x20` = 32 B) and `0x0002_0428` (V2, `0x428` = 1064 B).
    /// Layout confidence: header stamp/size and listed field offsets are proven;
    /// remaining payload is opaque (see the typed structs).
    /// Extra constraint: V2 (`0x20428`) count at `+0x20` must be in `1..=128`.
    /// Use `NVAPI_UNNAMED_A241F6FF_V1` with a pointer cast for the V1 tier; `Default`
    /// writes the preferred V2 stamp `0x0002_0428`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_A241F6FF;
}

/// `NvAPI_Unnamed_A24985C3` accepted V1 stamp (version 1, size `0x28` = 40 B).
pub const NVAPI_UNNAMED_A24985C3_V1_STAMP: u32 = 0x0001_0028;
/// `NvAPI_Unnamed_A24985C3` V1 buffer size in bytes.
pub const NVAPI_UNNAMED_A24985C3_V1_SIZE: usize = 0x28;

nvstruct! {
    /// `NvAPI_Unnamed_A24985C3` V1 parameter struct (stamp `0x0001_0028`, 40 B;
    /// 621.40 handler `0x18024a280`).
    ///
    /// Layout confidence: the handler proves the dword version-stamp
    /// gate at `+0x00` and the total size encoded in the stamp; the
    /// remaining payload is opaque and not decoded.
    ///
    /// This is the preferred/default tier: `Default` writes stamp
    /// `0x0001_0028`.
    pub struct NVAPI_UNNAMED_A24985C3_V1 {
        /// +0x00: version stamp; must equal the accepted stamp.
        pub version: NvVersion,
        /// Opaque payload bytes (+0x04..); layout not decoded.
        pub payload: Array<[u8; NVAPI_UNNAMED_A24985C3_V1_SIZE - 4]>,
    }
}
nvversion! { @=NVAPI_UNNAMED_A24985C3 NVAPI_UNNAMED_A24985C3_V1(1) = 0x28 }

nvapi! {
    pub type Unnamed_A24985C3Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_A24985C3) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_A24985C3` (ID `0xa24985c3`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x18024a280` gates on the dword version stamp at
    /// `pParams+0x00`: accepts `0x0001_0028` (V1, `0x28` = 40 B).
    /// Layout confidence: header stamp/size proven; payload opaque/undecoded.
    /// `Default` writes the accepted V1 stamp `0x0001_0028`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_A24985C3;
}

/// `NvAPI_Unnamed_AAAB7A56` accepted V1 stamp (version 1, size `0x20` = 32 B).
pub const NVAPI_UNNAMED_AAAB7A56_V1_STAMP: u32 = 0x0001_0020;
/// `NvAPI_Unnamed_AAAB7A56` V1 buffer size in bytes.
pub const NVAPI_UNNAMED_AAAB7A56_V1_SIZE: usize = 0x20;

nvstruct! {
    /// `NvAPI_Unnamed_AAAB7A56` V1 parameter struct (stamp `0x0001_0020`, 32 B;
    /// 621.40 handler `0x180247580`).
    ///
    /// Layout confidence: header stamp/size and the listed offset
    /// constraints are proven by static handler disassembly; the
    /// remaining payload is opaque and not decoded.
    ///
    /// This is the preferred/default tier: `Default` writes stamp
    /// `0x0001_0020`.
    pub struct NVAPI_UNNAMED_AAAB7A56_V1 {
        /// +0x00: version stamp; must equal the accepted stamp.
        pub version: NvVersion,
        /// +0x04: handler compares this dword with `1`
        /// (`mov eax, [rsi + 4]; cmp eax, 1`).
        pub mode: u32,
        /// Opaque trailing bytes (+0x08..+0x20); not decoded.
        pub payload: Array<[u8; NVAPI_UNNAMED_AAAB7A56_V1_SIZE - 0x8]>,
    }
}
nvversion! { @=NVAPI_UNNAMED_AAAB7A56 NVAPI_UNNAMED_AAAB7A56_V1(1) = 0x20 }

nvapi! {
    pub type Unnamed_AAAB7A56Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_AAAB7A56) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_AAAB7A56` (ID `0xaaab7a56`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x180247580` gates on the dword version stamp at
    /// `pParams+0x00`: accepts `0x0001_0020` (V1, `0x20` = 32 B).
    /// Layout confidence: header stamp/size and listed field offsets are proven;
    /// remaining payload is opaque (see the typed structs).
    /// Extra constraint: dword at `+0x04` is compared with `1`.
    /// `Default` writes the accepted V1 stamp `0x0001_0020`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_AAAB7A56;
}

/// `NvAPI_Unnamed_ACD95468` accepted V1 stamp (version 5, size `0x120` = 288 B).
pub const NVAPI_UNNAMED_ACD95468_V1_STAMP: u32 = 0x0005_0120;
/// `NvAPI_Unnamed_ACD95468` V1 buffer size in bytes.
pub const NVAPI_UNNAMED_ACD95468_V1_SIZE: usize = 0x120;

nvstruct! {
    /// `NvAPI_Unnamed_ACD95468` V1 parameter struct (stamp `0x0005_0120`, 288 B;
    /// 621.40 handler `0x1802ad780`).
    ///
    /// Layout confidence: the handler proves the dword version-stamp
    /// gate at `+0x00` and the total size encoded in the stamp; the
    /// remaining payload is opaque and not decoded.
    ///
    /// This is the preferred/default tier: `Default` writes stamp
    /// `0x0005_0120`.
    pub struct NVAPI_UNNAMED_ACD95468_V1 {
        /// +0x00: version stamp; must equal the accepted stamp.
        pub version: NvVersion,
        /// Opaque payload bytes (+0x04..); layout not decoded.
        pub payload: Array<[u8; NVAPI_UNNAMED_ACD95468_V1_SIZE - 4]>,
    }
}
nvversion! { @=NVAPI_UNNAMED_ACD95468 NVAPI_UNNAMED_ACD95468_V1(5) = 0x120 }

nvapi! {
    pub type Unnamed_ACD95468Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_ACD95468) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_ACD95468` (ID `0xacd95468`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x1802ad780` gates on the dword version stamp at
    /// `pParams+0x00`: accepts `0x0005_0120` (V1, `0x120` = 288 B).
    /// Layout confidence: header stamp/size proven; payload opaque/undecoded.
    /// `Default` writes the accepted V1 stamp `0x0005_0120`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_ACD95468;
}

/// `NvAPI_Unnamed_AE8B8E03` accepted V1 stamp (version 1, size `0x10` = 16 B).
pub const NVAPI_UNNAMED_AE8B8E03_V1_STAMP: u32 = 0x0001_0010;
/// `NvAPI_Unnamed_AE8B8E03` V1 buffer size in bytes.
pub const NVAPI_UNNAMED_AE8B8E03_V1_SIZE: usize = 0x10;
/// `NvAPI_Unnamed_AE8B8E03` accepted V2 stamp (version 1, size `0x420` = 1056 B). Preferred/default tier.
pub const NVAPI_UNNAMED_AE8B8E03_V2_STAMP: u32 = 0x0001_0420;
/// `NvAPI_Unnamed_AE8B8E03` V2 buffer size in bytes.
pub const NVAPI_UNNAMED_AE8B8E03_V2_SIZE: usize = 0x420;

nvstruct! {
    /// `NvAPI_Unnamed_AE8B8E03` V1 parameter struct (stamp `0x0001_0010`, 16 B;
    /// 621.40 handler `0x1801c6530`).
    ///
    /// Layout confidence: the handler proves the dword version-stamp
    /// gate at `+0x00` and the total size encoded in the stamp; the
    /// remaining payload is opaque and not decoded.
    pub struct NVAPI_UNNAMED_AE8B8E03_V1 {
        /// +0x00: version stamp; must equal the accepted stamp.
        pub version: NvVersion,
        /// Opaque payload bytes (+0x04..); layout not decoded.
        pub payload: Array<[u8; NVAPI_UNNAMED_AE8B8E03_V1_SIZE - 4]>,
    }
}
nvversion! { NVAPI_UNNAMED_AE8B8E03_V1(1) = 0x10 }

nvstruct! {
    /// `NvAPI_Unnamed_AE8B8E03` V2 parameter struct (stamp `0x0001_0420`, 1056 B;
    /// 621.40 handler `0x1801c6530`).
    ///
    /// Layout confidence: the handler proves the dword version-stamp
    /// gate at `+0x00` and the total size encoded in the stamp; the
    /// remaining payload is opaque and not decoded.
    ///
    /// This is the preferred/default tier: `Default` writes stamp
    /// `0x0001_0420`.
    pub struct NVAPI_UNNAMED_AE8B8E03_V2 {
        /// +0x00: version stamp; must equal the accepted stamp.
        pub version: NvVersion,
        /// Opaque payload bytes (+0x04..); layout not decoded.
        pub payload: Array<[u8; NVAPI_UNNAMED_AE8B8E03_V2_SIZE - 4]>,
    }
}
nvversion! { @=NVAPI_UNNAMED_AE8B8E03 NVAPI_UNNAMED_AE8B8E03_V2(1) = 0x420 }

nvapi! {
    pub type Unnamed_AE8B8E03Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_AE8B8E03) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_AE8B8E03` (ID `0xae8b8e03`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x1801c6530` gates on the dword version stamp at
    /// `pParams+0x00`: accepts `0x0001_0010` (V1, `0x10` = 16 B) and `0x0001_0420` (V2, `0x420` = 1056 B; stamp version 1).
    /// Layout confidence: header stamp/size proven; payload opaque/undecoded.
    /// Use `NVAPI_UNNAMED_AE8B8E03_V1` with a pointer cast for the V1 tier; `Default`
    /// writes the preferred V2 stamp `0x0001_0420`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_AE8B8E03;
}

/// `NvAPI_Unnamed_B98C28BC` accepted V1 stamp (version 1, size `0x3008` = 12296 B).
pub const NVAPI_UNNAMED_B98C28BC_V1_STAMP: u32 = 0x0001_3008;
/// `NvAPI_Unnamed_B98C28BC` V1 buffer size in bytes.
pub const NVAPI_UNNAMED_B98C28BC_V1_SIZE: usize = 0x3008;

nvstruct! {
    /// `NvAPI_Unnamed_B98C28BC` V1 parameter struct (stamp `0x0001_3008`, 12296 B;
    /// 621.40 handler `0x1802adef0`).
    ///
    /// Layout confidence: the handler proves the dword version-stamp
    /// gate at `+0x00` and the total size encoded in the stamp; the
    /// remaining payload is opaque and not decoded.
    ///
    /// This is the preferred/default tier: `Default` writes stamp
    /// `0x0001_3008`.
    pub struct NVAPI_UNNAMED_B98C28BC_V1 {
        /// +0x00: version stamp; must equal the accepted stamp.
        pub version: NvVersion,
        /// Opaque payload bytes (+0x04..); layout not decoded.
        pub payload: Array<[u8; NVAPI_UNNAMED_B98C28BC_V1_SIZE - 4]>,
    }
}
nvversion! { @=NVAPI_UNNAMED_B98C28BC NVAPI_UNNAMED_B98C28BC_V1(1) = 0x3008 }

nvapi! {
    pub type Unnamed_B98C28BCFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_B98C28BC) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_B98C28BC` (ID `0xb98c28bc`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x1802adef0` gates on the dword version stamp at
    /// `pParams+0x00`: accepts `0x0001_3008` (V1, `0x3008` = 12296 B).
    /// Layout confidence: header stamp/size proven; payload opaque/undecoded.
    /// `Default` writes the accepted V1 stamp `0x0001_3008`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_B98C28BC;
}

/// `NvAPI_Unnamed_BD7DC1FB` accepted V1 stamp (version 1, size `0x20` = 32 B).
pub const NVAPI_UNNAMED_BD7DC1FB_V1_STAMP: u32 = 0x0001_0020;
/// `NvAPI_Unnamed_BD7DC1FB` V1 buffer size in bytes.
pub const NVAPI_UNNAMED_BD7DC1FB_V1_SIZE: usize = 0x20;

nvstruct! {
    /// `NvAPI_Unnamed_BD7DC1FB` V1 parameter struct (stamp `0x0001_0020`, 32 B;
    /// 621.40 handler `0x180255470`).
    ///
    /// Layout confidence: the handler proves the dword version-stamp
    /// gate at `+0x00` and the total size encoded in the stamp; the
    /// remaining payload is opaque and not decoded.
    ///
    /// This is the preferred/default tier: `Default` writes stamp
    /// `0x0001_0020`.
    pub struct NVAPI_UNNAMED_BD7DC1FB_V1 {
        /// +0x00: version stamp; must equal the accepted stamp.
        pub version: NvVersion,
        /// Opaque payload bytes (+0x04..); layout not decoded.
        pub payload: Array<[u8; NVAPI_UNNAMED_BD7DC1FB_V1_SIZE - 4]>,
    }
}
nvversion! { @=NVAPI_UNNAMED_BD7DC1FB NVAPI_UNNAMED_BD7DC1FB_V1(1) = 0x20 }

nvapi! {
    pub type Unnamed_BD7DC1FBFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_BD7DC1FB) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_BD7DC1FB` (ID `0xbd7dc1fb`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x180255470` gates on the dword version stamp at
    /// `pParams+0x00`: accepts `0x0001_0020` (V1, `0x20` = 32 B).
    /// Layout confidence: header stamp/size proven; payload opaque/undecoded.
    /// `Default` writes the accepted V1 stamp `0x0001_0020`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_BD7DC1FB;
}

/// `NvAPI_Unnamed_BE48BDAB` accepted V1 stamp (version 1, size `0x118` = 280 B).
pub const NVAPI_UNNAMED_BE48BDAB_V1_STAMP: u32 = 0x0001_0118;
/// `NvAPI_Unnamed_BE48BDAB` V1 buffer size in bytes.
pub const NVAPI_UNNAMED_BE48BDAB_V1_SIZE: usize = 0x118;
/// `NvAPI_Unnamed_BE48BDAB` accepted V2 stamp (version 2, size `0x120` = 288 B). Preferred/default tier.
pub const NVAPI_UNNAMED_BE48BDAB_V2_STAMP: u32 = 0x0002_0120;
/// `NvAPI_Unnamed_BE48BDAB` V2 buffer size in bytes.
pub const NVAPI_UNNAMED_BE48BDAB_V2_SIZE: usize = 0x120;

nvstruct! {
    /// `NvAPI_Unnamed_BE48BDAB` V1 parameter struct (stamp `0x0001_0118`, 280 B;
    /// 621.40 handler `0x1801863c0`).
    ///
    /// Layout confidence: the handler proves the dword version-stamp
    /// gate at `+0x00` and the total size encoded in the stamp; the
    /// remaining payload is opaque and not decoded.
    pub struct NVAPI_UNNAMED_BE48BDAB_V1 {
        /// +0x00: version stamp; must equal the accepted stamp.
        pub version: NvVersion,
        /// Opaque payload bytes (+0x04..); layout not decoded.
        pub payload: Array<[u8; NVAPI_UNNAMED_BE48BDAB_V1_SIZE - 4]>,
    }
}
nvversion! { NVAPI_UNNAMED_BE48BDAB_V1(1) = 0x118 }

nvstruct! {
    /// `NvAPI_Unnamed_BE48BDAB` V2 parameter struct (stamp `0x0002_0120`, 288 B;
    /// 621.40 handler `0x1801863c0`).
    ///
    /// Layout confidence: header stamp/size and the listed offset
    /// constraints are proven by static handler disassembly; the
    /// remaining payload is opaque and not decoded.
    ///
    /// This is the preferred/default tier: `Default` writes stamp
    /// `0x0002_0120`.
    pub struct NVAPI_UNNAMED_BE48BDAB_V2 {
        /// +0x00: version stamp; must equal the accepted stamp.
        pub version: NvVersion,
        /// Opaque bytes (+0x04..+0xD4).
        pub reserved0: Padding<[u8; 208]>,
        /// +0xD4: V2 field copied from the internal buffer dword at `+0x54`
        /// (`mov [rbx + 0xd4], eax`); semantics unproven.
        pub field_0xd4: u32,
        /// Opaque bytes (+0xD8..+0xF0).
        pub reserved1: Padding<[u8; 24]>,
        /// +0xF0: V2 field copied from the internal buffer
        /// (`mov [rbx + 0xf0], eax`); semantics unproven.
        pub field_0xf0: u32,
        /// Opaque trailing bytes (+0xF4..+0x120); not decoded.
        pub payload: Array<[u8; NVAPI_UNNAMED_BE48BDAB_V2_SIZE - 0xF4]>,
    }
}
nvversion! { @=NVAPI_UNNAMED_BE48BDAB NVAPI_UNNAMED_BE48BDAB_V2(2) = 0x120 }

nvapi! {
    pub type Unnamed_BE48BDABFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_BE48BDAB) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_BE48BDAB` (ID `0xbe48bdab`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x1801863c0` gates on the dword version stamp at
    /// `pParams+0x00`: accepts `0x0001_0118` (V1, `0x118` = 280 B) and `0x0002_0120` (V2, `0x120` = 288 B).
    /// Layout confidence: header stamp/size and listed field offsets are proven;
    /// remaining payload is opaque (see the typed structs).
    /// Extra constraint: V2 copies internal fields to `+0xD4` and `+0xF0`.
    /// Use `NVAPI_UNNAMED_BE48BDAB_V1` with a pointer cast for the V1 tier; `Default`
    /// writes the preferred V2 stamp `0x0002_0120`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_BE48BDAB;
}

/// `NvAPI_Unnamed_BE94281E` accepted V1 stamp (version 1, size `0xC0C8` = 49352 B).
pub const NVAPI_UNNAMED_BE94281E_V1_STAMP: u32 = 0x0001_C0C8;
/// `NvAPI_Unnamed_BE94281E` V1 buffer size in bytes.
pub const NVAPI_UNNAMED_BE94281E_V1_SIZE: usize = 0xC0C8;

nvstruct! {
    /// `NvAPI_Unnamed_BE94281E` V1 parameter struct (stamp `0x0001_C0C8`, 49352 B;
    /// 621.40 handler `0x1801cf540`).
    ///
    /// Layout confidence: the handler proves the dword version-stamp
    /// gate at `+0x00` and the total size encoded in the stamp; the
    /// remaining payload is opaque and not decoded.
    ///
    /// This is the preferred/default tier: `Default` writes stamp
    /// `0x0001_C0C8`.
    pub struct NVAPI_UNNAMED_BE94281E_V1 {
        /// +0x00: version stamp; must equal the accepted stamp.
        pub version: NvVersion,
        /// Opaque payload bytes (+0x04..); layout not decoded.
        pub payload: Array<[u8; NVAPI_UNNAMED_BE94281E_V1_SIZE - 4]>,
    }
}
nvversion! { @=NVAPI_UNNAMED_BE94281E NVAPI_UNNAMED_BE94281E_V1(1) = 0xC0C8 }

nvapi! {
    pub type Unnamed_BE94281EFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_BE94281E) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_BE94281E` (ID `0xbe94281e`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x1801cf540` gates on the dword version stamp at
    /// `pParams+0x00`: accepts `0x0001_C0C8` (V1, `0xC0C8` = 49352 B).
    /// Layout confidence: header stamp/size proven; payload opaque/undecoded.
    /// `Default` writes the accepted V1 stamp `0x0001_C0C8`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_BE94281E;
}

/// `NvAPI_Unnamed_BEDE983E` accepted V1 stamp (version 1, size `0x1C` = 28 B).
pub const NVAPI_UNNAMED_BEDE983E_V1_STAMP: u32 = 0x0001_001C;
/// `NvAPI_Unnamed_BEDE983E` V1 buffer size in bytes.
pub const NVAPI_UNNAMED_BEDE983E_V1_SIZE: usize = 0x1C;

nvstruct! {
    /// `NvAPI_Unnamed_BEDE983E` V1 parameter struct (stamp `0x0001_001C`, 28 B;
    /// 621.40 handler `0x18024a660`).
    ///
    /// Layout confidence: the handler proves the dword version-stamp
    /// gate at `+0x00` and the total size encoded in the stamp; the
    /// remaining payload is opaque and not decoded.
    ///
    /// This is the preferred/default tier: `Default` writes stamp
    /// `0x0001_001C`.
    pub struct NVAPI_UNNAMED_BEDE983E_V1 {
        /// +0x00: version stamp; must equal the accepted stamp.
        pub version: NvVersion,
        /// Opaque payload bytes (+0x04..); layout not decoded.
        pub payload: Array<[u8; NVAPI_UNNAMED_BEDE983E_V1_SIZE - 4]>,
    }
}
nvversion! { @=NVAPI_UNNAMED_BEDE983E NVAPI_UNNAMED_BEDE983E_V1(1) = 0x1C }

nvapi! {
    pub type Unnamed_BEDE983EFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_BEDE983E) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_BEDE983E` (ID `0xbede983e`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x18024a660` gates on the dword version stamp at
    /// `pParams+0x00`: accepts `0x0001_001C` (V1, `0x1C` = 28 B).
    /// Layout confidence: header stamp/size proven; payload opaque/undecoded.
    /// `Default` writes the accepted V1 stamp `0x0001_001C`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_BEDE983E;
}

/// `NvAPI_Unnamed_C268BC22` accepted V1 stamp (version 1, size `0x2348` = 9032 B).
pub const NVAPI_UNNAMED_C268BC22_V1_STAMP: u32 = 0x0001_2348;
/// `NvAPI_Unnamed_C268BC22` V1 buffer size in bytes.
pub const NVAPI_UNNAMED_C268BC22_V1_SIZE: usize = 0x2348;

nvstruct! {
    /// `NvAPI_Unnamed_C268BC22` V1 parameter struct (stamp `0x0001_2348`, 9032 B;
    /// 621.40 handler `0x1801d0730`).
    ///
    /// Layout confidence: the handler proves the dword version-stamp
    /// gate at `+0x00` and the total size encoded in the stamp; the
    /// remaining payload is opaque and not decoded.
    ///
    /// This is the preferred/default tier: `Default` writes stamp
    /// `0x0001_2348`.
    pub struct NVAPI_UNNAMED_C268BC22_V1 {
        /// +0x00: version stamp; must equal the accepted stamp.
        pub version: NvVersion,
        /// Opaque payload bytes (+0x04..); layout not decoded.
        pub payload: Array<[u8; NVAPI_UNNAMED_C268BC22_V1_SIZE - 4]>,
    }
}
nvversion! { @=NVAPI_UNNAMED_C268BC22 NVAPI_UNNAMED_C268BC22_V1(1) = 0x2348 }

nvapi! {
    pub type Unnamed_C268BC22Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_C268BC22) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_C268BC22` (ID `0xc268bc22`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x1801d0730` gates on the dword version stamp at
    /// `pParams+0x00`: accepts `0x0001_2348` (V1, `0x2348` = 9032 B).
    /// Layout confidence: header stamp/size proven; payload opaque/undecoded.
    /// `Default` writes the accepted V1 stamp `0x0001_2348`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_C268BC22;
}

/// `NvAPI_Unnamed_C3282B80` accepted V1 stamp (version 13, size `0x2810` = 10256 B).
pub const NVAPI_UNNAMED_C3282B80_V1_STAMP: u32 = 0x000D_2810;
/// `NvAPI_Unnamed_C3282B80` V1 buffer size in bytes.
pub const NVAPI_UNNAMED_C3282B80_V1_SIZE: usize = 0x2810;

nvstruct! {
    /// `NvAPI_Unnamed_C3282B80` V1 parameter struct (stamp `0x000D_2810`, 10256 B;
    /// 621.40 handler `0x18029e0a0`).
    ///
    /// Layout confidence: the handler proves the dword version-stamp
    /// gate at `+0x00` and the total size encoded in the stamp; the
    /// remaining payload is opaque and not decoded.
    ///
    /// This is the preferred/default tier: `Default` writes stamp
    /// `0x000D_2810`.
    pub struct NVAPI_UNNAMED_C3282B80_V1 {
        /// +0x00: version stamp; must equal the accepted stamp.
        pub version: NvVersion,
        /// Opaque payload bytes (+0x04..); layout not decoded.
        pub payload: Array<[u8; NVAPI_UNNAMED_C3282B80_V1_SIZE - 4]>,
    }
}
nvversion! { @=NVAPI_UNNAMED_C3282B80 NVAPI_UNNAMED_C3282B80_V1(13) = 0x2810 }

nvapi! {
    pub type Unnamed_C3282B80Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_C3282B80) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_C3282B80` (ID `0xc3282b80`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x18029e0a0` gates on the dword version stamp at
    /// `pParams+0x00`: accepts `0x000D_2810` (V1, `0x2810` = 10256 B).
    /// Layout confidence: header stamp/size proven; payload opaque/undecoded.
    /// `Default` writes the accepted V1 stamp `0x000D_2810`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_C3282B80;
}

/// `NvAPI_Unnamed_C374C29E` accepted V1 stamp (version 1, size `0xA188` = 41352 B).
pub const NVAPI_UNNAMED_C374C29E_V1_STAMP: u32 = 0x0001_A188;
/// `NvAPI_Unnamed_C374C29E` V1 buffer size in bytes.
pub const NVAPI_UNNAMED_C374C29E_V1_SIZE: usize = 0xA188;

nvstruct! {
    /// `NvAPI_Unnamed_C374C29E` V1 parameter struct (stamp `0x0001_A188`, 41352 B;
    /// 621.40 handler `0x1803357e0`).
    ///
    /// Layout confidence: the handler proves the dword version-stamp
    /// gate at `+0x00` and the total size encoded in the stamp; the
    /// remaining payload is opaque and not decoded.
    ///
    /// This is the preferred/default tier: `Default` writes stamp
    /// `0x0001_A188`.
    pub struct NVAPI_UNNAMED_C374C29E_V1 {
        /// +0x00: version stamp; must equal the accepted stamp.
        pub version: NvVersion,
        /// Opaque payload bytes (+0x04..); layout not decoded.
        pub payload: Array<[u8; NVAPI_UNNAMED_C374C29E_V1_SIZE - 4]>,
    }
}
nvversion! { @=NVAPI_UNNAMED_C374C29E NVAPI_UNNAMED_C374C29E_V1(1) = 0xA188 }

nvapi! {
    pub type Unnamed_C374C29EFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_C374C29E) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_C374C29E` (ID `0xc374c29e`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x1803357e0` gates on the dword version stamp at
    /// `pParams+0x00`: accepts `0x0001_A188` (V1, `0xA188` = 41352 B).
    /// Layout confidence: header stamp/size proven; payload opaque/undecoded.
    /// `Default` writes the accepted V1 stamp `0x0001_A188`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_C374C29E;
}

/// `NvAPI_Unnamed_C570AE07` accepted V1 stamp (version 1, size `0x20` = 32 B).
pub const NVAPI_UNNAMED_C570AE07_V1_STAMP: u32 = 0x0001_0020;
/// `NvAPI_Unnamed_C570AE07` V1 buffer size in bytes.
pub const NVAPI_UNNAMED_C570AE07_V1_SIZE: usize = 0x20;

nvstruct! {
    /// `NvAPI_Unnamed_C570AE07` V1 parameter struct (stamp `0x0001_0020`, 32 B;
    /// 621.40 handler `0x1802543b0`).
    ///
    /// Layout confidence: the handler proves the dword version-stamp
    /// gate at `+0x00` and the total size encoded in the stamp; the
    /// remaining payload is opaque and not decoded.
    ///
    /// This is the preferred/default tier: `Default` writes stamp
    /// `0x0001_0020`.
    pub struct NVAPI_UNNAMED_C570AE07_V1 {
        /// +0x00: version stamp; must equal the accepted stamp.
        pub version: NvVersion,
        /// Opaque payload bytes (+0x04..); layout not decoded.
        pub payload: Array<[u8; NVAPI_UNNAMED_C570AE07_V1_SIZE - 4]>,
    }
}
nvversion! { @=NVAPI_UNNAMED_C570AE07 NVAPI_UNNAMED_C570AE07_V1(1) = 0x20 }

nvapi! {
    pub type Unnamed_C570AE07Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_C570AE07) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_C570AE07` (ID `0xc570ae07`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x1802543b0` gates on the dword version stamp at
    /// `pParams+0x00`: accepts `0x0001_0020` (V1, `0x20` = 32 B).
    /// Layout confidence: header stamp/size proven; payload opaque/undecoded.
    /// `Default` writes the accepted V1 stamp `0x0001_0020`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_C570AE07;
}

/// `NvAPI_Unnamed_C78AB939` accepted V1 stamp (version 1, size `0xA188` = 41352 B).
pub const NVAPI_UNNAMED_C78AB939_V1_STAMP: u32 = 0x0001_A188;
/// `NvAPI_Unnamed_C78AB939` V1 buffer size in bytes.
pub const NVAPI_UNNAMED_C78AB939_V1_SIZE: usize = 0xA188;

nvstruct! {
    /// `NvAPI_Unnamed_C78AB939` V1 parameter struct (stamp `0x0001_A188`, 41352 B;
    /// 621.40 handler `0x18033eff0`).
    ///
    /// Layout confidence: the handler proves the dword version-stamp
    /// gate at `+0x00` and the total size encoded in the stamp; the
    /// remaining payload is opaque and not decoded.
    ///
    /// This is the preferred/default tier: `Default` writes stamp
    /// `0x0001_A188`.
    pub struct NVAPI_UNNAMED_C78AB939_V1 {
        /// +0x00: version stamp; must equal the accepted stamp.
        pub version: NvVersion,
        /// Opaque payload bytes (+0x04..); layout not decoded.
        pub payload: Array<[u8; NVAPI_UNNAMED_C78AB939_V1_SIZE - 4]>,
    }
}
nvversion! { @=NVAPI_UNNAMED_C78AB939 NVAPI_UNNAMED_C78AB939_V1(1) = 0xA188 }

nvapi! {
    pub type Unnamed_C78AB939Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_C78AB939) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_C78AB939` (ID `0xc78ab939`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x18033eff0` gates on the dword version stamp at
    /// `pParams+0x00`: accepts `0x0001_A188` (V1, `0xA188` = 41352 B).
    /// Layout confidence: header stamp/size proven; payload opaque/undecoded.
    /// `Default` writes the accepted V1 stamp `0x0001_A188`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_C78AB939;
}

/// `NvAPI_Unnamed_CC16585C` accepted V1 stamp (version 1, size `0xA308` = 41736 B).
pub const NVAPI_UNNAMED_CC16585C_V1_STAMP: u32 = 0x0001_A308;
/// `NvAPI_Unnamed_CC16585C` V1 buffer size in bytes.
pub const NVAPI_UNNAMED_CC16585C_V1_SIZE: usize = 0xA308;

nvstruct! {
    /// `NvAPI_Unnamed_CC16585C` V1 parameter struct (stamp `0x0001_A308`, 41736 B;
    /// 621.40 handler `0x18033d380`).
    ///
    /// Layout confidence: the handler proves the dword version-stamp
    /// gate at `+0x00` and the total size encoded in the stamp; the
    /// remaining payload is opaque and not decoded.
    ///
    /// This is the preferred/default tier: `Default` writes stamp
    /// `0x0001_A308`.
    pub struct NVAPI_UNNAMED_CC16585C_V1 {
        /// +0x00: version stamp; must equal the accepted stamp.
        pub version: NvVersion,
        /// Opaque payload bytes (+0x04..); layout not decoded.
        pub payload: Array<[u8; NVAPI_UNNAMED_CC16585C_V1_SIZE - 4]>,
    }
}
nvversion! { @=NVAPI_UNNAMED_CC16585C NVAPI_UNNAMED_CC16585C_V1(1) = 0xA308 }

nvapi! {
    pub type Unnamed_CC16585CFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_CC16585C) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_CC16585C` (ID `0xcc16585c`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x18033d380` gates on the dword version stamp at
    /// `pParams+0x00`: accepts `0x0001_A308` (V1, `0xA308` = 41736 B).
    /// Layout confidence: header stamp/size proven; payload opaque/undecoded.
    /// `Default` writes the accepted V1 stamp `0x0001_A308`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_CC16585C;
}

/// `NvAPI_Unnamed_D0823634` accepted V1 stamp (version 1, size `0xC` = 12 B).
pub const NVAPI_UNNAMED_D0823634_V1_STAMP: u32 = 0x0001_000C;
/// `NvAPI_Unnamed_D0823634` V1 buffer size in bytes.
pub const NVAPI_UNNAMED_D0823634_V1_SIZE: usize = 0xC;
/// `NvAPI_Unnamed_D0823634` accepted V2 stamp (version 2, size `0x28` = 40 B). Preferred/default tier.
pub const NVAPI_UNNAMED_D0823634_V2_STAMP: u32 = 0x0002_0028;
/// `NvAPI_Unnamed_D0823634` V2 buffer size in bytes.
pub const NVAPI_UNNAMED_D0823634_V2_SIZE: usize = 0x28;

nvstruct! {
    /// `NvAPI_Unnamed_D0823634` V1 parameter struct (stamp `0x0001_000C`, 12 B;
    /// 621.40 handler `0x180222aa0`).
    ///
    /// Layout confidence: header stamp/size and the listed offset
    /// constraints are proven by static handler disassembly; the
    /// remaining payload is opaque and not decoded.
    pub struct NVAPI_UNNAMED_D0823634_V1 {
        /// +0x00: version stamp; must equal the accepted stamp.
        pub version: NvVersion,
        /// Unknown bytes (+0x04..+0x08).
        pub reserved0: Padding<[u8; 4]>,
        /// +0x08: V1 field copied into the internal V2 buffer at `+0x24`
        /// and copied back for V1 (`mov eax, [r14 + 8]`); semantics unproven.
        pub field_0x08: u32,
    }
}
nvversion! { NVAPI_UNNAMED_D0823634_V1(1) = 0xC }

nvstruct! {
    /// `NvAPI_Unnamed_D0823634` V2 parameter struct (stamp `0x0002_0028`, 40 B;
    /// 621.40 handler `0x180222aa0`).
    ///
    /// Layout confidence: the handler proves the dword version-stamp
    /// gate at `+0x00` and the total size encoded in the stamp; the
    /// remaining payload is opaque and not decoded.
    ///
    /// This is the preferred/default tier: `Default` writes stamp
    /// `0x0002_0028`.
    pub struct NVAPI_UNNAMED_D0823634_V2 {
        /// +0x00: version stamp; must equal the accepted stamp.
        pub version: NvVersion,
        /// Opaque payload bytes (+0x04..); layout not decoded.
        pub payload: Array<[u8; NVAPI_UNNAMED_D0823634_V2_SIZE - 4]>,
    }
}
nvversion! { @=NVAPI_UNNAMED_D0823634 NVAPI_UNNAMED_D0823634_V2(2) = 0x28 }

nvapi! {
    pub type Unnamed_D0823634Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_D0823634) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_D0823634` (ID `0xd0823634`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x180222aa0` gates on the dword version stamp at
    /// `pParams+0x00`: accepts `0x0001_000C` (V1, `0xC` = 12 B) and `0x0002_0028` (V2, `0x28` = 40 B).
    /// Layout confidence: header stamp/size and listed field offsets are proven;
    /// remaining payload is opaque (see the typed structs).
    /// Extra constraint: V1 copies its dword `+0x08` field through the V2 buffer.
    /// Use `NVAPI_UNNAMED_D0823634_V1` with a pointer cast for the V1 tier; `Default`
    /// writes the preferred V2 stamp `0x0002_0028`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_D0823634;
}

/// `NvAPI_Unnamed_D36EE85C` accepted V1 stamp (version 1, size `0x198` = 408 B).
pub const NVAPI_UNNAMED_D36EE85C_V1_STAMP: u32 = 0x0001_0198;
/// `NvAPI_Unnamed_D36EE85C` V1 buffer size in bytes.
pub const NVAPI_UNNAMED_D36EE85C_V1_SIZE: usize = 0x198;
/// `NvAPI_Unnamed_D36EE85C` accepted V2 stamp (version 2, size `0xA20` = 2592 B). Preferred/default tier.
pub const NVAPI_UNNAMED_D36EE85C_V2_STAMP: u32 = 0x0002_0A20;
/// `NvAPI_Unnamed_D36EE85C` V2 buffer size in bytes.
pub const NVAPI_UNNAMED_D36EE85C_V2_SIZE: usize = 0xA20;

nvstruct! {
    /// `NvAPI_Unnamed_D36EE85C` V1 parameter struct (stamp `0x0001_0198`, 408 B;
    /// 621.40 handler `0x1801c7ff0`).
    ///
    /// Layout confidence: the handler proves the dword version-stamp
    /// gate at `+0x00` and the total size encoded in the stamp; the
    /// remaining payload is opaque and not decoded.
    pub struct NVAPI_UNNAMED_D36EE85C_V1 {
        /// +0x00: version stamp; must equal the accepted stamp.
        pub version: NvVersion,
        /// Opaque payload bytes (+0x04..); layout not decoded.
        pub payload: Array<[u8; NVAPI_UNNAMED_D36EE85C_V1_SIZE - 4]>,
    }
}
nvversion! { NVAPI_UNNAMED_D36EE85C_V1(1) = 0x198 }

nvstruct! {
    /// `NvAPI_Unnamed_D36EE85C` V2 parameter struct (stamp `0x0002_0A20`, 2592 B;
    /// 621.40 handler `0x1801c7ff0`).
    ///
    /// Layout confidence: header stamp/size and the listed offset
    /// constraints are proven by static handler disassembly; the
    /// remaining payload is opaque and not decoded.
    ///
    /// This is the preferred/default tier: `Default` writes stamp
    /// `0x0002_0A20`.
    pub struct NVAPI_UNNAMED_D36EE85C_V2 {
        /// +0x00: version stamp; must equal the accepted stamp.
        pub version: NvVersion,
        /// Opaque bytes (+0x04..+0x618).
        pub reserved0: Padding<[u8; 1556]>,
        /// +0x618: V2 count validated by the handler to `1..=128`
        /// (`mov eax, [rsi + 0x618]`).
        pub count: u32,
        /// Opaque trailing bytes (+0x61C..+0xA20); not decoded.
        pub payload: Array<[u8; NVAPI_UNNAMED_D36EE85C_V2_SIZE - 0x61C]>,
    }
}
nvversion! { @=NVAPI_UNNAMED_D36EE85C NVAPI_UNNAMED_D36EE85C_V2(2) = 0xA20 }

nvapi! {
    pub type Unnamed_D36EE85CFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_D36EE85C) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_D36EE85C` (ID `0xd36ee85c`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x1801c7ff0` gates on the dword version stamp at
    /// `pParams+0x00`: accepts `0x0001_0198` (V1, `0x198` = 408 B) and `0x0002_0A20` (V2, `0xA20` = 2592 B).
    /// Layout confidence: header stamp/size and listed field offsets are proven;
    /// remaining payload is opaque (see the typed structs).
    /// Extra constraint: V2 (`0x20A20`) count at `+0x618` must be in `1..=128`.
    /// Use `NVAPI_UNNAMED_D36EE85C_V1` with a pointer cast for the V1 tier; `Default`
    /// writes the preferred V2 stamp `0x0002_0A20`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_D36EE85C;
}

/// `NvAPI_Unnamed_D5CC9797` accepted V1 stamp (version 1, size `0x948C` = 38028 B).
pub const NVAPI_UNNAMED_D5CC9797_V1_STAMP: u32 = 0x0001_948C;
/// `NvAPI_Unnamed_D5CC9797` V1 buffer size in bytes.
pub const NVAPI_UNNAMED_D5CC9797_V1_SIZE: usize = 0x948C;

nvstruct! {
    /// `NvAPI_Unnamed_D5CC9797` V1 parameter struct (stamp `0x0001_948C`, 38028 B;
    /// 621.40 handler `0x180260390`).
    ///
    /// Layout confidence: the handler proves the dword version-stamp
    /// gate at `+0x00` and the total size encoded in the stamp; the
    /// remaining payload is opaque and not decoded.
    ///
    /// This is the preferred/default tier: `Default` writes stamp
    /// `0x0001_948C`.
    pub struct NVAPI_UNNAMED_D5CC9797_V1 {
        /// +0x00: version stamp; must equal the accepted stamp.
        pub version: NvVersion,
        /// Opaque payload bytes (+0x04..); layout not decoded.
        pub payload: Array<[u8; NVAPI_UNNAMED_D5CC9797_V1_SIZE - 4]>,
    }
}
nvversion! { @=NVAPI_UNNAMED_D5CC9797 NVAPI_UNNAMED_D5CC9797_V1(1) = 0x948C }

nvapi! {
    pub type Unnamed_D5CC9797Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_D5CC9797) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_D5CC9797` (ID `0xd5cc9797`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x180260390` gates on the dword version stamp at
    /// `pParams+0x00`: accepts `0x0001_948C` (V1, `0x948C` = 38028 B).
    /// Layout confidence: header stamp/size proven; payload opaque/undecoded.
    /// `Default` writes the accepted V1 stamp `0x0001_948C`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_D5CC9797;
}

/// `NvAPI_Unnamed_D663DFFB` accepted V1 stamp (version 1, size `0xC` = 12 B).
pub const NVAPI_UNNAMED_D663DFFB_V1_STAMP: u32 = 0x0001_000C;
/// `NvAPI_Unnamed_D663DFFB` V1 buffer size in bytes.
pub const NVAPI_UNNAMED_D663DFFB_V1_SIZE: usize = 0xC;

nvstruct! {
    /// `NvAPI_Unnamed_D663DFFB` V1 parameter struct (stamp `0x0001_000C`, 12 B;
    /// 621.40 handler `0x180249550`).
    ///
    /// Layout confidence: the handler proves the dword version-stamp
    /// gate at `+0x00` and the total size encoded in the stamp; the
    /// remaining payload is opaque and not decoded.
    ///
    /// This is the preferred/default tier: `Default` writes stamp
    /// `0x0001_000C`.
    pub struct NVAPI_UNNAMED_D663DFFB_V1 {
        /// +0x00: version stamp; must equal the accepted stamp.
        pub version: NvVersion,
        /// Opaque payload bytes (+0x04..); layout not decoded.
        pub payload: Array<[u8; NVAPI_UNNAMED_D663DFFB_V1_SIZE - 4]>,
    }
}
nvversion! { @=NVAPI_UNNAMED_D663DFFB NVAPI_UNNAMED_D663DFFB_V1(1) = 0xC }

nvapi! {
    pub type Unnamed_D663DFFBFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_D663DFFB) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_D663DFFB` (ID `0xd663dffb`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x180249550` gates on the dword version stamp at
    /// `pParams+0x00`: accepts `0x0001_000C` (V1, `0xC` = 12 B).
    /// Layout confidence: header stamp/size proven; payload opaque/undecoded.
    /// `Default` writes the accepted V1 stamp `0x0001_000C`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_D663DFFB;
}

/// `NvAPI_Unnamed_D974E707` accepted V1 stamp (version 1, size `0xA900` = 43264 B).
pub const NVAPI_UNNAMED_D974E707_V1_STAMP: u32 = 0x0001_A900;
/// `NvAPI_Unnamed_D974E707` V1 buffer size in bytes.
pub const NVAPI_UNNAMED_D974E707_V1_SIZE: usize = 0xA900;

nvstruct! {
    /// `NvAPI_Unnamed_D974E707` V1 parameter struct (stamp `0x0001_A900`, 43264 B;
    /// 621.40 handler `0x180185600`).
    ///
    /// Layout confidence: the handler proves the dword version-stamp
    /// gate at `+0x00` and the total size encoded in the stamp; the
    /// remaining payload is opaque and not decoded.
    ///
    /// This is the preferred/default tier: `Default` writes stamp
    /// `0x0001_A900`.
    pub struct NVAPI_UNNAMED_D974E707_V1 {
        /// +0x00: version stamp; must equal the accepted stamp.
        pub version: NvVersion,
        /// Opaque payload bytes (+0x04..); layout not decoded.
        pub payload: Array<[u8; NVAPI_UNNAMED_D974E707_V1_SIZE - 4]>,
    }
}
nvversion! { @=NVAPI_UNNAMED_D974E707 NVAPI_UNNAMED_D974E707_V1(1) = 0xA900 }

nvapi! {
    pub type Unnamed_D974E707Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_D974E707) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_D974E707` (ID `0xd974e707`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x180185600` gates on the dword version stamp at
    /// `pParams+0x00`: accepts `0x0001_A900` (V1, `0xA900` = 43264 B).
    /// Layout confidence: header stamp/size proven; payload opaque/undecoded.
    /// `Default` writes the accepted V1 stamp `0x0001_A900`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_D974E707;
}

/// `NvAPI_Unnamed_D977E2C0` accepted V1 stamp (version 1, size `0x9D0` = 2512 B).
pub const NVAPI_UNNAMED_D977E2C0_V1_STAMP: u32 = 0x0001_09D0;
/// `NvAPI_Unnamed_D977E2C0` V1 buffer size in bytes.
pub const NVAPI_UNNAMED_D977E2C0_V1_SIZE: usize = 0x9D0;

nvstruct! {
    /// `NvAPI_Unnamed_D977E2C0` V1 parameter struct (stamp `0x0001_09D0`, 2512 B;
    /// 621.40 handler `0x1801e7a90`).
    ///
    /// Layout confidence: the handler proves the dword version-stamp
    /// gate at `+0x00` and the total size encoded in the stamp; the
    /// remaining payload is opaque and not decoded.
    ///
    /// This is the preferred/default tier: `Default` writes stamp
    /// `0x0001_09D0`.
    pub struct NVAPI_UNNAMED_D977E2C0_V1 {
        /// +0x00: version stamp; must equal the accepted stamp.
        pub version: NvVersion,
        /// Opaque payload bytes (+0x04..); layout not decoded.
        pub payload: Array<[u8; NVAPI_UNNAMED_D977E2C0_V1_SIZE - 4]>,
    }
}
nvversion! { @=NVAPI_UNNAMED_D977E2C0 NVAPI_UNNAMED_D977E2C0_V1(1) = 0x9D0 }

nvapi! {
    pub type Unnamed_D977E2C0Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_D977E2C0) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_D977E2C0` (ID `0xd977e2c0`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x1801e7a90` gates on the dword version stamp at
    /// `pParams+0x00`: accepts `0x0001_09D0` (V1, `0x9D0` = 2512 B).
    /// Layout confidence: header stamp/size proven; payload opaque/undecoded.
    /// `Default` writes the accepted V1 stamp `0x0001_09D0`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_D977E2C0;
}

/// `NvAPI_Unnamed_DC3E2E7A` accepted V1 stamp (version 13, size `0x1814` = 6164 B).
pub const NVAPI_UNNAMED_DC3E2E7A_V1_STAMP: u32 = 0x000D_1814;
/// `NvAPI_Unnamed_DC3E2E7A` V1 buffer size in bytes.
pub const NVAPI_UNNAMED_DC3E2E7A_V1_SIZE: usize = 0x1814;

nvstruct! {
    /// `NvAPI_Unnamed_DC3E2E7A` V1 parameter struct (stamp `0x000D_1814`, 6164 B;
    /// 621.40 handler `0x1802ac760`).
    ///
    /// Layout confidence: the handler proves the dword version-stamp
    /// gate at `+0x00` and the total size encoded in the stamp; the
    /// remaining payload is opaque and not decoded.
    ///
    /// This is the preferred/default tier: `Default` writes stamp
    /// `0x000D_1814`.
    pub struct NVAPI_UNNAMED_DC3E2E7A_V1 {
        /// +0x00: version stamp; must equal the accepted stamp.
        pub version: NvVersion,
        /// Opaque payload bytes (+0x04..); layout not decoded.
        pub payload: Array<[u8; NVAPI_UNNAMED_DC3E2E7A_V1_SIZE - 4]>,
    }
}
nvversion! { @=NVAPI_UNNAMED_DC3E2E7A NVAPI_UNNAMED_DC3E2E7A_V1(13) = 0x1814 }

nvapi! {
    pub type Unnamed_DC3E2E7AFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_DC3E2E7A) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_DC3E2E7A` (ID `0xdc3e2e7a`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x1802ac760` gates on the dword version stamp at
    /// `pParams+0x00`: accepts `0x000D_1814` (V1, `0x1814` = 6164 B).
    /// Layout confidence: header stamp/size proven; payload opaque/undecoded.
    /// `Default` writes the accepted V1 stamp `0x000D_1814`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_DC3E2E7A;
}

/// `NvAPI_Unnamed_DCB10EB4` accepted V1 stamp (version 1, size `0x108` = 264 B).
pub const NVAPI_UNNAMED_DCB10EB4_V1_STAMP: u32 = 0x0001_0108;
/// `NvAPI_Unnamed_DCB10EB4` V1 buffer size in bytes.
pub const NVAPI_UNNAMED_DCB10EB4_V1_SIZE: usize = 0x108;

nvstruct! {
    /// `NvAPI_Unnamed_DCB10EB4` V1 parameter struct (stamp `0x0001_0108`, 264 B;
    /// 621.40 handler `0x180429190`).
    ///
    /// Layout confidence: the handler proves the dword version-stamp
    /// gate at `+0x00` and the total size encoded in the stamp; the
    /// remaining payload is opaque and not decoded.
    ///
    /// This is the preferred/default tier: `Default` writes stamp
    /// `0x0001_0108`.
    pub struct NVAPI_UNNAMED_DCB10EB4_V1 {
        /// +0x00: version stamp; must equal the accepted stamp.
        pub version: NvVersion,
        /// Opaque payload bytes (+0x04..); layout not decoded.
        pub payload: Array<[u8; NVAPI_UNNAMED_DCB10EB4_V1_SIZE - 4]>,
    }
}
nvversion! { @=NVAPI_UNNAMED_DCB10EB4 NVAPI_UNNAMED_DCB10EB4_V1(1) = 0x108 }

nvapi! {
    pub type Unnamed_DCB10EB4Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_DCB10EB4) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_DCB10EB4` (ID `0xdcb10eb4`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x180429190` gates on the dword version stamp at
    /// `pParams+0x00`: accepts `0x0001_0108` (V1, `0x108` = 264 B).
    /// Layout confidence: header stamp/size proven; payload opaque/undecoded.
    /// `Default` writes the accepted V1 stamp `0x0001_0108`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_DCB10EB4;
}

/// `NvAPI_Unnamed_DFB987FB` accepted V1 stamp (version 1, size `0x20` = 32 B).
pub const NVAPI_UNNAMED_DFB987FB_V1_STAMP: u32 = 0x0001_0020;
/// `NvAPI_Unnamed_DFB987FB` V1 buffer size in bytes.
pub const NVAPI_UNNAMED_DFB987FB_V1_SIZE: usize = 0x20;

nvstruct! {
    /// `NvAPI_Unnamed_DFB987FB` V1 parameter struct (stamp `0x0001_0020`, 32 B;
    /// 621.40 handler `0x1802550a0`).
    ///
    /// Layout confidence: the handler proves the dword version-stamp
    /// gate at `+0x00` and the total size encoded in the stamp; the
    /// remaining payload is opaque and not decoded.
    ///
    /// This is the preferred/default tier: `Default` writes stamp
    /// `0x0001_0020`.
    pub struct NVAPI_UNNAMED_DFB987FB_V1 {
        /// +0x00: version stamp; must equal the accepted stamp.
        pub version: NvVersion,
        /// Opaque payload bytes (+0x04..); layout not decoded.
        pub payload: Array<[u8; NVAPI_UNNAMED_DFB987FB_V1_SIZE - 4]>,
    }
}
nvversion! { @=NVAPI_UNNAMED_DFB987FB NVAPI_UNNAMED_DFB987FB_V1(1) = 0x20 }

nvapi! {
    pub type Unnamed_DFB987FBFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_DFB987FB) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_DFB987FB` (ID `0xdfb987fb`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x1802550a0` gates on the dword version stamp at
    /// `pParams+0x00`: accepts `0x0001_0020` (V1, `0x20` = 32 B).
    /// Layout confidence: header stamp/size proven; payload opaque/undecoded.
    /// `Default` writes the accepted V1 stamp `0x0001_0020`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_DFB987FB;
}

/// `NvAPI_Unnamed_E348E803` accepted V1 stamp (version 1, size `0xA188` = 41352 B).
pub const NVAPI_UNNAMED_E348E803_V1_STAMP: u32 = 0x0001_A188;
/// `NvAPI_Unnamed_E348E803` V1 buffer size in bytes.
pub const NVAPI_UNNAMED_E348E803_V1_SIZE: usize = 0xA188;

nvstruct! {
    /// `NvAPI_Unnamed_E348E803` V1 parameter struct (stamp `0x0001_A188`, 41352 B;
    /// 621.40 handler `0x18033cb80`).
    ///
    /// Layout confidence: the handler proves the dword version-stamp
    /// gate at `+0x00` and the total size encoded in the stamp; the
    /// remaining payload is opaque and not decoded.
    ///
    /// This is the preferred/default tier: `Default` writes stamp
    /// `0x0001_A188`.
    pub struct NVAPI_UNNAMED_E348E803_V1 {
        /// +0x00: version stamp; must equal the accepted stamp.
        pub version: NvVersion,
        /// Opaque payload bytes (+0x04..); layout not decoded.
        pub payload: Array<[u8; NVAPI_UNNAMED_E348E803_V1_SIZE - 4]>,
    }
}
nvversion! { @=NVAPI_UNNAMED_E348E803 NVAPI_UNNAMED_E348E803_V1(1) = 0xA188 }

nvapi! {
    pub type Unnamed_E348E803Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_E348E803) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_E348E803` (ID `0xe348e803`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x18033cb80` gates on the dword version stamp at
    /// `pParams+0x00`: accepts `0x0001_A188` (V1, `0xA188` = 41352 B).
    /// Layout confidence: header stamp/size proven; payload opaque/undecoded.
    /// `Default` writes the accepted V1 stamp `0x0001_A188`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_E348E803;
}

/// `NvAPI_Unnamed_E5EF574D` accepted V1 stamp (version 1, size `0xC` = 12 B).
pub const NVAPI_UNNAMED_E5EF574D_V1_STAMP: u32 = 0x0001_000C;
/// `NvAPI_Unnamed_E5EF574D` V1 buffer size in bytes.
pub const NVAPI_UNNAMED_E5EF574D_V1_SIZE: usize = 0xC;

nvstruct! {
    /// `NvAPI_Unnamed_E5EF574D` V1 parameter struct (stamp `0x0001_000C`, 12 B;
    /// 621.40 handler `0x180247120`).
    ///
    /// Layout confidence: the handler proves the dword version-stamp
    /// gate at `+0x00` and the total size encoded in the stamp; the
    /// remaining payload is opaque and not decoded.
    ///
    /// This is the preferred/default tier: `Default` writes stamp
    /// `0x0001_000C`.
    pub struct NVAPI_UNNAMED_E5EF574D_V1 {
        /// +0x00: version stamp; must equal the accepted stamp.
        pub version: NvVersion,
        /// Opaque payload bytes (+0x04..); layout not decoded.
        pub payload: Array<[u8; NVAPI_UNNAMED_E5EF574D_V1_SIZE - 4]>,
    }
}
nvversion! { @=NVAPI_UNNAMED_E5EF574D NVAPI_UNNAMED_E5EF574D_V1(1) = 0xC }

nvapi! {
    pub type Unnamed_E5EF574DFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_E5EF574D) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_E5EF574D` (ID `0xe5ef574d`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x180247120` gates on the dword version stamp at
    /// `pParams+0x00`: accepts `0x0001_000C` (V1, `0xC` = 12 B).
    /// Layout confidence: header stamp/size proven; payload opaque/undecoded.
    /// `Default` writes the accepted V1 stamp `0x0001_000C`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_E5EF574D;
}

/// `NvAPI_Unnamed_E6AAED18` accepted V1 stamp (version 1, size `0x2348` = 9032 B).
pub const NVAPI_UNNAMED_E6AAED18_V1_STAMP: u32 = 0x0001_2348;
/// `NvAPI_Unnamed_E6AAED18` V1 buffer size in bytes.
pub const NVAPI_UNNAMED_E6AAED18_V1_SIZE: usize = 0x2348;

nvstruct! {
    /// `NvAPI_Unnamed_E6AAED18` V1 parameter struct (stamp `0x0001_2348`, 9032 B;
    /// 621.40 handler `0x1801ce7e0`).
    ///
    /// Layout confidence: the handler proves the dword version-stamp
    /// gate at `+0x00` and the total size encoded in the stamp; the
    /// remaining payload is opaque and not decoded.
    ///
    /// This is the preferred/default tier: `Default` writes stamp
    /// `0x0001_2348`.
    pub struct NVAPI_UNNAMED_E6AAED18_V1 {
        /// +0x00: version stamp; must equal the accepted stamp.
        pub version: NvVersion,
        /// Opaque payload bytes (+0x04..); layout not decoded.
        pub payload: Array<[u8; NVAPI_UNNAMED_E6AAED18_V1_SIZE - 4]>,
    }
}
nvversion! { @=NVAPI_UNNAMED_E6AAED18 NVAPI_UNNAMED_E6AAED18_V1(1) = 0x2348 }

nvapi! {
    pub type Unnamed_E6AAED18Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_E6AAED18) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_E6AAED18` (ID `0xe6aaed18`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x1801ce7e0` gates on the dword version stamp at
    /// `pParams+0x00`: accepts `0x0001_2348` (V1, `0x2348` = 9032 B).
    /// Layout confidence: header stamp/size proven; payload opaque/undecoded.
    /// `Default` writes the accepted V1 stamp `0x0001_2348`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_E6AAED18;
}

/// `NvAPI_Unnamed_E6B95925` accepted V1 stamp (version 1, size `0x18` = 24 B).
pub const NVAPI_UNNAMED_E6B95925_V1_STAMP: u32 = 0x0001_0018;
/// `NvAPI_Unnamed_E6B95925` V1 buffer size in bytes.
pub const NVAPI_UNNAMED_E6B95925_V1_SIZE: usize = 0x18;

nvstruct! {
    /// `NvAPI_Unnamed_E6B95925` V1 parameter struct (stamp `0x0001_0018`, 24 B;
    /// 621.40 handler `0x18024b6b0`).
    ///
    /// Layout confidence: header stamp/size and the listed offset
    /// constraints are proven by static handler disassembly; the
    /// remaining payload is opaque and not decoded.
    ///
    /// This is the preferred/default tier: `Default` writes stamp
    /// `0x0001_0018`.
    pub struct NVAPI_UNNAMED_E6B95925_V1 {
        /// +0x00: version stamp; must equal the accepted stamp.
        pub version: NvVersion,
        /// +0x04: handler requires `mode == 1`
        /// (`cmp dword ptr [rbx + 4], 1`; rejects otherwise).
        pub mode: u32,
        /// Opaque trailing bytes (+0x08..+0x18); not decoded.
        pub payload: Array<[u8; NVAPI_UNNAMED_E6B95925_V1_SIZE - 0x8]>,
    }
}
nvversion! { @=NVAPI_UNNAMED_E6B95925 NVAPI_UNNAMED_E6B95925_V1(1) = 0x18 }

nvapi! {
    pub type Unnamed_E6B95925Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_E6B95925) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_E6B95925` (ID `0xe6b95925`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x18024b6b0` gates on the dword version stamp at
    /// `pParams+0x00`: accepts `0x0001_0018` (V1, `0x18` = 24 B).
    /// Layout confidence: header stamp/size and listed field offsets are proven;
    /// remaining payload is opaque (see the typed structs).
    /// Extra constraint: dword at `+0x04` must be `1`.
    /// `Default` writes the accepted V1 stamp `0x0001_0018`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_E6B95925;
}

/// `NvAPI_Unnamed_E7278182` accepted V1 stamp (version 17, size `0xAF14` = 44820 B).
pub const NVAPI_UNNAMED_E7278182_V1_STAMP: u32 = 0x0011_AF14;
/// `NvAPI_Unnamed_E7278182` V1 buffer size in bytes.
pub const NVAPI_UNNAMED_E7278182_V1_SIZE: usize = 0xAF14;

nvstruct! {
    /// `NvAPI_Unnamed_E7278182` V1 parameter struct (stamp `0x0011_AF14`, 44820 B;
    /// 621.40 handler `0x180266c20`).
    ///
    /// Layout confidence: the handler proves the dword version-stamp
    /// gate at `+0x00` and the total size encoded in the stamp; the
    /// remaining payload is opaque and not decoded.
    ///
    /// This is the preferred/default tier: `Default` writes stamp
    /// `0x0011_AF14`.
    pub struct NVAPI_UNNAMED_E7278182_V1 {
        /// +0x00: version stamp; must equal the accepted stamp.
        pub version: NvVersion,
        /// Opaque payload bytes (+0x04..); layout not decoded.
        pub payload: Array<[u8; NVAPI_UNNAMED_E7278182_V1_SIZE - 4]>,
    }
}
nvversion! { @=NVAPI_UNNAMED_E7278182 NVAPI_UNNAMED_E7278182_V1(17) = 0xAF14 }

nvapi! {
    pub type Unnamed_E7278182Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_E7278182) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_E7278182` (ID `0xe7278182`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x180266c20` gates on the dword version stamp at
    /// `pParams+0x00`: accepts `0x0011_AF14` (V1, `0xAF14` = 44820 B).
    /// Layout confidence: header stamp/size proven; payload opaque/undecoded.
    /// `Default` writes the accepted V1 stamp `0x0011_AF14`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_E7278182;
}

/// `NvAPI_Unnamed_E7B693A4` accepted V1 stamp (version 1, size `0xA188` = 41352 B).
pub const NVAPI_UNNAMED_E7B693A4_V1_STAMP: u32 = 0x0001_A188;
/// `NvAPI_Unnamed_E7B693A4` V1 buffer size in bytes.
pub const NVAPI_UNNAMED_E7B693A4_V1_SIZE: usize = 0xA188;

nvstruct! {
    /// `NvAPI_Unnamed_E7B693A4` V1 parameter struct (stamp `0x0001_A188`, 41352 B;
    /// 621.40 handler `0x1803390e0`).
    ///
    /// Layout confidence: the handler proves the dword version-stamp
    /// gate at `+0x00` and the total size encoded in the stamp; the
    /// remaining payload is opaque and not decoded.
    ///
    /// This is the preferred/default tier: `Default` writes stamp
    /// `0x0001_A188`.
    pub struct NVAPI_UNNAMED_E7B693A4_V1 {
        /// +0x00: version stamp; must equal the accepted stamp.
        pub version: NvVersion,
        /// Opaque payload bytes (+0x04..); layout not decoded.
        pub payload: Array<[u8; NVAPI_UNNAMED_E7B693A4_V1_SIZE - 4]>,
    }
}
nvversion! { @=NVAPI_UNNAMED_E7B693A4 NVAPI_UNNAMED_E7B693A4_V1(1) = 0xA188 }

nvapi! {
    pub type Unnamed_E7B693A4Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_E7B693A4) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_E7B693A4` (ID `0xe7b693a4`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x1803390e0` gates on the dword version stamp at
    /// `pParams+0x00`: accepts `0x0001_A188` (V1, `0xA188` = 41352 B).
    /// Layout confidence: header stamp/size proven; payload opaque/undecoded.
    /// `Default` writes the accepted V1 stamp `0x0001_A188`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_E7B693A4;
}

/// `NvAPI_Unnamed_E7D12D55` accepted V1 stamp (version 1, size `0x37C8` = 14280 B).
pub const NVAPI_UNNAMED_E7D12D55_V1_STAMP: u32 = 0x0001_37C8;
/// `NvAPI_Unnamed_E7D12D55` V1 buffer size in bytes.
pub const NVAPI_UNNAMED_E7D12D55_V1_SIZE: usize = 0x37C8;

nvstruct! {
    /// `NvAPI_Unnamed_E7D12D55` V1 parameter struct (stamp `0x0001_37C8`, 14280 B;
    /// 621.40 handler `0x1801cfe60`).
    ///
    /// Layout confidence: the handler proves the dword version-stamp
    /// gate at `+0x00` and the total size encoded in the stamp; the
    /// remaining payload is opaque and not decoded.
    ///
    /// This is the preferred/default tier: `Default` writes stamp
    /// `0x0001_37C8`.
    pub struct NVAPI_UNNAMED_E7D12D55_V1 {
        /// +0x00: version stamp; must equal the accepted stamp.
        pub version: NvVersion,
        /// Opaque payload bytes (+0x04..); layout not decoded.
        pub payload: Array<[u8; NVAPI_UNNAMED_E7D12D55_V1_SIZE - 4]>,
    }
}
nvversion! { @=NVAPI_UNNAMED_E7D12D55 NVAPI_UNNAMED_E7D12D55_V1(1) = 0x37C8 }

nvapi! {
    pub type Unnamed_E7D12D55Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_E7D12D55) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_E7D12D55` (ID `0xe7d12d55`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x1801cfe60` gates on the dword version stamp at
    /// `pParams+0x00`: accepts `0x0001_37C8` (V1, `0x37C8` = 14280 B).
    /// Layout confidence: header stamp/size proven; payload opaque/undecoded.
    /// `Default` writes the accepted V1 stamp `0x0001_37C8`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_E7D12D55;
}

/// `NvAPI_Unnamed_EDF47247` accepted V1 stamp (version 1, size `0x14` = 20 B).
pub const NVAPI_UNNAMED_EDF47247_V1_STAMP: u32 = 0x0001_0014;
/// `NvAPI_Unnamed_EDF47247` V1 buffer size in bytes.
pub const NVAPI_UNNAMED_EDF47247_V1_SIZE: usize = 0x14;

nvstruct! {
    /// `NvAPI_Unnamed_EDF47247` V1 parameter struct (stamp `0x0001_0014`, 20 B;
    /// 621.40 handler `0x180246010`).
    ///
    /// Layout confidence: header stamp/size and the listed offset
    /// constraints are proven by static handler disassembly; the
    /// remaining payload is opaque and not decoded.
    ///
    /// This is the preferred/default tier: `Default` writes stamp
    /// `0x0001_0014`.
    pub struct NVAPI_UNNAMED_EDF47247_V1 {
        /// +0x00: version stamp; must equal the accepted stamp.
        pub version: NvVersion,
        /// +0x04: V1 handler requires `mode == 1`
        /// (`cmp dword ptr [rdi + 4], 1`).
        pub mode: u32,
        /// Opaque trailing bytes (+0x08..+0x14); not decoded.
        pub payload: Array<[u8; NVAPI_UNNAMED_EDF47247_V1_SIZE - 0x8]>,
    }
}
nvversion! { @=NVAPI_UNNAMED_EDF47247 NVAPI_UNNAMED_EDF47247_V1(1) = 0x14 }

nvapi! {
    pub type Unnamed_EDF47247Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_EDF47247) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_EDF47247` (ID `0xedf47247`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x180246010` gates on the dword version stamp at
    /// `pParams+0x00`: accepts `0x0001_0014` (V1, `0x14` = 20 B).
    /// Layout confidence: header stamp/size and listed field offsets are proven;
    /// remaining payload is opaque (see the typed structs).
    /// Extra constraint: dword at `+0x04` must be `1`.
    /// `Default` writes the accepted V1 stamp `0x0001_0014`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_EDF47247;
}

/// `NvAPI_Unnamed_EF5D7395` accepted V1 stamp (version 1, size `0x8208` = 33288 B).
pub const NVAPI_UNNAMED_EF5D7395_V1_STAMP: u32 = 0x0001_8208;
/// `NvAPI_Unnamed_EF5D7395` V1 buffer size in bytes.
pub const NVAPI_UNNAMED_EF5D7395_V1_SIZE: usize = 0x8208;

nvstruct! {
    /// `NvAPI_Unnamed_EF5D7395` V1 parameter struct (stamp `0x0001_8208`, 33288 B;
    /// 621.40 handler `0x180336bf0`).
    ///
    /// Layout confidence: the handler proves the dword version-stamp
    /// gate at `+0x00` and the total size encoded in the stamp; the
    /// remaining payload is opaque and not decoded.
    ///
    /// This is the preferred/default tier: `Default` writes stamp
    /// `0x0001_8208`.
    pub struct NVAPI_UNNAMED_EF5D7395_V1 {
        /// +0x00: version stamp; must equal the accepted stamp.
        pub version: NvVersion,
        /// Opaque payload bytes (+0x04..); layout not decoded.
        pub payload: Array<[u8; NVAPI_UNNAMED_EF5D7395_V1_SIZE - 4]>,
    }
}
nvversion! { @=NVAPI_UNNAMED_EF5D7395 NVAPI_UNNAMED_EF5D7395_V1(1) = 0x8208 }

nvapi! {
    pub type Unnamed_EF5D7395Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_EF5D7395) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_EF5D7395` (ID `0xef5d7395`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x180336bf0` gates on the dword version stamp at
    /// `pParams+0x00`: accepts `0x0001_8208` (V1, `0x8208` = 33288 B).
    /// Layout confidence: header stamp/size proven; payload opaque/undecoded.
    /// `Default` writes the accepted V1 stamp `0x0001_8208`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_EF5D7395;
}

/// `NvAPI_Unnamed_F10EC6AD` accepted V1 stamp (version 1, size `0x948C` = 38028 B).
pub const NVAPI_UNNAMED_F10EC6AD_V1_STAMP: u32 = 0x0001_948C;
/// `NvAPI_Unnamed_F10EC6AD` V1 buffer size in bytes.
pub const NVAPI_UNNAMED_F10EC6AD_V1_SIZE: usize = 0x948C;

nvstruct! {
    /// `NvAPI_Unnamed_F10EC6AD` V1 parameter struct (stamp `0x0001_948C`, 38028 B;
    /// 621.40 handler `0x18025f2b0`).
    ///
    /// Layout confidence: the handler proves the dword version-stamp
    /// gate at `+0x00` and the total size encoded in the stamp; the
    /// remaining payload is opaque and not decoded.
    ///
    /// This is the preferred/default tier: `Default` writes stamp
    /// `0x0001_948C`.
    pub struct NVAPI_UNNAMED_F10EC6AD_V1 {
        /// +0x00: version stamp; must equal the accepted stamp.
        pub version: NvVersion,
        /// Opaque payload bytes (+0x04..); layout not decoded.
        pub payload: Array<[u8; NVAPI_UNNAMED_F10EC6AD_V1_SIZE - 4]>,
    }
}
nvversion! { @=NVAPI_UNNAMED_F10EC6AD NVAPI_UNNAMED_F10EC6AD_V1(1) = 0x948C }

nvapi! {
    pub type Unnamed_F10EC6ADFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_F10EC6AD) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_F10EC6AD` (ID `0xf10ec6ad`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x18025f2b0` gates on the dword version stamp at
    /// `pParams+0x00`: accepts `0x0001_948C` (V1, `0x948C` = 38028 B).
    /// Layout confidence: header stamp/size proven; payload opaque/undecoded.
    /// `Default` writes the accepted V1 stamp `0x0001_948C`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_F10EC6AD;
}

/// `NvAPI_Unnamed_F28F1BE0` accepted V1 stamp (version 1, size `0xA188` = 41352 B).
pub const NVAPI_UNNAMED_F28F1BE0_V1_STAMP: u32 = 0x0001_A188;
/// `NvAPI_Unnamed_F28F1BE0` V1 buffer size in bytes.
pub const NVAPI_UNNAMED_F28F1BE0_V1_SIZE: usize = 0xA188;

nvstruct! {
    /// `NvAPI_Unnamed_F28F1BE0` V1 parameter struct (stamp `0x0001_A188`, 41352 B;
    /// 621.40 handler `0x18033e7f0`).
    ///
    /// Layout confidence: the handler proves the dword version-stamp
    /// gate at `+0x00` and the total size encoded in the stamp; the
    /// remaining payload is opaque and not decoded.
    ///
    /// This is the preferred/default tier: `Default` writes stamp
    /// `0x0001_A188`.
    pub struct NVAPI_UNNAMED_F28F1BE0_V1 {
        /// +0x00: version stamp; must equal the accepted stamp.
        pub version: NvVersion,
        /// Opaque payload bytes (+0x04..); layout not decoded.
        pub payload: Array<[u8; NVAPI_UNNAMED_F28F1BE0_V1_SIZE - 4]>,
    }
}
nvversion! { @=NVAPI_UNNAMED_F28F1BE0 NVAPI_UNNAMED_F28F1BE0_V1(1) = 0xA188 }

nvapi! {
    pub type Unnamed_F28F1BE0Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_F28F1BE0) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_F28F1BE0` (ID `0xf28f1be0`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x18033e7f0` gates on the dword version stamp at
    /// `pParams+0x00`: accepts `0x0001_A188` (V1, `0xA188` = 41352 B).
    /// Layout confidence: header stamp/size proven; payload opaque/undecoded.
    /// `Default` writes the accepted V1 stamp `0x0001_A188`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_F28F1BE0;
}

/// `NvAPI_Unnamed_F43D76F2` accepted V1 stamp (version 1, size `0x284` = 644 B).
pub const NVAPI_UNNAMED_F43D76F2_V1_STAMP: u32 = 0x0001_0284;
/// `NvAPI_Unnamed_F43D76F2` V1 buffer size in bytes.
pub const NVAPI_UNNAMED_F43D76F2_V1_SIZE: usize = 0x284;

nvstruct! {
    /// `NvAPI_Unnamed_F43D76F2` V1 parameter struct (stamp `0x0001_0284`, 644 B;
    /// 621.40 handler `0x18029e990`).
    ///
    /// Layout confidence: the handler proves the dword version-stamp
    /// gate at `+0x00` and the total size encoded in the stamp; the
    /// remaining payload is opaque and not decoded.
    ///
    /// This is the preferred/default tier: `Default` writes stamp
    /// `0x0001_0284`.
    pub struct NVAPI_UNNAMED_F43D76F2_V1 {
        /// +0x00: version stamp; must equal the accepted stamp.
        pub version: NvVersion,
        /// Opaque payload bytes (+0x04..); layout not decoded.
        pub payload: Array<[u8; NVAPI_UNNAMED_F43D76F2_V1_SIZE - 4]>,
    }
}
nvversion! { @=NVAPI_UNNAMED_F43D76F2 NVAPI_UNNAMED_F43D76F2_V1(1) = 0x284 }

nvapi! {
    pub type Unnamed_F43D76F2Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_F43D76F2) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_F43D76F2` (ID `0xf43d76f2`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x18029e990` gates on the dword version stamp at
    /// `pParams+0x00`: accepts `0x0001_0284` (V1, `0x284` = 644 B).
    /// Layout confidence: header stamp/size proven; payload opaque/undecoded.
    /// `Default` writes the accepted V1 stamp `0x0001_0284`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_F43D76F2;
}

/// `NvAPI_Unnamed_F5D0254F` accepted V1 stamp (version 1, size `0x198` = 408 B).
pub const NVAPI_UNNAMED_F5D0254F_V1_STAMP: u32 = 0x0001_0198;
/// `NvAPI_Unnamed_F5D0254F` V1 buffer size in bytes.
pub const NVAPI_UNNAMED_F5D0254F_V1_SIZE: usize = 0x198;
/// `NvAPI_Unnamed_F5D0254F` accepted V2 stamp (version 2, size `0xA20` = 2592 B). Preferred/default tier.
pub const NVAPI_UNNAMED_F5D0254F_V2_STAMP: u32 = 0x0002_0A20;
/// `NvAPI_Unnamed_F5D0254F` V2 buffer size in bytes.
pub const NVAPI_UNNAMED_F5D0254F_V2_SIZE: usize = 0xA20;

nvstruct! {
    /// `NvAPI_Unnamed_F5D0254F` V1 parameter struct (stamp `0x0001_0198`, 408 B;
    /// 621.40 handler `0x1801c9be0`).
    ///
    /// Layout confidence: the handler proves the dword version-stamp
    /// gate at `+0x00` and the total size encoded in the stamp; the
    /// remaining payload is opaque and not decoded.
    pub struct NVAPI_UNNAMED_F5D0254F_V1 {
        /// +0x00: version stamp; must equal the accepted stamp.
        pub version: NvVersion,
        /// Opaque payload bytes (+0x04..); layout not decoded.
        pub payload: Array<[u8; NVAPI_UNNAMED_F5D0254F_V1_SIZE - 4]>,
    }
}
nvversion! { NVAPI_UNNAMED_F5D0254F_V1(1) = 0x198 }

nvstruct! {
    /// `NvAPI_Unnamed_F5D0254F` V2 parameter struct (stamp `0x0002_0A20`, 2592 B;
    /// 621.40 handler `0x1801c9be0`).
    ///
    /// Layout confidence: header stamp/size and the listed offset
    /// constraints are proven by static handler disassembly; the
    /// remaining payload is opaque and not decoded.
    ///
    /// This is the preferred/default tier: `Default` writes stamp
    /// `0x0002_0A20`.
    pub struct NVAPI_UNNAMED_F5D0254F_V2 {
        /// +0x00: version stamp; must equal the accepted stamp.
        pub version: NvVersion,
        /// Opaque bytes (+0x04..+0x618).
        pub reserved0: Padding<[u8; 1556]>,
        /// +0x618: V2 count validated by the handler to `1..=128`
        /// (`mov eax, [r14 + 0x618]`).
        pub count: u32,
        /// Opaque trailing bytes (+0x61C..+0xA20); not decoded.
        pub payload: Array<[u8; NVAPI_UNNAMED_F5D0254F_V2_SIZE - 0x61C]>,
    }
}
nvversion! { @=NVAPI_UNNAMED_F5D0254F NVAPI_UNNAMED_F5D0254F_V2(2) = 0xA20 }

nvapi! {
    pub type Unnamed_F5D0254FFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_F5D0254F) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_F5D0254F` (ID `0xf5d0254f`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x1801c9be0` gates on the dword version stamp at
    /// `pParams+0x00`: accepts `0x0001_0198` (V1, `0x198` = 408 B) and `0x0002_0A20` (V2, `0xA20` = 2592 B).
    /// Layout confidence: header stamp/size and listed field offsets are proven;
    /// remaining payload is opaque (see the typed structs).
    /// Extra constraint: V2 (`0x20A20`) count at `+0x618` must be in `1..=128`.
    /// Use `NVAPI_UNNAMED_F5D0254F_V1` with a pointer cast for the V1 tier; `Default`
    /// writes the preferred V2 stamp `0x0002_0A20`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_F5D0254F;
}

/// `NvAPI_Unnamed_FDB5B3FA` accepted V1 stamp (version 1, size `0x9D0` = 2512 B).
pub const NVAPI_UNNAMED_FDB5B3FA_V1_STAMP: u32 = 0x0001_09D0;
/// `NvAPI_Unnamed_FDB5B3FA` V1 buffer size in bytes.
pub const NVAPI_UNNAMED_FDB5B3FA_V1_SIZE: usize = 0x9D0;

nvstruct! {
    /// `NvAPI_Unnamed_FDB5B3FA` V1 parameter struct (stamp `0x0001_09D0`, 2512 B;
    /// 621.40 handler `0x1801e5710`).
    ///
    /// Layout confidence: the handler proves the dword version-stamp
    /// gate at `+0x00` and the total size encoded in the stamp; the
    /// remaining payload is opaque and not decoded.
    ///
    /// This is the preferred/default tier: `Default` writes stamp
    /// `0x0001_09D0`.
    pub struct NVAPI_UNNAMED_FDB5B3FA_V1 {
        /// +0x00: version stamp; must equal the accepted stamp.
        pub version: NvVersion,
        /// Opaque payload bytes (+0x04..); layout not decoded.
        pub payload: Array<[u8; NVAPI_UNNAMED_FDB5B3FA_V1_SIZE - 4]>,
    }
}
nvversion! { @=NVAPI_UNNAMED_FDB5B3FA NVAPI_UNNAMED_FDB5B3FA_V1(1) = 0x9D0 }

nvapi! {
    pub type Unnamed_FDB5B3FAFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_FDB5B3FA) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_FDB5B3FA` (ID `0xfdb5b3fa`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x1801e5710` gates on the dword version stamp at
    /// `pParams+0x00`: accepts `0x0001_09D0` (V1, `0x9D0` = 2512 B).
    /// Layout confidence: header stamp/size proven; payload opaque/undecoded.
    /// `Default` writes the accepted V1 stamp `0x0001_09D0`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_FDB5B3FA;
}

/// `NvAPI_Unnamed_FDB7AA2D` accepted V1 stamp (version 1, size `0x6BA8` = 27560 B).
pub const NVAPI_UNNAMED_FDB7AA2D_V1_STAMP: u32 = 0x0001_6BA8;
/// `NvAPI_Unnamed_FDB7AA2D` V1 buffer size in bytes.
pub const NVAPI_UNNAMED_FDB7AA2D_V1_SIZE: usize = 0x6BA8;

nvstruct! {
    /// `NvAPI_Unnamed_FDB7AA2D` V1 parameter struct (stamp `0x0001_6BA8`, 27560 B;
    /// 621.40 handler `0x1802aeed0`).
    ///
    /// Layout confidence: the handler proves the dword version-stamp
    /// gate at `+0x00` and the total size encoded in the stamp; the
    /// remaining payload is opaque and not decoded.
    ///
    /// This is the preferred/default tier: `Default` writes stamp
    /// `0x0001_6BA8`.
    pub struct NVAPI_UNNAMED_FDB7AA2D_V1 {
        /// +0x00: version stamp; must equal the accepted stamp.
        pub version: NvVersion,
        /// Opaque payload bytes (+0x04..); layout not decoded.
        pub payload: Array<[u8; NVAPI_UNNAMED_FDB7AA2D_V1_SIZE - 4]>,
    }
}
nvversion! { @=NVAPI_UNNAMED_FDB7AA2D NVAPI_UNNAMED_FDB7AA2D_V1(1) = 0x6BA8 }

nvapi! {
    pub type Unnamed_FDB7AA2DFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_FDB7AA2D) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_FDB7AA2D` (ID `0xfdb7aa2d`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x1802aeed0` gates on the dword version stamp at
    /// `pParams+0x00`: accepts `0x0001_6BA8` (V1, `0x6BA8` = 27560 B).
    /// Layout confidence: header stamp/size proven; payload opaque/undecoded.
    /// `Default` writes the accepted V1 stamp `0x0001_6BA8`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_FDB7AA2D;
}

/// `NvAPI_Unnamed_FDCF2BC1` accepted V1 stamp (version 1, size `0x22B0` = 8880 B).
pub const NVAPI_UNNAMED_FDCF2BC1_V1_STAMP: u32 = 0x0001_22B0;
/// `NvAPI_Unnamed_FDCF2BC1` V1 buffer size in bytes.
pub const NVAPI_UNNAMED_FDCF2BC1_V1_SIZE: usize = 0x22B0;

nvstruct! {
    /// `NvAPI_Unnamed_FDCF2BC1` V1 parameter struct (stamp `0x0001_22B0`, 8880 B;
    /// 621.40 handler `0x18042d570`).
    ///
    /// Layout confidence: the handler proves the dword version-stamp
    /// gate at `+0x00` and the total size encoded in the stamp; the
    /// remaining payload is opaque and not decoded.
    ///
    /// This is the preferred/default tier: `Default` writes stamp
    /// `0x0001_22B0`.
    pub struct NVAPI_UNNAMED_FDCF2BC1_V1 {
        /// +0x00: version stamp; must equal the accepted stamp.
        pub version: NvVersion,
        /// Opaque payload bytes (+0x04..); layout not decoded.
        pub payload: Array<[u8; NVAPI_UNNAMED_FDCF2BC1_V1_SIZE - 4]>,
    }
}
nvversion! { @=NVAPI_UNNAMED_FDCF2BC1 NVAPI_UNNAMED_FDCF2BC1_V1(1) = 0x22B0 }

nvapi! {
    pub type Unnamed_FDCF2BC1Fn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NVAPI_UNNAMED_FDCF2BC1) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_Unnamed_FDCF2BC1` (ID `0xfdcf2bc1`; family `Unnamed`).
    ///
    /// 621.40 QI handler `0x18042d570` gates on the dword version stamp at
    /// `pParams+0x00`: accepts `0x0001_22B0` (V1, `0x22B0` = 8880 B).
    /// Layout confidence: header stamp/size proven; payload opaque/undecoded.
    /// `Default` writes the accepted V1 stamp `0x0001_22B0`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_Unnamed_FDCF2BC1;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::nvapi::StructVersion;
    use core::mem::{offset_of, size_of};

    #[test]
    fn nvapi_unnamed_796ad3e4_typed_layout() {
        assert_eq!(NVAPI_UNNAMED_796AD3E4_V1_STAMP, 0x177EC);
        assert_eq!(NVAPI_UNNAMED_796AD3E4_V1_SIZE, 0x77EC);
        assert_eq!(size_of::<NVAPI_UNNAMED_796AD3E4_V1>(), 0x77EC);
        assert_eq!(offset_of!(NVAPI_UNNAMED_796AD3E4_V1, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_796AD3E4_V1, payload), 0x4);
        assert_eq!(
            NvVersion::with_struct::<NVAPI_UNNAMED_796AD3E4_V1>(1).data,
            NVAPI_UNNAMED_796AD3E4_V1_STAMP
        );
        assert_eq!(
            <NVAPI_UNNAMED_796AD3E4_V1 as StructVersion<1>>::NVAPI_VERSION.data,
            NVAPI_UNNAMED_796AD3E4_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_796AD3E4_V1::default().version.data,
            NVAPI_UNNAMED_796AD3E4_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_796AD3E4>(), 0x77EC);
        assert_eq!(
            NVAPI_UNNAMED_796AD3E4::default().version.data,
            NVAPI_UNNAMED_796AD3E4_V1_STAMP
        );
    }

    #[test]
    fn nvapi_unnamed_799f1266_typed_layout() {
        assert_eq!(NVAPI_UNNAMED_799F1266_V1_STAMP, 0x10018);
        assert_eq!(NVAPI_UNNAMED_799F1266_V1_SIZE, 0x18);
        assert_eq!(size_of::<NVAPI_UNNAMED_799F1266_V1>(), 0x18);
        assert_eq!(offset_of!(NVAPI_UNNAMED_799F1266_V1, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_799F1266_V1, mode), 0x4);
        assert_eq!(offset_of!(NVAPI_UNNAMED_799F1266_V1, payload), 0x8);
        assert_eq!(
            NvVersion::with_struct::<NVAPI_UNNAMED_799F1266_V1>(1).data,
            NVAPI_UNNAMED_799F1266_V1_STAMP
        );
        assert_eq!(
            <NVAPI_UNNAMED_799F1266_V1 as StructVersion<1>>::NVAPI_VERSION.data,
            NVAPI_UNNAMED_799F1266_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_799F1266_V1::default().version.data,
            NVAPI_UNNAMED_799F1266_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_799F1266>(), 0x18);
        assert_eq!(
            NVAPI_UNNAMED_799F1266::default().version.data,
            NVAPI_UNNAMED_799F1266_V1_STAMP
        );
    }

    #[test]
    fn nvapi_unnamed_7d2f8a70_typed_layout() {
        assert_eq!(NVAPI_UNNAMED_7D2F8A70_V1_STAMP, 0x10014);
        assert_eq!(NVAPI_UNNAMED_7D2F8A70_V1_SIZE, 0x14);
        assert_eq!(size_of::<NVAPI_UNNAMED_7D2F8A70_V1>(), 0x14);
        assert_eq!(offset_of!(NVAPI_UNNAMED_7D2F8A70_V1, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_7D2F8A70_V1, mode), 0x4);
        assert_eq!(offset_of!(NVAPI_UNNAMED_7D2F8A70_V1, payload), 0x8);
        assert_eq!(
            NvVersion::with_struct::<NVAPI_UNNAMED_7D2F8A70_V1>(1).data,
            NVAPI_UNNAMED_7D2F8A70_V1_STAMP
        );
        assert_eq!(
            <NVAPI_UNNAMED_7D2F8A70_V1 as StructVersion<1>>::NVAPI_VERSION.data,
            NVAPI_UNNAMED_7D2F8A70_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_7D2F8A70_V1::default().version.data,
            NVAPI_UNNAMED_7D2F8A70_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_7D2F8A70>(), 0x14);
        assert_eq!(
            NVAPI_UNNAMED_7D2F8A70::default().version.data,
            NVAPI_UNNAMED_7D2F8A70_V1_STAMP
        );
    }

    #[test]
    fn nvapi_unnamed_881b0552_typed_layout() {
        assert_eq!(NVAPI_UNNAMED_881B0552_V1_STAMP, 0x50120);
        assert_eq!(NVAPI_UNNAMED_881B0552_V1_SIZE, 0x120);
        assert_eq!(size_of::<NVAPI_UNNAMED_881B0552_V1>(), 0x120);
        assert_eq!(offset_of!(NVAPI_UNNAMED_881B0552_V1, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_881B0552_V1, payload), 0x4);
        assert_eq!(
            NvVersion::with_struct::<NVAPI_UNNAMED_881B0552_V1>(5).data,
            NVAPI_UNNAMED_881B0552_V1_STAMP
        );
        assert_eq!(
            <NVAPI_UNNAMED_881B0552_V1 as StructVersion<5>>::NVAPI_VERSION.data,
            NVAPI_UNNAMED_881B0552_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_881B0552_V1::default().version.data,
            NVAPI_UNNAMED_881B0552_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_881B0552>(), 0x120);
        assert_eq!(
            NVAPI_UNNAMED_881B0552::default().version.data,
            NVAPI_UNNAMED_881B0552_V1_STAMP
        );
    }

    #[test]
    fn nvapi_unnamed_88a81174_typed_layout() {
        assert_eq!(NVAPI_UNNAMED_88A81174_V1_STAMP, 0x10014);
        assert_eq!(NVAPI_UNNAMED_88A81174_V1_SIZE, 0x14);
        assert_eq!(size_of::<NVAPI_UNNAMED_88A81174_V1>(), 0x14);
        assert_eq!(offset_of!(NVAPI_UNNAMED_88A81174_V1, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_88A81174_V1, reserved0), 0x4);
        assert_eq!(offset_of!(NVAPI_UNNAMED_88A81174_V1, must_be_zero), 0x8);
        assert_eq!(offset_of!(NVAPI_UNNAMED_88A81174_V1, payload), 0xC);
        assert_eq!(
            NvVersion::with_struct::<NVAPI_UNNAMED_88A81174_V1>(1).data,
            NVAPI_UNNAMED_88A81174_V1_STAMP
        );
        assert_eq!(
            <NVAPI_UNNAMED_88A81174_V1 as StructVersion<1>>::NVAPI_VERSION.data,
            NVAPI_UNNAMED_88A81174_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_88A81174_V1::default().version.data,
            NVAPI_UNNAMED_88A81174_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_88A81174>(), 0x14);
        assert_eq!(
            NVAPI_UNNAMED_88A81174::default().version.data,
            NVAPI_UNNAMED_88A81174_V1_STAMP
        );
    }

    #[test]
    fn nvapi_unnamed_9034c146_typed_layout() {
        assert_eq!(NVAPI_UNNAMED_9034C146_V1_STAMP, 0x102A8);
        assert_eq!(NVAPI_UNNAMED_9034C146_V1_SIZE, 0x2A8);
        assert_eq!(NVAPI_UNNAMED_9034C146_V2_STAMP, 0x207C4);
        assert_eq!(NVAPI_UNNAMED_9034C146_V2_SIZE, 0x7C4);
        assert_eq!(size_of::<NVAPI_UNNAMED_9034C146_V1>(), 0x2A8);
        assert_eq!(offset_of!(NVAPI_UNNAMED_9034C146_V1, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_9034C146_V1, payload), 0x4);
        assert_eq!(
            NvVersion::with_struct::<NVAPI_UNNAMED_9034C146_V1>(1).data,
            NVAPI_UNNAMED_9034C146_V1_STAMP
        );
        assert_eq!(
            <NVAPI_UNNAMED_9034C146_V1 as StructVersion<1>>::NVAPI_VERSION.data,
            NVAPI_UNNAMED_9034C146_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_9034C146_V2>(), 0x7C4);
        assert_eq!(offset_of!(NVAPI_UNNAMED_9034C146_V2, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_9034C146_V2, payload), 0x4);
        assert_eq!(
            NvVersion::with_struct::<NVAPI_UNNAMED_9034C146_V2>(2).data,
            NVAPI_UNNAMED_9034C146_V2_STAMP
        );
        assert_eq!(
            <NVAPI_UNNAMED_9034C146_V2 as StructVersion<2>>::NVAPI_VERSION.data,
            NVAPI_UNNAMED_9034C146_V2_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_9034C146_V2::default().version.data,
            NVAPI_UNNAMED_9034C146_V2_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_9034C146>(), 0x7C4);
        assert_eq!(
            NVAPI_UNNAMED_9034C146::default().version.data,
            NVAPI_UNNAMED_9034C146_V2_STAMP
        );
    }

    #[test]
    fn nvapi_unnamed_9268bff6_typed_layout() {
        assert_eq!(NVAPI_UNNAMED_9268BFF6_V1_STAMP, 0x2B8088);
        assert_eq!(NVAPI_UNNAMED_9268BFF6_V1_SIZE, 0x8088);
        assert_eq!(size_of::<NVAPI_UNNAMED_9268BFF6_V1>(), 0x8088);
        assert_eq!(offset_of!(NVAPI_UNNAMED_9268BFF6_V1, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_9268BFF6_V1, reserved0), 0x4);
        assert_eq!(offset_of!(NVAPI_UNNAMED_9268BFF6_V1, count), 0x10);
        assert_eq!(offset_of!(NVAPI_UNNAMED_9268BFF6_V1, payload), 0x14);
        assert_eq!(
            NvVersion::with_struct::<NVAPI_UNNAMED_9268BFF6_V1>(43).data,
            NVAPI_UNNAMED_9268BFF6_V1_STAMP
        );
        assert_eq!(
            <NVAPI_UNNAMED_9268BFF6_V1 as StructVersion<43>>::NVAPI_VERSION.data,
            NVAPI_UNNAMED_9268BFF6_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_9268BFF6_V1::default().version.data,
            NVAPI_UNNAMED_9268BFF6_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_9268BFF6>(), 0x8088);
        assert_eq!(
            NVAPI_UNNAMED_9268BFF6::default().version.data,
            NVAPI_UNNAMED_9268BFF6_V1_STAMP
        );
    }

    #[test]
    fn nvapi_unnamed_92d51034_typed_layout() {
        assert_eq!(NVAPI_UNNAMED_92D51034_V1_STAMP, 0x11190);
        assert_eq!(NVAPI_UNNAMED_92D51034_V1_SIZE, 0x1190);
        assert_eq!(NVAPI_UNNAMED_92D51034_V2_STAMP, 0x71190);
        assert_eq!(NVAPI_UNNAMED_92D51034_V2_SIZE, 0x1190);
        assert_eq!(size_of::<NVAPI_UNNAMED_92D51034_V1>(), 0x1190);
        assert_eq!(size_of::<NVAPI_UNNAMED_92D51034>(), 0x1190);
        assert_eq!(offset_of!(NVAPI_UNNAMED_92D51034_V1, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_92D51034_V1, must_be_zero), 0x4);
        assert_eq!(offset_of!(NVAPI_UNNAMED_92D51034_V1, padding0), 0x5);
        assert_eq!(offset_of!(NVAPI_UNNAMED_92D51034_V1, payload), 0x8);
        assert_eq!(
            NvVersion::with_struct::<NVAPI_UNNAMED_92D51034_V1>(1).data,
            NVAPI_UNNAMED_92D51034_V1_STAMP
        );
        assert_eq!(
            NvVersion::with_struct::<NVAPI_UNNAMED_92D51034_V1>(7).data,
            NVAPI_UNNAMED_92D51034_V2_STAMP
        );
        assert_eq!(
            <NVAPI_UNNAMED_92D51034_V1 as StructVersion<1>>::NVAPI_VERSION.data,
            NVAPI_UNNAMED_92D51034_V1_STAMP
        );
        assert_eq!(
            <NVAPI_UNNAMED_92D51034_V1 as StructVersion<7>>::NVAPI_VERSION.data,
            NVAPI_UNNAMED_92D51034_V2_STAMP
        );
        assert_eq!(
            <NVAPI_UNNAMED_92D51034_V1 as StructVersion>::NVAPI_VERSION.data,
            NVAPI_UNNAMED_92D51034_V2_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_92D51034_V1::default().version.data,
            NVAPI_UNNAMED_92D51034_V2_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_92D51034::default().version.data,
            NVAPI_UNNAMED_92D51034_V2_STAMP
        );
    }

    #[test]
    fn nvapi_unnamed_92ff0307_typed_layout() {
        assert_eq!(NVAPI_UNNAMED_92FF0307_V1_STAMP, 0x1010C);
        assert_eq!(NVAPI_UNNAMED_92FF0307_V1_SIZE, 0x10C);
        assert_eq!(size_of::<NVAPI_UNNAMED_92FF0307_V1>(), 0x10C);
        assert_eq!(offset_of!(NVAPI_UNNAMED_92FF0307_V1, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_92FF0307_V1, payload), 0x4);
        assert_eq!(
            NvVersion::with_struct::<NVAPI_UNNAMED_92FF0307_V1>(1).data,
            NVAPI_UNNAMED_92FF0307_V1_STAMP
        );
        assert_eq!(
            <NVAPI_UNNAMED_92FF0307_V1 as StructVersion<1>>::NVAPI_VERSION.data,
            NVAPI_UNNAMED_92FF0307_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_92FF0307_V1::default().version.data,
            NVAPI_UNNAMED_92FF0307_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_92FF0307>(), 0x10C);
        assert_eq!(
            NVAPI_UNNAMED_92FF0307::default().version.data,
            NVAPI_UNNAMED_92FF0307_V1_STAMP
        );
    }

    #[test]
    fn nvapi_unnamed_94281dd4_typed_layout() {
        assert_eq!(NVAPI_UNNAMED_94281DD4_V1_STAMP, 0x1004C);
        assert_eq!(NVAPI_UNNAMED_94281DD4_V1_SIZE, 0x4C);
        assert_eq!(size_of::<NVAPI_UNNAMED_94281DD4_V1>(), 0x4C);
        assert_eq!(offset_of!(NVAPI_UNNAMED_94281DD4_V1, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_94281DD4_V1, payload), 0x4);
        assert_eq!(
            NvVersion::with_struct::<NVAPI_UNNAMED_94281DD4_V1>(1).data,
            NVAPI_UNNAMED_94281DD4_V1_STAMP
        );
        assert_eq!(
            <NVAPI_UNNAMED_94281DD4_V1 as StructVersion<1>>::NVAPI_VERSION.data,
            NVAPI_UNNAMED_94281DD4_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_94281DD4_V1::default().version.data,
            NVAPI_UNNAMED_94281DD4_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_94281DD4>(), 0x4C);
        assert_eq!(
            NVAPI_UNNAMED_94281DD4::default().version.data,
            NVAPI_UNNAMED_94281DD4_V1_STAMP
        );
    }

    #[test]
    fn nvapi_unnamed_94c04d7c_typed_layout() {
        assert_eq!(NVAPI_UNNAMED_94C04D7C_V1_STAMP, 0x15C10);
        assert_eq!(NVAPI_UNNAMED_94C04D7C_V1_SIZE, 0x5C10);
        assert_eq!(size_of::<NVAPI_UNNAMED_94C04D7C_V1>(), 0x5C10);
        assert_eq!(offset_of!(NVAPI_UNNAMED_94C04D7C_V1, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_94C04D7C_V1, payload), 0x4);
        assert_eq!(
            NvVersion::with_struct::<NVAPI_UNNAMED_94C04D7C_V1>(1).data,
            NVAPI_UNNAMED_94C04D7C_V1_STAMP
        );
        assert_eq!(
            <NVAPI_UNNAMED_94C04D7C_V1 as StructVersion<1>>::NVAPI_VERSION.data,
            NVAPI_UNNAMED_94C04D7C_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_94C04D7C_V1::default().version.data,
            NVAPI_UNNAMED_94C04D7C_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_94C04D7C>(), 0x5C10);
        assert_eq!(
            NVAPI_UNNAMED_94C04D7C::default().version.data,
            NVAPI_UNNAMED_94C04D7C_V1_STAMP
        );
    }

    #[test]
    fn nvapi_unnamed_95c7f488_typed_layout() {
        assert_eq!(NVAPI_UNNAMED_95C7F488_V1_STAMP, 0x10108);
        assert_eq!(NVAPI_UNNAMED_95C7F488_V1_SIZE, 0x108);
        assert_eq!(size_of::<NVAPI_UNNAMED_95C7F488_V1>(), 0x108);
        assert_eq!(offset_of!(NVAPI_UNNAMED_95C7F488_V1, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_95C7F488_V1, payload), 0x4);
        assert_eq!(
            NvVersion::with_struct::<NVAPI_UNNAMED_95C7F488_V1>(1).data,
            NVAPI_UNNAMED_95C7F488_V1_STAMP
        );
        assert_eq!(
            <NVAPI_UNNAMED_95C7F488_V1 as StructVersion<1>>::NVAPI_VERSION.data,
            NVAPI_UNNAMED_95C7F488_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_95C7F488_V1::default().version.data,
            NVAPI_UNNAMED_95C7F488_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_95C7F488>(), 0x108);
        assert_eq!(
            NVAPI_UNNAMED_95C7F488::default().version.data,
            NVAPI_UNNAMED_95C7F488_V1_STAMP
        );
    }

    #[test]
    fn nvapi_unnamed_991e343d_typed_layout() {
        assert_eq!(NVAPI_UNNAMED_991E343D_V1_STAMP, 0x144CC);
        assert_eq!(NVAPI_UNNAMED_991E343D_V1_SIZE, 0x44CC);
        assert_eq!(NVAPI_UNNAMED_991E343D_V2_STAMP, 0x24510);
        assert_eq!(NVAPI_UNNAMED_991E343D_V2_SIZE, 0x4510);
        assert_eq!(size_of::<NVAPI_UNNAMED_991E343D_V1>(), 0x44CC);
        assert_eq!(offset_of!(NVAPI_UNNAMED_991E343D_V1, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_991E343D_V1, payload), 0x4);
        assert_eq!(
            NvVersion::with_struct::<NVAPI_UNNAMED_991E343D_V1>(1).data,
            NVAPI_UNNAMED_991E343D_V1_STAMP
        );
        assert_eq!(
            <NVAPI_UNNAMED_991E343D_V1 as StructVersion<1>>::NVAPI_VERSION.data,
            NVAPI_UNNAMED_991E343D_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_991E343D_V2>(), 0x4510);
        assert_eq!(offset_of!(NVAPI_UNNAMED_991E343D_V2, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_991E343D_V2, field_0x04), 0x4);
        assert_eq!(offset_of!(NVAPI_UNNAMED_991E343D_V2, payload), 0x8);
        assert_eq!(
            NvVersion::with_struct::<NVAPI_UNNAMED_991E343D_V2>(2).data,
            NVAPI_UNNAMED_991E343D_V2_STAMP
        );
        assert_eq!(
            <NVAPI_UNNAMED_991E343D_V2 as StructVersion<2>>::NVAPI_VERSION.data,
            NVAPI_UNNAMED_991E343D_V2_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_991E343D_V2::default().version.data,
            NVAPI_UNNAMED_991E343D_V2_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_991E343D>(), 0x4510);
        assert_eq!(
            NVAPI_UNNAMED_991E343D::default().version.data,
            NVAPI_UNNAMED_991E343D_V2_STAMP
        );
    }

    #[test]
    fn nvapi_unnamed_9c3f0cac_typed_layout() {
        assert_eq!(NVAPI_UNNAMED_9C3F0CAC_V1_STAMP, 0x1A18C);
        assert_eq!(NVAPI_UNNAMED_9C3F0CAC_V1_SIZE, 0xA18C);
        assert_eq!(size_of::<NVAPI_UNNAMED_9C3F0CAC_V1>(), 0xA18C);
        assert_eq!(offset_of!(NVAPI_UNNAMED_9C3F0CAC_V1, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_9C3F0CAC_V1, payload), 0x4);
        assert_eq!(
            NvVersion::with_struct::<NVAPI_UNNAMED_9C3F0CAC_V1>(1).data,
            NVAPI_UNNAMED_9C3F0CAC_V1_STAMP
        );
        assert_eq!(
            <NVAPI_UNNAMED_9C3F0CAC_V1 as StructVersion<1>>::NVAPI_VERSION.data,
            NVAPI_UNNAMED_9C3F0CAC_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_9C3F0CAC_V1::default().version.data,
            NVAPI_UNNAMED_9C3F0CAC_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_9C3F0CAC>(), 0xA18C);
        assert_eq!(
            NVAPI_UNNAMED_9C3F0CAC::default().version.data,
            NVAPI_UNNAMED_9C3F0CAC_V1_STAMP
        );
    }

    #[test]
    fn nvapi_unnamed_a241f6ff_typed_layout() {
        assert_eq!(NVAPI_UNNAMED_A241F6FF_V1_STAMP, 0x10020);
        assert_eq!(NVAPI_UNNAMED_A241F6FF_V1_SIZE, 0x20);
        assert_eq!(NVAPI_UNNAMED_A241F6FF_V2_STAMP, 0x20428);
        assert_eq!(NVAPI_UNNAMED_A241F6FF_V2_SIZE, 0x428);
        assert_eq!(size_of::<NVAPI_UNNAMED_A241F6FF_V1>(), 0x20);
        assert_eq!(offset_of!(NVAPI_UNNAMED_A241F6FF_V1, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_A241F6FF_V1, payload), 0x4);
        assert_eq!(
            NvVersion::with_struct::<NVAPI_UNNAMED_A241F6FF_V1>(1).data,
            NVAPI_UNNAMED_A241F6FF_V1_STAMP
        );
        assert_eq!(
            <NVAPI_UNNAMED_A241F6FF_V1 as StructVersion<1>>::NVAPI_VERSION.data,
            NVAPI_UNNAMED_A241F6FF_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_A241F6FF_V2>(), 0x428);
        assert_eq!(offset_of!(NVAPI_UNNAMED_A241F6FF_V2, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_A241F6FF_V2, reserved0), 0x4);
        assert_eq!(offset_of!(NVAPI_UNNAMED_A241F6FF_V2, count), 0x20);
        assert_eq!(offset_of!(NVAPI_UNNAMED_A241F6FF_V2, payload), 0x24);
        assert_eq!(
            NvVersion::with_struct::<NVAPI_UNNAMED_A241F6FF_V2>(2).data,
            NVAPI_UNNAMED_A241F6FF_V2_STAMP
        );
        assert_eq!(
            <NVAPI_UNNAMED_A241F6FF_V2 as StructVersion<2>>::NVAPI_VERSION.data,
            NVAPI_UNNAMED_A241F6FF_V2_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_A241F6FF_V2::default().version.data,
            NVAPI_UNNAMED_A241F6FF_V2_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_A241F6FF>(), 0x428);
        assert_eq!(
            NVAPI_UNNAMED_A241F6FF::default().version.data,
            NVAPI_UNNAMED_A241F6FF_V2_STAMP
        );
    }

    #[test]
    fn nvapi_unnamed_a24985c3_typed_layout() {
        assert_eq!(NVAPI_UNNAMED_A24985C3_V1_STAMP, 0x10028);
        assert_eq!(NVAPI_UNNAMED_A24985C3_V1_SIZE, 0x28);
        assert_eq!(size_of::<NVAPI_UNNAMED_A24985C3_V1>(), 0x28);
        assert_eq!(offset_of!(NVAPI_UNNAMED_A24985C3_V1, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_A24985C3_V1, payload), 0x4);
        assert_eq!(
            NvVersion::with_struct::<NVAPI_UNNAMED_A24985C3_V1>(1).data,
            NVAPI_UNNAMED_A24985C3_V1_STAMP
        );
        assert_eq!(
            <NVAPI_UNNAMED_A24985C3_V1 as StructVersion<1>>::NVAPI_VERSION.data,
            NVAPI_UNNAMED_A24985C3_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_A24985C3_V1::default().version.data,
            NVAPI_UNNAMED_A24985C3_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_A24985C3>(), 0x28);
        assert_eq!(
            NVAPI_UNNAMED_A24985C3::default().version.data,
            NVAPI_UNNAMED_A24985C3_V1_STAMP
        );
    }

    #[test]
    fn nvapi_unnamed_aaab7a56_typed_layout() {
        assert_eq!(NVAPI_UNNAMED_AAAB7A56_V1_STAMP, 0x10020);
        assert_eq!(NVAPI_UNNAMED_AAAB7A56_V1_SIZE, 0x20);
        assert_eq!(size_of::<NVAPI_UNNAMED_AAAB7A56_V1>(), 0x20);
        assert_eq!(offset_of!(NVAPI_UNNAMED_AAAB7A56_V1, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_AAAB7A56_V1, mode), 0x4);
        assert_eq!(offset_of!(NVAPI_UNNAMED_AAAB7A56_V1, payload), 0x8);
        assert_eq!(
            NvVersion::with_struct::<NVAPI_UNNAMED_AAAB7A56_V1>(1).data,
            NVAPI_UNNAMED_AAAB7A56_V1_STAMP
        );
        assert_eq!(
            <NVAPI_UNNAMED_AAAB7A56_V1 as StructVersion<1>>::NVAPI_VERSION.data,
            NVAPI_UNNAMED_AAAB7A56_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_AAAB7A56_V1::default().version.data,
            NVAPI_UNNAMED_AAAB7A56_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_AAAB7A56>(), 0x20);
        assert_eq!(
            NVAPI_UNNAMED_AAAB7A56::default().version.data,
            NVAPI_UNNAMED_AAAB7A56_V1_STAMP
        );
    }

    #[test]
    fn nvapi_unnamed_acd95468_typed_layout() {
        assert_eq!(NVAPI_UNNAMED_ACD95468_V1_STAMP, 0x50120);
        assert_eq!(NVAPI_UNNAMED_ACD95468_V1_SIZE, 0x120);
        assert_eq!(size_of::<NVAPI_UNNAMED_ACD95468_V1>(), 0x120);
        assert_eq!(offset_of!(NVAPI_UNNAMED_ACD95468_V1, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_ACD95468_V1, payload), 0x4);
        assert_eq!(
            NvVersion::with_struct::<NVAPI_UNNAMED_ACD95468_V1>(5).data,
            NVAPI_UNNAMED_ACD95468_V1_STAMP
        );
        assert_eq!(
            <NVAPI_UNNAMED_ACD95468_V1 as StructVersion<5>>::NVAPI_VERSION.data,
            NVAPI_UNNAMED_ACD95468_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_ACD95468_V1::default().version.data,
            NVAPI_UNNAMED_ACD95468_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_ACD95468>(), 0x120);
        assert_eq!(
            NVAPI_UNNAMED_ACD95468::default().version.data,
            NVAPI_UNNAMED_ACD95468_V1_STAMP
        );
    }

    #[test]
    fn nvapi_unnamed_ae8b8e03_typed_layout() {
        assert_eq!(NVAPI_UNNAMED_AE8B8E03_V1_STAMP, 0x10010);
        assert_eq!(NVAPI_UNNAMED_AE8B8E03_V1_SIZE, 0x10);
        assert_eq!(NVAPI_UNNAMED_AE8B8E03_V2_STAMP, 0x10420);
        assert_eq!(NVAPI_UNNAMED_AE8B8E03_V2_SIZE, 0x420);
        assert_eq!(size_of::<NVAPI_UNNAMED_AE8B8E03_V1>(), 0x10);
        assert_eq!(offset_of!(NVAPI_UNNAMED_AE8B8E03_V1, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_AE8B8E03_V1, payload), 0x4);
        assert_eq!(
            NvVersion::with_struct::<NVAPI_UNNAMED_AE8B8E03_V1>(1).data,
            NVAPI_UNNAMED_AE8B8E03_V1_STAMP
        );
        assert_eq!(
            <NVAPI_UNNAMED_AE8B8E03_V1 as StructVersion<1>>::NVAPI_VERSION.data,
            NVAPI_UNNAMED_AE8B8E03_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_AE8B8E03_V2>(), 0x420);
        assert_eq!(offset_of!(NVAPI_UNNAMED_AE8B8E03_V2, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_AE8B8E03_V2, payload), 0x4);
        assert_eq!(
            NvVersion::with_struct::<NVAPI_UNNAMED_AE8B8E03_V2>(1).data,
            NVAPI_UNNAMED_AE8B8E03_V2_STAMP
        );
        assert_eq!(
            <NVAPI_UNNAMED_AE8B8E03_V2 as StructVersion<1>>::NVAPI_VERSION.data,
            NVAPI_UNNAMED_AE8B8E03_V2_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_AE8B8E03_V2::default().version.data,
            NVAPI_UNNAMED_AE8B8E03_V2_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_AE8B8E03>(), 0x420);
        assert_eq!(
            NVAPI_UNNAMED_AE8B8E03::default().version.data,
            NVAPI_UNNAMED_AE8B8E03_V2_STAMP
        );
    }

    #[test]
    fn nvapi_unnamed_b98c28bc_typed_layout() {
        assert_eq!(NVAPI_UNNAMED_B98C28BC_V1_STAMP, 0x13008);
        assert_eq!(NVAPI_UNNAMED_B98C28BC_V1_SIZE, 0x3008);
        assert_eq!(size_of::<NVAPI_UNNAMED_B98C28BC_V1>(), 0x3008);
        assert_eq!(offset_of!(NVAPI_UNNAMED_B98C28BC_V1, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_B98C28BC_V1, payload), 0x4);
        assert_eq!(
            NvVersion::with_struct::<NVAPI_UNNAMED_B98C28BC_V1>(1).data,
            NVAPI_UNNAMED_B98C28BC_V1_STAMP
        );
        assert_eq!(
            <NVAPI_UNNAMED_B98C28BC_V1 as StructVersion<1>>::NVAPI_VERSION.data,
            NVAPI_UNNAMED_B98C28BC_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_B98C28BC_V1::default().version.data,
            NVAPI_UNNAMED_B98C28BC_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_B98C28BC>(), 0x3008);
        assert_eq!(
            NVAPI_UNNAMED_B98C28BC::default().version.data,
            NVAPI_UNNAMED_B98C28BC_V1_STAMP
        );
    }

    #[test]
    fn nvapi_unnamed_bd7dc1fb_typed_layout() {
        assert_eq!(NVAPI_UNNAMED_BD7DC1FB_V1_STAMP, 0x10020);
        assert_eq!(NVAPI_UNNAMED_BD7DC1FB_V1_SIZE, 0x20);
        assert_eq!(size_of::<NVAPI_UNNAMED_BD7DC1FB_V1>(), 0x20);
        assert_eq!(offset_of!(NVAPI_UNNAMED_BD7DC1FB_V1, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_BD7DC1FB_V1, payload), 0x4);
        assert_eq!(
            NvVersion::with_struct::<NVAPI_UNNAMED_BD7DC1FB_V1>(1).data,
            NVAPI_UNNAMED_BD7DC1FB_V1_STAMP
        );
        assert_eq!(
            <NVAPI_UNNAMED_BD7DC1FB_V1 as StructVersion<1>>::NVAPI_VERSION.data,
            NVAPI_UNNAMED_BD7DC1FB_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_BD7DC1FB_V1::default().version.data,
            NVAPI_UNNAMED_BD7DC1FB_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_BD7DC1FB>(), 0x20);
        assert_eq!(
            NVAPI_UNNAMED_BD7DC1FB::default().version.data,
            NVAPI_UNNAMED_BD7DC1FB_V1_STAMP
        );
    }

    #[test]
    fn nvapi_unnamed_be48bdab_typed_layout() {
        assert_eq!(NVAPI_UNNAMED_BE48BDAB_V1_STAMP, 0x10118);
        assert_eq!(NVAPI_UNNAMED_BE48BDAB_V1_SIZE, 0x118);
        assert_eq!(NVAPI_UNNAMED_BE48BDAB_V2_STAMP, 0x20120);
        assert_eq!(NVAPI_UNNAMED_BE48BDAB_V2_SIZE, 0x120);
        assert_eq!(size_of::<NVAPI_UNNAMED_BE48BDAB_V1>(), 0x118);
        assert_eq!(offset_of!(NVAPI_UNNAMED_BE48BDAB_V1, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_BE48BDAB_V1, payload), 0x4);
        assert_eq!(
            NvVersion::with_struct::<NVAPI_UNNAMED_BE48BDAB_V1>(1).data,
            NVAPI_UNNAMED_BE48BDAB_V1_STAMP
        );
        assert_eq!(
            <NVAPI_UNNAMED_BE48BDAB_V1 as StructVersion<1>>::NVAPI_VERSION.data,
            NVAPI_UNNAMED_BE48BDAB_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_BE48BDAB_V2>(), 0x120);
        assert_eq!(offset_of!(NVAPI_UNNAMED_BE48BDAB_V2, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_BE48BDAB_V2, reserved0), 0x4);
        assert_eq!(offset_of!(NVAPI_UNNAMED_BE48BDAB_V2, field_0xd4), 0xD4);
        assert_eq!(offset_of!(NVAPI_UNNAMED_BE48BDAB_V2, reserved1), 0xD8);
        assert_eq!(offset_of!(NVAPI_UNNAMED_BE48BDAB_V2, field_0xf0), 0xF0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_BE48BDAB_V2, payload), 0xF4);
        assert_eq!(
            NvVersion::with_struct::<NVAPI_UNNAMED_BE48BDAB_V2>(2).data,
            NVAPI_UNNAMED_BE48BDAB_V2_STAMP
        );
        assert_eq!(
            <NVAPI_UNNAMED_BE48BDAB_V2 as StructVersion<2>>::NVAPI_VERSION.data,
            NVAPI_UNNAMED_BE48BDAB_V2_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_BE48BDAB_V2::default().version.data,
            NVAPI_UNNAMED_BE48BDAB_V2_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_BE48BDAB>(), 0x120);
        assert_eq!(
            NVAPI_UNNAMED_BE48BDAB::default().version.data,
            NVAPI_UNNAMED_BE48BDAB_V2_STAMP
        );
    }

    #[test]
    fn nvapi_unnamed_be94281e_typed_layout() {
        assert_eq!(NVAPI_UNNAMED_BE94281E_V1_STAMP, 0x1C0C8);
        assert_eq!(NVAPI_UNNAMED_BE94281E_V1_SIZE, 0xC0C8);
        assert_eq!(size_of::<NVAPI_UNNAMED_BE94281E_V1>(), 0xC0C8);
        assert_eq!(offset_of!(NVAPI_UNNAMED_BE94281E_V1, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_BE94281E_V1, payload), 0x4);
        assert_eq!(
            NvVersion::with_struct::<NVAPI_UNNAMED_BE94281E_V1>(1).data,
            NVAPI_UNNAMED_BE94281E_V1_STAMP
        );
        assert_eq!(
            <NVAPI_UNNAMED_BE94281E_V1 as StructVersion<1>>::NVAPI_VERSION.data,
            NVAPI_UNNAMED_BE94281E_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_BE94281E_V1::default().version.data,
            NVAPI_UNNAMED_BE94281E_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_BE94281E>(), 0xC0C8);
        assert_eq!(
            NVAPI_UNNAMED_BE94281E::default().version.data,
            NVAPI_UNNAMED_BE94281E_V1_STAMP
        );
    }

    #[test]
    fn nvapi_unnamed_bede983e_typed_layout() {
        assert_eq!(NVAPI_UNNAMED_BEDE983E_V1_STAMP, 0x1001C);
        assert_eq!(NVAPI_UNNAMED_BEDE983E_V1_SIZE, 0x1C);
        assert_eq!(size_of::<NVAPI_UNNAMED_BEDE983E_V1>(), 0x1C);
        assert_eq!(offset_of!(NVAPI_UNNAMED_BEDE983E_V1, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_BEDE983E_V1, payload), 0x4);
        assert_eq!(
            NvVersion::with_struct::<NVAPI_UNNAMED_BEDE983E_V1>(1).data,
            NVAPI_UNNAMED_BEDE983E_V1_STAMP
        );
        assert_eq!(
            <NVAPI_UNNAMED_BEDE983E_V1 as StructVersion<1>>::NVAPI_VERSION.data,
            NVAPI_UNNAMED_BEDE983E_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_BEDE983E_V1::default().version.data,
            NVAPI_UNNAMED_BEDE983E_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_BEDE983E>(), 0x1C);
        assert_eq!(
            NVAPI_UNNAMED_BEDE983E::default().version.data,
            NVAPI_UNNAMED_BEDE983E_V1_STAMP
        );
    }

    #[test]
    fn nvapi_unnamed_c268bc22_typed_layout() {
        assert_eq!(NVAPI_UNNAMED_C268BC22_V1_STAMP, 0x12348);
        assert_eq!(NVAPI_UNNAMED_C268BC22_V1_SIZE, 0x2348);
        assert_eq!(size_of::<NVAPI_UNNAMED_C268BC22_V1>(), 0x2348);
        assert_eq!(offset_of!(NVAPI_UNNAMED_C268BC22_V1, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_C268BC22_V1, payload), 0x4);
        assert_eq!(
            NvVersion::with_struct::<NVAPI_UNNAMED_C268BC22_V1>(1).data,
            NVAPI_UNNAMED_C268BC22_V1_STAMP
        );
        assert_eq!(
            <NVAPI_UNNAMED_C268BC22_V1 as StructVersion<1>>::NVAPI_VERSION.data,
            NVAPI_UNNAMED_C268BC22_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_C268BC22_V1::default().version.data,
            NVAPI_UNNAMED_C268BC22_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_C268BC22>(), 0x2348);
        assert_eq!(
            NVAPI_UNNAMED_C268BC22::default().version.data,
            NVAPI_UNNAMED_C268BC22_V1_STAMP
        );
    }

    #[test]
    fn nvapi_unnamed_c3282b80_typed_layout() {
        assert_eq!(NVAPI_UNNAMED_C3282B80_V1_STAMP, 0xD2810);
        assert_eq!(NVAPI_UNNAMED_C3282B80_V1_SIZE, 0x2810);
        assert_eq!(size_of::<NVAPI_UNNAMED_C3282B80_V1>(), 0x2810);
        assert_eq!(offset_of!(NVAPI_UNNAMED_C3282B80_V1, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_C3282B80_V1, payload), 0x4);
        assert_eq!(
            NvVersion::with_struct::<NVAPI_UNNAMED_C3282B80_V1>(13).data,
            NVAPI_UNNAMED_C3282B80_V1_STAMP
        );
        assert_eq!(
            <NVAPI_UNNAMED_C3282B80_V1 as StructVersion<13>>::NVAPI_VERSION.data,
            NVAPI_UNNAMED_C3282B80_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_C3282B80_V1::default().version.data,
            NVAPI_UNNAMED_C3282B80_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_C3282B80>(), 0x2810);
        assert_eq!(
            NVAPI_UNNAMED_C3282B80::default().version.data,
            NVAPI_UNNAMED_C3282B80_V1_STAMP
        );
    }

    #[test]
    fn nvapi_unnamed_c374c29e_typed_layout() {
        assert_eq!(NVAPI_UNNAMED_C374C29E_V1_STAMP, 0x1A188);
        assert_eq!(NVAPI_UNNAMED_C374C29E_V1_SIZE, 0xA188);
        assert_eq!(size_of::<NVAPI_UNNAMED_C374C29E_V1>(), 0xA188);
        assert_eq!(offset_of!(NVAPI_UNNAMED_C374C29E_V1, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_C374C29E_V1, payload), 0x4);
        assert_eq!(
            NvVersion::with_struct::<NVAPI_UNNAMED_C374C29E_V1>(1).data,
            NVAPI_UNNAMED_C374C29E_V1_STAMP
        );
        assert_eq!(
            <NVAPI_UNNAMED_C374C29E_V1 as StructVersion<1>>::NVAPI_VERSION.data,
            NVAPI_UNNAMED_C374C29E_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_C374C29E_V1::default().version.data,
            NVAPI_UNNAMED_C374C29E_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_C374C29E>(), 0xA188);
        assert_eq!(
            NVAPI_UNNAMED_C374C29E::default().version.data,
            NVAPI_UNNAMED_C374C29E_V1_STAMP
        );
    }

    #[test]
    fn nvapi_unnamed_c570ae07_typed_layout() {
        assert_eq!(NVAPI_UNNAMED_C570AE07_V1_STAMP, 0x10020);
        assert_eq!(NVAPI_UNNAMED_C570AE07_V1_SIZE, 0x20);
        assert_eq!(size_of::<NVAPI_UNNAMED_C570AE07_V1>(), 0x20);
        assert_eq!(offset_of!(NVAPI_UNNAMED_C570AE07_V1, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_C570AE07_V1, payload), 0x4);
        assert_eq!(
            NvVersion::with_struct::<NVAPI_UNNAMED_C570AE07_V1>(1).data,
            NVAPI_UNNAMED_C570AE07_V1_STAMP
        );
        assert_eq!(
            <NVAPI_UNNAMED_C570AE07_V1 as StructVersion<1>>::NVAPI_VERSION.data,
            NVAPI_UNNAMED_C570AE07_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_C570AE07_V1::default().version.data,
            NVAPI_UNNAMED_C570AE07_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_C570AE07>(), 0x20);
        assert_eq!(
            NVAPI_UNNAMED_C570AE07::default().version.data,
            NVAPI_UNNAMED_C570AE07_V1_STAMP
        );
    }

    #[test]
    fn nvapi_unnamed_c78ab939_typed_layout() {
        assert_eq!(NVAPI_UNNAMED_C78AB939_V1_STAMP, 0x1A188);
        assert_eq!(NVAPI_UNNAMED_C78AB939_V1_SIZE, 0xA188);
        assert_eq!(size_of::<NVAPI_UNNAMED_C78AB939_V1>(), 0xA188);
        assert_eq!(offset_of!(NVAPI_UNNAMED_C78AB939_V1, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_C78AB939_V1, payload), 0x4);
        assert_eq!(
            NvVersion::with_struct::<NVAPI_UNNAMED_C78AB939_V1>(1).data,
            NVAPI_UNNAMED_C78AB939_V1_STAMP
        );
        assert_eq!(
            <NVAPI_UNNAMED_C78AB939_V1 as StructVersion<1>>::NVAPI_VERSION.data,
            NVAPI_UNNAMED_C78AB939_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_C78AB939_V1::default().version.data,
            NVAPI_UNNAMED_C78AB939_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_C78AB939>(), 0xA188);
        assert_eq!(
            NVAPI_UNNAMED_C78AB939::default().version.data,
            NVAPI_UNNAMED_C78AB939_V1_STAMP
        );
    }

    #[test]
    fn nvapi_unnamed_cc16585c_typed_layout() {
        assert_eq!(NVAPI_UNNAMED_CC16585C_V1_STAMP, 0x1A308);
        assert_eq!(NVAPI_UNNAMED_CC16585C_V1_SIZE, 0xA308);
        assert_eq!(size_of::<NVAPI_UNNAMED_CC16585C_V1>(), 0xA308);
        assert_eq!(offset_of!(NVAPI_UNNAMED_CC16585C_V1, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_CC16585C_V1, payload), 0x4);
        assert_eq!(
            NvVersion::with_struct::<NVAPI_UNNAMED_CC16585C_V1>(1).data,
            NVAPI_UNNAMED_CC16585C_V1_STAMP
        );
        assert_eq!(
            <NVAPI_UNNAMED_CC16585C_V1 as StructVersion<1>>::NVAPI_VERSION.data,
            NVAPI_UNNAMED_CC16585C_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_CC16585C_V1::default().version.data,
            NVAPI_UNNAMED_CC16585C_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_CC16585C>(), 0xA308);
        assert_eq!(
            NVAPI_UNNAMED_CC16585C::default().version.data,
            NVAPI_UNNAMED_CC16585C_V1_STAMP
        );
    }

    #[test]
    fn nvapi_unnamed_d0823634_typed_layout() {
        assert_eq!(NVAPI_UNNAMED_D0823634_V1_STAMP, 0x1000C);
        assert_eq!(NVAPI_UNNAMED_D0823634_V1_SIZE, 0xC);
        assert_eq!(NVAPI_UNNAMED_D0823634_V2_STAMP, 0x20028);
        assert_eq!(NVAPI_UNNAMED_D0823634_V2_SIZE, 0x28);
        assert_eq!(size_of::<NVAPI_UNNAMED_D0823634_V1>(), 0xC);
        assert_eq!(offset_of!(NVAPI_UNNAMED_D0823634_V1, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_D0823634_V1, reserved0), 0x4);
        assert_eq!(offset_of!(NVAPI_UNNAMED_D0823634_V1, field_0x08), 0x8);
        assert_eq!(
            NvVersion::with_struct::<NVAPI_UNNAMED_D0823634_V1>(1).data,
            NVAPI_UNNAMED_D0823634_V1_STAMP
        );
        assert_eq!(
            <NVAPI_UNNAMED_D0823634_V1 as StructVersion<1>>::NVAPI_VERSION.data,
            NVAPI_UNNAMED_D0823634_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_D0823634_V2>(), 0x28);
        assert_eq!(offset_of!(NVAPI_UNNAMED_D0823634_V2, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_D0823634_V2, payload), 0x4);
        assert_eq!(
            NvVersion::with_struct::<NVAPI_UNNAMED_D0823634_V2>(2).data,
            NVAPI_UNNAMED_D0823634_V2_STAMP
        );
        assert_eq!(
            <NVAPI_UNNAMED_D0823634_V2 as StructVersion<2>>::NVAPI_VERSION.data,
            NVAPI_UNNAMED_D0823634_V2_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_D0823634_V2::default().version.data,
            NVAPI_UNNAMED_D0823634_V2_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_D0823634>(), 0x28);
        assert_eq!(
            NVAPI_UNNAMED_D0823634::default().version.data,
            NVAPI_UNNAMED_D0823634_V2_STAMP
        );
    }

    #[test]
    fn nvapi_unnamed_d36ee85c_typed_layout() {
        assert_eq!(NVAPI_UNNAMED_D36EE85C_V1_STAMP, 0x10198);
        assert_eq!(NVAPI_UNNAMED_D36EE85C_V1_SIZE, 0x198);
        assert_eq!(NVAPI_UNNAMED_D36EE85C_V2_STAMP, 0x20A20);
        assert_eq!(NVAPI_UNNAMED_D36EE85C_V2_SIZE, 0xA20);
        assert_eq!(size_of::<NVAPI_UNNAMED_D36EE85C_V1>(), 0x198);
        assert_eq!(offset_of!(NVAPI_UNNAMED_D36EE85C_V1, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_D36EE85C_V1, payload), 0x4);
        assert_eq!(
            NvVersion::with_struct::<NVAPI_UNNAMED_D36EE85C_V1>(1).data,
            NVAPI_UNNAMED_D36EE85C_V1_STAMP
        );
        assert_eq!(
            <NVAPI_UNNAMED_D36EE85C_V1 as StructVersion<1>>::NVAPI_VERSION.data,
            NVAPI_UNNAMED_D36EE85C_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_D36EE85C_V2>(), 0xA20);
        assert_eq!(offset_of!(NVAPI_UNNAMED_D36EE85C_V2, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_D36EE85C_V2, reserved0), 0x4);
        assert_eq!(offset_of!(NVAPI_UNNAMED_D36EE85C_V2, count), 0x618);
        assert_eq!(offset_of!(NVAPI_UNNAMED_D36EE85C_V2, payload), 0x61C);
        assert_eq!(
            NvVersion::with_struct::<NVAPI_UNNAMED_D36EE85C_V2>(2).data,
            NVAPI_UNNAMED_D36EE85C_V2_STAMP
        );
        assert_eq!(
            <NVAPI_UNNAMED_D36EE85C_V2 as StructVersion<2>>::NVAPI_VERSION.data,
            NVAPI_UNNAMED_D36EE85C_V2_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_D36EE85C_V2::default().version.data,
            NVAPI_UNNAMED_D36EE85C_V2_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_D36EE85C>(), 0xA20);
        assert_eq!(
            NVAPI_UNNAMED_D36EE85C::default().version.data,
            NVAPI_UNNAMED_D36EE85C_V2_STAMP
        );
    }

    #[test]
    fn nvapi_unnamed_d5cc9797_typed_layout() {
        assert_eq!(NVAPI_UNNAMED_D5CC9797_V1_STAMP, 0x1948C);
        assert_eq!(NVAPI_UNNAMED_D5CC9797_V1_SIZE, 0x948C);
        assert_eq!(size_of::<NVAPI_UNNAMED_D5CC9797_V1>(), 0x948C);
        assert_eq!(offset_of!(NVAPI_UNNAMED_D5CC9797_V1, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_D5CC9797_V1, payload), 0x4);
        assert_eq!(
            NvVersion::with_struct::<NVAPI_UNNAMED_D5CC9797_V1>(1).data,
            NVAPI_UNNAMED_D5CC9797_V1_STAMP
        );
        assert_eq!(
            <NVAPI_UNNAMED_D5CC9797_V1 as StructVersion<1>>::NVAPI_VERSION.data,
            NVAPI_UNNAMED_D5CC9797_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_D5CC9797_V1::default().version.data,
            NVAPI_UNNAMED_D5CC9797_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_D5CC9797>(), 0x948C);
        assert_eq!(
            NVAPI_UNNAMED_D5CC9797::default().version.data,
            NVAPI_UNNAMED_D5CC9797_V1_STAMP
        );
    }

    #[test]
    fn nvapi_unnamed_d663dffb_typed_layout() {
        assert_eq!(NVAPI_UNNAMED_D663DFFB_V1_STAMP, 0x1000C);
        assert_eq!(NVAPI_UNNAMED_D663DFFB_V1_SIZE, 0xC);
        assert_eq!(size_of::<NVAPI_UNNAMED_D663DFFB_V1>(), 0xC);
        assert_eq!(offset_of!(NVAPI_UNNAMED_D663DFFB_V1, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_D663DFFB_V1, payload), 0x4);
        assert_eq!(
            NvVersion::with_struct::<NVAPI_UNNAMED_D663DFFB_V1>(1).data,
            NVAPI_UNNAMED_D663DFFB_V1_STAMP
        );
        assert_eq!(
            <NVAPI_UNNAMED_D663DFFB_V1 as StructVersion<1>>::NVAPI_VERSION.data,
            NVAPI_UNNAMED_D663DFFB_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_D663DFFB_V1::default().version.data,
            NVAPI_UNNAMED_D663DFFB_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_D663DFFB>(), 0xC);
        assert_eq!(
            NVAPI_UNNAMED_D663DFFB::default().version.data,
            NVAPI_UNNAMED_D663DFFB_V1_STAMP
        );
    }

    #[test]
    fn nvapi_unnamed_d974e707_typed_layout() {
        assert_eq!(NVAPI_UNNAMED_D974E707_V1_STAMP, 0x1A900);
        assert_eq!(NVAPI_UNNAMED_D974E707_V1_SIZE, 0xA900);
        assert_eq!(size_of::<NVAPI_UNNAMED_D974E707_V1>(), 0xA900);
        assert_eq!(offset_of!(NVAPI_UNNAMED_D974E707_V1, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_D974E707_V1, payload), 0x4);
        assert_eq!(
            NvVersion::with_struct::<NVAPI_UNNAMED_D974E707_V1>(1).data,
            NVAPI_UNNAMED_D974E707_V1_STAMP
        );
        assert_eq!(
            <NVAPI_UNNAMED_D974E707_V1 as StructVersion<1>>::NVAPI_VERSION.data,
            NVAPI_UNNAMED_D974E707_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_D974E707_V1::default().version.data,
            NVAPI_UNNAMED_D974E707_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_D974E707>(), 0xA900);
        assert_eq!(
            NVAPI_UNNAMED_D974E707::default().version.data,
            NVAPI_UNNAMED_D974E707_V1_STAMP
        );
    }

    #[test]
    fn nvapi_unnamed_d977e2c0_typed_layout() {
        assert_eq!(NVAPI_UNNAMED_D977E2C0_V1_STAMP, 0x109D0);
        assert_eq!(NVAPI_UNNAMED_D977E2C0_V1_SIZE, 0x9D0);
        assert_eq!(size_of::<NVAPI_UNNAMED_D977E2C0_V1>(), 0x9D0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_D977E2C0_V1, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_D977E2C0_V1, payload), 0x4);
        assert_eq!(
            NvVersion::with_struct::<NVAPI_UNNAMED_D977E2C0_V1>(1).data,
            NVAPI_UNNAMED_D977E2C0_V1_STAMP
        );
        assert_eq!(
            <NVAPI_UNNAMED_D977E2C0_V1 as StructVersion<1>>::NVAPI_VERSION.data,
            NVAPI_UNNAMED_D977E2C0_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_D977E2C0_V1::default().version.data,
            NVAPI_UNNAMED_D977E2C0_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_D977E2C0>(), 0x9D0);
        assert_eq!(
            NVAPI_UNNAMED_D977E2C0::default().version.data,
            NVAPI_UNNAMED_D977E2C0_V1_STAMP
        );
    }

    #[test]
    fn nvapi_unnamed_dc3e2e7a_typed_layout() {
        assert_eq!(NVAPI_UNNAMED_DC3E2E7A_V1_STAMP, 0xD1814);
        assert_eq!(NVAPI_UNNAMED_DC3E2E7A_V1_SIZE, 0x1814);
        assert_eq!(size_of::<NVAPI_UNNAMED_DC3E2E7A_V1>(), 0x1814);
        assert_eq!(offset_of!(NVAPI_UNNAMED_DC3E2E7A_V1, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_DC3E2E7A_V1, payload), 0x4);
        assert_eq!(
            NvVersion::with_struct::<NVAPI_UNNAMED_DC3E2E7A_V1>(13).data,
            NVAPI_UNNAMED_DC3E2E7A_V1_STAMP
        );
        assert_eq!(
            <NVAPI_UNNAMED_DC3E2E7A_V1 as StructVersion<13>>::NVAPI_VERSION.data,
            NVAPI_UNNAMED_DC3E2E7A_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_DC3E2E7A_V1::default().version.data,
            NVAPI_UNNAMED_DC3E2E7A_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_DC3E2E7A>(), 0x1814);
        assert_eq!(
            NVAPI_UNNAMED_DC3E2E7A::default().version.data,
            NVAPI_UNNAMED_DC3E2E7A_V1_STAMP
        );
    }

    #[test]
    fn nvapi_unnamed_dcb10eb4_typed_layout() {
        assert_eq!(NVAPI_UNNAMED_DCB10EB4_V1_STAMP, 0x10108);
        assert_eq!(NVAPI_UNNAMED_DCB10EB4_V1_SIZE, 0x108);
        assert_eq!(size_of::<NVAPI_UNNAMED_DCB10EB4_V1>(), 0x108);
        assert_eq!(offset_of!(NVAPI_UNNAMED_DCB10EB4_V1, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_DCB10EB4_V1, payload), 0x4);
        assert_eq!(
            NvVersion::with_struct::<NVAPI_UNNAMED_DCB10EB4_V1>(1).data,
            NVAPI_UNNAMED_DCB10EB4_V1_STAMP
        );
        assert_eq!(
            <NVAPI_UNNAMED_DCB10EB4_V1 as StructVersion<1>>::NVAPI_VERSION.data,
            NVAPI_UNNAMED_DCB10EB4_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_DCB10EB4_V1::default().version.data,
            NVAPI_UNNAMED_DCB10EB4_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_DCB10EB4>(), 0x108);
        assert_eq!(
            NVAPI_UNNAMED_DCB10EB4::default().version.data,
            NVAPI_UNNAMED_DCB10EB4_V1_STAMP
        );
    }

    #[test]
    fn nvapi_unnamed_dfb987fb_typed_layout() {
        assert_eq!(NVAPI_UNNAMED_DFB987FB_V1_STAMP, 0x10020);
        assert_eq!(NVAPI_UNNAMED_DFB987FB_V1_SIZE, 0x20);
        assert_eq!(size_of::<NVAPI_UNNAMED_DFB987FB_V1>(), 0x20);
        assert_eq!(offset_of!(NVAPI_UNNAMED_DFB987FB_V1, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_DFB987FB_V1, payload), 0x4);
        assert_eq!(
            NvVersion::with_struct::<NVAPI_UNNAMED_DFB987FB_V1>(1).data,
            NVAPI_UNNAMED_DFB987FB_V1_STAMP
        );
        assert_eq!(
            <NVAPI_UNNAMED_DFB987FB_V1 as StructVersion<1>>::NVAPI_VERSION.data,
            NVAPI_UNNAMED_DFB987FB_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_DFB987FB_V1::default().version.data,
            NVAPI_UNNAMED_DFB987FB_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_DFB987FB>(), 0x20);
        assert_eq!(
            NVAPI_UNNAMED_DFB987FB::default().version.data,
            NVAPI_UNNAMED_DFB987FB_V1_STAMP
        );
    }

    #[test]
    fn nvapi_unnamed_e348e803_typed_layout() {
        assert_eq!(NVAPI_UNNAMED_E348E803_V1_STAMP, 0x1A188);
        assert_eq!(NVAPI_UNNAMED_E348E803_V1_SIZE, 0xA188);
        assert_eq!(size_of::<NVAPI_UNNAMED_E348E803_V1>(), 0xA188);
        assert_eq!(offset_of!(NVAPI_UNNAMED_E348E803_V1, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_E348E803_V1, payload), 0x4);
        assert_eq!(
            NvVersion::with_struct::<NVAPI_UNNAMED_E348E803_V1>(1).data,
            NVAPI_UNNAMED_E348E803_V1_STAMP
        );
        assert_eq!(
            <NVAPI_UNNAMED_E348E803_V1 as StructVersion<1>>::NVAPI_VERSION.data,
            NVAPI_UNNAMED_E348E803_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_E348E803_V1::default().version.data,
            NVAPI_UNNAMED_E348E803_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_E348E803>(), 0xA188);
        assert_eq!(
            NVAPI_UNNAMED_E348E803::default().version.data,
            NVAPI_UNNAMED_E348E803_V1_STAMP
        );
    }

    #[test]
    fn nvapi_unnamed_e5ef574d_typed_layout() {
        assert_eq!(NVAPI_UNNAMED_E5EF574D_V1_STAMP, 0x1000C);
        assert_eq!(NVAPI_UNNAMED_E5EF574D_V1_SIZE, 0xC);
        assert_eq!(size_of::<NVAPI_UNNAMED_E5EF574D_V1>(), 0xC);
        assert_eq!(offset_of!(NVAPI_UNNAMED_E5EF574D_V1, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_E5EF574D_V1, payload), 0x4);
        assert_eq!(
            NvVersion::with_struct::<NVAPI_UNNAMED_E5EF574D_V1>(1).data,
            NVAPI_UNNAMED_E5EF574D_V1_STAMP
        );
        assert_eq!(
            <NVAPI_UNNAMED_E5EF574D_V1 as StructVersion<1>>::NVAPI_VERSION.data,
            NVAPI_UNNAMED_E5EF574D_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_E5EF574D_V1::default().version.data,
            NVAPI_UNNAMED_E5EF574D_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_E5EF574D>(), 0xC);
        assert_eq!(
            NVAPI_UNNAMED_E5EF574D::default().version.data,
            NVAPI_UNNAMED_E5EF574D_V1_STAMP
        );
    }

    #[test]
    fn nvapi_unnamed_e6aaed18_typed_layout() {
        assert_eq!(NVAPI_UNNAMED_E6AAED18_V1_STAMP, 0x12348);
        assert_eq!(NVAPI_UNNAMED_E6AAED18_V1_SIZE, 0x2348);
        assert_eq!(size_of::<NVAPI_UNNAMED_E6AAED18_V1>(), 0x2348);
        assert_eq!(offset_of!(NVAPI_UNNAMED_E6AAED18_V1, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_E6AAED18_V1, payload), 0x4);
        assert_eq!(
            NvVersion::with_struct::<NVAPI_UNNAMED_E6AAED18_V1>(1).data,
            NVAPI_UNNAMED_E6AAED18_V1_STAMP
        );
        assert_eq!(
            <NVAPI_UNNAMED_E6AAED18_V1 as StructVersion<1>>::NVAPI_VERSION.data,
            NVAPI_UNNAMED_E6AAED18_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_E6AAED18_V1::default().version.data,
            NVAPI_UNNAMED_E6AAED18_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_E6AAED18>(), 0x2348);
        assert_eq!(
            NVAPI_UNNAMED_E6AAED18::default().version.data,
            NVAPI_UNNAMED_E6AAED18_V1_STAMP
        );
    }

    #[test]
    fn nvapi_unnamed_e6b95925_typed_layout() {
        assert_eq!(NVAPI_UNNAMED_E6B95925_V1_STAMP, 0x10018);
        assert_eq!(NVAPI_UNNAMED_E6B95925_V1_SIZE, 0x18);
        assert_eq!(size_of::<NVAPI_UNNAMED_E6B95925_V1>(), 0x18);
        assert_eq!(offset_of!(NVAPI_UNNAMED_E6B95925_V1, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_E6B95925_V1, mode), 0x4);
        assert_eq!(offset_of!(NVAPI_UNNAMED_E6B95925_V1, payload), 0x8);
        assert_eq!(
            NvVersion::with_struct::<NVAPI_UNNAMED_E6B95925_V1>(1).data,
            NVAPI_UNNAMED_E6B95925_V1_STAMP
        );
        assert_eq!(
            <NVAPI_UNNAMED_E6B95925_V1 as StructVersion<1>>::NVAPI_VERSION.data,
            NVAPI_UNNAMED_E6B95925_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_E6B95925_V1::default().version.data,
            NVAPI_UNNAMED_E6B95925_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_E6B95925>(), 0x18);
        assert_eq!(
            NVAPI_UNNAMED_E6B95925::default().version.data,
            NVAPI_UNNAMED_E6B95925_V1_STAMP
        );
    }

    #[test]
    fn nvapi_unnamed_e7278182_typed_layout() {
        assert_eq!(NVAPI_UNNAMED_E7278182_V1_STAMP, 0x11AF14);
        assert_eq!(NVAPI_UNNAMED_E7278182_V1_SIZE, 0xAF14);
        assert_eq!(size_of::<NVAPI_UNNAMED_E7278182_V1>(), 0xAF14);
        assert_eq!(offset_of!(NVAPI_UNNAMED_E7278182_V1, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_E7278182_V1, payload), 0x4);
        assert_eq!(
            NvVersion::with_struct::<NVAPI_UNNAMED_E7278182_V1>(17).data,
            NVAPI_UNNAMED_E7278182_V1_STAMP
        );
        assert_eq!(
            <NVAPI_UNNAMED_E7278182_V1 as StructVersion<17>>::NVAPI_VERSION.data,
            NVAPI_UNNAMED_E7278182_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_E7278182_V1::default().version.data,
            NVAPI_UNNAMED_E7278182_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_E7278182>(), 0xAF14);
        assert_eq!(
            NVAPI_UNNAMED_E7278182::default().version.data,
            NVAPI_UNNAMED_E7278182_V1_STAMP
        );
    }

    #[test]
    fn nvapi_unnamed_e7b693a4_typed_layout() {
        assert_eq!(NVAPI_UNNAMED_E7B693A4_V1_STAMP, 0x1A188);
        assert_eq!(NVAPI_UNNAMED_E7B693A4_V1_SIZE, 0xA188);
        assert_eq!(size_of::<NVAPI_UNNAMED_E7B693A4_V1>(), 0xA188);
        assert_eq!(offset_of!(NVAPI_UNNAMED_E7B693A4_V1, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_E7B693A4_V1, payload), 0x4);
        assert_eq!(
            NvVersion::with_struct::<NVAPI_UNNAMED_E7B693A4_V1>(1).data,
            NVAPI_UNNAMED_E7B693A4_V1_STAMP
        );
        assert_eq!(
            <NVAPI_UNNAMED_E7B693A4_V1 as StructVersion<1>>::NVAPI_VERSION.data,
            NVAPI_UNNAMED_E7B693A4_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_E7B693A4_V1::default().version.data,
            NVAPI_UNNAMED_E7B693A4_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_E7B693A4>(), 0xA188);
        assert_eq!(
            NVAPI_UNNAMED_E7B693A4::default().version.data,
            NVAPI_UNNAMED_E7B693A4_V1_STAMP
        );
    }

    #[test]
    fn nvapi_unnamed_e7d12d55_typed_layout() {
        assert_eq!(NVAPI_UNNAMED_E7D12D55_V1_STAMP, 0x137C8);
        assert_eq!(NVAPI_UNNAMED_E7D12D55_V1_SIZE, 0x37C8);
        assert_eq!(size_of::<NVAPI_UNNAMED_E7D12D55_V1>(), 0x37C8);
        assert_eq!(offset_of!(NVAPI_UNNAMED_E7D12D55_V1, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_E7D12D55_V1, payload), 0x4);
        assert_eq!(
            NvVersion::with_struct::<NVAPI_UNNAMED_E7D12D55_V1>(1).data,
            NVAPI_UNNAMED_E7D12D55_V1_STAMP
        );
        assert_eq!(
            <NVAPI_UNNAMED_E7D12D55_V1 as StructVersion<1>>::NVAPI_VERSION.data,
            NVAPI_UNNAMED_E7D12D55_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_E7D12D55_V1::default().version.data,
            NVAPI_UNNAMED_E7D12D55_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_E7D12D55>(), 0x37C8);
        assert_eq!(
            NVAPI_UNNAMED_E7D12D55::default().version.data,
            NVAPI_UNNAMED_E7D12D55_V1_STAMP
        );
    }

    #[test]
    fn nvapi_unnamed_edf47247_typed_layout() {
        assert_eq!(NVAPI_UNNAMED_EDF47247_V1_STAMP, 0x10014);
        assert_eq!(NVAPI_UNNAMED_EDF47247_V1_SIZE, 0x14);
        assert_eq!(size_of::<NVAPI_UNNAMED_EDF47247_V1>(), 0x14);
        assert_eq!(offset_of!(NVAPI_UNNAMED_EDF47247_V1, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_EDF47247_V1, mode), 0x4);
        assert_eq!(offset_of!(NVAPI_UNNAMED_EDF47247_V1, payload), 0x8);
        assert_eq!(
            NvVersion::with_struct::<NVAPI_UNNAMED_EDF47247_V1>(1).data,
            NVAPI_UNNAMED_EDF47247_V1_STAMP
        );
        assert_eq!(
            <NVAPI_UNNAMED_EDF47247_V1 as StructVersion<1>>::NVAPI_VERSION.data,
            NVAPI_UNNAMED_EDF47247_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_EDF47247_V1::default().version.data,
            NVAPI_UNNAMED_EDF47247_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_EDF47247>(), 0x14);
        assert_eq!(
            NVAPI_UNNAMED_EDF47247::default().version.data,
            NVAPI_UNNAMED_EDF47247_V1_STAMP
        );
    }

    #[test]
    fn nvapi_unnamed_ef5d7395_typed_layout() {
        assert_eq!(NVAPI_UNNAMED_EF5D7395_V1_STAMP, 0x18208);
        assert_eq!(NVAPI_UNNAMED_EF5D7395_V1_SIZE, 0x8208);
        assert_eq!(size_of::<NVAPI_UNNAMED_EF5D7395_V1>(), 0x8208);
        assert_eq!(offset_of!(NVAPI_UNNAMED_EF5D7395_V1, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_EF5D7395_V1, payload), 0x4);
        assert_eq!(
            NvVersion::with_struct::<NVAPI_UNNAMED_EF5D7395_V1>(1).data,
            NVAPI_UNNAMED_EF5D7395_V1_STAMP
        );
        assert_eq!(
            <NVAPI_UNNAMED_EF5D7395_V1 as StructVersion<1>>::NVAPI_VERSION.data,
            NVAPI_UNNAMED_EF5D7395_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_EF5D7395_V1::default().version.data,
            NVAPI_UNNAMED_EF5D7395_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_EF5D7395>(), 0x8208);
        assert_eq!(
            NVAPI_UNNAMED_EF5D7395::default().version.data,
            NVAPI_UNNAMED_EF5D7395_V1_STAMP
        );
    }

    #[test]
    fn nvapi_unnamed_f10ec6ad_typed_layout() {
        assert_eq!(NVAPI_UNNAMED_F10EC6AD_V1_STAMP, 0x1948C);
        assert_eq!(NVAPI_UNNAMED_F10EC6AD_V1_SIZE, 0x948C);
        assert_eq!(size_of::<NVAPI_UNNAMED_F10EC6AD_V1>(), 0x948C);
        assert_eq!(offset_of!(NVAPI_UNNAMED_F10EC6AD_V1, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_F10EC6AD_V1, payload), 0x4);
        assert_eq!(
            NvVersion::with_struct::<NVAPI_UNNAMED_F10EC6AD_V1>(1).data,
            NVAPI_UNNAMED_F10EC6AD_V1_STAMP
        );
        assert_eq!(
            <NVAPI_UNNAMED_F10EC6AD_V1 as StructVersion<1>>::NVAPI_VERSION.data,
            NVAPI_UNNAMED_F10EC6AD_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_F10EC6AD_V1::default().version.data,
            NVAPI_UNNAMED_F10EC6AD_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_F10EC6AD>(), 0x948C);
        assert_eq!(
            NVAPI_UNNAMED_F10EC6AD::default().version.data,
            NVAPI_UNNAMED_F10EC6AD_V1_STAMP
        );
    }

    #[test]
    fn nvapi_unnamed_f28f1be0_typed_layout() {
        assert_eq!(NVAPI_UNNAMED_F28F1BE0_V1_STAMP, 0x1A188);
        assert_eq!(NVAPI_UNNAMED_F28F1BE0_V1_SIZE, 0xA188);
        assert_eq!(size_of::<NVAPI_UNNAMED_F28F1BE0_V1>(), 0xA188);
        assert_eq!(offset_of!(NVAPI_UNNAMED_F28F1BE0_V1, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_F28F1BE0_V1, payload), 0x4);
        assert_eq!(
            NvVersion::with_struct::<NVAPI_UNNAMED_F28F1BE0_V1>(1).data,
            NVAPI_UNNAMED_F28F1BE0_V1_STAMP
        );
        assert_eq!(
            <NVAPI_UNNAMED_F28F1BE0_V1 as StructVersion<1>>::NVAPI_VERSION.data,
            NVAPI_UNNAMED_F28F1BE0_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_F28F1BE0_V1::default().version.data,
            NVAPI_UNNAMED_F28F1BE0_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_F28F1BE0>(), 0xA188);
        assert_eq!(
            NVAPI_UNNAMED_F28F1BE0::default().version.data,
            NVAPI_UNNAMED_F28F1BE0_V1_STAMP
        );
    }

    #[test]
    fn nvapi_unnamed_f43d76f2_typed_layout() {
        assert_eq!(NVAPI_UNNAMED_F43D76F2_V1_STAMP, 0x10284);
        assert_eq!(NVAPI_UNNAMED_F43D76F2_V1_SIZE, 0x284);
        assert_eq!(size_of::<NVAPI_UNNAMED_F43D76F2_V1>(), 0x284);
        assert_eq!(offset_of!(NVAPI_UNNAMED_F43D76F2_V1, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_F43D76F2_V1, payload), 0x4);
        assert_eq!(
            NvVersion::with_struct::<NVAPI_UNNAMED_F43D76F2_V1>(1).data,
            NVAPI_UNNAMED_F43D76F2_V1_STAMP
        );
        assert_eq!(
            <NVAPI_UNNAMED_F43D76F2_V1 as StructVersion<1>>::NVAPI_VERSION.data,
            NVAPI_UNNAMED_F43D76F2_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_F43D76F2_V1::default().version.data,
            NVAPI_UNNAMED_F43D76F2_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_F43D76F2>(), 0x284);
        assert_eq!(
            NVAPI_UNNAMED_F43D76F2::default().version.data,
            NVAPI_UNNAMED_F43D76F2_V1_STAMP
        );
    }

    #[test]
    fn nvapi_unnamed_f5d0254f_typed_layout() {
        assert_eq!(NVAPI_UNNAMED_F5D0254F_V1_STAMP, 0x10198);
        assert_eq!(NVAPI_UNNAMED_F5D0254F_V1_SIZE, 0x198);
        assert_eq!(NVAPI_UNNAMED_F5D0254F_V2_STAMP, 0x20A20);
        assert_eq!(NVAPI_UNNAMED_F5D0254F_V2_SIZE, 0xA20);
        assert_eq!(size_of::<NVAPI_UNNAMED_F5D0254F_V1>(), 0x198);
        assert_eq!(offset_of!(NVAPI_UNNAMED_F5D0254F_V1, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_F5D0254F_V1, payload), 0x4);
        assert_eq!(
            NvVersion::with_struct::<NVAPI_UNNAMED_F5D0254F_V1>(1).data,
            NVAPI_UNNAMED_F5D0254F_V1_STAMP
        );
        assert_eq!(
            <NVAPI_UNNAMED_F5D0254F_V1 as StructVersion<1>>::NVAPI_VERSION.data,
            NVAPI_UNNAMED_F5D0254F_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_F5D0254F_V2>(), 0xA20);
        assert_eq!(offset_of!(NVAPI_UNNAMED_F5D0254F_V2, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_F5D0254F_V2, reserved0), 0x4);
        assert_eq!(offset_of!(NVAPI_UNNAMED_F5D0254F_V2, count), 0x618);
        assert_eq!(offset_of!(NVAPI_UNNAMED_F5D0254F_V2, payload), 0x61C);
        assert_eq!(
            NvVersion::with_struct::<NVAPI_UNNAMED_F5D0254F_V2>(2).data,
            NVAPI_UNNAMED_F5D0254F_V2_STAMP
        );
        assert_eq!(
            <NVAPI_UNNAMED_F5D0254F_V2 as StructVersion<2>>::NVAPI_VERSION.data,
            NVAPI_UNNAMED_F5D0254F_V2_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_F5D0254F_V2::default().version.data,
            NVAPI_UNNAMED_F5D0254F_V2_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_F5D0254F>(), 0xA20);
        assert_eq!(
            NVAPI_UNNAMED_F5D0254F::default().version.data,
            NVAPI_UNNAMED_F5D0254F_V2_STAMP
        );
    }

    #[test]
    fn nvapi_unnamed_fdb5b3fa_typed_layout() {
        assert_eq!(NVAPI_UNNAMED_FDB5B3FA_V1_STAMP, 0x109D0);
        assert_eq!(NVAPI_UNNAMED_FDB5B3FA_V1_SIZE, 0x9D0);
        assert_eq!(size_of::<NVAPI_UNNAMED_FDB5B3FA_V1>(), 0x9D0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_FDB5B3FA_V1, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_FDB5B3FA_V1, payload), 0x4);
        assert_eq!(
            NvVersion::with_struct::<NVAPI_UNNAMED_FDB5B3FA_V1>(1).data,
            NVAPI_UNNAMED_FDB5B3FA_V1_STAMP
        );
        assert_eq!(
            <NVAPI_UNNAMED_FDB5B3FA_V1 as StructVersion<1>>::NVAPI_VERSION.data,
            NVAPI_UNNAMED_FDB5B3FA_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_FDB5B3FA_V1::default().version.data,
            NVAPI_UNNAMED_FDB5B3FA_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_FDB5B3FA>(), 0x9D0);
        assert_eq!(
            NVAPI_UNNAMED_FDB5B3FA::default().version.data,
            NVAPI_UNNAMED_FDB5B3FA_V1_STAMP
        );
    }

    #[test]
    fn nvapi_unnamed_fdb7aa2d_typed_layout() {
        assert_eq!(NVAPI_UNNAMED_FDB7AA2D_V1_STAMP, 0x16BA8);
        assert_eq!(NVAPI_UNNAMED_FDB7AA2D_V1_SIZE, 0x6BA8);
        assert_eq!(size_of::<NVAPI_UNNAMED_FDB7AA2D_V1>(), 0x6BA8);
        assert_eq!(offset_of!(NVAPI_UNNAMED_FDB7AA2D_V1, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_FDB7AA2D_V1, payload), 0x4);
        assert_eq!(
            NvVersion::with_struct::<NVAPI_UNNAMED_FDB7AA2D_V1>(1).data,
            NVAPI_UNNAMED_FDB7AA2D_V1_STAMP
        );
        assert_eq!(
            <NVAPI_UNNAMED_FDB7AA2D_V1 as StructVersion<1>>::NVAPI_VERSION.data,
            NVAPI_UNNAMED_FDB7AA2D_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_FDB7AA2D_V1::default().version.data,
            NVAPI_UNNAMED_FDB7AA2D_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_FDB7AA2D>(), 0x6BA8);
        assert_eq!(
            NVAPI_UNNAMED_FDB7AA2D::default().version.data,
            NVAPI_UNNAMED_FDB7AA2D_V1_STAMP
        );
    }

    #[test]
    fn nvapi_unnamed_fdcf2bc1_typed_layout() {
        assert_eq!(NVAPI_UNNAMED_FDCF2BC1_V1_STAMP, 0x122B0);
        assert_eq!(NVAPI_UNNAMED_FDCF2BC1_V1_SIZE, 0x22B0);
        assert_eq!(size_of::<NVAPI_UNNAMED_FDCF2BC1_V1>(), 0x22B0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_FDCF2BC1_V1, version), 0);
        assert_eq!(offset_of!(NVAPI_UNNAMED_FDCF2BC1_V1, payload), 0x4);
        assert_eq!(
            NvVersion::with_struct::<NVAPI_UNNAMED_FDCF2BC1_V1>(1).data,
            NVAPI_UNNAMED_FDCF2BC1_V1_STAMP
        );
        assert_eq!(
            <NVAPI_UNNAMED_FDCF2BC1_V1 as StructVersion<1>>::NVAPI_VERSION.data,
            NVAPI_UNNAMED_FDCF2BC1_V1_STAMP
        );
        assert_eq!(
            NVAPI_UNNAMED_FDCF2BC1_V1::default().version.data,
            NVAPI_UNNAMED_FDCF2BC1_V1_STAMP
        );
        assert_eq!(size_of::<NVAPI_UNNAMED_FDCF2BC1>(), 0x22B0);
        assert_eq!(
            NVAPI_UNNAMED_FDCF2BC1::default().version.data,
            NVAPI_UNNAMED_FDCF2BC1_V1_STAMP
        );
    }
}
