//! Typed-wrapper implementation group split from `unwrapped.rs` during
//! the raw-version audit remediation batch. Each `nvapi!` block below
//! used to live in `unwrapped.rs`; the group file is owned by one
//! implementation agent so typed structs/stamps/tests can be added
//! without concurrent edits to `unwrapped.rs`.
//!
//! Version-stamp convention: unless a full-size magic is called out, the
//! accepted stamp is `(version << 16) | size` where `size` may exceed
//! 64 KiB for the private mega-structs (the high bits of the size overlap
//! the version field via bitwise OR, matching `NvVersion::with_struct`).
//! Structs below model the exact handler footprint/layout where the
//! 621.40 handler disassembly proves it; opaque payloads are marked as
//! such rather than inventing field semantics.

use crate::gpu::clock::undocumented::NV_GPU_CLOCK_CLK_PROP_REGIMES_CONTROL;
use crate::prelude_::*;

// ---------------------------------------------------------------------------
// ClientPwrPolicies
// ---------------------------------------------------------------------------

/// `NvAPI_GPU_ClientPwrPoliciesGetInfo` V1 stamp (version 1, size 0x728 = 1832 B).
pub const NV_GPU_CLIENT_PWR_POLICIES_INFO_V1_STAMP: u32 = 0x0001_0728;

nvstruct! {
    /// `NvAPI_GPU_ClientPwrPoliciesGetInfo` V1 wire struct (0x728 bytes).
    ///
    /// 621.40 handler `0x180240860` accepts exactly this stamp at offset 0
    /// (mismatch returns `-9`). Only the version header is proven; the rest
    /// is opaque (the handler writes a mask and 32 × 56-byte slots internally,
    /// but their semantics/sub-offsets are not fully decoded).
    pub struct NV_GPU_CLIENT_PWR_POLICIES_INFO_V1 {
        pub version: NvVersion,
        pub payload: [u8; 0x724],
    }
}

nvversion! { @=NV_GPU_CLIENT_PWR_POLICIES_INFO NV_GPU_CLIENT_PWR_POLICIES_INFO_V1(1) = 0x728 }

/// `NvAPI_GPU_ClientPwrPoliciesGetStatus` V1 stamp (version 1, size 0x528 = 1320 B).
pub const NV_GPU_CLIENT_PWR_POLICIES_STATUS_V1_STAMP: u32 = 0x0001_0528;

nvstruct! {
    /// `NvAPI_GPU_ClientPwrPoliciesGetStatus` V1 wire struct (0x528 bytes).
    ///
    /// 621.40 handler `0x1802411C0` accepts exactly this stamp at offset 0
    /// (mismatch returns `-9`). Layout beyond the version header is opaque
    /// (the handler fills up to 32 × 40-byte slots, first two dwords each).
    pub struct NV_GPU_CLIENT_PWR_POLICIES_STATUS_V1 {
        pub version: NvVersion,
        pub payload: [u8; 0x524],
    }
}

nvversion! { @=NV_GPU_CLIENT_PWR_POLICIES_STATUS NV_GPU_CLIENT_PWR_POLICIES_STATUS_V1(1) = 0x528 }

// ---------------------------------------------------------------------------
// Clock ADC device controls
// ---------------------------------------------------------------------------

/// `NvAPI_GPU_ClockAdcDevicesGetControl`/`SetControl` V1 stamp (0x102F4).
pub const NV_GPU_CLOCK_ADC_DEVICES_CONTROL_V1_STAMP: u32 = 0x0001_02F4;
/// `NvAPI_GPU_ClockAdcDevicesGetControl`/`SetControl` V2 stamp (0x208CC).
pub const NV_GPU_CLOCK_ADC_DEVICES_CONTROL_V2_STAMP: u32 = 0x0002_08CC;

nvstruct! {
    /// ADC devices control V1 wire struct (0x2F4 bytes).
    pub struct NV_GPU_CLOCK_ADC_DEVICES_CONTROL_V1 {
        pub version: NvVersion,
        pub payload: [u8; 0x2F0],
    }
}

nvstruct! {
    /// ADC devices control V2 wire struct (0x8CC bytes).
    pub struct NV_GPU_CLOCK_ADC_DEVICES_CONTROL_V2 {
        pub version: NvVersion,
        pub payload: [u8; 0x8C8],
    }
}

nvversion! { NV_GPU_CLOCK_ADC_DEVICES_CONTROL_V1(1) = 0x2F4 }
nvversion! { @=NV_GPU_CLOCK_ADC_DEVICES_CONTROL NV_GPU_CLOCK_ADC_DEVICES_CONTROL_V2(2) = 0x8CC }

// ---------------------------------------------------------------------------
// Clock RPC / domains / frequency controllers / programs
// ---------------------------------------------------------------------------

/// `NvAPI_GPU_ClockClkDomainRpc` V1 stamp (0x10054, size 0x54 = 84 B).
pub const NV_GPU_CLOCK_CLK_DOMAIN_RPC_V1_STAMP: u32 = 0x0001_0054;

nvstruct! {
    /// `NvAPI_GPU_ClockClkDomainRpc` V1 wire struct (0x54 bytes).
    ///
    /// 621.40 handler `0x18020D3A0` gates on this exact stamp at offset 0.
    /// Caller fields are observed accessed at offsets +0x04, +0x08, +0x2C
    /// and +0x40..+0x48; their meanings are not decoded, so the payload is
    /// modeled opaque.
    pub struct NV_GPU_CLOCK_CLK_DOMAIN_RPC_V1 {
        pub version: NvVersion,
        pub payload: [u8; 0x50],
    }
}

nvversion! { @=NV_GPU_CLOCK_CLK_DOMAIN_RPC NV_GPU_CLOCK_CLK_DOMAIN_RPC_V1(1) = 0x54 }

/// `NvAPI_GPU_ClockClkDomainsGetFreqInfo` V1 stamp (0x102CC, size 0x2CC).
pub const NV_GPU_CLOCK_CLK_DOMAINS_FREQ_INFO_V1_STAMP: u32 = 0x0001_02CC;
/// `NvAPI_GPU_ClockClkDomainsGetFreqInfo` V2 stamp (0x20B4C, size 0xB4C).
pub const NV_GPU_CLOCK_CLK_DOMAINS_FREQ_INFO_V2_STAMP: u32 = 0x0002_0B4C;

nvstruct! {
    /// ClkDomains frequency info V1 wire struct (0x2CC bytes).
    pub struct NV_GPU_CLOCK_CLK_DOMAINS_FREQ_INFO_V1 {
        pub version: NvVersion,
        pub payload: [u8; 0x2C8],
    }
}

nvstruct! {
    /// ClkDomains frequency info V2 wire struct (0xB4C bytes).
    ///
    /// The handler's adapter normalizes a V1 caller into an internal V2 copy
    /// with the same stamp/0xB4C layout before use.
    pub struct NV_GPU_CLOCK_CLK_DOMAINS_FREQ_INFO_V2 {
        pub version: NvVersion,
        pub payload: [u8; 0xB48],
    }
}

nvversion! { NV_GPU_CLOCK_CLK_DOMAINS_FREQ_INFO_V1(1) = 0x2CC }
nvversion! { @=NV_GPU_CLOCK_CLK_DOMAINS_FREQ_INFO NV_GPU_CLOCK_CLK_DOMAINS_FREQ_INFO_V2(2) = 0xB4C }

/// `NvAPI_GPU_ClockClkFreqControllersGetControl`/`SetControl` V1 stamp (0x10D48).
pub const NV_GPU_CLOCK_CLK_FREQ_CONTROLLERS_CONTROL_V1_STAMP: u32 = 0x0001_0D48;

nvstruct! {
    /// ClkFreqControllers control V1 wire struct (0xD48 bytes).
    ///
    /// 621.40 handlers `0x180212AE0` (Get) and `0x1802130C0` (Set) gate on
    /// this exact stamp; caller accesses span +0x00..+0x4E. Payload is opaque.
    pub struct NV_GPU_CLOCK_CLK_FREQ_CONTROLLERS_CONTROL_V1 {
        pub version: NvVersion,
        pub payload: [u8; 0xD44],
    }
}

nvversion! { @=NV_GPU_CLOCK_CLK_FREQ_CONTROLLERS_CONTROL NV_GPU_CLOCK_CLK_FREQ_CONTROLLERS_CONTROL_V1(1) = 0xD48 }

/// `NvAPI_GPU_ClockClkProgsGetControl`/`SetControl` V1 stamp (`0x16004` =
/// version 1 | size 0x6004 = 24,580 B).
pub const NV_GPU_CLOCK_CLK_PROGS_CONTROL_V1_STAMP: u32 = 0x0001_6004;
/// `NvAPI_GPU_ClockClkProgsGetControl`/`SetControl` V3 stamp (`0x32340` =
/// version 3 | truncated low-16 of the 0x12340-byte element layout).
pub const NV_GPU_CLOCK_CLK_PROGS_CONTROL_V3_STAMP: u32 = 0x0003_2340;

nvstruct! {
    /// ClkProgs control V1 wire struct (0x6004 bytes).
    ///
    /// 621.40 handlers `0x180213DD0` (Get) and `0x1802158E0` (Set) accept this
    /// legacy tier and normalize it through adapter `0x1801FE1E0` to the V3
    /// layout. The 0x6004 size is the packed low-16 value (the full V1 field
    /// layout was not decoded); payload is opaque.
    pub struct NV_GPU_CLOCK_CLK_PROGS_CONTROL_V1 {
        pub version: NvVersion,
        pub payload: [u8; 0x6000],
    }
}

nvstruct! {
    /// ClkProgs control V3 wire struct (0x12340 bytes).
    ///
    /// The handler uses V3 directly and the adapter allocates 0x12340-byte V3
    /// elements for legacy V1 conversion (> 64 KiB, so the stamp only carries
    /// the truncated low-16 size 0x2340). Payload is opaque.
    pub struct NV_GPU_CLOCK_CLK_PROGS_CONTROL_V3 {
        pub version: NvVersion,
        pub payload: [u8; 0x1233C],
    }
}

nvversion! { NV_GPU_CLOCK_CLK_PROGS_CONTROL_V1(1) = 0x6004 }
nvversion! { @=NV_GPU_CLOCK_CLK_PROGS_CONTROL NV_GPU_CLOCK_CLK_PROGS_CONTROL_V3(3) = 0x12340 }

/// `NvAPI_GPU_ClockClkProgsGetStatus` V1 stamp (0x183E0, size 0x83E0).
pub const NV_GPU_CLOCK_CLK_PROGS_STATUS_V1_STAMP: u32 = 0x0001_83E0;

nvstruct! {
    /// ClkProgs status V1 wire struct (0x83E0 bytes).
    ///
    /// 621.40 handler `0x180215310` gates on this exact stamp at offset 0.
    /// Observed field accesses: +0x04, +0x10, +0x64; remainder opaque.
    pub struct NV_GPU_CLOCK_CLK_PROGS_STATUS_V1 {
        pub version: NvVersion,
        pub payload: [u8; 0x83DC],
    }
}

nvversion! { @=NV_GPU_CLOCK_CLK_PROGS_STATUS NV_GPU_CLOCK_CLK_PROGS_STATUS_V1(1) = 0x83E0 }

/// Stamp of the existing typed `NV_GPU_CLOCK_CLK_PROP_REGIMES_CONTROL` struct
/// (0x12148 = version 1 | 0x2148 = 8520 B) reused by SetControl.
pub const NV_GPU_CLOCK_CLK_PROP_REGIMES_CONTROL_V1_STAMP: u32 = 0x0001_2148;

// ---------------------------------------------------------------------------
// Clock PropTops / VfRels / Nafll / Pmumon
// ---------------------------------------------------------------------------

/// `NvAPI_GPU_ClockClkPropTopsGetControl`/`GetStatus`/`SetControl` V1 stamp
/// (0x120CC = version 1 | 0x20CC = 8396 B).
pub const NV_GPU_CLOCK_CLK_PROP_TOPS_CONTROL_V1_STAMP: u32 = 0x0001_20CC;

nvstruct! {
    /// ClkPropTops control V1 wire struct (0x20CC bytes).
    ///
    /// 621.40 handlers `0x180218CB0`, `0x180219A90`, `0x18021A0F0` all gate on
    /// this exact stamp at offset 0. Observed accesses at +0x00/+0x04/+0x08;
    /// remainder opaque.
    pub struct NV_GPU_CLOCK_CLK_PROP_TOPS_CONTROL_V1 {
        pub version: NvVersion,
        pub payload: [u8; 0x20C8],
    }
}

nvversion! { @=NV_GPU_CLOCK_CLK_PROP_TOPS_CONTROL NV_GPU_CLOCK_CLK_PROP_TOPS_CONTROL_V1(1) = 0x20CC }

/// `NvAPI_GPU_ClockClkVfRelsGetStatus` V1 stamp (0x1081C, size 0x81C).
pub const NV_GPU_CLOCK_CLK_VF_RELS_STATUS_V1_STAMP: u32 = 0x0001_081C;

nvstruct! {
    /// ClkVfRels status V1 wire struct (0x81C bytes).
    ///
    /// 621.40 handler `0x18021E7C0` gates on this exact stamp at offset 0;
    /// observed accesses span +0x00..+0x10. Payload beyond version is opaque.
    pub struct NV_GPU_CLOCK_CLK_VF_RELS_STATUS_V1 {
        pub version: NvVersion,
        pub payload: [u8; 0x818],
    }
}

nvversion! { @=NV_GPU_CLOCK_CLK_VF_RELS_STATUS NV_GPU_CLOCK_CLK_VF_RELS_STATUS_V1(1) = 0x81C }

/// `NvAPI_GPU_ClockClkVfRelsSetControl` full-size magic (385,852 B). This is
/// a full numeric magic, not a packed `NvVersion` stamp.
pub const NV_GPU_CLOCK_CLK_VF_RELS_CONTROL_MAGIC: u32 = 0x0005_E33C;
/// `NvAPI_GPU_ClockClkVfRelsSetControl` wire struct size (385,852 bytes).
pub const NV_GPU_CLOCK_CLK_VF_RELS_CONTROL_SIZE: usize = 0x5E33C;

nvstruct! {
    /// VfRels control wire struct (385,852 bytes, magic-gated).
    ///
    /// 621.40 handler `0x18021EDB0` compares a full-size magic `0x5E33C` at
    /// offset 0 (not a packed version stamp); +4 is a caller mask seed and
    /// +0x10 is also accessed. Semantics beyond the magic/mask are opaque.
    pub struct NV_GPU_CLOCK_CLK_VF_RELS_CONTROL {
        pub version: u32,
        pub mask: u32,
        pub payload: [u8; 0x5E33C - 8],
    }
}

impl NV_GPU_CLOCK_CLK_VF_RELS_CONTROL {
    /// Structure magic `0x5E33C` (385,852 B full-size magic).
    pub const MAGIC: u32 = NV_GPU_CLOCK_CLK_VF_RELS_CONTROL_MAGIC;
    /// Structure size in bytes.
    pub const SIZE: usize = NV_GPU_CLOCK_CLK_VF_RELS_CONTROL_SIZE;

    /// Construct a zeroed, magic-stamped control buffer.
    pub fn new() -> Self {
        Self::default()
    }
}

impl Default for NV_GPU_CLOCK_CLK_VF_RELS_CONTROL {
    fn default() -> Self {
        Self {
            version: Self::MAGIC,
            mask: 0,
            payload: [0; 0x5E33C - 8],
        }
    }
}

/// `NvAPI_GPU_ClockNafllDevicesGetControl`/`SetControl` V1 stamp (0x10458).
pub const NV_GPU_CLOCK_NAFLL_DEVICES_CONTROL_V1_STAMP: u32 = 0x0001_0458;
/// `NvAPI_GPU_ClockNafllDevicesGetControl`/`SetControl` V2 stamp (0x20D48).
pub const NV_GPU_CLOCK_NAFLL_DEVICES_CONTROL_V2_STAMP: u32 = 0x0002_0D48;

nvstruct! {
    /// Nafll devices control V1 wire struct (0x458 bytes).
    pub struct NV_GPU_CLOCK_NAFLL_DEVICES_CONTROL_V1 {
        pub version: NvVersion,
        pub payload: [u8; 0x454],
    }
}

nvstruct! {
    /// Nafll devices control V2 wire struct (0xD48 bytes).
    pub struct NV_GPU_CLOCK_NAFLL_DEVICES_CONTROL_V2 {
        pub version: NvVersion,
        pub payload: [u8; 0xD44],
    }
}

nvversion! { NV_GPU_CLOCK_NAFLL_DEVICES_CONTROL_V1(1) = 0x458 }
nvversion! { @=NV_GPU_CLOCK_NAFLL_DEVICES_CONTROL NV_GPU_CLOCK_NAFLL_DEVICES_CONTROL_V2(2) = 0xD48 }

/// `NvAPI_GPU_ClockPmumonClkDomainsGetSamples` V1 stamp (0x11E48, size 0x1E48).
pub const NV_GPU_CLOCK_PMUMON_CLK_DOMAINS_SAMPLES_V1_STAMP: u32 = 0x0001_1E48;

nvstruct! {
    /// ClkDomains PMU samples V1 wire struct (0x1E48 bytes).
    ///
    /// 621.40 handler `0x180225DA0` gates on this exact stamp; +0x10 is the
    /// sample count (clamped to <= 0x32 at `0x1802260CD`). The record payload
    /// is modeled opaque.
    pub struct NV_GPU_CLOCK_PMUMON_CLK_DOMAINS_SAMPLES_V1 {
        pub version: NvVersion,
        pub reserved0: [u8; 0xC],
        /// Sample count at +0x10 (handler clamps to 50).
        pub count: u32,
        pub payload: [u8; 0x1E48 - 0x14],
    }
}

nvversion! { @=NV_GPU_CLOCK_PMUMON_CLK_DOMAINS_SAMPLES NV_GPU_CLOCK_PMUMON_CLK_DOMAINS_SAMPLES_V1(1) = 0x1E48 }

// ---------------------------------------------------------------------------
// Power device info / status (private multi-tier layouts)
// ---------------------------------------------------------------------------

/// `NvAPI_GPU_PowerDeviceGetInfo` legacy V1 stamp 0x10048 (72 B).
pub const NV_GPU_POWER_DEVICE_INFO_V1_10048_STAMP: u32 = 0x0001_0048;
/// `NvAPI_GPU_PowerDeviceGetInfo` legacy V1 stamp 0x10AA8 (2,728 B).
pub const NV_GPU_POWER_DEVICE_INFO_V1_10AA8_STAMP: u32 = 0x0001_0AA8;
/// `NvAPI_GPU_PowerDeviceGetInfo` legacy V3 stamp 0x30DA8 (3,496 B).
pub const NV_GPU_POWER_DEVICE_INFO_V3_30DA8_STAMP: u32 = 0x0003_0DA8;
/// `NvAPI_GPU_PowerDeviceGetInfo` legacy V4 stamp 0x44FA8 (20,392 B).
pub const NV_GPU_POWER_DEVICE_INFO_V4_44FA8_STAMP: u32 = 0x0004_4FA8;
/// `NvAPI_GPU_PowerDeviceGetInfo` canonical stamp 0x704A8 (numeric 459,944 B;
/// handler footprint 0x204A8 = 132,264 B).
pub const NV_GPU_POWER_DEVICE_INFO_V7_704A8_STAMP: u32 = 0x0007_04A8;

nvstruct! {
    /// PowerDeviceGetInfo legacy V1 (0x10048) wire struct, 72 bytes:
    /// version + mask + 32 × 2-byte entries.
    pub struct NV_GPU_POWER_DEVICE_INFO_V1_10048 {
        pub version: NvVersion,
        pub mask: u32,
        pub entries: [[u8; 2]; 32],
    }
}

nvstruct! {
    /// PowerDeviceGetInfo legacy V1 (0x10AA8) wire struct, 2,728 bytes:
    /// 0x28-byte header + 32 × 84-byte records.
    pub struct NV_GPU_POWER_DEVICE_INFO_V1_10AA8 {
        pub version: NvVersion,
        pub mask: u32,
        pub reserved: [u8; 0x20],
        pub records: [[u8; 0x54]; 32],
    }
}

nvstruct! {
    /// PowerDeviceGetInfo legacy V3 (0x30DA8) wire struct, 3,496 bytes:
    /// 8-byte header + 32 × 108-byte records + 32-byte reserved tail.
    pub struct NV_GPU_POWER_DEVICE_INFO_V3_30DA8 {
        pub version: NvVersion,
        pub mask: u32,
        pub records: [[u8; 0x6C]; 32],
        pub tail: [u8; 0x20],
    }
}

nvstruct! {
    /// PowerDeviceGetInfo legacy V4 (0x44FA8) wire struct, 20,392 bytes:
    /// 8-byte header + 32 × 636-byte records + 32-byte reserved tail.
    pub struct NV_GPU_POWER_DEVICE_INFO_V4_44FA8 {
        pub version: NvVersion,
        pub mask: u32,
        pub records: [[u8; 0x27C]; 32],
        pub tail: [u8; 0x20],
    }
}

nvstruct! {
    /// PowerDeviceGetInfo canonical V7 (0x704A8) wire struct, 132,264 bytes
    /// (0x204A8 handler footprint): 0x28-byte header + 32 × 0x1024 records.
    ///
    /// The numeric stamp value is 459,944 B; callers should allocate at least
    /// the numeric stamp size (or this exact 0x204A8 footprint) zeroed.
    pub struct NV_GPU_POWER_DEVICE_INFO_V7_704A8 {
        pub version: NvVersion,
        pub mask: u32,
        pub reserved: [u8; 0x20],
        pub records: [[u8; 0x1024]; 32],
    }
}

nvversion! { NV_GPU_POWER_DEVICE_INFO_V1_10048(1) = 0x48 }
nvversion! { NV_GPU_POWER_DEVICE_INFO_V1_10AA8(1) = 0xAA8 }
nvversion! { NV_GPU_POWER_DEVICE_INFO_V3_30DA8(3) = 0xDA8 }
nvversion! { NV_GPU_POWER_DEVICE_INFO_V4_44FA8(4) = 0x4FA8 }
nvversion! { @=NV_GPU_POWER_DEVICE_INFO NV_GPU_POWER_DEVICE_INFO_V7_704A8(7) = 0x204A8 }

/// `NvAPI_GPU_PowerDeviceGetStatus` legacy V1 stamp 0x10188 (392 B).
pub const NV_GPU_POWER_DEVICE_STATUS_V1_10188_STAMP: u32 = 0x0001_0188;
/// `NvAPI_GPU_PowerDeviceGetStatus` legacy V2 stamp 0x24128 (16,680 B).
pub const NV_GPU_POWER_DEVICE_STATUS_V2_24128_STAMP: u32 = 0x0002_4128;
/// `NvAPI_GPU_PowerDeviceGetStatus` legacy V3 stamp 0x38528 (99,624 B).
pub const NV_GPU_POWER_DEVICE_STATUS_V3_38528_STAMP: u32 = 0x0003_8528;
/// `NvAPI_GPU_PowerDeviceGetStatus` legacy V5 stamp 0x5B528 (111,912 B).
pub const NV_GPU_POWER_DEVICE_STATUS_V5_5B528_STAMP: u32 = 0x0005_B528;
/// `NvAPI_GPU_PowerDeviceGetStatus` canonical V7 stamp 0x73628 (numeric
/// 472,616 B; handler footprint 0x23628 = 144,936 B).
pub const NV_GPU_POWER_DEVICE_STATUS_V7_73628_STAMP: u32 = 0x0007_3628;

nvstruct! {
    /// PowerDeviceGetStatus legacy V1 (0x10188) wire struct, 392 bytes:
    /// version + mask + 32 × 3 dword entries.
    pub struct NV_GPU_POWER_DEVICE_STATUS_V1_10188 {
        pub version: NvVersion,
        pub mask: u32,
        pub entries: [[u32; 3]; 32],
    }
}

nvstruct! {
    /// PowerDeviceGetStatus legacy V2 (0x24128) wire struct, 16,680 bytes:
    /// 0x28-byte header + 32 × 0x208-byte records.
    pub struct NV_GPU_POWER_DEVICE_STATUS_V2_24128 {
        pub version: NvVersion,
        pub mask: u32,
        pub reserved: [u8; 0x20],
        pub records: [[u8; 0x208]; 32],
    }
}

nvstruct! {
    /// PowerDeviceGetStatus legacy V3 (0x38528) wire struct, 99,624 bytes:
    /// 0x28-byte header + 32 × 0xC28-byte records.
    pub struct NV_GPU_POWER_DEVICE_STATUS_V3_38528 {
        pub version: NvVersion,
        pub mask: u32,
        pub reserved: [u8; 0x20],
        pub records: [[u8; 0xC28]; 32],
    }
}

nvstruct! {
    /// PowerDeviceGetStatus legacy V5 (0x5B528) wire struct, 111,912 bytes:
    /// 0x28-byte header + 32 × 0xDA8-byte records.
    pub struct NV_GPU_POWER_DEVICE_STATUS_V5_5B528 {
        pub version: NvVersion,
        pub mask: u32,
        pub reserved: [u8; 0x20],
        pub records: [[u8; 0xDA8]; 32],
    }
}

nvstruct! {
    /// PowerDeviceGetStatus canonical V7 (0x73628) wire struct, 144,936 bytes
    /// (0x23628 handler footprint): 0x28-byte header + 32 × 0x11B0 records.
    ///
    /// The numeric stamp value is 472,616 B; callers should allocate at least
    /// the numeric stamp size (or this exact 0x23628 footprint) zeroed.
    pub struct NV_GPU_POWER_DEVICE_STATUS_V7_73628 {
        pub version: NvVersion,
        pub mask: u32,
        pub reserved: [u8; 0x20],
        pub records: [[u8; 0x11B0]; 32],
    }
}

nvversion! { NV_GPU_POWER_DEVICE_STATUS_V1_10188(1) = 0x188 }
nvversion! { NV_GPU_POWER_DEVICE_STATUS_V2_24128(2) = 0x4128 }
nvversion! { NV_GPU_POWER_DEVICE_STATUS_V3_38528(3) = 0x18528 }
nvversion! { NV_GPU_POWER_DEVICE_STATUS_V5_5B528(5) = 0x1B528 }
nvversion! { @=NV_GPU_POWER_DEVICE_STATUS NV_GPU_POWER_DEVICE_STATUS_V7_73628(7) = 0x23628 }

// ---------------------------------------------------------------------------
// Power equation / leakage / policy status
// ---------------------------------------------------------------------------

/// `NvAPI_GPU_PowerEquationGetInfo` V1 stamp (0x106A4, size 0x6A4 = 1700 B).
pub const NV_GPU_POWER_EQUATION_INFO_V1_STAMP: u32 = 0x0001_06A4;

nvstruct! {
    /// PowerEquationGetInfo V1 wire struct (0x6A4 bytes). Layout beyond the
    /// version header is opaque.
    pub struct NV_GPU_POWER_EQUATION_INFO_V1 {
        pub version: NvVersion,
        pub payload: [u8; 0x6A0],
    }
}

nvversion! { @=NV_GPU_POWER_EQUATION_INFO NV_GPU_POWER_EQUATION_INFO_V1(1) = 0x6A4 }

/// `NvAPI_GPU_PowerLeakageGetInfo` legacy V1 stamp 0x10104 (260 B).
pub const NV_GPU_POWER_LEAKAGE_INFO_V1_10104_STAMP: u32 = 0x0001_0104;
/// `NvAPI_GPU_PowerLeakageGetInfo` V1 stamp 0x10724 (1,828 B; live GB10 status 0).
pub const NV_GPU_POWER_LEAKAGE_INFO_V1_10724_STAMP: u32 = 0x0001_0724;

nvstruct! {
    /// PowerLeakageGetInfo legacy V1 (0x10104) wire struct (0x104 bytes).
    pub struct NV_GPU_POWER_LEAKAGE_INFO_V1_10104 {
        pub version: NvVersion,
        pub payload: [u8; 0x100],
    }
}

nvstruct! {
    /// PowerLeakageGetInfo V1 (0x10724) wire struct (0x724 bytes). Payload is
    /// opaque beyond the stamp.
    pub struct NV_GPU_POWER_LEAKAGE_INFO_V1_10724 {
        pub version: NvVersion,
        pub payload: [u8; 0x720],
    }
}

nvversion! { NV_GPU_POWER_LEAKAGE_INFO_V1_10104(1) = 0x104 }
nvversion! { @=NV_GPU_POWER_LEAKAGE_INFO NV_GPU_POWER_LEAKAGE_INFO_V1_10724(1) = 0x724 }

/// `NvAPI_GPU_PowerPolicyGetStatus` V1 stamps and sizes. `0x106E0` = 1760 B,
/// `0x10B74` = 2932 B, `0x10CB4` = 3252 B, `0x10FB4` = 4020 B,
/// `0x11888` = 6280 B, `0x143C8` = 17352 B, `0x19218` = 37400 B.
pub const NV_GPU_POWER_POLICY_STATUS_V1_106E0_STAMP: u32 = 0x0001_06E0;
pub const NV_GPU_POWER_POLICY_STATUS_V1_10B74_STAMP: u32 = 0x0001_0B74;
pub const NV_GPU_POWER_POLICY_STATUS_V1_10CB4_STAMP: u32 = 0x0001_0CB4;
pub const NV_GPU_POWER_POLICY_STATUS_V1_10FB4_STAMP: u32 = 0x0001_0FB4;
pub const NV_GPU_POWER_POLICY_STATUS_V1_11888_STAMP: u32 = 0x0001_1888;
pub const NV_GPU_POWER_POLICY_STATUS_V1_143C8_STAMP: u32 = 0x0001_43C8;
pub const NV_GPU_POWER_POLICY_STATUS_V1_19218_STAMP: u32 = 0x0001_9218;
/// `NvAPI_GPU_PowerPolicyGetStatus` V7 stamp 0x74020 (16,416 B).
pub const NV_GPU_POWER_POLICY_STATUS_V7_74020_STAMP: u32 = 0x0007_4020;
/// `NvAPI_GPU_PowerPolicyGetStatus` V11 stamp 0xB00B8 (721,080 B; legacy caller
/// layout touched through 0xAFF38 plus 128-byte tail).
pub const NV_GPU_POWER_POLICY_STATUS_V11_B00B8_STAMP: u32 = 0x000B_00B8;
/// `NvAPI_GPU_PowerPolicyGetStatus` V11 stamp 0xB40B8 (737,464 B; legacy layout
/// not fully decoded, sized at the declared stamp).
pub const NV_GPU_POWER_POLICY_STATUS_V11_B40B8_STAMP: u32 = 0x000B_40B8;
/// `NvAPI_GPU_PowerPolicyGetStatus` canonical V75 stamp 0x4B3850 (numeric
/// 4,929,616 B; handler footprint 0x493850 = 4,798,544 B).
pub const NV_GPU_POWER_POLICY_STATUS_V75_4B3850_STAMP: u32 = 0x004B_3850;

macro_rules! power_policy_status_opaque {
    ($(#[$meta:meta])* $name:ident, $size:expr) => {
        nvstruct! {
            $(#[$meta])*
            pub struct $name {
                pub version: NvVersion,
                pub payload: [u8; $size - 4],
            }
        }
    };
}

power_policy_status_opaque! {
    /// PowerPolicyGetStatus V1 (0x106E0) opaque wire struct (0x6E0 bytes).
    NV_GPU_POWER_POLICY_STATUS_V1_106E0, 0x6E0
}
power_policy_status_opaque! {
    /// PowerPolicyGetStatus V1 (0x10B74) opaque wire struct (0xB74 bytes).
    NV_GPU_POWER_POLICY_STATUS_V1_10B74, 0xB74
}
power_policy_status_opaque! {
    /// PowerPolicyGetStatus V1 (0x10CB4) opaque wire struct (0xCB4 bytes).
    NV_GPU_POWER_POLICY_STATUS_V1_10CB4, 0xCB4
}
power_policy_status_opaque! {
    /// PowerPolicyGetStatus V1 (0x10FB4) opaque wire struct (0xFB4 bytes).
    NV_GPU_POWER_POLICY_STATUS_V1_10FB4, 0xFB4
}
power_policy_status_opaque! {
    /// PowerPolicyGetStatus V1 (0x11888) opaque wire struct (0x1888 bytes).
    NV_GPU_POWER_POLICY_STATUS_V1_11888, 0x1888
}
power_policy_status_opaque! {
    /// PowerPolicyGetStatus V1 (0x143C8) opaque wire struct (0x43C8 bytes).
    NV_GPU_POWER_POLICY_STATUS_V1_143C8, 0x43C8
}
power_policy_status_opaque! {
    /// PowerPolicyGetStatus V1 (0x19218) opaque wire struct (0x9218 bytes).
    NV_GPU_POWER_POLICY_STATUS_V1_19218, 0x9218
}
power_policy_status_opaque! {
    /// PowerPolicyGetStatus V7 (0x74020) opaque wire struct (0x4020 bytes).
    NV_GPU_POWER_POLICY_STATUS_V7_74020, 0x4020
}
power_policy_status_opaque! {
    /// PowerPolicyGetStatus V11 (0xB00B8) opaque wire struct (0xB00B8 bytes).
    ///
    /// Legacy caller layout: header + 32-bit masks + three arrays (32 × 14184,
    /// 32 × 4100, 32 × 4104) through 0xAFF38, plus a 128-byte trailing tail.
    NV_GPU_POWER_POLICY_STATUS_V11_B00B8, 0xB00B8
}
power_policy_status_opaque! {
    /// PowerPolicyGetStatus V11 (0xB40B8) opaque wire struct (0xB40B8 bytes).
    ///
    /// The handler accepts this stamp and maps its legacy header/arrays into
    /// the canonical 0x493850 buffer; the full caller layout was not decoded,
    /// so the opaque size is pinned at the declared stamp value.
    NV_GPU_POWER_POLICY_STATUS_V11_B40B8, 0xB40B8
}
power_policy_status_opaque! {
    /// PowerPolicyGetStatus canonical V75 (0x4B3850) opaque wire struct
    /// (0x493850 bytes = 4,798,544 B handler footprint; 0x20000 below the
    /// numeric stamp 0x4B3850 = 4,929,616 B is reserved).
    NV_GPU_POWER_POLICY_STATUS_V75_4B3850, 0x493850
}

nvversion! { NV_GPU_POWER_POLICY_STATUS_V1_106E0(1) = 0x6E0 }
nvversion! { NV_GPU_POWER_POLICY_STATUS_V1_10B74(1) = 0xB74 }
nvversion! { NV_GPU_POWER_POLICY_STATUS_V1_10CB4(1) = 0xCB4 }
nvversion! { NV_GPU_POWER_POLICY_STATUS_V1_10FB4(1) = 0xFB4 }
nvversion! { NV_GPU_POWER_POLICY_STATUS_V1_11888(1) = 0x1888 }
nvversion! { NV_GPU_POWER_POLICY_STATUS_V1_143C8(1) = 0x43C8 }
nvversion! { NV_GPU_POWER_POLICY_STATUS_V1_19218(1) = 0x9218 }
nvversion! { NV_GPU_POWER_POLICY_STATUS_V7_74020(7) = 0x4020 }
nvversion! { NV_GPU_POWER_POLICY_STATUS_V11_B00B8(11) = 0xB00B8 }
nvversion! { NV_GPU_POWER_POLICY_STATUS_V11_B40B8(11) = 0xB40B8 }
nvversion! { @=NV_GPU_POWER_POLICY_STATUS NV_GPU_POWER_POLICY_STATUS_V75_4B3850(75) = 0x493850 }

// ---------------------------------------------------------------------------
// Power PMU samples (PwrChannels)
// ---------------------------------------------------------------------------

/// `NvAPI_GPU_PwrPmumonPwrChannelsGetSamples` S1 stamp 0x35258 (217,688 B
/// numeric; 1000 × 0x98 record layout spans 0x25258 B).
pub const NV_GPU_PWR_PMUMON_PWR_CHANNELS_SAMPLES_S1_STAMP: u32 = 0x0003_5258;
/// `NvAPI_GPU_PwrPmumonPwrChannelsGetSamples` S2 stamp 0x3AA18 (240,152 B).
pub const NV_GPU_PWR_PMUMON_PWR_CHANNELS_SAMPLES_S2_STAMP: u32 = 0x0003_AA18;

nvstruct! {
    /// Shared PMU sample header prefix after the +0 version dword
    /// (+0x04..+0x97: 24-byte RM header mapping plus 0x7C untouched bytes;
    /// records start at +0x98).
    pub struct NV_GPU_PWR_PMUMON_SAMPLE_PREFIX {
        pub in0: u32,
        pub in1: u32,
        pub out2: u32,
        pub count: u32,
        pub in4: u32,
        pub bool5: u32,
        pub untouched: [u8; 0x7C],
    }
}

nvstruct! {
    /// PwrChannels sample record S1 (stamp 0x35258), stride 0x98.
    pub struct NV_GPU_PWR_PMUMON_SAMPLE_S1 {
        pub raw_timestamp: u64,
        pub converted_timestamp: u64,
        pub untouched_0: [u8; 0x40],
        pub field_0x50: u32,
        pub field_0x54: u32,
        pub field_0x58: u64,
        pub field_0x60: u32,
        pub field_0x64: u32,
        pub field_0x68: u32,
        pub untouched_1: [u8; 0x2C],
    }
}

nvstruct! {
    /// PwrChannels sample record S2 (stamp 0x3AA18), stride 0xF0.
    pub struct NV_GPU_PWR_PMUMON_SAMPLE_S2 {
        pub raw_timestamp: u64,
        pub converted_timestamp: u64,
        pub untouched_0: [u8; 0x40],
        pub field_0x50: u32,
        pub field_0x54: u32,
        pub field_0x58: u32,
        pub pad_0x5c: [u8; 4],
        pub field_0x60: u64,
        pub field_0x68: u32,
        pub field_0x6c: u32,
        pub field_0x70: u32,
        pub field_0x74: u32,
        pub field_0x78: u32,
        pub field_0x7c: u32,
        pub field_0x80: u32,
        pub field_0x84: u32,
        pub field_0x88: u32,
        pub reserved_0x8c: u32,
        pub field_0x90: u32,
        pub field_0x94: u32,
        pub field_0x98: u32,
        pub reserved_0x9c: u32,
        pub field_0xa0: u64,
        pub field_0xa8: u32,
        pub field_0xac: u32,
        pub untouched_1: [u8; 0x40],
    }
}

nvstruct! {
    /// PwrPmumonPwrChannels samples S1 (0x35258) wire struct: 0x98-byte
    /// prefix + 1000 × 0x98-byte records = 0x25258 bytes. The stamp packs
    /// version 3 with the truncated low-16 size (0x35258 numeric; 217,688 B).
    pub struct NV_GPU_PWR_PMUMON_PWR_CHANNELS_SAMPLES_S1 {
        pub version: NvVersion,
        pub prefix: NV_GPU_PWR_PMUMON_SAMPLE_PREFIX,
        pub samples: [NV_GPU_PWR_PMUMON_SAMPLE_S1; 1000],
    }
}

nvstruct! {
    /// PwrPmumonPwrChannels samples S2 (0x3AA18) wire struct: 0x98-byte
    /// prefix + 1000 × 0xF0-byte records = 0x3AA18 bytes (240,152 B).
    pub struct NV_GPU_PWR_PMUMON_PWR_CHANNELS_SAMPLES_S2 {
        pub version: NvVersion,
        pub prefix: NV_GPU_PWR_PMUMON_SAMPLE_PREFIX,
        pub samples: [NV_GPU_PWR_PMUMON_SAMPLE_S2; 1000],
    }
}

nvversion! { NV_GPU_PWR_PMUMON_PWR_CHANNELS_SAMPLES_S1(3) = 0x25258 }
nvversion! { @=NV_GPU_PWR_PMUMON_PWR_CHANNELS_SAMPLES NV_GPU_PWR_PMUMON_PWR_CHANNELS_SAMPLES_S2(3) = 0x3AA18 }

// ---------------------------------------------------------------------------
// Thermal monitors / hardware-slowdown / thermal PMU / thermal policy
// ---------------------------------------------------------------------------

/// `NvAPI_GPU_ThermHwFsSlowdownAmountGet` V1 stamp (0x10030, size 0x30 = 48 B).
pub const NV_GPU_THERM_HWFS_SLOWDOWN_AMOUNT_V1_STAMP: u32 = 0x0001_0030;

nvstruct! {
    /// ThermHwFsSlowdownAmountGet V1 wire struct (0x30 bytes). Payload opaque.
    pub struct NV_GPU_THERM_HWFS_SLOWDOWN_AMOUNT_V1 {
        pub version: NvVersion,
        pub payload: [u8; 0x2C],
    }
}

nvversion! { @=NV_GPU_THERM_HWFS_SLOWDOWN_AMOUNT NV_GPU_THERM_HWFS_SLOWDOWN_AMOUNT_V1(1) = 0x30 }

/// `NvAPI_GPU_ThermMonitorsGetInfo` V1 stamp (0x1094C, size 0x94C = 2380 B).
pub const NV_GPU_THERM_MONITORS_INFO_V1_STAMP: u32 = 0x0001_094C;

nvstruct! {
    /// ThermMonitorsGetInfo V1 wire struct (0x94C bytes). Payload opaque.
    pub struct NV_GPU_THERM_MONITORS_INFO_V1 {
        pub version: NvVersion,
        pub payload: [u8; 0x948],
    }
}

nvversion! { @=NV_GPU_THERM_MONITORS_INFO NV_GPU_THERM_MONITORS_INFO_V1(1) = 0x94C }

/// `NvAPI_GPU_ThermMonitorsGetStatus` V1 stamp (0x10A48, size 0xA48 = 2632 B).
pub const NV_GPU_THERM_MONITORS_STATUS_V1_STAMP: u32 = 0x0001_0A48;

nvstruct! {
    /// ThermMonitorsGetStatus V1 wire struct (0xA48 bytes). Payload opaque.
    pub struct NV_GPU_THERM_MONITORS_STATUS_V1 {
        pub version: NvVersion,
        pub payload: [u8; 0xA44],
    }
}

nvversion! { @=NV_GPU_THERM_MONITORS_STATUS NV_GPU_THERM_MONITORS_STATUS_V1(1) = 0xA48 }

/// `NvAPI_GPU_ThermalHwFsSetInfo` V1 stamp (0x10034, size 0x34 = 52 B).
pub const NV_GPU_THERMAL_HWFS_INFO_V1_STAMP: u32 = 0x0001_0034;

nvstruct! {
    /// ThermalHwFsSetInfo V1 wire struct (0x34 bytes). Payload opaque; pairs
    /// with the `0x10034` HWFS control family.
    pub struct NV_GPU_THERMAL_HWFS_INFO_V1 {
        pub version: NvVersion,
        pub payload: [u8; 0x30],
    }
}

nvversion! { @=NV_GPU_THERMAL_HWFS_INFO NV_GPU_THERMAL_HWFS_INFO_V1(1) = 0x34 }

/// `NvAPI_GPU_ThermalPmumonThermChannelsGetSamples` V1 stamp (0x135B8,
/// size 0x35B8 = 13,752 B). Linux 580 handler `0x21e20` accepts ONLY this
/// exact stamp and rejects V3 `0x32338` with `-9`; 621.40 accepts V1 via its
/// conversion path. The unversioned alias and `Default` are pinned here.
pub const NV_GPU_THERMAL_PMUMON_THERM_CHANNELS_SAMPLES_V1_STAMP: u32 = 0x0001_35B8;
/// `NvAPI_GPU_ThermalPmumonThermChannelsGetSamples` V3 stamp 0x32338
/// (version 3 | truncated low-16 of the 0x12338-byte element layout).
/// Accepted by 621.40; Linux 580 handler `0x21e20` rejects it with `-9`.
pub const NV_GPU_THERMAL_PMUMON_THERM_CHANNELS_SAMPLES_V3_STAMP: u32 = 0x0003_2338;

nvstruct! {
    /// Thermal PMU samples V1 wire struct (0x35B8 bytes).
    ///
    /// The handler's V1 path copies the first 0x50 header bytes and maps them
    /// into the canonical 0x12338-byte V3 buffer. The 0x35B8 size is inferred
    /// from the packed low-16 value and the V3 expansion geometry (0x98 header
    /// + 50 × 0x110 records); the full V1 layout was not decoded, so the
    /// payload is opaque.
    pub struct NV_GPU_THERMAL_PMUMON_THERM_CHANNELS_SAMPLES_V1 {
        pub version: NvVersion,
        pub payload: [u8; 0x35B4],
    }
}

nvstruct! {
    /// Thermal PMU samples V3 wire struct (0x12338 bytes).
    ///
    /// 621.40 handler `0x1801EABB0` allocates/uses a 0x12338-byte canonical V3
    /// element (0x98 header + 50 × 0x5D0 records) with stamp 0x32338; +0x10 is
    /// the sample count (clamped to 50 at `0x1801EAFBB`). Payload beyond the
    /// count is opaque.
    pub struct NV_GPU_THERMAL_PMUMON_THERM_CHANNELS_SAMPLES_V3 {
        pub version: NvVersion,
        pub reserved0: [u8; 0xC],
        /// Sample count at +0x10 (handler clamps to 50).
        pub count: u32,
        pub payload: [u8; 0x12338 - 0x14],
    }
}

nvversion! { @=NV_GPU_THERMAL_PMUMON_THERM_CHANNELS_SAMPLES NV_GPU_THERMAL_PMUMON_THERM_CHANNELS_SAMPLES_V1(1) = 0x35B8 }
nvversion! { NV_GPU_THERMAL_PMUMON_THERM_CHANNELS_SAMPLES_V3(3) = 0x12338 }

impl Default for NV_GPU_THERMAL_PMUMON_THERM_CHANNELS_SAMPLES_V3 {
    fn default() -> Self {
        let mut value = Self::zeroed();
        value.version =
            NvVersion::with_version(NV_GPU_THERMAL_PMUMON_THERM_CHANNELS_SAMPLES_V3_STAMP);
        value
    }
}

/// `NvAPI_GPU_ThermalPolicyGetStatus` explicit stamps: V1 0x102D8 (728 B),
/// V2 0x202D8 (728 B), V3 0x36C90 (27,792 B).
pub const NV_GPU_THERMAL_POLICY_STATUS_V1_STAMP: u32 = 0x0001_02D8;
pub const NV_GPU_THERMAL_POLICY_STATUS_V2_STAMP: u32 = 0x0002_02D8;
pub const NV_GPU_THERMAL_POLICY_STATUS_V3_STAMP: u32 = 0x0003_6C90;
/// Low-16 wildcard: the handler also accepts ANY stamp whose low 16 bits are
/// `0x2D8` (`cmp ax, 0x2d8` at `0x1801EC9B0`).
pub const NV_GPU_THERMAL_POLICY_STATUS_WILDCARD_LOW16: u16 = 0x02D8;

nvstruct! {
    /// ThermalPolicyGetStatus V1 wire struct (0x2D8 bytes). Opaque payload.
    pub struct NV_GPU_THERMAL_POLICY_STATUS_V1 {
        pub version: NvVersion,
        pub payload: [u8; 0x2D4],
    }
}

nvstruct! {
    /// ThermalPolicyGetStatus V2 wire struct (0x2D8 bytes). Opaque payload.
    pub struct NV_GPU_THERMAL_POLICY_STATUS_V2 {
        pub version: NvVersion,
        pub payload: [u8; 0x2D4],
    }
}

nvstruct! {
    /// ThermalPolicyGetStatus V3 wire struct (0x6C90 = 27,792 bytes). Opaque.
    pub struct NV_GPU_THERMAL_POLICY_STATUS_V3 {
        pub version: NvVersion,
        pub payload: [u8; 0x6C8C],
    }
}

nvversion! { NV_GPU_THERMAL_POLICY_STATUS_V1(1) = 0x2D8 }
nvversion! { NV_GPU_THERMAL_POLICY_STATUS_V2(2) = 0x2D8 }
nvversion! { @=NV_GPU_THERMAL_POLICY_STATUS NV_GPU_THERMAL_POLICY_STATUS_V3(3) = 0x6C90 }

/// Return true when `stamp` is accepted by the 621.40 ThermalPolicyGetStatus
/// gate: the three explicit stamps or any stamp with low-16 `0x2D8`.
pub const fn thermal_policy_status_stamp_accepted(stamp: u32) -> bool {
    stamp == NV_GPU_THERMAL_POLICY_STATUS_V1_STAMP
        || stamp == NV_GPU_THERMAL_POLICY_STATUS_V2_STAMP
        || stamp == NV_GPU_THERMAL_POLICY_STATUS_V3_STAMP
        || (stamp as u16) == NV_GPU_THERMAL_POLICY_STATUS_WILDCARD_LOW16
}

// ---------------------------------------------------------------------------
// VDT
// ---------------------------------------------------------------------------

/// `NvAPI_GPU_VdtEntriesGetInfo`/`SetInfo` V1 stamp (0x11C08, size 0x1C08).
pub const NV_GPU_VDT_ENTRIES_INFO_V1_STAMP: u32 = 0x0001_1C08;

nvstruct! {
    /// VdtEntriesGetInfo/SetInfo shared V1 wire struct (0x1C08 bytes).
    /// 621.40 handlers `0x1801B9730` (Get) and `0x1801BA1A0` (Set) gate on
    /// this exact stamp; payload is opaque.
    pub struct NV_GPU_VDT_ENTRIES_INFO_V1 {
        pub version: NvVersion,
        pub payload: [u8; 0x1C04],
    }
}

nvversion! { @=NV_GPU_VDT_ENTRIES_INFO NV_GPU_VDT_ENTRIES_INFO_V1(1) = 0x1C08 }

/// `NvAPI_GPU_VdtGetInfo` V1 stamp (0x10018, size 0x18 = 24 B).
pub const NV_GPU_VDT_INFO_V1_STAMP: u32 = 0x0001_0018;

nvstruct! {
    /// VdtGetInfo V1 wire struct (0x18 bytes). Payload opaque.
    pub struct NV_GPU_VDT_INFO_V1 {
        pub version: NvVersion,
        pub payload: [u8; 0x14],
    }
}

nvversion! { @=NV_GPU_VDT_INFO NV_GPU_VDT_INFO_V1(1) = 0x18 }

// ---------------------------------------------------------------------------
// Volt PMU samples / Volt devices / Volt policies
// ---------------------------------------------------------------------------

/// `NvAPI_GPU_VoltPmumonVoltRailsGetSamples` V1 stamp (0x11E48, size 0x1E48).
pub const NV_GPU_VOLT_PMUMON_VOLT_RAILS_SAMPLES_V1_STAMP: u32 = 0x0001_1E48;

nvstruct! {
    /// VoltRails PMU sample record (stride 0x98).
    ///
    /// Field semantics/units of the trailing fields are unproven; the raw and
    /// converted timestamp pair is established by the marshal helper. Other
    /// bytes are caller-prefill preserved.
    pub struct NV_GPU_VOLT_PMUMON_SAMPLE_V1 {
        pub raw_timestamp: u64,
        pub converted_timestamp: u64,
        pub untouched_0: [u8; 0x40],
        pub field_0x50: u32,
        pub field_0x54: u32,
        pub untouched_1: [u8; 0x40],
    }
}

nvstruct! {
    /// VoltRails PMU samples V1 wire struct (0x1E48 bytes):
    /// 0x98-byte header prefix + 50 × 0x98-byte records.
    ///
    /// `version` is the exact stamp `0x11E48`; +0x10 holds the returned sample
    /// count (handler clamps to 50). Callers must zero the whole buffer and
    /// prefill the +0x18 `bool5` field with 0 or 1.
    pub struct NV_GPU_VOLT_PMUMON_VOLT_RAILS_SAMPLES_V1 {
        pub version: NvVersion,
        pub in0: u32,
        pub in1: u32,
        pub out2: u32,
        pub count: u32,
        pub in4: u32,
        pub bool5: u32,
        pub untouched: [u8; 0x7C],
        pub samples: [NV_GPU_VOLT_PMUMON_SAMPLE_V1; 50],
    }
}

nvversion! { @=NV_GPU_VOLT_PMUMON_VOLT_RAILS_SAMPLES NV_GPU_VOLT_PMUMON_VOLT_RAILS_SAMPLES_V1(1) = 0x1E48 }

/// `NvAPI_GPU_VoltVoltDevicesGetControl`/`SetControl` V1 stamp (0x10948, size
/// 0x948 = 2376 B).
pub const NV_GPU_VOLT_VOLT_DEVICES_CONTROL_V1_STAMP: u32 = 0x0001_0948;

nvstruct! {
    /// Volt devices control V1 entry (72 bytes at +0x48 + i*0x48).
    pub struct NV_GPU_VOLT_VOLT_DEVICES_CONTROL_V1_ENTRY {
        /// Inline-mapped device type code.
        pub type_code: u32,
        /// Value from the RM record +4.
        pub value: u32,
        /// Remaining 64 bytes untouched/opaque.
        pub untouched: [u8; 64],
    }
}

nvstruct! {
    /// VoltVoltDevicesGetControl/SetControl shared V1 wire struct (0x948 B):
    /// version + mask seed at +4 + 64-byte reserved header + 32 × 72-byte
    /// entries. Handlers `0x1801D0D30`/`0x1801D1990` gate on stamp 0x10948.
    pub struct NV_GPU_VOLT_VOLT_DEVICES_CONTROL_V1 {
        pub version: NvVersion,
        /// Caller input filter mask at +4; not updated by the handler.
        pub mask_seed: u32,
        pub reserved: [u8; 64],
        pub entries: [NV_GPU_VOLT_VOLT_DEVICES_CONTROL_V1_ENTRY; 32],
    }
}

nvversion! { @=NV_GPU_VOLT_VOLT_DEVICES_CONTROL NV_GPU_VOLT_VOLT_DEVICES_CONTROL_V1(1) = 0x948 }

/// `NvAPI_GPU_VoltVoltPoliciesGetControl`/`SetControl` V1 stamp (0x11248,
/// size 0x1248 = 4680 B).
pub const NV_GPU_VOLT_VOLT_POLICIES_CONTROL_V1_STAMP: u32 = 0x0001_1248;

nvstruct! {
    /// Volt policies control V1 entry (144 bytes at +0x48 + i*0x90).
    pub struct NV_GPU_VOLT_VOLT_POLICIES_CONTROL_V1_ENTRY {
        /// Encoded policy type code 0..6.
        pub type_code: u32,
        /// Field a (raw type 2/3).
        pub a: u32,
        /// Field b (raw type 2/3).
        pub b: u32,
        /// Remaining 132 bytes opaque/untouched (includes documented +0x44
        /// and +0x4C u16 fields for raw types 4/2).
        pub untouched: [u8; 132],
    }
}

nvstruct! {
    /// VoltVoltPoliciesGetControl/SetControl shared V1 wire struct (0x1248 B):
    /// version + mask seed at +4 + 64-byte reserved header + 32 × 144-byte
    /// entries. Handlers `0x1801D1F50` (Get) and `0x1801D32E0` (Set) gate on
    /// stamp 0x11248.
    pub struct NV_GPU_VOLT_VOLT_POLICIES_CONTROL_V1 {
        pub version: NvVersion,
        /// Caller input filter mask at +4; not updated.
        pub mask_seed: u32,
        pub reserved: [u8; 64],
        pub entries: [NV_GPU_VOLT_VOLT_POLICIES_CONTROL_V1_ENTRY; 32],
    }
}

nvversion! { @=NV_GPU_VOLT_VOLT_POLICIES_CONTROL NV_GPU_VOLT_VOLT_POLICIES_CONTROL_V1(1) = 0x1248 }

// ---------------------------------------------------------------------------
// Raw ABI wrappers
// ---------------------------------------------------------------------------

nvapi! {
    pub type GPU_ClientPwrPoliciesGetInfoFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_CLIENT_PWR_POLICIES_INFO) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_ClientPwrPoliciesGetInfo` (ID `0x54924bf5`; family `ClientPwr`).
    ///
    /// 621.40 QI handler `0x180240860` requires exact caller stamp `0x10728`
    /// at offset 0 (V1, 0x728 B; mismatch returns `-9`); typed buffer is
    /// [`NV_GPU_CLIENT_PWR_POLICIES_INFO`] (header proven, payload opaque).
    /// Live/RE protocol: 09-gap-fill-1 §4.1 accepted `0x10728`; live GB10
    /// status 0 empty, RM `0x2080a630`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_ClientPwrPoliciesGetInfo;
}

nvapi! {
    pub type GPU_ClientPwrPoliciesGetStatusFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_CLIENT_PWR_POLICIES_STATUS) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_ClientPwrPoliciesGetStatus` (ID `0x83bb8d0b`; family `ClientPwr`).
    ///
    /// 621.40 QI handler `0x1802411C0` requires exact caller stamp `0x10528`
    /// at offset 0 (V1, 0x528 B; mismatch returns `-9`); typed buffer is
    /// [`NV_GPU_CLIENT_PWR_POLICIES_STATUS`] (header proven, payload opaque).
    /// Live/RE protocol: 09-gap-fill-1 §4.1 accepted `0x10528`; live GB10
    /// status 0 empty, RM `0x2080a631`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_ClientPwrPoliciesGetStatus;
}

nvapi! {
    pub type GPU_ClockAdcDevicesGetControlFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_CLOCK_ADC_DEVICES_CONTROL) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_ClockAdcDevicesGetControl` (ID `0xc1ef2ca`; family `Clock`).
    ///
    /// 621.40 QI handler `0x180207070` accepts V1 `0x102F4` (0x2F4 B) or V2
    /// `0x208CC` (0x8CC B) at offset 0, rejecting others with `-9`. Typed
    /// buffer [`NV_GPU_CLOCK_ADC_DEVICES_CONTROL`] defaults to the V2 tier;
    /// payload is opaque beyond the version header.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_ClockAdcDevicesGetControl;
}

nvapi! {
    pub type GPU_ClockAdcDevicesSetControlFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_CLOCK_ADC_DEVICES_CONTROL) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_ClockAdcDevicesSetControl` (ID `0x28dca3f0`; family `Clock`).
    ///
    /// 621.40 QI handler `0x1802089F0` accepts the same V1 `0x102F4` / V2
    /// `0x208CC` gates as GetControl (rejects others with `-9`); shares
    /// [`NV_GPU_CLOCK_ADC_DEVICES_CONTROL`] (default V2, payload opaque).
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_ClockAdcDevicesSetControl;
}

nvapi! {
    pub type GPU_ClockClkDomainRpcFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_CLOCK_CLK_DOMAIN_RPC) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_ClockClkDomainRpc` (ID `0x1391cfd6`; family `Clock`).
    ///
    /// 621.40 QI handler `0x18020D3A0` requires exact stamp `0x10054` (V1,
    /// 0x54 B) at offset 0 (else `-9`); typed buffer
    /// [`NV_GPU_CLOCK_CLK_DOMAIN_RPC`] is opaque beyond the version header
    /// (observed accesses +4/+8/+0x2C/+0x40..+0x48).
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_ClockClkDomainRpc;
}

nvapi! {
    pub type GPU_ClockClkDomainsGetFreqInfoFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_CLOCK_CLK_DOMAINS_FREQ_INFO) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_ClockClkDomainsGetFreqInfo` (ID `0xd2fc1b34`; family `Clock`).
    ///
    /// 621.40 QI handler `0x18020E450` accepts V1 `0x102CC` (0x2CC B) or V2
    /// `0x20B4C` (0xB4C B) at offset 0 (else `-9`); its adapter normalizes a
    /// V1 caller into an internal V2 copy with header `0x20B4C`. Typed buffer
    /// [`NV_GPU_CLOCK_CLK_DOMAINS_FREQ_INFO`] defaults to V2; payload opaque.
    /// Live/RE protocol: 09-gap-fill-1 §4.1 accepted `0x102cc`, `0x20b4c`;
    /// live GB10 both return -1 after RM `0x20809004` rmStatus 0x3a.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_ClockClkDomainsGetFreqInfo;
}

nvapi! {
    pub type GPU_ClockClkFreqControllersGetControlFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_CLOCK_CLK_FREQ_CONTROLLERS_CONTROL) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_ClockClkFreqControllersGetControl` (ID `0xfd7c0ac3`; family `Clock`).
    ///
    /// 621.40 QI handler `0x180212AE0` requires exact stamp `0x10D48` (V1,
    /// 0xD48 B) at offset 0 (else `-9`); typed buffer
    /// [`NV_GPU_CLOCK_CLK_FREQ_CONTROLLERS_CONTROL`], payload opaque.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_ClockClkFreqControllersGetControl;
}

nvapi! {
    pub type GPU_ClockClkFreqControllersSetControlFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_CLOCK_CLK_FREQ_CONTROLLERS_CONTROL) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_ClockClkFreqControllersSetControl` (ID `0xd9be5bf9`; family `Clock`).
    ///
    /// 621.40 QI handler `0x1802130C0` requires exact stamp `0x10D48` at
    /// offset 0 (else `-9`); shares [`NV_GPU_CLOCK_CLK_FREQ_CONTROLLERS_CONTROL`]
    /// with GetControl (payload opaque).
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_ClockClkFreqControllersSetControl;
}

nvapi! {
    pub type GPU_ClockClkProgsGetControlFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_CLOCK_CLK_PROGS_CONTROL) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_ClockClkProgsGetControl` (ID `0xb135da0c`; family `Clock`).
    ///
    /// 621.40 QI handler `0x180213DD0` accepts V1 `0x16004` (0x6004 B) or V3
    /// `0x32340` (version 3 with truncated low-16 for the 0x12340-byte V3
    /// element layout); adapter `0x1801FE1E0` normalizes V1 to V3 and
    /// allocates 0x12340-byte elements. Typed buffer
    /// [`NV_GPU_CLOCK_CLK_PROGS_CONTROL`] defaults to V3; payload opaque.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_ClockClkProgsGetControl;
}

nvapi! {
    pub type GPU_ClockClkProgsGetStatusFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_CLOCK_CLK_PROGS_STATUS) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_ClockClkProgsGetStatus` (ID `0xfbffaf22`; family `Clock`).
    ///
    /// 621.40 QI handler `0x180215310` requires exact stamp `0x183E0` (V1,
    /// 0x83E0 B) at offset 0 (else `-9`); typed buffer
    /// [`NV_GPU_CLOCK_CLK_PROGS_STATUS`] has observed accesses at +4/+0x10/+0x64
    /// and an opaque remainder.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_ClockClkProgsGetStatus;
}

nvapi! {
    pub type GPU_ClockClkProgsSetControlFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_CLOCK_CLK_PROGS_CONTROL) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_ClockClkProgsSetControl` (ID `0x95f78b36`; family `Clock`).
    ///
    /// 621.40 QI handler `0x1802158E0` accepts V1 `0x16004` / V3 `0x32340`
    /// through adapter `0x1801FE1E0` (same 0x12340-byte V3 path as GetControl);
    /// shares [`NV_GPU_CLOCK_CLK_PROGS_CONTROL`] (default V3, payload opaque).
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_ClockClkProgsSetControl;
}

nvapi! {
    pub type GPU_ClockClkPropRegimesSetControlFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_CLOCK_CLK_PROP_REGIMES_CONTROL) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_ClockClkPropRegimesSetControl` (ID `0x6bd3bb9e`; family `Clock`).
    ///
    /// 621.40 QI handler `0x180217120` requires exact stamp `0x12148` at
    /// offset 0 (else `-9`). Reuses the existing typed
    /// [`NV_GPU_CLOCK_CLK_PROP_REGIMES_CONTROL`] wire struct (V1, 0x2148 B,
    /// default stamp `0x12148`) shared with the GetControl sibling.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_ClockClkPropRegimesSetControl;
}

nvapi! {
    pub type GPU_ClockClkPropTopsGetControlFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_CLOCK_CLK_PROP_TOPS_CONTROL) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_ClockClkPropTopsGetControl` (ID `0x725a4552`; family `Clock`).
    ///
    /// 621.40 QI handler `0x180218CB0` requires exact stamp `0x120CC` (V1,
    /// 0x20CC B) at offset 0 (else `-9`); typed buffer
    /// [`NV_GPU_CLOCK_CLK_PROP_TOPS_CONTROL`] shares layout with GetStatus/
    /// SetControl, payload opaque beyond observed +0/+4/+8 accesses.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_ClockClkPropTopsGetControl;
}

nvapi! {
    pub type GPU_ClockClkPropTopsGetStatusFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_CLOCK_CLK_PROP_TOPS_CONTROL) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_ClockClkPropTopsGetStatus` (ID `0x2a299aeb`; family `Clock`).
    ///
    /// 621.40 QI handler `0x180219A90` requires exact stamp `0x120CC` at
    /// offset 0 (else `-9`); shares `NV_GPU_CLOCK_CLK_PROP_TOPS_CONTROL`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_ClockClkPropTopsGetStatus;
}

nvapi! {
    pub type GPU_ClockClkPropTopsSetControlFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_CLOCK_CLK_PROP_TOPS_CONTROL) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_ClockClkPropTopsSetControl` (ID `0x56981468`; family `Clock`).
    ///
    /// 621.40 QI handler `0x18021A0F0` requires exact stamp `0x120CC` at
    /// offset 0 (else `-9`); shares `NV_GPU_CLOCK_CLK_PROP_TOPS_CONTROL`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_ClockClkPropTopsSetControl;
}

nvapi! {
    pub type GPU_ClockClkVfRelsGetStatusFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_CLOCK_CLK_VF_RELS_STATUS) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_ClockClkVfRelsGetStatus` (ID `0xe51c215a`; family `Clock`).
    ///
    /// 621.40 QI handler `0x18021E7C0` requires exact stamp `0x1081C` (V1,
    /// 0x81C B) at offset 0 (else `-9`); typed buffer
    /// [`NV_GPU_CLOCK_CLK_VF_RELS_STATUS`] is opaque beyond observed +0..+0x10
    /// accesses.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_ClockClkVfRelsGetStatus;
}

nvapi! {
    pub type GPU_ClockClkVfRelsSetControlFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_CLOCK_CLK_VF_RELS_CONTROL) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_ClockClkVfRelsSetControl` (ID `0x6e6884c`; family `Clock`).
    ///
    /// 621.40 QI handler `0x18021EDB0` gates on the full-size magic `0x5E33C`
    /// (385,852 B, not a packed `NvVersion` stamp) at offset 0 (else `-9`);
    /// +4 is a caller mask seed and +0x10 is also accessed. Typed buffer
    /// [`NV_GPU_CLOCK_CLK_VF_RELS_CONTROL`] (version/magic u32 at +0, mask at
    /// +4, opaque remainder; sibling raw GetControl probe in `gpu/clock.rs`
    /// documents the same magic).
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_ClockClkVfRelsSetControl;
}

nvapi! {
    pub type GPU_ClockNafllDevicesGetControlFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_CLOCK_NAFLL_DEVICES_CONTROL) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_ClockNafllDevicesGetControl` (ID `0x811819d7`; family `Clock`).
    ///
    /// 621.40 QI handler `0x1802234D0` accepts V1 `0x10458` (0x458 B) or V2
    /// `0x20D48` (0xD48 B) at offset 0 (else `-9`); typed buffer
    /// [`NV_GPU_CLOCK_NAFLL_DEVICES_CONTROL`] defaults to V2, payload opaque.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_ClockNafllDevicesGetControl;
}

nvapi! {
    pub type GPU_ClockNafllDevicesSetControlFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_CLOCK_NAFLL_DEVICES_CONTROL) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_ClockNafllDevicesSetControl` (ID `0xa5da48ed`; family `Clock`).
    ///
    /// 621.40 QI handler `0x180225400` accepts V1 `0x10458` / V2 `0x20D48`
    /// (else `-9`); shares [`NV_GPU_CLOCK_NAFLL_DEVICES_CONTROL`].
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_ClockNafllDevicesSetControl;
}

nvapi! {
    pub type GPU_ClockPmumonClkDomainsGetSamplesFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_CLOCK_PMUMON_CLK_DOMAINS_SAMPLES) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_ClockPmumonClkDomainsGetSamples` (ID `0x7c955ac0`; family `Clock`).
    ///
    /// 621.40 QI handler `0x180225DA0` requires exact stamp `0x11E48` (V1,
    /// 0x1E48 B) at offset 0 (else `-9`); +0x10 is the sample count clamped to
    /// <= 0x32. Typed buffer [`NV_GPU_CLOCK_PMUMON_CLK_DOMAINS_SAMPLES`] models
    /// the count field; remainder opaque.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_ClockPmumonClkDomainsGetSamples;
}

nvapi! {
    pub type GPU_PowerDeviceGetInfoFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_POWER_DEVICE_INFO) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_PowerDeviceGetInfo` (ID `0xdb9ed906`; family `Power`).
    ///
    /// 621.40 QI handler `0x180256A70` accepts exact stamps `0x10048`
    /// (72 B), `0x10AA8` (2,728 B), `0x30DA8` (3,496 B), `0x44FA8` (20,392 B)
    /// and canonical `0x704A8` (numeric 459,944 B; handler footprint
    /// 0x204A8 = 132,264 B: 0x28 header + 32 × 0x1024 records). Typed tiers
    /// `NV_GPU_POWER_DEVICE_INFO_V1_10048` .. `_V7_704A8` model each layout;
    /// [`NV_GPU_POWER_DEVICE_INFO`] aliases the canonical V7 tier. Allocate a
    /// zeroed buffer of at least the numeric stamp size (never only
    /// `stamp & 0xffff`). Live/RE protocol: 09-gap-fill-1 §4.1 recorded Linux
    /// GB10 live `0x704a8` status 0 (`+4=1,+0x28=25`).
    ///
    /// Reference comments:
    /// `NvAPI_GPU_PowerDeviceGetInfo` — GPUHandle::queryPowerDevice - GetPowerSensorInfo (power-rail topology descriptor, 32-ch INA/Internal/OVR-M)
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_PowerDeviceGetInfo;
}

nvapi! {
    pub type GPU_PowerDeviceGetStatusFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_POWER_DEVICE_STATUS) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_PowerDeviceGetStatus` (ID `0x1b4ff3df`; family `Power`).
    ///
    /// 621.40 QI handler `0x18025D3A0` accepts exact stamps `0x10188` (392 B),
    /// `0x24128` (16,680 B), `0x38528` (99,624 B), `0x5B528` (111,912 B) and
    /// canonical `0x73628` (numeric 472,616 B; handler footprint 0x23628 =
    /// 144,936 B: 0x28 header + 32 × 0x11B0 records). Typed tiers
    /// `NV_GPU_POWER_DEVICE_STATUS_V1_10188` .. `_V7_73628` model each layout;
    /// [`NV_GPU_POWER_DEVICE_STATUS`] aliases canonical V7. The old
    /// "v7/13864 B" note described only `stamp & 0xffff`, not a safe
    /// allocation size; allocate zeroed stamp-sized (or >= footprint) memory.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_PowerDeviceGetStatus;
}

nvapi! {
    pub type GPU_PowerEquationGetInfoFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_POWER_EQUATION_INFO) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_PowerEquationGetInfo` (ID `0xd1f035d`; family `Power`).
    ///
    /// 621.40 QI handler `0x18025E310` requires exact stamp `0x106A4` (V1,
    /// 0x6A4 = 1700 B) at offset 0 (else `-9`); typed buffer
    /// [`NV_GPU_POWER_EQUATION_INFO`], payload opaque.
    /// Live/RE protocol: 09-gap-fill-1 §4.1 accepted `0x106a4` (1700 B); live
    /// GB10 status 0, RM `0x2080a616`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_PowerEquationGetInfo;
}

nvapi! {
    pub type GPU_PowerLeakageGetInfoFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_POWER_LEAKAGE_INFO) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_PowerLeakageGetInfo` (ID `0xd6b6d3e4`; family `Power`).
    ///
    /// 621.40 QI handler `0x18025EAD0` accepts exact stamps `0x10104`
    /// (0x104 B) or `0x10724` (0x724 B) at offset 0 (else `-9`); typed tiers
    /// `NV_GPU_POWER_LEAKAGE_INFO_V1_10104` / `_V1_10724`, with
    /// [`NV_GPU_POWER_LEAKAGE_INFO`] defaulting to `0x10724`.
    /// Live/RE protocol: 09-gap-fill-1 §4.1 accepted `0x10104`, `0x10724`;
    /// live GB10 `0x10724` status 0, RM `0x2080a616`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_PowerLeakageGetInfo;
}

nvapi! {
    pub type GPU_PowerPolicyGetStatusFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_POWER_POLICY_STATUS) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_PowerPolicyGetStatus` (ID `0x31b7a4cd`; family `Power`).
    ///
    /// 621.40 QI handler `0x180265100` accepts the 11 exact stamps
    /// `0x143C8`, `0x106E0`, `0x10B74`, `0x10CB4`, `0x10FB4`, `0x11888`,
    /// `0x19218`, `0x74020`, `0xB00B8`, `0xB40B8`, `0x4B3850` (else `-9`).
    /// Typed structs model each tier; [`NV_GPU_POWER_POLICY_STATUS`] aliases
    /// canonical V75 `0x4B3850` (0x493850 B handler footprint; numeric stamp
    /// 4,929,616 B allocates 0x20000 extra reserved). Legacy layouts are
    /// opaque/packed; allocate a zeroed stamp-sized buffer. Raw-only.
    ///
    /// Reference comments:
    /// `NvAPI_GPU_PowerPolicyGetStatus` — GPUHandle::pollPowerPolicy - ClientPowerPoliciesGetStatus (power policy status)
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_PowerPolicyGetStatus;
}

nvapi! {
    pub type GPU_PwrPmumonPwrChannelsGetSamplesFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_PWR_PMUMON_PWR_CHANNELS_SAMPLES) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_PwrPmumonPwrChannelsGetSamples` (ID `0x16d63ee2`; family `GPU`).
    ///
    /// 621.40 QI handler `0x180269270` accepts exact stamps `0x35258`
    /// (S1: 0x98 prefix + 1000 × 0x98 records = 0x25258 B; numeric stamp
    /// 217,688 B) or `0x3AA18` (S2: 0x98 + 1000 × 0xF0 = 0x3AA18 B; 240,152 B),
    /// else `-9`. Typed tiers are
    /// `NV_GPU_PWR_PMUMON_PWR_CHANNELS_SAMPLES_S1` / `_S2`, with
    /// [`NV_GPU_PWR_PMUMON_PWR_CHANNELS_SAMPLES`] defaulting to S2. Run
    /// `+0x18` must be 0 or 1; count at +0x10 is RM-filled and clamped to 1000.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_PwrPmumonPwrChannelsGetSamples;
}

nvapi! {
    pub type GPU_ThermHwFsSlowdownAmountGetFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_THERM_HWFS_SLOWDOWN_AMOUNT) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_ThermHwFsSlowdownAmountGet` (ID `0x661aa3af`; family `Therm`).
    ///
    /// 621.40 QI handler `0x1801E84E0` requires exact stamp `0x10030` (V1,
    /// 0x30 = 48 B) at offset 0 (else `-9`); typed buffer
    /// [`NV_GPU_THERM_HWFS_SLOWDOWN_AMOUNT`], payload opaque.
    ///
    /// Reference comments:
    /// `NvAPI_GPU_ThermHwFsSlowdownAmountGet` — GPUHandle::pollSlowdown - slowdown amount read
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_ThermHwFsSlowdownAmountGet;
}

nvapi! {
    pub type GPU_ThermMonitorsGetInfoFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_THERM_MONITORS_INFO) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_ThermMonitorsGetInfo` (ID `0xb2c9d666`; family `Therm`).
    ///
    /// 621.40 QI handler `0x1801E8AC0` requires exact stamp `0x1094C` (V1,
    /// 0x94C B) at offset 0 (else `-9`); typed buffer
    /// [`NV_GPU_THERM_MONITORS_INFO`], payload opaque.
    /// Live/RE protocol: 09-gap-fill-1 §4.1 accepted `0x1094c`; live GB10
    /// status 0, RM `0x20808543`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_ThermMonitorsGetInfo;
}

nvapi! {
    pub type GPU_ThermMonitorsGetStatusFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_THERM_MONITORS_STATUS) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_ThermMonitorsGetStatus` (ID `0x4b4bd039`; family `Therm`).
    ///
    /// 621.40 QI handler `0x1801E8FB0` requires exact stamp `0x10A48` (V1,
    /// 0xA48 B) at offset 0 (else `-9`); typed buffer
    /// [`NV_GPU_THERM_MONITORS_STATUS`], payload opaque.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_ThermMonitorsGetStatus;
}

nvapi! {
    pub type GPU_ThermalHwFsSetInfoFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_THERMAL_HWFS_INFO) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_ThermalHwFsSetInfo` (ID `0xcbc9361b`; family `Thermal`).
    ///
    /// 621.40 QI handler `0x1801EA110` requires exact stamp `0x10034` (V1,
    /// 0x34 = 52 B) at offset 0 (else `-9`); typed buffer
    /// [`NV_GPU_THERMAL_HWFS_INFO`], payload opaque.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_ThermalHwFsSetInfo;
}

nvapi! {
    pub type GPU_ThermalPmumonThermChannelsGetSamplesFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_THERMAL_PMUMON_THERM_CHANNELS_SAMPLES) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_ThermalPmumonThermChannelsGetSamples` (ID `0xa7f97cf3`; family `Thermal`).
    ///
    /// 621.40 QI handler `0x1801EABB0` accepts V1 `0x135B8` (0x35B8 B) or V3
    /// `0x32338` (version 3 with truncated low-16 for the 0x12338-byte
    /// canonical element layout), else `-9`. The V1 path maps caller header
    /// bytes into a 0x12338-byte V3 buffer; V3 `+0x10` is the sample count
    /// clamped to 50. Linux 580 handler `0x21e20` accepts ONLY exact V1
    /// `0x135b8` and rejects V3 `0x32338` with `-9` (621.40 accepts V1 via
    /// its conversion path). Typed tiers are
    /// `NV_GPU_THERMAL_PMUMON_THERM_CHANNELS_SAMPLES_V1` / `_V3`, with
    /// [`NV_GPU_THERMAL_PMUMON_THERM_CHANNELS_SAMPLES`] defaulting to V1 so
    /// the same call works on both documented drivers.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_ThermalPmumonThermChannelsGetSamples;
}

nvapi! {
    pub type GPU_ThermalPolicyGetStatusFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_THERMAL_POLICY_STATUS) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_ThermalPolicyGetStatus` (ID `0x1b4f669b`; family `Thermal`).
    ///
    /// 621.40 QI handler `0x1801EC800` accepts explicit stamps `0x102D8`
    /// (V1, 0x2D8 B), `0x202D8` (V2, 0x2D8 B), and `0x36C90` (V3, 0x6C90 =
    /// 27,792 B), AND wildcard-accepts any stamp whose low 16 bits are `0x2D8`
    /// (`cmp ax, 0x2d8` at `0x1801EC9B0`); misses return `-9`. Typed tiers are
    /// `NV_GPU_THERMAL_POLICY_STATUS_V1/V2/V3`, with
    /// [`NV_GPU_THERMAL_POLICY_STATUS`] defaulting to V3 (payload opaque).
    /// Live/RE protocol: 09-gap-fill-1 §4.1 accepted `0x36c90` (27792 B);
    /// live GB10 status 0 data, RM `0x2080852b`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_ThermalPolicyGetStatus;
}

nvapi! {
    pub type GPU_VdtEntriesGetInfoFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_VDT_ENTRIES_INFO) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_VdtEntriesGetInfo` (ID `0xf4233ac1`; family `GPU`).
    ///
    /// 621.40 QI handler `0x1801B9730` requires exact stamp `0x11C08` (V1,
    /// 0x1C08 B) at offset 0 (else `-9`); typed buffer
    /// [`NV_GPU_VDT_ENTRIES_INFO`], payload opaque.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_VdtEntriesGetInfo;
}

nvapi! {
    pub type GPU_VdtEntriesSetInfoFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_VDT_ENTRIES_INFO) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_VdtEntriesSetInfo` (ID `0x2bcd70fe`; family `GPU`).
    ///
    /// 621.40 QI handler `0x1801BA1A0` requires exact stamp `0x11C08` at
    /// offset 0 (else `-9`); shares [`NV_GPU_VDT_ENTRIES_INFO`] with GetInfo
    /// (payload opaque).
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_VdtEntriesSetInfo;
}

nvapi! {
    pub type GPU_VdtGetInfoFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_VDT_INFO) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_VdtGetInfo` (ID `0x11a04cb1`; family `GPU`).
    ///
    /// 621.40 QI handler `0x1801BA7D0` requires exact stamp `0x10018` (V1,
    /// 0x18 = 24 B) at offset 0 (else `-9`); typed buffer
    /// [`NV_GPU_VDT_INFO`], payload opaque.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_VdtGetInfo;
}

nvapi! {
    pub type GPU_VoltPmumonVoltRailsGetSamplesFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_VOLT_PMUMON_VOLT_RAILS_SAMPLES) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_VoltPmumonVoltRailsGetSamples` (ID `0x54f67bbf`; family `Volt`).
    ///
    /// 621.40 QI handler `0x1801CE380` requires exact stamp `0x11E48` (V1,
    /// 0x1E48 B) at offset 0 (else `-9`); typed buffer
    /// [`NV_GPU_VOLT_PMUMON_VOLT_RAILS_SAMPLES`] models the 0x98-byte prefix +
    /// 50 × 0x98-byte sample records. Caller must zero the buffer and prefill
    /// +0x18 (`bool5`) with 0 or 1; +0x10 count is RM-filled and clamped to 50.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_VoltPmumonVoltRailsGetSamples;
}

nvapi! {
    pub type GPU_VoltVoltDevicesGetControlFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_VOLT_VOLT_DEVICES_CONTROL) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_VoltVoltDevicesGetControl` (ID `0x2533065`; family `Volt`).
    ///
    /// 621.40 QI handler `0x1801D0D30` requires exact stamp `0x10948` (V1,
    /// 0x948 = 2376 B) at offset 0 (else `-9`); typed buffer
    /// [`NV_GPU_VOLT_VOLT_DEVICES_CONTROL`] models version + mask seed + 32
    /// × 72-byte entries.
    /// Live/RE protocol: 09-gap-fill-1 §4.1 accepted `0x10948`; live GB10
    /// mask1 status 0, RM `0x2080b207`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_VoltVoltDevicesGetControl;
}

nvapi! {
    pub type GPU_VoltVoltDevicesSetControlFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_VOLT_VOLT_DEVICES_CONTROL) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_VoltVoltDevicesSetControl` (ID `0x2691615f`; family `Volt`).
    ///
    /// 621.40 QI handler `0x1801D1990` requires exact stamp `0x10948` at
    /// offset 0 (else `-9`); shares [`NV_GPU_VOLT_VOLT_DEVICES_CONTROL`] with
    /// GetControl.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_VoltVoltDevicesSetControl;
}

nvapi! {
    pub type GPU_VoltVoltPoliciesGetControlFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_VOLT_VOLT_POLICIES_CONTROL) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_VoltVoltPoliciesGetControl` (ID `0x33d32759`; family `Volt`).
    ///
    /// 621.40 QI handler `0x1801D1F50` requires exact stamp `0x11248` (V1,
    /// 0x1248 = 4680 B) at offset 0 (else `-9`); typed buffer
    /// [`NV_GPU_VOLT_VOLT_POLICIES_CONTROL`] models version + mask seed + 32
    /// × 144-byte entries.
    /// Live/RE protocol: 09-gap-fill-1 §4.1 accepted `0x11248` (4680 B); live
    /// GB10 requires mask seed 1 (mask 3/0xffffffff fails), RM `0x2080b211`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_VoltVoltPoliciesGetControl;
}

nvapi! {
    pub type GPU_VoltVoltPoliciesSetControlFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pParams: *mut NV_GPU_VOLT_VOLT_POLICIES_CONTROL) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_VoltVoltPoliciesSetControl` (ID `0x17117663`; family `Volt`).
    ///
    /// 621.40 QI handler `0x1801D32E0` requires exact stamp `0x11248` at
    /// offset 0 (else `-9`); shares [`NV_GPU_VOLT_VOLT_POLICIES_CONTROL`] with
    /// GetControl.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` (when present) is a valid handle, every pointer is valid
    /// for the handler's expected versioned struct, and the handler accepts the
    /// supplied stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_VoltVoltPoliciesSetControl;
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::{offset_of, size_of};

    macro_rules! assert_versioned_tier {
        ($ty:ty, $ver:expr, $size:expr, $stamp:expr) => {{
            assert_eq!(size_of::<$ty>(), $size);
            assert_eq!(
                <$ty as crate::nvapi::StructVersion<$ver>>::NVAPI_VERSION.data,
                $stamp
            );
        }};
    }

    macro_rules! assert_default_stamp {
        ($ty:ty, $stamp:expr) => {{
            assert_eq!(
                <$ty as crate::nvapi::StructVersion>::NVAPI_VERSION.data,
                $stamp
            );
        }};
    }

    macro_rules! assert_fn_sig {
        ($alias:ty, $ptr:ty) => {{
            extern "C" fn dummy(_h: NvPhysicalGpuHandle, _p: *mut $ptr) -> NvAPI_Status {
                0
            }
            let f: $alias = dummy;
            let _: extern "C" fn(NvPhysicalGpuHandle, *mut $ptr) -> NvAPI_Status = f;
        }};
    }

    #[test]
    fn stamp_constants_match_audit_literals() {
        assert_eq!(NV_GPU_CLIENT_PWR_POLICIES_INFO_V1_STAMP, 0x10728);
        assert_eq!(NV_GPU_CLIENT_PWR_POLICIES_STATUS_V1_STAMP, 0x10528);
        assert_eq!(NV_GPU_CLOCK_ADC_DEVICES_CONTROL_V1_STAMP, 0x102F4);
        assert_eq!(NV_GPU_CLOCK_ADC_DEVICES_CONTROL_V2_STAMP, 0x208CC);
        assert_eq!(NV_GPU_CLOCK_CLK_DOMAIN_RPC_V1_STAMP, 0x10054);
        assert_eq!(NV_GPU_CLOCK_CLK_DOMAINS_FREQ_INFO_V1_STAMP, 0x102CC);
        assert_eq!(NV_GPU_CLOCK_CLK_DOMAINS_FREQ_INFO_V2_STAMP, 0x20B4C);
        assert_eq!(NV_GPU_CLOCK_CLK_FREQ_CONTROLLERS_CONTROL_V1_STAMP, 0x10D48);
        assert_eq!(NV_GPU_CLOCK_CLK_PROGS_CONTROL_V1_STAMP, 0x16004);
        assert_eq!(NV_GPU_CLOCK_CLK_PROGS_CONTROL_V3_STAMP, 0x32340);
        assert_eq!(NV_GPU_CLOCK_CLK_PROGS_STATUS_V1_STAMP, 0x183E0);
        assert_eq!(NV_GPU_CLOCK_CLK_PROP_REGIMES_CONTROL_V1_STAMP, 0x12148);
        assert_eq!(NV_GPU_CLOCK_CLK_PROP_TOPS_CONTROL_V1_STAMP, 0x120CC);
        assert_eq!(NV_GPU_CLOCK_CLK_VF_RELS_STATUS_V1_STAMP, 0x1081C);
        assert_eq!(NV_GPU_CLOCK_CLK_VF_RELS_CONTROL_MAGIC, 0x5E33C);
        assert_eq!(NV_GPU_CLOCK_NAFLL_DEVICES_CONTROL_V1_STAMP, 0x10458);
        assert_eq!(NV_GPU_CLOCK_NAFLL_DEVICES_CONTROL_V2_STAMP, 0x20D48);
        assert_eq!(NV_GPU_CLOCK_PMUMON_CLK_DOMAINS_SAMPLES_V1_STAMP, 0x11E48);
        assert_eq!(NV_GPU_POWER_DEVICE_INFO_V1_10048_STAMP, 0x10048);
        assert_eq!(NV_GPU_POWER_DEVICE_INFO_V1_10AA8_STAMP, 0x10AA8);
        assert_eq!(NV_GPU_POWER_DEVICE_INFO_V3_30DA8_STAMP, 0x30DA8);
        assert_eq!(NV_GPU_POWER_DEVICE_INFO_V4_44FA8_STAMP, 0x44FA8);
        assert_eq!(NV_GPU_POWER_DEVICE_INFO_V7_704A8_STAMP, 0x704A8);
        assert_eq!(NV_GPU_POWER_DEVICE_STATUS_V1_10188_STAMP, 0x10188);
        assert_eq!(NV_GPU_POWER_DEVICE_STATUS_V2_24128_STAMP, 0x24128);
        assert_eq!(NV_GPU_POWER_DEVICE_STATUS_V3_38528_STAMP, 0x38528);
        assert_eq!(NV_GPU_POWER_DEVICE_STATUS_V5_5B528_STAMP, 0x5B528);
        assert_eq!(NV_GPU_POWER_DEVICE_STATUS_V7_73628_STAMP, 0x73628);
        assert_eq!(NV_GPU_POWER_EQUATION_INFO_V1_STAMP, 0x106A4);
        assert_eq!(NV_GPU_POWER_LEAKAGE_INFO_V1_10104_STAMP, 0x10104);
        assert_eq!(NV_GPU_POWER_LEAKAGE_INFO_V1_10724_STAMP, 0x10724);
        assert_eq!(NV_GPU_POWER_POLICY_STATUS_V1_106E0_STAMP, 0x106E0);
        assert_eq!(NV_GPU_POWER_POLICY_STATUS_V1_10B74_STAMP, 0x10B74);
        assert_eq!(NV_GPU_POWER_POLICY_STATUS_V1_10CB4_STAMP, 0x10CB4);
        assert_eq!(NV_GPU_POWER_POLICY_STATUS_V1_10FB4_STAMP, 0x10FB4);
        assert_eq!(NV_GPU_POWER_POLICY_STATUS_V1_11888_STAMP, 0x11888);
        assert_eq!(NV_GPU_POWER_POLICY_STATUS_V1_143C8_STAMP, 0x143C8);
        assert_eq!(NV_GPU_POWER_POLICY_STATUS_V1_19218_STAMP, 0x19218);
        assert_eq!(NV_GPU_POWER_POLICY_STATUS_V7_74020_STAMP, 0x74020);
        assert_eq!(NV_GPU_POWER_POLICY_STATUS_V11_B00B8_STAMP, 0xB00B8);
        assert_eq!(NV_GPU_POWER_POLICY_STATUS_V11_B40B8_STAMP, 0xB40B8);
        assert_eq!(NV_GPU_POWER_POLICY_STATUS_V75_4B3850_STAMP, 0x4B3850);
        assert_eq!(NV_GPU_PWR_PMUMON_PWR_CHANNELS_SAMPLES_S1_STAMP, 0x35258);
        assert_eq!(NV_GPU_PWR_PMUMON_PWR_CHANNELS_SAMPLES_S2_STAMP, 0x3AA18);
        assert_eq!(NV_GPU_THERM_HWFS_SLOWDOWN_AMOUNT_V1_STAMP, 0x10030);
        assert_eq!(NV_GPU_THERM_MONITORS_INFO_V1_STAMP, 0x1094C);
        assert_eq!(NV_GPU_THERM_MONITORS_STATUS_V1_STAMP, 0x10A48);
        assert_eq!(NV_GPU_THERMAL_HWFS_INFO_V1_STAMP, 0x10034);
        assert_eq!(
            NV_GPU_THERMAL_PMUMON_THERM_CHANNELS_SAMPLES_V1_STAMP,
            0x135B8
        );
        assert_eq!(
            NV_GPU_THERMAL_PMUMON_THERM_CHANNELS_SAMPLES_V3_STAMP,
            0x32338
        );
        assert_eq!(NV_GPU_THERMAL_POLICY_STATUS_V1_STAMP, 0x102D8);
        assert_eq!(NV_GPU_THERMAL_POLICY_STATUS_V2_STAMP, 0x202D8);
        assert_eq!(NV_GPU_THERMAL_POLICY_STATUS_V3_STAMP, 0x36C90);
        assert_eq!(NV_GPU_VDT_ENTRIES_INFO_V1_STAMP, 0x11C08);
        assert_eq!(NV_GPU_VDT_INFO_V1_STAMP, 0x10018);
        assert_eq!(NV_GPU_VOLT_PMUMON_VOLT_RAILS_SAMPLES_V1_STAMP, 0x11E48);
        assert_eq!(NV_GPU_VOLT_VOLT_DEVICES_CONTROL_V1_STAMP, 0x10948);
        assert_eq!(NV_GPU_VOLT_VOLT_POLICIES_CONTROL_V1_STAMP, 0x11248);
    }

    #[test]
    fn clock_power_wire_sizes_and_stamps() {
        assert_versioned_tier!(
            NV_GPU_CLIENT_PWR_POLICIES_INFO_V1,
            1,
            0x728,
            NV_GPU_CLIENT_PWR_POLICIES_INFO_V1_STAMP
        );
        assert_default_stamp!(
            NV_GPU_CLIENT_PWR_POLICIES_INFO,
            NV_GPU_CLIENT_PWR_POLICIES_INFO_V1_STAMP
        );
        assert_eq!(
            NV_GPU_CLIENT_PWR_POLICIES_INFO::default().version.data,
            0x10728
        );

        assert_versioned_tier!(
            NV_GPU_CLIENT_PWR_POLICIES_STATUS_V1,
            1,
            0x528,
            NV_GPU_CLIENT_PWR_POLICIES_STATUS_V1_STAMP
        );
        assert_default_stamp!(
            NV_GPU_CLIENT_PWR_POLICIES_STATUS,
            NV_GPU_CLIENT_PWR_POLICIES_STATUS_V1_STAMP
        );

        assert_versioned_tier!(
            NV_GPU_CLOCK_ADC_DEVICES_CONTROL_V1,
            1,
            0x2F4,
            NV_GPU_CLOCK_ADC_DEVICES_CONTROL_V1_STAMP
        );
        assert_versioned_tier!(
            NV_GPU_CLOCK_ADC_DEVICES_CONTROL_V2,
            2,
            0x8CC,
            NV_GPU_CLOCK_ADC_DEVICES_CONTROL_V2_STAMP
        );
        assert_default_stamp!(
            NV_GPU_CLOCK_ADC_DEVICES_CONTROL,
            NV_GPU_CLOCK_ADC_DEVICES_CONTROL_V2_STAMP
        );

        assert_versioned_tier!(
            NV_GPU_CLOCK_CLK_DOMAIN_RPC_V1,
            1,
            0x54,
            NV_GPU_CLOCK_CLK_DOMAIN_RPC_V1_STAMP
        );
        assert_default_stamp!(NV_GPU_CLOCK_CLK_DOMAIN_RPC, 0x10054);

        assert_versioned_tier!(
            NV_GPU_CLOCK_CLK_DOMAINS_FREQ_INFO_V1,
            1,
            0x2CC,
            NV_GPU_CLOCK_CLK_DOMAINS_FREQ_INFO_V1_STAMP
        );
        assert_versioned_tier!(
            NV_GPU_CLOCK_CLK_DOMAINS_FREQ_INFO_V2,
            2,
            0xB4C,
            NV_GPU_CLOCK_CLK_DOMAINS_FREQ_INFO_V2_STAMP
        );
        assert_default_stamp!(
            NV_GPU_CLOCK_CLK_DOMAINS_FREQ_INFO,
            NV_GPU_CLOCK_CLK_DOMAINS_FREQ_INFO_V2_STAMP
        );

        assert_versioned_tier!(
            NV_GPU_CLOCK_CLK_FREQ_CONTROLLERS_CONTROL_V1,
            1,
            0xD48,
            NV_GPU_CLOCK_CLK_FREQ_CONTROLLERS_CONTROL_V1_STAMP
        );
        assert_default_stamp!(
            NV_GPU_CLOCK_CLK_FREQ_CONTROLLERS_CONTROL,
            NV_GPU_CLOCK_CLK_FREQ_CONTROLLERS_CONTROL_V1_STAMP
        );

        assert_versioned_tier!(
            NV_GPU_CLOCK_CLK_PROGS_CONTROL_V1,
            1,
            0x6004,
            NV_GPU_CLOCK_CLK_PROGS_CONTROL_V1_STAMP
        );
        assert_versioned_tier!(
            NV_GPU_CLOCK_CLK_PROGS_CONTROL_V3,
            3,
            0x12340,
            NV_GPU_CLOCK_CLK_PROGS_CONTROL_V3_STAMP
        );
        assert_default_stamp!(
            NV_GPU_CLOCK_CLK_PROGS_CONTROL,
            NV_GPU_CLOCK_CLK_PROGS_CONTROL_V3_STAMP
        );

        assert_versioned_tier!(
            NV_GPU_CLOCK_CLK_PROGS_STATUS_V1,
            1,
            0x83E0,
            NV_GPU_CLOCK_CLK_PROGS_STATUS_V1_STAMP
        );
        assert_default_stamp!(NV_GPU_CLOCK_CLK_PROGS_STATUS, 0x183E0);

        assert_eq!(size_of::<NV_GPU_CLOCK_CLK_PROP_REGIMES_CONTROL>(), 0x2148);
        assert_eq!(
            NV_GPU_CLOCK_CLK_PROP_REGIMES_CONTROL::default()
                .version
                .data,
            NV_GPU_CLOCK_CLK_PROP_REGIMES_CONTROL_V1_STAMP
        );

        assert_versioned_tier!(
            NV_GPU_CLOCK_CLK_PROP_TOPS_CONTROL_V1,
            1,
            0x20CC,
            NV_GPU_CLOCK_CLK_PROP_TOPS_CONTROL_V1_STAMP
        );
        assert_default_stamp!(NV_GPU_CLOCK_CLK_PROP_TOPS_CONTROL, 0x120CC);

        assert_versioned_tier!(
            NV_GPU_CLOCK_CLK_VF_RELS_STATUS_V1,
            1,
            0x81C,
            NV_GPU_CLOCK_CLK_VF_RELS_STATUS_V1_STAMP
        );
        assert_default_stamp!(NV_GPU_CLOCK_CLK_VF_RELS_STATUS, 0x1081C);

        assert_eq!(
            size_of::<NV_GPU_CLOCK_CLK_VF_RELS_CONTROL>(),
            NV_GPU_CLOCK_CLK_VF_RELS_CONTROL_SIZE
        );
        assert_eq!(offset_of!(NV_GPU_CLOCK_CLK_VF_RELS_CONTROL, version), 0);
        assert_eq!(offset_of!(NV_GPU_CLOCK_CLK_VF_RELS_CONTROL, mask), 4);
        let magic_ctl = NV_GPU_CLOCK_CLK_VF_RELS_CONTROL::default();
        assert_eq!(magic_ctl.version, NV_GPU_CLOCK_CLK_VF_RELS_CONTROL_MAGIC);
        assert_eq!(magic_ctl.version, NV_GPU_CLOCK_CLK_VF_RELS_CONTROL::MAGIC);
        assert_eq!(magic_ctl.mask, 0);
        assert_eq!(NV_GPU_CLOCK_CLK_VF_RELS_CONTROL::new().version, 0x5E33C);

        assert_versioned_tier!(
            NV_GPU_CLOCK_NAFLL_DEVICES_CONTROL_V1,
            1,
            0x458,
            NV_GPU_CLOCK_NAFLL_DEVICES_CONTROL_V1_STAMP
        );
        assert_versioned_tier!(
            NV_GPU_CLOCK_NAFLL_DEVICES_CONTROL_V2,
            2,
            0xD48,
            NV_GPU_CLOCK_NAFLL_DEVICES_CONTROL_V2_STAMP
        );
        assert_default_stamp!(
            NV_GPU_CLOCK_NAFLL_DEVICES_CONTROL,
            NV_GPU_CLOCK_NAFLL_DEVICES_CONTROL_V2_STAMP
        );

        assert_versioned_tier!(
            NV_GPU_CLOCK_PMUMON_CLK_DOMAINS_SAMPLES_V1,
            1,
            0x1E48,
            NV_GPU_CLOCK_PMUMON_CLK_DOMAINS_SAMPLES_V1_STAMP
        );
        assert_eq!(
            offset_of!(NV_GPU_CLOCK_PMUMON_CLK_DOMAINS_SAMPLES_V1, count),
            0x10
        );
        assert_default_stamp!(
            NV_GPU_CLOCK_PMUMON_CLK_DOMAINS_SAMPLES,
            NV_GPU_CLOCK_PMUMON_CLK_DOMAINS_SAMPLES_V1_STAMP
        );
    }

    #[test]
    fn power_device_and_policy_wire_sizes_and_stamps() {
        assert_versioned_tier!(
            NV_GPU_POWER_DEVICE_INFO_V1_10048,
            1,
            72,
            NV_GPU_POWER_DEVICE_INFO_V1_10048_STAMP
        );
        assert_versioned_tier!(
            NV_GPU_POWER_DEVICE_INFO_V1_10AA8,
            1,
            0xAA8,
            NV_GPU_POWER_DEVICE_INFO_V1_10AA8_STAMP
        );
        assert_versioned_tier!(
            NV_GPU_POWER_DEVICE_INFO_V3_30DA8,
            3,
            0xDA8,
            NV_GPU_POWER_DEVICE_INFO_V3_30DA8_STAMP
        );
        assert_versioned_tier!(
            NV_GPU_POWER_DEVICE_INFO_V4_44FA8,
            4,
            0x4FA8,
            NV_GPU_POWER_DEVICE_INFO_V4_44FA8_STAMP
        );
        assert_versioned_tier!(
            NV_GPU_POWER_DEVICE_INFO_V7_704A8,
            7,
            0x204A8,
            NV_GPU_POWER_DEVICE_INFO_V7_704A8_STAMP
        );
        assert_default_stamp!(
            NV_GPU_POWER_DEVICE_INFO,
            NV_GPU_POWER_DEVICE_INFO_V7_704A8_STAMP
        );
        assert_eq!(offset_of!(NV_GPU_POWER_DEVICE_INFO_V7_704A8, mask), 4);
        assert_eq!(offset_of!(NV_GPU_POWER_DEVICE_INFO_V7_704A8, records), 0x28);

        assert_versioned_tier!(
            NV_GPU_POWER_DEVICE_STATUS_V1_10188,
            1,
            0x188,
            NV_GPU_POWER_DEVICE_STATUS_V1_10188_STAMP
        );
        assert_versioned_tier!(
            NV_GPU_POWER_DEVICE_STATUS_V2_24128,
            2,
            0x4128,
            NV_GPU_POWER_DEVICE_STATUS_V2_24128_STAMP
        );
        assert_versioned_tier!(
            NV_GPU_POWER_DEVICE_STATUS_V3_38528,
            3,
            0x18528,
            NV_GPU_POWER_DEVICE_STATUS_V3_38528_STAMP
        );
        assert_versioned_tier!(
            NV_GPU_POWER_DEVICE_STATUS_V5_5B528,
            5,
            0x1B528,
            NV_GPU_POWER_DEVICE_STATUS_V5_5B528_STAMP
        );
        assert_versioned_tier!(
            NV_GPU_POWER_DEVICE_STATUS_V7_73628,
            7,
            0x23628,
            NV_GPU_POWER_DEVICE_STATUS_V7_73628_STAMP
        );
        assert_default_stamp!(
            NV_GPU_POWER_DEVICE_STATUS,
            NV_GPU_POWER_DEVICE_STATUS_V7_73628_STAMP
        );
        assert_eq!(
            offset_of!(NV_GPU_POWER_DEVICE_STATUS_V7_73628, records),
            0x28
        );

        assert_versioned_tier!(
            NV_GPU_POWER_EQUATION_INFO_V1,
            1,
            0x6A4,
            NV_GPU_POWER_EQUATION_INFO_V1_STAMP
        );
        assert_default_stamp!(NV_GPU_POWER_EQUATION_INFO, 0x106A4);

        assert_versioned_tier!(
            NV_GPU_POWER_LEAKAGE_INFO_V1_10104,
            1,
            0x104,
            NV_GPU_POWER_LEAKAGE_INFO_V1_10104_STAMP
        );
        assert_versioned_tier!(
            NV_GPU_POWER_LEAKAGE_INFO_V1_10724,
            1,
            0x724,
            NV_GPU_POWER_LEAKAGE_INFO_V1_10724_STAMP
        );
        assert_default_stamp!(
            NV_GPU_POWER_LEAKAGE_INFO,
            NV_GPU_POWER_LEAKAGE_INFO_V1_10724_STAMP
        );

        assert_versioned_tier!(
            NV_GPU_POWER_POLICY_STATUS_V1_106E0,
            1,
            0x6E0,
            NV_GPU_POWER_POLICY_STATUS_V1_106E0_STAMP
        );
        assert_versioned_tier!(
            NV_GPU_POWER_POLICY_STATUS_V1_10B74,
            1,
            0xB74,
            NV_GPU_POWER_POLICY_STATUS_V1_10B74_STAMP
        );
        assert_versioned_tier!(
            NV_GPU_POWER_POLICY_STATUS_V1_10CB4,
            1,
            0xCB4,
            NV_GPU_POWER_POLICY_STATUS_V1_10CB4_STAMP
        );
        assert_versioned_tier!(
            NV_GPU_POWER_POLICY_STATUS_V1_10FB4,
            1,
            0xFB4,
            NV_GPU_POWER_POLICY_STATUS_V1_10FB4_STAMP
        );
        assert_versioned_tier!(
            NV_GPU_POWER_POLICY_STATUS_V1_11888,
            1,
            0x1888,
            NV_GPU_POWER_POLICY_STATUS_V1_11888_STAMP
        );
        assert_versioned_tier!(
            NV_GPU_POWER_POLICY_STATUS_V1_143C8,
            1,
            0x43C8,
            NV_GPU_POWER_POLICY_STATUS_V1_143C8_STAMP
        );
        assert_versioned_tier!(
            NV_GPU_POWER_POLICY_STATUS_V1_19218,
            1,
            0x9218,
            NV_GPU_POWER_POLICY_STATUS_V1_19218_STAMP
        );
        assert_versioned_tier!(
            NV_GPU_POWER_POLICY_STATUS_V7_74020,
            7,
            0x4020,
            NV_GPU_POWER_POLICY_STATUS_V7_74020_STAMP
        );
        assert_versioned_tier!(
            NV_GPU_POWER_POLICY_STATUS_V11_B00B8,
            11,
            0xB00B8,
            NV_GPU_POWER_POLICY_STATUS_V11_B00B8_STAMP
        );
        assert_versioned_tier!(
            NV_GPU_POWER_POLICY_STATUS_V11_B40B8,
            11,
            0xB40B8,
            NV_GPU_POWER_POLICY_STATUS_V11_B40B8_STAMP
        );
        assert_versioned_tier!(
            NV_GPU_POWER_POLICY_STATUS_V75_4B3850,
            75,
            0x493850,
            NV_GPU_POWER_POLICY_STATUS_V75_4B3850_STAMP
        );
        assert_default_stamp!(
            NV_GPU_POWER_POLICY_STATUS,
            NV_GPU_POWER_POLICY_STATUS_V75_4B3850_STAMP
        );
    }

    #[test]
    fn pmu_thermal_vdt_volt_wire_sizes_and_stamps() {
        // prefix follows the +0 version dword: 4 + 0x94 = 0x98 header
        assert_eq!(size_of::<NV_GPU_PWR_PMUMON_SAMPLE_PREFIX>(), 0x94);
        assert_eq!(size_of::<NV_GPU_PWR_PMUMON_SAMPLE_S1>(), 0x98);
        assert_eq!(size_of::<NV_GPU_PWR_PMUMON_SAMPLE_S2>(), 0xF0);
        assert_versioned_tier!(
            NV_GPU_PWR_PMUMON_PWR_CHANNELS_SAMPLES_S1,
            3,
            0x25258,
            NV_GPU_PWR_PMUMON_PWR_CHANNELS_SAMPLES_S1_STAMP
        );
        assert_versioned_tier!(
            NV_GPU_PWR_PMUMON_PWR_CHANNELS_SAMPLES_S2,
            3,
            0x3AA18,
            NV_GPU_PWR_PMUMON_PWR_CHANNELS_SAMPLES_S2_STAMP
        );
        assert_default_stamp!(
            NV_GPU_PWR_PMUMON_PWR_CHANNELS_SAMPLES,
            NV_GPU_PWR_PMUMON_PWR_CHANNELS_SAMPLES_S2_STAMP
        );
        assert_eq!(
            offset_of!(NV_GPU_PWR_PMUMON_PWR_CHANNELS_SAMPLES_S2, prefix),
            4
        );
        assert_eq!(
            offset_of!(NV_GPU_PWR_PMUMON_PWR_CHANNELS_SAMPLES_S2, samples),
            0x98
        );

        assert_versioned_tier!(
            NV_GPU_THERM_HWFS_SLOWDOWN_AMOUNT_V1,
            1,
            0x30,
            NV_GPU_THERM_HWFS_SLOWDOWN_AMOUNT_V1_STAMP
        );
        assert_default_stamp!(NV_GPU_THERM_HWFS_SLOWDOWN_AMOUNT, 0x10030);

        assert_versioned_tier!(
            NV_GPU_THERM_MONITORS_INFO_V1,
            1,
            0x94C,
            NV_GPU_THERM_MONITORS_INFO_V1_STAMP
        );
        assert_default_stamp!(NV_GPU_THERM_MONITORS_INFO, 0x1094C);

        assert_versioned_tier!(
            NV_GPU_THERM_MONITORS_STATUS_V1,
            1,
            0xA48,
            NV_GPU_THERM_MONITORS_STATUS_V1_STAMP
        );
        assert_default_stamp!(NV_GPU_THERM_MONITORS_STATUS, 0x10A48);

        assert_versioned_tier!(
            NV_GPU_THERMAL_HWFS_INFO_V1,
            1,
            0x34,
            NV_GPU_THERMAL_HWFS_INFO_V1_STAMP
        );
        assert_default_stamp!(NV_GPU_THERMAL_HWFS_INFO, 0x10034);

        assert_versioned_tier!(
            NV_GPU_THERMAL_PMUMON_THERM_CHANNELS_SAMPLES_V1,
            1,
            0x35B8,
            NV_GPU_THERMAL_PMUMON_THERM_CHANNELS_SAMPLES_V1_STAMP
        );
        assert_versioned_tier!(
            NV_GPU_THERMAL_PMUMON_THERM_CHANNELS_SAMPLES_V3,
            3,
            0x12338,
            NV_GPU_THERMAL_PMUMON_THERM_CHANNELS_SAMPLES_V3_STAMP
        );
        assert_eq!(
            offset_of!(NV_GPU_THERMAL_PMUMON_THERM_CHANNELS_SAMPLES_V3, count),
            0x10
        );
        assert_default_stamp!(
            NV_GPU_THERMAL_PMUMON_THERM_CHANNELS_SAMPLES,
            NV_GPU_THERMAL_PMUMON_THERM_CHANNELS_SAMPLES_V1_STAMP
        );
        assert_eq!(
            NV_GPU_THERMAL_PMUMON_THERM_CHANNELS_SAMPLES_V3::default()
                .version
                .data,
            NV_GPU_THERMAL_PMUMON_THERM_CHANNELS_SAMPLES_V3_STAMP
        );

        assert_versioned_tier!(
            NV_GPU_THERMAL_POLICY_STATUS_V1,
            1,
            0x2D8,
            NV_GPU_THERMAL_POLICY_STATUS_V1_STAMP
        );
        assert_versioned_tier!(
            NV_GPU_THERMAL_POLICY_STATUS_V2,
            2,
            0x2D8,
            NV_GPU_THERMAL_POLICY_STATUS_V2_STAMP
        );
        assert_versioned_tier!(
            NV_GPU_THERMAL_POLICY_STATUS_V3,
            3,
            0x6C90,
            NV_GPU_THERMAL_POLICY_STATUS_V3_STAMP
        );
        assert_default_stamp!(
            NV_GPU_THERMAL_POLICY_STATUS,
            NV_GPU_THERMAL_POLICY_STATUS_V3_STAMP
        );
        assert!(thermal_policy_status_stamp_accepted(0x102D8));
        assert!(thermal_policy_status_stamp_accepted(0x202D8));
        assert!(thermal_policy_status_stamp_accepted(0x36C90));
        // low-16 wildcard accepts other versions carrying size 0x2D8
        assert!(thermal_policy_status_stamp_accepted(0x302D8));
        assert!(thermal_policy_status_stamp_accepted(0x402D8));
        assert!(!thermal_policy_status_stamp_accepted(0x36C91));
        assert!(!thermal_policy_status_stamp_accepted(0x1002D9));

        assert_versioned_tier!(
            NV_GPU_VDT_ENTRIES_INFO_V1,
            1,
            0x1C08,
            NV_GPU_VDT_ENTRIES_INFO_V1_STAMP
        );
        assert_default_stamp!(NV_GPU_VDT_ENTRIES_INFO, 0x11C08);

        assert_versioned_tier!(NV_GPU_VDT_INFO_V1, 1, 0x18, NV_GPU_VDT_INFO_V1_STAMP);
        assert_default_stamp!(NV_GPU_VDT_INFO, 0x10018);

        assert_eq!(size_of::<NV_GPU_VOLT_PMUMON_SAMPLE_V1>(), 0x98);
        assert_versioned_tier!(
            NV_GPU_VOLT_PMUMON_VOLT_RAILS_SAMPLES_V1,
            1,
            0x1E48,
            NV_GPU_VOLT_PMUMON_VOLT_RAILS_SAMPLES_V1_STAMP
        );
        assert_eq!(
            offset_of!(NV_GPU_VOLT_PMUMON_VOLT_RAILS_SAMPLES_V1, count),
            0x10
        );
        assert_eq!(
            offset_of!(NV_GPU_VOLT_PMUMON_VOLT_RAILS_SAMPLES_V1, bool5),
            0x18
        );
        assert_eq!(
            offset_of!(NV_GPU_VOLT_PMUMON_VOLT_RAILS_SAMPLES_V1, samples),
            0x98
        );
        assert_default_stamp!(
            NV_GPU_VOLT_PMUMON_VOLT_RAILS_SAMPLES,
            NV_GPU_VOLT_PMUMON_VOLT_RAILS_SAMPLES_V1_STAMP
        );

        assert_eq!(size_of::<NV_GPU_VOLT_VOLT_DEVICES_CONTROL_V1_ENTRY>(), 72);
        assert_versioned_tier!(
            NV_GPU_VOLT_VOLT_DEVICES_CONTROL_V1,
            1,
            0x948,
            NV_GPU_VOLT_VOLT_DEVICES_CONTROL_V1_STAMP
        );
        assert_eq!(
            offset_of!(NV_GPU_VOLT_VOLT_DEVICES_CONTROL_V1, mask_seed),
            4
        );
        assert_eq!(
            offset_of!(NV_GPU_VOLT_VOLT_DEVICES_CONTROL_V1, entries),
            0x48
        );
        assert_default_stamp!(
            NV_GPU_VOLT_VOLT_DEVICES_CONTROL,
            NV_GPU_VOLT_VOLT_DEVICES_CONTROL_V1_STAMP
        );

        assert_eq!(size_of::<NV_GPU_VOLT_VOLT_POLICIES_CONTROL_V1_ENTRY>(), 144);
        assert_versioned_tier!(
            NV_GPU_VOLT_VOLT_POLICIES_CONTROL_V1,
            1,
            0x1248,
            NV_GPU_VOLT_VOLT_POLICIES_CONTROL_V1_STAMP
        );
        assert_eq!(
            offset_of!(NV_GPU_VOLT_VOLT_POLICIES_CONTROL_V1, mask_seed),
            4
        );
        assert_eq!(
            offset_of!(NV_GPU_VOLT_VOLT_POLICIES_CONTROL_V1, entries),
            0x48
        );
        assert_default_stamp!(
            NV_GPU_VOLT_VOLT_POLICIES_CONTROL,
            NV_GPU_VOLT_VOLT_POLICIES_CONTROL_V1_STAMP
        );
    }

    #[test]
    fn default_stamps_construct_for_moderate_tiers() {
        assert_eq!(
            NV_GPU_CLOCK_ADC_DEVICES_CONTROL::default().version.data,
            NV_GPU_CLOCK_ADC_DEVICES_CONTROL_V2_STAMP
        );
        assert_eq!(
            NV_GPU_CLOCK_CLK_PROGS_CONTROL::default().version.data,
            NV_GPU_CLOCK_CLK_PROGS_CONTROL_V3_STAMP
        );
        assert_eq!(
            NV_GPU_CLOCK_CLK_PROP_TOPS_CONTROL::default().version.data,
            0x120CC
        );
        assert_eq!(
            NV_GPU_THERMAL_PMUMON_THERM_CHANNELS_SAMPLES::default()
                .version
                .data,
            0x135B8
        );
        assert_eq!(
            NV_GPU_THERMAL_POLICY_STATUS::default().version.data,
            0x36C90
        );
        assert_eq!(NV_GPU_VDT_ENTRIES_INFO::default().version.data, 0x11C08);
        assert_eq!(
            NV_GPU_VOLT_PMUMON_VOLT_RAILS_SAMPLES::default()
                .version
                .data,
            0x11E48
        );
        assert_eq!(
            NV_GPU_VOLT_VOLT_POLICIES_CONTROL::default().version.data,
            0x11248
        );
    }

    #[test]
    fn wrapper_function_pointer_signatures_are_typed() {
        assert_fn_sig!(
            GPU_ClientPwrPoliciesGetInfoFn,
            NV_GPU_CLIENT_PWR_POLICIES_INFO
        );
        assert_fn_sig!(
            GPU_ClientPwrPoliciesGetStatusFn,
            NV_GPU_CLIENT_PWR_POLICIES_STATUS
        );
        assert_fn_sig!(
            GPU_ClockAdcDevicesGetControlFn,
            NV_GPU_CLOCK_ADC_DEVICES_CONTROL
        );
        assert_fn_sig!(
            GPU_ClockAdcDevicesSetControlFn,
            NV_GPU_CLOCK_ADC_DEVICES_CONTROL
        );
        assert_fn_sig!(GPU_ClockClkDomainRpcFn, NV_GPU_CLOCK_CLK_DOMAIN_RPC);
        assert_fn_sig!(
            GPU_ClockClkDomainsGetFreqInfoFn,
            NV_GPU_CLOCK_CLK_DOMAINS_FREQ_INFO
        );
        assert_fn_sig!(
            GPU_ClockClkFreqControllersGetControlFn,
            NV_GPU_CLOCK_CLK_FREQ_CONTROLLERS_CONTROL
        );
        assert_fn_sig!(
            GPU_ClockClkFreqControllersSetControlFn,
            NV_GPU_CLOCK_CLK_FREQ_CONTROLLERS_CONTROL
        );
        assert_fn_sig!(
            GPU_ClockClkProgsGetControlFn,
            NV_GPU_CLOCK_CLK_PROGS_CONTROL
        );
        assert_fn_sig!(GPU_ClockClkProgsGetStatusFn, NV_GPU_CLOCK_CLK_PROGS_STATUS);
        assert_fn_sig!(
            GPU_ClockClkProgsSetControlFn,
            NV_GPU_CLOCK_CLK_PROGS_CONTROL
        );
        assert_fn_sig!(
            GPU_ClockClkPropRegimesSetControlFn,
            NV_GPU_CLOCK_CLK_PROP_REGIMES_CONTROL
        );
        assert_fn_sig!(
            GPU_ClockClkPropTopsGetControlFn,
            NV_GPU_CLOCK_CLK_PROP_TOPS_CONTROL
        );
        assert_fn_sig!(
            GPU_ClockClkPropTopsGetStatusFn,
            NV_GPU_CLOCK_CLK_PROP_TOPS_CONTROL
        );
        assert_fn_sig!(
            GPU_ClockClkPropTopsSetControlFn,
            NV_GPU_CLOCK_CLK_PROP_TOPS_CONTROL
        );
        assert_fn_sig!(
            GPU_ClockClkVfRelsGetStatusFn,
            NV_GPU_CLOCK_CLK_VF_RELS_STATUS
        );
        assert_fn_sig!(
            GPU_ClockClkVfRelsSetControlFn,
            NV_GPU_CLOCK_CLK_VF_RELS_CONTROL
        );
        assert_fn_sig!(
            GPU_ClockNafllDevicesGetControlFn,
            NV_GPU_CLOCK_NAFLL_DEVICES_CONTROL
        );
        assert_fn_sig!(
            GPU_ClockNafllDevicesSetControlFn,
            NV_GPU_CLOCK_NAFLL_DEVICES_CONTROL
        );
        assert_fn_sig!(
            GPU_ClockPmumonClkDomainsGetSamplesFn,
            NV_GPU_CLOCK_PMUMON_CLK_DOMAINS_SAMPLES
        );
        assert_fn_sig!(GPU_PowerDeviceGetInfoFn, NV_GPU_POWER_DEVICE_INFO);
        assert_fn_sig!(GPU_PowerDeviceGetStatusFn, NV_GPU_POWER_DEVICE_STATUS);
        assert_fn_sig!(GPU_PowerEquationGetInfoFn, NV_GPU_POWER_EQUATION_INFO);
        assert_fn_sig!(GPU_PowerLeakageGetInfoFn, NV_GPU_POWER_LEAKAGE_INFO);
        assert_fn_sig!(GPU_PowerPolicyGetStatusFn, NV_GPU_POWER_POLICY_STATUS);
        assert_fn_sig!(
            GPU_PwrPmumonPwrChannelsGetSamplesFn,
            NV_GPU_PWR_PMUMON_PWR_CHANNELS_SAMPLES
        );
        assert_fn_sig!(
            GPU_ThermHwFsSlowdownAmountGetFn,
            NV_GPU_THERM_HWFS_SLOWDOWN_AMOUNT
        );
        assert_fn_sig!(GPU_ThermMonitorsGetInfoFn, NV_GPU_THERM_MONITORS_INFO);
        assert_fn_sig!(GPU_ThermMonitorsGetStatusFn, NV_GPU_THERM_MONITORS_STATUS);
        assert_fn_sig!(GPU_ThermalHwFsSetInfoFn, NV_GPU_THERMAL_HWFS_INFO);
        assert_fn_sig!(
            GPU_ThermalPmumonThermChannelsGetSamplesFn,
            NV_GPU_THERMAL_PMUMON_THERM_CHANNELS_SAMPLES
        );
        assert_fn_sig!(GPU_ThermalPolicyGetStatusFn, NV_GPU_THERMAL_POLICY_STATUS);
        assert_fn_sig!(GPU_VdtEntriesGetInfoFn, NV_GPU_VDT_ENTRIES_INFO);
        assert_fn_sig!(GPU_VdtEntriesSetInfoFn, NV_GPU_VDT_ENTRIES_INFO);
        assert_fn_sig!(GPU_VdtGetInfoFn, NV_GPU_VDT_INFO);
        assert_fn_sig!(
            GPU_VoltPmumonVoltRailsGetSamplesFn,
            NV_GPU_VOLT_PMUMON_VOLT_RAILS_SAMPLES
        );
        assert_fn_sig!(
            GPU_VoltVoltDevicesGetControlFn,
            NV_GPU_VOLT_VOLT_DEVICES_CONTROL
        );
        assert_fn_sig!(
            GPU_VoltVoltDevicesSetControlFn,
            NV_GPU_VOLT_VOLT_DEVICES_CONTROL
        );
        assert_fn_sig!(
            GPU_VoltVoltPoliciesGetControlFn,
            NV_GPU_VOLT_VOLT_POLICIES_CONTROL
        );
        assert_fn_sig!(
            GPU_VoltVoltPoliciesSetControlFn,
            NV_GPU_VOLT_VOLT_POLICIES_CONTROL
        );
    }
}
