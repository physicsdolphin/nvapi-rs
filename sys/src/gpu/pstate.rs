use crate::gpu::clock;
use crate::prelude_::*;

pub const NVAPI_MAX_GPU_PSTATE20_PSTATES: usize = 16;
pub const NVAPI_MAX_GPU_PSTATE20_CLOCKS: usize = 8;
pub const NVAPI_MAX_GPU_PSTATE20_BASE_VOLTAGES: usize = 4;

nvstruct! {
    pub struct NV_GPU_DYNAMIC_PSTATES_INFO_EX_UTILIZATION {
        /// Set if this utilization domain is present on this GPU
        pub bIsPresent: BoolU32,
        /// Percentage of time where the domain is considered busy in the last 1 second interval
        pub percentage: u32,
    }
}

pub const NVAPI_MAX_GPU_UTILIZATIONS: usize = 8;

nvstruct! {
    /// Used in NvAPI_GPU_GetDynamicPstatesInfoEx().
    pub struct NV_GPU_DYNAMIC_PSTATES_INFO_EX {
        /// Structure version
        pub version: NvVersion,
        /// bit 0 indicates if the dynamic Pstate is enabled or not
        pub flags: u32,
        pub utilization: Array<[NV_GPU_DYNAMIC_PSTATES_INFO_EX_UTILIZATION; NVAPI_MAX_GPU_UTILIZATIONS]>,
    }
}

impl NV_GPU_DYNAMIC_PSTATES_INFO_EX {
    pub fn flag_enabled(&self) -> bool {
        self.flags & 1 != 0
    }
}

nvenum! {
    /// Domain index into NV_GPU_DYNAMIC_PSTATES_INFO_EX.utilization.
    ///
    /// Definition missing from the nvapi headers for some reason.
    pub enum NV_GPU_UTILIZATION_DOMAIN_ID / UtilizationDomain {
        NVAPI_GPU_UTILIZATION_DOMAIN_GPU / Graphics = 0,
        NVAPI_GPU_UTILIZATION_DOMAIN_FB / FrameBuffer = 1,
        NVAPI_GPU_UTILIZATION_DOMAIN_VID / VideoEngine = 2,
        NVAPI_GPU_UTILIZATION_DOMAIN_BUS / BusInterface = 3,
    }
}

nvenum_display! {
    UtilizationDomain => {
        FrameBuffer = "Frame Buffer",
        VideoEngine = "Video Engine",
        BusInterface = "Bus Interface",
        _ = _,
    }
}

impl UtilizationDomain {
    pub fn from_clock(c: clock::PublicClockId) -> Option<Self> {
        match c {
            clock::PublicClockId::Graphics => Some(UtilizationDomain::Graphics),
            clock::PublicClockId::Memory => Some(UtilizationDomain::FrameBuffer),
            clock::PublicClockId::Video => Some(UtilizationDomain::VideoEngine),
            _ => None,
        }
    }
}

nvversion! { @NV_GPU_DYNAMIC_PSTATES_INFO_EX(1) }

nvapi! {
    pub type GPU_GetDynamicPstatesInfoExFn = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, pDynamicPstatesInfoEx: *mut NV_GPU_DYNAMIC_PSTATES_INFO_EX) -> NvAPI_Status;

    /// This API retrieves the NV_GPU_DYNAMIC_PSTATES_INFO_EX structure for the specified physical GPU.
    ///
    /// Each domain's info is indexed in the array.  For example:
    /// - pDynamicPstatesInfo->utilization[NVAPI_GPU_UTILIZATION_DOMAIN_GPU] holds the info for the GPU domain.
    ///
    /// There are currently 4 domains for which GPU utilization and dynamic P-State thresholds can be retrieved:
    /// - graphic engine (GPU)
    /// - frame buffer (FB)
    /// - video engine (VID)
    /// - bus interface (BUS)
    pub unsafe fn NvAPI_GPU_GetDynamicPstatesInfoEx;
}

nvenum! {
    pub enum NV_GPU_PERF_PSTATE_ID / PstateId {
        NVAPI_GPU_PERF_PSTATE_P0 / P0 = 0,
        NVAPI_GPU_PERF_PSTATE_P1 / P1 = 1,
        NVAPI_GPU_PERF_PSTATE_P2 / P2 = 2,
        NVAPI_GPU_PERF_PSTATE_P3 / P3 = 3,
        NVAPI_GPU_PERF_PSTATE_P4 / P4 = 4,
        NVAPI_GPU_PERF_PSTATE_P5 / P5 = 5,
        NVAPI_GPU_PERF_PSTATE_P6 / P6 = 6,
        NVAPI_GPU_PERF_PSTATE_P7 / P7 = 7,
        NVAPI_GPU_PERF_PSTATE_P8 / P8 = 8,
        NVAPI_GPU_PERF_PSTATE_P9 / P9 = 9,
        NVAPI_GPU_PERF_PSTATE_P10 / P10 = 10,
        NVAPI_GPU_PERF_PSTATE_P11 / P11 = 11,
        NVAPI_GPU_PERF_PSTATE_P12 / P12 = 12,
        NVAPI_GPU_PERF_PSTATE_P13 / P13 = 13,
        NVAPI_GPU_PERF_PSTATE_P14 / P14 = 14,
        NVAPI_GPU_PERF_PSTATE_P15 / P15 = 15,
        NVAPI_GPU_PERF_PSTATE_UNDEFINED / Undefined = clock::NVAPI_MAX_GPU_PERF_PSTATES,
        NVAPI_GPU_PERF_PSTATE_ALL / All = clock::NVAPI_MAX_GPU_PERF_PSTATES + 1,
    }
}

nvenum_display! {
    PstateId => _
}

nvapi! {
    pub type GPU_GetCurrentPstateFn = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, pCurrentPstate: *mut NV_GPU_PERF_PSTATE_ID) -> NvAPI_Status;

    /// This function retrieves the current performance state (P-State).
    pub unsafe fn NvAPI_GPU_GetCurrentPstate;
}

nvenum! {
    pub enum NV_GPU_PERF_VOLTAGE_INFO_DOMAIN_ID / VoltageInfoDomain {
        NVAPI_GPU_PERF_VOLTAGE_INFO_DOMAIN_CORE / Core = 0,
        // 1 - 15?
        NVAPI_GPU_PERF_VOLTAGE_INFO_DOMAIN_UNDEFINED / Undefined = clock::NVAPI_MAX_GPU_PERF_VOLTAGES,
    }
}

nvenum_display! {
    VoltageInfoDomain => _
}

nvenum! {
    /// Used to identify clock type
    pub enum NV_GPU_PERF_PSTATE20_CLOCK_TYPE_ID / PstateClockType {
        /// Clock domains that use single frequency value within given pstate
        NVAPI_GPU_PERF_PSTATE20_CLOCK_TYPE_SINGLE / Single = 0,
        /// Clock domains that allow range of frequency values within given pstate
        NVAPI_GPU_PERF_PSTATE20_CLOCK_TYPE_RANGE / Range = 1,
    }
}

nvstruct! {
    /// Used to describe both voltage and frequency deltas
    pub struct NV_GPU_PERF_PSTATES20_PARAM_DELTA {
        /// Value of parameter delta (in respective units [kHz, uV])
        pub value: i32,
        /// Min value allowed for parameter delta (in respective units [kHz, uV])
        pub min: i32,
        /// Max value allowed for parameter delta (in respective units [kHz, uV])
        pub max: i32,
    }
}

nvstruct! {
    /// Used to describe single clock entry
    pub struct NV_GPU_PSTATE20_CLOCK_ENTRY_V1 {
        /// ID of the clock domain
        pub domainId: clock::NV_GPU_PUBLIC_CLOCK_ID,
        /// Clock type ID
        pub typeId: NV_GPU_PERF_PSTATE20_CLOCK_TYPE_ID,
        pub bIsEditable: BoolU32,
        /// Current frequency delta from nominal settings in (kHz)
        pub freqDelta_kHz: NV_GPU_PERF_PSTATES20_PARAM_DELTA,
        pub data: NV_GPU_PSTATE20_CLOCK_ENTRY_DATA,
    }
}

#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct NV_GPU_PSTATE20_CLOCK_ENTRY_DATA(NV_GPU_PSTATE20_CLOCK_ENTRY_RANGE);

unsafe impl zerocopy::IntoBytes for NV_GPU_PSTATE20_CLOCK_ENTRY_DATA {
    fn only_derive_is_allowed_to_implement_this_trait()
    where
        Self: Sized,
    {
    }
}
unsafe impl zerocopy::Immutable for NV_GPU_PSTATE20_CLOCK_ENTRY_DATA {
    fn only_derive_is_allowed_to_implement_this_trait()
    where
        Self: Sized,
    {
    }
}
unsafe impl zerocopy::FromBytes for NV_GPU_PSTATE20_CLOCK_ENTRY_DATA {
    fn only_derive_is_allowed_to_implement_this_trait()
    where
        Self: Sized,
    {
    }
}
unsafe impl zerocopy::TryFromBytes for NV_GPU_PSTATE20_CLOCK_ENTRY_DATA {
    fn only_derive_is_allowed_to_implement_this_trait()
    where
        Self: Sized,
    {
    }
    fn is_bit_valid<A>(candidate: zerocopy::Maybe<'_, Self, A>) -> bool
    where
        A: zerocopy::invariant::Alignment,
    {
        // plain old data: every bit pattern is valid
        let _ = candidate;
        true
    }
}
unsafe impl zerocopy::FromZeros for NV_GPU_PSTATE20_CLOCK_ENTRY_DATA {
    fn only_derive_is_allowed_to_implement_this_trait()
    where
        Self: Sized,
    {
    }
}

#[derive(Copy, Clone, Debug)]
pub enum NV_GPU_PSTATE20_CLOCK_ENTRY_DATA_VALUE {
    Single(NV_GPU_PSTATE20_CLOCK_ENTRY_SINGLE),
    Range(NV_GPU_PSTATE20_CLOCK_ENTRY_RANGE),
}

impl NV_GPU_PSTATE20_CLOCK_ENTRY_DATA {
    pub fn get(&self, kind: PstateClockType) -> NV_GPU_PSTATE20_CLOCK_ENTRY_DATA_VALUE {
        match kind {
            PstateClockType::Single => {
                NV_GPU_PSTATE20_CLOCK_ENTRY_DATA_VALUE::Single(NV_GPU_PSTATE20_CLOCK_ENTRY_SINGLE {
                    freq_kHz: self.0.minFreq_kHz,
                })
            }
            PstateClockType::Range => NV_GPU_PSTATE20_CLOCK_ENTRY_DATA_VALUE::Range(self.0),
        }
    }

    pub fn set_single(&mut self, value: NV_GPU_PSTATE20_CLOCK_ENTRY_SINGLE) {
        self.0.minFreq_kHz = value.freq_kHz;
    }

    pub fn set_range(&mut self, value: NV_GPU_PSTATE20_CLOCK_ENTRY_RANGE) {
        self.0 = value;
    }
}

nvstruct! {
    pub struct NV_GPU_PSTATE20_CLOCK_ENTRY_SINGLE {
        /// Clock frequency within given pstate in (kHz)
        pub freq_kHz: u32,
    }
}

nvstruct! {
    pub struct NV_GPU_PSTATE20_CLOCK_ENTRY_RANGE {
        /// Min clock frequency within given pstate in (kHz)
        pub minFreq_kHz: u32,
        /// Max clock frequency within given pstate in (kHz)
        pub maxFreq_kHz: u32,
        /// Voltage domain ID
        pub domainId: NV_GPU_PERF_VOLTAGE_INFO_DOMAIN_ID,
        /// Minimum value in (uV) required for this clock
        pub minVoltage_uV: u32,
        /// Maximum value in (uV) required for this clock
        pub maxVoltage_uV: u32,
    }
}

nvstruct! {
    pub struct NV_GPU_PERF_PSTATE20_BASE_VOLTAGE_ENTRY_V1 {
        /// ID of the voltage domain
        pub domainId: NV_GPU_PERF_VOLTAGE_INFO_DOMAIN_ID,
        pub bIsEditable: BoolU32,
        /// Current base voltage settings in \[uV\]
        pub volt_uV: u32,
        /// Current base voltage delta from nominal settings in \[uV\]
        pub voltDelta_uV: NV_GPU_PERF_PSTATES20_PARAM_DELTA,
    }
}

nvstruct! {
    /// Performance state (P-State) settings
    pub struct NV_GPU_PERF_PSTATES20_PSTATE {
        /// ID of the P-State
        pub pstateId: NV_GPU_PERF_PSTATE_ID,
        /// Value must be 0 or 1.
        /// These bits are reserved for future use (must be always 0)
        pub bIsEditable: BoolU32,
        /// Array of clock entries
        /// Valid index range is 0 to numClocks-1
        pub clocks: Array<[NV_GPU_PSTATE20_CLOCK_ENTRY_V1; NVAPI_MAX_GPU_PSTATE20_CLOCKS]>,
        /// Array of baseVoltage entries
        /// Valid index range is 0 to numBaseVoltages-1
        pub baseVoltages: Array<[NV_GPU_PERF_PSTATE20_BASE_VOLTAGE_ENTRY_V1; NVAPI_MAX_GPU_PSTATE20_BASE_VOLTAGES]>,
    }
}

nvstruct! {
    /// Used in NvAPI_GPU_GetPstates20() interface call.
    pub struct NV_GPU_PERF_PSTATES20_INFO_V1 {
        /// Version info of the structure (`NV_GPU_PERF_PSTATES20_INFO_VER<n>`)
        pub version: NvVersion,
        pub bIsEditable: BoolU32,
        /// Number of populated pstates
        pub numPstates: u32,
        /// Number of populated clocks (per pstate)
        pub numClocks: u32,
        /// Number of populated base voltages (per pstate)
        pub numBaseVoltages: u32,
        /// Performance state (P-State) settings
        /// Valid index range is 0 to numPstates-1
        pub pstates: Array<[NV_GPU_PERF_PSTATES20_PSTATE; NVAPI_MAX_GPU_PSTATE20_PSTATES]>,
    }
}

nvstruct! {
    /// Used in NvAPI_GPU_GetPstates20() interface call.
    pub struct NV_GPU_PERF_PSTATES20_INFO_V2 {
        #[nv_inherit]
        #[nv_version_field]
        pub v1: NV_GPU_PERF_PSTATES20_INFO_V1,
        /// Number of populated voltages
        pub numVoltages: u32,
        /// OV settings - Please refer to NVIDIA over-volting recommendation to understand impact of this functionality
        /// Valid index range is 0 to numVoltages-1
        ///
        /// nvapioc (reverse/nvapioc-master) demonstrates a working pstate-less
        /// over-voltage write through this segment alone: numPStates=0,
        /// overVoltage.numVoltages=1, voltages[0] = {domainId: 0,
        /// voltageDeltaUV: offset} with the V2 version magic — no pstates[]
        /// entries needed for a global core over-voltage delta.
        pub voltages: Array<[NV_GPU_PERF_PSTATE20_BASE_VOLTAGE_ENTRY_V1; NVAPI_MAX_GPU_PSTATE20_BASE_VOLTAGES]>,
    }
}

nvversion! { NV_GPU_PERF_PSTATES20_INFO_V1(1) }
nvversion! { NV_GPU_PERF_PSTATES20_INFO_V2(2) }
nvversion! { @=NV_GPU_PERF_PSTATES20_INFO NV_GPU_PERF_PSTATES20_INFO_V2(3) }

#[cfg(test)]
mod pstates20_size_tests {
    /// Layout guard for the `GetPstates20` version cascade
    /// (`PhysicalGpu::pstates`): V2 stamped version 3 (7416 bytes, magic
    /// `0x31CF8`) is the variant EVGA Precision X1 drives and the one the
    /// R610.74 driver ACCEPTS and fills (live-verified RTX 4060 Laptop,
    /// 2026-08-25, examples/probe_fanpolicies_getinfo_pstates20v3.rs): 5
    /// pstates x 3 clock domains, 456-byte pstate records (16 slots). V1 is
    /// the same records without the over-voltage array (7316 = 7416 - 100).
    /// Keep these pinned so the fallback magics (`0x21CF8` / `0x11C94`)
    /// cannot silently drift.
    #[test]
    fn pstates20_layout_sizes() {
        use crate::api::NV_GPU_PERF_PSTATES20_PSTATE;
        use crate::api::{NV_GPU_PERF_PSTATES20_INFO_V1, NV_GPU_PERF_PSTATES20_INFO_V2};
        assert_eq!(std::mem::size_of::<NV_GPU_PERF_PSTATES20_PSTATE>(), 456);
        assert_eq!(std::mem::size_of::<NV_GPU_PERF_PSTATES20_INFO_V1>(), 7316);
        assert_eq!(std::mem::size_of::<NV_GPU_PERF_PSTATES20_INFO_V2>(), 7416);
        assert_eq!(
            3u32 << 16 | std::mem::size_of::<NV_GPU_PERF_PSTATES20_INFO_V2>() as u32,
            0x31CF8
        );
    }
}

nvapi! {
    pub type GPU_GetPstates20Fn = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, pPstatesInfo: *mut NV_GPU_PERF_PSTATES20_INFO) -> NvAPI_Status;

    /// This API retrieves all performance states (P-States) 2.0 information.
    ///
    /// P-States are GPU active/executing performance capability states.
    /// They range from P0 to P15, with P0 being the highest performance state,
    /// and P15 being the lowest performance state. Each P-State, if available,
    /// maps to a performance level. Not all P-States are available on a given system.
    /// The definition of each P-States are currently as follow:
    /// - P0/P1 - Maximum 3D performance
    /// - P2/P3 - Balanced 3D performance-power
    /// - P8 - Basic HD video playback
    /// - P10 - DVD playback
    /// - P12 - Minimum idle power consumption
    pub unsafe fn NvAPI_GPU_GetPstates20;
}

// Legacy PstatesInfo API (deprecated since R304, for Maxwell V1 / Kepler and earlier GPUs)
// Structs per NVIDIA nvapi.h docs

nvstruct! {
    pub struct NV_GPU_PERF_PSTATES_INFO_V1_CLOCK {
        pub domainId: clock::NV_GPU_PUBLIC_CLOCK_ID,
        pub flags: u32,
        pub freq: u32,
    }
}

nvstruct! {
    pub struct NV_GPU_PERF_PSTATES_INFO_V1_PSTATE {
        pub pstateId: NV_GPU_PERF_PSTATE_ID,
        pub flags: u32,
        pub clocks: Array<[NV_GPU_PERF_PSTATES_INFO_V1_CLOCK; clock::NVAPI_MAX_GPU_PERF_CLOCKS]>,
    }
}

nvstruct! {
    pub struct NV_GPU_PERF_PSTATES_INFO_V1 {
        pub version: NvVersion,
        pub flags: u32,
        pub numPstates: u32,
        pub numClocks: u32,
        pub pstates: Array<[NV_GPU_PERF_PSTATES_INFO_V1_PSTATE; clock::NVAPI_MAX_GPU_PERF_PSTATES]>,
    }
}

nvversion! { NV_GPU_PERF_PSTATES_INFO_V1(1) }

nvstruct! {
    pub struct NV_GPU_PERF_PSTATES_INFO_V2_VOLTAGE {
        pub domainId: NV_GPU_PERF_VOLTAGE_INFO_DOMAIN_ID,
        pub flags: u32,
        pub mvolt: u32,
    }
}

nvstruct! {
    pub struct NV_GPU_PERF_PSTATES_INFO_V2_PSTATE {
        pub pstateId: NV_GPU_PERF_PSTATE_ID,
        pub flags: u32,
        pub clocks: Array<[NV_GPU_PERF_PSTATES_INFO_V1_CLOCK; clock::NVAPI_MAX_GPU_PERF_CLOCKS]>,
        pub voltages: Array<[NV_GPU_PERF_PSTATES_INFO_V2_VOLTAGE; clock::NVAPI_MAX_GPU_PERF_VOLTAGES]>,
    }
}

nvstruct! {
    pub struct NV_GPU_PERF_PSTATES_INFO_V2 {
        pub version: NvVersion,
        pub flags: u32,
        pub numPstates: u32,
        pub numClocks: u32,
        pub numVoltages: u32,
        pub pstates: Array<[NV_GPU_PERF_PSTATES_INFO_V2_PSTATE; clock::NVAPI_MAX_GPU_PERF_PSTATES]>,
    }
}

nvversion! { NV_GPU_PERF_PSTATES_INFO_V2(2) }
nvversion! { @=NV_GPU_PERF_PSTATES_INFO NV_GPU_PERF_PSTATES_INFO_V2(3) }

/// Stamp of the legacy V1 `NV_GPU_PERF_PSTATES_INFO_V1` (version 1,
/// 0x1890 B = 6288 B). Accepted by `GetPstatesInfo`/`GetPstatesInfoEx`, but
/// NOT accepted by `NvAPI_GPU_SetPstatesInfo` (the 621.40 handler
/// `0x1801D9B90` masks to exactly `0x22494`/`0x32494`, so `0x11890` returns
/// `-9`).
pub const NV_GPU_PERF_PSTATES_INFO_V1_STAMP: u32 = 0x0001_1890;
/// Accepted V2 stamp for `NvAPI_GPU_SetPstatesInfo` (version 2, 0x2494 B =
/// 9364 B, `NV_GPU_PERF_PSTATES_INFO_V2`).
pub const NV_GPU_PERF_PSTATES_INFO_V2_STAMP: u32 = 0x0002_2494;
/// Accepted V3 stamp for `NvAPI_GPU_SetPstatesInfo` (version 3, 0x2494 B =
/// 9364 B, preferred/Default `NV_GPU_PERF_PSTATES_INFO` alias).
pub const NV_GPU_PERF_PSTATES_INFO_V3_STAMP: u32 = 0x0003_2494;

nvapi! {
    pub type GPU_GetPstatesInfoExFn = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, pPerfPstatesInfo: *mut NV_GPU_PERF_PSTATES_INFO, inputFlags: u32) -> NvAPI_Status;

    /// Linux shim handler 0x1c200 expects `(h, pInfo, flags)`: it loads the
    /// version stamp from x1 (the struct pointer) and reads `inputFlags`
    /// from w2. Raw live probes: `(g, BUF, 0)` returns rc0 for stamps
    /// 0x11890/0x22494/0x32494, while `(g, 0, BUF)` returns -5.
    pub unsafe fn NvAPI_GPU_GetPstatesInfoEx;
}

nvapi! {
    pub type GPU_SetPstatesInfoFn = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, pPerfPstatesInfo: *const NV_GPU_PERF_PSTATES_INFO) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_SetPstatesInfo` (ID `0xcdf27911`;
    /// family `Set`).
    ///
    /// ABI correction (621.40 handler `0x1801D9B90`): the handler maps
    /// `rsi = rdx` (`0x1801D9BA9`) and reads the caller struct through RSI
    /// (`mov ecx, dword ptr [rsi]` at `0x1801D9D3E`, then
    /// `lea eax, [rcx - 0x22494]; test eax, 0xfffeffff` at
    /// `0x1801D9D40`/`0x1801D9D46`). It never reads incoming R8. The legacy
    /// 3-arg `(h, inputFlags: u32, pInfo)` placeholder put a scalar in RDX
    /// and the struct in R8, so the handler dereferenced the wrong register.
    /// This wrapper now uses the 2-arg handler ABI
    /// `(hPhysicalGPU, pPerfPstatesInfo: *const NV_GPU_PERF_PSTATES_INFO)`;
    /// SetPstatesInfo has no inputFlags argument.
    ///
    /// Accepted caller stamps (gate at +0): `0x22494` (V2) and `0x32494`
    /// (V3), both 9364 B (`NV_GPU_PERF_PSTATES_INFO_V2`); the V1 stamp
    /// `0x11890` is rejected with `-9` by this handler even though
    /// GetPstatesInfo/GetPstatesInfoEx accept it. The default alias
    /// `NV_GPU_PERF_PSTATES_INFO` stamps V3 `0x32494`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGPU` is a valid handle, and `pPerfPstatesInfo` points to a
    /// zero-initialized `NV_GPU_PERF_PSTATES_INFO` whose version stamps
    /// `0x22494` or `0x32494`. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_SetPstatesInfo;
}

nvapi! {
    pub type GPU_EnableOverclockedPstatesFn = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, enable: u32) -> NvAPI_Status;

    /// Enable/disable overclocked pstates (allow P0 to exceed factory clocks).
    /// 2-arg signature confirmed by RE of HYDRA 2.2B PRO (nvapioc.cpp):
    /// `movzx edx, dl` before the indirect call + log string
    /// "NvAPI_GPU_EnableOverclockedPstates(h, enabled ? 1 : 0)".
    /// On 50-series this is the extended memory-OC-range unlock (call before SetPstates20).
    pub unsafe fn NvAPI_GPU_EnableOverclockedPstates;
}

nvapi! {
    pub type GPU_EnableDynamicPstatesFn = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, enable: u32) -> NvAPI_Status;

    /// Enable/disable dynamic pstate switching (NDA 0xFA579A0F). 2-arg
    /// signature `(h, enable)` confirmed by nvapioc.cpp:
    /// `NvAPI_GPU_EnableDynamicPstates(h, enabled ? 1 : 0)`. enable=0 is
    /// the likely RELEASE for a force-locked pstate (SetForcePstate has no
    /// unlock path of its own). May return NotSupported on some SKUs.
    pub unsafe fn NvAPI_GPU_EnableDynamicPstates;
}

nvapi! {
    pub type GPU_SetClocksShmooFn = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, enable: u32) -> NvAPI_Status;

    /// Undocumented (ID 0x1AB0724B, from nvidiaInspector's legacy OC
    /// family). Fermi-era "Shmoo" clock-mode toggle. Signature unverified —
    /// declared as `(h, enable)` like the sibling Enable* toggles; expect
    /// NotSupported on modern drivers. Bound for completeness only.
    pub unsafe fn NvAPI_GPU_SetClocksShmoo;
}

/// Undocumented API
pub mod undocumented {
    use crate::prelude_::*;

    nvapi! {
        pub type GPU_SetPstates20Fn = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, pPstatesInfo: *const super::NV_GPU_PERF_PSTATES20_INFO) -> NvAPI_Status;

        /// Undocumented private API
        pub unsafe fn NvAPI_GPU_SetPstates20;
    }

    // Pstate client limits (Kepler-era, undocumented)
    // Struct layout is reverse-engineered and may vary by driver version

    nvstruct! {
        pub struct NV_GPU_PSTATE_CLIENT_LIMIT {
            pub pstateId: super::NV_GPU_PERF_PSTATE_ID,
            pub minLevel: u32,
            pub maxLevel: u32,
        }
    }

    nvstruct! {
        pub struct NV_GPU_PSTATE_CLIENT_LIMITS_V1 {
            pub version: NvVersion,
            pub numLimits: u32,
            pub limits: Array<[NV_GPU_PSTATE_CLIENT_LIMIT; super::NVAPI_MAX_GPU_PSTATE20_PSTATES]>,
        }
    }

    nvversion! { @=NV_GPU_PSTATE_CLIENT_LIMITS NV_GPU_PSTATE_CLIENT_LIMITS_V1(1) }

    /// Linux shim handler 0x1a2e0 expects `(h, selector, pOut)` with
    /// selector in `{1, 2}` and `pOut` a `*mut u32`. The historical 2-arg
    /// struct form returns -5 (INVALID_ARGUMENT); live 3-arg probes return
    /// rc0 for both selectors.
    pub const NVAPI_GPU_PSTATE_CLIENT_LIMIT_SELECTOR_FIRST: u32 = 1;
    pub const NVAPI_GPU_PSTATE_CLIENT_LIMIT_SELECTOR_SECOND: u32 = 2;
    /// SetPstateClientLimits handler 0x1a3f0 accepts selectors `{1, 2, 3}`;
    /// selector 3 issues two RM opcode-0x57 writes.
    pub const NVAPI_GPU_SET_PSTATE_CLIENT_LIMIT_SELECTOR_COUNT: u32 = 3;

    nvapi! {
        pub type GPU_GetPstateClientLimitsFn = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, selector: u32, pOut: *mut u32) -> NvAPI_Status;

        pub unsafe fn NvAPI_GPU_GetPstateClientLimits;
    }

    nvapi! {
        pub type GPU_SetPstateClientLimitsFn = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, selector: u32, pstate: u32) -> NvAPI_Status;

        pub unsafe fn NvAPI_GPU_SetPstateClientLimits;
    }

    nvapi! {
        pub type GPU_SetForcePstateFn = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, pstate: u32, setType: u32) -> NvAPI_Status;

        /// Undocumented (NDA, ID 0x025BFB10). Force the GPU into a given
        /// P-State. 2-arg-plus-setType signature from the nvapioc tool
        /// (reverse/nvapioc-master/Source/main.cpp): it calls
        /// `NvAPI_GPU_SetPstate(handle, pState, 2)`. Live-tested on 4060L:
        /// set_type 0/1/2 ALL force-lock the pstate — NONE release. This
        /// API only forces; to unlock use SetPstateClientLimits (0xFDFC7D49)
        /// or EnableDynamicPstates (both wrapped). Thermspy also resolves
        /// this ID. Sibling SetForcePstateEx 0xE7B1198D is wrapped with its
        /// real 4-arg (flags) signature.
        pub unsafe fn NvAPI_GPU_SetForcePstate;
    }

    nvapi! {
        pub type GPU_SetForcePstateExFn = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, pstate: u32, setType: u32, flags: u32) -> NvAPI_Status;

        /// Handler 0x1ac00 consumes w3 (`flags`) as a fourth argument: it
        /// tests bit0 and ORs it into the request block at +72. The base
        /// SetForcePstate thunk supplies w3 = 0, so the 3-arg base call is
        /// already correct.
        ///
        /// Undocumented (NDA, ID 0xE7B1198D). Extended sibling of
        /// [`NvAPI_GPU_SetForcePstate`] — one extra flag bit (`flags` bit0)
        /// vs the base call, no min/max fields. Force-only (no release
        /// path), like the base call. Sibling SetPstateClientLimits
        /// 0xFDFC7D49 is the release path.
        pub unsafe fn NvAPI_GPU_SetForcePstateEx;
    }
}

// --- Private pstates-2.0 delta table (the "plane A" storage that governs the
// frequency-request ceiling; the public SetPstates20 validates against it and
// writes it via these two IDs on consumer cards) ---

/// Accepted V1 caller stamp for `GetPstates20Private` / `SetPstates20Private`
/// (621.40 handlers `0x1801D72A0` / `0x18015F4B0`): version 1, size 0x3C94 B
/// (15508 B), decimal `81044` (safe-layer `PSTATE20_PRIVATE_STAMP_BASE`).
pub const NV_GPU_PSTATE20_PRIVATE_V1_STAMP: u32 = 0x0001_3C94;
/// Accepted V2 caller stamp (extended tail): version 2, size 0x3D98 B
/// (15768 B), decimal `146840` (safe-layer
/// `PSTATE20_PRIVATE_STAMP_EXTENDED`). Default tier.
pub const NV_GPU_PSTATE20_PRIVATE_V2_STAMP: u32 = 0x0002_3D98;
/// Size of the V1 caller table in bytes (0x3C94 = 15508).
pub const NV_GPU_PSTATE20_PRIVATE_V1_SIZE: usize = 0x3C94;
/// Size of the V2 extended-tail caller table in bytes (0x3D98 = 15768).
pub const NV_GPU_PSTATE20_PRIVATE_V2_SIZE: usize = 0x3D98;
/// Handler extended-tail threshold: stamps `>= 0x21CF8` take the extended
/// branch (`0x1801D754A` in GET, `0x18015F727` in SET); this is a branch
/// selector, not an additional accepted stamp.
pub const NV_GPU_PSTATE20_PRIVATE_EXTENDED_TAIL_THRESHOLD: u32 = 0x0002_1CF8;
/// Offset of the extended field written for stamps `>= threshold`
/// (`[rdi+0x3C94]` in GET).
pub const NV_GPU_PSTATE20_PRIVATE_EXTENDED_TAIL_OFFSET: usize = 0x3C94;

// Private pstates-2.0 table V1 (stamp `0x13C94`, 0x3C94 B).
// Only the version/stamp header at +0 and the V1 total size encoded in the
// stamp are proven by the 621.40 audit (`0x1801D73D2`/`0x1801D73D4`); the
// payload layout remains opaque in the typed model (see the wrapper docs for
// reverse-engineered offsets).
nvstruct! {
    /// Opaque V1 private pstates-2.0 table (stamp `0x13C94`, 15508 B).
    pub struct NV_GPU_PSTATE20_PRIVATE_V1 {
        /// NVAPI structure version/stamp at +0.
        pub version: NvVersion,
        /// Opaque payload (+4..0x3C94); layout not decoded in the typed model.
        pub rest: Array<[u8; 0x3C94 - 4]>,
    }
}

// Private pstates-2.0 table V2 with extended tail (stamp `0x23D98`,
// 0x3D98 B): stamps `>= 0x21CF8` write the extended field at +0x3C94.
nvstruct! {
    /// Opaque V2 extended private pstates-2.0 table (stamp `0x23D98`, 15768 B).
    pub struct NV_GPU_PSTATE20_PRIVATE_V2 {
        /// NVAPI structure version/stamp at +0.
        pub version: NvVersion,
        /// Opaque payload (+4..0x3D98); layout not decoded in the typed model.
        pub rest: Array<[u8; 0x3D98 - 4]>,
    }
}

const _: () = {
    assert!(NV_GPU_PSTATE20_PRIVATE_V1_STAMP == 0x0001_3C94);
    assert!(NV_GPU_PSTATE20_PRIVATE_V2_STAMP == 0x0002_3D98);
    assert!(NV_GPU_PSTATE20_PRIVATE_V1_STAMP == 81044);
    assert!(NV_GPU_PSTATE20_PRIVATE_V2_STAMP == 146840);
};

nvversion! { NV_GPU_PSTATE20_PRIVATE_V1(1) = 0x3C94 }
nvversion! { @=NV_GPU_PSTATE20_PRIVATE NV_GPU_PSTATE20_PRIVATE_V2(2) = 0x3D98 }

impl Default for NV_GPU_PSTATE20_PRIVATE_V1 {
    fn default() -> Self {
        let mut value = Self::zeroed();
        value.version = NvVersion::with_version(NV_GPU_PSTATE20_PRIVATE_V1_STAMP);
        value
    }
}

impl NV_GPU_PSTATE20_PRIVATE_V1 {
    /// Returns a zeroed instance stamped with the V1 base stamp (81044).
    pub fn new() -> Self {
        Self::default()
    }
}

impl NV_GPU_PSTATE20_PRIVATE_V2 {
    /// Returns a zeroed instance stamped with the V2 extended stamp (146840).
    pub fn new() -> Self {
        Self::default()
    }
}

nvapi! {
    pub type GPU_GetPstates20PrivateFn = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, pPstatesPrivateInfo: *mut NV_GPU_PSTATE20_PRIVATE) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_GetPstates20Private` (ID `0xc5ddf56e`;
    /// family `Get`).
    ///
    /// 621.40 audit: handler VA `0x1801D72A0`; caller-struct stamp gate at +0
    /// (`0x1801D73D2` reads `[rdi]`; `0x1801D73D4` compares `0x13C94`;
    /// `0x1801D73DB` compares `0x23D98`; mismatch `-9`). Accepted caller
    /// stamps: `0x13C94` (V1, 0x3C94 B = 15508 B, decimal 81044) and
    /// `0x23D98` (V2, 0x3D98 B = 15768 B, decimal 146840). The tier branch at
    /// `0x1801D754A` compares the stamp against `0x21CF8` (`jb` skips the
    /// extended tail) and `0x1801D78F7` against `0x23D98`; stamps `>= 0x21CF8`
    /// have an extended field written at `+0x3C94` (these are branch
    /// selectors, not additional accepted stamps). Layout beyond the version
    /// header is modeled opaquely in
    /// [`NV_GPU_PSTATE20_PRIVATE_V1`]/[`NV_GPU_PSTATE20_PRIVATE_V2`]
    /// (`NV_GPU_PSTATE20_PRIVATE` aliases the V2 default tier).
    ///
    /// Undocumented private pstates table GET (NDA 0xC5DDF56E, escape
    /// 0x07000169; nvapi64 582.41 sub_1801C3A20). Caller layout size is the
    /// stamp's low16 (`0x3C94` / `0x3D98`); the handler's separate internal
    /// RM allocation is 32528 B (0x7F10) and is not caller buffer space.
    /// Documented user-layout offsets (not typed in the sys structs): byte@+4
    /// caps (bit0 = kernel "editable" — the bit the public SetPstates20
    /// validation REQUIRES set, else -104), u32@+8 numPstates, @+12 numClocks,
    /// @+16 numVoltages; per-pstate 968 B blocks at +20 (block layout:
    /// 8-byte header: pstateId u32 at +0 (16 = wildcard), enabled bit at +4;
    /// then 16 x 44 B clock slots at +8: domain u32 (32 = wildcard), fmt
    /// dword @+4, enabled bit @+8, delta dword @+12 …; then 8 x 32 B voltage
    /// entries at +712. Buffer-absolute offsets for pstate 0 are +20 pstateId,
    /// +28 clock slot 0, and +732 voltage entry 0).
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGPU` is a valid handle, and `pPstatesPrivateInfo` points to a
    /// zero-initialized buffer whose +0 stamp is `0x13C94` or `0x23D98`. No
    /// safe write contract is provided.
    pub unsafe fn NvAPI_GPU_GetPstates20Private;
}

nvapi! {
    pub type GPU_SetPstates20PrivateFn = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, pPstatesPrivateInfo: *const NV_GPU_PSTATE20_PRIVATE) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_SetPstates20Private` (ID `0x4c0b519a`;
    /// family `Set`).
    ///
    /// 621.40 audit: handler VA `0x18015F4B0`; `0x18015F4DB` saves `RDX` into
    /// `RBX`; stamp gate at `[rbx]` (+0) compares `0x13C94` (`0x18015F632`)
    /// and `0x23D98` (`0x18015F639`), mismatch rejects. Accepted tiers are the
    /// same as [`NvAPI_GPU_GetPstates20Private`]: `0x13C94` (V1, 0x3C94 B) and
    /// `0x23D98` (V2, 0x3D98 B). Later comparisons at `0x18015F727` against
    /// `0x21CF8` and `0x18015F872` against `0x23D98` select extended-tail
    /// handling (threshold `0x21CF8`, extended field at `+0x3C94`), not
    /// additional accepted stamps. Layout beyond the version header is opaque.
    ///
    /// Undocumented private pstates table SET (NDA 0x4C0B519A, escape
    /// 0x0700016A; nvapi64 582.41 sub_180154140). The handler's internal RM
    /// allocation is 32524 B (0x7F0C), not caller buffer space; caller layout
    /// is V1 0x3C94 B or V2 0x3D98 B selected by the +0 stamp. Same user
    /// layout as the [`NvAPI_GPU_GetPstates20Private`] output: flags byte@+4
    /// (bit1 → RM flags=2), counts @+8/12/16, per-pstate 968 B blocks
    /// (pstateId @+20 → 1<<id mask, clock slots: domain @+28, delta dword
    /// @+40 — written to the RM delta slot), voltages @+732. For stamps
    /// >= 0x21CF8 the extended count lives at +0x3C94; for stamps >= 0x23D98
    /// up to 8 x 32 B extended entries start at +0x3C98 (V2 total 0x3D98).
    /// Deltas are stored in percent-of-domainMax units (the public path stores
    /// `100 * delta_khz / domainMax_khz`).
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGPU` is a valid handle, and `pPstatesPrivateInfo` points to a
    /// valid caller table (full layout length, accepted stamp at +0). No safe
    /// write contract is provided. Mutating surface.
    pub unsafe fn NvAPI_GPU_SetPstates20Private;
}

/// `NvAPI_GPU_GetPstates` / `NvAPI_GPU_GetPstatesEx` V1 stamp
/// (version 1, size 0x2494).
pub const NV_GPU_PSTATES_EX_V1_STAMP: u32 = 0x0001_2494;
/// `NvAPI_GPU_GetPstateLimitsInfo` V1 stamp (version 1, size 0x88).
pub const NV_GPU_PSTATE_LIMITS_INFO_V1_STAMP: u32 = 0x0001_0088;

/// One clock entry in [`NV_GPU_PSTATES_EX_V1`] (12 bytes).
#[repr(C)]
#[derive(Debug, Default, Copy, Clone, PartialEq, Eq)]
pub struct NV_GPU_PSTATES_EX_CLOCK {
    /// Public clock domain id; 32 marks an empty slot.
    pub domain_id: u32,
    pub flags: u32,
    pub freq_khz: u32,
}

/// One voltage entry in [`NV_GPU_PSTATES_EX_V1`] (12 bytes).
#[repr(C)]
#[derive(Debug, Default, Copy, Clone, PartialEq, Eq)]
pub struct NV_GPU_PSTATES_EX_VOLTAGE {
    /// Voltage domain id; 16 marks an empty slot.
    pub domain_id: u32,
    pub flags: u32,
    pub mvolt: u32,
}

/// One P-State row in [`NV_GPU_PSTATES_EX_V1`] (0x248 bytes).
#[repr(C)]
#[derive(Debug, Default, Copy, Clone, PartialEq, Eq)]
pub struct NV_GPU_PSTATES_EX_PSTATE {
    /// P-State id 0..=15; 16 marks an empty slot.
    pub pstate_id: u32,
    pub flags: u32,
    pub clocks: [NV_GPU_PSTATES_EX_CLOCK; 32],
    pub voltages: [NV_GPU_PSTATES_EX_VOLTAGE; 16],
}

/// `NvAPI_GPU_GetPstates` / `NvAPI_GPU_GetPstatesEx` V1 wire struct
/// (0x2494 bytes). The caller must pre-fill `version` with
/// [`NV_GPU_PSTATES_EX_V1_STAMP`] and zero the rest of the buffer.
#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct NV_GPU_PSTATES_EX_V1 {
    pub version: NvVersion,
    pub flags: u32,
    pub header_count0: u32,
    pub header_count1: u32,
    pub header_count2: u32,
    pub pstates: [NV_GPU_PSTATES_EX_PSTATE; 16],
}

impl Default for NV_GPU_PSTATES_EX_V1 {
    fn default() -> Self {
        Self {
            version: NvVersion::with_version(NV_GPU_PSTATES_EX_V1_STAMP),
            flags: 0,
            header_count0: 0,
            header_count1: 0,
            header_count2: 0,
            pstates: [NV_GPU_PSTATES_EX_PSTATE::default(); 16],
        }
    }
}

/// `NvAPI_GPU_GetPstateLimitsInfo` V1 wire struct (0x88 bytes).
#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct NV_GPU_PSTATE_LIMITS_INFO_V1 {
    pub version: NvVersion,
    pub count: u32,
    /// Each entry is `[type, pstate]`.
    pub entries: [[u8; 2]; 64],
}

impl Default for NV_GPU_PSTATE_LIMITS_INFO_V1 {
    fn default() -> Self {
        Self {
            version: NvVersion::with_version(NV_GPU_PSTATE_LIMITS_INFO_V1_STAMP),
            count: 0,
            entries: [[0; 2]; 64],
        }
    }
}

nvapi! {
    pub type GPU_GetPstateLimitsInfoFn = extern "C" fn(
        hPhysicalGpu: NvPhysicalGpuHandle,
        pPstateLimitsInfo: *mut NV_GPU_PSTATE_LIMITS_INFO_V1
    ) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_GetPstateLimitsInfo` (ID `0x4af0011d`; family `Get`).
    ///
    /// Audit matrix: handler_va `0x1a630`; accepted_stamps `Win621.40: 0x10088`; rm_cmd `Win621.40: escape 0x07000091 -> internal 0x238`.
    ///
    /// ABI (Windows 621.40 handler `0x1801D62C0`): 2 args `(hGpu, params)`;
    /// exact stamp `0x10088` (0x88 B): version + count + 64 x `[type, pstate]`
    /// entries. Requires full zero-init; the handler writes only `count`
    /// entries and clamps count to 64. Sibling `ClientPStateLimitStatus`
    /// (`0x9962C97C`) uses escape `0x07000092` with the identical shape.
    /// Raw-only; no safe helper (duplicate of already-wrapped pstate lock
    /// status, semantics not yet differentiated).
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` is a valid handle, and `pPstateLimitsInfo` points to a
    /// zeroed `NV_GPU_PSTATE_LIMITS_INFO_V1`. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_GetPstateLimitsInfo;
}

nvapi! {
    pub type GPU_GetPstatesFn = extern "C" fn(
        hPhysicalGpu: NvPhysicalGpuHandle,
        pPstatesEx: *mut NV_GPU_PSTATES_EX_V1
    ) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_GetPstates` (ID `0xa69f8e29`; family `Get`).
    ///
    /// Audit matrix: handler_va `0x1b210`; accepted_stamps `Win621.40: 0x12494`; rm_cmd `Win621.40: delegates to GetPstatesEx(flags=0)`.
    ///
    /// ABI (Windows 621.40 handler `0x1801D6E10`): 2 args `(hGpu, params)`,
    /// internally calling `GetPstatesEx(hGpu, params, 0)`. Caller must
    /// zero-init a `NV_GPU_PSTATES_EX_V1` (9364 B) and pre-fill the stamp
    /// `0x12494`; no version writeback. Do NOT pass an
    /// `NV_GPU_PERF_PSTATES_INFO` alias (its default stamp `0x32494` is
    /// rejected `-9` here). Raw-only; legacy table duplicated by `GetPstates20`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` is a valid handle, and `pPstatesEx` points to a zeroed
    /// `NV_GPU_PSTATES_EX_V1`. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_GetPstates;
}

nvapi! {
    pub type GPU_GetPstatesExFn = extern "C" fn(
        hPhysicalGpu: NvPhysicalGpuHandle,
        pPstatesEx: *mut NV_GPU_PSTATES_EX_V1,
        flags: u32
    ) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_GetPstatesEx` (ID `0x3b0d30df`; family `Get`).
    ///
    /// Audit matrix: handler_va `0x1ae30`; accepted_stamps `Win621.40: 0x12494`; rm_cmd `Win621.40: escape 0x07000054 -> internal 0x64C8`.
    ///
    /// ABI (Windows 621.40 handler `0x1801D6C20`): 3 args
    /// `(hGpu, params@RDX, flags: u32@R8d)`. The third `flags` argument did
    /// not exist in the old 2-arg placeholder; R8 must be initialized or the
    /// handler can spuriously return `-5`/select another frequency source.
    /// `flags` bit0 sets internal mode `+0x34`; bit1 selects B.freq2; bit2
    /// selects B.freq1; `(flags & 6) == 6` returns `-5`; higher bits are
    /// ignored. Stamp `0x12494` (9364 B), full zero-init required, no version
    /// writeback. Raw-only legacy API.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` is a valid handle, `pPstatesEx` points to a zeroed
    /// `NV_GPU_PSTATES_EX_V1`, and `flags` is a valid combination. No safe
    /// write contract is provided.
    pub unsafe fn NvAPI_GPU_GetPstatesEx;
}

nvapi! {
    pub type GPU_GetPstatesInfoFn = extern "C" fn(
        hPhysicalGpu: NvPhysicalGpuHandle,
        pPerfPstatesInfo: *mut NV_GPU_PERF_PSTATES_INFO
    ) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_GetPstatesInfo` (ID `0xba94c56e`; family `Get`).
    ///
    /// Audit matrix: handler_va `0x1c720`; accepted_stamps `Win621.40: 0x11890|0x22494|0x32494`; rm_cmd `Win621.40: trampoline to GetPstatesInfoEx(flags=0)`.
    ///
    /// ABI (Windows 621.40): 2 args `(hGpu, params)`; public trampoline
    /// `0x1801D7FF0` executes `xor r8d, r8d; jmp 0x1801D8000` (forces flags=0
    /// before the shared 3-arg implementation). Do NOT change this wrapper to
    /// 3 args; `NvAPI_GPU_GetPstatesInfoEx` is the separate 3-arg entry point.
    /// Accepted stamps: `0x11890` (V1, 6288 B `NV_GPU_PERF_PSTATES_INFO_V1`)
    /// and `0x22494`/`0x32494` (V2/V3, 9364 B
    /// `NV_GPU_PERF_PSTATES_INFO_V2`). Stamp `0x12494` is NOT accepted here
    /// (that is the GetPstates/GetPstatesEx stamp) and returns `-9`; passing
    /// an `NV_GPU_PERF_PSTATES_INFO` whose default stamps 3 (`0x32494`) to a
    /// V1-only driver also returns `-9`, so V1 callers must use the V1 type.
    /// Public clock info for `0x11890`/`0x22494` uses internal cache stamp
    /// `0x10188` (video reset on cache hit), while `0x32494` uses `0x20188`.
    /// Raw-only; duplicated by the already-wrapped `GetPstatesInfoEx`.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` is a valid handle, and `pPerfPstatesInfo` points to a
    /// zeroed buffer matching the selected stamp/layout. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_GetPstatesInfo;
}

nvapi! {
    pub type GPU_GetPerfFstateFn = extern "C" fn(
        hPhysicalGpu: NvPhysicalGpuHandle,
        pOutByte0: *mut u32,
        pOutByte1: *mut u32,
        pOutDword: *mut u32
    ) -> NvAPI_Status;

    /// Raw ABI wrapper for `NvAPI_GPU_GetPerfFstate` (ID `0xc68c3e8d`; family `Get`).
    ///
    /// Audit matrix: handler_va `0x6f730`; accepted_stamps `Win621.40: none (fixed 4-arg)`; rm_cmd `Win621.40: 0x07000142 -> RM 0x2080A015`.
    ///
    /// ABI (Windows 621.40 handler `0x180194180`): 4 arguments
    /// `(hGpu, pOutByte0@RDX, pOutByte1@R8, pOutDword@R9)`; all three output
    /// pointers are required (`NULL` -> -14) and receive one dword each.
    /// `pOutByte0` echoes escape byte `+0x38` (RM response byte 4),
    /// `pOutByte1` echoes byte `+0x39` (response byte 5), and `pOutDword`
    /// echoes bytes `0..3` (RM response bytes 0..3). There is no version stamp;
    /// nothing is written on error. Field semantics remain undecoded and no
    /// safe helper is exposed (Linux-shim ABI for this handler is unverified).
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGpu` is a valid handle, and all three dword output pointers
    /// are non-null and valid. No safe write contract is provided.
    pub unsafe fn NvAPI_GPU_GetPerfFstate;
}

// Compile-time layout/ABI pins for the legacy P-state wire structs.
const _: () = {
    use core::mem::{offset_of, size_of};

    assert!(size_of::<NV_GPU_PSTATES_EX_CLOCK>() == 12);
    assert!(size_of::<NV_GPU_PSTATES_EX_VOLTAGE>() == 12);
    assert!(size_of::<NV_GPU_PSTATES_EX_PSTATE>() == 0x248);
    assert!(offset_of!(NV_GPU_PSTATES_EX_PSTATE, clocks) == 0x08);
    assert!(offset_of!(NV_GPU_PSTATES_EX_PSTATE, voltages) == 0x188);
    assert!(size_of::<NV_GPU_PSTATES_EX_V1>() == 0x2494);
    assert!(offset_of!(NV_GPU_PSTATES_EX_V1, pstates) == 0x14);
    assert!(size_of::<NV_GPU_PSTATE_LIMITS_INFO_V1>() == 0x88);
    assert!(offset_of!(NV_GPU_PSTATE_LIMITS_INFO_V1, count) == 0x04);
    assert!(offset_of!(NV_GPU_PSTATE_LIMITS_INFO_V1, entries) == 0x08);
    assert!(size_of::<NV_GPU_PSTATE20_PRIVATE_V1>() == 0x3C94);
    assert!(offset_of!(NV_GPU_PSTATE20_PRIVATE_V1, version) == 0);
    assert!(offset_of!(NV_GPU_PSTATE20_PRIVATE_V1, rest) == 4);
    assert!(size_of::<NV_GPU_PSTATE20_PRIVATE_V2>() == 0x3D98);
    assert!(offset_of!(NV_GPU_PSTATE20_PRIVATE_V2, version) == 0);
    assert!(offset_of!(NV_GPU_PSTATE20_PRIVATE_V2, rest) == 4);
    assert!(size_of::<NV_GPU_PERF_PSTATES_INFO_V1>() == 0x1890);
    assert!(offset_of!(NV_GPU_PERF_PSTATES_INFO_V1, version) == 0);
    assert!(size_of::<NV_GPU_PERF_PSTATES_INFO_V2>() == 0x2494);
    assert!(offset_of!(NV_GPU_PERF_PSTATES_INFO_V2, version) == 0);
};

const _: unsafe fn(NvPhysicalGpuHandle, *mut NV_GPU_PSTATES_EX_V1) -> NvAPI_Status =
    NvAPI_GPU_GetPstates;
const _: unsafe fn(NvPhysicalGpuHandle, *mut NV_GPU_PSTATES_EX_V1, u32) -> NvAPI_Status =
    NvAPI_GPU_GetPstatesEx;
const _: unsafe fn(NvPhysicalGpuHandle, *mut NV_GPU_PERF_PSTATES_INFO) -> NvAPI_Status =
    NvAPI_GPU_GetPstatesInfo;
const _: unsafe fn(NvPhysicalGpuHandle, *const NV_GPU_PERF_PSTATES_INFO) -> NvAPI_Status =
    NvAPI_GPU_SetPstatesInfo;
const _: unsafe fn(NvPhysicalGpuHandle, *mut NV_GPU_PSTATE_LIMITS_INFO_V1) -> NvAPI_Status =
    NvAPI_GPU_GetPstateLimitsInfo;
const _: unsafe fn(NvPhysicalGpuHandle, *mut NV_GPU_PSTATE20_PRIVATE) -> NvAPI_Status =
    NvAPI_GPU_GetPstates20Private;
const _: unsafe fn(NvPhysicalGpuHandle, *const NV_GPU_PSTATE20_PRIVATE) -> NvAPI_Status =
    NvAPI_GPU_SetPstates20Private;
const _: unsafe fn(NvPhysicalGpuHandle, *mut u32, *mut u32, *mut u32) -> NvAPI_Status =
    NvAPI_GPU_GetPerfFstate;

#[cfg(test)]
mod legacy_pstate_wire_tests {
    use super::*;

    #[test]
    fn legacy_pstate_wire_defaults_pin_exact_stamps() {
        assert_eq!(
            NV_GPU_PSTATES_EX_V1::default().version.data,
            NV_GPU_PSTATES_EX_V1_STAMP
        );
        assert_eq!(
            NV_GPU_PSTATE_LIMITS_INFO_V1::default().version.data,
            NV_GPU_PSTATE_LIMITS_INFO_V1_STAMP
        );
    }

    #[test]
    fn private_pstates20_tiers_pin_stamps_sizes_and_defaults() {
        use core::mem::{offset_of, size_of};

        assert_eq!(NV_GPU_PSTATE20_PRIVATE_V1_STAMP, 0x0001_3C94);
        assert_eq!(NV_GPU_PSTATE20_PRIVATE_V2_STAMP, 0x0002_3D98);
        assert_eq!(NV_GPU_PSTATE20_PRIVATE_V1_STAMP, 81044);
        assert_eq!(NV_GPU_PSTATE20_PRIVATE_V2_STAMP, 146840);
        assert_eq!(NV_GPU_PSTATE20_PRIVATE_V1_SIZE, 0x3C94);
        assert_eq!(NV_GPU_PSTATE20_PRIVATE_V2_SIZE, 0x3D98);
        assert_eq!(NV_GPU_PSTATE20_PRIVATE_EXTENDED_TAIL_THRESHOLD, 0x21CF8);
        assert_eq!(NV_GPU_PSTATE20_PRIVATE_EXTENDED_TAIL_OFFSET, 0x3C94);

        assert_eq!(size_of::<NV_GPU_PSTATE20_PRIVATE_V1>(), 0x3C94);
        assert_eq!(offset_of!(NV_GPU_PSTATE20_PRIVATE_V1, version), 0);
        assert_eq!(offset_of!(NV_GPU_PSTATE20_PRIVATE_V1, rest), 4);
        assert_eq!(size_of::<NV_GPU_PSTATE20_PRIVATE_V2>(), 0x3D98);
        assert_eq!(offset_of!(NV_GPU_PSTATE20_PRIVATE_V2, version), 0);
        assert_eq!(offset_of!(NV_GPU_PSTATE20_PRIVATE_V2, rest), 4);
        assert_eq!(size_of::<NV_GPU_PSTATE20_PRIVATE>(), 0x3D98);

        assert_eq!(
            NV_GPU_PSTATE20_PRIVATE_V1::default().version.data,
            NV_GPU_PSTATE20_PRIVATE_V1_STAMP
        );
        assert_eq!(
            NV_GPU_PSTATE20_PRIVATE_V2::default().version.data,
            NV_GPU_PSTATE20_PRIVATE_V2_STAMP
        );
        assert_eq!(
            NV_GPU_PSTATE20_PRIVATE::default().version.data,
            NV_GPU_PSTATE20_PRIVATE_V2_STAMP
        );
        assert_eq!(
            NV_GPU_PSTATE20_PRIVATE_V1::new().version.data,
            NV_GPU_PSTATE20_PRIVATE_V1_STAMP
        );
        assert_eq!(
            NV_GPU_PSTATE20_PRIVATE_V2::new().version.data,
            NV_GPU_PSTATE20_PRIVATE_V2_STAMP
        );
        assert_eq!(
            NvVersion::with_struct::<NV_GPU_PSTATE20_PRIVATE_V1>(1).data,
            NV_GPU_PSTATE20_PRIVATE_V1_STAMP
        );
        assert_eq!(
            NvVersion::with_struct::<NV_GPU_PSTATE20_PRIVATE_V2>(2).data,
            NV_GPU_PSTATE20_PRIVATE_V2_STAMP
        );
    }

    #[test]
    fn set_pstates_info_stamps_and_abi_are_pinned() {
        use core::mem::size_of;

        assert_eq!(NV_GPU_PERF_PSTATES_INFO_V1_STAMP, 0x0001_1890);
        assert_eq!(NV_GPU_PERF_PSTATES_INFO_V2_STAMP, 0x0002_2494);
        assert_eq!(NV_GPU_PERF_PSTATES_INFO_V3_STAMP, 0x0003_2494);
        assert_eq!(size_of::<NV_GPU_PERF_PSTATES_INFO_V1>(), 0x1890);
        assert_eq!(size_of::<NV_GPU_PERF_PSTATES_INFO_V2>(), 0x2494);

        assert_eq!(
            NvVersion::with_struct::<NV_GPU_PERF_PSTATES_INFO_V2>(2).data,
            NV_GPU_PERF_PSTATES_INFO_V2_STAMP
        );
        assert_eq!(
            NvVersion::with_struct::<NV_GPU_PERF_PSTATES_INFO_V2>(3).data,
            NV_GPU_PERF_PSTATES_INFO_V3_STAMP
        );
        assert_eq!(
            NV_GPU_PERF_PSTATES_INFO::default().version.data,
            NV_GPU_PERF_PSTATES_INFO_V3_STAMP
        );
        // SetPstatesInfo's handler accepts exactly V2 0x22494 / V3 0x32494;
        // V1 0x11890 is a Get-only tier and must not alias either constant.
        assert_ne!(
            NV_GPU_PERF_PSTATES_INFO_V1_STAMP,
            NV_GPU_PERF_PSTATES_INFO_V2_STAMP
        );
        assert_ne!(
            NV_GPU_PERF_PSTATES_INFO_V1_STAMP,
            NV_GPU_PERF_PSTATES_INFO_V3_STAMP
        );

        // Corrected 2-arg ABI: handle in RCX, struct pointer in RDX, no R8.
        let _: unsafe fn(NvPhysicalGpuHandle, *const NV_GPU_PERF_PSTATES_INFO) -> NvAPI_Status =
            NvAPI_GPU_SetPstatesInfo;
    }
}
