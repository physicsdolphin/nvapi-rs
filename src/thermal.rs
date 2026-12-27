use crate::sys;
use crate::sys::gpu::{cooler, thermal};
use crate::sys::types::counted;
use crate::types::{Celsius, CelsiusShifted, Kilohertz, Percentage, Range, RawConversion, Rpm};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::convert::Infallible;
use std::fmt;

fn convert_entries<T, U>(entries: &[T], label: &(impl fmt::Debug + ?Sized)) -> Result<U, T::Error>
where
    T: RawConversion,
    U: FromIterator<T::Target>,
{
    trace!("convert_raw({:#?})", label);
    entries.iter().map(RawConversion::convert_raw).collect()
}

pub use sys::gpu::cooler::undocumented::{FanArbiterInfoFlags, FanCoolerId};
pub use sys::gpu::thermal::undocumented::ThermalPolicyId;
pub use sys::gpu::thermal::{ThermalController, ThermalTarget};

#[derive(Debug, Copy, Clone)]
pub struct Sensor {
    pub controller: ThermalController,
    pub default_temperature_range: Range<Celsius>,
    pub current_temperature: Celsius,
    pub target: ThermalTarget,
}

impl RawConversion for thermal::NV_GPU_THERMAL_SETTINGS_SENSOR {
    type Target = Sensor;
    type Error = sys::ArgumentRangeError;

    fn convert_raw(&self) -> Result<Self::Target, Self::Error> {
        trace!("convert_raw({:#?})", self);
        Ok(Sensor {
            controller: ThermalController::try_from(self.controller)?,
            default_temperature_range: Range {
                min: Celsius(self.defaultMinTemp),
                max: Celsius(self.defaultMaxTemp),
            },
            current_temperature: Celsius(self.currentTemp),
            target: ThermalTarget::try_from(self.target)?,
        })
    }
}

impl RawConversion for thermal::NV_GPU_THERMAL_SETTINGS {
    type Target = Vec<Sensor>;
    type Error = sys::ArgumentRangeError;

    fn convert_raw(&self) -> Result<Self::Target, Self::Error> {
        trace!("convert_raw({:#?})", self);
        counted(&*self.sensor, self.count as usize)
            .iter()
            .map(RawConversion::convert_raw)
            .collect()
    }
}

#[derive(Debug, Clone)]
pub struct ThermalInfo {
    pub policy: ThermalPolicyId,
    pub unknown: u32,
    pub pff: Option<PffCurve>,
    pub temperature_range: Range<CelsiusShifted>,
    pub default_temperature: CelsiusShifted,
    pub default_flags: u32,
}

impl RawConversion for thermal::undocumented::NV_GPU_CLIENT_THERMAL_POLICIES_INFO_ENTRY_V2 {
    type Target = ThermalInfo;
    type Error = sys::ArgumentRangeError;

    fn convert_raw(&self) -> Result<Self::Target, Self::Error> {
        trace!("convert_raw({:#?})", self);
        Ok(ThermalInfo {
            policy: self.policy_id.try_into()?,
            unknown: self.unknown,
            temperature_range: Range {
                min: CelsiusShifted(self.minTemp),
                max: CelsiusShifted(self.maxTemp),
            },
            default_temperature: CelsiusShifted(self.defaultTemp),
            default_flags: self.defaultFlags,
            pff: None,
        })
    }
}

impl RawConversion for thermal::undocumented::NV_GPU_CLIENT_THERMAL_POLICY_INFO_V3 {
    type Target = ThermalInfo;
    type Error = sys::ArgumentRangeError;

    fn convert_raw(&self) -> Result<Self::Target, Self::Error> {
        trace!("convert_raw({:#?})", self);
        Ok(ThermalInfo {
            policy: self.policy_id.try_into()?,
            unknown: self.unknown,
            temperature_range: Range {
                min: CelsiusShifted(self.minTemp),
                max: CelsiusShifted(self.maxTemp),
            },
            default_temperature: CelsiusShifted(self.defaultTemp),
            default_flags: self.defaultFlags,
            pff: if self.has_pff() {
                Some(self.pff_curve.convert_raw()?)
            } else {
                None
            },
        })
    }
}

impl RawConversion for thermal::undocumented::NV_GPU_CLIENT_THERMAL_POLICIES_INFO_V2 {
    type Target = Vec<ThermalInfo>;
    type Error = sys::ArgumentRangeError;
    fn convert_raw(&self) -> Result<Self::Target, Self::Error> {
        convert_entries(self.entries(), self)
    }
}

impl RawConversion for thermal::undocumented::NV_GPU_CLIENT_THERMAL_POLICIES_INFO_V3 {
    type Target = Vec<ThermalInfo>;
    type Error = sys::ArgumentRangeError;
    fn convert_raw(&self) -> Result<Self::Target, Self::Error> {
        convert_entries(self.entries(), self)
    }
}

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct ThermalLimit {
    pub policy: ThermalPolicyId,
    pub value: CelsiusShifted,
    pub remove_tdp_limit: bool,
    pub pff: Option<PffStatus>,
}

/// One slot of the compact thermal-policy STATUS served by the RM lane
/// (internal method 0x0700018F + RM control 0x2080852C — the mVolt+ 0.50.13
/// "Thermal limits" readout, live-verified on RTX 2070/621.01 and RTX 5060
/// Ti/621.24). This is the read face that stays alive where the documented
/// ClientThermalPoliciesGetStatus family arms nothing (RTX 50 desktop).
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Clone, Hash, PartialOrd, Ord, PartialEq, Eq, Default)]
pub struct CompactThermalPolicy {
    /// Target-policy slot index (RTX 50: 0=GPU / 1=Hotspot / 4=Memory).
    pub slot: usize,
    /// Armed temp wall (Q8 celsius).
    pub temp_c: CelsiusShifted,
    /// `bRemoveTdpLimit` (entry byte +84).
    pub remove_tdp_limit: bool,
    /// PFF throttle-curve points (temp Q8, freq kHz) at entry +16..+52 —
    /// three `{enabled, freq, temp}` records; empty when the policy carries
    /// no curve (RTX 50 desktop arms none).
    pub pff_points: Vec<(CelsiusShifted, Kilohertz)>,
    /// Live throttle-curve quad mirror (entry +60..+84 tail, Q8) — the wall
    /// the driver actually enforces (`[c+1,c,c-1,c-3]` after a
    /// set_thermal_policy_curve write; may carry stale writes, e.g. the
    /// f(20 C) residue observed after mVolt experiments).
    pub quad: [CelsiusShifted; 4],
}

impl ThermalLimit {
    pub fn to_raw(&self) -> thermal::undocumented::NV_GPU_CLIENT_THERMAL_POLICY_STATUS_V3 {
        let mut entry = thermal::undocumented::NV_GPU_CLIENT_THERMAL_POLICY_STATUS_V3 {
            policy_id: self.policy.into(),
            temp_limit_C: self.value.0 as _,
            remove_tdp_limit: self.remove_tdp_limit.into(),
            ..Default::default()
        };
        if let Some(pff) = &self.pff {
            entry.set_pff(true);
            let (curve, values) = pff.to_raw();
            entry.pff_curve = curve;
            entry.pff_freqs = values;
        }
        entry
    }
}

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct PffStatus {
    pub curve: PffCurve,
    pub values: Vec<Kilohertz>,
}

impl PffStatus {
    pub fn points<'a>(&'a self) -> impl Iterator<Item = PffPoint> + 'a {
        self.curve
            .points
            .iter()
            .copied()
            .zip(self.values.iter().copied())
            .map(|(point, value)| PffPoint {
                x: point.x,
                y: value,
            })
    }

    pub fn curve(&self) -> PffCurve {
        self.points().collect()
    }

    pub fn to_raw(&self) -> (thermal::undocumented::NV_GPU_CLIENT_PFF_CURVE_V1, [u32; 3]) {
        let mut values = [0u32; 3];
        for (dest, src) in values.iter_mut().zip(&self.values) {
            *dest = src.0 as _;
        }
        (self.curve.to_raw(), values)
    }
}

impl RawConversion for thermal::undocumented::NV_GPU_CLIENT_THERMAL_POLICIES_STATUS_ENTRY_V2 {
    type Target = ThermalLimit;
    type Error = sys::ArgumentRangeError;

    fn convert_raw(&self) -> Result<Self::Target, Self::Error> {
        trace!("convert_raw({:#?})", self);
        Ok(ThermalLimit {
            policy: self.policy_id.try_into()?,
            value: CelsiusShifted(self.temp_limit_C as _),
            remove_tdp_limit: false,
            pff: None,
        })
    }
}

impl RawConversion for thermal::undocumented::NV_GPU_CLIENT_THERMAL_POLICY_STATUS_V3 {
    type Target = ThermalLimit;
    type Error = sys::ArgumentRangeError;

    fn convert_raw(&self) -> Result<Self::Target, Self::Error> {
        trace!("convert_raw({:#?})", self);
        Ok(ThermalLimit {
            policy: self.policy_id.try_into()?,
            value: CelsiusShifted(self.temp_limit_C as _),
            remove_tdp_limit: self.remove_tdp_limit.get(),
            pff: match self.has_pff() {
                true => Some(PffStatus {
                    curve: self.pff_curve.convert_raw()?,
                    values: self
                        .pff_freqs()
                        .iter()
                        .map(|&c| Kilohertz(c as _))
                        .collect(),
                }),
                false => None,
            },
        })
    }
}

impl RawConversion for thermal::undocumented::NV_GPU_CLIENT_THERMAL_POLICIES_STATUS_V2 {
    type Target = Vec<ThermalLimit>;
    type Error = sys::ArgumentRangeError;
    fn convert_raw(&self) -> Result<Self::Target, Self::Error> {
        convert_entries(self.entries(), self)
    }
}

impl RawConversion for thermal::undocumented::NV_GPU_CLIENT_THERMAL_POLICIES_STATUS_V3 {
    type Target = Vec<ThermalLimit>;
    type Error = sys::ArgumentRangeError;
    fn convert_raw(&self) -> Result<Self::Target, Self::Error> {
        convert_entries(self.entries(), self)
    }
}

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct PffPoint {
    pub x: CelsiusShifted,
    pub y: Kilohertz,
}

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct PffCurve {
    pub points: Vec<PffPoint>,
}

impl RawConversion for thermal::undocumented::NV_GPU_CLIENT_PFF_CURVE_POINT_V1 {
    type Target = PffPoint;
    type Error = Infallible;

    fn convert_raw(&self) -> Result<Self::Target, Self::Error> {
        trace!("convert_raw({:#?})", self);
        Ok(PffPoint {
            x: CelsiusShifted(self.temp as _),
            y: Kilohertz(self.uiT_Y),
        })
    }
}

impl PffPoint {
    pub fn to_raw(&self) -> thermal::undocumented::NV_GPU_CLIENT_PFF_CURVE_POINT_V1 {
        thermal::undocumented::NV_GPU_CLIENT_PFF_CURVE_POINT_V1 {
            enabled: true.into(),
            temp: self.x.0 as _,
            uiT_Y: self.y.0,
            padding: Default::default(),
        }
    }
}

impl RawConversion for thermal::undocumented::NV_GPU_CLIENT_PFF_CURVE_V1 {
    type Target = PffCurve;
    type Error = Infallible;

    fn convert_raw(&self) -> Result<Self::Target, Self::Error> {
        trace!("convert_raw({:#?})", self);
        Ok(PffCurve {
            points: self
                .points()
                .iter()
                .map(RawConversion::convert_raw)
                .collect::<Result<_, _>>()?,
        })
    }
}

impl PffCurve {
    pub fn to_raw(&self) -> thermal::undocumented::NV_GPU_CLIENT_PFF_CURVE_V1 {
        let mut curve = thermal::undocumented::NV_GPU_CLIENT_PFF_CURVE_V1::default();
        for (dest, src) in curve.points.iter_mut().zip(&self.points) {
            *dest = src.to_raw();
        }
        curve
    }
}

impl FromIterator<PffPoint> for PffCurve {
    fn from_iter<T: IntoIterator<Item = PffPoint>>(iter: T) -> Self {
        Self {
            points: Vec::from_iter(iter),
        }
    }
}

impl fmt::Display for PffPoint {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}@{}", self.x, self.y)
    }
}

impl fmt::Display for PffCurve {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for (i, p) in self.points.iter().enumerate() {
            if i > 0 {
                f.write_str(", ")?;
            }
            fmt::Display::fmt(p, f)?;
        }
        Ok(())
    }
}

pub use sys::gpu::cooler::undocumented::{
    CoolerControl, CoolerController, CoolerPolicy, CoolerTarget, CoolerType,
};

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct Cooler {
    pub info: CoolerInfo,
    pub status: CoolerStatus,
    pub control: CoolerSettings,
    pub unknown: u32,
}

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct CoolerInfo {
    pub kind: CoolerType,
    pub controller: CoolerController,
    pub target: CoolerTarget,
    pub control: CoolerControl,
    pub default_level_range: Option<Range<Percentage>>,
    pub default_policy: CoolerPolicy,
    pub tach_range: Option<Range<Rpm>>,
}

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct CoolerStatus {
    pub current_level: Percentage,
    pub current_level_range: Range<Percentage>,
    pub active: bool,
    pub current_tach: Option<Rpm>,
}

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct CoolerSettings {
    pub policy: CoolerPolicy,
    pub level: Option<Percentage>,
}

impl CoolerSettings {
    /// NOTE: the `None` branch defaults to TemperatureContinuous — the SW
    /// temperature-curve mode whose ClientFanPolicies table is unpopulated
    /// by default (0/2/6 RPM stall until 84C). Callers that mean "clear the
    /// override without switching modes" must construct explicitly (policy
    /// `None` = 0), not rely on this helper.
    pub fn new(level: Option<Percentage>) -> Self {
        Self {
            policy: match level {
                Some(..) => CoolerPolicy::Manual,
                None => CoolerPolicy::TemperatureContinuous,
            },
            level,
        }
    }

    /// Minimal-semantics override clear: policy None (0) + level None, so
    /// the control-block write sets bit0=0 without switching modes. Whether
    /// a given driver accepts policy 0 is board/driver dependent (live A/B
    /// before relying on it); `ResetNvapiFanControl` keeps
    /// TemperatureContinuous for cards that reject it.
    pub fn clear_override() -> Self {
        Self {
            policy: CoolerPolicy::None,
            level: None,
        }
    }

    pub fn to_raw(
        &self,
        cooler_id: FanCoolerId,
    ) -> cooler::undocumented::NV_GPU_CLIENT_FAN_COOLER_CONTROL_V1 {
        let mut raw = cooler::undocumented::NV_GPU_CLIENT_FAN_COOLER_CONTROL_V1 {
            cooler_id: cooler_id.into(),
            level: self.level.unwrap_or_default().0,
            ..Default::default()
        };
        // `flags` bit0 is the only override/manual control in the NDA
        // control block (the block carries no policy enum): an explicit
        // level pins only when bit0 is set. F82: Manual + Some(level) MUST
        // set bit0 (previously it was wrongly the one policy returning
        // false, so the CLI default `--policy manual` sent level=50, bit0=0
        // and could be silently ignored). A live reset probe pins via
        // Continuous + Some(level) -> bit0=1, so both Manual and the
        // explicit-level legacy policies keep bit0=1; `level: None` always
        // clears it (the verified reset path).
        raw.set_manual(match (self.policy, self.level) {
            (_, None) => false,
            (
                CoolerPolicy::Manual
                | CoolerPolicy::Performance
                | CoolerPolicy::TemperatureDiscrete
                | CoolerPolicy::TemperatureContinuous,
                Some(_),
            ) => true,
            _ => false,
        });
        raw
    }
}

impl RawConversion for cooler::undocumented::NV_GPU_GETCOOLER_SETTING_V1 {
    type Target = Cooler;
    type Error = sys::ArgumentRangeError;

    fn convert_raw(&self) -> Result<Self::Target, Self::Error> {
        trace!("convert_raw({:#?})", self);
        Ok(Cooler {
            info: CoolerInfo {
                kind: CoolerType::try_from(self.type_)?,
                target: CoolerTarget::try_from(self.target)?,
                controller: CoolerController::try_from(self.controller)?,
                control: CoolerControl::try_from(self.controlType)?,
                default_policy: CoolerPolicy::try_from(self.defaultPolicy)?,
                default_level_range: Some(Range {
                    min: Percentage::from_raw(self.defaultMinLevel)?,
                    max: Percentage::from_raw(self.defaultMaxLevel)?,
                }),
                tach_range: None,
            },
            status: CoolerStatus {
                current_level_range: Range {
                    min: Percentage::from_raw(self.currentMinLevel)?,
                    max: Percentage::from_raw(self.currentMaxLevel)?,
                },
                current_level: Percentage::from_raw(self.currentLevel)?,
                active: cooler::undocumented::CoolerActivityLevel::try_from(self.active)?.get(),
                current_tach: None,
            },
            control: CoolerSettings {
                policy: CoolerPolicy::try_from(self.currentPolicy)?,
                level: Some(Percentage::from_raw(self.currentLevel)?),
            },
            unknown: 0,
        })
    }
}

impl RawConversion for cooler::undocumented::NV_GPU_GETCOOLER_SETTING_V3 {
    type Target = Cooler;
    type Error = sys::ArgumentRangeError;

    fn convert_raw(&self) -> Result<Self::Target, Self::Error> {
        trace!("convert_raw({:#?})", self);
        let mut cooler = self.v1.convert_raw()?;
        if self.tachometer.bSupported.get() {
            cooler.info.tach_range = Some(Range {
                min: Rpm(self.tachometer.minSpeedRPM),
                max: Rpm(self.tachometer.maxSpeedRPM),
            });
            cooler.status.current_tach = Some(Rpm(self.tachometer.speedRPM));
        }
        Ok(cooler)
    }
}

impl RawConversion for cooler::undocumented::NV_GPU_GETCOOLER_SETTING_V4 {
    type Target = Cooler;
    type Error = sys::ArgumentRangeError;

    fn convert_raw(&self) -> Result<Self::Target, Self::Error> {
        trace!("convert_raw({:#?})", self);
        let mut cooler = self.v3.convert_raw()?;
        cooler.unknown = self.unknown;
        Ok(cooler)
    }
}

impl RawConversion for cooler::undocumented::NV_GPU_GETCOOLER_SETTINGS_V4 {
    type Target = Vec<Cooler>;
    type Error = sys::ArgumentRangeError;
    fn convert_raw(&self) -> Result<Self::Target, Self::Error> {
        convert_entries(self.coolers(), self)
    }
}

impl RawConversion for cooler::undocumented::NV_GPU_GETCOOLER_SETTINGS_V3 {
    type Target = Vec<Cooler>;
    type Error = sys::ArgumentRangeError;
    fn convert_raw(&self) -> Result<Self::Target, Self::Error> {
        convert_entries(self.coolers(), self)
    }
}

impl RawConversion for cooler::undocumented::NV_GPU_GETCOOLER_SETTINGS_V1 {
    type Target = Vec<Cooler>;
    type Error = sys::ArgumentRangeError;
    fn convert_raw(&self) -> Result<Self::Target, Self::Error> {
        convert_entries(self.coolers(), self)
    }
}

impl RawConversion for cooler::undocumented::NV_GPU_GETCOOLER_SETTINGS_V2 {
    type Target = Vec<Cooler>;
    type Error = sys::ArgumentRangeError;
    fn convert_raw(&self) -> Result<Self::Target, Self::Error> {
        convert_entries(self.coolers(), self)
    }
}

impl RawConversion for cooler::undocumented::NV_GPU_CLIENT_FAN_COOLER_INFO_V1 {
    type Target = (FanCoolerId, CoolerInfo);
    type Error = sys::ArgumentRangeError;

    fn convert_raw(&self) -> Result<Self::Target, Self::Error> {
        trace!("convert_raw({:#?})", self);
        Ok((
            self.cooler_id.try_into()?,
            CoolerInfo {
                controller: CoolerController::Internal,
                kind: CoolerType::Fan,
                target: CoolerTarget::GPU,
                control: CoolerControl::Variable,
                default_policy: CoolerPolicy::None,
                default_level_range: None,
                tach_range: match self.tach_supported.get() {
                    true => Some(Range {
                        min: Rpm(self.tach_min_rpm),
                        max: Rpm(self.tach_max_rpm),
                    }),
                    false => None,
                },
            },
        ))
    }
}

impl RawConversion for cooler::undocumented::NV_GPU_CLIENT_FAN_COOLERS_INFO_V1 {
    type Target = BTreeMap<FanCoolerId, CoolerInfo>;
    type Error = sys::ArgumentRangeError;
    fn convert_raw(&self) -> Result<Self::Target, Self::Error> {
        convert_entries(self.coolers(), self)
    }
}

impl RawConversion for cooler::undocumented::NV_GPU_CLIENT_FAN_COOLER_STATUS_V1 {
    type Target = (FanCoolerId, CoolerStatus);
    type Error = sys::ArgumentRangeError;

    fn convert_raw(&self) -> Result<Self::Target, Self::Error> {
        trace!("convert_raw({:#?})", self);
        Ok((
            self.cooler_id.try_into()?,
            CoolerStatus {
                active: self.level != 0,
                current_level: Percentage::from_raw(self.level)?,
                current_level_range: Range {
                    min: Percentage::from_raw(self.level_minimum)?,
                    max: Percentage::from_raw(self.level_maximum)?,
                },
                current_tach: Some(Rpm(self.tach_rpm)),
            },
        ))
    }
}

impl RawConversion for cooler::undocumented::NV_GPU_CLIENT_FAN_COOLERS_STATUS_V1 {
    type Target = BTreeMap<FanCoolerId, CoolerStatus>;
    type Error = sys::ArgumentRangeError;
    fn convert_raw(&self) -> Result<Self::Target, Self::Error> {
        convert_entries(self.coolers(), self)
    }
}
impl RawConversion for cooler::undocumented::NV_GPU_CLIENT_FAN_COOLERS_CONTROL_V1 {
    type Target = BTreeMap<FanCoolerId, CoolerSettings>;
    type Error = sys::ArgumentRangeError;
    fn convert_raw(&self) -> Result<Self::Target, Self::Error> {
        convert_entries(self.coolers(), self)
    }
}

impl RawConversion for cooler::undocumented::NV_GPU_CLIENT_FAN_COOLER_CONTROL_V1 {
    type Target = (FanCoolerId, CoolerSettings);
    type Error = sys::ArgumentRangeError;

    fn convert_raw(&self) -> Result<Self::Target, Self::Error> {
        trace!("convert_raw({:#?})", self);
        Ok((
            self.cooler_id.try_into()?,
            match self.manual() {
                true => CoolerSettings {
                    policy: CoolerPolicy::Manual,
                    level: Some(Percentage::from_raw(self.level)?),
                },
                false => CoolerSettings {
                    policy: CoolerPolicy::TemperatureContinuous,
                    level: None,
                },
            },
        ))
    }
}

impl RawConversion for cooler::undocumented::NV_GPU_SETCOOLER_LEVEL_COOLER {
    type Target = CoolerSettings;
    type Error = sys::ArgumentRangeError;

    fn convert_raw(&self) -> Result<Self::Target, Self::Error> {
        trace!("convert_raw({:#?})", self);
        Ok(CoolerSettings {
            level: Some(Percentage::from_raw(self.currentLevel)?),
            policy: CoolerPolicy::try_from(self.currentPolicy)?,
        })
    }
}

impl RawConversion for cooler::undocumented::NV_GPU_SETCOOLER_LEVEL {
    type Target = Vec<CoolerSettings>;
    type Error = sys::ArgumentRangeError;

    fn convert_raw(&self) -> Result<Self::Target, Self::Error> {
        trace!("convert_raw({:#?})", self);
        self.cooler.iter().map(RawConversion::convert_raw).collect()
    }
}

#[derive(Debug, Copy, Clone)]
pub struct CoolerPolicyLevel {
    pub level_id: u32,
    pub current_level: u32,
    pub default_level: u32,
}

impl RawConversion for cooler::undocumented::NV_GPU_COOLER_POLICY_LEVEL {
    type Target = CoolerPolicyLevel;
    type Error = sys::ArgumentRangeError;

    fn convert_raw(&self) -> Result<Self::Target, Self::Error> {
        trace!("convert_raw({:#?})", self);
        Ok(CoolerPolicyLevel {
            level_id: self.levelId,
            current_level: self.currentLevel,
            default_level: self.defaultLevel,
        })
    }
}

#[derive(Debug, Clone)]
pub struct CoolerPolicyTable {
    pub policy: CoolerPolicy,
    pub levels: Vec<CoolerPolicyLevel>,
}

impl RawConversion for cooler::undocumented::NV_GPU_COOLER_POLICY_TABLE {
    type Target = CoolerPolicyTable;
    type Error = sys::ArgumentRangeError;

    fn convert_raw(&self) -> Result<Self::Target, Self::Error> {
        trace!("convert_raw({:#?})", self);
        Ok(CoolerPolicyTable {
            policy: CoolerPolicy::try_from(self.policy)?,
            levels: self
                .policyCoolerLevel
                .iter()
                .map(RawConversion::convert_raw)
                .collect::<Result<_, _>>()?,
        })
    }
}

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct FanArbiterInfo {
    pub flags: FanArbiterInfoFlags,
}

impl RawConversion for cooler::undocumented::NV_GPU_CLIENT_FAN_ARBITER_INFO_V1 {
    type Target = (u32, FanArbiterInfo);
    type Error = sys::ArgumentRangeError;

    fn convert_raw(&self) -> Result<Self::Target, Self::Error> {
        trace!("convert_raw({:#?})", self);
        Ok((
            self.arbiter_index,
            FanArbiterInfo {
                flags: self.flags.try_into()?,
            },
        ))
    }
}

impl RawConversion for cooler::undocumented::NV_GPU_CLIENT_FAN_ARBITERS_INFO_V1 {
    type Target = BTreeMap<u32, FanArbiterInfo>;
    type Error = sys::ArgumentRangeError;
    fn convert_raw(&self) -> Result<Self::Target, Self::Error> {
        convert_entries(self.arbiters(), self)
    }
}
impl RawConversion for cooler::undocumented::NV_GPU_CLIENT_FAN_ARBITERS_STATUS_V1 {
    type Target = BTreeMap<u32, FanArbiterStatus>;
    type Error = sys::ArgumentRangeError;
    fn convert_raw(&self) -> Result<Self::Target, Self::Error> {
        convert_entries(self.arbiters(), self)
    }
}
impl RawConversion for cooler::undocumented::NV_GPU_CLIENT_FAN_ARBITERS_CONTROL_V1 {
    type Target = BTreeMap<u32, FanArbiterControl>;
    type Error = sys::ArgumentRangeError;
    fn convert_raw(&self) -> Result<Self::Target, Self::Error> {
        convert_entries(self.arbiters(), self)
    }
}

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct FanArbiterStatus {
    pub fan_stopped: bool,
}

impl RawConversion for cooler::undocumented::NV_GPU_CLIENT_FAN_ARBITER_STATUS_V1 {
    type Target = (u32, FanArbiterStatus);
    type Error = sys::ArgumentRangeError;

    fn convert_raw(&self) -> Result<Self::Target, Self::Error> {
        trace!("convert_raw({:#?})", self);
        Ok((
            self.unknown0,
            FanArbiterStatus {
                fan_stopped: self.fan_stop_active(),
            },
        ))
    }
}

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct FanArbiterControl {
    pub stop_fan: bool,
}

impl RawConversion for cooler::undocumented::NV_GPU_CLIENT_FAN_ARBITER_CONTROL_V1 {
    type Target = (u32, FanArbiterControl);
    type Error = sys::ArgumentRangeError;

    fn convert_raw(&self) -> Result<Self::Target, Self::Error> {
        trace!("convert_raw({:#?})", self);
        Ok((
            self.arbiter_index,
            FanArbiterControl {
                stop_fan: self
                    .flags()
                    .contains(cooler::undocumented::FanArbiterControlFlags::FAN_STOP),
            },
        ))
    }
}

/// Per-channel thermal metadata for ONE channel, decoded from the GetInfo
/// capability descriptor. The numeric fields (`scaling` / `offset_sw` /
/// `offset_hw` / `min_temp` / `max_temp`) are surfaced as opaque `i32`
/// pass-through — their exact fixed-point semantics are not documented and
/// are exposed for research. `ch_type` 255 means the channel exists but is
/// not one of the 5 standard thermal types.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ChannelInfo {
    /// `NV_GPU_THERMAL_THERM_CHANNEL_TYPE` (0=GPU_AVG, 1=GPU_MAX, 2=BOARD,
    /// 3=MEMORY, 4=PWR_SUPPLY, 255=unclassified).
    pub ch_type: u32,
    pub ch_class: u32,
    pub rel_loc: u32,
    pub tgt_gpu: u32,
    /// Fixed-point scaling factor (semantics undocumented; research use).
    pub scaling: i32,
    /// Software offset (semantics undocumented; research use).
    pub offset_sw: i32,
    /// Hardware offset (semantics undocumented; research use).
    pub offset_hw: i32,
    /// Sensor reporting range lower bound (fixed-point; research use).
    pub min_temp: i32,
    /// Sensor reporting range upper bound (fixed-point; research use).
    pub max_temp: i32,
    pub is_temp_sim_supported: u8,
    pub flags: u8,
    /// `data.device.thermDevIdx`: the physical thermal device this channel
    /// reads from. Channels sharing this value read the same sensor.
    pub therm_dev_idx: u8,
    /// `data.device.thermDevProvIdx`: provider index within the device. For a
    /// `(dev, 1)` channel the driver has already applied `offset_hw` to its
    /// STATUS reading; the matching `(dev, 0)` channel has not.
    pub therm_dev_prov_idx: u8,
}

impl From<&thermal::undocumented::NV_GPU_THERMAL_THERM_CHANNEL_INFO_V1> for ChannelInfo {
    fn from(c: &thermal::undocumented::NV_GPU_THERMAL_THERM_CHANNEL_INFO_V1) -> Self {
        ChannelInfo {
            ch_type: c.ch_type,
            ch_class: c.ch_class,
            rel_loc: c.rel_loc,
            tgt_gpu: c.tgt_gpu,
            scaling: c.scaling,
            offset_sw: c.offset_sw,
            offset_hw: c.offset_hw,
            min_temp: c.min_temp,
            max_temp: c.max_temp,
            is_temp_sim_supported: c.is_temp_sim_supported,
            flags: c.flags,
            therm_dev_idx: c.therm_dev_idx(),
            therm_dev_prov_idx: c.therm_dev_prov_idx(),
        }
    }
}

/// Thermal-channel capability descriptor from the undocumented
/// `NvAPI_GPU_ThermChannelGetInfo` (0x0bc8163d).
///
/// `primary` gives the authoritative channel index for each of the 5 thermal
/// types (GPU_AVG, GPU_MAX=hotspot, BOARD, MEMORY=vram, PWR_SUPPLY); `None`
/// where that type is not exposed (e.g. desktop consumer cards typically have
/// BOARD/MEMORY/PWR_SUPPLY absent). `primary_info` additionally exposes that
/// channel's metadata (ch_type / offsets / range).
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Default, Clone, PartialEq)]
pub struct ThermalChannelInfo {
    /// Bitmask of populated channel slots (which of the 32 channel records are valid).
    pub channel_mask: u32,
    /// Primary channel index per thermal type, indexed by
    /// `NV_GPU_THERMAL_THERM_CHANNEL_TYPE`:
    /// `[GPU_AVG, GPU_MAX(hotspot), BOARD, MEMORY(vram), PWR_SUPPLY]`.
    /// `None` where the type is unavailable or the channel bit is not set.
    pub primary: [Option<u8>; thermal::undocumented::NV_GPU_THERMAL_THERM_CHANNEL_TYPE_MAX],
    /// Per-channel metadata, indexed by channel number (0..32); `None` where
    /// the channel bit is not set in `channel_mask`.
    pub channels: Vec<Option<ChannelInfo>>,
}

impl ThermalChannelInfo {
    /// Hot spot (GPU_MAX) primary channel index, if available.
    pub fn hotspot_index(&self) -> Option<u8> {
        self.primary
            [thermal::undocumented::NV_GPU_THERMAL_THERM_CHANNEL_TYPE_GPU_MAX.repr() as usize]
    }

    /// VRAM (MEMORY) primary channel index, if available.
    pub fn memory_index(&self) -> Option<u8> {
        self.primary
            [thermal::undocumented::NV_GPU_THERMAL_THERM_CHANNEL_TYPE_MEMORY.repr() as usize]
    }

    /// Metadata for a given channel index, if that channel is populated.
    pub fn channel_info(&self, channel: usize) -> Option<&ChannelInfo> {
        self.channels.get(channel).and_then(|c| c.as_ref())
    }

    /// Metadata for a thermal type's primary channel, if present.
    pub fn primary_info(&self, ty: usize) -> Option<&ChannelInfo> {
        self.primary
            .get(ty)
            .copied()
            .flatten()
            .map(|i| i as usize)
            .and_then(|i| self.channel_info(i))
    }
}

impl RawConversion for thermal::undocumented::NV_GPU_THERMAL_THERM_CHANNEL_INFO {
    type Target = ThermalChannelInfo;
    type Error = sys::ArgumentRangeError;

    fn convert_raw(&self) -> Result<Self::Target, Self::Error> {
        trace!("convert_raw({:#?})", self);
        // Mirror the raw struct's mask-aware primary_index() into the typed array.
        let mut primary = [None; thermal::undocumented::NV_GPU_THERMAL_THERM_CHANNEL_TYPE_MAX];
        for (ty, slot) in primary.iter_mut().enumerate() {
            if let Some(idx) = self.primary_index(ty) {
                *slot = Some(idx as u8);
            }
        }
        // Decode per-channel metadata for every populated channel.
        let channels = self
            .channel
            .iter()
            .enumerate()
            .map(|(i, c)| {
                if self.channel_mask & (1u32 << i) != 0 {
                    Some(ChannelInfo::from(c))
                } else {
                    None
                }
            })
            .collect();
        Ok(ThermalChannelInfo {
            channel_mask: self.channel_mask,
            primary,
            channels,
        })
    }
}

/// Live thermal-channel readings from the STATUS half of the ThermChannel
/// pair (ID 0x65fe3aad, `channel[32]` layout). Indexed DIRECTLY by channel
/// number (matching GetInfo's priChIdx), so `temps` holds one Celsius reading
/// per channel whose bit is set in the `channel_mask` passed in. Decode is
/// celsius*256 (sub-degree precision preserved).
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Default, Clone, PartialEq)]
pub struct ThermalChannelStatus {
    pub channel_mask: u32,
    /// `(channel_index, celsius)` for each populated channel.
    pub temps: Vec<(usize, f32)>,
}

impl ThermalChannelStatus {
    /// Temperature at a specific channel index (e.g. `priChIdx[GPU_MAX]`).
    pub fn get(&self, channel: usize) -> Option<f32> {
        self.temps
            .iter()
            .find(|(i, _)| *i == channel)
            .map(|(_, t)| *t)
    }
}

impl RawConversion for thermal::undocumented::NV_GPU_THERMAL_THERM_CHANNEL_STATUS {
    type Target = ThermalChannelStatus;
    type Error = sys::ArgumentRangeError;

    fn convert_raw(&self) -> Result<Self::Target, Self::Error> {
        trace!("convert_raw({:#?})", self);
        let temps = self
            .channel
            .iter()
            .enumerate()
            .filter_map(|(i, &v)| {
                thermal::undocumented::NV_GPU_THERMAL_THERM_CHANNEL_STATUS_PARAMS_V2::decode(v)
                    .map(|t| (i, t))
            })
            .collect();
        Ok(ThermalChannelStatus {
            channel_mask: self.channel_mask,
            temps,
        })
    }
}

// ---------------------------------------------------------------------------
// ThermChannel tier decoders (struct-version audit TL;DR: Info V1/V3/V4,
// Status V1/V3/V5). All offsets below are live-verified against raw GB10
// blobs and cross-checked with the modeled V2 layout; unmodeled record bytes
// are left zero rather than guessed.
// ---------------------------------------------------------------------------

fn le_u32(buf: &[u8], off: usize) -> Option<u32> {
    buf.get(off..off + 4)
        .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

fn le_i32(buf: &[u8], off: usize) -> Option<i32> {
    le_u32(buf, off).map(|v| v as i32)
}

fn therm_temp_q8(raw: i32) -> Option<f32> {
    let v = raw as f32 / 256.0;
    (v > 0.0 && v < 255.0).then_some(v)
}

/// Decode ThermChannel GetInfo V3 (0x33650, 96x144 B) or V4 (0x48FC0,
/// 255x144 B). V4's priChIdx LUT is shifted one byte later (+0x49 vs +0x48).
pub(crate) fn decode_therm_channel_info_v3_v4(
    buf: &[u8],
    v4: bool,
) -> core::result::Result<ThermalChannelInfo, sys::ArgumentRangeError> {
    let (cap, pri_off, rec_base, rec_stride) = if v4 {
        (
            thermal::undocumented::NV_GPU_THERMAL_THERM_CHANNEL_INFO_V4_CHANNELS,
            thermal::undocumented::NV_GPU_THERMAL_THERM_CHANNEL_INFO_V4_PRI_CH_IDX_OFF,
            80usize,
            thermal::undocumented::NV_GPU_THERMAL_THERM_CHANNEL_INFO_V3_V4_RECORD_SIZE,
        )
    } else {
        (
            thermal::undocumented::NV_GPU_THERMAL_THERM_CHANNEL_INFO_V3_CHANNELS,
            thermal::undocumented::NV_GPU_THERMAL_THERM_CHANNEL_INFO_V3_PRI_CH_IDX_OFF,
            80usize,
            thermal::undocumented::NV_GPU_THERMAL_THERM_CHANNEL_INFO_V3_V4_RECORD_SIZE,
        )
    };
    if buf.len() < rec_base + cap * rec_stride {
        return Err(sys::ArgumentRangeError::new(buf.len() as i64));
    }
    let channel_mask = le_u32(buf, 8).ok_or(sys::ArgumentRangeError::new(8))?;
    let mut primary = [None; thermal::undocumented::NV_GPU_THERMAL_THERM_CHANNEL_TYPE_MAX];
    for (ty, slot) in primary.iter_mut().enumerate() {
        let Some(&b) = buf.get(pri_off + ty) else {
            continue;
        };
        let idx = b as usize;
        if idx < cap && idx < 32 && channel_mask & (1u32 << idx) != 0 {
            *slot = Some(b);
        }
    }
    let mut channels = Vec::with_capacity(cap);
    for i in 0..cap {
        if i < 32 && channel_mask & (1u32 << i) != 0 {
            let rec = rec_base + i * rec_stride;
            channels.push(Some(ChannelInfo {
                ch_class: le_u32(buf, rec).unwrap_or(0),
                ch_type: le_u32(buf, rec + 4).unwrap_or(0),
                rel_loc: 0,
                tgt_gpu: 0,
                scaling: le_i32(buf, rec + 0x14).unwrap_or(0),
                offset_sw: le_i32(buf, rec + 0x18).unwrap_or(0),
                offset_hw: 0,
                min_temp: le_i32(buf, rec + 0x20).unwrap_or(0),
                max_temp: le_i32(buf, rec + 0x24).unwrap_or(0),
                is_temp_sim_supported: *buf.get(rec + 0x28).unwrap_or(&0),
                flags: *buf.get(rec + 0x29).unwrap_or(&0),
                therm_dev_idx: 0,
                therm_dev_prov_idx: 0,
            }));
        } else {
            channels.push(None);
        }
    }
    Ok(ThermalChannelInfo {
        channel_mask,
        primary,
        channels,
    })
}

/// Decode ThermChannel GetInfo V1 (0x101CC, 460 B): 40-byte header with the
/// same channel_mask@+4 as V2 + 5 x 84-byte records (no priChIdx LUT in the
/// 460-byte budget). Record field offsets match the V2 layout.
pub(crate) fn decode_therm_channel_info_v1(
    buf: &[u8],
) -> core::result::Result<ThermalChannelInfo, sys::ArgumentRangeError> {
    const CAP: usize = 5;
    const REC_BASE: usize = 40;
    const STRIDE: usize = 84;
    if buf.len() < REC_BASE + CAP * STRIDE {
        return Err(sys::ArgumentRangeError::new(buf.len() as i64));
    }
    let channel_mask = le_u32(buf, 4).ok_or(sys::ArgumentRangeError::new(4))?;
    let mut channels = Vec::with_capacity(CAP);
    for i in 0..CAP {
        if channel_mask & (1u32 << i) != 0 {
            let rec = REC_BASE + i * STRIDE;
            let sim = *buf.get(rec + 32).unwrap_or(&0);
            let flags = *buf.get(rec + 33).unwrap_or(&0);
            let mut data = [0u8; 16];
            if let Some(s) = buf.get(rec + 68..rec + 84) {
                data.copy_from_slice(s);
            }
            channels.push(Some(ChannelInfo {
                ch_class: le_u32(buf, rec).unwrap_or(0),
                ch_type: le_u32(buf, rec + 4).unwrap_or(0),
                rel_loc: le_u32(buf, rec + 8).unwrap_or(0),
                tgt_gpu: le_u32(buf, rec + 12).unwrap_or(0),
                scaling: le_i32(buf, rec + 16).unwrap_or(0),
                offset_sw: le_i32(buf, rec + 20).unwrap_or(0),
                offset_hw: le_i32(buf, rec + 36).unwrap_or(0),
                min_temp: le_i32(buf, rec + 24).unwrap_or(0),
                max_temp: le_i32(buf, rec + 28).unwrap_or(0),
                is_temp_sim_supported: sim,
                flags,
                therm_dev_idx: data[0],
                therm_dev_prov_idx: data[1],
            }));
        } else {
            channels.push(None);
        }
    }
    Ok(ThermalChannelInfo {
        channel_mask,
        primary: [None; thermal::undocumented::NV_GPU_THERMAL_THERM_CHANNEL_TYPE_MAX],
        channels,
    })
}

fn decode_therm_status_records(
    buf: &[u8],
    header_len: usize,
    cap: usize,
    rec_stride: usize,
    temp_off: usize,
    returned_mask: u32,
    requested_mask: u32,
) -> core::result::Result<ThermalChannelStatus, sys::ArgumentRangeError> {
    if buf.len() < header_len + cap * rec_stride {
        return Err(sys::ArgumentRangeError::new(buf.len() as i64));
    }
    let mask = if requested_mask == 0 {
        returned_mask
    } else {
        returned_mask & requested_mask
    };
    let mut temps = Vec::new();
    for i in 0..cap.min(32) {
        if mask & (1u32 << i) == 0 {
            continue;
        }
        let rec = header_len + i * rec_stride;
        let raw = le_i32(buf, rec + temp_off).unwrap_or(0);
        if let Some(t) = therm_temp_q8(raw) {
            temps.push((i, t));
        }
    }
    Ok(ThermalChannelStatus {
        channel_mask: mask,
        temps,
    })
}

/// Decode ThermChannel GetStatus V1 (0x1003C, 60 B): header 40 B, mask@+4
/// (echo clipped to low 5 channels), 5 x Q8 temps at +0x28.
pub(crate) fn decode_therm_channel_status_v1(
    buf: &[u8],
    requested_mask: u32,
) -> core::result::Result<ThermalChannelStatus, sys::ArgumentRangeError> {
    let cap = thermal::undocumented::NV_GPU_THERMAL_THERM_CHANNEL_STATUS_V1_CHANNELS;
    if buf.len() < thermal::undocumented::NV_GPU_THERMAL_THERM_CHANNEL_STATUS_V1_SIZE {
        return Err(sys::ArgumentRangeError::new(buf.len() as i64));
    }
    let returned = le_u32(buf, 4).ok_or(sys::ArgumentRangeError::new(4))?;
    decode_therm_status_records(buf, 40, cap, 4, 0, returned, requested_mask)
}

/// Decode ThermChannel GetStatus V3 (0x334C8, 72 B hdr + 96 x 140 B; temp
/// rec+0 Q8, status rec+4).
pub(crate) fn decode_therm_channel_status_v3(
    buf: &[u8],
    requested_mask: u32,
) -> core::result::Result<ThermalChannelStatus, sys::ArgumentRangeError> {
    let cap = thermal::undocumented::NV_GPU_THERMAL_THERM_CHANNEL_STATUS_V3_CHANNELS;
    if buf.len() < thermal::undocumented::NV_GPU_THERMAL_THERM_CHANNEL_STATUS_V3_SIZE {
        return Err(sys::ArgumentRangeError::new(buf.len() as i64));
    }
    let returned = le_u32(buf, 8).ok_or(sys::ArgumentRangeError::new(8))?;
    decode_therm_status_records(
        buf,
        72,
        cap,
        thermal::undocumented::NV_GPU_THERMAL_THERM_CHANNEL_STATUS_V3_RECORD_SIZE,
        0,
        returned,
        requested_mask,
    )
}

/// Decode ThermChannel GetStatus V5 (0x5F258, 40 B hdr + 124 x 500 B; temp
/// rec+0x24 Q8, status rec+0x28).
pub(crate) fn decode_therm_channel_status_v5(
    buf: &[u8],
    requested_mask: u32,
) -> core::result::Result<ThermalChannelStatus, sys::ArgumentRangeError> {
    let cap = thermal::undocumented::NV_GPU_THERMAL_THERM_CHANNEL_STATUS_V5_CHANNELS;
    if buf.len() < thermal::undocumented::NV_GPU_THERMAL_THERM_CHANNEL_STATUS_V5_SIZE {
        return Err(sys::ArgumentRangeError::new(buf.len() as i64));
    }
    let returned = le_u32(buf, 8).ok_or(sys::ArgumentRangeError::new(8))?;
    decode_therm_status_records(
        buf,
        40,
        cap,
        thermal::undocumented::NV_GPU_THERMAL_THERM_CHANNEL_STATUS_V5_RECORD_SIZE,
        0x24,
        returned,
        requested_mask,
    )
}

#[cfg(test)]
mod thermal_tier_tests {
    use super::*;

    #[test]
    fn thermal_policy_status_v3_decodes_policy_id_zero() {
        use thermal::undocumented::*;
        let raw = NV_GPU_CLIENT_THERMAL_POLICY_STATUS_V3 {
            temp_limit_C: 83 * 256,
            remove_tdp_limit: false.into(),
            ..Default::default()
        };
        // Default policy_id is 0 = Unspecified (live 621.40 AD107 status
        // table entry 0); conversion must not fail the whole vector.
        let limit: ThermalLimit = raw.convert_raw().expect("policy_id 0 must decode");
        assert_eq!(limit.policy, ThermalPolicyId::Unspecified);
        assert_eq!(limit.value.0, 83 << 8);
        assert_eq!(limit.value.get(), 83);
        let roundtrip = limit.to_raw();
        assert_eq!(roundtrip.policy_id, raw.policy_id);
    }

    #[test]
    fn cooler_settings_to_raw_manual_bit0_mapping() {
        let policies = [
            CoolerPolicy::None,
            CoolerPolicy::Manual,
            CoolerPolicy::Performance,
            CoolerPolicy::TemperatureDiscrete,
            CoolerPolicy::TemperatureContinuous,
            CoolerPolicy::Hybrid,
            CoolerPolicy::TemperatureContinuousSoftware,
            CoolerPolicy::Default,
        ];
        let manual_policies = [
            CoolerPolicy::Manual,
            CoolerPolicy::Performance,
            CoolerPolicy::TemperatureDiscrete,
            CoolerPolicy::TemperatureContinuous,
        ];
        for policy in policies {
            // level: None always clears the override bit (verified reset path).
            let none = CoolerSettings {
                policy,
                level: None,
            };
            let raw = none.to_raw(FanCoolerId::Cooler1);
            assert!(!raw.manual(), "{policy:?} with None must clear bit0");
            assert_eq!(raw.level, 0);

            // Manual + Some(level) must set bit0 (F82); the legacy explicit
            // policies keep the live-probed Continuous+level pin behaviour.
            let some = CoolerSettings {
                policy,
                level: Some(Percentage(50)),
            };
            let raw = some.to_raw(FanCoolerId::Cooler1);
            let expect = manual_policies.contains(&policy);
            assert_eq!(raw.manual(), expect, "policy {policy:?} + Some(50) bit0");
            assert_eq!(raw.level, 50);
        }
        // Explicit regression for the CLI default (manual, level 50).
        let raw = CoolerSettings {
            policy: CoolerPolicy::Manual,
            level: Some(Percentage(50)),
        }
        .to_raw(FanCoolerId::Cooler1);
        assert!(raw.manual());
        assert_eq!(raw.flags & 1, 1);
    }

    #[test]
    fn therm_channel_info_v3_v4_decode() {
        use thermal::undocumented::*;
        for (v4, size, cap) in [
            (
                false,
                NV_GPU_THERMAL_THERM_CHANNEL_INFO_V3_SIZE,
                NV_GPU_THERMAL_THERM_CHANNEL_INFO_V3_CHANNELS,
            ),
            (
                true,
                NV_GPU_THERMAL_THERM_CHANNEL_INFO_V4_SIZE,
                NV_GPU_THERMAL_THERM_CHANNEL_INFO_V4_CHANNELS,
            ),
        ] {
            let mut buf = vec![0u8; size];
            buf[0..4].copy_from_slice(&(if v4 { 0x48FC0u32 } else { 0x33650u32 }).to_le_bytes());
            buf[4..8].copy_from_slice(&2u32.to_le_bytes());
            buf[8..12].copy_from_slice(&0xFFFFu32.to_le_bytes());
            let lut = if v4 { 0x49 } else { 0x48 };
            buf[lut..lut + 5].copy_from_slice(&[2, 0, 0xff, 0xff, 0xff]);
            let rec = 80 + 2 * 144;
            buf[rec..rec + 4].copy_from_slice(&2u32.to_le_bytes());
            buf[rec + 4..rec + 8].copy_from_slice(&0u32.to_le_bytes());
            buf[rec + 0x14..rec + 0x18].copy_from_slice(&241i32.to_le_bytes());
            buf[rec + 0x18..rec + 0x1c].copy_from_slice(&382i32.to_le_bytes());
            buf[rec + 0x20..rec + 0x24].copy_from_slice(&(-40i32).to_le_bytes());
            buf[rec + 0x24..rec + 0x28].copy_from_slice(&150i32.to_le_bytes());
            buf[rec + 0x28] = 1;
            buf[rec + 0x29] = 0xc0;
            let info = decode_therm_channel_info_v3_v4(&buf, v4).unwrap();
            assert_eq!(info.channel_mask, 0xFFFF);
            assert_eq!(info.primary[0], Some(2));
            assert_eq!(info.primary[1], Some(0));
            assert_eq!(info.primary[3], None);
            assert_eq!(info.channels.len(), cap);
            let ch = info.channel_info(2).unwrap();
            assert_eq!((ch.ch_class, ch.ch_type), (2, 0));
            assert_eq!(ch.scaling, 241);
            assert_eq!(ch.offset_sw, 382);
            assert_eq!((ch.min_temp, ch.max_temp), (-40, 150));
            assert_eq!(ch.is_temp_sim_supported, 1);
            assert_eq!(ch.flags, 0xc0);
        }
    }

    #[test]
    fn therm_channel_info_v1_decode() {
        let mut buf = vec![0u8; 460];
        buf[0..4].copy_from_slice(&0x101CCu32.to_le_bytes());
        buf[4..8].copy_from_slice(&0x1Fu32.to_le_bytes());
        let rec = 40 + 2 * 84;
        buf[rec..rec + 4].copy_from_slice(&2u32.to_le_bytes());
        buf[rec + 4..rec + 8].copy_from_slice(&0u32.to_le_bytes());
        buf[rec + 16..rec + 20].copy_from_slice(&241i32.to_le_bytes());
        buf[rec + 20..rec + 24].copy_from_slice(&382i32.to_le_bytes());
        buf[rec + 24..rec + 28].copy_from_slice(&(-40i32).to_le_bytes());
        buf[rec + 28..rec + 32].copy_from_slice(&150i32.to_le_bytes());
        buf[rec + 32] = 1;
        let info = decode_therm_channel_info_v1(&buf).unwrap();
        assert_eq!(info.channel_mask, 0x1F);
        assert_eq!(info.channels.len(), 5);
        let ch = info.channel_info(2).unwrap();
        assert_eq!((ch.ch_type, ch.scaling, ch.offset_sw), (0, 241, 382));
        assert_eq!((ch.min_temp, ch.max_temp), (-40, 150));
    }

    #[test]
    fn therm_channel_status_v1_v3_v5_decode() {
        use thermal::undocumented::*;
        // V1: 5 channels, temp at +0x28.
        let mut v1 = vec![0u8; NV_GPU_THERMAL_THERM_CHANNEL_STATUS_V1_SIZE];
        v1[0..4].copy_from_slice(&0x1003Cu32.to_le_bytes());
        v1[4..8].copy_from_slice(&0x1Fu32.to_le_bytes());
        v1[0x28 + 4 * 2..0x28 + 4 * 3].copy_from_slice(&0x2d63i32.to_le_bytes());
        let st = decode_therm_channel_status_v1(&v1, 0xFFFF).unwrap();
        assert_eq!(st.channel_mask, 0x1F);
        let t = st.get(2).unwrap();
        assert!((t - 45.3867).abs() < 0.01, "v1 temp {t}");

        // V3: 96 x 140 B records at +72, temp rec+0, sentinel 0xFF00.
        let mut v3 = vec![0u8; NV_GPU_THERMAL_THERM_CHANNEL_STATUS_V3_SIZE];
        v3[0..4].copy_from_slice(&0x334C8u32.to_le_bytes());
        v3[8..12].copy_from_slice(&0xFFFFu32.to_le_bytes());
        for i in 0..96 {
            let rec = 72 + i * 140;
            let val: i32 = if i == 2 { 0x2d63 } else { 0xff00 };
            v3[rec..rec + 4].copy_from_slice(&val.to_le_bytes());
            v3[rec + 4..rec + 8].copy_from_slice(&2u32.to_le_bytes());
        }
        let st = decode_therm_channel_status_v3(&v3, 0xFFFF).unwrap();
        assert_eq!(st.channel_mask, 0xFFFF);
        assert_eq!(st.temps.len(), 1);
        assert_eq!(st.temps[0].0, 2);
        assert!((st.temps[0].1 - 45.3867).abs() < 0.01);

        // V5: 124 x 500 B records at +40, temp rec+0x24.
        let mut v5 = vec![0u8; NV_GPU_THERMAL_THERM_CHANNEL_STATUS_V5_SIZE];
        v5[0..4].copy_from_slice(&0x5F258u32.to_le_bytes());
        v5[8..12].copy_from_slice(&0xFFFFu32.to_le_bytes());
        for i in 0..124 {
            let rec = 40 + i * 500;
            let val: i32 = if i == 2 { 0x2d97 } else { 0xff00 };
            v5[rec + 0x24..rec + 0x28].copy_from_slice(&val.to_le_bytes());
            v5[rec + 0x28..rec + 0x2c].copy_from_slice(&2u32.to_le_bytes());
        }
        let st = decode_therm_channel_status_v5(&v5, 0xFFFF).unwrap();
        assert_eq!(st.temps.len(), 1);
        assert_eq!(st.temps[0].0, 2);
        assert!((st.temps[0].1 - 45.5898).abs() < 0.01);
        // Filtering to a requested mask that excludes channel 2 drops it.
        let st = decode_therm_channel_status_v5(&v5, 0x1).unwrap();
        assert!(st.temps.is_empty());
    }
}
