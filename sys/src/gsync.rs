use crate::prelude_::*;
use handles::{NvGSyncDeviceHandle, NvPhysicalGpuHandle};

pub const NVAPI_MAX_GSYNC_DEVICES: usize = 4;

nvapi! {
    pub type GSync_EnumSyncDevicesFn = extern "C" fn(nvGSyncHandles: *mut [NvGSyncDeviceHandle; NVAPI_MAX_GSYNC_DEVICES], gsyncCount: *mut u32) -> NvAPI_Status;

    /// This API returns an array of Sync device handles.
    ///
    /// A Sync device handle represents a single Sync device on the system.
    pub unsafe fn NvAPI_GSync_EnumSyncDevices;
}

/// GSync board ID 0x358
///
/// see [NV_GSYNC_CAPABILITIES]
pub const NVAPI_GSYNC_BOARD_ID_P358: u32 = 856;

/// GSync board ID 0x2060
///
/// see [NV_GSYNC_CAPABILITIES]
pub const NVAPI_GSYNC_BOARD_ID_P2060: u32 = 8288;

/// GSync board ID 0x2061
///
/// see [NV_GSYNC_CAPABILITIES]
pub const NVAPI_GSYNC_BOARD_ID_P2061: u32 = 8289;

nvstruct! {
    pub struct NV_GSYNC_CAPABILITIES_V1 {
        /// Version of the structure
        pub version: NvVersion,
        /// Board ID
        pub boardId: u32,
        /// FPGA Revision
        pub revision: u32,
        /// Capabilities of the Sync board.
        ///
        /// Reserved for future use
        pub capFlags: u32,
    }
}

nvstruct! {
    pub struct NV_GSYNC_CAPABILITIES_V2 {
        #[nv_inherit]
        #[nv_version_field]
        pub v1: NV_GSYNC_CAPABILITIES_V1,
        /// FPGA minor revision
        pub extendedRevision: u32,
    }
}

nvstruct! {
    pub struct NV_GSYNC_CAPABILITIES_V3 {
        #[nv_inherit]
        #[nv_version_field]
        pub v2: NV_GSYNC_CAPABILITIES_V2,
        /// Indicates if multiplication/division of the frequency of house sync signal is supported.
        pub bIsMulDivSupported: BoolU32,
        /// This parameter returns the maximum possible value that can be programmed
        /// for multiplying / dividing house sync.
        ///
        /// Only valid if bIsMulDivSupported is set to 1.
        pub maxMulDivValue: u32,
    }
}

impl NV_GSYNC_CAPABILITIES_V3 {
    pub fn maxMulDiv(&self) -> Option<u32> {
        match self.bIsMulDivSupported.get() {
            true => Some(self.maxMulDivValue),
            false => None,
        }
    }
}

/// Legacy low-16 wildcard V1 stamp (`0x10` layout, 16 B). The 621.40
/// handlers accept any high-16 version for this low-16 tier; this is the
/// crate's canonical legacy V1 stamp (`0x10010`).
pub const NV_GSYNC_CAPABILITIES_V1_STAMP: u32 = 0x0001_0010;
/// Legacy low-16 wildcard V2 stamp (`0x14` layout, 20 B).
pub const NV_GSYNC_CAPABILITIES_V2_STAMP: u32 = 0x0002_0014;
/// Legacy low-16 wildcard V3 stamp (`0x1C` layout, 28 B).
pub const NV_GSYNC_CAPABILITIES_V3_STAMP: u32 = 0x0003_001C;
/// Exact native V1 stamp (`version = 1`, size `0x24` = 36 B).
pub const NV_GSYNC_CAPABILITIES_NATIVE_V1_STAMP: u32 = 0x0001_0024;
/// Exact native V2 stamp (`version = 2`, size `0x28` = 40 B).
pub const NV_GSYNC_CAPABILITIES_NATIVE_V2_STAMP: u32 = 0x0002_0028;
/// Exact native V3 stamp (`version = 3`, size `0x30` = 48 B).
pub const NV_GSYNC_CAPABILITIES_NATIVE_V3_STAMP: u32 = 0x0003_0030;

nvstruct! {
    /// Native V1 capability layout (36 B, exact stamp
    /// [`NV_GSYNC_CAPABILITIES_NATIVE_V1_STAMP`]).
    ///
    /// The 621.40 audit proves the version+size gate and total footprint via
    /// helper `0x1803B0A10`; the remaining bytes are opaque (not decoded).
    pub struct NV_GSYNC_CAPABILITIES_NATIVE_V1 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0x20]>,
    }
}

nvstruct! {
    /// Native V2 capability layout (40 B, exact stamp
    /// [`NV_GSYNC_CAPABILITIES_NATIVE_V2_STAMP`]); payload not decoded.
    pub struct NV_GSYNC_CAPABILITIES_NATIVE_V2 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0x24]>,
    }
}

nvstruct! {
    /// Native V3 capability layout (48 B, exact stamp
    /// [`NV_GSYNC_CAPABILITIES_NATIVE_V3_STAMP`]); payload not decoded.
    ///
    /// This is the newest/native tier; [`NV_GSYNC_CAPABILITIES`] remains the
    /// field-decoded legacy V3 alias (the handler accepts its low-16 wildcard
    /// stamp `0x1C`), while callers can use this native type explicitly.
    pub struct NV_GSYNC_CAPABILITIES_NATIVE_V3 {
        pub version: NvVersion,
        pub payload: Array<[u8; 0x2C]>,
    }
}

nvversion! { @NV_GSYNC_CAPABILITIES_V1(1) = 0x10 }
nvversion! { @NV_GSYNC_CAPABILITIES_V2(2) = 0x14 }
// Keep the public `NV_GSYNC_CAPABILITIES` alias on the field-decoded legacy
// V3 layout: the native 0x30-byte tier is tracked separately, and the 621.40
// handler accepts the legacy low-16 wildcard 0x1C directly.
nvversion! { @=NV_GSYNC_CAPABILITIES NV_GSYNC_CAPABILITIES_V3(3) = 0x1C }
nvversion! { @NV_GSYNC_CAPABILITIES_NATIVE_V1(1) = 0x24 }
nvversion! { @NV_GSYNC_CAPABILITIES_NATIVE_V2(2) = 0x28 }
nvversion! { @NV_GSYNC_CAPABILITIES_NATIVE_V3(3) = 0x30 }

nvapi! {
    pub type GSync_QueryCapabilitiesFn = extern "C" fn(hNvGSyncDevice: NvGSyncDeviceHandle, pNvGSyncCapabilities: *mut NV_GSYNC_CAPABILITIES) -> NvAPI_Status;

    /// This API returns the capabilities of the Sync device.
    ///
    /// # VERSION GATE (Windows 621.40 handler `0x1803B6230`)
    ///
    /// The handler accepts exact native stamps `0x10024` (V1, 36 B),
    /// `0x20028` (V2, 40 B) and `0x30030` (V3, 48 B), plus a legacy fallback
    /// that accepts any low-16 tier in `{0x10, 0x14, 0x1C}` (the legacy
    /// [`NV_GSYNC_CAPABILITIES_V1`] / [`NV_GSYNC_CAPABILITIES_V2`] /
    /// [`NV_GSYNC_CAPABILITIES_V3`] layouts, represented by stamps `0x10010`,
    /// `0x20014`, `0x3001C`), converting them through helper `0x1803B0A10`.
    /// Any other stamp returns `NVAPI_INCOMPATIBLE_STRUCT_VERSION (-9)`.
    /// [`NV_GSYNC_CAPABILITIES`] remains aliased to the field-decoded legacy
    /// V3 tier (default `0x3001C`, accepted by the legacy wildcard); the
    /// native V3 type [`NV_GSYNC_CAPABILITIES_NATIVE_V3`] is available
    /// separately and defaults to `0x30030`.
    pub unsafe fn NvAPI_GSync_QueryCapabilities;
}

nvenum! {
    /// Connector values for a GPU. Used in [NV_GSYNC_GPU].
    pub enum NVAPI_GSYNC_GPU_TOPOLOGY_CONNECTOR / GSyncTopologyConnector {
        NVAPI_GSYNC_GPU_TOPOLOGY_CONNECTOR_NONE / None = 0,
        NVAPI_GSYNC_GPU_TOPOLOGY_CONNECTOR_PRIMARY / Primary = 1,
        NVAPI_GSYNC_GPU_TOPOLOGY_CONNECTOR_SECONDARY / Secondary = 2,
        NVAPI_GSYNC_GPU_TOPOLOGY_CONNECTOR_TERTIARY / Tertiary = 3,
        NVAPI_GSYNC_GPU_TOPOLOGY_CONNECTOR_QUARTERNARY / Quarternary = 4,
    }
}

nvenum! {
    /// Display sync states. Used in [NV_GSYNC_DISPLAY].
    pub enum NVAPI_GSYNC_DISPLAY_SYNC_STATE / GSyncDisplaySyncState {
        NVAPI_GSYNC_DISPLAY_SYNC_STATE_UNSYNCED / Unsynced = 0,
        NVAPI_GSYNC_DISPLAY_SYNC_STATE_SLAVE / Slave = 1,
        NVAPI_GSYNC_DISPLAY_SYNC_STATE_MASTER / Master = 2,
    }
}

nvstruct! {
    pub struct NV_GSYNC_GPU {
        /// Version of the structure
        pub version: NvVersion,
        #[nv_align(32, NvPhysicalGpuHandle)]
        pub padding0: [u8; ALIGN],
        /// GPU handle
        pub hPhysicalGpu: NvPhysicalGpuHandle,
        /// Indicates which connector on the device the GPU is connected to.
        pub connector: NVAPI_GSYNC_GPU_TOPOLOGY_CONNECTOR,
        #[nv_align(32, NvPhysicalGpuHandle)]
        pub padding1: [u8; ALIGN],
        /// GPU through which hPhysicalGpu is connected to the Sync device
        ///
        /// (if not directly connected) - this is NULL otherwise
        pub hProxyPhysicalGpu: NvPhysicalGpuHandle,
        /// Whether this GPU is sync'd or not.
        pub isSynced: BoolU32,
        #[nv_align(32, NvPhysicalGpuHandle)]
        pub padding2: [u8; ALIGN],
    }
}

nvversion! { @NV_GSYNC_GPU(1) = 0x28 }

/// Exact V1 GPU-topology entry stamp (`version = 1`, size `0x28` = 40 B).
pub const NV_GSYNC_GPU_V1_STAMP: u32 = 0x0001_0028;

nvstruct! {
    pub struct NV_GSYNC_DISPLAY_V1 {
        /// Version of the structure
        pub version: NvVersion,
        /// display identifier for displays.
        ///
        /// The GPU to which it is connected, can be retireved from [NvAPI_SYS_GetPhysicalGpuFromDisplayId](crate::sysgeneral::NvAPI_SYS_GetPhysicalGpuFromDisplayId)
        pub displayId: u32,
        /// Can this display be the master? (Read only)
        pub isMasterable: BoolU32,
        /// Is this display slave/master
        ///
        /// Retrieved with topology or set by caller for enable/disable sync
        pub syncState: NVAPI_GSYNC_DISPLAY_SYNC_STATE,
    }
}

nvstruct! {
    /// V2 GSync display entry (96 B, exact stamp
    /// [`NV_GSYNC_DISPLAY_V2_STAMP`]).
    ///
    /// The 621.x helpers expand V1 16-byte entries into this 0x60-stride
    /// layout (621.01 `sub_1803B11A0`/`sub_1803B1060`; 621.40
    /// `0x1803B0120`). The first four fields mirror V1; the trailing 80 bytes
    /// are driver-private and opaque.
    pub struct NV_GSYNC_DISPLAY_V2 {
        pub version: NvVersion,
        /// display identifier for displays.
        pub displayId: u32,
        /// Can this display be the master? (Read only)
        pub isMasterable: BoolU32,
        /// Is this display slave/master
        pub syncState: NVAPI_GSYNC_DISPLAY_SYNC_STATE,
        pub payload: Array<[u8; 0x50]>,
    }
}

/// V1 display-entry stamp (`version = 1`, size `0x10` = 16 B).
pub const NV_GSYNC_DISPLAY_V1_STAMP: u32 = 0x0001_0010;
/// V2 display-entry stamp (`version = 2`, size `0x60` = 96 B).
pub const NV_GSYNC_DISPLAY_V2_STAMP: u32 = 0x0002_0060;

// Keep the public `NV_GSYNC_DISPLAY` alias on the documented V1 16-byte
// field-decoded layout (matches nvapi.h and the pre-audit API). The 96-byte
// V2 tier is available explicitly via `NV_GSYNC_DISPLAY_V2`; the 621.x
// handlers accept both stamps.
nvversion! { @=NV_GSYNC_DISPLAY NV_GSYNC_DISPLAY_V1(1) = 0x10 }
nvversion! { @NV_GSYNC_DISPLAY_V2(2) = 0x60 }

nvapi! {
    pub type GSync_GetTopologyFn = extern "C" fn(hNvGSyncDevice: NvGSyncDeviceHandle, gsyncGpuCount: *mut u32, gsyncGPUs: *mut NV_GSYNC_GPU, gsyncDisplayCount: *mut u32, gsyncDisplays: *mut NV_GSYNC_DISPLAY) -> NvAPI_Status;

    /// This API returns the topology for the specified Sync device.
    ///
    /// HOW TO USE:
    /// 1. make a call to get the number of GPUs connected OR displays synced through Sync device
    ///    by passing the gsyncGPUs OR gsyncDisplays as NULL respectively.
    ///    Both gsyncGpuCount and gsyncDisplayCount can be retrieved in same call by passing
    ///    both gsyncGPUs and gsyncDisplays as NULL
    /// 2. On call success: Allocate memory based on gsyncGpuCount(for gsyncGPUs)
    ///    and/or gsyncDisplayCount(for gsyncDisplays) then make a call to populate
    ///    gsyncGPUs and/or gsyncDisplays respectively.
    ///
    /// # ABI / VERSION GATE (Windows 621.40 handler `0x1803B5490`)
    ///
    /// The 4th argument (`r9`) is a pointer to the display count
    /// (`*mut u32`); an earlier crate declaration used a plain `u32`, which
    /// was wrong — the handler dereferences it. GPU entries require
    /// `version == 0x10028` ([`NV_GSYNC_GPU_V1_STAMP`]). Display entries
    /// accept V1 `0x10010` ([`NV_GSYNC_DISPLAY_V1_STAMP`], 16 B) or V2
    /// `0x20060` ([`NV_GSYNC_DISPLAY_V2_STAMP`], 96 B); helper `0x1803B0120`
    /// expands V1 entries to the 0x60-stride native layout. Any other stamp
    /// returns `NVAPI_INCOMPATIBLE_STRUCT_VERSION (-9)`.
    /// [`NV_GSYNC_DISPLAY`] aliases the documented V1 16-byte tier (default
    /// stamp `0x10010`); callers that want the 96-byte V2 layout can pass
    /// [`NV_GSYNC_DISPLAY_V2`] explicitly (stamp `0x20060`).
    pub unsafe fn NvAPI_GSync_GetTopology;
}

nvapi! {
    pub type GSync_SetSyncStateSettingsFn = extern "C" fn(gsyncDisplayCount: u32, pGsyncDisplays: *mut NV_GSYNC_DISPLAY, flags: u32) -> NvAPI_Status;

    /// Sets a new sync state for the displays in system.
    ///
    /// # VERSION GATE (Windows 621.40 handler `0x1803B9010`)
    ///
    /// `gsyncDisplayCount` is `ecx`, `pGsyncDisplays` is `rdx` and `flags` is
    /// `r8d`. Each display entry accepts V1 `0x10010`
    /// ([`NV_GSYNC_DISPLAY_V1_STAMP`], 16 B) or V2 `0x20060`
    /// ([`NV_GSYNC_DISPLAY_V2_STAMP`], 96 B); helper `0x1803B0120` expands
    /// V1 entries to the 96-byte internal stride. Any other stamp returns
    /// `NVAPI_INCOMPATIBLE_STRUCT_VERSION (-9)`. [`NV_GSYNC_DISPLAY`] aliases
    /// the documented V1 tier (default stamp `0x10010`).
    pub unsafe fn NvAPI_GSync_SetSyncStateSettings;
}

nvenum! {
    /// Source signal edge to be used for output pulse. See [NV_GSYNC_CONTROL_PARAMS].
    pub enum NVAPI_GSYNC_POLARITY / GSyncPolarity {
        NVAPI_GSYNC_POLARITY_RISING_EDGE / RisingEdge = 0,
        NVAPI_GSYNC_POLARITY_FALLING_EDGE / FallingEdge = 1,
        NVAPI_GSYNC_POLARITY_BOTH_EDGES / BothEdges = 2,
    }
}

nvenum! {
    /// Used in [NV_GSYNC_CONTROL_PARAMS].
    pub enum NVAPI_GSYNC_VIDEO_MODE / GSyncVideoMode {
        NVAPI_GSYNC_VIDEO_MODE_NONE / None = 0,
        NVAPI_GSYNC_VIDEO_MODE_TTL / TTL = 1,
        NVAPI_GSYNC_VIDEO_MODE_NTSCPALSECAM / NtscPalCam = 2,
        NVAPI_GSYNC_VIDEO_MODE_HDTV / Hdtv = 3,
        NVAPI_GSYNC_VIDEO_MODE_COMPOSITE / Composite = 4,
    }
}

nvenum! {
    /// Used in [NV_GSYNC_CONTROL_PARAMS].
    pub enum NVAPI_GSYNC_SYNC_SOURCE / GSyncSource {
        NVAPI_GSYNC_SYNC_SOURCE_VSYNC / VSync = 0,
        NVAPI_GSYNC_SYNC_SOURCE_HOUSESYNC / HouseSync = 1,
    }
}

nvstruct! {
    /// Used in [NV_GSYNC_CONTROL_PARAMS].
    pub struct NV_GSYNC_DELAY {
        /// Version of the structure
        pub version: NvVersion,
        /// delay to be induced in number of horizontal lines.
        pub numLines: u32,
        /// delay to be induced in number of pixels.
        pub numPixels: u32,
        /// maximum number of lines supported at current display mode to induce delay.
        ///
        /// Updated by [NvAPI_GSync_GetControlParameters]\(\).
        /// Read only.
        pub maxLines: u32,
        /// minimum number of pixels required at current display mode to induce delay.
        ///
        /// Updated by [NvAPI_GSync_GetControlParameters]\(\). Read only.
        pub minPixels: u32,
    }
}

nvbits! {
    /// Bitfield in [NV_GSYNC_CONTROL_PARAMS]
    pub enum NV_GSYNC_CONTROL_PARAMS_FLAGS / GSyncControlFlags {
        /// interlace mode for a Sync device
        NV_GSYNC_CONTROL_PARAMS_FLAGS_INTERLACE_MODE / INTERLACE_MODE = 0b00000001,
        /// Set this to make house sync as an output; valid only when
        /// [NV_GSYNC_CONTROL_PARAMS.source] is [NVAPI_GSYNC_SYNC_SOURCE_VSYNC] on P2061 boards.
        NV_GSYNC_CONTROL_PARAMS_FLAGS_SYNC_SOURCE_IS_OUTPUT / SYNC_SOURCE_IS_OUTPUT = 0b00000010,
    }
}

nvversion! { @NV_GSYNC_DELAY(1) }

nvstruct! {
    /// Used in [NvAPI_GSync_GetControlParameters]\(\) and [NvAPI_GSync_SetControlParameters]\(\).
    pub struct NV_GSYNC_CONTROL_PARAMS_V1 {
        /// Version of the structure
        pub version: NvVersion,
        /// Leading edge / Falling edge / both
        pub polarity: NVAPI_GSYNC_POLARITY,
        /// None, TTL, NTSCPALSECAM, HDTV
        pub vmode: NVAPI_GSYNC_VIDEO_MODE,
        /// Number of pulses to wait between framelock signal generation
        pub interval: u32,
        /// VSync/House sync
        pub source: NVAPI_GSYNC_SYNC_SOURCE,
        pub flags: NV_GSYNC_CONTROL_PARAMS_FLAGS,
        /// time delay between the frame sync signal and the GPUs signal.
        pub syncSkew: NV_GSYNC_DELAY,
        /// Sync start delay for master.
        pub startupDelay: NV_GSYNC_DELAY,
    }
}

nvenum! {
    /// Used in [NV_GSYNC_CONTROL_PARAMS].
    pub enum NVAPI_GSYNC_MULTIPLY_DIVIDE_MODE / GSyncMultiplyDivideMode {
        NVAPI_GSYNC_UNDEFINED_MODE / Undefined = 0,
        NVAPI_GSYNC_MULTIPLY_MODE / Multiply = 1,
        NVAPI_GSYNC_DIVIDE_MODE / Divide = 2,
    }
}

nvstruct! {
    pub struct NV_GSYNC_CONTROL_PARAMS_V2 {
        #[nv_inherit] #[nv_version_field]
        pub v1: NV_GSYNC_CONTROL_PARAMS_V1,
        /// Indicates multiplier/divider mode for the housesync signal.
        ///
        /// While setting multiplyDivideMode, source needs to be set as [NVAPI_GSYNC_SYNC_SOURCE_HOUSESYNC].
        pub multiplyDivideMode: NVAPI_GSYNC_MULTIPLY_DIVIDE_MODE,
        /// Indicates the multiplier/divider value for the housesync signal.
        ///
        /// Only supported if bIsMulDivSupported field of the structure [NV_GSYNC_CAPABILITIES] is set to 1.
        pub multiplyDivideValue: u8,
        #[nv_align(8, u32)]
        pub padding0: [u8; ALIGN],
    }
}

nvstruct! {
    /// Native V1 control-parameter layout (72 B, exact stamp
    /// [`NV_GSYNC_CONTROL_PARAMS_NATIVE_V1_STAMP`]).
    ///
    /// The 621.01 converter helpers `sub_1803B1770` / `sub_1803B1C60` map
    /// this 72-byte native layout to/from the 80-byte internal native V2
    /// layout. It has the same 32-byte header and two 20-byte delays as the
    /// first 72 bytes of native V2, so the trailing bytes are part of the
    /// second delay; there are no native V1 `multiplyDivide*` fields.
    /// The payload bytes are opaque in the typed model.
    pub struct NV_GSYNC_CONTROL_PARAMS_NATIVE_V1 {
        pub version: NvVersion,
        /// Opaque native payload (+0x04..+0x48, 68 bytes).
        pub payload: Array<[u8; 0x44]>,
    }
}

nvstruct! {
    /// Native V2 control-parameter layout (80 B, exact stamp
    /// [`NV_GSYNC_CONTROL_PARAMS_NATIVE_V2_STAMP`]).
    ///
    /// Extends the native V1 72-byte prefix with the two multiply/divide
    /// fields at `+0x48` and `+0x4C` (verified in the 621.01 GetControl
    /// handler `sub_1803B5850` and SetControl converter `sub_1803B1770`).
    pub struct NV_GSYNC_CONTROL_PARAMS_NATIVE_V2 {
        pub version: NvVersion,
        /// Opaque native payload (+0x04..+0x48, 68 bytes).
        pub payload: Array<[u8; 0x44]>,
        /// +0x48: multiplier/divider mode.
        pub multiplyDivideMode: NVAPI_GSYNC_MULTIPLY_DIVIDE_MODE,
        /// +0x4C: multiplier/divider value.
        pub multiplyDivideValue: u8,
        pub padding0: Array<[u8; 3]>,
    }
}

/// Legacy low-16 wildcard V1 stamp (`0x40` layout, 64 B).
pub const NV_GSYNC_CONTROL_PARAMS_V1_STAMP: u32 = 0x0001_0040;
/// Legacy low-16 wildcard V2 stamp (`0x48` layout, 72 B).
pub const NV_GSYNC_CONTROL_PARAMS_V2_STAMP: u32 = 0x0002_0048;
/// Exact native V1 stamp (`version = 1`, size `0x48` = 72 B).
pub const NV_GSYNC_CONTROL_PARAMS_NATIVE_V1_STAMP: u32 = 0x0001_0048;
/// Exact native V2 stamp (`version = 2`, size `0x50` = 80 B).
pub const NV_GSYNC_CONTROL_PARAMS_NATIVE_V2_STAMP: u32 = 0x0002_0050;

nvversion! { @NV_GSYNC_CONTROL_PARAMS_V1(1) = 0x40 }
// Restore the documented public alias: `nvapi.h` defines
// `NV_GSYNC_CONTROL_PARAMS` as the field-exposed legacy V2 72-byte layout
// (stamp 0x20048). The native 80-byte tier is explicit opt-in.
nvversion! { @=NV_GSYNC_CONTROL_PARAMS NV_GSYNC_CONTROL_PARAMS_V2(2) = 0x48 }
nvversion! { @NV_GSYNC_CONTROL_PARAMS_NATIVE_V1(1) = 0x48 }
nvversion! { @NV_GSYNC_CONTROL_PARAMS_NATIVE_V2(2) = 0x50 }

nvapi! {
    pub type GSync_GetControlParametersFn = extern "C" fn(hNvGSyncDevice: NvGSyncDeviceHandle, pGsyncControls: *mut NV_GSYNC_CONTROL_PARAMS) -> NvAPI_Status;

    /// This API queries for sync control parameters as defined in [NV_GSYNC_CONTROL_PARAMS].
    ///
    /// # VERSION GATE (Windows 621.40 handler `0x1803B47D0`)
    ///
    /// Exact native stamps are `0x10048` (V1, 72 B) and `0x20050` (V2, 80 B);
    /// the handler also has a legacy fallback that accepts any low-16 tier in
    /// `{0x40, 0x48}` (legacy [`NV_GSYNC_CONTROL_PARAMS_V1`] /
    /// [`NV_GSYNC_CONTROL_PARAMS_V2`], crate stamps `0x10040`/`0x20048`),
    /// converting through helper `0x1803B0BE0`. Any other stamp returns
    /// `NVAPI_INCOMPATIBLE_STRUCT_VERSION (-9)`. [`NV_GSYNC_CONTROL_PARAMS`]
    /// aliases the documented field-exposed legacy V2 tier (default stamp
    /// `0x20048`); callers that want native V2 pass
    /// [`NV_GSYNC_CONTROL_PARAMS_NATIVE_V2`] explicitly (stamp `0x20050`).
    pub unsafe fn NvAPI_GSync_GetControlParameters;
}

nvapi! {
    pub type GSync_SetControlParametersFn = extern "C" fn(hNvGSyncDevice: NvGSyncDeviceHandle, pGsyncControls: *mut NV_GSYNC_CONTROL_PARAMS) -> NvAPI_Status;

    /// This API sets control parameters as defined in [NV_GSYNC_CONTROL_PARAMS].
    ///
    /// # VERSION GATE (Windows 621.40 handler `0x1803B7E20`)
    ///
    /// Same stamp ladder as [`NvAPI_GSync_GetControlParameters`]: exact native
    /// `0x10048` (V1, 72 B) / `0x20050` (V2, 80 B) plus legacy low-16
    /// wildcard tiers `{0x40, 0x48}`; other stamps return
    /// `NVAPI_INCOMPATIBLE_STRUCT_VERSION (-9)`. The handler allocates and
    /// converts through a temporary 0x50-byte native V2 buffer when the caller
    /// supplies a legacy layout. [`NV_GSYNC_CONTROL_PARAMS`] aliases the
    /// documented legacy V2 tier (default stamp `0x20048`).
    pub unsafe fn NvAPI_GSync_SetControlParameters;
}

nvenum! {
    pub enum NVAPI_GSYNC_DELAY_TYPE / GSyncDelayType {
        NVAPI_GSYNC_DELAY_TYPE_UNKNOWN / Unknown = 0,
        NVAPI_GSYNC_DELAY_TYPE_SYNC_SKEW / SyncSkew = 1,
        NVAPI_GSYNC_DELAY_TYPE_STARTUP / Startup = 2,
    }
}

nvapi! {
    pub type GSync_AdjustSyncDelayFn = extern "C" fn(hNvGSyncDevice: NvGSyncDeviceHandle, delayType: NVAPI_GSYNC_DELAY_TYPE, pGsyncDelay: *mut NV_GSYNC_DELAY, syncSteps: *mut u32) -> NvAPI_Status;

    /// This API adjusts the skew and startDelay to the closest possible values.
    ///
    /// Use this API before calling [NvAPI_GSync_SetControlParameters] for skew or startDelay.
    pub unsafe fn NvAPI_GSync_AdjustSyncDelay;
}

nvstruct! {
    /// Used in [NvAPI_GSync_GetSyncStatus]\(\).
    pub struct NV_GSYNC_STATUS {
        /// Version of the structure
        pub version: NvVersion,
        /// Is timing in sync?
        pub bIsSynced: BoolU32,
        /// Does the phase of the timing signal from the GPU = the phase of the master sync signal?
        pub bIsStereoSynced: BoolU32,
        /// Is the sync signal available?
        pub bIsSyncSignalAvailable: BoolU32,
    }
}

nvversion! { @NV_GSYNC_STATUS(1) }

nvapi! {
    pub type GSync_GetSyncStatusFn = extern "C" fn(hNvGSyncDevice: NvGSyncDeviceHandle, hPhysicalGpu: NvPhysicalGpuHandle, status: *mut NV_GSYNC_STATUS) -> NvAPI_Status;

    /// This API queries the sync status of a GPU - timing, stereosync and sync signal availability.
    pub unsafe fn NvAPI_GSync_GetSyncStatus;
}

pub const NVAPI_MAX_RJ45_PER_GSYNC: usize = 2;

nvenum! {
    /// Used in [NV_GSYNC_STATUS_PARAMS].
    pub enum NVAPI_GSYNC_RJ45_IO / GSyncRJ45Configuration {
        NVAPI_GSYNC_RJ45_OUTPUT / Output = 0,
        NVAPI_GSYNC_RJ45_INPUT / Input = 1,
        /// This field is used to notify that the framelock is not actually present.
        NVAPI_GSYNC_RJ45_UNUSED / Unused = 2,
    }
}

nvstruct! {
    /// Used in [NvAPI_GSync_GetStatusParameters]\(\).
    pub struct NV_GSYNC_STATUS_PARAMS_V1 {
        pub version: NvVersion,
        /// The refresh rate
        pub refreshRate: u32,
        /// Configured as input / output
        pub RJ45_IO: [NVAPI_GSYNC_RJ45_IO; NVAPI_MAX_RJ45_PER_GSYNC],
        /// Connected to ethernet hub? \[ERRONEOUSLY CONNECTED!\]
        pub RJ45_Ethernet: [u32; NVAPI_MAX_RJ45_PER_GSYNC],
        /// Incoming house sync frequency in Hz
        pub houseSyncIncoming: u32,
        /// Is house sync connected?
        pub bHouseSync: BoolU32,
    }
}

nvstruct! {
    pub struct NV_GSYNC_STATUS_PARAMS_V2 {
        #[nv_inherit]
        #[nv_version_field]
        pub v1: NV_GSYNC_STATUS_PARAMS_V1,
        /// Valid only for P2061 board.
        ///
        /// If set to 1, it means that this P2061 board receives input from another P2061 board.
        pub bInternalSlave: BoolU32,
    }
}

nvversion! { NV_GSYNC_STATUS_PARAMS_V1(1) }
nvversion! { @=NV_GSYNC_STATUS_PARAMS NV_GSYNC_STATUS_PARAMS_V2(2) }

nvapi! {
    pub type GSync_GetStatusParametersFn = extern "C" fn(hNvGSyncDevice: NvGSyncDeviceHandle, pStatusParams: *mut NV_GSYNC_STATUS_PARAMS) -> NvAPI_Status;

    /// This API queries for sync status parameters as defined in [NV_GSYNC_STATUS_PARAMS].
    pub unsafe fn NvAPI_GSync_GetStatusParameters;
}

#[cfg(test)]
mod gsync_layout_tests {
    use super::*;
    use crate::handles::NvGSyncDeviceHandle;
    use crate::nvapi::StructVersion;
    use crate::status::NvAPI_Status;
    use core::mem::{offset_of, size_of};

    #[test]
    fn capabilities_legacy_and_native_tiers() {
        assert_eq!(size_of::<NV_GSYNC_CAPABILITIES_V1>(), 0x10);
        assert_eq!(size_of::<NV_GSYNC_CAPABILITIES_V2>(), 0x14);
        assert_eq!(size_of::<NV_GSYNC_CAPABILITIES_V3>(), 0x1C);
        assert_eq!(size_of::<NV_GSYNC_CAPABILITIES_NATIVE_V1>(), 0x24);
        assert_eq!(size_of::<NV_GSYNC_CAPABILITIES_NATIVE_V2>(), 0x28);
        assert_eq!(size_of::<NV_GSYNC_CAPABILITIES_NATIVE_V3>(), 0x30);
        assert_eq!(size_of::<NV_GSYNC_CAPABILITIES>(), 0x1C);

        assert_eq!(NV_GSYNC_CAPABILITIES_V1_STAMP, 0x0001_0010);
        assert_eq!(NV_GSYNC_CAPABILITIES_V2_STAMP, 0x0002_0014);
        assert_eq!(NV_GSYNC_CAPABILITIES_V3_STAMP, 0x0003_001C);
        assert_eq!(NV_GSYNC_CAPABILITIES_NATIVE_V1_STAMP, 0x0001_0024);
        assert_eq!(NV_GSYNC_CAPABILITIES_NATIVE_V2_STAMP, 0x0002_0028);
        assert_eq!(NV_GSYNC_CAPABILITIES_NATIVE_V3_STAMP, 0x0003_0030);

        assert_eq!(
            <NV_GSYNC_CAPABILITIES_V3 as StructVersion<3>>::NVAPI_VERSION.data,
            0x0003_001C
        );
        assert_eq!(
            <NV_GSYNC_CAPABILITIES_NATIVE_V1 as StructVersion<1>>::NVAPI_VERSION.data,
            0x0001_0024
        );
        assert_eq!(
            <NV_GSYNC_CAPABILITIES_NATIVE_V2 as StructVersion<2>>::NVAPI_VERSION.data,
            0x0002_0028
        );
        assert_eq!(
            <NV_GSYNC_CAPABILITIES_NATIVE_V3 as StructVersion<3>>::NVAPI_VERSION.data,
            0x0003_0030
        );
        assert_eq!(NV_GSYNC_CAPABILITIES::default().version.data, 0x0003_001C);
        assert_eq!(
            NV_GSYNC_CAPABILITIES_NATIVE_V3::default().version.data,
            0x0003_0030
        );
    }

    #[test]
    fn control_params_legacy_and_native_tiers() {
        assert_eq!(size_of::<NV_GSYNC_CONTROL_PARAMS_V1>(), 0x40);
        assert_eq!(size_of::<NV_GSYNC_CONTROL_PARAMS_V2>(), 0x48);
        assert_eq!(size_of::<NV_GSYNC_CONTROL_PARAMS_NATIVE_V1>(), 0x48);
        assert_eq!(size_of::<NV_GSYNC_CONTROL_PARAMS_NATIVE_V2>(), 0x50);
        assert_eq!(size_of::<NV_GSYNC_CONTROL_PARAMS>(), 0x48);

        assert_eq!(offset_of!(NV_GSYNC_CONTROL_PARAMS_V1, polarity), 0x04);
        assert_eq!(offset_of!(NV_GSYNC_CONTROL_PARAMS_V1, vmode), 0x08);
        assert_eq!(offset_of!(NV_GSYNC_CONTROL_PARAMS_V1, interval), 0x0C);
        assert_eq!(offset_of!(NV_GSYNC_CONTROL_PARAMS_V1, source), 0x10);
        assert_eq!(offset_of!(NV_GSYNC_CONTROL_PARAMS_V1, flags), 0x14);
        assert_eq!(offset_of!(NV_GSYNC_CONTROL_PARAMS_V1, syncSkew), 0x18);
        assert_eq!(offset_of!(NV_GSYNC_CONTROL_PARAMS_V1, startupDelay), 0x2C);

        assert_eq!(
            offset_of!(NV_GSYNC_CONTROL_PARAMS_V2, multiplyDivideMode),
            0x40
        );
        assert_eq!(
            offset_of!(NV_GSYNC_CONTROL_PARAMS_V2, multiplyDivideValue),
            0x44
        );
        assert_eq!(
            offset_of!(NV_GSYNC_CONTROL_PARAMS, multiplyDivideMode),
            0x40
        );
        assert_eq!(
            offset_of!(NV_GSYNC_CONTROL_PARAMS, multiplyDivideValue),
            0x44
        );

        assert_eq!(offset_of!(NV_GSYNC_CONTROL_PARAMS_NATIVE_V1, version), 0x00);
        assert_eq!(offset_of!(NV_GSYNC_CONTROL_PARAMS_NATIVE_V1, payload), 0x04);
        assert_eq!(offset_of!(NV_GSYNC_CONTROL_PARAMS_NATIVE_V2, version), 0x00);
        assert_eq!(offset_of!(NV_GSYNC_CONTROL_PARAMS_NATIVE_V2, payload), 0x04);
        assert_eq!(
            offset_of!(NV_GSYNC_CONTROL_PARAMS_NATIVE_V2, multiplyDivideMode),
            0x48
        );
        assert_eq!(
            offset_of!(NV_GSYNC_CONTROL_PARAMS_NATIVE_V2, multiplyDivideValue),
            0x4C
        );

        assert_eq!(NV_GSYNC_CONTROL_PARAMS_V1_STAMP, 0x0001_0040);
        assert_eq!(NV_GSYNC_CONTROL_PARAMS_V2_STAMP, 0x0002_0048);
        assert_eq!(NV_GSYNC_CONTROL_PARAMS_NATIVE_V1_STAMP, 0x0001_0048);
        assert_eq!(NV_GSYNC_CONTROL_PARAMS_NATIVE_V2_STAMP, 0x0002_0050);
        assert_eq!(
            <NV_GSYNC_CONTROL_PARAMS as StructVersion<2>>::NVAPI_VERSION.data,
            0x0002_0048
        );
        assert_eq!(
            <NV_GSYNC_CONTROL_PARAMS_NATIVE_V1 as StructVersion<1>>::NVAPI_VERSION.data,
            0x0001_0048
        );
        assert_eq!(
            <NV_GSYNC_CONTROL_PARAMS_NATIVE_V2 as StructVersion<2>>::NVAPI_VERSION.data,
            0x0002_0050
        );
        assert_eq!(NV_GSYNC_CONTROL_PARAMS::default().version.data, 0x0002_0048);
    }

    #[test]
    fn display_and_gpu_tiers() {
        assert_eq!(size_of::<NV_GSYNC_GPU>(), 0x28);
        assert_eq!(NV_GSYNC_GPU_V1_STAMP, 0x0001_0028);
        assert_eq!(NV_GSYNC_GPU::default().version.data, 0x0001_0028);

        assert_eq!(size_of::<NV_GSYNC_DISPLAY_V1>(), 0x10);
        assert_eq!(offset_of!(NV_GSYNC_DISPLAY_V1, version), 0x00);
        assert_eq!(offset_of!(NV_GSYNC_DISPLAY_V1, displayId), 0x04);
        assert_eq!(offset_of!(NV_GSYNC_DISPLAY_V1, isMasterable), 0x08);
        assert_eq!(offset_of!(NV_GSYNC_DISPLAY_V1, syncState), 0x0C);
        assert_eq!(size_of::<NV_GSYNC_DISPLAY_V2>(), 0x60);
        assert_eq!(offset_of!(NV_GSYNC_DISPLAY_V2, version), 0x00);
        assert_eq!(offset_of!(NV_GSYNC_DISPLAY_V2, displayId), 0x04);
        assert_eq!(offset_of!(NV_GSYNC_DISPLAY_V2, isMasterable), 0x08);
        assert_eq!(offset_of!(NV_GSYNC_DISPLAY_V2, syncState), 0x0C);
        assert_eq!(offset_of!(NV_GSYNC_DISPLAY_V2, payload), 0x10);
        assert_eq!(size_of::<NV_GSYNC_DISPLAY>(), 0x10);
        assert_eq!(NV_GSYNC_DISPLAY_V1_STAMP, 0x0001_0010);
        assert_eq!(NV_GSYNC_DISPLAY_V2_STAMP, 0x0002_0060);
        assert_eq!(
            <NV_GSYNC_DISPLAY_V1 as StructVersion<1>>::NVAPI_VERSION.data,
            0x0001_0010
        );
        assert_eq!(
            <NV_GSYNC_DISPLAY_V2 as StructVersion<2>>::NVAPI_VERSION.data,
            0x0002_0060
        );
        assert_eq!(
            <NV_GSYNC_DISPLAY as StructVersion<1>>::NVAPI_VERSION.data,
            0x0001_0010
        );
        assert_eq!(NV_GSYNC_DISPLAY::default().version.data, 0x0001_0010);
        assert_eq!(NV_GSYNC_DISPLAY_V2::default().version.data, 0x0002_0060);
    }

    #[test]
    fn get_topology_abi_takes_display_count_pointer() {
        extern "C" fn expected_sig(
            _h: NvGSyncDeviceHandle,
            _gpu_count: *mut u32,
            _gpus: *mut NV_GSYNC_GPU,
            _display_count: *mut u32,
            _displays: *mut NV_GSYNC_DISPLAY,
        ) -> NvAPI_Status {
            0
        }
        let _: GSync_GetTopologyFn = expected_sig;
    }
}
