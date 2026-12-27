use crate::prelude_::*;

nvapi! {
    pub type GPU_GetTachReadingFn = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, pValue: *mut u32) -> NvAPI_Status;

    /// This API retrieves the fan speed tachometer reading for the specified physical GPU.
    pub unsafe fn NvAPI_GPU_GetTachReading;
}

/// Undocumented API
pub mod undocumented {
    use crate::prelude_::*;

    pub const NVAPI_MIN_COOLER_LEVEL: usize = 0;
    pub const NVAPI_MAX_COOLER_LEVEL: usize = 100;
    pub const NVAPI_MAX_COOLER_LEVELS: usize = 24;
    pub const NVAPI_MAX_COOLERS_PER_GPU: usize = 3;
    pub const NVAPI_MAX_COOLERS_PER_GPU_VER2: usize = 20;
    pub const NVAPI_MAX_COOLERS_PER_GPU_VER3: usize = NVAPI_MAX_COOLERS_PER_GPU_VER2;
    pub const NVAPI_MAX_COOLERS_PER_GPU_VER4: usize = NVAPI_MAX_COOLERS_PER_GPU_VER3;

    nvenum! {
        pub enum NV_COOLER_TYPE / CoolerType {
            NVAPI_COOLER_TYPE_NONE / None = 0,
            NVAPI_COOLER_TYPE_FAN / Fan = 1,
            NVAPI_COOLER_TYPE_WATER / Water = 2,
            NVAPI_COOLER_TYPE_LIQUID_NO2 / LiquidNO2 = 3,
        }
    }

    nvenum_display! {
        CoolerType => _
    }

    nvenum! {
        pub enum NV_COOLER_CONTROLLER / CoolerController {
            NVAPI_COOLER_CONTROLLER_NONE / None = 0,
            NVAPI_COOLER_CONTROLLER_ADI / ADI = 1,
            NVAPI_COOLER_CONTROLLER_INTERNAL / Internal = 2,
        }
    }

    nvenum_display! {
        CoolerController => _
    }

    nvenum! {
        pub enum NV_COOLER_POLICY / CoolerPolicy {
            NVAPI_COOLER_POLICY_NONE / None = 0,
            /// Manual adjustment of cooler level. Gets applied right away independent of temperature or performance level.
            NVAPI_COOLER_POLICY_MANUAL / Manual = 1,
            /// GPU performance controls the cooler level.
            NVAPI_COOLER_POLICY_PERF / Performance = 2,
            /// Discrete thermal levels control the cooler level.
            NVAPI_COOLER_POLICY_TEMPERATURE_DISCRETE / TemperatureDiscrete = 4,
            /// Cooler level adjusted at continuous thermal levels.
            NVAPI_COOLER_POLICY_TEMPERATURE_CONTINUOUS / TemperatureContinuous = 8,
            /// Hybrid of performance and temperature levels.
            NVAPI_COOLER_POLICY_HYBRID / Hybrid = 9, // are you sure this isn't just a bitmask?
            /// Fan turns off at idle, default of MSI Gaming X
            NVAPI_COOLER_POLICY_TEMPERATURE_CONTINUOUS_SW / TemperatureContinuousSoftware = 16,
            /// Apparently a default of some GPUs
            NVAPI_COOLER_POLICY_DEFAULT / Default = 32,
        }
    }

    nvenum_display! {
        CoolerPolicy => {
            TemperatureDiscrete = "Thermal (Discrete)",
            TemperatureContinuous = "Thermal",
            TemperatureContinuousSoftware = "Thermal (Silent)",
            _ = _,
        }
    }

    nvenum! {
        pub enum NV_COOLER_TARGET / CoolerTarget {
            NVAPI_COOLER_TARGET_NONE / None = 0,
            NVAPI_COOLER_TARGET_GPU / GPU = 1,
            NVAPI_COOLER_TARGET_MEMORY / Memory = 2,
            NVAPI_COOLER_TARGET_POWER_SUPPLY / PowerSupply = 4,
            /// This cooler cools all of the components related to its target gpu.
            NVAPI_COOLER_TARGET_ALL / All = 7,
        }
    }

    nvenum_display! {
        CoolerTarget => {
            GPU = "Core",
            PowerSupply = "VRM",
            _ = _,
        }
    }

    nvenum! {
        pub enum NV_COOLER_CONTROL / CoolerControl {
            NVAPI_COOLER_CONTROL_NONE / None = 0,
            /// ON/OFF
            NVAPI_COOLER_CONTROL_TOGGLE / Toggle = 1,
            /// Suppports variable control.
            NVAPI_COOLER_CONTROL_VARIABLE / Variable = 2,
        }
    }

    nvenum_display! {
        CoolerControl => _
    }

    nvenum! {
        pub enum NV_COOLER_ACTIVITY_LEVEL / CoolerActivityLevel {
            NVAPI_INACTIVE / Inactive = 0,
            NVAPI_ACTIVE / Active = 1,
        }
    }

    impl CoolerActivityLevel {
        pub fn get(&self) -> bool {
            match *self {
                CoolerActivityLevel::Active => true,
                CoolerActivityLevel::Inactive => false,
            }
        }
    }

    nvstruct! {
        pub struct NV_GPU_GETCOOLER_SETTING_V1 {
            /// type of cooler - FAN, WATER, LIQUID_NO2...
            pub type_: NV_COOLER_TYPE,
            /// internal, ADI...
            pub controller: NV_COOLER_CONTROLLER,
            /// the min default value % of the cooler
            pub defaultMinLevel: u32,
            /// the max default value % of the cooler
            pub defaultMaxLevel: u32,
            /// the current allowed min value % of the cooler
            pub currentMinLevel: u32,
            /// the current allowed max value % of the cooler
            pub currentMaxLevel: u32,
            /// the current value % of the cooler
            pub currentLevel: u32,
            /// cooler control policy - auto-perf, auto-thermal, manual, hybrid...
            pub defaultPolicy: NV_COOLER_POLICY,
            /// cooler control policy - auto-perf, auto-thermal, manual, hybrid...
            pub currentPolicy: NV_COOLER_POLICY,
            /// cooling target - GPU, memory, chipset, powersupply, canoas...
            pub target: NV_COOLER_TARGET,
            /// toggle or variable
            pub controlType: NV_COOLER_CONTROL,
            /// is the cooler active - fan spinning...
            pub active: NV_COOLER_ACTIVITY_LEVEL,
        }
    }

    nvstruct! {
        pub struct NV_GPU_GETCOOLER_SETTINGS_V1 {
            pub version: NvVersion,
            pub count: u32,
            pub cooler: Array<[NV_GPU_GETCOOLER_SETTING_V1; NVAPI_MAX_COOLERS_PER_GPU]>,
        }
    }

    impl NV_GPU_GETCOOLER_SETTINGS_V1 {
        pub fn coolers(&self) -> &[NV_GPU_GETCOOLER_SETTING_V1] {
            counted(&*self.cooler, self.count as usize)
        }
    }

    // Dense V2 cooler table (stamps 0x103C8 / 0x203C8, 968 B): header +
    // 20 x 48-byte V1-shaped cooler records (the V1 `NVAPI_MAX_COOLERS_PER_GPU`
    // cap grows to VER2=20, so the setting record is unchanged and the tach
    // extension of V3 is absent). Live GB10 fanless: version gate passes then
    // -104, so this layout is size-derived from the accepted stamps.
    nvstruct! {
        pub struct NV_GPU_GETCOOLER_SETTINGS_V2 {
            pub version: NvVersion,
            pub count: u32,
            pub cooler: Array<[NV_GPU_GETCOOLER_SETTING_V1; NVAPI_MAX_COOLERS_PER_GPU_VER2]>,
        }
    }

    impl NV_GPU_GETCOOLER_SETTINGS_V2 {
        pub fn coolers(&self) -> &[NV_GPU_GETCOOLER_SETTING_V1] {
            counted(&*self.cooler, self.count as usize)
        }
    }

    /// Accepted stamp constants for `NvAPI_GPU_GetCoolerSettings` (handler
    /// `0x25e90`): V1 0x10098 (152 B), V2 0x103C8/0x203C8 (968 B), V3 0x30508
    /// (1288 B), V4 0x40558 (1368 B).
    pub const NV_GPU_GETCOOLER_SETTINGS_V1_MAGIC: u32 = 0x10098;
    pub const NV_GPU_GETCOOLER_SETTINGS_V2_MAGIC_V1: u32 = 0x103C8;
    pub const NV_GPU_GETCOOLER_SETTINGS_V2_MAGIC_V2: u32 = 0x203C8;
    pub const NV_GPU_GETCOOLER_SETTINGS_V3_MAGIC: u32 = 0x30508;
    pub const NV_GPU_GETCOOLER_SETTINGS_V4_MAGIC: u32 = 0x40558;

    nvstruct! {
        pub struct NV_COOLER_TACHOMETER {
            /// current tachometer reading in RPM
            pub speedRPM: u32,
            /// cooler supports tach function?
            pub bSupported: BoolU32,
            /// Maximum RPM corresponding to 100% defaultMaxLevel
            pub maxSpeedRPM: u32,
            /// Minimum RPM corresponding to 100% defaultMinLevel
            pub minSpeedRPM: u32,
        }
    }

    nvstruct! {
        pub struct NV_GPU_GETCOOLER_SETTING_V3 {
            #[nv_inherit]
            pub v1: NV_GPU_GETCOOLER_SETTING_V1,
            /// cooler tachometer info
            pub tachometer: NV_COOLER_TACHOMETER,
        }
    }

    nvstruct! {
        pub struct NV_GPU_GETCOOLER_SETTINGS_V3 {
            /// structure version
            pub version: NvVersion,
            /// number of associated coolers with the selected GPU
            pub count: u32,
            pub cooler: Array<[NV_GPU_GETCOOLER_SETTING_V3; NVAPI_MAX_COOLERS_PER_GPU_VER3]>,
        }
    }

    impl NV_GPU_GETCOOLER_SETTINGS_V3 {
        pub fn coolers(&self) -> &[NV_GPU_GETCOOLER_SETTING_V3] {
            counted(&*self.cooler, self.count as usize)
        }
    }

    nvstruct! {
        pub struct NV_GPU_GETCOOLER_SETTING_V4 {
            #[nv_inherit]
            pub v3: NV_GPU_GETCOOLER_SETTING_V3,
            pub unknown: u32,
        }
    }

    nvstruct! {
        pub struct NV_GPU_GETCOOLER_SETTINGS_V4 {
            pub version: NvVersion,
            pub count: u32,
            pub cooler: Array<[NV_GPU_GETCOOLER_SETTING_V4; NVAPI_MAX_COOLERS_PER_GPU_VER4]>,
        }
    }

    impl NV_GPU_GETCOOLER_SETTINGS_V4 {
        pub fn coolers(&self) -> &[NV_GPU_GETCOOLER_SETTING_V4] {
            counted(&*self.cooler, self.count as usize)
        }
    }

    nvversion! { NV_GPU_GETCOOLER_SETTINGS_V1(1) = 152 }
    nvversion! { NV_GPU_GETCOOLER_SETTINGS_V2(1) = 968 }
    nvversion! { NV_GPU_GETCOOLER_SETTINGS_V3(3) = 1288 }
    nvversion! { @=NV_GPU_GETCOOLER_SETTINGS NV_GPU_GETCOOLER_SETTINGS_V4(4) = 1368 }

    nvapi! {
        pub type GPU_GetCoolerSettingsFn = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, coolerIndex: u32, pCoolerInfo: *mut NV_GPU_GETCOOLER_SETTINGS) -> NvAPI_Status;

        /// Undocumented function.
        /// Retrieves the cooler information of all coolers or a specific cooler associated with the selected GPU.
        ///
        /// Coolers are indexed 0 to NVAPI_MAX_COOLERS_PER_GPU-1.
        /// To retrieve specific cooler info set the coolerIndex to the appropriate cooler index.
        /// To retrieve info for all cooler set coolerIndex to NVAPI_COOLER_TARGET_ALL.
        pub unsafe fn NvAPI_GPU_GetCoolerSettings;
    }

    nvstruct! {
        pub struct NV_GPU_SETCOOLER_LEVEL_COOLER {
            /// the new value % of the cooler
            pub currentLevel: u32,
            /// the new cooler control policy - auto-perf, auto-thermal, manual, hybrid...
            pub currentPolicy: NV_COOLER_POLICY,
        }
    }

    nvstruct! {
        pub struct NV_GPU_SETCOOLER_LEVEL_V1 {
            pub version: NvVersion,
            pub cooler: Array<[NV_GPU_SETCOOLER_LEVEL_COOLER; NVAPI_MAX_COOLERS_PER_GPU]>,
        }
    }

    nvversion! { @=NV_GPU_SETCOOLER_LEVEL NV_GPU_SETCOOLER_LEVEL_V1(1) }

    /// Large `NvAPI_GPU_SetCoolerLevels` request (stamp 0x100A4 =
    /// (1<<16)|164): version + 20 x 8-byte {level, policy} entries. The
    /// Linux 620 handler accepts both 0x100A4 (large) and 0x1001C (V1, 3
    /// entries); try large first and fall back to V1 on -9.
    pub const NV_GPU_SETCOOLER_LEVEL_LARGE_MAGIC: u32 = 0x100A4;
    pub const NV_GPU_SETCOOLER_LEVEL_LARGE_SIZE: usize = 164;

    nvstruct! {
        pub struct NV_GPU_SETCOOLER_LEVEL_LARGE_V1 {
            pub version: NvVersion,
            pub cooler: Array<[NV_GPU_SETCOOLER_LEVEL_COOLER; NVAPI_MAX_COOLERS_PER_GPU_VER2]>,
        }
    }

    nvapi! {
        pub type GPU_SetCoolerLevelsFn = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, coolerIndex: u32, pCoolerLevels: *const NV_GPU_SETCOOLER_LEVEL) -> NvAPI_Status;

        /// Undocumented function.
        /// Set the cooler levels for all coolers or a specific cooler associated with the selected GPU.
        ///
        /// Coolers are indexed 0 to NVAPI_MAX_COOLERS_PER_GPU-1. Every cooler level with non-zero currentpolicy gets applied.
        ///
        /// The new level should be in the range of minlevel and maxlevel retrieved from GetCoolerSettings API or between
        /// and NVAPI_MIN_COOLER_LEVEL to MAX_COOLER_LEVEL.
        /// To set level for a specific cooler set the coolerIndex to the appropriate cooler index.
        /// To set level for all coolers set coolerIndex to NVAPI_COOLER_TARGET_ALL.
        ///
        /// NOTE: To lock the fan speed independent of the temperature or performance changes set the cooler currentPolicy to
        /// NVAPI_COOLER_POLICY_MANUAL else set it to the current policy retrieved from the GetCoolerSettings API.
        ///
        /// nvapioc (reverse/nvapioc-master) corroborates the policy encoding from
        /// the field's consumers: policy 32 (= NVAPI_COOLER_POLICY_DEFAULT) restores
        /// the driver fan curve, policy 1 (= MANUAL) applies `level` as a fixed
        /// duty in percent.
        pub unsafe fn NvAPI_GPU_SetCoolerLevels;
    }

    nvapi! {
        pub type GPU_RestoreCoolerSettingsFn = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, coolerIndex: *const u32, coolerCount: u32) -> NvAPI_Status;

        /// Undocumented function.
        /// Restore the modified cooler settings to NVIDIA defaults.
        ///
        /// pCoolerIndex: Array containing absolute cooler indexes to restore. Pass NULL restore all coolers.
        ///
        /// coolerCount: Number of coolers to restore.
        pub unsafe fn NvAPI_GPU_RestoreCoolerSettings;
    }

    nvstruct! {
        pub struct NV_GPU_COOLER_POLICY_LEVEL {
            /// level indicator for a policy
            pub levelId: u32,
            /// new cooler level for the selected policy level indicator.
            pub currentLevel: u32,
            /// default cooler level for the selected policy level indicator.
            pub defaultLevel: u32,
        }
    }

    nvstruct! {
        pub struct NV_GPU_COOLER_POLICY_TABLE_V1 {
            /// structure version
            pub version: NvVersion,
            /// selected policy to update the cooler levels for, example NVAPI_COOLER_POLICY_PERF
            pub policy: NV_COOLER_POLICY,
            pub policyCoolerLevel: Array<[NV_GPU_COOLER_POLICY_LEVEL; NVAPI_MAX_COOLER_LEVELS]>,
        }
    }

    nvversion! { @=NV_GPU_COOLER_POLICY_TABLE NV_GPU_COOLER_POLICY_TABLE_V1(1) }

    nvapi! {
        pub type GPU_GetCoolerPolicyTableFn = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, coolerIndex: u32, pCoolerTable: *mut NV_GPU_COOLER_POLICY_TABLE, count: *mut u32) -> NvAPI_Status;

        /// Undocumented function.
        /// Retrieves the table of cooler and policy levels for the selected policy. Supported only for NVAPI_COOLER_POLICY_PERF.
        pub unsafe fn NvAPI_GPU_GetCoolerPolicyTable;
    }

    nvapi! {
        pub type GPU_SetCoolerPolicyTableFn = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, coolerIndex: u32, pCoolerTable: *const NV_GPU_COOLER_POLICY_TABLE, count: u32) -> NvAPI_Status;

        /// Undocumented function.
        /// Restore the modified cooler settings to NVIDIA defaults. Supported only for NVAPI_COOLER_POLICY_PERF.
        ///
        /// pCoolerTable: Updated table of policy levels and associated cooler levels. Every non-zero policy level gets updated.
        ///
        /// count: Number of valid levels in the policy table.
        pub unsafe fn NvAPI_GPU_SetCoolerPolicyTable;
    }

    nvapi! {
        pub type GPU_RestoreCoolerPolicyTableFn = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, coolerIndex: *const u32, coolerCount: u32, policy: NV_COOLER_POLICY) -> NvAPI_Status;

        /// Undocumented function.
        /// Restores the perf table policy levels to the defaults.
        ///
        /// pCoolerIndex: Array containing absolute cooler indexes to restore. Pass NULL restore all coolers.
        ///
        /// coolerCount: Number of coolers to restore.
        pub unsafe fn NvAPI_GPU_RestoreCoolerPolicyTable;
    }

    nvbits! {
        pub enum NV_FAN_ARBITER_INFO_FLAGS / FanArbiterInfoFlags {
            /// Supports full fan stop
            NV_FAN_ARBITER_INFO_FLAGS_FAN_STOP / FAN_STOP = 1,
            /// Fan stop is enabled by default
            NV_FAN_ARBITER_INFO_FLAGS_FAN_STOP_DEFAULT / FAN_STOP_DEFAULT = 2,
        }
    }

    nvstruct! {
        pub struct NV_GPU_CLIENT_FAN_ARBITER_INFO_V1 {
            pub unknown: u32,
            pub flags: NV_FAN_ARBITER_INFO_FLAGS,
            pub arbiter_index: u32,
            pub padding: Padding<[u32; 40/4-3]>,
        }
    }

    impl NV_GPU_CLIENT_FAN_ARBITER_INFO_V1 {
        pub fn flags(&self) -> FanArbiterInfoFlags {
            FanArbiterInfoFlags::from_bits_truncate(self.flags.value)
        }
    }

    nvstruct! {
        pub struct NV_GPU_CLIENT_FAN_ARBITERS_INFO_V1 {
            pub version: NvVersion,
            pub count: u32,
            pub padding: Padding<[u32; 28/4]>,
            pub arbiters: Array<[NV_GPU_CLIENT_FAN_ARBITER_INFO_V1; 32]>, // offset 36
        }
    }

    impl NV_GPU_CLIENT_FAN_ARBITERS_INFO_V1 {
        pub fn arbiters(&self) -> &[NV_GPU_CLIENT_FAN_ARBITER_INFO_V1] {
            counted(&*self.arbiters, self.count as usize)
        }
    }

    nvversion! { @=NV_GPU_CLIENT_FAN_ARBITERS_INFO NV_GPU_CLIENT_FAN_ARBITERS_INFO_V1(1) = 1316 }

    nvapi! {
        pub type GPU_ClientFanArbitersGetInfoFn = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, arbiter: *mut NV_GPU_CLIENT_FAN_ARBITERS_INFO) -> NvAPI_Status;

        pub unsafe fn NvAPI_GPU_ClientFanArbitersGetInfo;
    }

    nvstruct! {
        pub struct NV_GPU_CLIENT_FAN_ARBITER_STATUS_V1 {
            pub unknown0: u32,
            pub unknown1: u32,
        }
    }

    impl NV_GPU_CLIENT_FAN_ARBITER_STATUS_V1 {
        pub fn fan_stop_active(&self) -> bool {
            self.unknown1 != 0
        }
    }

    nvstruct! {
        pub struct NV_GPU_CLIENT_FAN_ARBITERS_STATUS_V1 {
            pub version: NvVersion,
            pub count: u32,
            pub padding: Padding<[u32; 28/4]>,
            pub arbiters: Array<[NV_GPU_CLIENT_FAN_ARBITER_STATUS_V1; 32]>, // offset 36
        }
    }

    impl NV_GPU_CLIENT_FAN_ARBITERS_STATUS_V1 {
        pub fn arbiters(&self) -> &[NV_GPU_CLIENT_FAN_ARBITER_STATUS_V1] {
            counted(&*self.arbiters, self.count as usize)
        }
    }

    nvversion! { @=NV_GPU_CLIENT_FAN_ARBITERS_STATUS NV_GPU_CLIENT_FAN_ARBITERS_STATUS_V1(1) = 292 }

    nvapi! {
        pub type GPU_ClientFanArbitersGetStatusFn = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, arbiter: *mut NV_GPU_CLIENT_FAN_ARBITERS_STATUS) -> NvAPI_Status;

        pub unsafe fn NvAPI_GPU_ClientFanArbitersGetStatus;
    }

    nvstruct! {
        pub struct NV_GPU_CLIENT_FAN_ARBITER_CONTROL_V1 {
            pub arbiter_index: u32,
            pub flags: NV_FAN_ARBITER_CONTROL_FLAGS,
        }
    }

    nvbits! {
        pub enum NV_FAN_ARBITER_CONTROL_FLAGS / FanArbiterControlFlags {
            /// Fan stop enabled
            NV_FAN_ARBITER_CONTROL_FLAGS_FAN_STOP / FAN_STOP = 1,
        }
    }

    impl NV_GPU_CLIENT_FAN_ARBITER_CONTROL_V1 {
        pub fn flags(&self) -> FanArbiterControlFlags {
            FanArbiterControlFlags::from_bits_truncate(self.flags.value)
        }
    }

    nvstruct! {
        pub struct NV_GPU_CLIENT_FAN_ARBITERS_CONTROL_V1 {
            pub version: NvVersion,
            pub count: u32,
            pub padding: Padding<[u32; 28/4]>,
            pub arbiters: Array<[NV_GPU_CLIENT_FAN_ARBITER_CONTROL_V1; 32]>, // offset 36
        }
    }

    impl NV_GPU_CLIENT_FAN_ARBITERS_CONTROL_V1 {
        pub fn arbiters(&self) -> &[NV_GPU_CLIENT_FAN_ARBITER_CONTROL_V1] {
            counted(&*self.arbiters, self.count as usize)
        }
    }

    nvversion! { @=NV_GPU_CLIENT_FAN_ARBITERS_CONTROL NV_GPU_CLIENT_FAN_ARBITERS_CONTROL_V1(1) = 292 }

    nvapi! {
        pub type GPU_ClientFanArbitersGetControlFn = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, arbiter: *mut NV_GPU_CLIENT_FAN_ARBITERS_CONTROL) -> NvAPI_Status;

        pub unsafe fn NvAPI_GPU_ClientFanArbitersGetControl;
    }

    nvapi! {
        pub type GPU_ClientFanArbitersSetControlFn = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, arbiter: *const NV_GPU_CLIENT_FAN_ARBITERS_CONTROL) -> NvAPI_Status;

        pub unsafe fn NvAPI_GPU_ClientFanArbitersSetControl;
    }

    nvenum! {
        pub enum NV_GPU_CLIENT_FAN_COOLERS_COOLER_ID / FanCoolerId {
            NV_GPU_CLIENT_FAN_COOLERS_COOLER_ID_NONE / None = 0,
            NV_GPU_CLIENT_FAN_COOLERS_COOLER_ID_1 / Cooler1 = 1,
            NV_GPU_CLIENT_FAN_COOLERS_COOLER_ID_2 / Cooler2 = 2,
        }
    }

    nvenum_display! {
        FanCoolerId => {
            Cooler1 = "Fan1",
            Cooler2 = "Fan2",
            _ = _,
        }
    }

    nvstruct! {
        pub struct NV_GPU_CLIENT_FAN_COOLER_INFO_V1 {
            pub cooler_id: NV_GPU_CLIENT_FAN_COOLERS_COOLER_ID,
            pub tach_supported: BoolU32,
            pub tach_min_rpm: u32,
            pub tach_max_rpm: u32,
            pub padding: Padding<[u32; 8]>,
        }
    }

    nvstruct! {
        pub struct NV_GPU_CLIENT_FAN_COOLERS_INFO_V1 {
            pub version: NvVersion,
            pub flags: u32,
            pub count: u32,
            pub padding: Padding<[u32; 8]>,
            pub coolers: Array<[NV_GPU_CLIENT_FAN_COOLER_INFO_V1; 32]>, // offset 44
        }
    }

    impl NV_GPU_CLIENT_FAN_COOLERS_INFO_V1 {
        pub fn valid(&self) -> bool {
            self.flags & 1 != 0
        }

        pub fn coolers(&self) -> &[NV_GPU_CLIENT_FAN_COOLER_INFO_V1] {
            counted(&*self.coolers, self.count as usize)
        }
    }

    nvversion! { @=NV_GPU_CLIENT_FAN_COOLERS_INFO NV_GPU_CLIENT_FAN_COOLERS_INFO_V1(1) = 0x62c }

    nvapi! {
        pub type GPU_ClientFanCoolersGetInfoFn = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, coolers: *mut NV_GPU_CLIENT_FAN_COOLERS_INFO) -> NvAPI_Status;

        pub unsafe fn NvAPI_GPU_ClientFanCoolersGetInfo;
    }

    nvstruct! {
        pub struct NV_GPU_CLIENT_FAN_COOLER_STATUS_V1 {
            pub cooler_id: NV_GPU_CLIENT_FAN_COOLERS_COOLER_ID,
            pub tach_rpm: u32,
            pub level_minimum: u32,
            pub level_maximum: u32,
            pub level: u32,
            pub padding: Padding<[u32; 8]>,
        }
    }

    nvstruct! {
        pub struct NV_GPU_CLIENT_FAN_COOLERS_STATUS_V1 {
            pub version: NvVersion,
            pub count: u32,
            pub padding: Padding<[u32; 8]>,
            pub coolers: Array<[NV_GPU_CLIENT_FAN_COOLER_STATUS_V1; 32]>,
        }
    }

    impl NV_GPU_CLIENT_FAN_COOLERS_STATUS_V1 {
        pub fn coolers(&self) -> &[NV_GPU_CLIENT_FAN_COOLER_STATUS_V1] {
            counted(&*self.coolers, self.count as usize)
        }
    }

    nvversion! { @=NV_GPU_CLIENT_FAN_COOLERS_STATUS NV_GPU_CLIENT_FAN_COOLERS_STATUS_V1(1) = 0x6a8 }

    nvapi! {
        pub type GPU_ClientFanCoolersGetStatusFn = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, coolers: *mut NV_GPU_CLIENT_FAN_COOLERS_STATUS) -> NvAPI_Status;

        pub unsafe fn NvAPI_GPU_ClientFanCoolersGetStatus;
    }

    nvstruct! {
        #[derive(Default)]
        pub struct NV_GPU_CLIENT_FAN_COOLER_CONTROL_V1 {
            pub cooler_id: NV_GPU_CLIENT_FAN_COOLERS_COOLER_ID,
            pub level: u32,
            pub flags: u32,
            pub padding: Padding<[u32; 8]>,
        }
    }

    impl NV_GPU_CLIENT_FAN_COOLER_CONTROL_V1 {
        pub fn manual(&self) -> bool {
            self.flags & 1 != 0
        }

        pub fn set_manual(&mut self, manual: bool) {
            self.flags = self.flags & 0xfffffffe | if manual { 1 } else { 0 }
        }
    }

    nvstruct! {
        /// AB 19412 `ClientFanCoolers_SetControl` decode confirms this layout
        /// end-to-end: it GETs the block (version 0x105AC), mutates per-cooler
        /// `level` (entry+4) and `flags` bit0 = manual (entry+8) on the 44B
        /// stride — count byte @+8 low byte — then SETs the whole block back
        /// (RMW, never partial).
        pub struct NV_GPU_CLIENT_FAN_COOLERS_CONTROL_V1 {
            pub version: NvVersion,
            pub flags: u32,
            pub count: u32,
            pub padding: Padding<[u32; 8]>,
            pub coolers: Array<[NV_GPU_CLIENT_FAN_COOLER_CONTROL_V1; 32]>,
        }
    }

    impl NV_GPU_CLIENT_FAN_COOLERS_CONTROL_V1 {
        pub fn valid(&self) -> bool {
            self.flags & 1 != 0
        }

        pub fn set_valid(&mut self, valid: bool) {
            self.flags = self.flags & 0xfffffffe | if valid { 1 } else { 0 }
        }

        pub fn coolers(&self) -> &[NV_GPU_CLIENT_FAN_COOLER_CONTROL_V1] {
            counted(&*self.coolers, self.count as usize)
        }
    }

    nvversion! { @=NV_GPU_CLIENT_FAN_COOLERS_CONTROL NV_GPU_CLIENT_FAN_COOLERS_CONTROL_V1(1) = 0x5ac }

    nvapi! {
        pub type GPU_ClientFanCoolersGetControlFn = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, coolers: *mut NV_GPU_CLIENT_FAN_COOLERS_CONTROL) -> NvAPI_Status;

        pub unsafe fn NvAPI_GPU_ClientFanCoolersGetControl;
    }

    nvapi! {
        pub type GPU_ClientFanCoolersSetControlFn = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, coolers: *const NV_GPU_CLIENT_FAN_COOLERS_CONTROL) -> NvAPI_Status;

        pub unsafe fn NvAPI_GPU_ClientFanCoolersSetControl;
    }

    // One user-editable temperature→RPM point of the CURVE table. Layout RE'd
    // byte-for-byte from ref tool's setFanCurve/pollFanCurve and cross-checked
    // against the nvapi64_impl.dll ObjInfo handler for the ClientFanPolicies
    // {Get,Set}Control pair. The driver's Set handler enforces strict
    // monotonicity across all three dword lanes (temp, reserved, rpm) plus
    // per-point ordering — a non-increasing curve returns -5.
    nvstruct! {
        pub struct NV_GPU_CLIENT_FAN_POLICIES_POINT_V1 {
            /// input temperature, Q8.8 fixed-point (celsius × 256) — the
            /// stores `temp << 8` here and reads it back as
            /// `(x + 128) >> 8`.
            pub temp_q8: u32,
            /// reserved lane — ref tool 2 never writes it (kept from the GET
            /// snapshot); the driver still requires it monotonic.
            pub reserved: u32,
            /// target fan speed, Q16 scaled (RPM × 65536/100); ref tool 2 reads
            /// it back as `(x * 100 + 32768) / 65536`.
            pub rpm_q16: u32,
        }
    }

    // One fan-curve slot (temperature→RPM points) in the control table.
    // 52 bytes — the per-curve stride ref tool and the impl handler share.
    nvstruct! {
        pub struct NV_GPU_CLIENT_FAN_POLICIES_CURVE_V1 {
            /// curve slot index (byte @ slot+0, abs +20)
            pub index: u8,
            pub padding: Padding<[u8; 3]>,
            /// three monotonic (temp, rpm) points, each 12 bytes
            pub points: Array<[NV_GPU_CLIENT_FAN_POLICIES_POINT_V1; 3]>,
            pub tail: Array<[u8; 12]>,
        }
    }

    /// Undocumented client fan-policy curve table (structure magic `0x200DC`;
    /// legacy sibling `0x10038`). RE'd from ref tool 2 (`setFanCurve`, pane
    /// "DialogFanCurve") and nvapi64_impl.dll — both GET and SET marshal the
    /// same table through RM escape `0x07000198`. To change one curve you GET
    /// a snapshot, edit the slot (`+20 + 52·k`), then SET it back (RMW).
    /// `count` ≤ 4 curves; "Next Curve" in ref tool 2 just cycles `(idx+1) % count`.
    #[repr(C)]
    #[derive(Copy, Clone, Debug)]
    pub struct NV_GPU_CLIENT_FAN_POLICIES_CONTROL_V1 {
        /// structure magic — `0x200DC`
        pub version: u32,
        /// curve count (byte; driver rejects > 4)
        pub count: u8,
        pub header: Array<[u8; 15]>,
        /// up to 4 curve slots, each 52 bytes
        pub curves: Array<[NV_GPU_CLIENT_FAN_POLICIES_CURVE_V1; 4]>,
    }

    unsafe impl zerocopy::IntoBytes for NV_GPU_CLIENT_FAN_POLICIES_CONTROL_V1 {
        fn only_derive_is_allowed_to_implement_this_trait()
        where
            Self: Sized,
        {
        }
    }
    unsafe impl zerocopy::Immutable for NV_GPU_CLIENT_FAN_POLICIES_CONTROL_V1 {
        fn only_derive_is_allowed_to_implement_this_trait()
        where
            Self: Sized,
        {
        }
    }
    unsafe impl zerocopy::FromBytes for NV_GPU_CLIENT_FAN_POLICIES_CONTROL_V1 {
        fn only_derive_is_allowed_to_implement_this_trait()
        where
            Self: Sized,
        {
        }
    }
    unsafe impl zerocopy::TryFromBytes for NV_GPU_CLIENT_FAN_POLICIES_CONTROL_V1 {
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
    unsafe impl zerocopy::FromZeros for NV_GPU_CLIENT_FAN_POLICIES_CONTROL_V1 {
        fn only_derive_is_allowed_to_implement_this_trait()
        where
            Self: Sized,
        {
        }
    }

    /// Versionless alias used by the NVAPI function signatures (this NDA
    /// structure is magic-numbered, not size-versioned like public NVAPI V1s).
    pub type NV_GPU_CLIENT_FAN_POLICIES_CONTROL = NV_GPU_CLIENT_FAN_POLICIES_CONTROL_V1;

    impl NV_GPU_CLIENT_FAN_POLICIES_CONTROL_V1 {
        /// The `0x200DC` structure magic for `ClientFanPolicies{Get,Set}Control`.
        pub const MAGIC: u32 = 0x200DC;

        pub fn new() -> Self {
            Self {
                version: Self::MAGIC,
                count: 0,
                header: Padding { data: [0u8; 15] },
                curves: Padding {
                    data: [NV_GPU_CLIENT_FAN_POLICIES_CURVE_V1 {
                        index: 0,
                        padding: Padding { data: [0u8; 3] },
                        points: Padding {
                            data: [NV_GPU_CLIENT_FAN_POLICIES_POINT_V1 {
                                temp_q8: 0,
                                reserved: 0,
                                rpm_q16: 0,
                            }; 3],
                        },
                        tail: Padding { data: [0u8; 12] },
                    }; 4],
                },
            }
        }
    }

    impl Default for NV_GPU_CLIENT_FAN_POLICIES_CONTROL_V1 {
        fn default() -> Self {
            Self::new()
        }
    }

    nvapi! {
        pub type GPU_ClientFanPoliciesGetControlFn = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, pControl: *mut NV_GPU_CLIENT_FAN_POLICIES_CONTROL) -> NvAPI_Status;

        /// Undocumented. Fills the fan-curve table (version `0x200DC`).
        pub unsafe fn NvAPI_GPU_ClientFanPoliciesGetControl;
    }

    nvapi! {
        pub type GPU_ClientFanPoliciesSetControlFn = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, pControl: *const NV_GPU_CLIENT_FAN_POLICIES_CONTROL) -> NvAPI_Status;

        /// Undocumented. Writes the fan-curve table (version `0x200DC`).
        pub unsafe fn NvAPI_GPU_ClientFanPoliciesSetControl;
    }

    /// `ClientFanPolicies{Get,Set}Control` SMALL-V2 variant (structure magic
    /// `0x2004C` = v2|76, the same stamp the GetInfo block uses). RE'd from
    /// nvapi64_46296.dll (R465): the GetControl handler (0x18021F070) gates on
    /// `stamp == 0x10038 || stamp == 0x2004C` and the SetControl handler
    /// (0x180220980) identically — the 4-slot `0x200DC` table is R538+ only,
    /// rejected with INCOMPATIBLE_STRUCT_VERSION (-9) on R465. Geometry (from
    /// the R465 fill code): count byte at +4, ONE 52-byte curve slot at +20
    /// with the same layout as the `0x200DC` table's per-slot stride (index
    /// byte at slot+0, three 12-byte (temp_q8, reserved, rpm_q16) points,
    /// 12-byte tail), then 4 trailing bytes to 76. The driver fills/reads only
    /// slot 0 — the single-curve surface of pre-R538 generations.
    #[repr(C)]
    #[derive(Copy, Clone, Debug)]
    pub struct NV_GPU_CLIENT_FAN_POLICIES_CONTROL_SMALL_V2 {
        /// structure magic — `0x2004C`
        pub version: u32,
        /// curve count (byte at +4; the small variant driver-fills 0 or 1)
        pub count: u8,
        pub header: Padding<[u8; 15]>,
        /// the single curve slot at +20
        pub curve: NV_GPU_CLIENT_FAN_POLICIES_CURVE_V1,
        pub tail: Padding<[u8; 4]>,
    }

    unsafe impl zerocopy::IntoBytes for NV_GPU_CLIENT_FAN_POLICIES_CONTROL_SMALL_V2 {
        fn only_derive_is_allowed_to_implement_this_trait()
        where
            Self: Sized,
        {
        }
    }
    unsafe impl zerocopy::Immutable for NV_GPU_CLIENT_FAN_POLICIES_CONTROL_SMALL_V2 {
        fn only_derive_is_allowed_to_implement_this_trait()
        where
            Self: Sized,
        {
        }
    }
    unsafe impl zerocopy::FromBytes for NV_GPU_CLIENT_FAN_POLICIES_CONTROL_SMALL_V2 {
        fn only_derive_is_allowed_to_implement_this_trait()
        where
            Self: Sized,
        {
        }
    }
    unsafe impl zerocopy::TryFromBytes for NV_GPU_CLIENT_FAN_POLICIES_CONTROL_SMALL_V2 {
        fn only_derive_is_allowed_to_implement_this_trait()
        where
            Self: Sized,
        {
        }
        fn is_bit_valid<A>(candidate: zerocopy::Maybe<'_, Self, A>) -> bool
        where
            A: zerocopy::invariant::Alignment,
        {
            let _ = candidate;
            true
        }
    }
    unsafe impl zerocopy::FromZeros for NV_GPU_CLIENT_FAN_POLICIES_CONTROL_SMALL_V2 {
        fn only_derive_is_allowed_to_implement_this_trait()
        where
            Self: Sized,
        {
        }
    }

    impl NV_GPU_CLIENT_FAN_POLICIES_CONTROL_SMALL_V2 {
        /// The `0x2004C` structure magic for the small {Get,Set}Control table.
        pub const MAGIC: u32 = 0x2004C;

        pub fn new() -> Self {
            Self {
                version: Self::MAGIC,
                count: 0,
                header: Padding { data: [0u8; 15] },
                curve: NV_GPU_CLIENT_FAN_POLICIES_CURVE_V1 {
                    index: 0,
                    padding: Padding { data: [0u8; 3] },
                    points: Padding {
                        data: [NV_GPU_CLIENT_FAN_POLICIES_POINT_V1 {
                            temp_q8: 0,
                            reserved: 0,
                            rpm_q16: 0,
                        }; 3],
                    },
                    tail: Padding { data: [0u8; 12] },
                },
                tail: Padding { data: [0u8; 4] },
            }
        }
    }

    impl Default for NV_GPU_CLIENT_FAN_POLICIES_CONTROL_SMALL_V2 {
        fn default() -> Self {
            Self::new()
        }
    }

    // One per-fan-policy slot of the LEGACY V1 (`0x10038`) control table.
    // Same 52-byte slot stride as the `0x200DC`/`0x2004C` tables, but the
    // V1 path uses only two fields per slot (nvapi64_46296.dll, R465):
    //   +0  policy-id dword — GET fills it from the internal GetInfo table
    //       (`dword[52*k + 12] = dword[16*(k+1)]`); SET resolves it back to
    //       an internal index via the id→index helper (unknown id → -5
    //       InvalidArgument);
    //   +4  flag byte — SET consumes `byte & 1` into the per-policy enable
    //       flag (`internal[23*idx + 33] = byte & 1`) and ORs the policy
    //       into its selected-mask (`internal[14] |= 1 << idx`).
    // GET does not fill the flag byte — it echoes only the id list.
    nvstruct! {
        pub struct NV_GPU_CLIENT_FAN_POLICIES_SLOT_LEGACY_V1 {
            // policy-id dword (slot +0 / table +12)
            pub policy_id: u32,
            /// enable flag (slot +4 / table +16; SET consumes bit 0)
            pub flag: u8,
            pub tail: Padding<[u8; 47]>,
        }
    }

    /// `ClientFanPolicies{Get,Set}Control` LEGACY V1 table (structure magic
    /// `0x10038` = v1|56). The ONLY control surface generations before the
    /// 0x2004C/0x200DC tables serve on some boards — on the R465 reference
    /// card (GTX 1650 SUPER) the internal policy state (`v13 == 2` in the
    /// handler) makes every other stamp fail, so this is the only writable
    /// fan-policy surface there. The stamp's size field (56) does NOT bound
    /// the buffer: the handler fills/reads 52-byte slots at table +12 for
    /// up to `count` (≤ 4) entries — same table geometry as the `0x200DC`
    /// table, 220 bytes total (precedent: ClientPStateLimitStatus sends a
    /// 164-byte buffer under the 136-byte 0x10088 stamp). Fields:
    ///   +0   version magic 0x10038
    ///   +4   slot count (byte; > 4 → -116 InvalidArgument)
    ///   +12  4 × 52-byte slots (see the slot struct)
    /// Verdict: a per-fan-policy ENABLE-FLAG table, not a temperature→RPM
    /// curve table — curve-point writes have no V1 surface.
    #[repr(C)]
    #[derive(Copy, Clone, Debug)]
    pub struct NV_GPU_CLIENT_FAN_POLICIES_CONTROL_LEGACY_V1 {
        /// structure magic — `0x10038`
        pub version: u32,
        /// slot count (byte at +4; 0 on GET = driver refreshes via GetInfo)
        pub count: u8,
        pub header: Padding<[u8; 7]>,
        /// up to 4 policy slots at +12
        pub slots: Array<[NV_GPU_CLIENT_FAN_POLICIES_SLOT_LEGACY_V1; 4]>,
    }

    unsafe impl zerocopy::IntoBytes for NV_GPU_CLIENT_FAN_POLICIES_CONTROL_LEGACY_V1 {
        fn only_derive_is_allowed_to_implement_this_trait()
        where
            Self: Sized,
        {
        }
    }
    unsafe impl zerocopy::Immutable for NV_GPU_CLIENT_FAN_POLICIES_CONTROL_LEGACY_V1 {
        fn only_derive_is_allowed_to_implement_this_trait()
        where
            Self: Sized,
        {
        }
    }
    unsafe impl zerocopy::FromBytes for NV_GPU_CLIENT_FAN_POLICIES_CONTROL_LEGACY_V1 {
        fn only_derive_is_allowed_to_implement_this_trait()
        where
            Self: Sized,
        {
        }
    }
    unsafe impl zerocopy::TryFromBytes for NV_GPU_CLIENT_FAN_POLICIES_CONTROL_LEGACY_V1 {
        fn only_derive_is_allowed_to_implement_this_trait()
        where
            Self: Sized,
        {
        }
        fn is_bit_valid<A>(candidate: zerocopy::Maybe<'_, Self, A>) -> bool
        where
            A: zerocopy::invariant::Alignment,
        {
            let _ = candidate;
            true
        }
    }
    unsafe impl zerocopy::FromZeros for NV_GPU_CLIENT_FAN_POLICIES_CONTROL_LEGACY_V1 {
        fn only_derive_is_allowed_to_implement_this_trait()
        where
            Self: Sized,
        {
        }
    }

    impl NV_GPU_CLIENT_FAN_POLICIES_CONTROL_LEGACY_V1 {
        /// The `0x10038` structure magic for the legacy {Get,Set}Control table.
        pub const MAGIC: u32 = 0x10038;

        pub fn new() -> Self {
            Self {
                version: Self::MAGIC,
                count: 0,
                header: Padding { data: [0u8; 7] },
                slots: Padding {
                    data: [NV_GPU_CLIENT_FAN_POLICIES_SLOT_LEGACY_V1 {
                        policy_id: 0,
                        flag: 0,
                        tail: Padding { data: [0u8; 47] },
                    }; 4],
                },
            }
        }
    }

    impl Default for NV_GPU_CLIENT_FAN_POLICIES_CONTROL_LEGACY_V1 {
        fn default() -> Self {
            Self::new()
        }
    }

    /// ClientFanPolicies GetInfo capabilities block (structure magic
    /// `0x2004C`, 76 bytes). Size/magic corroborated by EVGA Precision X1
    /// 1.3.7 (ManagedNvApi.dll `getFanCurve` GetInfo path); field layout
    /// beyond the version dword is opaque until live-decoded.
    #[repr(C)]
    #[derive(Copy, Clone, Debug)]
    pub struct NV_GPU_CLIENT_FAN_POLICIES_INFO_V1 {
        /// structure magic — `0x2004C` (v2 | 76)
        pub version: u32,
        /// opaque driver-filled capability fields (72 bytes)
        pub data: [u8; 72],
    }

    /// Versionless alias used by the NVAPI function signatures.
    pub type NV_GPU_CLIENT_FAN_POLICIES_INFO = NV_GPU_CLIENT_FAN_POLICIES_INFO_V1;

    impl NV_GPU_CLIENT_FAN_POLICIES_INFO_V1 {
        /// The `0x2004C` structure magic for `ClientFanPoliciesGetInfo`.
        pub const MAGIC: u32 = 0x2004C;

        pub fn new() -> Self {
            Self {
                version: Self::MAGIC,
                data: [0u8; 72],
            }
        }
    }

    impl Default for NV_GPU_CLIENT_FAN_POLICIES_INFO_V1 {
        fn default() -> Self {
            Self::new()
        }
    }

    nvapi! {
        pub type GPU_ClientFanPoliciesGetInfoFn = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, pInfo: *mut NV_GPU_CLIENT_FAN_POLICIES_INFO) -> NvAPI_Status;

        /// Undocumented. Returns the fan-policy capabilities block
        /// (version `0x2004C`, 76 bytes).
        pub unsafe fn NvAPI_GPU_ClientFanPoliciesGetInfo;
    }

    /// ClientFanPolicies GetInfo LEGACY capabilities block (structure magic
    /// `0x1003C`, 60 bytes) — the only layout R391-era drivers accept (they
    /// reject the `0x2004C` V2 stamp with INCOMPATIBLE_STRUCT_VERSION).
    /// Layout RE'd from the 391.35 nvapi64.dll GetInfo handler (0x180111F10):
    /// the driver runs RM escape 0x07000038 (cmd 0x20800532) which fills a
    /// 232-byte internal fanPolicyInfo table — dword 0 = policy mask (≤16
    /// bits, indices ≥0x10 rejected), byte +4 = active-policy index — then
    /// emits one 12-byte entry per set mask bit:
    ///   +0x00 u32  dword0 (not written by the handler on the GET path; may
    ///              be a request field or policy id from another revision)
    ///   +0x04 u32  active marker — 1 on the entry whose mask-bit index
    ///              equals the internal active-policy byte
    ///   +0x08 u32  flags — bit0 from per-policy record byte [14·i+13],
    ///              bit1 from byte [14·i+14] (semantics TBD via live probe)
    /// Unlike the V2 (0x2004C) path this layout carries NO curve points — it
    /// is the R391-era "which fan policies exist / which is active" query.
    #[repr(C)]
    #[derive(Copy, Clone, Debug)]
    pub struct NV_GPU_CLIENT_FAN_POLICIES_INFO_LEGACY_V1 {
        /// structure magic — `0x1003C` (v1 | 60)
        pub version: u32,
        /// +0x04: flags — bit0 set when the driver emitted ≥1 entry
        pub flags: u32,
        /// +0x08: emitted entry count (≤ 4 on the observed path)
        pub count: u8,
        /// +0x09..+0x0C padding
        pub padding: [u8; 3],
        /// +0x0C: 4 × 12-byte entries
        pub entries: [NV_GPU_CLIENT_FAN_POLICIES_INFO_LEGACY_ENTRY; 4],
    }

    /// One 12-byte policy entry of the legacy (`0x1003C`) GetInfo block.
    #[repr(C)]
    #[derive(Copy, Clone, Debug, Default)]
    pub struct NV_GPU_CLIENT_FAN_POLICIES_INFO_LEGACY_ENTRY {
        /// +0x00: not written by the 391.35 GET handler (see struct docs)
        pub dword0: u32,
        /// +0x04: 1 on the active policy, 0 otherwise
        pub active: u32,
        /// +0x08: bit0/bit1 capability flags per policy
        pub flags: u32,
    }

    impl NV_GPU_CLIENT_FAN_POLICIES_INFO_LEGACY_V1 {
        /// The `0x1003C` structure magic accepted by legacy drivers.
        pub const MAGIC: u32 = 0x1003C;

        pub fn new() -> Self {
            Self {
                version: Self::MAGIC,
                flags: 0,
                count: 0,
                padding: [0u8; 3],
                entries: [Default::default(); 4],
            }
        }
    }

    impl Default for NV_GPU_CLIENT_FAN_POLICIES_INFO_LEGACY_V1 {
        fn default() -> Self {
            Self::new()
        }
    }

    // ------------------------------------------------------------------
    // FanPolicy whole-block reset family (NDA). RE'd from ref tool 2
    // `GPUHandle::resetFanCurve` (sub_140030830): GET the full 0x14AC-byte
    // fan-policy block, write `1 << curve_index` into the bitmask dword at
    // +0x04 and set the flag bit0 at +0x08, SET it back — the driver
    // restores that curve slot to factory. This is ref tool 2's NVAPI fan
    // reset, NOT the public RestoreCoolerSettings (which the driver rejects
    // with NOT_SUPPORTED on GPUs whose user-mode cooler table isn't
    // exposed, e.g. desktop 3060/2070; NVML's SetDefaultFanSpeed_v2 goes
    // through a separate RM arbiter channel and works there).
    //
    // Struct layout (magic 0x214AC = size 0x14AC | version 2):
    //   +0x00 u32  magic 0x214AC
    //   +0x04 u32  reset bitmask: bit N set = reset curve slot N
    //   +0x08 u32  flag dword: bit0 set by ref tool 2's reset (meaning: apply)
    //   +0x0C..    opaque driver-filled policy data (memset from +0x0C,
    //              0x14A4 bytes; GET fills the rest first)
    // Cross-checked against nvapi64_impl.dll's 0x214AC handler.
    // ------------------------------------------------------------------
    pub const NV_GPU_FAN_POLICY_CONTROL_SIZE: usize = 0x14AC;
    pub const NV_GPU_FAN_POLICY_CONTROL_MAGIC: u32 = 0x214AC;
    /// V2 magic alias (`0x214AC`): matches
    /// [`NV_GPU_FAN_POLICY_CONTROL_MAGIC`].
    pub const NV_GPU_FAN_POLICY_CONTROL_V2_MAGIC: u32 = 0x214AC;
    /// V2 block size (`0x14AC` bytes).
    pub const NV_GPU_FAN_POLICY_CONTROL_V2_SIZE: usize = 0x14AC;
    /// V1 magic (`0x10EAC` = size 0xEAC | version 1) accepted alongside V2
    /// by the 621.40 `FanPolicy{Get,Set}Control` handlers.
    pub const NV_GPU_FAN_POLICY_CONTROL_V1_MAGIC: u32 = 0x10EAC;
    /// V1 block size (`0xEAC` bytes).
    pub const NV_GPU_FAN_POLICY_CONTROL_V1_SIZE: usize = 0xEAC;
    /// Byte offset of the per-curve reset bitmask within the V2 FanPolicy block.
    pub const NV_GPU_FAN_POLICY_OFF_RESET_MASK: usize = 0x04;
    /// Byte offset of the flag dword (bit0 = apply/reset marker) within the V2
    /// FanPolicy block.
    pub const NV_GPU_FAN_POLICY_OFF_FLAGS: usize = 0x08;

    nvstruct! {
        /// FanPolicy control V1 block (structure magic `0x10EAC`, `0xEAC` B).
        ///
        /// 621.40 handlers `0x1801F8E70` (GetControl) and `0x1801F9E80`
        /// (SetControl) accept both V2 magic `0x214AC` and this V1 magic
        /// `0x10EAC` at `+0`; other stamps return -9. The V1 branch differs
        /// from V2 (the handler's extra field copies are V2-only). Only the
        /// magic and total size are proven for V1; the payload is opaque.
        pub struct NV_GPU_FAN_POLICY_CONTROL_V1 {
            /// Structure magic — `0x10EAC`.
            pub version: u32,
            /// Opaque payload (`0xEA8` bytes); not decoded.
            pub payload: Array<[u8; 0xEAC - 4]>,
        }
    }

    impl NV_GPU_FAN_POLICY_CONTROL_V1 {
        /// The `0x10EAC` structure magic for the V1 FanPolicy block.
        pub const MAGIC: u32 = NV_GPU_FAN_POLICY_CONTROL_V1_MAGIC;

        pub fn new() -> Self {
            let mut value = Self::zeroed();
            value.version = Self::MAGIC;
            value
        }
    }

    impl Default for NV_GPU_FAN_POLICY_CONTROL_V1 {
        fn default() -> Self {
            Self::new()
        }
    }

    nvstruct! {
        /// FanPolicy control V2 block (structure magic `0x214AC` = size
        /// 0x14AC | version 2).
        ///
        /// Layout RE'd from ref tool 2's `resetFanCurve` and cross-checked
        /// against the impl.dll fallback:
        ///   `+0x00` magic `0x214AC`, `+0x04` reset bitmask (bit N = reset
        ///   curve slot N), `+0x08` flag dword (bit0 = apply), `+0x0C..`
        ///   opaque driver-filled policy data.
        pub struct NV_GPU_FAN_POLICY_CONTROL_V2 {
            /// Structure magic — `0x214AC`.
            pub version: u32,
            /// Reset bitmask at `+0x04`: bit N set = reset curve slot N.
            pub reset_mask: u32,
            /// Flag dword at `+0x08`: bit0 is the apply/reset marker.
            pub flags: u32,
            /// Opaque driver-filled policy data (`+0x0C..+0x14AC`, 0x14A0 B).
            pub payload: Array<[u8; 0x14AC - 12]>,
        }
    }

    impl NV_GPU_FAN_POLICY_CONTROL_V2 {
        /// The `0x214AC` structure magic for the V2 FanPolicy block.
        pub const MAGIC: u32 = NV_GPU_FAN_POLICY_CONTROL_V2_MAGIC;

        pub fn new() -> Self {
            let mut value = Self::zeroed();
            value.version = Self::MAGIC;
            value
        }
    }

    impl Default for NV_GPU_FAN_POLICY_CONTROL_V2 {
        fn default() -> Self {
            Self::new()
        }
    }

    /// Default versionless alias used by the FanPolicy function signatures;
    /// pins the preferred V2 layout (`0x214AC`). Callers using the V1 stamp
    /// cast to `NV_GPU_FAN_POLICY_CONTROL_V1`.
    pub type NV_GPU_FAN_POLICY_CONTROL = NV_GPU_FAN_POLICY_CONTROL_V2;

    nvapi! {
        pub type GPU_FanPolicyGetControlFn = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, pPolicy: *mut NV_GPU_FAN_POLICY_CONTROL) -> NvAPI_Status;

        /// Undocumented (NDA 0x0FE87B7F). Fills the full fan-policy block.
        ///
        /// 621.40 handler `0x1801F8E70` accepts structure magic `0x214AC`
        /// (`NV_GPU_FAN_POLICY_CONTROL_V2_MAGIC`, V2, 0x14AC B) and V1 magic
        /// `0x10EAC` (`NV_GPU_FAN_POLICY_CONTROL_V1_MAGIC`, V1, 0xEAC B) at
        /// `+0`; other stamps return -9. V1 branch differs from V2 (extra
        /// fields are copied only for V2). RE'd from ref tool 2's resetFanCurve.
        pub unsafe fn NvAPI_GPU_FanPolicyGetControl;
    }

    nvapi! {
        pub type GPU_FanPolicySetControlFn = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, pPolicy: *const NV_GPU_FAN_POLICY_CONTROL) -> NvAPI_Status;

        /// Undocumented (NDA 0x2B2A2A45). Writes the full fan-policy block;
        /// a set bit in the V2 `+0x04` bitmask resets that curve slot to
        /// factory.
        ///
        /// 621.40 handler `0x1801F9E80` accepts both V2 magic `0x214AC`
        /// (`0x14AC` B) and V1 magic `0x10EAC` (`0xEAC` B) at `+0`; other
        /// stamps return -9. V1 branch differs from V2. RE'd from ref tool 2's
        /// resetFanCurve.
        pub unsafe fn NvAPI_GPU_FanPolicySetControl;
    }

    // ------------------------------------------------------------------
    // Private FanCoolers family (NDA). RE'd from ref tool
    // `GPUHandle::setFanSim` (sub_140030F40): the private cooler info +
    // control path used for RPM-direct fan simulation. DISTINCT from the
    // public ClientFanCoolers family (0xFB85B01E etc.) — different IDs,
    // different structures, richer data (per-cooler type + min/max RPM).
    //
    // Four IDs (all already in nvid.rs):
    //   FanCoolerGetInfo     0x65CE5BFC  struct 0x108A8 (2216B)
    //   FanCoolerGetStatus   0x3CC2D181  struct 0x210A8 (4264B)
    //   FanCoolerGetControl  0xCF86B990  struct 0x210AC (4268B)
    //   FanCoolerSetControl  0xEB44E8AA  struct 0x210AC (4268B)
    //
    // Info struct (0x108A8 = version 1, size 0x8A8 = 2216B):
    //   +0x00 u32  magic 0x108A8
    //   +0x04 u32  32-bit cooler presence MASK (bit i = cooler i exists;
    //              NOT a count — popcount it. ref tool 2 pollFanSpeed iterates
    //              bits, so a GPU with 2 fans can report bits 0,1,2 set).
    //
    // Control struct (0x210AC, per-cooler stride 33 dword = 0x84):
    //   +0x00 u32  magic 0x210AC
    //   +0x04 u32  cooler mask (copied from info+0x04)
    //   entry[k] fields at dword[33*k + N]:
    //     dword 11  u32 cooler type (0=active, 1=pwm, 2=pwm-tach)
    //     dword 20  u32 min (driver scale — on some GPUs this is the
    //               normalized 0..65536 duty scale, NOT physical RPM)
    //     dword 21  u32 max (driver scale)
    //     dword 22  u32 enable bitmask (bit0 = simulation active)
    //     dword 23  u32 level (RPM mode: ((v-min)<<16)/(max-min) —
    //               effectively a 0..65536 duty scale; pwm-tach: raw)
    //     dword 24  u32 min PWM, dword 25 u32 max PWM
    //     dword 26/27  PWM enable/level
    //     dword 30/31  tach enable/level
    //
    // Status struct (0x210A8, per-cooler stride 33 dword — same indexing):
    //   dword 10   u32 tach-type (0=active → dword 19 is current RPM)
    //   dword 19   u32 current speed (driver scale, same unit as min/max)
    //   dword 20   u32 current fan level (Q16.16, 65536 = 100%); live
    //              Turing 620.70.10: 26569 → 40.54%, matching the public
    //              ClientFanCoolersGetStatus level (41%) and NVML fan.speed.
    //   dword 21   u32 level ceiling (same Q16.16 scale; live 65536 = 100%)
    //   dword 22   u32 second level copy / target (live 26551 ≈ 40.51%)
    //   dword 23   u32 mirrored current level (live 26569 ≈ 40.54%)
    //   dword 24   u32 current PWM duty (Q16.16, ×100/65536 → percent);
    //              live Turing 620.70.10: 20382/21365 → 31.11/32.60%, a
    //              distinct PWM-duty value from the fan-speed level above.
    //   dword 25   u32 V2-only extra PWM field (V1 handler branch skips it;
    //              live 20414 ≈ 31.15%)
    //
    // IMPORTANT: the "RPM" fields are in the DRIVER's scale. On the 2070
    // desktop the scale is the normalized 0..65536 duty grid (set v =
    // v/65536 × 100% duty), on other GPUs it may be raw RPM. The SET
    // value and the physical result are two different numbers by design;
    // surface min/max/current so the caller can see the actual grid.
    // ------------------------------------------------------------------
    pub const NV_GPU_FAN_COOLER_INFO_MAGIC: u32 = 0x108A8;
    pub const NV_GPU_FAN_COOLER_INFO_SIZE: usize = 0x8A8;
    /// V1 alias for the FanCooler info magic (`0x108A8`).
    pub const NV_GPU_FAN_COOLER_INFO_V1_MAGIC: u32 = 0x108A8;
    /// V1 FanCooler info size (`0x8A8` bytes).
    pub const NV_GPU_FAN_COOLER_INFO_V1_SIZE: usize = 0x8A8;
    pub const NV_GPU_FAN_COOLER_STATUS_MAGIC: u32 = 0x210A8;
    pub const NV_GPU_FAN_COOLER_STATUS_SIZE: usize = 0x10A8;
    /// V2 status magic alias (`0x210A8`).
    pub const NV_GPU_FAN_COOLER_STATUS_V2_MAGIC: u32 = 0x210A8;
    /// V2 FanCooler status size (`0x10A8` bytes).
    pub const NV_GPU_FAN_COOLER_STATUS_V2_SIZE: usize = 0x10A8;
    /// V1 status stamp (0x108A8, 2216 B) — version-pass only on fanless
    /// GB10 (-104); same per-cooler dword geometry within buffer bounds.
    pub const NV_GPU_FAN_COOLER_STATUS_V1_MAGIC: u32 = 0x108A8;
    pub const NV_GPU_FAN_COOLER_STATUS_V1_SIZE: usize = 0x8A8;
    pub const NV_GPU_FAN_COOLER_CONTROL_MAGIC: u32 = 0x210AC;
    pub const NV_GPU_FAN_COOLER_CONTROL_SIZE: usize = 0x10AC;
    /// V2 control magic alias (`0x210AC`).
    pub const NV_GPU_FAN_COOLER_CONTROL_V2_MAGIC: u32 = 0x210AC;
    /// V2 FanCooler control size (`0x10AC` bytes).
    pub const NV_GPU_FAN_COOLER_CONTROL_V2_SIZE: usize = 0x10AC;
    /// V1 control stamp (0x10A2C, 2604 B) — version-pass then -104 on
    /// fanless GB10; capacity limited by the 2604-byte buffer.
    pub const NV_GPU_FAN_COOLER_CONTROL_V1_MAGIC: u32 = 0x10A2C;
    pub const NV_GPU_FAN_COOLER_CONTROL_V1_SIZE: usize = 0xA2C;
    /// Per-cooler entry stride (33 dword = 0x84 bytes). Field addressing is
    /// `dword[33*cooler + field_idx]` straight from the struct base — the
    /// magic/count header occupies entry0's first two dword slots and the
    /// driver tolerates that overlap (ref tool 2's exact arithmetic).
    pub const NV_GPU_FAN_COOLER_ENTRY_STRIDE: usize = 0x84;
    /// Byte offset of the first entry (= 0; fields index from struct base).
    pub const NV_GPU_FAN_COOLER_ENTRY0_BASE: usize = 0x00;
    // Per-cooler field offsets (dword index × 4, from struct base +
    // cooler * 0x84). RE'd from ref tool 2 v19[33*v4 + N]:
    pub const NV_GPU_FAN_COOLER_OFF_TYPE: usize = 11 * 4; // dword 11
    pub const NV_GPU_FAN_COOLER_OFF_MIN_RPM: usize = 20 * 4; // dword 20
    pub const NV_GPU_FAN_COOLER_OFF_MAX_RPM: usize = 21 * 4; // dword 21
    pub const NV_GPU_FAN_COOLER_OFF_ENABLE: usize = 22 * 4; // dword 22
    pub const NV_GPU_FAN_COOLER_OFF_LEVEL: usize = 23 * 4; // dword 23
    pub const NV_GPU_FAN_COOLER_OFF_MIN_PWM: usize = 24 * 4; // dword 24
    pub const NV_GPU_FAN_COOLER_OFF_MAX_PWM: usize = 25 * 4; // dword 25
    pub const NV_GPU_FAN_COOLER_OFF_PWM_ENABLE: usize = 26 * 4; // dword 26
    pub const NV_GPU_FAN_COOLER_OFF_PWM_LEVEL: usize = 27 * 4; // dword 27
    pub const NV_GPU_FAN_COOLER_OFF_TACH_ENABLE: usize = 30 * 4; // dword 30
    pub const NV_GPU_FAN_COOLER_OFF_TACH_LEVEL: usize = 31 * 4; // dword 31
    // Status-struct field offsets (dword index × 4, same 33-dword stride):
    pub const NV_GPU_FAN_COOLER_OFF_ST_TYPE: usize = 10 * 4; // dword 10 (tach kind)
    pub const NV_GPU_FAN_COOLER_OFF_ST_CURRENT: usize = 19 * 4; // dword 19 (current speed)
    /// Status dword 20: current fan level on the Q16.16 0..65536 scale
    /// (65536 = 100%). Matches public ClientFanCoolersGetStatus level and
    /// NVML fan speed on live Turing 620.70.10; distinct from PWM duty
    /// (ST_PWM). Convert with exact `raw * 100 / 65536`, clamped to 100.
    pub const NV_GPU_FAN_COOLER_OFF_ST_LEVEL: usize = 20 * 4; // dword 20 (current level Q16)
    /// Status dword 21: level ceiling on the same Q16.16 scale (live 65536).
    pub const NV_GPU_FAN_COOLER_OFF_ST_LEVEL_MAX: usize = 21 * 4; // dword 21 (max level Q16)
    /// Status dword 24: current PWM duty on the Q16.16 0..65536 scale
    /// (not the tach/public fan-speed percentage). Convert with exact
    /// `raw * 100 / 65536`, clamped to 100.
    pub const NV_GPU_FAN_COOLER_OFF_ST_PWM: usize = 24 * 4; // dword 24 (current PWM duty Q16)
    /// Status dword 25 (V2 layouts only): extra PWM field skipped by the V1
    /// handler branch; not decoded by callers.
    pub const NV_GPU_FAN_COOLER_OFF_ST_PWM_V2: usize = 25 * 4; // dword 25 (V2-only PWM Q16)

    nvstruct! {
        /// Private FanCooler info block (structure magic `0x108A8`,
        /// `0x8A8` = 2216 B).
        ///
        /// 621.40 handler `0x1801F74E0` gates on magic `0x108A8` at `+0`
        /// (else -9). `+0x04` is a 32-bit cooler presence mask (bit i = cooler
        /// i exists, NOT a count); the remaining payload is opaque.
        pub struct NV_GPU_FAN_COOLER_INFO_V1 {
            /// Structure magic — `0x108A8`.
            pub version: u32,
            /// Cooler presence mask at `+0x04`.
            pub cooler_mask: u32,
            /// Opaque payload (`+0x08..+0x8A8`, 0x8A0 B); not decoded.
            pub payload: Array<[u8; 0x8A8 - 8]>,
        }
    }

    impl NV_GPU_FAN_COOLER_INFO_V1 {
        /// The `0x108A8` structure magic for `FanCoolerGetInfo`.
        pub const MAGIC: u32 = NV_GPU_FAN_COOLER_INFO_V1_MAGIC;

        pub fn new() -> Self {
            let mut value = Self::zeroed();
            value.version = Self::MAGIC;
            value
        }
    }

    impl Default for NV_GPU_FAN_COOLER_INFO_V1 {
        fn default() -> Self {
            Self::new()
        }
    }

    /// Default alias for the FanCooler info block (V1 only).
    pub type NV_GPU_FAN_COOLER_INFO = NV_GPU_FAN_COOLER_INFO_V1;

    nvstruct! {
        /// Private FanCooler control V1 block (structure magic `0x10A2C`,
        /// `0xA2C` = 2604 B).
        ///
        /// 621.40 handlers `0x1801F6F60` (GetControl) and `0x1801F7F90`
        /// (SetControl) accept both V2 magic `0x210AC` and this V1 magic
        /// `0x10A2C` at `+0`; other stamps return -9. The V1 branch skips the
        /// extra field copies done for V2. Only magic and size are proven for
        /// V1; the payload is opaque.
        pub struct NV_GPU_FAN_COOLER_CONTROL_V1 {
            /// Structure magic — `0x10A2C`.
            pub version: u32,
            /// Second header dword at `+4`; not decoded for V1.
            pub header: u32,
            /// Opaque payload (`+0x08..+0xA2C`, 0xA24 B); not decoded.
            pub payload: Array<[u8; 0xA2C - 8]>,
        }
    }

    impl NV_GPU_FAN_COOLER_CONTROL_V1 {
        /// The `0x10A2C` structure magic for the V1 FanCooler control block.
        pub const MAGIC: u32 = NV_GPU_FAN_COOLER_CONTROL_V1_MAGIC;

        pub fn new() -> Self {
            let mut value = Self::zeroed();
            value.version = Self::MAGIC;
            value
        }
    }

    impl Default for NV_GPU_FAN_COOLER_CONTROL_V1 {
        fn default() -> Self {
            Self::new()
        }
    }

    nvstruct! {
        /// Private FanCooler control V2 block (structure magic `0x210AC`,
        /// `0x10AC` = 4268 B).
        ///
        /// 621.40 handlers `0x1801F6F60` (GetControl) and `0x1801F7F90`
        /// (SetControl) gate on `0x210AC` at `+0` (V1 `0x10A2C` is also
        /// accepted). `+0x04` is the cooler mask copied from info `+0x04`;
        /// per-cooler fields use the 33-dword (`0x84`) stride documented by
        /// the `NV_GPU_FAN_COOLER_OFF_*` constants, which overlaps the header
        /// (ref tool 2 arithmetic). The payload after the mask is opaque here;
        /// use the offset constants to address fields.
        pub struct NV_GPU_FAN_COOLER_CONTROL_V2 {
            /// Structure magic — `0x210AC`.
            pub version: u32,
            /// Cooler mask at `+0x04` (copied from info `+0x04`).
            pub cooler_mask: u32,
            /// Opaque payload (`+0x08..+0x10AC`, 0x10A4 B); per-cooler
            /// fields are addressed through `NV_GPU_FAN_COOLER_OFF_*` from the
            /// struct base (the header overlaps entry 0's first two dwords).
            pub payload: Array<[u8; 0x10AC - 8]>,
        }
    }

    impl NV_GPU_FAN_COOLER_CONTROL_V2 {
        /// The `0x210AC` structure magic for the V2 FanCooler control block.
        pub const MAGIC: u32 = NV_GPU_FAN_COOLER_CONTROL_V2_MAGIC;

        pub fn new() -> Self {
            let mut value = Self::zeroed();
            value.version = Self::MAGIC;
            value
        }
    }

    impl Default for NV_GPU_FAN_COOLER_CONTROL_V2 {
        fn default() -> Self {
            Self::new()
        }
    }

    /// Default versionless alias used by the FanCooler control signatures;
    /// pins the preferred V2 layout (`0x210AC`). Callers using the V1 stamp
    /// cast to `NV_GPU_FAN_COOLER_CONTROL_V1`.
    pub type NV_GPU_FAN_COOLER_CONTROL = NV_GPU_FAN_COOLER_CONTROL_V2;

    nvstruct! {
        /// Private FanCooler status V1 block (structure magic `0x108A8`,
        /// `0x8A8` = 2216 B).
        ///
        /// 621.40 handler `0x1801F7A60` accepts both V2 magic `0x210A8` and
        /// V1 magic `0x108A8` at `+0`; other stamps return -9. The V1 branch
        /// differs from V2 at `0x1801F7E61`/`0x1801F7E84`. Only magic and size
        /// are proven for V1; the payload is opaque.
        pub struct NV_GPU_FAN_COOLER_STATUS_V1 {
            /// Structure magic — `0x108A8`.
            pub version: u32,
            /// Second header dword at `+4`; not decoded for V1.
            pub header: u32,
            /// Opaque payload (`+0x08..+0x8A8`, 0x8A0 B); not decoded.
            pub payload: Array<[u8; 0x8A8 - 8]>,
        }
    }

    impl NV_GPU_FAN_COOLER_STATUS_V1 {
        /// The `0x108A8` structure magic for the V1 FanCooler status block.
        pub const MAGIC: u32 = NV_GPU_FAN_COOLER_STATUS_V1_MAGIC;

        pub fn new() -> Self {
            let mut value = Self::zeroed();
            value.version = Self::MAGIC;
            value
        }
    }

    impl Default for NV_GPU_FAN_COOLER_STATUS_V1 {
        fn default() -> Self {
            Self::new()
        }
    }

    nvstruct! {
        /// Private FanCooler status V2 block (structure magic `0x210A8`,
        /// `0x10A8` = 4264 B).
        ///
        /// 621.40 handler `0x1801F7A60` gates on `0x210A8` at `+0` (V1
        /// `0x108A8` is also accepted). The per-cooler fields use the same
        /// 33-dword (`0x84`) stride as the control block: dword 10 tach type,
        /// dword 19 current speed (driver scale), dword 24 current PWM (Q16).
        /// The payload after the header is opaque here; use the
        /// `NV_GPU_FAN_COOLER_OFF_ST_*` constants from the struct base.
        pub struct NV_GPU_FAN_COOLER_STATUS_V2 {
            /// Structure magic — `0x210A8`.
            pub version: u32,
            /// Second header dword at `+4`; semantics not decoded.
            pub header: u32,
            /// Opaque payload (`+0x08..+0x10A8`, 0x10A0 B); per-cooler fields
            /// are addressed through `NV_GPU_FAN_COOLER_OFF_ST_*` from the
            /// struct base.
            pub payload: Array<[u8; 0x10A8 - 8]>,
        }
    }

    impl NV_GPU_FAN_COOLER_STATUS_V2 {
        /// The `0x210A8` structure magic for the V2 FanCooler status block.
        pub const MAGIC: u32 = NV_GPU_FAN_COOLER_STATUS_V2_MAGIC;

        pub fn new() -> Self {
            let mut value = Self::zeroed();
            value.version = Self::MAGIC;
            value
        }
    }

    impl Default for NV_GPU_FAN_COOLER_STATUS_V2 {
        fn default() -> Self {
            Self::new()
        }
    }

    /// Default versionless alias used by the FanCooler status signature;
    /// pins the preferred V2 layout (`0x210A8`). Callers using the V1 stamp
    /// cast to `NV_GPU_FAN_COOLER_STATUS_V1`.
    pub type NV_GPU_FAN_COOLER_STATUS = NV_GPU_FAN_COOLER_STATUS_V2;

    nvapi! {
        pub type GPU_FanCoolerGetInfoFn = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, pInfo: *mut NV_GPU_FAN_COOLER_INFO) -> NvAPI_Status;

        /// Undocumented (NDA 0x65CE5BFC). Fills the private cooler info
        /// struct (magic 0x108A8): per-cooler type + min/max RPM range.
        /// RE'd from ref tool 2's setFanSim.
        ///
        /// 621.40 handler `0x1801F74E0` accepts only magic `0x108A8`
        /// (`NV_GPU_FAN_COOLER_INFO_V1_MAGIC`, `0x8A8` B) at `+0`; other magic
        /// returns -9. The typed struct carries magic at `+0` and cooler mask
        /// at `+4`; `Default` writes `0x108A8`.
        pub unsafe fn NvAPI_GPU_FanCoolerGetInfo;
    }

    nvapi! {
        pub type GPU_FanCoolerGetControlFn = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, pControl: *mut NV_GPU_FAN_COOLER_CONTROL) -> NvAPI_Status;

        /// Undocumented (NDA 0xCF86B990). Fills the private cooler control
        /// struct: per-cooler enable/level snapshot. RE'd from ref tool 2's
        /// setFanSim (RMW baseline).
        ///
        /// 621.40 handler `0x1801F6F60` accepts V2 magic `0x210AC`
        /// (`NV_GPU_FAN_COOLER_CONTROL_V2_MAGIC`, 0x10AC B) and V1 magic
        /// `0x10A2C` (`NV_GPU_FAN_COOLER_CONTROL_V1_MAGIC`, 0xA2C B) at `+0`;
        /// other magic returns -9. The V1 branch skips the extra field copies
        /// at `0x1801F7390`/`0x1801F73DA` that the V2 path performs. The
        /// default type alias pins V2.
        pub unsafe fn NvAPI_GPU_FanCoolerGetControl;
    }

    nvapi! {
        pub type GPU_FanCoolerGetStatusFn = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, pStatus: *mut NV_GPU_FAN_COOLER_STATUS) -> NvAPI_Status;

        /// Undocumented (NDA 0x3CC2D181). Fills the private cooler status
        /// struct (magic 0x210A8): per-cooler current speed (dword 19,
        /// driver scale), fan level (dword 20, Q16.16) and PWM duty
        /// (dword 24, Q16.16). RE'd from ref tool 2 pollFanSpeed.
        ///
        /// Stamp ladder (live Linux 620 + 621.40 handler `0x1801F7A60`): V2
        /// 0x210A8 (`NV_GPU_FAN_COOLER_STATUS_V2_MAGIC`, 4264 B) and V1
        /// 0x108A8 (`NV_GPU_FAN_COOLER_STATUS_V1_MAGIC`, 2216 B) both pass
        /// the version gate (fanless GB10 then returns -104); the V1 branch
        /// differs at `0x1801F7E61`/`0x1801F7E84`. The GPU-Z-reported
        /// alternate 0x20AB0 (2736 B) is REJECTED with -9 on Linux 620,
        /// contradicting the older GPU-Z note. The default type alias pins V2.
        pub unsafe fn NvAPI_GPU_FanCoolerGetStatus;
    }

    nvapi! {
        pub type GPU_FanCoolerSetControlFn = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, pControl: *const NV_GPU_FAN_COOLER_CONTROL) -> NvAPI_Status;

        /// Undocumented (NDA 0xEB44E8AA). Writes the private cooler control
        /// struct. RE'd from ref tool 2's setFanSim (RMW write-back).
        ///
        /// 621.40 handler `0x1801F7F90` accepts V2 magic `0x210AC`
        /// (`NV_GPU_FAN_COOLER_CONTROL_V2_MAGIC`, 0x10AC B) and V1 magic
        /// `0x10A2C` (`NV_GPU_FAN_COOLER_CONTROL_V1_MAGIC`, 0xA2C B) at `+0`;
        /// other magic returns -9. The V1 branch differs at
        /// `0x1801F8415`/`0x1801F8446`. The default type alias pins V2.
        pub unsafe fn NvAPI_GPU_FanCoolerSetControl;
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use std::mem::{offset_of, size_of};

        #[test]
        fn fan_policy_control_tiers_sizes_magic_and_defaults() {
            assert_eq!(size_of::<NV_GPU_FAN_POLICY_CONTROL_V1>(), 0xEAC);
            assert_eq!(size_of::<NV_GPU_FAN_POLICY_CONTROL_V2>(), 0x14AC);
            assert_eq!(size_of::<NV_GPU_FAN_POLICY_CONTROL>(), 0x14AC);
            assert_eq!(offset_of!(NV_GPU_FAN_POLICY_CONTROL_V2, version), 0);
            assert_eq!(
                offset_of!(NV_GPU_FAN_POLICY_CONTROL_V2, reset_mask),
                NV_GPU_FAN_POLICY_OFF_RESET_MASK
            );
            assert_eq!(
                offset_of!(NV_GPU_FAN_POLICY_CONTROL_V2, flags),
                NV_GPU_FAN_POLICY_OFF_FLAGS
            );
            assert_eq!(NV_GPU_FAN_POLICY_CONTROL_V1_MAGIC, 0x10EAC);
            assert_eq!(NV_GPU_FAN_POLICY_CONTROL_V2_MAGIC, 0x214AC);
            assert_eq!(NV_GPU_FAN_POLICY_CONTROL_MAGIC, 0x214AC);
            assert_eq!(NV_GPU_FAN_POLICY_CONTROL_V1_SIZE, 0xEAC);
            assert_eq!(NV_GPU_FAN_POLICY_CONTROL_V2_SIZE, 0x14AC);
            assert_eq!(NV_GPU_FAN_POLICY_CONTROL_V1::MAGIC, 0x10EAC);
            assert_eq!(NV_GPU_FAN_POLICY_CONTROL_V2::MAGIC, 0x214AC);
            assert_eq!(NV_GPU_FAN_POLICY_CONTROL_V1::default().version, 0x10EAC);
            assert_eq!(NV_GPU_FAN_POLICY_CONTROL_V2::default().version, 0x214AC);
            assert_eq!(NV_GPU_FAN_POLICY_CONTROL::default().version, 0x214AC);
        }

        #[test]
        fn fan_cooler_info_control_status_tiers_sizes_magic_and_defaults() {
            assert_eq!(size_of::<NV_GPU_FAN_COOLER_INFO_V1>(), 0x8A8);
            assert_eq!(size_of::<NV_GPU_FAN_COOLER_INFO>(), 0x8A8);
            assert_eq!(offset_of!(NV_GPU_FAN_COOLER_INFO_V1, version), 0);
            assert_eq!(offset_of!(NV_GPU_FAN_COOLER_INFO_V1, cooler_mask), 4);
            assert_eq!(NV_GPU_FAN_COOLER_INFO_MAGIC, 0x108A8);
            assert_eq!(NV_GPU_FAN_COOLER_INFO_V1_MAGIC, 0x108A8);
            assert_eq!(NV_GPU_FAN_COOLER_INFO_V1::MAGIC, 0x108A8);
            assert_eq!(NV_GPU_FAN_COOLER_INFO_V1::default().version, 0x108A8);
            assert_eq!(NV_GPU_FAN_COOLER_INFO::default().version, 0x108A8);

            assert_eq!(size_of::<NV_GPU_FAN_COOLER_CONTROL_V1>(), 0xA2C);
            assert_eq!(size_of::<NV_GPU_FAN_COOLER_CONTROL_V2>(), 0x10AC);
            assert_eq!(size_of::<NV_GPU_FAN_COOLER_CONTROL>(), 0x10AC);
            assert_eq!(offset_of!(NV_GPU_FAN_COOLER_CONTROL_V2, version), 0);
            assert_eq!(offset_of!(NV_GPU_FAN_COOLER_CONTROL_V2, cooler_mask), 4);
            assert_eq!(NV_GPU_FAN_COOLER_CONTROL_MAGIC, 0x210AC);
            assert_eq!(NV_GPU_FAN_COOLER_CONTROL_V1_MAGIC, 0x10A2C);
            assert_eq!(NV_GPU_FAN_COOLER_CONTROL_V2_MAGIC, 0x210AC);
            assert_eq!(NV_GPU_FAN_COOLER_CONTROL_SIZE, 0x10AC);
            assert_eq!(NV_GPU_FAN_COOLER_CONTROL_V1_SIZE, 0xA2C);
            assert_eq!(NV_GPU_FAN_COOLER_CONTROL_V2_SIZE, 0x10AC);
            assert_eq!(NV_GPU_FAN_COOLER_CONTROL_V1::MAGIC, 0x10A2C);
            assert_eq!(NV_GPU_FAN_COOLER_CONTROL_V2::MAGIC, 0x210AC);
            assert_eq!(NV_GPU_FAN_COOLER_CONTROL_V1::default().version, 0x10A2C);
            assert_eq!(NV_GPU_FAN_COOLER_CONTROL_V2::default().version, 0x210AC);
            assert_eq!(NV_GPU_FAN_COOLER_CONTROL::default().version, 0x210AC);

            assert_eq!(size_of::<NV_GPU_FAN_COOLER_STATUS_V1>(), 0x8A8);
            assert_eq!(size_of::<NV_GPU_FAN_COOLER_STATUS_V2>(), 0x10A8);
            assert_eq!(size_of::<NV_GPU_FAN_COOLER_STATUS>(), 0x10A8);
            assert_eq!(offset_of!(NV_GPU_FAN_COOLER_STATUS_V2, version), 0);
            assert_eq!(NV_GPU_FAN_COOLER_STATUS_MAGIC, 0x210A8);
            assert_eq!(NV_GPU_FAN_COOLER_STATUS_V1_MAGIC, 0x108A8);
            assert_eq!(NV_GPU_FAN_COOLER_STATUS_V2_MAGIC, 0x210A8);
            assert_eq!(NV_GPU_FAN_COOLER_STATUS_SIZE, 0x10A8);
            assert_eq!(NV_GPU_FAN_COOLER_STATUS_V1_SIZE, 0x8A8);
            assert_eq!(NV_GPU_FAN_COOLER_STATUS_V2_SIZE, 0x10A8);
            assert_eq!(NV_GPU_FAN_COOLER_STATUS_V1::MAGIC, 0x108A8);
            assert_eq!(NV_GPU_FAN_COOLER_STATUS_V2::MAGIC, 0x210A8);
            assert_eq!(NV_GPU_FAN_COOLER_STATUS_V1::default().version, 0x108A8);
            assert_eq!(NV_GPU_FAN_COOLER_STATUS_V2::default().version, 0x210A8);
            assert_eq!(NV_GPU_FAN_COOLER_STATUS::default().version, 0x210A8);
        }

        #[test]
        fn fan_cooler_and_policy_wrapper_signatures_are_typed() {
            let _: unsafe fn(NvPhysicalGpuHandle, *mut NV_GPU_FAN_COOLER_INFO) -> NvAPI_Status =
                NvAPI_GPU_FanCoolerGetInfo;
            let _: unsafe fn(NvPhysicalGpuHandle, *mut NV_GPU_FAN_COOLER_CONTROL) -> NvAPI_Status =
                NvAPI_GPU_FanCoolerGetControl;
            let _: unsafe fn(NvPhysicalGpuHandle, *mut NV_GPU_FAN_COOLER_STATUS) -> NvAPI_Status =
                NvAPI_GPU_FanCoolerGetStatus;
            let _: unsafe fn(
                NvPhysicalGpuHandle,
                *const NV_GPU_FAN_COOLER_CONTROL,
            ) -> NvAPI_Status = NvAPI_GPU_FanCoolerSetControl;
            let _: unsafe fn(NvPhysicalGpuHandle, *mut NV_GPU_FAN_POLICY_CONTROL) -> NvAPI_Status =
                NvAPI_GPU_FanPolicyGetControl;
            let _: unsafe fn(
                NvPhysicalGpuHandle,
                *const NV_GPU_FAN_POLICY_CONTROL,
            ) -> NvAPI_Status = NvAPI_GPU_FanPolicySetControl;
        }
    }
}
