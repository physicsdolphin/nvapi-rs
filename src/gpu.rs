use crate::Status;
use crate::clock::{ClockDomain, ClockDomainInfo, VfpMask};
use crate::power::{power_limit_raw_is_sentinel, power_live_raw_is_sentinel};
use crate::pstate::{PState, PStates};
use crate::sys::api::NvVersion;
use crate::sys::gpu::{clock, cooler, display, ecc, power, pstate, register, thermal};
use crate::sys::types::counted;
use crate::sys::{self, driverapi, i2c};
use crate::types::{
    Kibibytes, Kilohertz2Delta, KilohertzDelta, Percentage, Percentage1000, RawConversion,
};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::convert::Infallible;
use std::{fmt, ptr};

#[derive(Debug)]
pub struct PhysicalGpu(sys::handles::NvPhysicalGpuHandle);

unsafe impl Send for PhysicalGpu {}

pub use sys::gpu::clock::ClockFrequencyType;
pub use sys::gpu::display::{ConnectedIdsFlags, DisplayIdsFlags, MonitorConnectorType};
pub use sys::gpu::undocumented::{Foundry, RamMaker, RamType, VendorId as Vendor};
pub use sys::gpu::{
    ArchitectureId, BusType, ChipRevision, GpuType, PerformanceDecreaseReason, SystemType,
    WorkstationFeatureMask,
};
pub type ClockFrequencies = <clock::NV_GPU_CLOCK_FREQUENCIES as RawConversion>::Target;
pub type Utilizations = <pstate::NV_GPU_DYNAMIC_PSTATES_INFO_EX as RawConversion>::Target;

/// Process-global latest OC Scanner status notification, written from the
/// 0x1CB41116 callback trampoline (driver thread context) and read via
/// `Gpu::oem_oc_scanner_last_update()`.
#[derive(Default)]
struct OcScannerLastUpdate {
    scan_state: std::sync::atomic::AtomicU32,
    progress: std::sync::atomic::AtomicU32,
    status_0x60: std::sync::atomic::AtomicU32,
    status_0x64: std::sync::atomic::AtomicU32,
}

static OC_SCANNER_LAST: OcScannerLastUpdate = OcScannerLastUpdate {
    scan_state: std::sync::atomic::AtomicU32::new(0),
    progress: std::sync::atomic::AtomicU32::new(0),
    status_0x60: std::sync::atomic::AtomicU32::new(0),
    status_0x64: std::sync::atomic::AtomicU32::new(0),
};

/// Trampoline for the OC Scanner status callback (VelocityX ABI:
/// `fn(ctx, pStatus) -> u32`). Mirrors NVpower_wrapper sub_180008750:
/// derives the 3-state mapping from +0x48, snapshots +0x50/+0x60/+0x64,
/// returns the +0x64 dword.
unsafe extern "system" fn oc_scanner_status_trampoline(
    _ctx: *mut std::os::raw::c_void,
    p_status: *const clock::undocumented::NV_GPU_OC_SCANNER_STATUS,
) -> u32 {
    use std::sync::atomic::Ordering;
    let Some(st) = p_status.as_ref() else {
        return 0;
    };
    OC_SCANNER_LAST
        .scan_state
        .store(st.scan_state(), Ordering::Relaxed);
    OC_SCANNER_LAST
        .progress
        .store(st.progress, Ordering::Relaxed);
    OC_SCANNER_LAST
        .status_0x60
        .store(st.status_0x60, Ordering::Relaxed);
    OC_SCANNER_LAST
        .status_0x64
        .store(st.status_0x64, Ordering::Relaxed);
    st.status_0x64
}

/// One per-rail entry from the private VoltRails control/status objects (the
/// "melonVolt path", reachable read-only through the public QueryInterface
/// table on this driver branch — see `reverse/melonvolt/ANALYSIS.md`).
#[derive(Clone, Copy, Debug)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct VoltRailEntry {
    /// rail bit index (0..32) within the rail mask
    pub rail_bit: u32,
    /// entry type discriminator: RTX 5090 MSVDD control = 3 (the µV-offset
    /// entry melonVolt writes); RTX 4060 Laptop control = 0 (offset object,
    /// unsupported) / status = 1 (live voltage). GB10 (Spark) status: rail 0
    /// = 1, rail 1 (Xbar) = 3 — the same six-value status layout on both, so
    /// the type is a per-rail protocol/discriminator tag, NOT proof of the
    /// payload layout. Match status entries by `rail_bit` and gate on the
    /// `p0_bounds` plausibility check instead of filtering on this field.
    pub entry_type: u32,
    /// six payload u32; semantics depend on `entry_type`. For **status** type 1
    /// (see [`VoltRails::p0_bounds`] and `sys::gpu::power::undocumented::status_values`):
    /// `[current, target_wall, vbios_wall, vrm_max_wall, effective_wall, p0_min_hold]` µV —
    /// observed RTX 4060 Laptop rail0: `[940000, 1005000, 0, 1200000, 1005000, 625000]`
    /// (current 0.94 V, target wall 1.005 V, no vBIOS wall, ctrl max 1.200 V,
    /// effective 1.005 V, min-hold 0.625 V).
    /// For **control** type 3 (RTX 5090 MSVDD): index 0 = the µV offset.
    pub values: [i32; 6],
    /// STATUS-only: payload dwords 6..8 (the V2 nine-slot extras; see
    /// `docs/reverse-engineering/nvapi/voltrails-family-full-layout-r610.md`
    /// — semantics open, live 4060L 0/625000/0). `None` on control entries
    /// (their +100.. lands in the next slot's head).
    pub extra_values: Option<[i32; 3]>,
}

impl VoltRailEntry {
    fn from_raw((rail_bit, entry_type, values): (u32, u32, [i32; 6])) -> Self {
        Self {
            rail_bit,
            entry_type,
            values,
            extra_values: None,
        }
    }

    fn from_status_raw(
        (rail_bit, entry_type, values, extra): (u32, u32, [i32; 6], [i32; 3]),
    ) -> Self {
        Self {
            rail_bit,
            entry_type,
            values,
            extra_values: Some(extra),
        }
    }
}

/// Which VoltRails GetInfo layout produced a [`RailDescriptor`].
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RailDescriptorLayout {
    /// V1 0x10ACC (2764 B): 84-B slot stride indexed by rail BIT (the
    /// historical variant name is retained for API/serde compatibility; 580
    /// V1 converter 0x14650 indexes slots as `84 * bit`, not dense count);
    /// type/class @+0x4c, uvA @+0x54, uvB @+0x70 (values spill past the
    /// 84-B slot).
    V1Dense84,
    /// V2 0x2184C (6220 B): 192-B stride indexed by rail bit
    /// (type@+76, class@+80, uvA@+88, uvB@+124).
    #[default]
    V2Stride192,
    /// V3 0x319CC (6604 B): 204-B stride, same first-132-B field offsets.
    V3Stride204,
}

/// Raw rail descriptor from GetInfo. Decoded dwords: 19 = type, 20 = rail
/// class, 22/31 = the two µV readings (V2/V3; V1 uses the 84-B bit-indexed
/// layout and the accessors map its 76/84/112 byte offsets).
#[derive(Clone, Debug)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct RailDescriptor {
    pub rail_bit: u32,
    /// Raw little-endian u32 words for this descriptor (48 for V2, 51 for V3,
    /// 29 for the V1 84-B bit-indexed form so the spilled uv values are
    /// included).
    pub raw_u32: Vec<u32>,
    /// Layout that produced this descriptor.
    pub layout: RailDescriptorLayout,
}

impl RailDescriptor {
    /// entry type discriminator (V2/V3 dword 19 byte +76; V1 the same
    /// +0x4c field, which is also the V1 class/type value).
    pub fn entry_type(&self) -> u32 {
        self.raw_u32.get(19).copied().unwrap_or(0)
    }

    /// rail class 1..8 (V2/V3 dword 20 +80; V1 84-B slot +0x4c carries the
    /// class-derived type, so it mirrors entry_type).
    pub fn class(&self) -> u32 {
        match self.layout {
            RailDescriptorLayout::V1Dense84 => self.raw_u32.get(19).copied().unwrap_or(0),
            RailDescriptorLayout::V2Stride192 | RailDescriptorLayout::V3Stride204 => {
                self.raw_u32.get(20).copied().unwrap_or(0)
            }
        }
    }

    /// µV reading A (V2/V3 dword 22 byte +88; V1 byte +84 = dword 21).
    pub fn uv_a(&self) -> u32 {
        match self.layout {
            RailDescriptorLayout::V1Dense84 => self.raw_u32.get(21).copied().unwrap_or(0),
            _ => self.raw_u32.get(22).copied().unwrap_or(0),
        }
    }

    /// µV reading B (V2/V3 dword 31 byte +124; V1 byte +112 = dword 28).
    pub fn uv_b(&self) -> u32 {
        match self.layout {
            RailDescriptorLayout::V1Dense84 => self.raw_u32.get(28).copied().unwrap_or(0),
            _ => self.raw_u32.get(31).copied().unwrap_or(0),
        }
    }
}

/// Version-independent raw VoltRails GetInfo (V3/V2/V1 ladder).
#[derive(Clone, Debug)]
struct VoltRailsInfoRaw {
    layout: RailDescriptorLayout,
    buf: Vec<u8>,
    rail_mask: u32,
}

impl VoltRailsInfoRaw {
    fn stride(&self) -> usize {
        match self.layout {
            RailDescriptorLayout::V1Dense84 => {
                power::undocumented::NV_GPU_VOLT_RAILS_INFO_V1_STRIDE
            }
            RailDescriptorLayout::V2Stride192 => power::undocumented::rail_entry::STRIDE,
            RailDescriptorLayout::V3Stride204 => {
                power::undocumented::NV_GPU_VOLT_RAILS_INFO_V3_STRIDE
            }
        }
    }

    fn read_u32_at(&self, off: usize) -> Option<u32> {
        self.buf
            .get(off..off + 4)
            .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    /// Slot base of `bit`: all three layouts are indexed by the actual rail
    /// MASK BIT (580 V1 converter 0x14650 / GetStatus 0x15ea0 / GetControl
    /// 0x17590 all address `84 * bit`, never a dense popcount).
    fn base_for(&self, bit: u32) -> Option<usize> {
        if bit >= 32 || self.rail_mask & (1 << bit) == 0 {
            return None;
        }
        match self.layout {
            RailDescriptorLayout::V1Dense84 => {
                let base = (bit as usize).checked_mul(self.stride())?;
                (base + 116 <= self.buf.len()).then_some(base)
            }
            RailDescriptorLayout::V2Stride192 | RailDescriptorLayout::V3Stride204 => {
                let base = (bit as usize).checked_mul(self.stride())?;
                (base + self.stride() <= self.buf.len()).then_some(base)
            }
        }
    }

    fn rail_type(&self, bit: u32) -> Option<u32> {
        let base = self.base_for(bit)?;
        let off = match self.layout {
            RailDescriptorLayout::V1Dense84 => power::undocumented::NV_GPU_VOLT_RAILS_INFO_V1_CLASS,
            _ => power::undocumented::rail_entry::TYPE,
        };
        self.read_u32_at(base + off)
    }

    fn rail_entry_raw(&self, bit: u32) -> Option<Vec<u32>> {
        let base = self.base_for(bit)?;
        match self.layout {
            RailDescriptorLayout::V1Dense84 => {
                (0..29).map(|i| self.read_u32_at(base + 4 * i)).collect()
            }
            _ => (0..self.stride() / 4)
                .map(|i| self.read_u32_at(base + 4 * i))
                .collect(),
        }
    }

    /// Seed a bit-indexed 84-B control/status object (V1/V2) from the info
    /// table (slot base = `bit * 84`, matching 580 handlers 0x17590 /
    /// 0x15ea0).
    fn seed_entries(&self, mask_out: &mut u32, rest: &mut [u8]) {
        *mask_out = self.rail_mask;
        for bit in 0..32u32 {
            if self.rail_mask & (1 << bit) == 0 {
                continue;
            }
            let typ = self.rail_type(bit).unwrap_or(0).to_le_bytes();
            let dst = power::undocumented::ctrl_entry::STRIDE * bit as usize
                + power::undocumented::ctrl_entry::TYPE;
            if dst + 4 <= 8 + rest.len() {
                rest[dst - 8..dst - 4].copy_from_slice(&typ);
            }
        }
    }
}

/// True when one V2 VoltRails status entry is structurally plausible for
/// the R610.74 layout: type <= 3, enum byte <= 2, and every µV payload word
/// either zero (absent) or in a sane 50 mV..=2.5 V band. A build with a
/// different field permutation (582.41 P100) fails this gate cleanly.
fn volt_rails_v2_entry_plausible(typ: u32, values: &[u32; 9], enum_byte: u8) -> bool {
    if typ > 3 || enum_byte > 2 {
        return false;
    }
    if !values
        .iter()
        .all(|&v| v == 0 || (50_000..=2_500_000).contains(&v))
    {
        return false;
    }
    // Exported type entries carry live current/wall bounds: current and
    // min-hold cannot exceed the effective wall. A permuted build fails here
    // even if its leading dword happens to decode as a small type.
    if typ != 0 && (values[0] == 0 || values[5] > values[4] || values[0] > values[4]) {
        return false;
    }
    true
}

/// Decode the per-rail-bit V2 VoltRails status entries, rejecting any entry
/// that fails [`volt_rails_v2_entry_plausible`] (or is missing for a masked
/// rail). Returns `None` so callers fall back to the V1 status form instead
/// of exporting a permuted payload under the R610.74 field names.
fn decode_volt_rails_status_v2(
    status: &power::undocumented::NV_GPU_VOLT_RAILS_STATUS_V2,
    rail_mask: u32,
) -> Option<Vec<VoltRailEntry>> {
    let mut out = Vec::new();
    let mut saw_nonzero = false;
    for bit in 0..32u32 {
        if rail_mask & (1 << bit) == 0 {
            continue;
        }
        let (typ, values, enum_byte, _tail) = status.entry(bit)?;
        if !volt_rails_v2_entry_plausible(typ, &values, enum_byte) {
            return None;
        }
        saw_nonzero |= values.iter().any(|&v| v != 0);
        out.push(VoltRailEntry {
            rail_bit: bit,
            entry_type: typ,
            values: [
                values[0] as i32,
                values[1] as i32,
                values[2] as i32,
                values[3] as i32,
                values[4] as i32,
                values[5] as i32,
            ],
            extra_values: Some([values[6] as i32, values[7] as i32, values[8] as i32]),
        });
    }
    if out.is_empty() || !saw_nonzero {
        return None;
    }
    Some(out)
}

/// Read-only snapshot of the private VoltRails family: rail mask + per-rail
/// control entries (offset objects) and status entries (live voltages).
#[derive(Clone, Debug, Default)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct VoltRails {
    /// bitmask of present rails (RTX 5090: 0x2 = MSVDD @ bit 1;
    /// RTX 4060 Laptop: 0x1 = single core rail)
    pub rail_mask: u32,
    pub control: Vec<VoltRailEntry>,
    pub status: Vec<VoltRailEntry>,
    /// raw 192-byte rail descriptors (48×u32) from GetInfo, indexed by rail
    /// bit — decoded dwords (type/class/two µV readings) are exposed by the
    /// [`RailDescriptor`] accessors; the rest is undecoded driver data
    /// dumped for cross-platform comparison.
    pub rail_descriptors: Vec<RailDescriptor>,
}

/// mVolt+ 0.50.13 引擎二 Board-power CONTROL 大包几何（2026-11-16 调用链
/// 回溯 → docs/reverse-engineering/nvapi/mvolt-ocp-control-lane.md）。同一
/// 对 ID（0x8B3E7343 GET / 0xAFFC2279 SET）已知三种 stamp 形态里的第三种：
/// 描述符驱动的大 CONTROL 表——entry 0x2448 B 巨槽、request 写点 entry+68、
/// 通道 identity ∈ {0, 23}（entry+0）。class 1 = mVolt 描述符
/// unk_140374B60（Turing/pre-Blackwell 域；pre-Ampere 上 compact
/// 0x0001_0A4C SET 会 fault 驱动（nvlddmkm 14/153，set-pwr-cur-limit 事故），
/// mVolt 在 2070 实测成功写 OCP 走的就是 class-1 形态——探针终审 pending）；
/// class 2 = unk_140374AD0（Blackwell 域）。字段名 = 描述符内偏移。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PowerControlGeometry {
    /// mVolt class id（desc+0；1 = Turing 域 / 2 = Blackwell 域）。
    pub class: u8,
    /// packet 头 stamp（desc+48）。
    pub stamp: u32,
    /// packet 缓冲长度（desc+56；mVolt 按此分配，GET/SET 同长）。
    pub buf_len: usize,
    /// 通道掩码 dword 偏移（desc+64）。
    pub mask_off: usize,
    /// entry 区偏移（desc+72）。
    pub entry_off: usize,
    /// entry stride（desc+80；两代同为 0x2448 = 9288 B）。
    pub stride: usize,
    /// 掩码 dword 数（desc+4；class1 = 8 → 256 通道，class2 = 1 → 32 通道）。
    pub mask_dwords: usize,
    /// 同 class INFO 表 stamp（desc+8；0x67F31384 类探测用）。
    pub info_stamp: u32,
    /// 同 class INFO 表缓冲长度（desc+16）。
    pub info_buf_len: usize,
}

/// class 1 大包几何（mVolt unk_140374B60；值 = 描述符原始字段）。
pub const POWER_CONTROL_CLASS1: PowerControlGeometry = PowerControlGeometry {
    class: 1,
    stamp: 0x0027_86E0,
    buf_len: 0x0024_86E0, // 2,393,824 B
    mask_off: 0x88,
    entry_off: 0xA68,
    stride: 0x2448,
    mask_dwords: 8,
    info_stamp: 0x002B_A030,
    info_buf_len: 0x002B_A030,
};

/// class 2 大包几何（mVolt unk_140374AD0；值 = 描述符原始字段）。
pub const POWER_CONTROL_CLASS2: PowerControlGeometry = PowerControlGeometry {
    class: 2,
    stamp: 0x0005_B0B0,
    buf_len: 0x0004_B0B0, // 307,376 B
    mask_off: 0x88,
    entry_off: 0xA30,
    stride: 0x2448,
    mask_dwords: 1,
    info_stamp: 0x000F_4BF4,
    info_buf_len: 0x0005_4BF4,
};

/// CONTROL 大包一行（[`PhysicalGpu::power_control_rows`] 扫描结果）。
/// identity 语义（2026-11-16 Turing 写实证，2070/621.24）：**0 = board-power
/// request（mW；ch2 写 175000 → 功耗墙 175W）**；**23 = NVVDD OCP request
/// （mA；Blackwell 面，mVolt 5060 Ti 写 9999A 即此行）**；其余 identity
/// （3/4/6/11…）为驱动镜像行——SET 拒 -1（行身份规则，mVolt kind-27 校验
/// 同款约束）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct PowerControlRow {
    pub channel: usize,
    pub identity: u32,
    pub request: u32,
    /// SET 合法集 {0, 23}。
    pub writable: bool,
}

impl PowerControlRow {
    /// 行单位语义：identity-0 = 板载功耗 request（mW），identity-23 = NVVDD
    /// OCP request（mA）。
    pub fn unit(&self) -> Option<&'static str> {
        match self.identity {
            0 => Some("mW"),
            23 => Some("mA"),
            _ => None,
        }
    }
}

/// P0 core-domain voltage bounds derived from a type-1 status entry
/// (semantics confirmed on RTX 4060 Laptop / 610.74 and desktop 20/30-series —
/// see `sys::gpu::power::undocumented::status_values` for the per-index table).
#[derive(Clone, Copy, Debug)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[allow(nonstandard_style)] // uV suffix matches the sys-layer field naming
pub struct P0VoltageBounds {
    /// live core-rail voltage — payload index 0
    pub current_uV: i32,
    /// target wall (the value the SET side requested) — payload index 1
    pub target_wall_uV: i32,
    /// vBIOS voltage wall — payload index 2; 0 on mobile, on desktop a hard
    /// cap the effective wall cannot exceed. `0` = no vBIOS wall.
    pub vbios_wall_uV: i32,
    /// VRM-max wall — payload index 3; the max wall the VRM (voltage
    /// regulator) can sustain (1.200 V on observed GPUs).
    pub vrm_max_wall_uV: i32,
    /// effective wall — payload index 4; the final clamped wall in force
    /// (min of target / vbios_wall / vrm_max_wall).
    pub effective_wall_uV: i32,
    /// P0 min hold voltage (lowest that sustains P0) — payload index 5
    pub min_hold_uV: i32,
}

/// One melonVolt voltage-domain ("VRM device") descriptor from
/// [`PhysicalGpu::volt_devices`] — `VoltVoltDevicesGetInfo` (0xA38ACF9D,
/// V1 stamp 0x10F48 only; 0x7A118 is rejected -9 on 621.01 as well).
/// Entry map (both 621.01 and R465 live): [16] handler-mapped type code,
/// [17] packed id, [19] max µV, [20] step µV, [21] min µV, [22] default µV,
/// [23] driver-private domain/rail reference (opaque; NOT a VoltRails
/// bit — live RTX 2070 [4,18], GB10 [4,18,5,19] with rail_mask 0x1/0x3).
#[derive(Clone, Copy, Debug)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[allow(nonstandard_style)] // uV suffix matches the sys-layer field naming
pub struct VoltDevice {
    /// device slot index (the present-mask bit position)
    pub index: u32,
    /// packed domain id (live: low byte = type [1=rail, 3=monitor],
    /// byte 2 = group/domain, byte 1 = 0xFF; e.g. 0x0001ff01 / 0x0004ff03)
    pub id: u32,
    /// minimum controllable voltage, µV (live: 300000/400000 = 300/400 mV)
    pub min_uV: u32,
    /// voltage step, µV (live: 5000 = 5 mV)
    pub step_uV: u32,
    /// maximum controllable voltage, µV (live: 1400000 = 1400 mV)
    pub max_uV: u32,
    /// default (boot) voltage, µV (live: 1100000/1000000)
    pub default_uV: u32,
    /// driver-private domain/rail reference (raw dword 23, opaque; not a
    /// VoltRails rail bit and not validated against rail_mask).
    pub domain_ref: u32,
    /// Device type heuristic decoded from `id & 0xFF`: 1 = voltage rail,
    /// 3 = monitor.
    pub device_type: u32,
    /// Group/domain byte from `(id >> 16) & 0xFF` (live 1/4).
    pub domain: u32,
    /// Handler-mapped device type code at entry[16] (opaque; live 0).
    pub type_code: u32,
}

fn volt_device_from_entry(index: u32, e: &[u32; 30]) -> VoltDevice {
    let id = e[17];
    let device_type = id & 0xFF;
    let domain = (id >> 16) & 0xFF;
    VoltDevice {
        index,
        id,
        min_uV: e[21],
        step_uV: e[20],
        max_uV: e[19],
        default_uV: e[22],
        domain_ref: e[23],
        device_type,
        domain,
        type_code: e[16],
    }
}

/// One PCI BAR from [`PhysicalGpu::bar_info`] — `GetBarInfo`
/// (0xE4B701E3, escape 0x0700004D). Decoded from either the versioned
/// 328-byte layout (621.01: V2 0x20148 / V1 0x10088, 40-byte records) or
/// the unstamped legacy 136-byte layout (R465, 16-byte records; live on the
/// 1650 SUPER @ 462.96, bases match lspci exactly). `size_mib` is the BAR
/// size in MiB units (0x10=16 MB MMIO, 0x100=256 MB VRAM aperture,
/// 0x20=32 MB, I/O BAR reports 0).
#[derive(Clone, Copy, Debug)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct BarRecord {
    /// BAR slot index (0..count)
    pub index: u32,
    /// raw first dword of the record (0 on all live-observed BARs)
    pub tag: u32,
    /// BAR size in MiB units (I/O BARs read 0)
    pub size_mib: u32,
    /// BAR physical base address (matches lspci; 64-bit BARs carry the
    /// full high address, e.g. 0x383fe0000000)
    pub base: u64,
}

impl VoltRails {
    /// Extract P0 voltage bounds for one rail from its status entry (matched
    /// by `rail_bit` — the status list holds one entry per rail in the mask,
    /// and the entry's `entry_type` is a per-rail protocol tag, not a layout
    /// marker: GB10's Xbar status entry is type 3 with the same six-value
    /// layout as a type-1 core entry). Returns `None` unless the values pass
    /// a plausibility check (`0 < min_hold <= current <= effective_wall`),
    /// so a differently-laid-out driver degrades to `None` instead of
    /// returning garbage.
    pub fn p0_bounds_for(&self, rail_bit: u32) -> Option<P0VoltageBounds> {
        use power::undocumented::status_values;
        let entry = self.status.iter().find(|e| e.rail_bit == rail_bit)?;
        let (current, effective, hold) = (
            entry.values[status_values::CURRENT_UV],
            entry.values[status_values::EFFECTIVE_WALL_UV],
            entry.values[status_values::P0_MIN_HOLD_UV],
        );
        if current > 0 && hold > 0 && effective >= hold && current <= effective {
            Some(P0VoltageBounds {
                current_uV: current,
                target_wall_uV: entry.values[status_values::TARGET_WALL_UV],
                vbios_wall_uV: entry.values[status_values::VBIOS_WALL_UV],
                vrm_max_wall_uV: entry.values[status_values::VRM_MAX_WALL_UV],
                effective_wall_uV: effective,
                min_hold_uV: hold,
            })
        } else {
            None
        }
    }

    /// Extract P0 core-domain voltage bounds from the lowest-`rail_bit`
    /// status entry that passes the plausibility check (rail 0, the core
    /// rail, on every observed platform — 4060 Laptop type 1, GB10 rail 0
    /// type 1). See [`VoltRails::p0_bounds_for`] for why the entry type is
    /// not filtered on.
    pub fn p0_bounds(&self) -> Option<P0VoltageBounds> {
        let mut bits: Vec<u32> = self.status.iter().map(|e| e.rail_bit).collect();
        bits.sort_unstable();
        bits.into_iter().find_map(|bit| self.p0_bounds_for(bit))
    }

    /// Max overvolt offset the driver will actually honour for `rail_bit`.
    /// The effective wall (index 4) is clamped to `min(target, vbios_wall,
    /// vrm_max_wall)`, so the ceiling is `min(vbios_wall, vrm_max_wall) −
    /// base_wall`, where `base_wall = effective_wall − current_offset` (the
    /// wall at offset 0). A non-zero vBIOS wall (desktop) tightens the ceiling
    /// below vrm_max_wall. Returns `None` if the values don't parse.
    #[allow(non_snake_case)]
    pub fn offset_ceiling_uV(&self, rail_bit: u32) -> Option<i32> {
        use power::undocumented::status_values;
        let status = self.status.iter().find(|e| e.rail_bit == rail_bit)?;
        let control = self.control.iter().find(|e| e.rail_bit == rail_bit)?;
        let vrm_max = status.values[status_values::VRM_MAX_WALL_UV];
        let vbios = status.values[status_values::VBIOS_WALL_UV];
        let effective = status.values[status_values::EFFECTIVE_WALL_UV];
        let current_offset = control.values[0];
        if vrm_max <= 0 || effective <= 0 {
            return None;
        }
        // The hard ceiling the effective wall can reach: vrm_max, or tighter
        // if a non-zero vBIOS wall (desktop) caps it.
        let mut ceiling = vrm_max;
        if vbios > 0 && vbios < ceiling {
            ceiling = vbios;
        }
        // base_wall = effective_wall − current_offset (the wall at offset 0).
        // Guard: if the current offset already pushes the wall above the
        // ceiling (or the offset sign is unexpected), fall back to effective.
        let base_wall = effective
            .checked_sub(current_offset)
            .filter(|b| *b > 0)
            .unwrap_or(effective);
        ceiling.checked_sub(base_wall).filter(|c| *c >= 0)
    }
}

/// Mode selector for the GetAllClockFrequencies V3 compact table
/// ([`PhysicalGpu::base_boost_clocks`]).
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum BaseBoostMode {
    Base = 1,
    Boost = 2,
}

/// One pstate floor/ceiling clamp from the Kepler-era ClientLimits family
/// (GET 0x39442CFB sibling / SET 0xFDFC7D49, private). `min_level`/
/// `max_level` constrain the pstate range the driver may pick; clearing the
/// limits table is the RELEASE path for a force-locked pstate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct PstateClientLimit {
    pub pstate_id: u32,
    pub min_level: u32,
    pub max_level: u32,
}

/// Decoded private VFP GetControl/SetControl buffer geometry.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum VfpControlLayout {
    /// Canonical 0x474604 block: 1060-byte records at +772 / +2172420,
    /// mode @rec+36, value @rec+56.
    Modern,
    /// Legacy snapshot tier 0x14420 (R391/R47x/R53x): 0x44-byte normalized
    /// records at +0x60, mode/flag @rec+0, value @rec+0x24.
    Legacy,
}

/// Map a private VFP GetControl stamp to its modeled layout. The remaining
/// accepted helper tiers (`0x62040`, `0xB407C`, `0x149484`) have unmodeled
/// output geometry and must degrade to `NotSupported` rather than being
/// decoded with the canonical/legacy layout.
fn vfp_control_layout_for_stamp(stamp: u32) -> Option<VfpControlLayout> {
    use clock::undocumented::clk_vfp_control as cfg;
    if stamp == cfg::MAGIC {
        Some(VfpControlLayout::Modern)
    } else if stamp == cfg::MAGIC_SNAPSHOT {
        Some(VfpControlLayout::Legacy)
    } else {
        None
    }
}

/// Which request-bitmap seed a control attempt needs. The accepted control
/// stamp's own layout decides for the modeled tiers (Modern -> canonical
/// bank masks at +4/+2171652; Legacy 0x14420 -> 64-byte bitfield at +0);
/// the GetInfo age is only a fallback hint for unmodeled helper probes.
fn vfp_control_uses_legacy_seed(stamp: u32, legacy_info: bool) -> bool {
    match vfp_control_layout_for_stamp(stamp) {
        Some(VfpControlLayout::Legacy) => true,
        Some(VfpControlLayout::Modern) => false,
        None => legacy_info,
    }
}

/// Result of the GB10/SoC identity probe. `Unknown` is treated as a fragile
/// SoC by [`PhysicalGpu::is_gb10_soc`] (fail-closed) unless the diagnostic
/// override `NVOC_GB10_DISABLE_GUARD=1` is set.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Gb10SocIdentity {
    Soc,
    NotSoc,
    Unknown,
}

/// Does `name` contain the exact product token `GB10` (or a non-digit
/// suffix such as `GB10B`), without matching `GB100` / `GB102` / `GB10x`
/// where `x` is a digit?
pub fn full_name_is_gb10_token(name: &str) -> bool {
    name.split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|token| !token.is_empty())
        .any(|token| token.eq_ignore_ascii_case("GB10"))
}

fn pci_ids_match_gb10(device_id: u32, subsystem_id: u32) -> bool {
    // NVAPI packs vendor in the low half and device/function in the high
    // half: GB10 is 10de:2e12 with subsystem 10de:21ec. Accept either
    // endian packing to stay robust across shims.
    let dev_matches = device_id == 0x2E12_10DE
        || device_id == 0x10DE_2E12
        || (device_id & 0xFFFF) == 0x2E12
        || (device_id >> 16) == 0x2E12;
    let sub_matches = subsystem_id == 0x21EC_10DE
        || subsystem_id == 0x10DE_21EC
        || ((subsystem_id & 0xFFFF) == 0x10DE && (subsystem_id >> 16) == 0x21EC)
        || ((subsystem_id & 0xFFFF) == 0x21EC && (subsystem_id >> 16) == 0x10DE);
    dev_matches || sub_matches
}

/// Pure identity classifier for tests and [`PhysicalGpu::gb10_soc_identity`].
/// Any single positive signal (short `GB20B`, full `GB10` token, PCI
/// `10de:2e12`/`10de:21ec`, ArchInfo `GB200:0x0B`) marks the GPU as GB10.
/// Otherwise an authoritative negative (non-zero PCI product != 0x2E12,
/// non-GB200 arch, GB202 implementation 0x02, or a non-matching name) marks
/// it NotSoc; all-absent/unknown stays Unknown for fail-closed handling.
pub(crate) fn env_value_enabled(raw: Option<&str>) -> bool {
    raw.map(str::trim).is_some_and(|value| {
        matches!(
            value.to_ascii_lowercase().as_str(),
            "1" | "true" | "yes" | "on"
        )
    })
}

pub(crate) fn env_flag_enabled(name: &str) -> bool {
    env_value_enabled(std::env::var(name).ok().as_deref())
}

/// Pure FreqsEnum architecture gate: GB10/GB20B, Hopper/GH100, Unknown and
/// unreadable architecture (None) are refused. GB10 must be passed explicitly
/// because its ArchInfo is GB200:0x0B.
pub fn freqs_enum_architecture_blocked(
    is_gb10_soc: bool,
    architecture: Option<&Architecture>,
) -> bool {
    if is_gb10_soc {
        return true;
    }
    match architecture {
        Some(
            Architecture::GH100(..) | Architecture::GH100Raw(..) | Architecture::Unknown { .. },
        )
        | None => true,
        Some(_) => false,
    }
}

pub fn classify_gb10_soc_identity(
    short_name: Option<&str>,
    full_name: Option<&str>,
    pci_ids: Option<(u32, u32)>,
    arch_id: Option<u32>,
    arch_impl: Option<u32>,
) -> Gb10SocIdentity {
    let short = short_name.map(str::trim).filter(|s| !s.is_empty());
    let full = full_name.map(str::trim).filter(|s| !s.is_empty());

    let short_pos = short.is_some_and(|s| s.eq_ignore_ascii_case("GB20B"));
    let full_pos = full.is_some_and(full_name_is_gb10_token);
    let pci_pos = pci_ids.is_some_and(|(dev, sub)| pci_ids_match_gb10(dev, sub));
    let arch_pos = arch_id == Some(0x1B0) && arch_impl == Some(0x0B);
    if short_pos || full_pos || pci_pos || arch_pos {
        return Gb10SocIdentity::Soc;
    }

    let mut negative = false;
    if let Some((device_id, subsystem_id)) = pci_ids {
        // Only a populated product/vendor pair is authoritative; an all-zero
        // or product-less response is treated as indeterminate.
        let dev_product = device_id >> 16;
        let dev_vendor = device_id & 0xFFFF;
        let sub_product = subsystem_id >> 16;
        let sub_vendor = subsystem_id & 0xFFFF;
        let known = (dev_product != 0 && dev_vendor != 0) || (sub_product != 0 && sub_vendor != 0);
        if known {
            negative = true;
        }
    }
    if let Some(id) = arch_id {
        if id != 0 {
            if id != 0x1B0 {
                // Known architecture IDs that are not GB200 are authoritative
                // negatives; truly unknown future IDs stay indeterminate so
                // the fail-closed policy still applies.
                if sys::gpu::ArchitectureId::try_from(id as i32).is_ok() {
                    negative = true;
                }
            } else if arch_impl == Some(0x02) {
                // GB202 (0x02) is the enumerated desktop Blackwell GB200
                // implementation; any other non-zero impl stays Unknown so
                // unknown GB20x/SoC parts remain fail-closed.
                negative = true;
            }
        }
    }
    if short.is_some() || full.is_some() {
        negative = true;
    }
    if negative {
        Gb10SocIdentity::NotSoc
    } else {
        Gb10SocIdentity::Unknown
    }
}

/// One decoded V2 STATUS entry plus its rail bit: (rail_bit, type,
/// values[0..8], enum byte, type-0 tail (byte +44, dwords +48/+52/+56)).
pub type VoltRailsStatusV2Reading = (u32, u32, [u32; 9], u8, (u8, u32, u32, u32));

impl PhysicalGpu {
    pub fn handle(&self) -> &sys::handles::NvPhysicalGpuHandle {
        &self.0
    }

    pub fn enumerate() -> crate::NvapiResult<Vec<Self>> {
        trace!("gpu.enumerate()");
        let mut handles = [Default::default(); sys::types::NVAPI_MAX_PHYSICAL_GPUS];
        let mut gpus = match unsafe { nvcall!(NvAPI_EnumPhysicalGPUs@get(&mut handles)) } {
            Err(crate::NvapiError {
                status: Status::NvidiaDeviceNotFound,
                ..
            }) => Vec::new(),
            Ok(len) => counted(&handles, len as usize)
                .iter()
                .cloned()
                .map(PhysicalGpu)
                .collect(),
            Err(e) => return Err(e),
        };

        let tcc_gpus = Self::enumerate_tcc()?;
        for gpu in tcc_gpus {
            let handle = gpu.handle().as_ptr();
            if !gpus
                .iter()
                .any(|existing| existing.handle().as_ptr() == handle)
            {
                gpus.push(gpu);
            }
        }

        Ok(gpus)
    }

    fn enumerate_tcc() -> crate::NvapiResult<Vec<Self>> {
        trace!("gpu.enumerate_tcc()");
        let mut handles = [Default::default(); sys::types::NVAPI_MAX_PHYSICAL_GPUS];
        match unsafe { nvcall!(NvAPI_EnumTCCPhysicalGPUs@get(&mut handles)) } {
            Err(crate::NvapiError {
                status: Status::NvidiaDeviceNotFound,
                ..
            }) => Ok(Vec::new()),
            Err(crate::NvapiError {
                status: Status::NoImplementation,
                ..
            }) => Ok(Vec::new()),
            Err(crate::NvapiError {
                status: Status::NotSupported,
                ..
            }) => Ok(Vec::new()),
            Ok(len) => Ok(counted(&handles, len as usize)
                .iter()
                .cloned()
                .map(PhysicalGpu)
                .collect()),
            Err(e) => Err(e),
        }
    }

    pub fn tachometer(&self) -> crate::NvapiResult<u32> {
        trace!("gpu.tachometer()");
        unsafe { nvcall!(NvAPI_GPU_GetTachReading@get(self.0)) }
    }

    pub fn short_name(&self) -> crate::NvapiResult<String> {
        trace!("gpu.short_name()");
        unsafe { nvcall!(NvAPI_GPU_GetShortName@get(self.0) => into) }
    }

    pub fn full_name(&self) -> crate::NvapiResult<String> {
        trace!("gpu.full_name()");
        unsafe { nvcall!(NvAPI_GPU_GetFullName@get(self.0) => into) }
    }

    pub fn uuid(&self) -> crate::NvapiResult<String> {
        trace!("gpu.uuid()");

        // First try the string-based overload (works on most drivers).
        let string_result: crate::NvapiResult<String> =
            unsafe { nvcall!(NvAPI_GPU_GetUUID@get(self.0) => into) };

        match string_result {
            Ok(uuid) => return Ok(uuid),
            Err(crate::NvapiError {
                status: Status::IncompatibleStructVersion,
                ..
            }) => {
                trace!(
                    "gpu.uuid(): string overload returned INCOMPATIBLE_STRUCT_VERSION, falling back to V1 struct"
                );
            }
            Err(e) => return Err(e),
        }

        // Fallback: use the versioned NV_GPU_UUID_V1 struct (R595+ driver path).
        // Some older GPUs (10/20-series) on newer drivers only support this path.
        self.uuid_v1()
    }

    fn uuid_v1(&self) -> crate::NvapiResult<String> {
        use crate::sys::gpu::NV_GPU_UUID_V1;

        let mut data = NV_GPU_UUID_V1::default();

        // The nvapi! macro types NvAPI_GPU_GetUUID to take *mut NvAPI_ShortString,
        // but NVAPI dispatches by function ID (0xdc95673d) and the driver actually
        // accepts a versioned NV_GPU_UUID_V1* when the struct-version path is used.
        // Cast the pointer to match the declared FFI signature — same as the
        // vfp_curve V1 fallback pattern.
        let status =
            unsafe { sys::api::NvAPI_GPU_GetUUID(self.0, ptr::from_mut(&mut data).cast()) };
        crate::status_result(sys::Api::NvAPI_GPU_GetUUID, status)?;

        // Format the 16-byte GUID as a standard UUID string:
        // xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx
        let u = data.uuid;
        Ok(format!(
            "{:02x}{:02x}{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
            u[0],
            u[1],
            u[2],
            u[3],
            u[4],
            u[5],
            u[6],
            u[7],
            u[8],
            u[9],
            u[10],
            u[11],
            u[12],
            u[13],
            u[14],
            u[15],
        ))
    }

    pub fn vbios_version(&self) -> crate::NvapiResult<(u32, u32)> {
        trace!("gpu.vbios_revision()");
        Ok(unsafe {
            (
                nvcall!(NvAPI_GPU_GetVbiosRevision@get(self.0))?,
                nvcall!(NvAPI_GPU_GetVbiosOEMRevision@get(self.0))?,
            )
        })
    }

    pub fn vbios_version_string(&self) -> crate::NvapiResult<String> {
        trace!("gpu.vbios_version_string()");
        unsafe { nvcall!(NvAPI_GPU_GetVbiosVersionString@get(self.0) => into) }
    }

    /// VBIOS security info (`NvAPI_GPU_GetVbiosSecurityInfo`, ID 0x8d3ac6b9).
    /// Uses the V1 stamp [`sys::gpu::NV_GPU_VBIOS_SECURITY_INFO_V1_STAMP`]
    /// (12 B); 621.40 handler 0x1801AA9D0 also accepts V2 `0x21010` and V3
    /// `0x31014` (use [`Self::vbios_security_info_v2`] /
    /// [`Self::vbios_security_info_v3`] / [`Self::vbios_security_info_ex`]).
    /// The V1 payload is structured: status byte @+4, mode @+5, day @+6,
    /// month @+7, year u16 @+8. V1 mode 3 is coerced to 2 by the handler on
    /// stamps < 0x31014.
    pub fn vbios_security_info(&self) -> crate::NvapiResult<VbiosSecurityInfo> {
        trace!("gpu.vbios_security_info()");
        use crate::sys::api::NvAPI_GPU_GetVbiosSecurityInfo;
        use crate::sys::gpu::NV_GPU_VBIOS_SECURITY_INFO;
        use crate::sys::gpu::NV_GPU_VBIOS_SECURITY_INFO_V1_STAMP;
        use crate::sys::nvapi::NvVersion;

        let mut info = NV_GPU_VBIOS_SECURITY_INFO {
            version: NvVersion::with_version(NV_GPU_VBIOS_SECURITY_INFO_V1_STAMP),
            flags: 0,
            padding: 0,
        };
        let st =
            unsafe { NvAPI_GPU_GetVbiosSecurityInfo(self.0, std::ptr::from_mut(&mut info).cast()) };
        crate::status_result(sys::Api::NvAPI_GPU_GetVbiosSecurityInfo, st)?;
        Ok(VbiosSecurityInfo::decode(info.flags, info.padding))
    }

    /// VBIOS security info V2 (`NvAPI_GPU_GetVbiosSecurityInfo`, stamp
    /// `0x21010`, 0x1010 B). Returns the V1-compatible header plus the second
    /// date and the RM block slot-1 string (`escDataOEMInfo`). Zero-inits the
    /// full 4112-byte buffer (the handler leaves reserved/trailing bytes
    /// untouched). Older drivers return `IncompatibleStructVersion (-9)`.
    pub fn vbios_security_info_v2(&self) -> crate::NvapiResult<VbiosSecurityInfoV2> {
        trace!("gpu.vbios_security_info_v2()");
        use crate::sys::api::NvAPI_GPU_GetVbiosSecurityInfo;
        use crate::sys::gpu::NV_GPU_VBIOS_SECURITY_INFO_V2;

        let mut info = Box::new(NV_GPU_VBIOS_SECURITY_INFO_V2::default());
        let st = unsafe {
            NvAPI_GPU_GetVbiosSecurityInfo(self.0, std::ptr::from_mut(info.as_mut()).cast())
        };
        crate::status_result(sys::Api::NvAPI_GPU_GetVbiosSecurityInfo, st)?;
        Ok(VbiosSecurityInfoV2::decode(&info))
    }

    /// VBIOS security info V3 (`NvAPI_GPU_GetVbiosSecurityInfo`, stamp
    /// `0x31014`, 0x1014 B). Same fields as V2 plus two trailing derived
    /// words (semantics unproven). Zero-inits the full 4116-byte buffer; the
    /// handler leaves `reserved0` untouched. Older drivers return
    /// `IncompatibleStructVersion (-9)`.
    pub fn vbios_security_info_v3(&self) -> crate::NvapiResult<VbiosSecurityInfoV3> {
        trace!("gpu.vbios_security_info_v3()");
        use crate::sys::api::NvAPI_GPU_GetVbiosSecurityInfo;
        use crate::sys::gpu::NV_GPU_VBIOS_SECURITY_INFO_V3;

        let mut info = Box::new(NV_GPU_VBIOS_SECURITY_INFO_V3::default());
        let st = unsafe {
            NvAPI_GPU_GetVbiosSecurityInfo(self.0, std::ptr::from_mut(info.as_mut()).cast())
        };
        crate::status_result(sys::Api::NvAPI_GPU_GetVbiosSecurityInfo, st)?;
        Ok(VbiosSecurityInfoV3::decode(&info))
    }

    /// Best-effort VBIOS security read: tries V3, then V2, then V1. Falls
    /// back to the older layout on any newer-tier error so V1-only drivers
    /// keep returning their structured security block.
    pub fn vbios_security_info_ex(&self) -> crate::NvapiResult<VbiosSecurityInfoEx> {
        trace!("gpu.vbios_security_info_ex()");
        if let Ok(info) = self.vbios_security_info_v3() {
            return Ok(VbiosSecurityInfoEx::V3(info));
        }
        if let Ok(info) = self.vbios_security_info_v2() {
            return Ok(VbiosSecurityInfoEx::V2(info));
        }
        self.vbios_security_info().map(VbiosSecurityInfoEx::V1)
    }

    /// VBIOS security configuration word (`NvAPI_GPU_GetVbiosSecurityInfo`).
    /// Compatibility accessor returning only the raw flags dword; use
    /// [`Self::vbios_security_info`] for the decoded V1 fields.
    pub fn vbios_security_flags(&self) -> crate::NvapiResult<u32> {
        trace!("gpu.vbios_security_flags()");
        Ok(self.vbios_security_info()?.flags)
    }

    /// Human-readable VBIOS status (`NvAPI_GPU_GetVbiosStatusString`, ID
    /// 0x8011c22c). Plain (handle, out-string) — no struct, no version gate.
    /// On 621.40 handler 0x18010BB30 switches on arg1 as a status enum
    /// 0..52; passing the GPU handle hits the default and returns the literal
    /// `"Unexpected value "` (trailing space). Callers must treat that as a
    /// sentinel, not a GPU VBIOS status.
    pub fn vbios_status_string(&self) -> crate::NvapiResult<String> {
        trace!("gpu.vbios_status_string()");
        use crate::sys::api::NvAPI_GPU_GetVbiosStatusString;
        use crate::sys::types::NvAPI_String;

        // NvAPI_String is 4 KiB — Box it (stack discipline of the big structs).
        let mut buf: Box<NvAPI_String> = Box::default();
        let st = unsafe { NvAPI_GPU_GetVbiosStatusString(self.0, &mut *buf) };
        crate::status_result(sys::Api::NvAPI_GPU_GetVbiosStatusString, st)?;
        Ok(String::from(*buf))
    }

    /// Reads the validated full VBIOS image via `NvAPI_GPU_GetVbiosImage`
    /// (0xFC13EE11). Returns the image bytes (actual length written by the
    /// driver) when the PCIR/NPDS image chain and NVIDIA PCI identity validate.
    /// Live reads tolerate an additive-checksum mismatch caused by active
    /// romOverride fragments and report it via
    /// [`VbiosImage::validation`]` .checksums_ok == false`; see
    /// [`Self::vbios_image_detailed`] for the accepted `cap`/`image_len`
    /// metadata and for the strict offline/write validator.
    ///
    /// On legacy drivers (391.35) the underlying RM escape 0x0700003E
    /// succeeds where the VFP-curve escape 0x0700004A is kernel-unimplemented,
    /// so this is the viable path to the V/F curve on old GPUs: read the
    /// image, then parse the BIT VoltageTable.
    pub fn vbios_image(&self) -> crate::NvapiResult<Vec<u8>> {
        match self.vbios_image_detailed() {
            Ok(img) => Ok(img.bytes),
            Err(crate::Error::Nvapi(e)) => Err(e),
            Err(e) => {
                warn!("gpu.vbios_image: {e}");
                Err(crate::NvapiError::new(
                    sys::Api::NvAPI_GPU_GetVbiosImage,
                    Status::Error,
                ))
            }
        }
    }

    /// Reads the full VBIOS image with a multi-rung buffer ladder, validates
    /// the expansion-ROM chain and returns `cap`/`image_len` metadata.
    ///
    /// 621.40 handler 0x1801A9B50 (RM escape 0x0700003E) accepts V2 stamp
    /// 0x20010 only with the exact capacity 1,024,000 B, returning -174 for
    /// any other size before the RM call. The ladder therefore tries
    /// 1,024,000 first, then falls back to the historical descending rungs
    /// (4/3/2.5/2 MiB, 2,048,000, 1.5/1.25 MiB, 1,048,576, 768/512/256/64 KiB)
    /// so drivers with larger or variable capacities still receive a
    /// compatible buffer. Every accepted image is validated structurally:
    /// exactly one NVIDIA (`10de`) legacy PCIR image at offset 0 and a
    /// contiguous identity-consistent PCIR/EFI/NPDS chain ending with the
    /// last-image flag. A success that fails validation at a smaller cap
    /// falls through to the next larger rung. Additive checksums are
    /// recorded in `validation.checksums_ok`; a live checksum mismatch is
    /// returned with `checksums_ok=false` plus a warning instead of rejecting
    /// the image (active romOverride fragments intentionally alter bytes
    /// without rewriting ROM checksums). A driver `Ok` with `actual > cap` or
    /// an incomplete/truncated chain is still refused. `driver_capped`
    /// records that a rung larger than the accepted cap returned
    /// `INSUFFICIENT_BUFFER`; `requested_cap` is the first capacity attempted
    /// (1,024,000), and `cap`/`image_len` expose the accepted/actual sizes.
    pub fn vbios_image_detailed(&self) -> crate::Result<VbiosImage> {
        trace!("gpu.vbios_image_detailed()");
        use crate::sys::api::NvAPI_GPU_GetVbiosImage;
        use crate::sys::gpu::NV_GPU_VBIOS_IMAGE;
        use crate::sys::nvapi::NvVersion;

        let expected_pci = self.expected_vbios_pci_pair();
        let caps = vbios_image_attempt_caps();
        let requested_cap = caps.first().copied().unwrap_or(VBIOS_IMAGE_V2_EXACT_CAP);
        let mut failed_caps: Vec<usize> = Vec::new();
        let mut last_err: Option<crate::Error> = None;
        for &cap in &caps {
            let mut buf = vec![0u8; cap];
            let mut image = NV_GPU_VBIOS_IMAGE {
                // V2 stamp: handler compares the raw dword == 0x20010 (not
                // the size|version<<16 formula), so stamp the literal.
                version: NvVersion::with_version(0x20010),
                size: cap as u32,
                pImage: buf.as_mut_ptr() as usize,
            };
            let st = unsafe { NvAPI_GPU_GetVbiosImage(self.0, &mut image) };
            match crate::status_result(sys::Api::NvAPI_GPU_GetVbiosImage, st) {
                Ok(()) => {
                    let actual = image.size as usize;
                    if actual == 0 {
                        return Err(crate::Error::InvalidVbiosImage(format!(
                            "driver returned status Ok with zero image length at cap {cap}"
                        )));
                    }
                    if actual > cap {
                        let msg = format!(
                            "driver reported {actual} image bytes for a {cap}-byte buffer (refusing truncated image)"
                        );
                        if caps.iter().any(|&next| next > cap) {
                            last_err = Some(crate::Error::InvalidVbiosImage(msg));
                            continue;
                        }
                        return Err(crate::Error::InvalidVbiosImage(msg));
                    }
                    buf.truncate(actual);
                    // Live reads are checked structurally and identity-wise
                    // strictly, but checksum mismatches are reported via
                    // validation.checksums_ok=false + warning instead of
                    // rejecting the image: active registry romOverride
                    // fragments intentionally alter live bytes without
                    // rewriting the ROM checksum. Offline / write paths keep
                    // using strict validate_vbios_image_bytes().
                    let validation =
                        match validate_vbios_image_bytes_mode(&buf, expected_pci, false) {
                            Ok(v) => v,
                            Err(msg) => {
                                let err = format!("cap {cap}, image_len {actual}: {msg}");
                                if caps.iter().any(|&next| next > cap) {
                                    last_err = Some(crate::Error::InvalidVbiosImage(err));
                                    continue;
                                }
                                return Err(crate::Error::InvalidVbiosImage(err));
                            }
                        };
                    if !validation.checksums_ok {
                        warn!(
                            "gpu.vbios_image_detailed: live VBIOS image checksum mismatch at cap {cap}, image_len {actual} (likely active romOverride fragments); returning image with checksums_ok=false"
                        );
                    }
                    return Ok(VbiosImage {
                        bytes: buf,
                        image_len: actual,
                        cap,
                        requested_cap,
                        driver_capped: failed_caps.iter().any(|&failed| failed > cap),
                        validation,
                    });
                }
                Err(e) if e.status == crate::Status::InsufficientBuffer => {
                    failed_caps.push(cap);
                    last_err = Some(crate::Error::Nvapi(e));
                }
                Err(e) => return Err(crate::Error::Nvapi(e)),
            }
        }
        Err(last_err.unwrap_or_else(|| {
            crate::Error::InvalidVbiosImage("VBIOS image size ladder is empty".to_string())
        }))
    }

    /// Expected PCI `(vendor, device)` pair for VBIOS identity validation, if
    /// the driver exposes it in the standard packed `GetPCIIdentifiers` form
    /// (`low16 = vendor`, `high16 = device`; odd word order accepted).
    fn expected_vbios_pci_pair(&self) -> Option<(u16, u16)> {
        let pci = self.pci_identifiers().ok()?;
        let low = (pci.device_id & 0xFFFF) as u16;
        let high = (pci.device_id >> 16) as u16;
        match (low, high) {
            (0x10DE, dev) if dev != 0 => Some((0x10DE, dev)),
            (dev, 0x10DE) if dev != 0 => Some((0x10DE, dev)),
            _ => None,
        }
    }

    pub fn driver_model(&self) -> crate::NvapiResult<DriverModel> {
        trace!("gpu.driver_model()");
        unsafe { nvcall!(NvAPI_GetDriverModel@get(self.0)).map(DriverModel::new) }
    }

    pub fn gpu_id(&self) -> crate::NvapiResult<u32> {
        trace!("gpu.gpu_id()");
        unsafe { nvcall!(NvAPI_GetGPUIDfromPhysicalGPU@get(self.0)) }
    }

    pub fn pci_identifiers(&self) -> crate::NvapiResult<PciIdentifiers> {
        trace!("gpu.pci_identifiers()");
        let mut pci = PciIdentifiers::default();
        unsafe {
            nvcall!(NvAPI_GPU_GetPCIIdentifiers(
                self.0,
                &mut pci.device_id,
                &mut pci.subsystem_id,
                &mut pci.revision_id,
                &mut pci.ext_device_id
            ))
            .map(|()| pci)
        }
    }

    pub fn bus_info(&self) -> crate::Result<BusInfo> {
        trace!("gpu.bus_info()");
        let bus_type = self.bus_type()?;
        Ok(BusInfo {
            // NvAPI_GPU_GetIRQ is unimplemented in Linux libnvidia-api
            // (rc=-3; live RTX PRO 6000 Blackwell 580.173.02) while
            // GetBusType/GetBusId/GetBusSlotId all succeed — letting the
            // IRQ error propagate zeroed the whole BusInfo down to
            // `Bus::Other(Unknown)` on Linux. IRQ is meaningless on MSI-era
            // GPUs anyway; default it instead of failing the block.
            irq: self.irq().unwrap_or(0),
            id: self.bus_id()?,
            slot_id: self.bus_slot_id()?,
            bus: match bus_type {
                BusType::Pci => Bus::Pci {
                    ids: self.pci_identifiers()?,
                },
                BusType::PciExpress => Bus::PciExpress {
                    ids: self.pci_identifiers()?,
                    lanes: self.pcie_lanes()?,
                },
                ty => Bus::Other(ty),
            },
        })
    }

    pub fn gpu_type(&self) -> crate::Result<GpuType> {
        trace!("gpu.gpu_type()");
        unsafe { nvcall!(NvAPI_GPU_GetGPUType@get(self.0) => try) }
    }

    pub fn bus_type(&self) -> crate::Result<BusType> {
        trace!("gpu.bus_type()");
        unsafe { nvcall!(NvAPI_GPU_GetBusType@get(self.0) => try) }
    }

    pub fn bus_id(&self) -> crate::NvapiResult<u32> {
        trace!("gpu.bus_id()");
        unsafe { nvcall!(NvAPI_GPU_GetBusId@get(self.0)) }
    }

    pub fn bus_slot_id(&self) -> crate::NvapiResult<u32> {
        trace!("gpu.bus_slot_id()");
        unsafe { nvcall!(NvAPI_GPU_GetBusSlotId@get(self.0)) }
    }

    pub fn irq(&self) -> crate::NvapiResult<u32> {
        trace!("gpu.irq()");
        unsafe { nvcall!(NvAPI_GPU_GetIRQ@get(self.0)) }
    }

    // GPU-Z 2.71 audit gap-fill (gpuz-sensor-audit.md §9): the rest of the
    // count/identity family. Return semantics on refusal boards are the
    // usual -100/-104 class; callers treat them like the sibling counters.

    pub fn vpe_count(&self) -> crate::NvapiResult<u32> {
        trace!("gpu.vpe_count()");
        unsafe { nvcall!(NvAPI_GPU_GetVPECount@get(self.0)) }
    }

    pub fn raster_backend_count(&self) -> crate::NvapiResult<u32> {
        trace!("gpu.raster_backend_count()");
        unsafe { nvcall!(NvAPI_GPU_GetRasterBackendCount@get(self.0)) }
    }

    pub fn total_tpc_count(&self) -> crate::NvapiResult<u32> {
        trace!("gpu.total_tpc_count()");
        unsafe { nvcall!(NvAPI_GPU_GetTotalTPCCount@get(self.0)) }
    }

    pub fn total_sm_count(&self) -> crate::NvapiResult<u32> {
        trace!("gpu.total_sm_count()");
        unsafe { nvcall!(NvAPI_GPU_GetTotalSMCount@get(self.0)) }
    }

    pub fn total_sp_count(&self) -> crate::NvapiResult<u32> {
        trace!("gpu.total_sp_count()");
        unsafe { nvcall!(NvAPI_GPU_GetTotalSPCount@get(self.0)) }
    }

    /// `(framebuffer width in bytes, location)` — GPU-Z ctx +0x44 pair read.
    pub fn fb_width_and_location(&self) -> crate::NvapiResult<(u32, u32)> {
        trace!("gpu.fb_width_and_location()");
        unsafe { nvcall!(NvAPI_GPU_GetFBWidthAndLocation@get2(self.0)) }
    }

    /// Currently driven outputs bitmask.
    pub fn active_outputs(&self) -> crate::NvapiResult<u32> {
        trace!("gpu.active_outputs()");
        unsafe { nvcall!(NvAPI_GPU_GetActiveOutputs@get(self.0)) }
    }

    /// Valid topologies bitmask (system-wide, no handle argument).
    pub fn valid_gpu_topologies() -> crate::NvapiResult<u32> {
        trace!("gpu::valid_gpu_topologies()");
        let mut out = 0u32;
        unsafe {
            crate::status_result(
                sys::Api::NvAPI_GetValidGpuTopologies,
                sys::api::NvAPI_GetValidGpuTopologies(&mut out),
            )
            .map(|()| out)
        }
    }

    pub fn pcie_lanes(&self) -> crate::NvapiResult<u32> {
        trace!("gpu.pcie_lanes()");
        unsafe { nvcall!(NvAPI_GPU_GetCurrentPCIEDownstreamWidth@get(self.0)) }
    }

    pub fn board_number(&self) -> crate::NvapiResult<[u8; 0x10]> {
        trace!("gpu.board_number()");
        unsafe { nvcall!(NvAPI_GPU_GetBoardInfo@get(self.0)).map(|data| *data.BoardNum) }
    }

    pub fn system_type(&self) -> crate::Result<SystemType> {
        trace!("gpu.system_type()");
        unsafe { nvcall!(NvAPI_GPU_GetSystemType@get(self.0) => try) }
    }

    pub fn core_count(&self) -> crate::NvapiResult<u32> {
        trace!("gpu.core_count()");
        unsafe { nvcall!(NvAPI_GPU_GetGpuCoreCount@get(self.0)) }
    }

    pub fn shader_pipe_count(&self) -> crate::NvapiResult<u32> {
        trace!("gpu.shader_pipe_count()");
        unsafe { nvcall!(NvAPI_GPU_GetShaderPipeCount@get(self.0)) }
    }

    pub fn shader_sub_pipe_count(&self) -> crate::NvapiResult<u32> {
        trace!("gpu.shader_sub_pipe_count()");
        unsafe { nvcall!(NvAPI_GPU_GetShaderSubPipeCount@get(self.0)) }
    }

    pub fn partition_count(&self) -> crate::NvapiResult<u32> {
        trace!("gpu.partition_count()");
        unsafe { nvcall!(NvAPI_GPU_GetPartitionCount@get(self.0)) }
    }

    pub fn ram_type(&self) -> crate::Result<RamType> {
        trace!("gpu.ram_type()");
        unsafe { nvcall!(NvAPI_GPU_GetRamType@get(self.0) => try) }
    }

    pub fn ram_maker(&self) -> crate::Result<RamMaker> {
        trace!("gpu.ram_maker()");
        unsafe { nvcall!(NvAPI_GPU_GetRamMaker@get(self.0) => try) }
    }

    pub fn ram_bus_width(&self) -> crate::NvapiResult<u32> {
        trace!("gpu.ram_bus_width()");
        unsafe { nvcall!(NvAPI_GPU_GetRamBusWidth@get(self.0)) }
    }

    pub fn ram_bank_count(&self) -> crate::NvapiResult<u32> {
        trace!("gpu.ram_bank_count()");
        unsafe { nvcall!(NvAPI_GPU_GetRamBankCount@get(self.0)) }
    }

    pub fn ram_partition_count(&self) -> crate::NvapiResult<u32> {
        trace!("gpu.ram_partition_count()");
        unsafe { nvcall!(NvAPI_GPU_GetPartitionCount@get(self.0)) }
    }

    // --- Raw register reads (NvAPI_GPU_RegisterOp, 0x2EB3C140) --------------
    // LACT-parity measurement lane (read-only; the op's write flags are
    // deliberately not exposed). Feeds two surfaces: per-chip GDDR6x/GDDR7
    // sensor temps and the Blackwell aggregated hotspot fallback.
    //
    // Handler anatomy + live matrix (610.47): docs/reverse-engineering/
    // nvapi/registerop-0x2eb3c140-handler-r61047.md. Contract summary:
    // our version stamp 0x11808 / 24-byte ops / flag 21 = READ|32BIT|GLOBAL
    // all match the driver's own decode; the kernel lane (escape
    // 0x070000F1) REQUIRES an elevated process — non-admin reads fail at
    // call level with generic NVAPI_ERROR (-1) regardless of offset.

    /// One 32-bit global register read. `value` is the driver's raw u64
    /// slot (32-bit reads occupy the low dword). Requires an elevated
    /// process: non-admin callers get `NVAPI_ERROR (-1)` for every offset.
    /// Poison decodes (`0xBADF****`, e.g. the GDDR windows on non-GDDR6x/7
    /// parts) surface as raw values, not errors — filter at the caller.
    pub fn read_register_u32(&self, offset: u32) -> crate::NvapiResult<u64> {
        trace!("gpu.read_register_u32({offset:#x})");
        let mut data = register::undocumented::NV_GPU_REGISTER_OP_DATA_V1 {
            op_count: 1,
            ..register::undocumented::NV_GPU_REGISTER_OP_DATA_V1::default()
        };
        data.op[0] = register::undocumented::NV_GPU_REGISTER_OP {
            flags: register::undocumented::NV_GPU_REGISTER_OP_FLAG_READ
                | register::undocumented::NV_GPU_REGISTER_OP_FLAG_32BIT
                | register::undocumented::NV_GPU_REGISTER_OP_FLAG_TYPE_GLOBAL,
            status: 0,
            offset,
            write_mask: 0,
            value: 0,
        };
        unsafe { nvcall!(NvAPI_GPU_RegisterOp(self.0, &mut data)) }?;
        Ok(data.op[0].value)
    }

    /// RegisterOp poison prefix check: `0xBADF****` / `0xBAD0****` are the
    /// driver's no-sensor fault encodings (e.g. GB10 hotspot read returns
    /// raw 0xBADF1100 — decoding its low 16 bits naively yields 17 °C).
    pub fn register_value_is_poison(raw: u64) -> bool {
        let v = raw as u32;
        (v & 0xFFFF_0000) == 0xBADF_0000 || (v & 0xFFFF_0000) == 0xBAD0_0000
    }

    /// Blackwell+ aggregated hotspot (register `0xAD0AA0`, 8.8 fixed point
    /// in the low half-word). Errors on poison (`0xBADF****` / `0xBAD0****`)
    /// and on 0/255+ readings — the sentinel values the register reports
    /// when the sensor is absent (live GB10 returns 0xBADF1100).
    pub fn blackwell_hotspot_register_c(&self) -> crate::Result<u32> {
        const REG_OFFSET_BLACKWELL_HOTSPOT_AGGREGATED: u32 = 0x00AD_0AA0;
        trace!("gpu.blackwell_hotspot_register_c()");
        let raw = self.read_register_u32(REG_OFFSET_BLACKWELL_HOTSPOT_AGGREGATED)?;
        if Self::register_value_is_poison(raw) {
            return Err(crate::Error::ArgumentRange(sys::ArgumentRangeError::new(
                (raw & 0xFFFF_FFFF) as i64,
            )));
        }
        let value = ((raw & 0xFFFF) / 256) as u32;
        if value == 0 || value >= u32::from(u8::MAX) {
            return Err(crate::Error::ArgumentRange(sys::ArgumentRangeError::new(
                i64::from(value),
            )));
        }
        Ok(value)
    }

    /// Per-chip GDDR6x/GDDR7 temperature sensors, ported from LACT
    /// `NvApi::read_vram_temps`: partitions 0..=8 (`A`..`I`), status
    /// register gating data registers (+0x4000 per partition), `0xBADF0000`
    /// poison filtering, clamshell front/back split (bit 22 of the
    /// clamshell register). Non-GDDR6x/7 RAM types return an empty list
    /// (LACT gates the same way). Raw sensor decode:
    /// `pc = 2·min(raw, 0x50) − 40 °C`.
    ///
    /// The registers are the `NV_PFB_FBPA_DQR_STATUS_DQ` family — the
    /// framebuffer's readout of the DRAM Mode-Register temperature code
    /// (JEDEC MR readout, 2 °C steps), which only GDDR6X/GDDR7 packages
    /// implement. Base pair `0x9024C0/D0` = LACT's walk; on GB202 the same
    /// block is relocated to `0x9A24C0/D0` (gddr6.c RTX 5090 table), so
    /// GDDR7 tries the LACT base first and falls back when no module
    /// answers.
    ///
    /// Why the gate is correct (live-proven on TU106/GDDR6, 610.47
    /// elevated): the GDDR windows decode to `0xBADF****` poison there —
    /// GDDR6 packages carry no MR temperature readout, and Turing has no
    /// per-module or aggregated memory-temp window at all. See
    /// `docs/reverse-engineering/nvapi/registerop-0x2eb3c140-handler-r61047.md`.
    pub fn vram_chip_temps(&self, ram_type: RamType) -> crate::Result<Vec<(String, u64)>> {
        const REG_OFFSET_GDDR_CLAMSHELL: u32 = 0x0090_0200;
        const PARTITION_STRIDE: u32 = 0x4000;
        // (data base, status base) per generation: LACT's 0x9024C0 family,
        // plus the GB202 relocation for GDDR7.
        const BASE_LACT: (u32, u32) = (0x0090_24C0, 0x0090_24D0);
        const BASE_GB202: (u32, u32) = (0x009A_24C0, 0x009A_24D0);

        let parse_temp = |raw: u64| 2 * raw.min(0x50) - 40;

        if !matches!(ram_type, RamType::GDDR6X | RamType::GDDR7) {
            return Ok(Vec::new());
        }

        let is_clamshell = self
            .read_register_u32(REG_OFFSET_GDDR_CLAMSHELL)
            .is_ok_and(|value| (value >> 22) & 1 == 1);

        let base_pairs: &[(u32, u32)] = match ram_type {
            RamType::GDDR7 => &[BASE_LACT, BASE_GB202],
            _ => &[BASE_LACT],
        };

        let mut temps = Vec::new();

        for &(data_base, status_base) in base_pairs {
            temps.clear();

            for partition in 0..=8u32 {
                let data_offset = data_base + partition * PARTITION_STRIDE;
                let status_offset = status_base + partition * PARTITION_STRIDE;

                let Ok(status) = self.read_register_u32(status_offset) else {
                    continue;
                };

                // Explicit poison data
                if Self::register_value_is_poison(status) {
                    continue;
                }

                let mut i = 0;
                'pairs: for slot_pair in [[(0x0u32, 24u32), (0x8, 26)], [(0x4, 25), (0xC, 27)]] {
                    for (slot, status_bit) in slot_pair {
                        if (status >> status_bit) & 1 == 1 {
                            let data = self
                                .read_register_u32(data_offset + slot)
                                .map_err(crate::Error::from)?;

                            if data == 0
                                || data == u64::from(u32::MAX)
                                || Self::register_value_is_poison(data)
                            {
                                continue;
                            }

                            let pc0 = (data >> 16) & 0xFF;
                            let pc1 = (data >> 24) & 0xFF;

                            if pc0 == 0 || pc0 == u64::from(u8::MAX) {
                                continue;
                            }

                            let partition_letter = char::from_u32(b'A' as u32 + partition)
                                .ok_or_else(|| {
                                    crate::Error::ArgumentRange(sys::ArgumentRangeError::new(
                                        i64::from(partition),
                                    ))
                                })?;
                            let label_base = format!("{partition_letter}{i}");

                            let front_label = if is_clamshell {
                                format!("{label_base} (Front)")
                            } else {
                                label_base.clone()
                            };

                            temps.push((front_label, parse_temp(pc0)));

                            if is_clamshell && pc1 != 0 && pc1 != u64::from(u8::MAX) {
                                temps.push((format!("{label_base} (Back)"), parse_temp(pc1)));
                            }

                            i += 1;

                            continue 'pairs;
                        }
                    }
                }
            }

            if !temps.is_empty() {
                return Ok(temps);
            }
        }

        Ok(temps)
    }

    pub fn foundry(&self) -> crate::Result<Foundry> {
        trace!("gpu.foundry()");
        unsafe { nvcall!(NvAPI_GPU_GetFoundry@get(self.0) => try) }
    }

    #[allow(deprecated)]
    pub fn memory_info(&self) -> crate::NvapiResult<MemoryInfo> {
        trace!("gpu.memory_info()");

        unsafe { nvcall!(NvAPI_GPU_GetMemoryInfo@get(self.0) => raw) }
    }

    pub fn physical_frame_buffer_size(&self) -> crate::NvapiResult<Kibibytes> {
        trace!("gpu.physical_frame_buffer_size()");
        unsafe { nvcall!(NvAPI_GPU_GetPhysicalFrameBufferSize@get(self.0)).map(Kibibytes) }
    }

    pub fn virtual_frame_buffer_size(&self) -> crate::NvapiResult<Kibibytes> {
        trace!("gpu.virtual_frame_buffer_size()");
        unsafe { nvcall!(NvAPI_GPU_GetVirtualFrameBufferSize@get(self.0)).map(Kibibytes) }
    }

    pub fn architecture(&self) -> crate::NvapiResult<ArchInfo> {
        trace!("gpu.architecture()");

        unsafe { nvcall!(NvAPI_GPU_GetArchInfo@get(self.0) => raw) }
    }

    /// Static compute/PhysX/framebuffer capability word
    /// (`NvAPI_GPU_GetComputeCapabilities`, ID `0xb7bcf50d`). Despite the name the bits are
    /// PhysX/compute-software/framebuffer oriented, NOT virtualization/large-BAR (see
    /// [sys::gpu::NV_GPU_COMPUTE_CAPS]). One-shot descriptor — the driver maps
    /// `DATA_NOT_FOUND` to a zero word, so an all-clear result is meaningful.
    pub fn compute_capabilities(&self) -> crate::NvapiResult<ComputeCapabilities> {
        trace!("gpu.compute_capabilities()");

        unsafe { nvcall!(NvAPI_GPU_GetComputeCapabilities@get(self.0) => raw) }
    }

    pub fn workstation_features(
        &self,
    ) -> crate::NvapiResult<(WorkstationFeatureMask, WorkstationFeatureMask)> {
        trace!("gpu.workstation_features()");

        unsafe {
            nvcall!(NvAPI_GPU_WorkstationFeatureQuery@get2(self.0)).map(
                |(configured, consistent)| {
                    (
                        WorkstationFeatureMask::from_bits_truncate(configured.value),
                        WorkstationFeatureMask::from_bits_truncate(consistent.value),
                    )
                },
            )
        }
    }

    pub fn ecc_status(
        &self,
    ) -> crate::Result<<ecc::NV_GPU_ECC_STATUS_INFO as RawConversion>::Target> {
        trace!("gpu.ecc_status()");

        unsafe { nvcall!(NvAPI_GPU_GetECCStatusInfo@get(self.0) => raw) }
    }

    pub fn ecc_errors(
        &self,
    ) -> crate::NvapiResult<<ecc::NV_GPU_ECC_ERROR_INFO as RawConversion>::Target> {
        trace!("gpu.ecc_errors()");
        // Linux 580 shim: NvAPI_GPU_GetECCErrorInfo (0xc71f85a6) is QI-null
        // (LinuxAbsent); the shim resolves NvAPI_GPU_GetECCErrorInfoEx
        // (0xea724b87, handler 0x105c0 -> RM command 139) but on H200/GH100
        // selectors 0/1 return all-zero current/aggregate counters. Callers
        // needing live counters on that path use NVML (core QueryGpuStatus).

        unsafe { nvcall!(NvAPI_GPU_GetECCErrorInfo@get(self.0) => raw) }
    }

    pub fn ecc_reset(&self, current: bool, aggregate: bool) -> crate::NvapiResult<()> {
        trace!("gpu.ecc_reset({:?}, {:?})", current, aggregate);

        unsafe {
            nvcall!(NvAPI_GPU_ResetECCErrorInfo(
                self.0,
                current.into(),
                aggregate.into()
            ))
        }
    }

    pub fn ecc_configuration(&self) -> crate::NvapiResult<(bool, bool)> {
        trace!("gpu.ecc_configuration()");

        unsafe {
            nvcall!(NvAPI_GPU_GetECCConfigurationInfo@get(self.0))
                .map(|raw| (raw.isEnabled(), raw.isEnabledByDefault()))
        }
    }

    pub fn ecc_configure(&self, enable: bool, immediately: bool) -> crate::NvapiResult<()> {
        trace!("gpu.ecc_configure()");

        unsafe {
            nvcall!(NvAPI_GPU_SetECCConfiguration(
                self.0,
                enable.into(),
                immediately
            ))
        }
    }

    pub fn clock_frequencies(
        &self,
        clock_type: ClockFrequencyType,
    ) -> crate::NvapiResult<ClockFrequencies> {
        trace!("gpu.clock_frequencies({:?})", clock_type);
        let mut clocks = clock::NV_GPU_CLOCK_FREQUENCIES::default();
        clocks.set_clock_type(clock_type.value());

        unsafe { nvcall!(NvAPI_GPU_GetAllClockFrequencies@get{clocks}(self.0) => raw) }
    }

    /// Effective (actually-running) clocks via GetAllClocks (ID 0x1bd69f49).
    /// Primary: the V2 effective-clocks layout (RTSS `NV_GPU_CLOCK_INFO_V2`),
    /// returning the `extendedDomain` effective frequency per present public
    /// domain (Graphics/Memory/Processor). On `IncompatibleStructVersion`
    /// (pre-Kepler-class GPUs implement only the legacy V1 layout), degrade
    /// to the V1 `NV_CLOCKS_INFO` slot decode — the driver accepts the
    /// `0x10104`/`0x20484` stamps alike on 391.35–610.88 (IDA), but old GPUs
    /// fill only the V1 view.
    pub fn effective_clocks(&self) -> crate::NvapiResult<crate::clock::EffectiveClocks> {
        trace!("gpu.effective_clocks()");
        match self.get_all_clocks_v2_raw() {
            Ok(data) => {
                use crate::types::RawConversion;
                data.convert_raw().map_err(Into::into)
            }
            Err(crate::NvapiError {
                status: Status::IncompatibleStructVersion,
                ..
            }) => {
                trace!(
                    "gpu.effective_clocks(): V2 rejected (-9), falling back to the legacy V1 layout"
                );
                self.effective_clocks_v1()
            }
            Err(e) => Err(e),
        }
    }

    /// Legacy `NV_CLOCKS_INFO` (V1, 260-byte `0x10104` stamp) decode of the
    /// same GetAllClocks ID. Struct-version audit [1]: the Linux 620 shim
    /// treats versions 1/2/3 as V2 and writes V2 8-byte domain records into
    /// this 260-byte buffer at +4, so decode via the V2-domain overlay first
    /// (see [`crate::clock::effective_clocks_from_v1_bytes`]); genuine old
    /// V1 responses fall back to the legacy `clocks[8]/[30]/[0]/[14]` slots.
    fn effective_clocks_v1(&self) -> crate::NvapiResult<crate::clock::EffectiveClocks> {
        let mut data = clock::undocumented::NV_CLOCKS_INFO {
            version: NvVersion::new(size_of::<clock::undocumented::NV_CLOCKS_INFO>(), 1),
            ..Default::default()
        };
        let status = unsafe { sys::api::NvAPI_GPU_GetAllClocks(self.0, &mut data) };
        crate::status_result(sys::Api::NvAPI_GPU_GetAllClocks, status).map(|_| {
            let bytes = unsafe {
                std::slice::from_raw_parts(
                    (&data as *const clock::undocumented::NV_CLOCKS_INFO).cast::<u8>(),
                    size_of::<clock::undocumented::NV_CLOCKS_INFO>(),
                )
            };
            crate::clock::effective_clocks_from_v1_bytes(bytes)
        })
    }

    fn get_all_clocks_v2_raw(
        &self,
    ) -> crate::NvapiResult<clock::undocumented::NV_GPU_CLOCK_INFO_V2> {
        trace!("gpu.get_all_clocks_v2_raw()");
        let mut data = clock::undocumented::NV_GPU_CLOCK_INFO_V2 {
            version: NvVersion::new(size_of::<clock::undocumented::NV_GPU_CLOCK_INFO_V2>(), 2),
            ..Default::default()
        };
        let status =
            unsafe { sys::api::NvAPI_GPU_GetAllClocks(self.0, ptr::from_mut(&mut data).cast()) };
        crate::status_result(sys::Api::NvAPI_GPU_GetAllClocks, status).map(|_| data)
    }

    /// Does this GPU's driver put the Pascal 2× counter scale on the second
    /// fabric cluster's GetAllClocks V2 domains? (see [`Self::all_clocks`])
    fn is_pascal_2x_all_clocks(&self) -> bool {
        self.architecture()
            .map(|a| matches!(a.arch, crate::Architecture::GP100(_)))
            .unwrap_or(false)
    }

    /// All 32 effective clock domains via GetAllClocks V2 (ID 0x1bd69f49,
    /// RTSS `NV_GPU_CLOCK_INFO_V2.extendedDomain[]`), keyed by
    /// [`ClockDomainId`](crate::clock::ClockDomainId). Superset of
    /// [`effective_clocks`](Self::effective_clocks): additionally exposes the
    /// internal fabric clocks (Gpc, **Xbar/crossbar**, Sys, Hub, Host, …,
    /// Pciegen). Only domains with a non-zero effective frequency are
    /// returned.
    pub fn all_clocks(&self) -> crate::NvapiResult<crate::clock::AllClocks> {
        trace!("gpu.all_clocks()");
        let data = self.get_all_clocks_v2_raw()?;
        let mut clocks = crate::clock::all_clocks_from_raw(&data);
        // Pascal second-cluster decode (live P100/582.41): the second
        // fabric cluster's GetAllClocks V2 domains — Gpc2/Xbar2/Sys2/
        // Ltc2 — report their counters on the Pascal 2× scale (same
        // encoding as the private V/F table's type-1 records): Gpc2 read
        // 2657.809 kHz-value exactly 2× the 1328.9 MHz running clock.
        // Halve them on ALL Pascal (architecture GP100 covers GP10x
        // consumer too). The first-cluster and constant domains are
        // unaffected — Hub2's 810/1296 already match the real pstate-bin
        // ladder, M/Host/Hub/Pwr/Utils/HardwareMisc are 1×.
        if self.is_pascal_2x_all_clocks() {
            for id in [
                crate::clock::ClockDomainId::Gpc2,
                crate::clock::ClockDomainId::Xbar2,
                crate::clock::ClockDomainId::Sys2,
                crate::clock::ClockDomainId::Ltc2,
            ] {
                if let Some(khz) = clocks.get_mut(&id) {
                    *khz = crate::Kilohertz(khz.0 / 2);
                }
            }
        }
        Ok(clocks)
    }

    /// [`Self::all_clocks`] plus each entry's full extended-domain record:
    /// the driver's own `ratio_domain`/`ratio` declaration and the four
    /// reserved dwords. Same Pascal 2× second-cluster decode as
    /// [`Self::all_clocks`].
    pub fn all_clocks_detailed(&self) -> crate::NvapiResult<crate::clock::AllClocksDetailed> {
        trace!("gpu.all_clocks_detailed()");
        let data = self.get_all_clocks_v2_raw()?;
        let mut clocks = crate::clock::all_clocks_detailed_from_raw(&data);
        if self.is_pascal_2x_all_clocks() {
            for id in [
                crate::clock::ClockDomainId::Gpc2,
                crate::clock::ClockDomainId::Xbar2,
                crate::clock::ClockDomainId::Sys2,
                crate::clock::ClockDomainId::Ltc2,
            ] {
                if let Some(entry) = clocks.get_mut(&id) {
                    entry.frequency_khz /= 2;
                }
            }
        }
        Ok(clocks)
    }

    /// Base/boost clock pairs via GetAllClockFrequencies V3 compact (ID
    /// 0xDCB616C3, magic 0x30108 — discovered in AmpereOC). `mode` selects
    /// the table: 1 = base, 2 = boost. Returns `(core_kHz, memory_kHz)`.
    ///
    /// DECODE NOTE (struct-version audit [0]): the Linux 620 shim treats
    /// versions 1/2/3 of this ID as the 264-byte V1 domain array — 32×8B
    /// `{present, frequency}` records at +8 with the clock type in the low
    /// nibble of the +4 reserved/mode word. That is byte-identical to the
    /// V3 compact 8×32B slot overlay only for slot0→domains0..3 and slot1→
    /// domains4..7; raw `slots[k]` beyond k=1 would decode garbage domains.
    /// We therefore decode through the public-domain overlay: slot0's first
    /// pair is Graphics (domain 0) and slot1's first pair is Memory
    /// (domain 4). Both layouts agree on those bytes. Live-verified 4060L:
    /// base 2175/8001 MHz, boost 2370/8001 MHz; GB10 base 2151/boost 2418.
    pub fn base_boost_clocks(&self, mode: BaseBoostMode) -> crate::NvapiResult<(u32, u32)> {
        trace!("gpu.base_boost_clocks({mode:?})");
        let mut data =
            unsafe { std::mem::zeroed::<clock::undocumented::NV_GPU_CLOCK_INFO_V3_COMPACT>() };
        data.version = NvVersion::new(0x108, 3);
        // V3 mode == V1 reserved low-nibble clock type: 1=base, 2=boost.
        data.mode = mode as u32;
        let status = unsafe {
            sys::api::NvAPI_GPU_GetAllClockFrequencies(self.0, ptr::from_mut(&mut data).cast())
        };
        crate::status_result(sys::Api::NvAPI_GPU_GetAllClockFrequencies, status).map(|_| {
            let core = data
                .domain_frequency_khz(ClockDomain::Graphics.repr() as usize)
                .unwrap_or(0);
            let mem = data
                .domain_frequency_khz(ClockDomain::Memory.repr() as usize)
                .unwrap_or(0);
            (core, mem)
        })
    }

    /// Probe the safe PowerMonitor GetInfo stamp ladder and return a
    /// version-independent descriptor view. Stamps used here: V4 0x418A8
    /// (6312 B), V3 0x30CA8 (3240 B), V1 0x10AA8 (2728 B), header-only V1
    /// 0x10194 (404 B). The driver also accepts V5 0x5C428 (50216 B), but
    /// its header layout is unverified (RE notes put channel_mask at
    /// +0x2C, not +0x10), so this ladder deliberately does not send it.
    /// Echoes the requested stamp as dword0; a mismatch is skipped as
    /// incompatible.
    fn power_monitor_info(&self) -> crate::NvapiResult<crate::power::PowerMonitorInfo> {
        macro_rules! try_info {
            ($ty:ty, $ver:expr) => {{
                let mut info = <$ty>::default();
                let ver = NvVersion::new(size_of::<$ty>(), $ver);
                info.version = ver;
                let status = unsafe {
                    sys::api::NvAPI_GPU_PowerMonitorGetInfo(self.0, ptr::from_mut(&mut info).cast())
                };
                crate::status_result(sys::Api::NvAPI_GPU_PowerMonitorGetInfo, status)
                    .ok()
                    .filter(|_| info.version.data == ver.data)
                    .map(|_| crate::power::PowerMonitorInfo::from(&info))
            }};
        }
        // Newest-first ladder: V4 (6312 B, what modern shipping drivers
        // accept), V3 (3240 B), then legacy V1 2728/404. V5 (0x5C428) is
        // DELIBERATELY absent: the recorded RE evidence says its header
        // layout differs (channel_mask at +0x2C, not +0x10 — see
        // sys::nvid 377896 and the gpu_readonly probe note), so decoding a
        // V5 response with this crate's shared 0x28-header view would
        // misread the mask and descriptor base. Re-add it only after a live
        // probe pins the real V5 header offsets.
        try_info!(power::undocumented::NV_GPU_POWER_MONITOR_GET_INFO_V4, 4)
            .or_else(|| {
                try_info!(
                    power::undocumented::NV_GPU_POWER_MONITOR_GET_INFO_V3_3240,
                    3
                )
            })
            .or_else(|| {
                try_info!(
                    power::undocumented::NV_GPU_POWER_MONITOR_GET_INFO_V1_2728,
                    1
                )
            })
            .or_else(|| try_info!(power::undocumented::NV_GPU_POWER_MONITOR_GET_INFO_V1_404, 1))
            .ok_or(crate::NvapiError::new(
                sys::Api::NvAPI_GPU_PowerMonitorGetInfo,
                sys::Status::NotSupported,
            ))
    }

    /// PowerMonitor GetStatus stamp ladder returning the header-level
    /// snapshot (echoed stamp, channel mask, and the full-GPU total mW at
    /// +8 for non-version-1 stamps). Accepted stamps: 0x52370 (9072 B),
    /// 0x124D8 (9432 B), 0x10F20 (3872 B), 0x1059C (1436 B), V1 0x10188
    /// (392 B). The driver requires the requested mask to be a subset of
    /// GetInfo's channel_mask (0x7f78 on GB10; anything else -> RM
    /// 0x2080A613 status 0x3B). On GB10 the full mask returns 18623/18754 mW
    /// on the 0x52370 stamp (GB10 audit, matching nvidia-smi). Version-1
    /// stamps (0x10188/0x1059C/0x10F20/0x124D8) have no verified header
    /// total (+8 is channel 0's slot on the 8+12*k layouts), so `total_mw`
    /// is `None` for them; per-channel extraction stays on the per-bit V1
    /// path in [`Self::power_rails`].
    pub fn power_monitor_status(
        &self,
    ) -> crate::NvapiResult<crate::power::PowerMonitorStatusSnapshot> {
        trace!("gpu.power_monitor_status()");
        use power::undocumented::NV_GPU_POWER_MONITOR_STATUS_ACCEPTED_STAMPS;
        let info = self.power_monitor_info()?;
        let requested = info.channel_mask;
        let mut last = crate::NvapiError::new(
            sys::Api::NvAPI_GPU_PowerMonitorGetStatus,
            sys::Status::NotSupported,
        );
        for stamp in NV_GPU_POWER_MONITOR_STATUS_ACCEPTED_STAMPS {
            let size = (stamp & 0xFFFF) as usize;
            if size < 16 {
                continue;
            }
            let mut buf = vec![0u8; size];
            buf[0..4].copy_from_slice(&stamp.to_ne_bytes());
            buf[4..8].copy_from_slice(&requested.to_ne_bytes());
            let status = unsafe {
                sys::api::NvAPI_GPU_PowerMonitorGetStatus(self.0, buf.as_mut_ptr().cast())
            };
            match crate::status_result(sys::Api::NvAPI_GPU_PowerMonitorGetStatus, status) {
                Ok(()) => {
                    let echo = read_u32(&buf, 0);
                    let mask = read_u32(&buf, 4);
                    if echo != stamp {
                        trace!("power_monitor_status: stamp {stamp:#x} echoed {echo:#x}");
                        last = crate::NvapiError::new(
                            sys::Api::NvAPI_GPU_PowerMonitorGetStatus,
                            sys::Status::IncompatibleStructVersion,
                        );
                        continue;
                    }
                    // +4 is an output channel bitmap, not a strict echo of the
                    // request: V1/partial calls return a grouped bitmap (e.g.
                    // request 0x2 → 0x2FF on Turing), so only reject bits that
                    // are outside GetInfo's available channel set.
                    if mask & !info.channel_mask != 0 {
                        trace!(
                            "power_monitor_status: mask {mask:#x} outside available {:#x}",
                            info.channel_mask
                        );
                        continue;
                    }
                    // Non-version-1 stamps report the full-GPU total (mW)
                    // at +8 under the full mask. Version-1 stamps do NOT:
                    // their body is the per-channel slot table, so +8 is
                    // channel 0's slot (8 + 12*bit on 0x10188/0x1059C/
                    // 0x10F20; 0x124D8 has no positive header-total evidence
                    // so it fails closed too). On Turing 620.70.10 channel 0
                    // happens to be a board-input rail ("InputTotalBoard2")
                    // whose average looks total-like, but on other hosts it is
                    // a component rail — reporting it as a full-GPU total
                    // misattributes a single channel. Board totals come from
                    // the per-bit fixed-slot path (`power_rails`, declared
                    // total channel); `raw` still carries the V1 bytes for
                    // callers that want to inspect +8 themselves.
                    let total_mw = crate::power::power_monitor_status_total_mw(stamp, &buf);
                    return Ok(crate::power::PowerMonitorStatusSnapshot {
                        stamp,
                        channel_mask: mask,
                        total_mw,
                        raw: buf,
                    });
                }
                Err(e) => {
                    last = e;
                    trace!("power_monitor_status: stamp {stamp:#x} failed: {last}");
                }
            }
        }
        Err(last)
    }

    /// Full-GPU power total (mW) from the newest accepted PowerMonitor
    /// GetStatus stamp (matches nvidia-smi on GB10: 18623/18754 mW).
    pub fn power_monitor_total_mw(&self) -> crate::NvapiResult<Option<u32>> {
        Ok(self.power_monitor_status()?.total_mw)
    }

    /// Per-channel / per-rail power via PowerMonitor v4 GetInfo + v1 GetStatus
    /// (IDs 0xC12EB19E / 0xF40238EF). The descriptor table is fixed-stride
    /// (0x28 + bit × 0x3C) and V1 GetStatus uses fixed 12-byte slots
    /// (0x08 + 12 × bit); each channel carries its own fixed-slot reading.
    /// Gate the call on the GPU supporting PowerMonitor — returns an error
    /// otherwise.
    pub fn power_monitor_v4(&self) -> crate::NvapiResult<crate::power::PowerMonitor> {
        trace!("gpu.power_monitor_v4()");
        let info = self.power_monitor_info()?;

        // GetStatus v1|392: the driver only fills channels whose bits are set
        // in the INPUT channel_mask at +0x04. Default (zero) fills only ch0;
        // pass GetInfo's full mask so every present channel is populated.
        // Newer stamps are exposed separately via `power_monitor_status()`
        // (full-mask total; per-bit V1 remains the per-channel extractor).
        let mut status_buf = [0u8; 392];
        // +0x00 version = (1<<16)|392, +0x04 channel_mask = GetInfo's mask.
        status_buf[0..4].copy_from_slice(&(NvVersion::new(392, 1).data).to_le_bytes());
        let mask = info.channel_mask;
        status_buf[4..8].copy_from_slice(&mask.to_le_bytes());
        let status = unsafe {
            sys::api::NvAPI_GPU_PowerMonitorGetStatus(self.0, status_buf.as_mut_ptr().cast())
        };
        // GetStatus is best-effort (may stub on some driver/GPU combos), but
        // a failed read must not be decoded as "all channels measured 0 mW":
        // pass None so the parser yields descriptors without live values.
        let status_ok =
            crate::status_result(sys::Api::NvAPI_GPU_PowerMonitorGetStatus, status).is_ok();
        Ok(crate::power::power_monitor_from_raw(
            &info,
            status_ok.then_some(status_buf.as_slice()),
        ))
    }

    /// Per-rail power via PowerMonitor GetInfo v4 + GetStatus v1|392 using the
    /// fixed 12-byte per-channel slots (0x08 + 12 × bit). Only the declared
    /// total channel contributes to the board sum; component/aggregate rails
    /// are reported individually. Returns `Ok(PowerRails::default())` if the
    /// GPU/driver doesn't expose PowerMonitor.
    pub fn power_rails(&self) -> crate::NvapiResult<crate::power::PowerRails> {
        trace!("gpu.power_rails()");
        // GetInfo stamp ladder (V4 -> V3 -> V1_2728 -> V1_404; V5 excluded
        // as unverified layout) for the descriptor table + channel_mask. The
        // descriptors tell us each channel's pwr_rail identity — we label
        // each reading by that, NOT by a hardcoded GetStatus offset (offsets
        // are channel-order-dependent and differ per GPU).
        let info = self.power_monitor_info()?;

        // channel_bit -> (pwr_rail, channel_type) from the fixed descriptors.
        let rail_map = crate::power::descriptor_rail_map(&info);

        // V1 GetStatus (392 B) is an 8-byte header + 32 fixed 12-byte channel
        // slots at 0x08 + 12*bit. Per-bit requests isolate each channel's
        // slot (some drivers also return grouped baseline slots, but the
        // requested bit's own slot is always at its fixed offset). Cheap:
        // one sub-ms RM escape per channel, ≤32 calls.
        let bits: Vec<u32> = rail_map.iter().map(|(b, _, _)| *b).collect();
        let mut per_bit_status: Vec<(u32, Vec<u8>)> = Vec::new();
        for &bit in &bits {
            let mut status_buf = [0u8; 392];
            status_buf[0..4].copy_from_slice(&(NvVersion::new(392, 1).data).to_le_bytes());
            status_buf[4..8].copy_from_slice(&(1u32 << bit).to_le_bytes());
            let status = unsafe {
                sys::api::NvAPI_GPU_PowerMonitorGetStatus(self.0, status_buf.as_mut_ptr().cast())
            };
            if crate::status_result(sys::Api::NvAPI_GPU_PowerMonitorGetStatus, status).is_ok() {
                per_bit_status.push((bit, status_buf.to_vec()));
            } else {
                per_bit_status.push((bit, Vec::new())); // rail present but unreadable
            }
        }
        Ok(crate::power::decode_power_rails_fixed(
            &info,
            &per_bit_status,
        ))
    }

    /// Per-rail power plus the full-GPU total from the newest accepted
    /// PowerMonitor GetStatus stamp (nvidia-smi cross-check: 18623/18754 mW
    /// on GB10). Ambiguous rails carry `pwr_mw == 0` (see `Confidence`), so
    /// summing `contributes_to_total()` readings stays consistent with the
    /// reported total.
    pub fn power_rails_with_total(
        &self,
    ) -> crate::NvapiResult<(crate::power::PowerRails, Option<u32>)> {
        let rails = self.power_rails()?;
        let total = self.power_monitor_status().ok().and_then(|s| s.total_mw);
        Ok((rails, total))
    }

    pub fn current_pstate(&self) -> crate::Result<PState> {
        trace!("gpu.current_pstate()");

        unsafe { nvcall!(NvAPI_GPU_GetCurrentPstate@get(self.0) => try) }
    }

    pub fn pstates(&self) -> crate::Result<PStates> {
        trace!("gpu.pstates()");
        // Version cascade for old drivers / old GPUs. The default alias is
        // V2 stamped version 3 (7416 bytes, magic `0x31CF8`) — the variant
        // EVGA Precision X1 drives and the one the R610.74 driver accepts and
        // fills (live-verified RTX 4060 Laptop: 5 pstates x 3 clock domains,
        // 456-byte pstate records). Older drivers reject newer magics, so
        // retry V2(2) (7416B, `0x21CF8`) and V1(1) (7316B, `0x11C94`) before
        // giving up on the whole Pstates20 family and dropping to the legacy
        // pre-pstates20 API (deprecated since R304, Kepler/Maxwell era).
        macro_rules! try_pstates20 {
            ($ty:ty, $ver:expr) => {{
                let mut raw = unsafe { std::mem::zeroed::<$ty>() };
                raw.version = NvVersion::new(size_of::<$ty>(), $ver);
                let status = unsafe {
                    sys::api::NvAPI_GPU_GetPstates20(self.0, ptr::from_mut(&mut raw).cast())
                };
                if crate::status_result(sys::Api::NvAPI_GPU_GetPstates20, status).is_ok() {
                    match raw.convert_raw() {
                        Ok(p) => Some(p),
                        // A conversion failure on driver-validated data is
                        // unexpected; treat like a version miss and let the
                        // next arm (or legacy) take over.
                        Err(_) => None,
                    }
                } else {
                    None
                }
            }};
        }
        if let Some(p) = try_pstates20!(pstate::NV_GPU_PERF_PSTATES20_INFO_V2, 3)
            .or_else(|| try_pstates20!(pstate::NV_GPU_PERF_PSTATES20_INFO_V2, 2))
        {
            return Ok(p);
        }
        // V1 (7316B) has no over-voltage array; build the view manually.
        {
            let mut raw = unsafe { std::mem::zeroed::<pstate::NV_GPU_PERF_PSTATES20_INFO_V1>() };
            raw.version = NvVersion::new(size_of::<pstate::NV_GPU_PERF_PSTATES20_INFO_V1>(), 1);
            let status =
                unsafe { sys::api::NvAPI_GPU_GetPstates20(self.0, ptr::from_mut(&mut raw).cast()) };
            if crate::status_result(sys::Api::NvAPI_GPU_GetPstates20, status).is_ok() {
                return Ok(PStates {
                    editable: raw.bIsEditable.get(),
                    pstates: counted(&*raw.pstates, raw.numPstates as usize)
                        .iter()
                        .map(|ps| {
                            crate::PStateSettings::from_raw(
                                ps,
                                raw.numClocks.try_into().unwrap(),
                                raw.numBaseVoltages.try_into().unwrap(),
                            )
                        })
                        .collect::<Result<_, _>>()?,
                    overvolt: Vec::new(),
                });
            }
        }
        trace!("gpu.pstates(): Pstates20 not available, falling back to legacy PstatesInfo");
        self.legacy_pstates()
    }

    pub fn legacy_pstates(&self) -> crate::Result<PStates> {
        trace!("gpu.legacy_pstates()");
        use crate::types::RawConversion;
        // GetPstatesInfoEx (0x843C0256) accepted stamps, IDA-verified across
        // 391.35/538.78/560.94/582.41/610.88 and Windows 621.40: the 9364-byte
        // layout stamped ver2/3 (0x22494/0x32494) plus a 6288-byte ver1
        // (0x11890). The stamp 0x12494 belongs to GetPstates/GetPstatesEx and
        // is rejected (-9) by GetPstatesInfo/GetPstatesInfoEx.
        // The Default alias is V2 stamped 3 (0x32494) — rejected with -9 on
        // R391 drivers (GT730 class), so retry the same layout stamped 2.
        let call = |ver: u16| -> crate::NvapiResult<pstate::NV_GPU_PERF_PSTATES_INFO> {
            let mut raw = pstate::NV_GPU_PERF_PSTATES_INFO {
                version: NvVersion::new(size_of::<pstate::NV_GPU_PERF_PSTATES_INFO>(), ver),
                ..Default::default()
            };
            // Linux handler 0x1c200 expects (h, pInfo*, flags): pointer in
            // x1, flags in w2. The old (h, flags, pInfo) order returned -5.
            let status = unsafe { sys::api::NvAPI_GPU_GetPstatesInfoEx(self.0, &mut raw, 0u32) };
            crate::status_result(sys::Api::NvAPI_GPU_GetPstatesInfoEx, status).map(|_| raw)
        };
        let data = match call(3) {
            Ok(raw) => raw,
            Err(crate::NvapiError {
                status: Status::IncompatibleStructVersion,
                ..
            }) => {
                trace!(
                    "gpu.legacy_pstates(): 0x32494 rejected (-9), retrying the same layout stamped ver2 (R391 accepts 0x22494)"
                );
                call(2).map_err(crate::Error::from)?
            }
            Err(e) => return Err(e.into()),
        };
        data.convert_raw().map_err(Into::into)
    }

    /// NOTE on units (ccminer cross-ref, nvml.cpp:1467 "gpu delta value
    /// seems to be x2, not the memory"): the boost-TABLE path
    /// (`set_vfp_table` on 0x23F1B133) stores GPU deltas in Kilohertz2
    /// (×2, /2000 = MHz) while MEMORY deltas are plain kHz (/1000 = MHz).
    /// This SetPstates20 path takes plain kHz for both domains (ccminer
    /// writes `freqDelta_kHz.value = delta` then logs `delta/1000`).
    ///
    /// 616.92 Blackwell audit cross-check: the driver also accepts a MINIMAL
    /// V1 request (magic 0x11C94, 7316 B) carrying only P0 + the chosen
    /// domains with all reserved fields zero — the same minimal-build
    /// pattern as this wrapper (audit §4.2). The GET-side V2/V1 cascade in
    /// [`Gpu::pstates`] needs no change.
    pub fn set_pstates<I: IntoIterator<Item = (PState, ClockDomain, KilohertzDelta)>>(
        &self,
        deltas: I,
    ) -> crate::NvapiResult<()> {
        trace!("gpu.set_pstates()");

        let mut info = pstate::NV_GPU_PERF_PSTATES20_INFO::default();

        let mut map: BTreeMap<PState, (usize, usize)> = Default::default();
        for (pstate, clock, delta) in deltas {
            trace!("gpu.set_pstate({:?}, {:?}, {:?})", pstate, clock, delta);
            let pstates = map.len();
            let map = map.entry(pstate).or_insert((pstates, 0));
            let entry = &mut info.pstates[map.0];
            entry.pstateId = pstate.value();
            let entry = &mut entry.clocks[map.1];
            entry.domainId = clock.value();
            entry.freqDelta_kHz.value = delta.0;
            map.1 += 1;
        }
        info.numPstates = map.len() as _;
        info.numClocks = map.iter().map(|v| v.1.1).max().unwrap_or(0) as _;

        // Write stamp ladder: default V2(3) 0x31CF8 -> V2(2) 0x21CF8 ->
        // V1(1) 0x11C94, mirroring the GET ladder. Retry only on
        // IncompatibleStructVersion (-9); any other status is final.
        let mut last_status = 0;
        for ver in [3u16, 2] {
            info.version = NvVersion::new(size_of::<pstate::NV_GPU_PERF_PSTATES20_INFO>(), ver);
            let st =
                unsafe { sys::api::NvAPI_GPU_SetPstates20(self.0, ptr::from_ref(&info).cast()) };
            match crate::status_result(sys::Api::NvAPI_GPU_SetPstates20, st) {
                Ok(()) => return Ok(()),
                Err(e) if e.status == Status::IncompatibleStructVersion => {
                    trace!("gpu.set_pstates(): stamp ver{ver} rejected (-9), trying older tier");
                    last_status = e.status.raw();
                }
                Err(e) => return Err(e),
            }
        }
        // V1 (7316 B, 0x11C94) has no over-voltage array; same pstate and
        // clock records. Build from the prepared V2 fields.
        let mut v1 = unsafe { std::mem::zeroed::<pstate::NV_GPU_PERF_PSTATES20_INFO_V1>() };
        v1.version = NvVersion::new(size_of::<pstate::NV_GPU_PERF_PSTATES20_INFO_V1>(), 1);
        v1.bIsEditable = info.bIsEditable;
        v1.numPstates = info.numPstates;
        v1.numClocks = info.numClocks;
        v1.numBaseVoltages = info.numBaseVoltages;
        for (dst, src) in v1.pstates.iter_mut().zip(info.pstates.iter()) {
            *dst = *src;
        }
        let st = unsafe { sys::api::NvAPI_GPU_SetPstates20(self.0, ptr::from_ref(&v1).cast()) };
        crate::status_result(sys::Api::NvAPI_GPU_SetPstates20, st).map_err(|e| {
            if e.status == Status::IncompatibleStructVersion && last_status != 0 {
                crate::NvapiError::new(
                    sys::Api::NvAPI_GPU_SetPstates20,
                    Status::IncompatibleStructVersion,
                )
            } else {
                e
            }
        })
    }

    /// `enable`: 1 unlocks overclocked-pstate range (50-series: extended memory OC
    /// range — call before `set_pstates20` to exceed the stock VBIOS clamp), 0 restores.
    pub fn enable_overclocked_pstates(&self, enable: bool) -> crate::NvapiResult<()> {
        trace!("gpu.enable_overclocked_pstates({enable})");
        unsafe { nvcall!(NvAPI_GPU_EnableOverclockedPstates(self.0, enable as u32)) }
    }

    /// Set the global over-voltage offset via the PSTATES20 V2 `voltages[]`
    /// OV array (numVoltages@+7316 / voltages[0].voltDelta_uV@+7332 on the
    /// 7416B V2 struct) — the path HYDRA 2.2B PRO drives as its
    /// "NvApiSetOverVoltageOffset" export. Distinct from per-pstate
    /// baseVoltage deltas: a single core-domain OV offset on a zeroed struct.
    pub fn set_overvolt(&self, delta: crate::types::MicrovoltsDelta) -> crate::NvapiResult<()> {
        trace!("gpu.set_overvolt({delta:?})");
        let mut info = pstate::NV_GPU_PERF_PSTATES20_INFO {
            numVoltages: 1,
            ..Default::default()
        };
        info.voltages[0].domainId = pstate::VoltageInfoDomain::Core.into();
        info.voltages[0].voltDelta_uV.value = delta.0;
        unsafe { nvcall!(NvAPI_GPU_SetPstates20(self.0, &info)) }
    }

    pub fn enable_dynamic_pstates(&self, enable: u32) -> crate::NvapiResult<()> {
        trace!("gpu.enable_dynamic_pstates(enable={})", enable);
        unsafe { nvcall!(NvAPI_GPU_EnableDynamicPstates(self.0, enable)) }
    }

    pub fn dynamic_pstates_info(&self) -> crate::Result<Utilizations> {
        trace!("gpu.dynamic_pstates_info()");

        unsafe { nvcall!(NvAPI_GPU_GetDynamicPstatesInfoEx@get(self.0) => raw) }
    }

    /// Private and deprecated, use `dynamic_pstates_info()` instead.
    pub fn usages(
        &self,
    ) -> crate::Result<<clock::undocumented::NV_USAGES_INFO as RawConversion>::Target> {
        trace!("gpu.usages()");

        unsafe { nvcall!(NvAPI_GPU_GetUsages@get(self.0) => raw) }
    }

    pub fn vfp_mask(
        &self,
    ) -> crate::Result<
        <clock::undocumented::NV_GPU_CLOCK_CLIENT_CLK_VF_POINTS_INFO as RawConversion>::Target,
    > {
        trace!("gpu.vfp_mask()");

        unsafe { nvcall!(NvAPI_GPU_ClockClientClkVfPointsGetInfo@get(self.0) => raw) }
    }

    pub fn vfp_info(&self) -> crate::Result<VfpInfo> {
        Ok(VfpInfo {
            domains: self.vfp_ranges()?,
            mask: self.vfp_mask()?,
        })
    }

    pub(crate) fn vfp_table_raw(
        &self,
        info: &VfpInfo,
    ) -> crate::Result<clock::undocumented::NV_GPU_CLOCK_CLIENT_CLK_VF_POINTS_CONTROL> {
        trace!("gpu.vfp_table({:?})", info);
        let data = clock::undocumented::NV_GPU_CLOCK_CLIENT_CLK_VF_POINTS_CONTROL {
            mask: info.mask.mask,
            ..Default::default()
        };

        let v2 =
            unsafe { nvcall!(NvAPI_GPU_ClockClientClkVfPointsGetControl@get{data}(self.0) => err) };
        if v2.is_ok() {
            return v2;
        }
        // V1 magic fallback (0x12420, ver1/9248B): the 621.40
        // GetControl/SetControl gate ((stamp-0x12420)&0xFFFEFFFF)==0 accepts
        // EXACTLY {0x12420, 0x22420}; 0x12421/0x22421 are rejected -9.
        // AmpereOC and HYDRA both send ver1. Same layout, only the version
        // stamp differs.
        let mut v1 = unsafe {
            std::mem::zeroed::<clock::undocumented::NV_GPU_CLOCK_CLIENT_CLK_VF_POINTS_CONTROL>()
        };
        use crate::sys::nvapi::VersionedStructField;
        *v1.nvapi_version_mut() = NvVersion::with_version(1 << 16 | 9248);
        v1.mask = info.mask.mask;
        unsafe { nvcall!(NvAPI_GPU_ClockClientClkVfPointsGetControl@get{v1}(self.0) => err) }
    }

    pub fn vfp_table(&self, info: &VfpInfo) -> crate::Result<crate::clock::ClockTable> {
        self.vfp_table_raw(info)
            .and_then(|raw| crate::clock::ClockTable::from_raw(&raw, info))
    }

    pub fn set_vfp_table<
        I: Iterator<Item = (usize, Kilohertz2Delta)>,
        M: Iterator<Item = (usize, Kilohertz2Delta)>,
    >(
        &self,
        info: &VfpInfo,
        clocks: I,
        _memory: M,
    ) -> crate::Result<()> {
        trace!("gpu.set_vfp_table({:?})", info);
        let updates: Vec<(usize, Kilohertz2Delta)> = clocks.collect();
        const MAX_PUBLIC_VFP_POINTS: usize = 255;
        // Validate every requested point BEFORE touching the driver:
        //  * index < 255 (the points[255] array — the old code panicked on
        //    index >= 255),
        //  * present in the GetInfo mask,
        //  * type == Prog. Fixed/Dyn public points are read-only on observed
        //    parts (GB10 reports all 127 points Fixed); reject rather than
        //    emit a fake-OK write.
        if !updates.is_empty() {
            let curve = self.vfp_curve(info)?;
            let mut types: BTreeMap<usize, crate::clock::VfPointType> = BTreeMap::new();
            for entries in curve.points.values() {
                for (idx, entry) in entries {
                    types.insert(*idx, entry.point_type);
                }
            }
            for &(i, _) in &updates {
                let present = i < MAX_PUBLIC_VFP_POINTS && info.mask.mask.get_bit(i);
                let ty = types.get(&i).copied();
                if !present || ty != Some(crate::clock::VfPointType::Prog) {
                    trace!(
                        "gpu.set_vfp_table: rejecting point {i}: present={present}, type={ty:?}"
                    );
                    return Err(crate::Error::Nvapi(crate::NvapiError::new(
                        sys::Api::NvAPI_GPU_ClockClientClkVfPointsSetControl,
                        if !present {
                            Status::InvalidArgument
                        } else {
                            Status::NotSupported
                        },
                    )));
                }
            }
        }
        let mut snapshot = self.vfp_table_raw(info)?;
        snapshot.mask = info.mask.mask;
        let handle = self.0;
        apply_vfp_table_checked(
            &snapshot,
            &updates,
            |table| {
                unsafe { nvcall!(NvAPI_GPU_ClockClientClkVfPointsSetControl(handle, table)) }
                    .map_err(crate::Error::from)
            },
            || self.vfp_table_raw(info),
        )
    }

    pub fn vfp_ranges(
        &self,
    ) -> crate::Result<
        <clock::undocumented::NV_GPU_CLOCK_CLIENT_CLK_DOMAINS_INFO as RawConversion>::Target,
    > {
        self.vfp_ranges_with_source().map(|(info, _derived)| info)
    }

    /// `vfp_ranges()` plus provenance: `.1 == true` means the driver's public
    /// ClkDomainsGetInfo returned zero-width ranges (GB10/620 SoC), so the
    /// ranges were derived from the public VFP curve after the private
    /// ClkDomainsGetInfo probe was consulted. Callers can label that clearly.
    pub fn vfp_ranges_with_source(
        &self,
    ) -> crate::Result<(
        <clock::undocumented::NV_GPU_CLOCK_CLIENT_CLK_DOMAINS_INFO as RawConversion>::Target,
        bool,
    )> {
        trace!("gpu.vfp_ranges_with_source()");

        // Public ClkDomainsGetInfo: the shim accepts EXACTLY the V1 stamp
        // 0x10928 (2344 B). The private 0x57B5A5DF family is distinct.
        let public_res: crate::Result<ClockDomainInfo> =
            unsafe { nvcall!(NvAPI_GPU_ClockClientClkDomainsGetInfo@get(self.0) => raw) };
        let public = public_res?;
        let has_real_range = public
            .domains
            .iter()
            .any(|d| d.range.max.0 != 0 || d.range.min.0 != 0);
        if has_real_range {
            return Ok((public, false));
        }

        let mut domains = public.domains;

        // Fallback probe: on GB10/620 the public RM path returns the Graphics
        // domain with rangeMax/Min 0. Query the private ClkDomainsGetInfo
        // family and decode the modeled capacity tiers so domain/route data is
        // still consulted before any curve-derived fallback.
        match self.clk_domains_info_private_raw() {
            Ok(Some((stamp, buf))) => match decode_private_clk_domains_info(stamp, &buf) {
                Some(decoded) => {
                    trace!(
                        "vfp_ranges: private ClkDomainsGetInfo stamp {stamp:#x} decoded mask {:#x} ({} records)",
                        decoded.mask,
                        decoded.records.len()
                    );
                    if domains.is_empty() {
                        for rec in &decoded.records {
                            let Ok(domain) = ClockDomain::try_from(rec.route_id as i32) else {
                                continue;
                            };
                            domains.push(crate::clock::ClockRange {
                                domain,
                                range: crate::types::Range {
                                    min: Kilohertz2Delta(0),
                                    max: Kilohertz2Delta(0),
                                },
                                vfp_index: crate::types::Range { min: 0, max: 254 },
                            });
                        }
                    }
                }
                None => trace!(
                    "vfp_ranges: private ClkDomainsGetInfo stamp {stamp:#x} layout unmodeled/invalid"
                ),
            },
            Ok(None) => trace!("vfp_ranges: private ClkDomainsGetInfo rejected all tiers"),
            Err(e) => trace!("vfp_ranges: private ClkDomainsGetInfo probe failed: {e}"),
        }

        if domains.is_empty() {
            return Ok((ClockDomainInfo { domains }, false));
        }
        let derived = self.derive_vfp_ranges_from_curve(&mut domains);
        Ok((ClockDomainInfo { domains }, derived))
    }

    /// When ClkDomainsGetInfo reports zero-width ranges, derive a usable
    /// per-domain frequency span from the public VFP curve. This is explicitly
    /// flagged by the caller as `derived_from_vfp` (never presented as the
    /// driver's own delta range). Malformed public-VFP placeholder points
    /// (e.g. Hopper 580 memory slots 127/128 with ~11.8 V voltage) stay raw
    /// in the curve/table but are excluded from the derived spans.
    fn derive_vfp_ranges_from_curve(&self, domains: &mut [crate::clock::ClockRange]) -> bool {
        let Ok(mask) = self.vfp_mask() else {
            return false;
        };
        let provisional = VfpInfo {
            domains: ClockDomainInfo {
                domains: domains.to_vec(),
            },
            mask,
        };
        let Ok(curve) = self.vfp_curve(&provisional) else {
            return false;
        };
        Self::derive_vfp_ranges_from_points(&curve.points, domains)
    }

    fn derive_vfp_ranges_from_points(
        points: &BTreeMap<ClockDomain, Vec<(usize, crate::clock::VfpEntry<crate::Kilohertz>)>>,
        domains: &mut [crate::clock::ClockRange],
    ) -> bool {
        let mut any = false;
        for d in domains {
            let Some(entries) = points.get(&d.domain) else {
                continue;
            };
            let mut min_khz = u32::MAX;
            let mut max_khz = 0u32;
            for (_, e) in entries {
                if crate::clock::vfp_entry_voltage_malformed(e) {
                    continue;
                }
                for f in [
                    e.current.frequency.0,
                    e.default.frequency.0,
                    e.overclocked.frequency.0,
                ] {
                    if f != 0 {
                        min_khz = min_khz.min(f);
                        max_khz = max_khz.max(f);
                    }
                }
            }
            if max_khz > 0 && min_khz <= max_khz {
                // ClockRange stores Kilohertz2Delta; *2 round-trips to kHz
                // in the public KilohertzDelta view.
                d.range = crate::types::Range {
                    min: Kilohertz2Delta((min_khz as i32).saturating_mul(2)),
                    max: Kilohertz2Delta((max_khz as i32).saturating_mul(2)),
                };
                any = true;
            }
        }
        any
    }

    /// Private ClkDomainsGetInfo (0x57B5A5DF) probe across the accepted
    /// stamp ladder {0x109D8, 0x21624, 0x34128, 0x486AC, 0x506AC, 0x70700}.
    /// The four modeled capacity tiers are decoded by
    /// `decode_private_clk_domains_info`; the two hidden tiers
    /// (0x506AC/0x70700) are returned raw with their accepted stamp and must
    /// not be field-decoded until a layout is pinned. Returns `Ok(None)` when
    /// all tiers answer IncompatibleStructVersion; other errors propagate.
    ///
    /// Each tier gets its own safe caller-buffer capacity (see
    /// [`clk_domains_info_private_tier_buf_len`]): the hidden 0x506AC/0x70700
    /// stamps declare a small low-16 size field but the shim handler writes
    /// bit-indexed 0x830-byte records (copy-out reaches ~0x106AC; the 0x70700
    /// direct-write type-0x10 tail can reach 0x1079C), so allocating
    /// `max(stamp & 0xFFFF)` would be a buffer overflow on a full mask.
    pub fn clk_domains_info_private_raw(&self) -> crate::Result<Option<(u32, Vec<u8>)>> {
        trace!("gpu.clk_domains_info_private_raw()");
        use clock::undocumented::CLK_DOMAINS_INFO_PRIVATE_ACCEPTED_STAMPS;
        let mut last = Status::IncompatibleStructVersion;
        for stamp in CLK_DOMAINS_INFO_PRIVATE_ACCEPTED_STAMPS {
            let Some(buf_len) = clk_domains_info_private_tier_buf_len(stamp) else {
                trace!(
                    "clk_domains_info_private_raw: no safe buffer geometry for stamp {stamp:#x}; skipping"
                );
                continue;
            };
            let mut buf = vec![0u8; buf_len];
            buf[..4].copy_from_slice(&stamp.to_ne_bytes());
            let st = unsafe {
                sys::api::NvAPI_GPU_ClockClkDomainsGetInfo(self.0, buf.as_mut_ptr().cast())
            };
            match crate::status_result(sys::Api::NvAPI_GPU_ClockClkDomainsGetInfo, st) {
                Ok(()) => {
                    let echo = read_u32(&buf, 0);
                    if echo == stamp {
                        return Ok(Some((stamp, buf)));
                    }
                    trace!("clk_domains_info_private_raw: stamp {stamp:#x} echoed {echo:#x}");
                    last = Status::IncompatibleStructVersion;
                }
                Err(e) if e.status == Status::IncompatibleStructVersion => {
                    last = e.status;
                }
                Err(e) => return Err(e.into()),
            }
        }
        trace!("gpu.clk_domains_info_private_raw(): all tiers rejected ({last:?})");
        Ok(None)
    }

    /// Seed + GET the PerfClientLimits status table with the V2 0x2030C ->
    /// V1 0x1030C stamp ladder. Both rungs are 780 B with identical 24-byte
    /// entries and echo their stamp; V3 0x3030C is rejected (-9). Retry only
    /// on IncompatibleStructVersion (or an echo mismatch), validating the
    /// echoed stamp dword before accepting the table.
    fn perf_client_limits_get_seeded(
        &self,
        seed: &clock::undocumented::NV_GPU_PERF_CLIENT_LIMITS,
    ) -> crate::NvapiResult<clock::undocumented::NV_GPU_PERF_CLIENT_LIMITS> {
        use clock::undocumented::{
            NV_GPU_PERF_CLIENT_LIMITS_V1_MAGIC, NV_GPU_PERF_CLIENT_LIMITS_V2_MAGIC,
        };
        let mut last = crate::NvapiError::new(
            sys::Api::NvAPI_GPU_PerfClientLimitsGetStatus,
            crate::Status::IncompatibleStructVersion,
        );
        for stamp in [
            NV_GPU_PERF_CLIENT_LIMITS_V2_MAGIC,
            NV_GPU_PERF_CLIENT_LIMITS_V1_MAGIC,
        ] {
            let mut data = *seed;
            data.version = NvVersion { data: stamp };
            let st = unsafe {
                sys::api::NvAPI_GPU_PerfClientLimitsGetStatus(
                    self.0,
                    ptr::from_mut(&mut data).cast(),
                )
            };
            match crate::status_result(sys::Api::NvAPI_GPU_PerfClientLimitsGetStatus, st) {
                Ok(()) => {
                    if data.version.data == stamp {
                        return Ok(data);
                    }
                    trace!(
                        "perf_client_limits_get_seeded: stamp {stamp:#x} echoed {:#x}",
                        data.version.data
                    );
                    last = crate::NvapiError::new(
                        sys::Api::NvAPI_GPU_PerfClientLimitsGetStatus,
                        crate::Status::IncompatibleStructVersion,
                    );
                }
                Err(e) if e.status == crate::Status::IncompatibleStructVersion => {
                    trace!(
                        "perf_client_limits_get_seeded: stamp {stamp:#x} rejected (-9); trying V1"
                    );
                    last = e;
                }
                Err(e) => return Err(e),
            }
        }
        Err(last)
    }

    /// SET the PerfClientLimits table, retrying the V1 0x1030C stamp on -9.
    fn perf_client_limits_set(
        &self,
        data: &clock::undocumented::NV_GPU_PERF_CLIENT_LIMITS,
    ) -> crate::NvapiResult<()> {
        use clock::undocumented::{
            NV_GPU_PERF_CLIENT_LIMITS_V1_MAGIC, NV_GPU_PERF_CLIENT_LIMITS_V2_MAGIC,
        };
        let mut last = crate::NvapiError::new(
            sys::Api::NvAPI_GPU_PerfClientLimitsSetStatus,
            crate::Status::IncompatibleStructVersion,
        );
        for stamp in [
            NV_GPU_PERF_CLIENT_LIMITS_V2_MAGIC,
            NV_GPU_PERF_CLIENT_LIMITS_V1_MAGIC,
        ] {
            let mut req = *data;
            req.version = NvVersion { data: stamp };
            let st = unsafe {
                sys::api::NvAPI_GPU_PerfClientLimitsSetStatus(self.0, ptr::from_ref(&req).cast())
            };
            match crate::status_result(sys::Api::NvAPI_GPU_PerfClientLimitsSetStatus, st) {
                Ok(()) => return Ok(()),
                Err(e) if e.status == crate::Status::IncompatibleStructVersion => {
                    trace!("perf_client_limits_set: stamp {stamp:#x} rejected (-9); trying V1");
                    last = e;
                }
                Err(e) => return Err(e),
            }
        }
        Err(last)
    }

    pub fn vfp_locks<I: IntoIterator<Item = crate::clock::PerfLimitId>>(
        &self,
        limits: I,
    ) -> crate::Result<<clock::undocumented::NV_GPU_PERF_CLIENT_LIMITS as RawConversion>::Target>
    {
        trace!("gpu.vfp_locks()");
        let mut seed = clock::undocumented::NV_GPU_PERF_CLIENT_LIMITS::default();
        for (limit, entry) in limits.into_iter().zip(&mut seed.entries) {
            entry.id = limit.into();
            seed.count += 1;
        }
        let status = self.perf_client_limits_get_seeded(&seed)?;
        status.convert_raw().map_err(Into::into)
    }

    pub fn set_vfp_locks<I: IntoIterator<Item = crate::clock::ClockLockEntry>>(
        &self,
        values: I,
    ) -> crate::NvapiResult<()> {
        trace!("gpu.set_vfp_locks()");
        use clock::undocumented::ClockLockMode;

        let mut data = clock::undocumented::NV_GPU_PERF_CLIENT_LIMITS::default();
        for (lock, entry) in values.into_iter().zip(&mut data.entries) {
            trace!("gpu.set_vfp_lock({:?})", lock);
            data.count += 1;
            entry.id = lock.limit.into();
            // PstateSelect pins carry their target in `select_pstate`
            // (`lock_value` is None for pins — the pin is not a freq/volt
            // value); the manual modes keep deriving from `lock_value`.
            let (mode, value) = if lock.mode == ClockLockMode::PstateSelect {
                (
                    ClockLockMode::PstateSelect.value(),
                    lock.select_pstate.map(u32::from).unwrap_or(0),
                )
            } else {
                match lock.lock_value {
                    Some(crate::clock::ClockLockValue::Frequency(v)) => {
                        (ClockLockMode::ManualFrequency.value(), v.0)
                    }
                    Some(crate::clock::ClockLockValue::Voltage(v)) => {
                        (ClockLockMode::ManualVoltage.value(), v.0)
                    }
                    None => (ClockLockMode::None.value(), 0),
                }
            };
            entry.mode = mode;
            entry.value = value;
            entry.clock_id = lock.clock.into();
        }

        self.perf_client_limits_set(&data)
    }

    pub fn vfp_curve(&self, info: &VfpInfo) -> crate::Result<crate::clock::VfpCurve> {
        trace!("gpu.vfp_curve({:?})", info);
        let data = power::undocumented::NV_GPU_CLOCK_CLIENT_CLK_VF_POINTS_STATUS {
            mask: info.mask.mask,
            ..Default::default()
        };

        unsafe {
            let v3_result =
                nvcall!(NvAPI_GPU_ClockClientClkVfPointsGetStatus@get{data}(self.0) => err)
                    .and_then(|raw| crate::clock::VfpCurve::from_raw(&raw, info));
            if v3_result.is_ok() {
                return v3_result;
            }

            use crate::sys::nvapi::VersionedStructField;
            let mut data_v1 = std::mem::zeroed::<
                power::undocumented::NV_GPU_CLOCK_CLIENT_CLK_VF_POINTS_STATUS_V1,
            >();
            // 621.40 handler 0x18020ADA0 accepts EXACTLY the three stamps
            // {0x11C28, 0x21C28, 0x35B0C}, calls the ClkDomains/public-clock
            // helpers (0x180209490 / 0x18015ED60) first, then issues RM GET
            // 0x2080902B under escape 0x07000049.
            // Historical 391.35 note (live-verified on deployed 391.35):
            // that driver's gate `(stamp-0x11C28)&0xFFFEFFFF==0` admitted
            // {0x11C28 ver1, 0x21C28 ver2} (both 7208B, identical 0x1C28
            // layout) and used RM escape 0x0700004A, which 391.35/Kepler-
            // Fermi nvlddmkm did not implement (handler failure, all-zero
            // mask → "no points" regardless of stamp; same root cause as
            // GetAllClockFrequencies escape 0x07000002).
            // V1/V2 share the 0x1C28 layout (nvversion! STATUS_V1(1)/(2) both
            // = 0x1c28); ver2 is kept as the documented newer default.
            *data_v1.nvapi_version_mut() = NvVersion::with_struct::<
                power::undocumented::NV_GPU_CLOCK_CLIENT_CLK_VF_POINTS_STATUS_V1,
            >(2);
            data_v1.mask = info.mask.mask;
            let status = sys::api::NvAPI_GPU_ClockClientClkVfPointsGetStatus(
                self.0,
                ptr::from_mut(&mut data_v1).cast(),
            );
            crate::status_result(sys::Api::NvAPI_GPU_ClockClientClkVfPointsGetStatus, status)
                .map_err(Into::into)
                .and_then(|_| crate::clock::VfpCurve::from_raw_v1(&data_v1, info))
        }
    }

    /// Best-effort public VFP curve read used only to cross-check/derive
    /// private Blackwell sparse defaults (never fatal — None when the public
    /// family is absent or fails).
    fn public_vfp_curve_for_defaults(&self) -> Option<crate::clock::VfpCurve> {
        let info = self.vfp_info().ok()?;
        self.vfp_curve(&info).ok()
    }

    pub fn core_voltage(
        &self,
    ) -> crate::Result<
        <power::undocumented::NV_GPU_CLIENT_VOLT_RAILS_STATUS as RawConversion>::Target,
    > {
        trace!("gpu.core_voltage()");

        unsafe { nvcall!(NvAPI_GPU_ClientVoltRailsGetStatus@get(self.0) => raw) }
    }

    /// Legacy "volt boost" percent (ClientVoltRails control 0x9DF23CA1, 40B
    /// / 0x10028). SEMANTICS (2026-11-14, 5060 Ti / 621.01 live A/B —
    /// previously unknown): maps the rail TARGET wall along
    /// `ceiling = StandardMax + (BoostMax − StandardMax) · percent/100`;
    /// 100 % pinned the target wall at the VBIOS wall (1020 mV) and current
    /// followed. The driver echoes the percent in the melonVolt 2760B
    /// CONTROL object at buffer offset +8. This is the CONSUMED voltage
    /// lane on Blackwell/621 — the melonVolt payload-offset writes are
    /// accepted-but-dropped there (see `set_volt_rail_slot`).
    pub fn core_voltage_boost(
        &self,
    ) -> crate::Result<
        <power::undocumented::NV_GPU_CLIENT_VOLT_RAILS_CONTROL as RawConversion>::Target,
    > {
        trace!("gpu.core_voltage_boost()");

        unsafe { nvcall!(NvAPI_GPU_ClientVoltRailsGetControl@get(self.0) => raw) }
    }

    /// Set the legacy volt boost percent — see [`Self::core_voltage_boost`]
    /// for the wall-mapping semantics (`StandardMax + (BoostMax −
    /// StandardMax) · percent/100`). The only live NVAPI wall-raising lane
    /// on RTX 5060 Ti / 621.01 (mVolt+ "Write Voltage Boost percentage"
    /// uses the same 40B/0x10028 shape).
    pub fn set_core_voltage_boost(&self, value: Percentage) -> crate::NvapiResult<()> {
        self.set_core_voltage_boost_checked(value)
            .map_err(|e| match e {
                crate::Error::Nvapi(ne) => ne,
                other => {
                    warn!("set_core_voltage_boost: {other}");
                    crate::NvapiError::new(
                        sys::Api::NvAPI_GPU_ClientVoltRailsSetControl,
                        Status::Error,
                    )
                }
            })
    }

    /// Checked ClientVoltRails boost write (F13):
    ///  * reject percent > 100 BEFORE constructing the struct (the public
    ///    `Percentage` tuple lets CLI callers bypass `from_raw`);
    ///  * capture the previous value, SET, then read back and verify the
    ///    retained percentage; on mismatch restore the previous boost and
    ///    report `RetainMismatch` (a restore failure is propagated as
    ///    `RollbackFailed`, never swallowed). A readback error is surfaced
    ///    (the write's retention is unverified).
    pub fn set_core_voltage_boost_checked(&self, value: Percentage) -> crate::Result<()> {
        trace!("gpu.set_core_voltage_boost_checked({:?})", value);
        use crate::sys::api::NvAPI_GPU_ClientVoltRailsSetControl;
        if value.0 > 100 {
            return Err(crate::Error::ArgumentRange(sys::ArgumentRangeError::new(
                value.0 as i64,
            )));
        }
        let previous = self.core_voltage_boost().ok();
        let data = power::undocumented::NV_GPU_CLIENT_VOLT_RAILS_CONTROL {
            percent: value.0,
            ..Default::default()
        };
        let st = unsafe { NvAPI_GPU_ClientVoltRailsSetControl(self.0, &data) };
        crate::status_result(sys::Api::NvAPI_GPU_ClientVoltRailsSetControl, st)?;
        let retained = self.core_voltage_boost()?;
        if retained.0 == value.0 {
            return Ok(());
        }
        if let Some(prev) = previous {
            let restore = power::undocumented::NV_GPU_CLIENT_VOLT_RAILS_CONTROL {
                percent: prev.0,
                ..Default::default()
            };
            let rst = unsafe { NvAPI_GPU_ClientVoltRailsSetControl(self.0, &restore) };
            if let Err(e) = crate::status_result(sys::Api::NvAPI_GPU_ClientVoltRailsSetControl, rst)
            {
                warn!("set_core_voltage_boost: restore to {}% failed: {e}", prev.0);
                return Err(rollback_failed(crate::Error::from(e)));
            }
        }
        Err(crate::Error::RetainMismatch {
            what: "ClientVoltRails boost percent",
            wrote: value.0 as i32,
            retained: retained.0 as i32,
        })
    }

    /// Read-only walk of the private VoltRails family (the "melonVolt path" —
    /// see `reverse/melonvolt/ANALYSIS.md`): GetInfo (rail builder) → seed →
    /// GetControl + GetStatus. Never writes; the SetControl sibling
    /// (0x87C55C8A, the µV-offset path melonVolt drives on RTX 5090) is
    /// intentionally unwrapped.
    ///
    /// VoltRails GetInfo with the V1 stamp fallback. Volta parts (V100/
    /// GV100, live 538.78, 2026-09-01 — probes volta_voltrails_probe.rs /
    /// volta_voltrails_v1_layout.rs) and R391-era drivers reject the V2
    /// stamp ((2<<16)|6220) with IncompatibleStructVersion but IMPLEMENT
    /// the family via the V1 stamp (0x10ACC): 84-B info/control/status
    /// slots (INFO type @76/class @76; ctrl/status type @72 + six µV payload
    /// values @76). All 84-B slabs are addressed by the actual rail MASK BIT
    /// (slot base = 84 * bit; 580 V1 converter 0x14650 / GetStatus 0x15ea0 /
    /// GetControl 0x17590), never by a dense popcount.
    ///
    /// V1 rail-mask rule: live V100's V1 GetInfo leaves the header +4 dword
    /// zero (single-rail legacy response), so a zero mask is normalized to
    /// bit 0 only after confirming slot 0 is populated (R391/Fermi accepts
    /// V1 too but fills an all-zero table → NotSupported). When a V1 driver
    /// reports a nonzero mask at +4, honor it bit-indexed exactly like the
    /// 580 converter; there is no dense-slot fallback.
    ///
    /// Live V100 STATUS decode: current 868.75 mV, target wall 1068.75,
    /// VBIOS 0, VRM-max 1125, effective = min(target, vrm) 1068.75,
    /// P0-min-hold 618.75 (µV) — exact match with the V2 semantics.
    fn volt_rails_info(&self) -> crate::Result<VoltRailsInfoRaw> {
        use crate::sys::api::NvAPI_GPU_VoltVoltRailsGetInfo;
        use power::undocumented::{
            NV_GPU_VOLT_RAILS_INFO, NV_GPU_VOLT_RAILS_INFO_V1_SIZE,
            NV_GPU_VOLT_RAILS_INFO_V3_MAGIC, NV_GPU_VOLT_RAILS_INFO_V3_SIZE,
        };
        let v2_stamp = <NV_GPU_VOLT_RAILS_INFO as sys::nvapi::StructVersion>::NVAPI_VERSION.data;
        let tiers = [
            (
                NV_GPU_VOLT_RAILS_INFO_V3_MAGIC,
                NV_GPU_VOLT_RAILS_INFO_V3_SIZE,
                RailDescriptorLayout::V3Stride204,
            ),
            (
                v2_stamp,
                size_of::<NV_GPU_VOLT_RAILS_INFO>(),
                RailDescriptorLayout::V2Stride192,
            ),
            (
                NV_GPU_VOLT_RAILS_INFO::MAGIC_V1,
                NV_GPU_VOLT_RAILS_INFO_V1_SIZE,
                RailDescriptorLayout::V1Dense84,
            ),
        ];
        let mut last = crate::NvapiError::new(
            sys::Api::NvAPI_GPU_VoltVoltRailsGetInfo,
            Status::IncompatibleStructVersion,
        );
        for (stamp, size, layout) in tiers {
            let mut buf = vec![0u8; size];
            buf[..4].copy_from_slice(&stamp.to_ne_bytes());
            let st = unsafe { NvAPI_GPU_VoltVoltRailsGetInfo(self.0, buf.as_mut_ptr().cast()) };
            match crate::status_result(sys::Api::NvAPI_GPU_VoltVoltRailsGetInfo, st) {
                Ok(()) => {
                    if read_u32(&buf, 0) != stamp {
                        last = crate::NvapiError::new(
                            sys::Api::NvAPI_GPU_VoltVoltRailsGetInfo,
                            Status::IncompatibleStructVersion,
                        );
                        continue;
                    }
                    let mut rail_mask = read_u32(&buf, 4);
                    if layout == RailDescriptorLayout::V1Dense84 {
                        match Self::normalize_v1_rail_mask(&buf, rail_mask) {
                            Some(mask) => rail_mask = mask,
                            None => {
                                // R391/Fermi accepts V1 but fills an all-zero
                                // table — surface NotSupported like the old
                                // fallback did.
                                return Err(crate::Error::Nvapi(crate::NvapiError::new(
                                    sys::Api::NvAPI_GPU_VoltVoltRailsGetInfo,
                                    Status::NotSupported,
                                )));
                            }
                        }
                    }
                    // Validate the header count/class field lightly: a zero
                    // mask with all-zero V2/V3 buffer is still returned (the
                    // caller handles empty rails); echo is the gate.
                    return Ok(VoltRailsInfoRaw {
                        layout,
                        buf,
                        rail_mask,
                    });
                }
                Err(e)
                    if matches!(
                        e.status,
                        Status::IncompatibleStructVersion
                            | Status::NotSupported
                            | Status::DataNotFound
                    ) =>
                {
                    trace!("volt_rails_info: stamp {stamp:#x} rejected ({e:?}); trying older tier");
                    last = e;
                }
                Err(e) => return Err(e.into()),
            }
        }
        Err(last.into())
    }

    /// Normalize the V1 GetInfo rail mask: a nonzero driver-reported mask at
    /// +4 is honored as-is (bit-indexed 84-B slots); a zero mask means the
    /// legacy single-rail response, synthesized to bit 0 only when slot 0's
    /// type/class dword (+0x4c) is populated. Returns `None` when the table
    /// is entirely unpopulated (R391/Fermi V1 accept with all-zero data).
    fn normalize_v1_rail_mask(buf: &[u8], raw_mask: u32) -> Option<u32> {
        if raw_mask != 0 {
            return Some(raw_mask);
        }
        let slot0_type = buf
            .get(0x4c..0x50)
            .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))?;
        (slot0_type != 0).then_some(1)
    }

    /// Enumerate the melonVolt voltage domains ("VRM devices") —
    /// `VoltVoltDevicesGetInfo` (NDA 0xA38ACF9D, stamp 0x10F48, universal
    /// 391→610). Sibling surface of [`Self::volt_rails`] (same escape
    /// family, different RM endpoint): where VoltRails reports the live
    /// per-rail walls, this reports each domain's CONTROLLABLE WINDOW —
    /// min/step/max/default µV (R465 live on the 1650 SUPER: 300 mV /
    /// 6.25 mV / 1300 mV / 1000 mV, matching the rail clamp floor). The
    /// dword map is R465-measured; a differently-laid-out driver yields
    /// garbage values but no unsafety (read-only surface).
    pub fn volt_devices(&self) -> crate::NvapiResult<Vec<VoltDevice>> {
        trace!("gpu.volt_devices()");
        use crate::sys::nvapi::StructVersion;
        let mut info = power::undocumented::NV_GPU_VOLT_DEVICES_INFO {
            version:
                <power::undocumented::NV_GPU_VOLT_DEVICES_INFO as StructVersion>::NVAPI_VERSION,
            ..Default::default()
        };
        let st = unsafe { sys::api::NvAPI_GPU_VoltVoltDevicesGetInfo(self.0, &mut info) };
        crate::status_result(sys::Api::NvAPI_GPU_VoltVoltDevicesGetInfo, st)?;
        if info.version.data != power::undocumented::NV_GPU_VOLT_DEVICES_INFO_V1_MAGIC {
            return Err(crate::NvapiError::new(
                sys::Api::NvAPI_GPU_VoltVoltDevicesGetInfo,
                Status::IncompatibleStructVersion,
            ));
        }
        // V15 0x7A118 is rejected -9 on 621.01 as well; never sent.
        // dword23 is a genuine driver-reported opaque domain/rail reference
        // (no rail_mask validation is performed by the handler).
        let mut out = Vec::new();
        for k in 0..32u32 {
            if info.present_mask & (1 << k) == 0 {
                continue;
            }
            out.push(volt_device_from_entry(k, &info.devices[k as usize]));
        }
        Ok(out)
    }

    /// Read the PCI BAR topology — `GetBarInfo` (0xE4B701E3, escape
    /// 0x0700004D). Read-only, no capability gate, no elevation.
    /// Records decode as (tag, size-in-MiB, physical base) — see
    /// [`BarRecord`] for the live-verified semantics.
    ///
    /// Version ladder: try the unstamped legacy R465 layout FIRST (that
    /// handler ignores the caller's version dword) — newer drivers reject an
    /// unstamped/zero version, so the request falls through to the stamped
    /// 328-byte layouts: V2 0x20148 first, then V1 0x10088 (both use 40-byte
    /// records). Each stamped echo is checked before decoding.
    ///
    /// The legacy probe deliberately uses a full 328-byte `NV_GPU_BAR_INFO`
    /// backing allocation (cast to the 136-byte legacy view only after
    /// success): the 621.01 V1/V2 handlers write 40-byte records, so handing
    /// the driver a 136-byte stack buffer is only safe if every versioned
    /// handler validates its version dword before writing.
    pub fn bar_info(&self) -> crate::NvapiResult<Vec<BarRecord>> {
        trace!("gpu.bar_info()");
        use crate::sys::gpu::{NV_GPU_BAR_INFO, NV_GPU_BAR_INFO_LEGACY};
        let retryable = |status: Status| {
            matches!(
                status,
                Status::IncompatibleStructVersion | Status::NotSupported | Status::NoImplementation
            )
        };
        // Legacy unstamped R465 layout (136 B, 16-byte records). The R465
        // handler has no version check and fills this layout even if the
        // dword is zeroed; probing stamped layouts first on R465 would pass
        // the echo check but misparse 16-byte records as 40-byte stride.
        let mut legacy_storage = unsafe { std::mem::zeroed::<NV_GPU_BAR_INFO>() };
        let st = unsafe { sys::api::NvAPI_GPU_GetBarInfo(self.0, &mut legacy_storage) };
        let legacy_err = match crate::status_result(sys::Api::NvAPI_GPU_GetBarInfo, st) {
            Ok(()) => {
                // SAFETY: the two layouts share the 8-byte header and a
                // contiguous record area starting at +8; `legacy_storage` is
                // the larger (328-byte) allocation and is 4-byte aligned.
                let legacy =
                    unsafe { &*ptr::from_ref(&legacy_storage).cast::<NV_GPU_BAR_INFO_LEGACY>() };
                let count = legacy.bar_count();
                let mut out = Vec::with_capacity(count);
                for k in 0..count {
                    if let Some((tag, size_mib, base)) = legacy.record(k) {
                        out.push(BarRecord {
                            index: k as u32,
                            tag,
                            size_mib,
                            base,
                        });
                    }
                }
                return Ok(out);
            }
            Err(e) => e,
        };
        if !retryable(legacy_err.status) {
            return Err(legacy_err);
        }
        let mut last_err = legacy_err;
        for magic in [NV_GPU_BAR_INFO::MAGIC_V2, NV_GPU_BAR_INFO::MAGIC_V1] {
            let mut bar = unsafe { std::mem::zeroed::<NV_GPU_BAR_INFO>() };
            bar.version = magic;
            let st = unsafe { sys::api::NvAPI_GPU_GetBarInfo(self.0, &mut bar) };
            match crate::status_result(sys::Api::NvAPI_GPU_GetBarInfo, st) {
                Ok(()) => {
                    if bar.version != magic {
                        last_err = crate::NvapiError::new(
                            sys::Api::NvAPI_GPU_GetBarInfo,
                            Status::IncompatibleStructVersion,
                        );
                        continue;
                    }
                    let count = bar.bar_count();
                    let mut out = Vec::with_capacity(count);
                    for k in 0..count {
                        if let Some((tag, size_mib, base)) = bar.record(k) {
                            out.push(BarRecord {
                                index: k as u32,
                                tag,
                                size_mib,
                                base,
                            });
                        }
                    }
                    return Ok(out);
                }
                Err(e) if retryable(e.status) => {
                    last_err = e;
                }
                Err(e) => return Err(e),
            }
        }
        Err(last_err)
    }

    /// Set the current PCIe link width — `SetCurrentPCIEWidth` (0x3F28E1B9,
    /// escape 0x07000053, `fn(hGpu, width)`).
    ///
    /// ⚠ TWO live hazards (1650 SUPER @ 462.96, R465 IDA): the handler sits
    /// behind the driver-global capability bit 12 (same gate as the public
    /// SetCoolerLevels — non-elevated calls return -137 here), and the
    /// ELEVATED escape BLOCKS in-kernel (observed >8 min, aborted) — never
    /// call this on the display GPU. Kept for headless/dedicated parts
    /// where the gate is open.
    pub fn set_current_pcie_width(&self, width: u32) -> crate::NvapiResult<()> {
        trace!("gpu.set_current_pcie_width({width})");
        unsafe { nvcall!(NvAPI_GPU_SetCurrentPCIEWidth(self.0, width)) }
    }

    /// Set the current PCIe link speed (gen) — `SetCurrentPCIESpeed`
    /// (0x3BD32008, escape 0x0700006D). Same hazard profile as
    /// [`Self::set_current_pcie_width`]: bit-12 gate (-137 non-elevated)
    /// and an in-kernel block when elevated — never call on the display GPU.
    pub fn set_current_pcie_speed(&self, speed: u32) -> crate::NvapiResult<()> {
        trace!("gpu.set_current_pcie_speed({speed})");
        unsafe { nvcall!(NvAPI_GPU_SetCurrentPCIESpeed(self.0, speed)) }
    }

    pub fn volt_rails(&self) -> crate::Result<VoltRails> {
        trace!("gpu.volt_rails()");
        use crate::sys::api::{
            NvAPI_GPU_VoltVoltRailsGetControl, NvAPI_GPU_VoltVoltRailsGetStatus,
        };
        use power::undocumented::{
            NV_GPU_VOLT_RAILS_CONTROL, NV_GPU_VOLT_RAILS_STATUS_V1, NV_GPU_VOLT_RAILS_STATUS_V2,
        };

        let info = self.volt_rails_info()?;

        let mut control = NV_GPU_VOLT_RAILS_CONTROL::default();
        info.seed_entries(&mut control.rail_mask, &mut control.rest);
        if info.layout == RailDescriptorLayout::V1Dense84 {
            control.version = NvVersion::with_version(NV_GPU_VOLT_RAILS_CONTROL::MAGIC_V1);
        }
        let st = unsafe {
            NvAPI_GPU_VoltVoltRailsGetControl(self.0, ptr::from_mut(&mut control).cast())
        };
        match crate::status_result(sys::Api::NvAPI_GPU_VoltVoltRailsGetControl, st) {
            Ok(()) => {}
            Err(e)
                if e.status == Status::IncompatibleStructVersion
                    && info.layout != RailDescriptorLayout::V1Dense84 =>
            {
                trace!("volt_rails: control V2 rejected (-9); retrying V1 stamp");
                control.version = NvVersion::with_version(NV_GPU_VOLT_RAILS_CONTROL::MAGIC_V1);
                let st = unsafe {
                    NvAPI_GPU_VoltVoltRailsGetControl(self.0, ptr::from_mut(&mut control).cast())
                };
                crate::status_result(sys::Api::NvAPI_GPU_VoltVoltRailsGetControl, st)?;
            }
            Err(e) => return Err(e.into()),
        }

        // STATUS: the V2 0x21620 nine-slot form is only order-stable on the
        // R610.74-equivalent layout. Live 582.41 (P100) ACCEPTS the V2 stamp
        // but returns a permuted payload whose type dword reads a voltage
        // (sys src/gpu/power.rs NV_GPU_VOLT_RAILS_STATUS_V2 note). Decode
        // with a plausibility gate and fall back to V1 0x10AC8 whenever the
        // V2 answer looks permuted/invalid. Only when both fail do we
        // degrade to a control-only snapshot (warn).
        let mut status_entries: Vec<VoltRailEntry> = Vec::new();
        let mut v2 = NV_GPU_VOLT_RAILS_STATUS_V2 {
            version: <NV_GPU_VOLT_RAILS_STATUS_V2 as sys::nvapi::StructVersion>::NVAPI_VERSION,
            rail_mask: info.rail_mask,
            ..Default::default()
        };
        let st = unsafe { NvAPI_GPU_VoltVoltRailsGetStatus(self.0, ptr::from_mut(&mut v2).cast()) };
        let v2_status_ok =
            match crate::status_result(sys::Api::NvAPI_GPU_VoltVoltRailsGetStatus, st) {
                Ok(()) => {
                    v2.version.data
                        == <NV_GPU_VOLT_RAILS_STATUS_V2 as sys::nvapi::StructVersion>::NVAPI_VERSION
                            .data
                }
                Err(_) => false,
            };
        if v2_status_ok {
            match decode_volt_rails_status_v2(&v2, info.rail_mask) {
                Some(entries) => status_entries = entries,
                None => trace!(
                    "volt_rails: V2 status accepted but failed plausibility/order validation (build-dependent permutation); falling back to V1 status"
                ),
            }
        }
        if status_entries.is_empty() {
            let mut status = NV_GPU_VOLT_RAILS_STATUS_V1::default();
            info.seed_entries(&mut status.rail_mask, &mut status.rest);
            if info.layout == RailDescriptorLayout::V1Dense84 {
                status.version =
                    NvVersion::with_version(power::undocumented::NV_GPU_VOLT_RAILS_STATUS_V1_MAGIC);
            }
            let st = unsafe {
                NvAPI_GPU_VoltVoltRailsGetStatus(self.0, ptr::from_mut(&mut status).cast())
            };
            match crate::status_result(sys::Api::NvAPI_GPU_VoltVoltRailsGetStatus, st) {
                Ok(()) => {
                    status_entries = status
                        .entries_with_extra()
                        .map(VoltRailEntry::from_status_raw)
                        .collect();
                }
                Err(e) => {
                    warn!(
                        "VoltVoltRailsGetStatus V2+V1 failed ({e:?}); returning control-only snapshot"
                    );
                }
            }
        }

        let rail_descriptors = (0..32u32)
            .filter(|bit| info.rail_mask & (1 << bit) != 0)
            .filter_map(|bit| {
                info.rail_entry_raw(bit).map(|raw| RailDescriptor {
                    rail_bit: bit,
                    raw_u32: raw,
                    layout: info.layout,
                })
            })
            .collect();

        Ok(VoltRails {
            rail_mask: info.rail_mask,
            control: control.entries().map(VoltRailEntry::from_raw).collect(),
            status: status_entries,
            rail_descriptors,
        })
    }

    /// Read the V2 STATUS form (stamp 0x21620, 5664 B) — the nine-slot
    /// full-fidelity view the V1 struct lossily projects. Read-only.
    /// Returns `None` when the driver rejects the V2 stamp. The unmodeled
    /// extra word at entry+0x6c (struct +0x10c for rail 0) is exposed by
    /// [`Self::volt_rails_status_v2_extra_0x6c`].
    pub fn volt_rails_status_v2(&self) -> crate::Result<Vec<VoltRailsStatusV2Reading>> {
        trace!("gpu.volt_rails_status_v2()");
        use crate::sys::nvapi::StructVersion;
        use power::undocumented::NV_GPU_VOLT_RAILS_STATUS_V2;
        let info = self.volt_rails_info()?;
        let mut status = NV_GPU_VOLT_RAILS_STATUS_V2 {
            version: <NV_GPU_VOLT_RAILS_STATUS_V2 as StructVersion>::NVAPI_VERSION,
            rail_mask: info.rail_mask,
            ..Default::default()
        };
        let st = unsafe {
            sys::api::NvAPI_GPU_VoltVoltRailsGetStatus(self.0, ptr::from_mut(&mut status).cast())
        };
        crate::status_result(sys::Api::NvAPI_GPU_VoltVoltRailsGetStatus, st)?;
        if status.version.data != <NV_GPU_VOLT_RAILS_STATUS_V2 as StructVersion>::NVAPI_VERSION.data
        {
            return Err(crate::Error::Nvapi(crate::NvapiError::new(
                sys::Api::NvAPI_GPU_VoltVoltRailsGetStatus,
                Status::IncompatibleStructVersion,
            )));
        }
        let mut out = Vec::new();
        for bit in 0..32u32 {
            if info.rail_mask & (1 << bit) == 0 {
                continue;
            }
            if let Some((typ, values, enum_byte, tail)) = status.entry(bit) {
                out.push((bit, typ, values, enum_byte, tail));
            }
        }
        Ok(out)
    }

    /// Extra unmodeled V2 status word at entry+0x6c (struct +0x10c for rail 0;
    /// live GB10 = 1020000 µV mirroring the current rail).
    pub fn volt_rails_status_v2_extra_0x6c(&self, rail_bit: u32) -> crate::Result<Option<u32>> {
        use power::undocumented::NV_GPU_VOLT_RAILS_STATUS_V2;
        let info = self.volt_rails_info()?;
        if info.rail_mask & (1 << rail_bit) == 0 {
            return Ok(None);
        }
        let mut status = NV_GPU_VOLT_RAILS_STATUS_V2 {
            version: <NV_GPU_VOLT_RAILS_STATUS_V2 as sys::nvapi::StructVersion>::NVAPI_VERSION,
            rail_mask: info.rail_mask,
            ..Default::default()
        };
        let st = unsafe {
            sys::api::NvAPI_GPU_VoltVoltRailsGetStatus(self.0, ptr::from_mut(&mut status).cast())
        };
        crate::status_result(sys::Api::NvAPI_GPU_VoltVoltRailsGetStatus, st)?;
        Ok(status.entry_extra_0x6c(rail_bit))
    }

    /// Write a value into one rail's control-entry payload (index 0, @+76) and
    /// verify the driver retained it — the mechanism half of melonVolt's
    /// protocol (snapshot → locate → patch → SET → readback). Policy (type
    /// check, ±mV limits) belongs to the caller; the entry's payload index 0
    /// is the µV offset on RTX-5090 MSVDD (type 3) entries.
    ///
    /// Returns the value the driver actually retained.
    #[allow(non_snake_case)] // uV suffix matches the sys-layer field naming
    pub fn set_volt_rail_value(&self, rail_bit: u32, value_uV: i32) -> crate::Result<i32> {
        self.set_volt_rail_slot(rail_bit, 0, value_uV)
    }

    /// Generalized [`Self::set_volt_rail_value`]: write a payload
    /// **slot** (`0..5`; all six payload dwords of the control entry) of one
    /// rail's control entry.
    ///
    /// Slot semantics — **empirically pinned on Tesla P100 / 582.41**
    /// (slot-probe: +6.25 mV perturbation per slot, status diff; mVolt+
    /// cross-reference says the family hosts VMIN/REL/ALT(OP)/OV policy
    /// offsets):
    ///
    /// Slot semantics — slot 1 confirmed by user A/B (VBIOS wall nonzero
    /// machine), slots 2/3 by the P100/582.41 probe:
    ///
    /// | slot | semantics |
    /// |---|---|
    /// | 0 | µV operating offset (the wired `set_volt_rail_value` path) |
    /// | 1 | **VBIOS max wall offset** — status values[2] follows (user A/B; invisible on P100 where vbios wall = 0) |
    /// | 2 | **VRM max wall offset** — status values[3] follows 1:1 (P100/582.41) |
    /// | 3 | **VMIN / min-hold offset** — status values[5] follows 1:1 (P100/582.41) |
    /// | 4 | firmware-opaque payload dword (live policy field on some generations) |
    /// | 5 | firmware-opaque payload dword (live policy field on some generations) |
    ///
    /// Slot 1 explains the wall model end to end: effective wall =
    /// min(target, vbios_wall, vrm_max_wall) — on mobile (vbios wall = 0)
    /// its offset is invisible, on desktop it moves values[2]. Slots 4/5
    /// are accepted payload dwords like the rest; the historical 4060
    /// Laptop / 610 field crash (2026-10-06) was a −300 value write, not a
    /// reason to reject the slot index itself.
    ///
    /// ⚠️ **Blackwell / 621.01 field verdict (2026-11-14, RTX 5060 Ti,
    /// probe `tests/volt_rails_blackwell_probe.rs` arms C/D/F): EVERY
    /// payload-slot write here is accepted (SET status 0) but retained
    /// NOWHERE — full-buffer dword diff stays empty, mirror-init doesn't
    /// help, both V1 and V2 stamps behave the same. The consumed channel on
    /// that generation is the legacy boost percent
    /// ([`Self::set_core_voltage_boost`], echoed back at control buffer
    /// offset +8) whose mapping is
    /// `ceiling = StandardMax + (BoostMax − StandardMax) · percent/100`.
    /// mVolt+ 0.50.13 shares the failure mode ("driver did not retain the
    /// requested rail offsets") and pivots to a BIOS-override lane.
    #[allow(non_snake_case)]
    pub fn set_volt_rail_slot(
        &self,
        rail_bit: u32,
        slot: usize,
        value_uV: i32,
    ) -> crate::Result<i32> {
        // Only the six payload dwords (slots 0..=5) exist in the entry.
        // Slots 4/5 are not refused: the historical 4060L/610 crash was a
        // -300 value write, not a slot-index boundary.
        if slot >= power::undocumented::ctrl_entry::VALUES_LEN {
            return Err(crate::Error::ArgumentRange(sys::ArgumentRangeError::new(
                i64::from(slot as u32),
            )));
        }
        trace!("gpu.set_volt_rail_slot({rail_bit}, {slot}, {value_uV})");
        // Bound offset magnitude on every generation; the documented 50-series
        // ceiling is +175 mV, and no sane per-slot offset exceeds +/-1 V.
        if value_uV.unsigned_abs() > 1_000_000 {
            return Err(crate::Error::ArgumentRange(sys::ArgumentRangeError::new(
                value_uV as i64,
            )));
        }
        use crate::sys::api::{
            NvAPI_GPU_VoltVoltRailsGetControl, NvAPI_GPU_VoltVoltRailsSetControl,
        };
        use power::undocumented::NV_GPU_VOLT_RAILS_CONTROL;

        let info = self.volt_rails_info()?;

        // Bit-indexed addressing, matching the GetControl/seed/readback path
        // and the 580 handlers: slot base = 84 * rail_bit (never a dense
        // popcount, which patches the wrong rail on sparse masks).
        let off = Self::volt_rail_payload_offset(info.rail_mask, rail_bit, slot)?;

        let mut control = NV_GPU_VOLT_RAILS_CONTROL::default();
        info.seed_entries(&mut control.rail_mask, &mut control.rest);
        let legacy_v1 = info.layout == RailDescriptorLayout::V1Dense84;
        if legacy_v1 {
            control.version = NvVersion::with_version(NV_GPU_VOLT_RAILS_CONTROL::MAGIC_V1);
        }
        let st = unsafe {
            NvAPI_GPU_VoltVoltRailsGetControl(self.0, ptr::from_mut(&mut control).cast())
        };
        let mut legacy_v1 = legacy_v1;
        match crate::status_result(sys::Api::NvAPI_GPU_VoltVoltRailsGetControl, st) {
            Ok(()) => {}
            Err(e) if e.status == Status::IncompatibleStructVersion && !legacy_v1 => {
                trace!("set_volt_rail_slot: control V2 rejected (-9); retrying V1 stamp");
                control.version = NvVersion::with_version(NV_GPU_VOLT_RAILS_CONTROL::MAGIC_V1);
                legacy_v1 = true;
                let st = unsafe {
                    NvAPI_GPU_VoltVoltRailsGetControl(self.0, ptr::from_mut(&mut control).cast())
                };
                crate::status_result(sys::Api::NvAPI_GPU_VoltVoltRailsGetControl, st)?;
            }
            Err(e) => return Err(e.into()),
        }

        // patch payload slot k (entry byte +76 + 4k, dword units relative to `rest`)
        let dst = control
            .rest
            .get_mut(off..off + 4)
            .ok_or_else(|| crate::Error::ArgumentRange(sys::ArgumentRangeError::new(off as i64)))?;
        dst.copy_from_slice(&value_uV.to_le_bytes());

        let st =
            unsafe { NvAPI_GPU_VoltVoltRailsSetControl(self.0, ptr::from_ref(&control).cast()) };
        match crate::status_result(sys::Api::NvAPI_GPU_VoltVoltRailsSetControl, st) {
            Ok(()) => {}
            Err(e) if e.status == Status::IncompatibleStructVersion && !legacy_v1 => {
                let mut v1 = control;
                v1.version = NvVersion::with_version(NV_GPU_VOLT_RAILS_CONTROL::MAGIC_V1);
                let st =
                    unsafe { NvAPI_GPU_VoltVoltRailsSetControl(self.0, ptr::from_ref(&v1).cast()) };
                crate::status_result(sys::Api::NvAPI_GPU_VoltVoltRailsSetControl, st)?;
            }
            Err(e) => return Err(e.into()),
        }

        // readback: fresh seeded GET, compare the same slot
        let mut verify = NV_GPU_VOLT_RAILS_CONTROL::default();
        info.seed_entries(&mut verify.rail_mask, &mut verify.rest);
        if legacy_v1 {
            verify.version = NvVersion::with_version(NV_GPU_VOLT_RAILS_CONTROL::MAGIC_V1);
        }
        let st =
            unsafe { NvAPI_GPU_VoltVoltRailsGetControl(self.0, ptr::from_mut(&mut verify).cast()) };
        crate::status_result(sys::Api::NvAPI_GPU_VoltVoltRailsGetControl, st)
            .map_err(crate::Error::from)?;
        let retained = verify
            .entries()
            .find(|(bit, _, _)| *bit == rail_bit)
            .map(|(_, _, values)| values[slot])
            .ok_or(crate::Error::VerifyMissing(
                "volt-rail control entry in verification readback",
            ))?;
        if retained != value_uV {
            // "Driver did not retain requested value" (melonVolt's wording)
            return Err(crate::Error::RetainMismatch {
                what: "volt-rail control payload slot",
                wrote: value_uV,
                retained,
            });
        }
        Ok(retained)
    }

    /// Rest-buffer byte offset of payload `slot` for `rail_bit` in a
    /// mask-bit-indexed 84-byte control/status entry (slot base = 84 *
    /// rail_bit). Validates that `rail_bit` is set in `mask` and that both
    /// indices are in range.
    fn volt_rail_payload_offset(mask: u32, rail_bit: u32, slot: usize) -> crate::Result<usize> {
        use power::undocumented::ctrl_entry;
        if slot >= ctrl_entry::VALUES_LEN {
            return Err(crate::Error::ArgumentRange(sys::ArgumentRangeError::new(
                i64::from(slot as u32),
            )));
        }
        if rail_bit >= 32 || mask & (1 << rail_bit) == 0 {
            return Err(crate::Error::ArgumentRange(sys::ArgumentRangeError::new(
                i64::from(rail_bit),
            )));
        }
        Ok(ctrl_entry::STRIDE * rail_bit as usize + ctrl_entry::VALUES - 8 + slot * 4)
    }

    // --- Blackwell XBar ClockClient clock-domain family ---------------------
    // (reverse/melonvolt/xbar.txt — Loong0x00 LACT #1147). The 4 NV2080 RM
    // commands wrapped via private NVAPI IDs (escape 0x07000049). All GET paths
    // live-verified on Ada 4060 Laptop / R575.74.

    /// GB10 / GB20B (Grace-Blackwell SoC) — integrated GPU whose GSP/PMU
    /// halts on the counter-based ClockClient MEASURE path (RM 0x20809018;
    /// live 2026-12-14: Xid 62 "PMU halted" → NV_ERR_RESET_REQUIRED, GPU
    /// unrecoverable until host reboot).
    ///
    /// Identity detection is fail-closed and cached per GPU handle: it
    /// combines the short name (`GB20B`), product name (exact `GB10` token,
    /// not the `GB100`/`GB102` prefix), PCI device/subsystem (`10de:2e12` /
    /// `10de:21ec`) and ArchInfo (`GB200` implementation `0x0B`). If all
    /// queries fail or return unknown values, the handle is treated as a
    /// fragile SoC (fail-closed) unless the explicit diagnostic override
    /// `NVOC_GB10_DISABLE_GUARD=1` is set.
    pub fn is_gb10_soc(&self) -> bool {
        match self.gb10_soc_identity() {
            Gb10SocIdentity::Soc => true,
            Gb10SocIdentity::NotSoc => false,
            Gb10SocIdentity::Unknown => !env_flag_enabled("NVOC_GB10_DISABLE_GUARD"),
        }
    }

    /// Cached identity classification (per-process, keyed by handle pointer).
    fn gb10_soc_identity(&self) -> Gb10SocIdentity {
        use std::collections::HashMap;
        use std::sync::{Mutex, OnceLock};
        static CACHE: OnceLock<Mutex<HashMap<usize, Gb10SocIdentity>>> = OnceLock::new();
        let key = self.0.as_ptr() as usize;
        let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
        if let Some(found) = cache.lock().ok().and_then(|guard| guard.get(&key).copied()) {
            return found;
        }
        let short = self.short_name().ok();
        let full = self.full_name().ok();
        let pci = self
            .pci_identifiers()
            .ok()
            .map(|p| (p.device_id, p.subsystem_id));
        let arch = self.architecture().ok().map(|a| {
            (
                a.arch.raw_id().repr() as u32,
                a.arch.raw_implementation().repr() as u32,
            )
        });
        let identity = classify_gb10_soc_identity(
            short.as_deref(),
            full.as_deref(),
            pci,
            arch.map(|v| v.0),
            arch.map(|v| v.1),
        );
        if let Ok(mut guard) = cache.lock() {
            guard.insert(key, identity);
        }
        identity
    }

    /// Pure architecture classifier for the FreqsEnum safety gate. GB10
    /// (unified-memory SoC whose ArchInfo is GB200:0x0B, so architecture alone
    /// is not enough), Hopper/GH100, unknown architecture, and unreadable
    /// architecture are all fail-closed.
    pub fn freqs_enum_architecture_blocked(&self) -> bool {
        freqs_enum_architecture_blocked(
            self.is_gb10_soc(),
            self.architecture().ok().as_ref().map(|info| &info.arch),
        )
    }

    /// Explicit diagnostic opt-in for the FreqsEnum gate. Numeric
    /// `NVOC_FREQ_ENUM_SWEEP=<0..255>` also acts as the CLI sweep opt-in;
    /// `NVOC_ALLOW_FREQS_ENUM=1` is the generic truthy switch.
    pub fn freqs_enum_opt_in(&self) -> bool {
        env_flag_enabled("NVOC_ALLOW_FREQS_ENUM")
            || std::env::var("NVOC_FREQ_ENUM_SWEEP")
                .ok()
                .is_some_and(|raw| raw.trim().parse::<u8>().is_ok())
    }

    /// True when the FreqsEnum sweep/API must be refused for this GPU unless
    /// explicitly opted in. Mirrors [`Self::counter_measure_blocked`] but is a
    /// distinct gate because the hazardous paths differ.
    pub fn freqs_enum_blocked(&self) -> bool {
        self.freqs_enum_architecture_blocked() && !self.freqs_enum_opt_in()
    }

    /// True when the counter-based MEASURE family (ID `0xFB8F61EC`, RM
    /// `0x20809018`: single, detail and batch fallback) must be avoided on
    /// this GPU.
    ///
    /// Only architectures with live verification are allowed: GB10/GB20B
    /// halts the PMU (Xid 62), Hopper/GH100 has never been verified against
    /// RM `0x20809018`, and unknown/unreadable architecture identity stays
    /// fail-closed. The direct one-call path (`0x527FC458`, RM `0x20809006`)
    /// remains available as the safe substitute.
    ///
    /// `NVOC_ALLOW_COUNTER_MEASURE=1` is the cross-architecture diagnostic
    /// opt-in; `NVOC_GB10_ALLOW_COUNTER_MEASURE=1` remains supported for
    /// post-reboot GB10 bisection. The audit runner strips all `NVOC_*` vars.
    pub fn counter_measure_blocked(&self) -> bool {
        if env_flag_enabled("NVOC_ALLOW_COUNTER_MEASURE") {
            return false;
        }
        if self.is_gb10_soc() {
            return !env_flag_enabled("NVOC_GB10_ALLOW_COUNTER_MEASURE");
        }
        match self.architecture() {
            Ok(info) => matches!(
                info.arch,
                Architecture::GH100(..) | Architecture::GH100Raw(..) | Architecture::Unknown { .. }
            ),
            Err(_) => true,
        }
    }

    /// Backward-compatible alias for [`Self::counter_measure_blocked`].
    pub fn gb10_counter_measure_blocked(&self) -> bool {
        self.counter_measure_blocked()
    }

    /// Is this GPU a Blackwell/GB generation whose private VFP records may
    /// use the sparse record layout (zero +0x68, populated +0x24)? Unifies
    /// the old short-name `GB*` gate with the fail-closed GB10/GB200 family
    /// detection so a renamed driver cannot silently fall into the Ada
    /// layout.
    pub fn is_blackwell_vf_layout(&self) -> bool {
        if self.is_gb10_soc() {
            return true;
        }
        if self
            .short_name()
            .ok()
            .is_some_and(|s| s.to_ascii_uppercase().starts_with("GB"))
        {
            return true;
        }
        matches!(
            self.architecture().ok().map(|a| a.arch),
            Some(Architecture::GB200(..) | Architecture::GB200Raw(..))
        )
    }

    /// Controllable clock-domain block from the private ClockClient
    /// GetControl (RM 0x2080901b, ID 0xF58938F5). Returns the controllable
    /// mask + per-domain type/range/offset entries. The article's XBAR
    /// domain is bit 1 ([`crate::clock::ClockDomainId::Xbar`]).
    #[allow(non_snake_case)] // kHz suffix matches the sys-layer field naming
    pub fn clk_domains_control(&self) -> crate::Result<crate::clock::ClockDomainControl> {
        trace!("gpu.clk_domains_control()");
        use crate::sys::api::NvAPI_GPU_ClockClkDomainsGetControl;
        use clock::undocumented::{
            NV_GPU_CLOCK_CLIENT_CLK_DOMAINS_CONTROL, NV_GPU_CLOCK_CLIENT_CLK_DOMAINS_CONTROL2,
        };

        // GET_CONTROL is MASK-SEEDED: the handler reads the mask at +8 to
        // decide which per-domain records to fill, and echoes it back. Seed a
        // broad mask so every controllable domain is populated, then derive
        // the TRUE controllable set from records the driver actually filled
        // (record type != 0). Mask acceptance is capped by the driver: on
        // Ada/R610 bits 0..=9 are individually addressable (0x3FF accepted,
        // records at bits 8=Pclk0/9=Pclk1 are real, type 0x0A) and any bit
        // >= 10 makes V2 reject the whole call. GB10/GB20B is stricter: the
        // historical 0x3FF AND 0xFF seeds are rejected outright (RM
        // NV_ERR_INVALID_DATA 0x25) even though bits 0..=4 are individually
        // valid, because the call is all-or-nothing — so try 0x3FF then
        // 0xFF and, if both fail, discover the accepted set one bit at a
        // time and retry with the union (live GB10: 0x1F). u32::MAX is
        // rejected outright. The acceptance cap is NOT monotonic by
        // generation (live 2026-08-31): GTX16 also accepts 0x3FF (10
        // records, MSD + bits 8/9 present) while the newer RTX20/Ampere30
        // stop at 8 records (0x3FF falls back to 0xFF).
        //
        // V2 (magic 0x261A4, 24996B) is preferred: it marshals value dwords
        // for the type-0x0A records modern drivers report; V1 only fills
        // their type dword. Fall back to V1 when the driver rejects V2.
        let mut v2 = NV_GPU_CLOCK_CLIENT_CLK_DOMAINS_CONTROL2::default();
        let probe_mask = std::env::var("NVOC_CLK_MASK_SEED")
            .ok()
            .and_then(|s| u32::from_str_radix(s.trim_start_matches("0x"), 16).ok());
        // Reset the buffer before every probe: a rejected attempt must not
        // leave its mask behind to leak into the next seed. Probe failures
        // are expected here, so they use the raw status and do NOT populate
        // the process-wide last-error ledger the CLI renders.
        let try_mask = |v2: &mut NV_GPU_CLOCK_CLIENT_CLK_DOMAINS_CONTROL2, mask: u32| -> bool {
            *v2 = NV_GPU_CLOCK_CLIENT_CLK_DOMAINS_CONTROL2::default();
            v2.set_mask(mask);
            let st =
                unsafe { NvAPI_GPU_ClockClkDomainsGetControl(self.0, ptr::from_mut(v2).cast()) };
            if !matches!(sys::Status::from_raw(st), Ok(sys::Status::Ok)) {
                return false;
            }
            // Check the caller-prefill invariant (the 621.40 handler does
            // not write version/mask back); acceptance also requires status 0
            // and structural record inspection below.
            clk_domains_v2_prefill_ok(v2.version.data, v2.mask(), mask)
        };
        let seeds = probe_mask
            .map(|m| vec![m])
            .unwrap_or_else(|| vec![0x3FF, 0xFF]);
        let mut seeded_ok = seeds.into_iter().any(|m| try_mask(&mut v2, m));
        if !seeded_ok {
            // Per-bit discovery: find the bits this platform accepts, then
            // retry GET_CONTROL with exactly that union.
            let mut accepted = 0u32;
            for bit in 0..32u32 {
                if try_mask(&mut v2, 1u32 << bit) {
                    accepted |= 1u32 << bit;
                }
            }
            if accepted != 0 {
                seeded_ok = try_mask(&mut v2, accepted);
            }
        }
        if seeded_ok {
            let mask = v2.controllable_mask();
            let entries = (0..32u32)
                .filter_map(|bit| {
                    let typ = v2.record_type(bit).filter(|&t| t != 0)?;
                    let value_modifiable = crate::clock::ClkDomainControlEntry::v2_marshalable(typ);
                    let mut values_kHz = [0i32; 8];
                    if value_modifiable {
                        for (i, v) in values_kHz.iter_mut().enumerate() {
                            *v = v2.value(bit, i).unwrap_or(0);
                        }
                    }
                    Some(crate::clock::ClkDomainControlEntry {
                        bit,
                        entry_type: typ,
                        value_modifiable,
                        values_kHz,
                    })
                })
                .collect();
            return Ok(crate::clock::ClockDomainControl { mask, entries });
        }

        // V1 fallback (older drivers): values only for types {1,3,4,5,6,7,8,9}.
        let mut control = NV_GPU_CLOCK_CLIENT_CLK_DOMAINS_CONTROL::default();
        control.set_mask(0xFF);
        let st = unsafe {
            NvAPI_GPU_ClockClkDomainsGetControl(self.0, ptr::from_mut(&mut control).cast())
        };
        crate::status_result(sys::Api::NvAPI_GPU_ClockClkDomainsGetControl, st)
            .map_err(crate::Error::from)?;
        // Caller-prefill invariant (handler does not echo version/mask back).
        if !clk_domains_v1_prefill_ok(control.version.data, control.mask(), 0xFF) {
            return Err(crate::Error::Nvapi(crate::NvapiError::new(
                sys::Api::NvAPI_GPU_ClockClkDomainsGetControl,
                Status::IncompatibleStructVersion,
            )));
        }

        let mask = control.controllable_mask();
        let entries = control
            .entries()
            .map(|(bit, typ, off, rmin, rmax, appl)| {
                let value_modifiable = crate::clock::ClkDomainControlEntry::v1_marshalable(typ);
                let mut values_kHz = [0i32; 8];
                if value_modifiable {
                    values_kHz[0] = off;
                    values_kHz[1] = rmin;
                    values_kHz[2] = rmax;
                    values_kHz[3] = appl;
                }
                crate::clock::ClkDomainControlEntry {
                    bit,
                    entry_type: typ,
                    value_modifiable,
                    values_kHz,
                }
            })
            .collect();

        Ok(crate::clock::ClockDomainControl { mask, entries })
    }

    /// MEM (bit 4) decode divisor for this GPU's memory topology — see
    /// the generation census on [`clk_domain_freq_direct`]. 4 on HBM parts
    /// (the MEM counter counts DDR pairs × pseudo-channels; live P100/HBM2:
    /// 2862 raw vs 715.5 MHz effective), 1 everywhere else. Read failure →
    /// 1 (unscaled, the historical behavior).
    fn mem_scale_divisor(&self, domain_bit: u32, freq_nonzero: bool) -> u32 {
        if domain_bit == 4 && freq_nonzero {
            let hbm = self
                .ram_bus_width()
                .map(|bits| bits >= 2048)
                .unwrap_or(false);
            if hbm { 4 } else { 1 }
        } else {
            1
        }
    }

    /// Physical clock for one domain from the private ClockClient
    /// counter-based MEASURE_FREQ (RM 0x20809018, ID 0xFB8F61EC; the direct
    /// one-call kHz path is `clk_domain_freq_direct`, RM 0x20809006, ID
    /// 0x527FC458). Windows returns a raw {counter, timestamp} pair — NOT the
    /// article's direct kHz — so this samples twice (~50 ms apart) and computes
    /// `freq = Δcounter / Δtimestamp_ns × 1e9 Hz`. `domain_bit` is the
    /// sequential domain INDEX (GPC=0, XBAR=1, SYS=2, MCLK=4).
    pub fn clk_domain_freq(&self, domain_bit: u32) -> crate::Result<crate::clock::ClockDomainFreq> {
        trace!("gpu.clk_domain_freq({domain_bit})");
        if self.counter_measure_blocked() {
            // RM 0x20809018 halts the GB10 PMU (live Xid 62) and is
            // unverified on Hopper/unknown architectures — the direct
            // MEASURE path (clk_domain_freq_direct / freqs_direct) is the
            // supported substitute. Env override exists for bisection only.
            return Err(crate::Error::Nvapi(crate::NvapiError::new(
                sys::Api::NvAPI_GPU_ClockCounterMeasureAvgFreq,
                Status::NotSupported,
            )));
        }
        use crate::sys::api::NvAPI_GPU_ClockCounterMeasureAvgFreq;
        use clock::undocumented::{
            NV_GPU_CLOCK_CLIENT_CLK_DOMAIN_MEASURE, NV_GPU_CLOCK_CLIENT_CLK_DOMAIN_MEASURE2,
        };

        fn sample(
            gpu: sys::handles::NvPhysicalGpuHandle,
            domain_bit: u32,
        ) -> crate::Result<(u64, u64, u32, u8)> {
            // stamp V1 magic 0x10020 (version 1, size 0x20)
            let mut m = NV_GPU_CLOCK_CLIENT_CLK_DOMAIN_MEASURE {
                version: sys::api::NvVersion::new(0x20, 1),
                domain_index: domain_bit,
                ..Default::default()
            };
            let st =
                unsafe { NvAPI_GPU_ClockCounterMeasureAvgFreq(gpu, ptr::from_mut(&mut m).cast()) };
            if crate::status_result(sys::Api::NvAPI_GPU_ClockCounterMeasureAvgFreq, st).is_ok() {
                return Ok((m.counter as u64, m.timestamp_ns, m.rsvd2, 1));
            }
            // V1 rejected (Pascal observed: some domains fail with a raw RM
            // error) — retry the V2 form (magic 0x20020, u64 counter).
            let mut m2 = NV_GPU_CLOCK_CLIENT_CLK_DOMAIN_MEASURE2 {
                version: sys::api::NvVersion::new(0x20, 2),
                domain_index: domain_bit,
                ..Default::default()
            };
            let st =
                unsafe { NvAPI_GPU_ClockCounterMeasureAvgFreq(gpu, ptr::from_mut(&mut m2).cast()) };
            crate::status_result(sys::Api::NvAPI_GPU_ClockCounterMeasureAvgFreq, st)
                .map_err(crate::Error::from)?;
            Ok((m2.counter, m2.timestamp_ns, m2.extra, 2))
        }

        let (c1, t1, _, _) = sample(self.0, domain_bit)?;
        std::thread::sleep(std::time::Duration::from_millis(50));
        let (c2, t2, _, _) = sample(self.0, domain_bit)?;

        let dt_ns = t2.saturating_sub(t1);
        let dc = c2.saturating_sub(c1);
        let freq_hz = if dt_ns > 0 {
            (dc as f64 / dt_ns as f64) * 1e9
        } else {
            0.0
        };
        // HBM MEM decode (see mem_scale_divisor / the generation census on
        // clk_domain_freq_direct) — the raw Δcounter/Δt is 4× on HBM.
        let divisor = self.mem_scale_divisor(domain_bit, freq_hz > 0.0) as f64;

        Ok(crate::clock::ClockDomainFreq {
            domain: crate::clock::ClockDomainId::try_from(domain_bit as i32)
                .unwrap_or(crate::clock::ClockDomainId::Gpc),
            freq_mhz: freq_hz / 1e6 / divisor,
        })
    }

    /// Detailed single-domain measure — the computed frequency PLUS the
    /// second sample's raw {counter, timestamp, extra} and which protocol
    /// form (V1 0x10020 / V2 0x20020) the driver accepted. For counter
    /// unit calibration (Pascal M) and protocol forensics.
    pub fn clk_domain_freq_detail(
        &self,
        domain_bit: u32,
    ) -> crate::Result<crate::clock::ClockDomainFreqDetail> {
        trace!("gpu.clk_domain_freq_detail({domain_bit})");
        if self.counter_measure_blocked() {
            // Same PMU/RM-stall hazard as clk_domain_freq for blocked arches.
            return Err(crate::Error::Nvapi(crate::NvapiError::new(
                sys::Api::NvAPI_GPU_ClockCounterMeasureAvgFreq,
                Status::NotSupported,
            )));
        }
        use crate::sys::api::NvAPI_GPU_ClockCounterMeasureAvgFreq;
        use clock::undocumented::{
            NV_GPU_CLOCK_CLIENT_CLK_DOMAIN_MEASURE, NV_GPU_CLOCK_CLIENT_CLK_DOMAIN_MEASURE2,
        };

        fn sample(
            gpu: sys::handles::NvPhysicalGpuHandle,
            domain_bit: u32,
        ) -> crate::Result<(u64, u64, u32, u8)> {
            let mut m = NV_GPU_CLOCK_CLIENT_CLK_DOMAIN_MEASURE {
                version: sys::api::NvVersion::new(0x20, 1),
                domain_index: domain_bit,
                ..Default::default()
            };
            let st =
                unsafe { NvAPI_GPU_ClockCounterMeasureAvgFreq(gpu, ptr::from_mut(&mut m).cast()) };
            if crate::status_result(sys::Api::NvAPI_GPU_ClockCounterMeasureAvgFreq, st).is_ok() {
                return Ok((m.counter as u64, m.timestamp_ns, m.rsvd2, 1));
            }
            let mut m2 = NV_GPU_CLOCK_CLIENT_CLK_DOMAIN_MEASURE2 {
                version: sys::api::NvVersion::new(0x20, 2),
                domain_index: domain_bit,
                ..Default::default()
            };
            let st =
                unsafe { NvAPI_GPU_ClockCounterMeasureAvgFreq(gpu, ptr::from_mut(&mut m2).cast()) };
            crate::status_result(sys::Api::NvAPI_GPU_ClockCounterMeasureAvgFreq, st)
                .map_err(crate::Error::from)?;
            Ok((m2.counter, m2.timestamp_ns, m2.extra, 2))
        }

        let (c1, t1, _, _) = sample(self.0, domain_bit)?;
        std::thread::sleep(std::time::Duration::from_millis(50));
        let (c2, t2, extra, protocol) = sample(self.0, domain_bit)?;

        let dt_ns = t2.saturating_sub(t1);
        let dc = c2.saturating_sub(c1);
        let freq_hz = if dt_ns > 0 {
            (dc as f64 / dt_ns as f64) * 1e9
        } else {
            0.0
        };
        // HBM MEM decode (see mem_scale_divisor / the generation census on
        // clk_domain_freq_direct) — the raw Δcounter/Δt is 4× on HBM.
        let divisor = self.mem_scale_divisor(domain_bit, freq_hz > 0.0) as f64;

        Ok(crate::clock::ClockDomainFreqDetail {
            domain: crate::clock::ClockDomainId::try_from(domain_bit as i32)
                .unwrap_or(crate::clock::ClockDomainId::Gpc),
            freq_mhz: freq_hz / 1e6 / divisor,
            protocol,
            counter: c2,
            timestamp_ns: t2,
            extra,
        })
    }

    /// DIRECT physical clock for one domain — the green-curve MEASURE path
    /// (ID 0x527FC458). Unlike [`clk_domain_freq`](Gpu::clk_domain_freq) /
    /// [`clk_domain_freq_detail`](Gpu::clk_domain_freq_detail) (counter-based
    /// `0xFB8F61EC`, two samples + 50 ms sleep + Δcounter/Δt), this API
    /// returns `freq_khz` in one call: the driver writes the value directly.
    /// Best for an immediate post-write verification of an XBar/SYS offset
    /// (XBAR=`domain_bit` 1, SYS=`domain_bit` 2). `domain_bit` is the same
    /// sequential domain INDEX the counter variant uses (GPC=0, XBAR=1,
    /// SYS=2, MCLK=4). Returns `freq_khz == 0` when the driver refuses or the
    /// domain is not measurable through this interface (VIDEO/entry 4 has no
    /// measure domain — verify it via exact control-block readback instead).
    pub fn clk_domain_freq_direct(
        &self,
        domain_bit: u32,
    ) -> crate::Result<crate::clock::ClockDomainFreqDirect> {
        trace!("gpu.clk_domain_freq_direct({domain_bit})");
        use crate::sys::api::NvAPI_GPU_ClockClkDomainsMeasureFreq;
        use clock::undocumented::NV_GPU_CLOCK_CLIENT_CLK_DOMAIN_MEASURE_FREQ_DIRECT;

        // Post-reboot bisection kill switch: if direct MEASURE (RM
        // 0x20809006) ever proves unsafe on a fragile SoC, suppress it here
        // as well as in the batch wrapper. Direct callers (pynvoc, TUI,
        // core) all route through this function.
        if self.is_gb10_soc() && env_flag_enabled("NVOC_GB10_DISABLE_DIRECT_MEASURE") {
            return Err(crate::Error::Nvapi(crate::NvapiError::new(
                sys::Api::NvAPI_GPU_ClockClkDomainsMeasureFreq,
                Status::NotSupported,
            )));
        }

        // magic 0x0001000C = (1<<16)|0xC — version 1, 12-byte struct
        let mut m = NV_GPU_CLOCK_CLIENT_CLK_DOMAIN_MEASURE_FREQ_DIRECT {
            version: sys::api::NvVersion::new(0xC, 1),
            domain_index: domain_bit,
            ..Default::default()
        };
        let st =
            unsafe { NvAPI_GPU_ClockClkDomainsMeasureFreq(self.0, ptr::from_mut(&mut m).cast()) };
        crate::status_result(sys::Api::NvAPI_GPU_ClockClkDomainsMeasureFreq, st)
            .map_err(crate::Error::from)?;

        // MEM (bit 4) decode, by memory topology — generation census (the
        // canonical comment lives here; the counter-based
        // clk_domain_freq/_detail variants share the rule via
        // mem_scale_divisor):
        //
        //   Pascal GP100 HBM2 (4096-bit)     ÷4  LIVE-VERIFIED (P100/TCC
        //     582.41: MEASURE bit 4 reads 2862 while NVML clocks.mem AND
        //     GetAllClocks M(4) both read 715.5 MHz; 2862/4 ≈ 715.5 ✓).
        //     The HBM MEM counter counts DDR pairs × pseudo-channels.
        //   Volta GV100 HBM2                 ÷4  presumed (same counter
        //     design, no live sample).
        //   A100 HBM2e / H100 HBM3 / H200 HBM3e  ÷4  presumed, UNVERIFIED
        //     — if a live A100/H100/H200 sample disagrees, adjust here (the
        //     bus-width gate below already covers them; live H200 580.173.02
        //     reports RamBusWidth 6016). The ignored read-only probe
        //     `hopper_h100_identity_live.rs` prints direct MEM raw/divisor
        //     beside NVML clocks.mem; trust the measured comparison over the
        //     presumed ÷4 table until confirmed.
        //   GDDR parts (Pascal consumer → Ada) ÷1  (Ada 4060 census:
        //     AllClocks M(4) 7993 kHz tracks NVML 8000 — no scaling).
        //   GPC / XBAR / SYS / every other domain: ÷1 on ALL generations
        //     (the GPU ×2 encoding belongs to the SetPstates/VFP freqDelta
        //     path, NOT to MEASURE).
        //
        // Topology detection: Ram Bus Width ≥ 2048 bit = HBM (P100/V100
        // 4096, A100/H100 5120, H200 6016 live 580.173.02) vs GDDR
        // topping out at 512 bit. GetRamType remains unreliable as the
        // HBM signal: the Linux 580 shim (handler 0xD670) maps RM HBM1/HBM2
        // (0xE/0xF) to NVAPI 11/12 and SDDR4 (0xC) to 13, but RM HBM3
        // (0x14) falls through its switch to default 0 (Unknown); live
        // P100/H200 still report "Ram Type: Unknown", "Bus Width: 4096
        // bit"/6016 bit. Keep bus-width as the HBM signal. A read failure
        // falls back to divisor 1 (unscaled — the historical behavior, safe
        // on GDDR where 1 is correct anyway).
        let mem_scale_divisor = self.mem_scale_divisor(domain_bit, m.freq_khz > 0);
        Ok(crate::clock::ClockDomainFreqDirect {
            domain: crate::clock::ClockDomainId::try_from(domain_bit as i32)
                .unwrap_or(crate::clock::ClockDomainId::Gpc),
            // decoded user-facing kHz; the raw driver counter is
            // freq_khz × mem_scale_divisor
            freq_khz: m.freq_khz / mem_scale_divisor,
            mem_scale_divisor,
        })
    }

    /// Direct (non-counter) physical clocks for several domains — the
    /// GB10-safe replacement for the counter-based batch. One RM round-trip
    /// per domain (MEASURE_FREQ direct, RM 0x20809006) instead of the
    /// counter path's RM 0x20809018, which halts the GB10 PMU. Domains the
    /// driver refuses or reports as 0 kHz are skipped (the same contract as
    /// the per-domain fallback in [`clk_domain_freqs_batch`]).
    ///
    /// `NVOC_GB10_DISABLE_DIRECT_MEASURE=1` also suppresses this path (kill
    /// switch for the post-reboot bisection: if RM 0x20809006 turns out to
    /// be fatal on GB10 too, dashboard fabric-clock fill degrades to
    /// GetAllClocks-only without a rebuild).
    pub fn clk_domain_freqs_direct(
        &self,
        domains: &[u32],
    ) -> crate::Result<Vec<crate::clock::ClockDomainFreq>> {
        trace!("gpu.clk_domain_freqs_direct({domains:?})");
        if self.is_gb10_soc() && env_flag_enabled("NVOC_GB10_DISABLE_DIRECT_MEASURE") {
            return Ok(Vec::new());
        }
        let mut out = Vec::new();
        for &bit in domains {
            if let Ok(d) = self.clk_domain_freq_direct(bit) {
                if d.freq_khz > 0 {
                    out.push(crate::clock::ClockDomainFreq {
                        domain: d.domain,
                        freq_mhz: d.freq_khz as f64 / 1000.0,
                    });
                }
            }
        }
        Ok(out)
    }

    /// Measure physical clocks for many domains.
    ///
    /// The multi-entry V3 counter form (stamp `0x30178`) is intentionally
    /// NOT used: the 621.40 handler (`0x180222560`) has no architecture gate,
    /// converts only the header `a2[1]` domain index into a single RM domain
    /// mask, copies up to the unbounded caller-supplied `count` (u8 @+11)
    /// without checking the 0x178 caller buffer, and forwards raw per-entry
    /// domain bytes into RM `0x20809018`. Live on Windows 621.40 Ada, V3
    /// rejects domain indices >=3 with NVAPI_ERROR (`-1`) and leaves the
    /// rest of the in-process measurement family returning `-104`; repeated
    /// V3 calls were tied to GPU TDR/RM stalls (pre-Ada T10 also marked the
    /// GPU lost). Removed from all runtime callers.
    ///
    /// Order:
    /// 1. Safe direct one-call MEASURE (`0x527FC458`, RM `0x20809006`) for
    ///    every requested domain. On GB10/GB20B and unverified Hopper/unknown
    ///    architectures RM `0x20809018` is forbidden, so this is the only
    ///    allowed path — return its result.
    /// 2. For verified architectures the direct path could not read, fall back
    ///    to the per-domain V1/V2 counter measure (`0x10020`/`0x20020`, 50 ms
    ///    Δcounter/Δtimestamp), skipping domains the driver refuses.
    pub fn clk_domain_freqs_batch(
        &self,
        domains: &[u32],
        _allow_batch: bool,
    ) -> crate::Result<Vec<crate::clock::ClockDomainFreq>> {
        trace!("gpu.clk_domain_freqs_batch({domains:?})");
        if domains.is_empty() {
            return Ok(Vec::new());
        }
        let mut out = self.clk_domain_freqs_direct(domains)?;
        if self.counter_measure_blocked() {
            // GB10/Hopper/unknown: never touch the counter handler — return
            // whatever the safe direct path produced.
            return Ok(out);
        }
        for &bit in domains {
            if out.iter().any(|f| f.domain as u32 == bit) {
                continue;
            }
            if let Ok(f) = self.clk_domain_freq(bit) {
                out.push(f);
            }
        }
        Ok(out)
    }

    /// V1 (magic 0x10964, 2404-byte) ClkDomains SetControl fallback for
    /// drivers that only implement the older control protocol (V1 marshals
    /// protocol types {1,3..=9}; V2-only types are rejected). Uses the
    /// documented bit-sparse record layout: type@rec+0, offset@rec+44,
    /// range_min@+48, range_max@+52, applied@+56 (stride 72 at +100).
    /// Same snapshot → version gate → patch → SET → GET verify → restore
    /// recipe as the V2 path; GB10 is refused by the caller before reaching
    /// this helper.
    #[allow(non_snake_case)] // kHz suffix matches the sys-layer field naming
    fn set_clk_domain_offset_v1(
        &self,
        domain_bit: u32,
        offset_kHz: i32,
        temporary: bool,
    ) -> crate::Result<crate::clock::ClkDomainControlEntry> {
        use crate::sys::api::{
            NvAPI_GPU_ClockClkDomainsGetControl, NvAPI_GPU_ClockClkDomainsSetControl,
        };
        use clock::undocumented::NV_GPU_CLOCK_CLIENT_CLK_DOMAINS_CONTROL;
        const V1_MAGIC: u32 = 0x10964;

        let try_mask = |probe: &mut NV_GPU_CLOCK_CLIENT_CLK_DOMAINS_CONTROL, mask: u32| -> bool {
            *probe = NV_GPU_CLOCK_CLIENT_CLK_DOMAINS_CONTROL::default();
            probe.set_mask(mask);
            let st =
                unsafe { NvAPI_GPU_ClockClkDomainsGetControl(self.0, ptr::from_mut(probe).cast()) };
            crate::status_result(sys::Api::NvAPI_GPU_ClockClkDomainsGetControl, st).is_ok()
                && probe.version.data == V1_MAGIC
        };
        let mut probe = NV_GPU_CLOCK_CLIENT_CLK_DOMAINS_CONTROL::default();
        let mut found = try_mask(&mut probe, 0xFF) || try_mask(&mut probe, 0x3FF);
        if !found {
            let mut accepted = 0u32;
            for bit in 0..32u32 {
                if try_mask(&mut probe, 1u32 << bit) {
                    accepted |= 1u32 << bit;
                }
            }
            found = accepted != 0 && try_mask(&mut probe, accepted);
        }
        if !found {
            return Err(crate::Error::Nvapi(crate::NvapiError::new(
                sys::Api::NvAPI_GPU_ClockClkDomainsGetControl,
                Status::NotSupported,
            )));
        }
        let real_mask = probe.controllable_mask();
        if domain_bit >= 32 || real_mask & (1 << domain_bit) == 0 {
            return Err(crate::Error::ArgumentRange(sys::ArgumentRangeError::new(
                i64::from(domain_bit),
            )));
        }
        let entry_type = probe.record_type(domain_bit).unwrap_or(0);
        if !crate::clock::ClkDomainControlEntry::v1_marshalable(entry_type) {
            return Err(crate::Error::Nvapi(crate::NvapiError::new(
                sys::Api::NvAPI_GPU_ClockClkDomainsSetControl,
                Status::NotSupported,
            )));
        }
        // Snapshot with the discovered real mask.
        let mut snapshot = NV_GPU_CLOCK_CLIENT_CLK_DOMAINS_CONTROL::default();
        snapshot.set_mask(real_mask);
        let st = unsafe {
            NvAPI_GPU_ClockClkDomainsGetControl(self.0, ptr::from_mut(&mut snapshot).cast())
        };
        crate::status_result(sys::Api::NvAPI_GPU_ClockClkDomainsGetControl, st)
            .map_err(crate::Error::from)?;
        if snapshot.version.data != V1_MAGIC {
            return Err(crate::Error::Nvapi(crate::NvapiError::new(
                sys::Api::NvAPI_GPU_ClockClkDomainsSetControl,
                Status::NotSupported,
            )));
        }
        let mut modified = snapshot;
        modified
            .set_offset_khz(domain_bit, offset_kHz)
            .ok_or(crate::Error::ArgumentRange(Default::default()))?;
        let st =
            unsafe { NvAPI_GPU_ClockClkDomainsSetControl(self.0, ptr::from_ref(&modified).cast()) };
        crate::status_result(sys::Api::NvAPI_GPU_ClockClkDomainsSetControl, st)
            .map_err(crate::Error::from)?;

        // Read back with the same real mask: either the offset or applied
        // field landing on the requested value proves retention.
        let mut verify = NV_GPU_CLOCK_CLIENT_CLK_DOMAINS_CONTROL::default();
        verify.set_mask(real_mask);
        let st = unsafe {
            NvAPI_GPU_ClockClkDomainsGetControl(self.0, ptr::from_mut(&mut verify).cast())
        };
        crate::status_result(sys::Api::NvAPI_GPU_ClockClkDomainsGetControl, st)
            .map_err(crate::Error::from)?;
        let off_now = verify.offset_khz(domain_bit).unwrap_or(i32::MIN);
        let applied_now = verify.applied(domain_bit).unwrap_or(i32::MIN);
        if off_now != offset_kHz && applied_now != offset_kHz {
            // driver did not retain — restore the original snapshot and
            // propagate a restore failure (G17: never swallow rollback errors).
            let st = unsafe {
                NvAPI_GPU_ClockClkDomainsSetControl(self.0, ptr::from_ref(&snapshot).cast())
            };
            restore_set_status(sys::Api::NvAPI_GPU_ClockClkDomainsSetControl, st)?;
            return Err(crate::Error::ArgumentRange(Default::default()));
        }
        if temporary {
            let st = unsafe {
                NvAPI_GPU_ClockClkDomainsSetControl(self.0, ptr::from_ref(&snapshot).cast())
            };
            restore_set_status(sys::Api::NvAPI_GPU_ClockClkDomainsSetControl, st)?;
            let mut restored = NV_GPU_CLOCK_CLIENT_CLK_DOMAINS_CONTROL::default();
            restored.set_mask(real_mask);
            let st = unsafe {
                NvAPI_GPU_ClockClkDomainsGetControl(self.0, ptr::from_mut(&mut restored).cast())
            };
            crate::status_result(sys::Api::NvAPI_GPU_ClockClkDomainsGetControl, st)
                .map_err(crate::Error::from)?;
            if restored.offset_khz(domain_bit) != snapshot.offset_khz(domain_bit)
                || restored.applied(domain_bit) != snapshot.applied(domain_bit)
            {
                return Err(crate::Error::ArgumentRange(Default::default()));
            }
        }
        Ok(crate::clock::ClkDomainControlEntry {
            bit: domain_bit,
            entry_type,
            value_modifiable: true,
            values_kHz: [
                verify.offset_khz(domain_bit).unwrap_or(0),
                verify.range_min(domain_bit).unwrap_or(0),
                verify.range_max(domain_bit).unwrap_or(0),
                verify.applied(domain_bit).unwrap_or(0),
                0,
                0,
                0,
                0,
            ],
        })
    }

    /// Write a signed kHz offset into one clock-domain's control record and
    /// verify the driver retained it — the private ClockClient SET_CONTROL
    /// (RM 0x2080d01c, ID 0xD14B69CF). DANGEROUS GPU clock write.
    ///
    /// Implements the article's mandated reversible recipe (xbar.txt:62-72):
    /// snapshot the ENTIRE GetControl block → version/size gate (refuse if
    /// the driver returned an unknown magic — only V2 0x261A4 and the
    /// documented V1 0x10964 are decoded for the write path) → patch a copy
    /// with the offset → SET_CONTROL → GET_CONTROL readback → verify
    /// retained → restore the snapshot on mismatch. If `temporary`, the
    /// snapshot is written back and verified restored before returning.
    ///
    /// `domain_bit` is the domain INDEX/mask-bit (XBAR=1). `slot` picks which
    /// of the record's 8 value dwords to write (V2 rec+268+4*slot); slot
    /// semantics are driver-opaque — per the article slot 0 is the signed
    /// frequency offset (kHz), neighbors are range/voltage terms. The caller
    /// owns range/offset policy (the article bounds XBAR ±60000 kHz on GB202).
    pub fn set_clk_domain_offset(
        &self,
        domain_bit: u32,
        offset_kHz: i32,
        slot: u32,
        temporary: bool,
    ) -> crate::Result<crate::clock::ClkDomainControlEntry> {
        #![allow(non_snake_case)]
        trace!(
            "gpu.set_clk_domain_offset({domain_bit}, {offset_kHz}, slot={slot}, temporary={temporary})"
        );
        if self.is_gb10_soc() {
            // GB10/GB20B: the ClockDomains control family is not verified on
            // this SoC and its PMU is fragile (zero-Xid halt on the sibling
            // MEASURE path) — refuse the write unconditionally. There is no
            // env override: write safety is not a bisection variable.
            return Err(crate::Error::Nvapi(crate::NvapiError::new(
                sys::Api::NvAPI_GPU_ClockClkDomainsSetControl,
                Status::NotSupported,
            )));
        }
        use crate::sys::api::{
            NvAPI_GPU_ClockClkDomainsGetControl, NvAPI_GPU_ClockClkDomainsSetControl,
        };
        use clock::undocumented::NV_GPU_CLOCK_CLIENT_CLK_DOMAINS_CONTROL2;

        // GET_CONTROL is MASK-SEEDED: the caller writes the controllable mask
        // at +8 to tell the driver which per-domain records to fill. Discover
        // the TRUE controllable set with a broad seed first (bits whose records
        // the driver actually fills, record type != 0), then use that real mask
        // for every subsequent GET/SET — never submit a broad seed to SET_CONTROL
        // (it would ask the driver to apply 32 records, most of them empty).
        //
        // V2 (magic 0x261A4) is preferred: it marshals the type-0x0A records
        // this driver reports. Older drivers that answer only V1 (0x10964)
        // fall through to the documented V1 protocol below.
        //
        // Mask discovery matches clk_domains_control(): 0x3FF then 0xFF,
        // then per-bit union when both broad seeds are rejected (on GB10
        // this discovers 0x1F; the write is already refused above by the
        // SoC guard, but non-GB10 strict shims need the same ladder).
        let probe = match self.clk_domains_control2_discover() {
            Some(p) if p.version.data == 0x261A4 => p,
            _ => {
                trace!("set_clk_domain_offset: V2 control unavailable; trying V1 0x10964 fallback");
                return self.set_clk_domain_offset_v1(domain_bit, offset_kHz, temporary);
            }
        };
        if slot >= 8 {
            return Err(crate::Error::ArgumentRange(sys::ArgumentRangeError::new(
                i64::from(slot),
            )));
        }
        let real_mask = probe.controllable_mask();
        if domain_bit >= 32 || real_mask & (1 << domain_bit) == 0 {
            return Err(crate::Error::ArgumentRange(sys::ArgumentRangeError::new(
                i64::from(domain_bit),
            )));
        }
        // Refuse record types the V2 protocol does not marshal (e.g. 0x02 —
        // Disp bit 6): SET_CONTROL silently drops them and the readback can
        // never match.
        let entry_type = probe.record_type(domain_bit).unwrap_or(0);
        if !crate::clock::ClkDomainControlEntry::v2_marshalable(entry_type) {
            return Err(crate::Error::Nvapi(crate::NvapiError::new(
                sys::Api::NvAPI_GPU_ClockClkDomainsSetControl,
                Status::NotSupported,
            )));
        }

        // Step 3: GET_CONTROL snapshot with the REAL controllable mask —
        // preserve the ENTIRE original block (every controllable record).
        let mut snapshot = NV_GPU_CLOCK_CLIENT_CLK_DOMAINS_CONTROL2::default();
        snapshot.set_mask(real_mask);
        let st = unsafe {
            NvAPI_GPU_ClockClkDomainsGetControl(self.0, ptr::from_mut(&mut snapshot).cast())
        };
        crate::status_result(sys::Api::NvAPI_GPU_ClockClkDomainsGetControl, st)
            .map_err(crate::Error::from)?;

        // Step 4: patch a COPY (preserve every other byte + the real mask).
        let mut modified = snapshot;
        modified
            .set_value(domain_bit, slot as usize, offset_kHz)
            .ok_or(crate::Error::VerifyMissing(
                "clk-domain control value window in V2 layout",
            ))?;

        // Step 5: SET_CONTROL (full block, real controllable mask).
        let st =
            unsafe { NvAPI_GPU_ClockClkDomainsSetControl(self.0, ptr::from_ref(&modified).cast()) };
        crate::status_result(sys::Api::NvAPI_GPU_ClockClkDomainsSetControl, st)
            .map_err(crate::Error::from)?;

        // Step 6: GET_CONTROL readback + confirm the driver retained the value.
        let mut verify = NV_GPU_CLOCK_CLIENT_CLK_DOMAINS_CONTROL2::default();
        verify.set_mask(real_mask);
        let st = unsafe {
            NvAPI_GPU_ClockClkDomainsGetControl(self.0, ptr::from_mut(&mut verify).cast())
        };
        crate::status_result(sys::Api::NvAPI_GPU_ClockClkDomainsGetControl, st)
            .map_err(crate::Error::from)?;
        let retained = verify
            .value(domain_bit, slot as usize)
            .ok_or_else(|| crate::Error::ArgumentRange(Default::default()))?;
        if retained != offset_kHz {
            // driver did not retain — restore the original snapshot and
            // propagate a restore failure (G17).
            let st = unsafe {
                NvAPI_GPU_ClockClkDomainsSetControl(self.0, ptr::from_ref(&snapshot).cast())
            };
            restore_set_status(sys::Api::NvAPI_GPU_ClockClkDomainsSetControl, st)?;
            return Err(crate::Error::ArgumentRange(Default::default()));
        }

        // Step 8 (temporary): write back the saved block + verify restored.
        // A restore SET failure is reported as RollbackFailed so callers can
        // distinguish "not retained" from "GPU may still hold the patch".
        if temporary {
            let st = unsafe {
                NvAPI_GPU_ClockClkDomainsSetControl(self.0, ptr::from_ref(&snapshot).cast())
            };
            restore_set_status(sys::Api::NvAPI_GPU_ClockClkDomainsSetControl, st)?;
            let mut restored = NV_GPU_CLOCK_CLIENT_CLK_DOMAINS_CONTROL2::default();
            restored.set_mask(real_mask);
            let st = unsafe {
                NvAPI_GPU_ClockClkDomainsGetControl(self.0, ptr::from_mut(&mut restored).cast())
            };
            crate::status_result(sys::Api::NvAPI_GPU_ClockClkDomainsGetControl, st)
                .map_err(crate::Error::from)?;
            let (after, orig) = (
                restored.value(domain_bit, slot as usize).unwrap_or(0),
                snapshot.value(domain_bit, slot as usize).unwrap_or(0),
            );
            if after != orig {
                return Err(crate::Error::ArgumentRange(Default::default()));
            }
        }

        let mut values_kHz = [0i32; 8];
        for (i, v) in values_kHz.iter_mut().enumerate() {
            *v = verify.value(domain_bit, i).unwrap_or(0);
        }
        values_kHz[slot as usize] = retained;
        Ok(crate::clock::ClkDomainControlEntry {
            bit: domain_bit,
            entry_type: verify.record_type(domain_bit).unwrap_or(0),
            // the SET guard above already refused non-marshalable types
            value_modifiable: true,
            values_kHz,
        })
    }

    // ==================================================================
    // xOCD gap-fill wrappers (2026-10-05 audit — see
    // docs/reverse-engineering/nvapi/xocd-oc-tool-audit.md §4-§6 and
    // reverse/xocd/agentA-control.md for the decomp evidence). Every write
    // below follows the house recipe: GET snapshot → patch a copy → SET →
    // fresh GET readback → restore the snapshot on any mismatch.
    // ==================================================================

    /// Mask-seeded GET_CONTROL V2 discovery: 0x3FF → 0xFF → per-bit union
    /// (resetting the buffer before every probe so rejected seeds cannot
    /// leak into the next attempt). Returns the first accepted V2 block or
    /// None (version mismatch is left to callers). The version/mask check is
    /// a caller-prefill invariant: the 621.40 handler does not write them
    /// back, so acceptance rests on status 0 plus record structure.
    fn clk_domains_control2_discover(
        &self,
    ) -> Option<clock::undocumented::NV_GPU_CLOCK_CLIENT_CLK_DOMAINS_CONTROL2> {
        use crate::sys::api::NvAPI_GPU_ClockClkDomainsGetControl;
        use clock::undocumented::NV_GPU_CLOCK_CLIENT_CLK_DOMAINS_CONTROL2;

        let try_mask = |probe: &mut NV_GPU_CLOCK_CLIENT_CLK_DOMAINS_CONTROL2, mask: u32| -> bool {
            *probe = NV_GPU_CLOCK_CLIENT_CLK_DOMAINS_CONTROL2::default();
            probe.set_mask(mask);
            let st =
                unsafe { NvAPI_GPU_ClockClkDomainsGetControl(self.0, ptr::from_mut(probe).cast()) };
            if crate::status_result(sys::Api::NvAPI_GPU_ClockClkDomainsGetControl, st).is_err() {
                return false;
            }
            clk_domains_v2_prefill_ok(probe.version.data, probe.mask(), mask)
        };
        let mut probe = NV_GPU_CLOCK_CLIENT_CLK_DOMAINS_CONTROL2::default();
        for mask in [0x3FFu32, 0xFF] {
            if try_mask(&mut probe, mask) {
                return Some(probe);
            }
        }
        let mut accepted = 0u32;
        for bit in 0..32u32 {
            if try_mask(&mut probe, 1u32 << bit) {
                accepted |= 1u32 << bit;
            }
        }
        if accepted != 0 && try_mask(&mut probe, accepted) {
            Some(probe)
        } else {
            None
        }
    }

    /// GET_CONTROL probe for the ClkDomains V2 block (mask-seeded, V2-magic
    /// gated). Shared by the typed xOCD wrappers; mirrors the probe stage of
    /// [`Self::set_clk_domain_offset`].
    fn clk_domains_control_v2_probe(
        &self,
    ) -> crate::Result<clock::undocumented::NV_GPU_CLOCK_CLIENT_CLK_DOMAINS_CONTROL2> {
        if let Some(probe) = self.clk_domains_control2_discover() {
            if probe.version.data == 0x261A4 {
                return Ok(probe);
            }
        }
        Err(crate::Error::Nvapi(crate::NvapiError::new(
            sys::Api::NvAPI_GPU_ClockClkDomainsGetControl,
            Status::NotSupported,
        )))
    }

    /// Resolve the runtime record type and both xOCD semantic slot layouts
    /// for a domain's ClkDomains V2 control record: the normal routed map
    /// (`privateId != 0`: type 0x0F → freq=VALUES[2]/volt=VALUES[4]; any
    /// other type → freq=VALUES[0]/volt=VALUES[1]) plus the shifted
    /// `privateId == 0` variant (type 0x0F → VALUES[1]/VALUES[3]; legacy
    /// freq lives at rec+264 before VALUES[]). `private_id_zero_auto_detected`
    /// is always false: resolving it needs the 0x57B5A5DF routing table, so
    /// callers must report the ambiguity or take an explicit raw slot.
    pub fn clk_domain_field_slots_info(
        &self,
        domain_bit: u32,
    ) -> crate::Result<ClkDomainFieldSlots> {
        let probe = self.clk_domains_control_v2_probe()?;
        let record_type = probe
            .record_type(domain_bit)
            .filter(|&t| t != 0)
            .ok_or_else(|| crate::Error::ArgumentRange(Default::default()))?;
        let (freq, volt) = probe
            .xocd_semantic_slots(domain_bit, false)
            .ok_or_else(|| crate::Error::ArgumentRange(Default::default()))?;
        let (pid0_freq, pid0_volt) = match probe.xocd_semantic_slots(domain_bit, true) {
            Some((f, v)) => ((f != usize::MAX).then_some(f), Some(v)),
            None => (None, None),
        };
        Ok(ClkDomainFieldSlots {
            record_type,
            freq_slot: (freq != usize::MAX).then_some(freq),
            volt_slot: volt,
            freq_slot_private_id_zero: pid0_freq,
            volt_slot_private_id_zero: pid0_volt,
            private_id_zero_auto_detected: false,
        })
    }

    /// Resolve the (freq_kHz, volt_µV) VALUES[] slot pair for a domain's
    /// control record per the xOCD field map (record-type dispatched; see
    /// sys `clk_ctrl_entry_v2_semantics`). Assumes the normal routed map
    /// (privateId != 0); the GPC-class shifted variant needs the
    /// 0x57B5A5DF routing table and is not auto-detected — use
    /// [`Self::clk_domain_field_slots_info`] when the ambiguity must be
    /// surfaced to the caller.
    pub fn clk_domain_field_slots(&self, domain_bit: u32) -> crate::Result<(usize, usize)> {
        let info = self.clk_domain_field_slots_info(domain_bit)?;
        info.freq_slot
            .map(|freq| (freq, info.volt_slot))
            .ok_or_else(|| crate::Error::ArgumentRange(Default::default()))
    }

    /// Typed per-domain frequency-offset write (kHz) — resolves the record's
    /// freq slot by type (0x0F → VALUES[2], else VALUES[0]) and routes
    /// through [`Self::set_clk_domain_offset`]'s full RMW + readback +
    /// rollback recipe. DANGEROUS GPU clock write.
    pub fn set_clk_domain_freq_offset(
        &self,
        domain_bit: u32,
        offset_khz: i32,
        temporary: bool,
    ) -> crate::Result<crate::clock::ClkDomainControlEntry> {
        trace!("gpu.set_clk_domain_freq_offset({domain_bit}, {offset_khz}, temporary={temporary})");
        let slots = self.clk_domain_field_slots(domain_bit)?;
        if slots.0 == usize::MAX {
            // privateId==0 / non-0x0F records keep freq at rec+264, outside
            // the VALUES[] window — not reachable through the slot API.
            return Err(crate::Error::ArgumentRange(Default::default()));
        }
        self.set_clk_domain_offset(domain_bit, offset_khz, slots.0 as u32, temporary)
    }

    /// Typed per-domain voltage-demand write (µV) — XBAR/SYS/VIDEO(50-series)
    /// core-rail demand offsets, xOCD `SetVoltageDemand`. Clamped to the
    /// interface-native ±500 000 µV (±500 mV) BEFORE the write; the slot is
    /// resolved by record type (0x0F → VALUES[4], else VALUES[1]). The full
    /// RMW + readback + rollback recipe applies. DANGEROUS voltage write.
    pub fn set_clk_domain_voltage_demand(
        &self,
        domain_bit: u32,
        demand_uv: i32,
        temporary: bool,
    ) -> crate::Result<crate::clock::ClkDomainControlEntry> {
        trace!(
            "gpu.set_clk_domain_voltage_demand({domain_bit}, {demand_uv} µV, temporary={temporary})"
        );
        let clamped = demand_uv.clamp(
            -clock::undocumented::clk_ctrl_entry_v2_semantics::MAX_VOLT_DEMAND_UV,
            clock::undocumented::clk_ctrl_entry_v2_semantics::MAX_VOLT_DEMAND_UV,
        );
        if clamped != demand_uv {
            warn!(
                "set_clk_domain_voltage_demand: {demand_uv} µV clamped to {clamped} µV (±500 mV)"
            );
        }
        let slots = self.clk_domain_field_slots(domain_bit)?;
        self.set_clk_domain_offset(domain_bit, clamped, slots.1 as u32, temporary)
    }

    /// GetInfo snapshot for TopRels (ID 0xE826E4F0).
    fn top_rels_info_snapshot(
        &self,
    ) -> crate::Result<clock::undocumented::NV_GPU_CLOCK_CLIENT_CLK_PROP_TOP_RELS_INFO> {
        use crate::sys::api::NvAPI_GPU_ClockClkPropTopRelsGetInfo;
        use clock::undocumented::NV_GPU_CLOCK_CLIENT_CLK_PROP_TOP_RELS_INFO;
        let mut info = NV_GPU_CLOCK_CLIENT_CLK_PROP_TOP_RELS_INFO::zeroed();
        info.version = NvVersion::with_version(clock::undocumented::clk_top_rels_info::MAGIC);
        let st = unsafe {
            NvAPI_GPU_ClockClkPropTopRelsGetInfo(self.0, ptr::from_mut(&mut info).cast())
        };
        crate::status_result(sys::Api::NvAPI_GPU_ClockClkPropTopRelsGetInfo, st)
            .map_err(crate::Error::from)?;
        Ok(info)
    }

    /// TopRels GET_CONTROL snapshot with the 256-bit seed mask derived from
    /// GetInfo. Handler 0x38db0 copies the 32-byte seed from user+4..+0x24;
    /// the seed MUST be a subset of GetInfo's mask or RM answers
    /// 0x20809083 / status 0x25 → NVAPI -1.
    fn top_rels_control_with_mask(
        &self,
        mask: &[u8; 32],
    ) -> crate::Result<clock::undocumented::NV_GPU_CLOCK_CLIENT_CLK_PROP_TOP_RELS_CONTROL> {
        use crate::sys::api::NvAPI_GPU_ClockClkPropTopRelsGetControl;
        use clock::undocumented::NV_GPU_CLOCK_CLIENT_CLK_PROP_TOP_RELS_CONTROL;
        let mut ctrl = NV_GPU_CLOCK_CLIENT_CLK_PROP_TOP_RELS_CONTROL::zeroed();
        ctrl.seed_mask_bytes(mask);
        ctrl.version = NvVersion::with_version(clock::undocumented::clk_top_rels_control::MAGIC);
        let st = unsafe {
            NvAPI_GPU_ClockClkPropTopRelsGetControl(self.0, ptr::from_mut(&mut ctrl).cast())
        };
        crate::status_result(sys::Api::NvAPI_GPU_ClockClkPropTopRelsGetControl, st)
            .map_err(crate::Error::from)?;
        Ok(ctrl)
    }

    /// TopRels GET_CONTROL snapshot with the GetInfo-derived seed mask.
    fn top_rels_control_seeded(
        &self,
    ) -> crate::Result<clock::undocumented::NV_GPU_CLOCK_CLIENT_CLK_PROP_TOP_RELS_CONTROL> {
        // NO hard gate on the GPC:XBAR record count: Blackwell carries FIVE
        // ratio records (0.8/0.9/1.2/1.5/2.0 — default + regime variants),
        // so len()==1 is a pre-Blackwell shape, not a support contract.
        let info = self.top_rels_info_snapshot()?;
        let mask = info.relation_mask_bytes();
        let count = info.relation_count();
        trace!("gpu.top_rels_control_seeded(): GetInfo relation count {count}, mask {mask:02x?}");
        if count == 0 || mask.iter().all(|&b| b == 0) {
            // Empty relation table (Windows 621.01 / pre-TopRels drivers):
            // seeding GetControl with 0 returns status 0 and an all-zero
            // buffer, which must not be reported as a valid 0.0 ratio.
            return Err(crate::Error::Nvapi(crate::NvapiError::new(
                sys::Api::NvAPI_GPU_ClockClkPropTopRelsGetControl,
                Status::NotSupported,
            )));
        }
        self.top_rels_control_with_mask(&mask)
    }

    /// Current top-relation ratio: (resolved absolute offset, raw U16.16).
    /// Semantics NOTE: our NvpwrControl RE reads this record as the GPC→XBAR
    /// ratio (Blackwell default raw 0xE660 ≈ 0.9); xOCD names the same field
    /// "MSVDD clock ratio" with a 0.7–1.2 envelope — the record-0 edge
    /// identity is board/generation-dependent (audit contradiction ③) —
    /// treat the value as "the clock-tree relation ratio" until E5 lands.
    pub fn top_rels_ratio(&self) -> crate::Result<(usize, u32)> {
        trace!("gpu.top_rels_ratio()");
        let ctrl = self.top_rels_control_seeded()?;
        ctrl.ratio_raw()
            .ok_or_else(|| crate::Error::ArgumentRange(Default::default()))
    }

    /// Write the top-relation ratio (raw U16.16) with the mandated recipe:
    /// snapshot → resolve offset → patch a COPY → SET → fresh GET →
    /// exact-dword readback → restore the full snapshot on mismatch.
    /// DANGEROUS driver-wide clock-tree write (no privilege gate).
    /// The driver-reported default GPC:XBAR ratio (GetInfo relation payload,
    /// U16.16 — 0xE660 = 0.9 on this generation). Read from the driver's own
    /// relation table rather than hard-coded, so a reset follows whatever
    /// default the SKU/driver carries. `None` when the edge is absent.
    pub fn top_rels_default_ratio(&self) -> crate::Result<Option<f64>> {
        use crate::sys::api::NvAPI_GPU_ClockClkPropTopRelsGetInfo;
        use clock::undocumented::{NV_GPU_CLOCK_CLIENT_CLK_PROP_TOP_RELS_INFO, clk_top_rels_info};
        let mut info = NV_GPU_CLOCK_CLIENT_CLK_PROP_TOP_RELS_INFO::zeroed();
        info.version = NvVersion::with_version(clk_top_rels_info::MAGIC);
        let st = unsafe {
            NvAPI_GPU_ClockClkPropTopRelsGetInfo(self.0, ptr::from_mut(&mut info).cast())
        };
        crate::status_result(sys::Api::NvAPI_GPU_ClockClkPropTopRelsGetInfo, st)?;
        Ok(info
            .find_gpc_xbar_records()
            .first()
            .and_then(|&i| info.relation_payload(i))
            .map(|p| p as f64 / 65536.0))
    }

    /// The driver-reported default ratio for one TopRels relation index
    /// (GetInfo relation payload, U16.16).
    pub fn top_rels_default_ratio_at(&self, idx: usize) -> crate::Result<Option<u32>> {
        use crate::sys::api::NvAPI_GPU_ClockClkPropTopRelsGetInfo;
        use clock::undocumented::{NV_GPU_CLOCK_CLIENT_CLK_PROP_TOP_RELS_INFO, clk_top_rels_info};
        let mut info = NV_GPU_CLOCK_CLIENT_CLK_PROP_TOP_RELS_INFO::zeroed();
        info.version = NvVersion::with_version(clk_top_rels_info::MAGIC);
        let st = unsafe {
            NvAPI_GPU_ClockClkPropTopRelsGetInfo(self.0, ptr::from_mut(&mut info).cast())
        };
        crate::status_result(sys::Api::NvAPI_GPU_ClockClkPropTopRelsGetInfo, st)?;
        Ok(info.relation_payload(idx))
    }

    /// Enumerate the TopRels relation table (GetInfo): every populated
    /// relation with its index, (src, dst) domains, direction flag, and
    /// default payload (the relation's initial ratio when it carries one).
    #[allow(clippy::type_complexity)]
    pub fn top_rels_relations(&self) -> crate::Result<Vec<(usize, u32, u32, u32, u32)>> {
        use crate::sys::api::NvAPI_GPU_ClockClkPropTopRelsGetInfo;
        use clock::undocumented::{NV_GPU_CLOCK_CLIENT_CLK_PROP_TOP_RELS_INFO, clk_top_rels_info};
        let mut info = NV_GPU_CLOCK_CLIENT_CLK_PROP_TOP_RELS_INFO::zeroed();
        info.version = NvVersion::with_version(clk_top_rels_info::MAGIC);
        let st = unsafe {
            NvAPI_GPU_ClockClkPropTopRelsGetInfo(self.0, ptr::from_mut(&mut info).cast())
        };
        crate::status_result(sys::Api::NvAPI_GPU_ClockClkPropTopRelsGetInfo, st)?;
        let mut out = Vec::new();
        for i in 0..255usize {
            if info.relation_masked(i) != Some(true) {
                continue;
            }
            let raw = info.relation_raw_bytes(i).unwrap_or([0; 3]);
            out.push((
                i,
                raw[0] as u32,
                raw[1] as u32,
                raw[2] as u32,
                info.relation_payload(i).unwrap_or(0),
            ));
        }
        Ok(out)
    }

    /// Read one TopRels control record's ratio dword (raw U16.16) at
    /// relation index `idx`. Seed d0 covers the base relations plus `idx`.
    pub fn top_rels_ratio_at(&self, idx: usize) -> crate::Result<Option<u32>> {
        use clock::undocumented::clk_top_rels_control;
        if idx >= 255 {
            return Err(crate::Error::ArgumentRange(Default::default()));
        }
        // Derive the GET_CONTROL seed from GetInfo's populated-relation
        // mask (live GB10: 0x7F). Seeding 0xFF/0xFF|bit is rejected with RM
        // 0x20809083 status 0x25 → NVAPI -1. If the requested relation is
        // not present in GetInfo, there is nothing to read.
        let info = self.top_rels_info_snapshot()?;
        let mask = info.relation_mask_bytes();
        if info.relation_masked(idx) != Some(true) {
            return Ok(None);
        }
        let ctl = self.top_rels_control_with_mask(&mask)?;
        // Ratio dword: ABS 0x68 + i*0x108 (live-pinned on GB10 rows
        // 0,3,4,5,6 = 0xE660/0xCCC0/0x20000/0x13330/0x18000). RECORDS+
        // REC_RATIO (0xCC) reads 0 — wrong plane.
        let off = clk_top_rels_control::REC_RATIO + idx * clk_top_rels_control::RECORD_STRIDE - 4; // rest begins at +4
        Ok(ctl
            .rest
            .get(off..off + 4)
            .and_then(|s| s.try_into().ok())
            .map(u32::from_le_bytes))
    }

    /// Write one TopRels control record's ratio dword at relation index
    /// `idx` with GET -> SET -> readback verification and best-effort
    /// restore on readback mismatch. Returns the landed value.
    pub fn set_top_rels_ratio_at(&self, idx: usize, raw: u32) -> crate::Result<Option<u32>> {
        use crate::sys::api::{
            NvAPI_GPU_ClockClkPropTopRelsGetControl, NvAPI_GPU_ClockClkPropTopRelsSetControl,
        };
        use clock::undocumented::NV_GPU_CLOCK_CLIENT_CLK_PROP_TOP_RELS_CONTROL;
        use clock::undocumented::clk_top_rels_control;
        if idx >= 255 || raw == 0 || raw > clk_top_rels_control::MAX_SANE_RAW {
            return Err(crate::Error::ArgumentRange(Default::default()));
        }
        if self.is_gb10_soc() {
            // TopRels SET_CONTROL has no privilege gate in the driver and is
            // unverified on GB10/GB20B — refuse the clock-tree write.
            return Err(crate::Error::Nvapi(crate::NvapiError::new(
                sys::Api::NvAPI_GPU_ClockClkPropTopRelsSetControl,
                Status::NotSupported,
            )));
        }
        // Seed derived from GetInfo's populated mask (subset rule).
        let info = self.top_rels_info_snapshot()?;
        let mask = info.relation_mask_bytes();
        if info.relation_masked(idx) != Some(true) {
            return Err(crate::Error::ArgumentRange(Default::default()));
        }
        let seeded = || -> crate::Result<NV_GPU_CLOCK_CLIENT_CLK_PROP_TOP_RELS_CONTROL> {
            self.top_rels_control_with_mask(&mask)
        };
        let before = seeded()?;

        // SET base = the GET snapshot (never a zero template — a mostly-zero
        // control body is rejected with -1; the proven slot-0 recipe).
        // Ratio dword ABS 0x68 + i*0x108 (live-pinned; see top_rels_ratio_at)
        // — patching the rec+0x64 TAG plane was the original -1 regression.
        let off = clk_top_rels_control::REC_RATIO + idx * clk_top_rels_control::RECORD_STRIDE - 4; // rest begins at +4
        let mut modified = before;
        modified.rest[off..off + 4].copy_from_slice(&raw.to_le_bytes());
        let st = unsafe {
            NvAPI_GPU_ClockClkPropTopRelsSetControl(self.0, ptr::from_ref(&modified).cast())
        };

        // Judge by READBACK, not the SET status: 580.173.02 has been observed
        // to land the ratio verbatim AND answer -1 (operator live 2026-10-12,
        // 0.8 -> rc -1 -> fresh GET 0xCCCD). A non-zero rc with a matching
        // readback is an applied write.
        let mut verify = seeded()?;
        let vst = unsafe {
            NvAPI_GPU_ClockClkPropTopRelsGetControl(self.0, ptr::from_mut(&mut verify).cast())
        };
        let landed = if vst == 0 {
            u32::from_le_bytes(verify.rest[off..off + 4].try_into().unwrap())
        } else {
            raw.wrapping_sub(1) // force mismatch on verify failure
        };
        if landed != raw {
            if st != 0 {
                // refused AND not retained — surface the driver's verdict
                crate::status_result(sys::Api::NvAPI_GPU_ClockClkPropTopRelsSetControl, st)?;
            }
            // rc 0 but not retained — restore the original snapshot and
            // propagate a restore failure (G17).
            let restore_status = unsafe {
                NvAPI_GPU_ClockClkPropTopRelsSetControl(self.0, ptr::from_ref(&before).cast())
            };
            restore_set_status(
                sys::Api::NvAPI_GPU_ClockClkPropTopRelsSetControl,
                restore_status,
            )?;
            return Ok(None);
        }
        Ok(Some(landed))
    }

    pub fn set_top_rels_ratio_raw(&self, raw: u32) -> crate::Result<u32> {
        trace!("gpu.set_top_rels_ratio_raw({raw:#x})");
        use crate::sys::api::NvAPI_GPU_ClockClkPropTopRelsSetControl;
        if raw == 0 || raw > clock::undocumented::clk_top_rels_control::MAX_SANE_RAW {
            return Err(crate::Error::ArgumentRange(Default::default()));
        }
        if self.is_gb10_soc() {
            return Err(crate::Error::Nvapi(crate::NvapiError::new(
                sys::Api::NvAPI_GPU_ClockClkPropTopRelsSetControl,
                Status::NotSupported,
            )));
        }
        let snapshot = self.top_rels_control_seeded()?;
        let (off, current) = snapshot
            .ratio_raw()
            .ok_or_else(|| crate::Error::ArgumentRange(Default::default()))?;
        if current == raw {
            return Ok(raw);
        }
        let mut modified = snapshot;
        modified
            .set_ratio_raw(off, raw)
            .ok_or_else(|| crate::Error::ArgumentRange(Default::default()))?;
        let st = unsafe {
            NvAPI_GPU_ClockClkPropTopRelsSetControl(self.0, ptr::from_ref(&modified).cast())
        };
        crate::status_result(sys::Api::NvAPI_GPU_ClockClkPropTopRelsSetControl, st)
            .map_err(crate::Error::from)?;

        let verify = self.top_rels_control_seeded()?;
        let readback = verify.u32_at(off);
        if readback != Some(raw) {
            // driver did not retain — restore the original snapshot and
            // propagate a restore failure (G17).
            let restore_status = unsafe {
                NvAPI_GPU_ClockClkPropTopRelsSetControl(self.0, ptr::from_ref(&snapshot).cast())
            };
            restore_set_status(
                sys::Api::NvAPI_GPU_ClockClkPropTopRelsSetControl,
                restore_status,
            )?;
            return Err(crate::Error::ArgumentRange(Default::default()));
        }
        Ok(raw)
    }

    /// Ratio convenience wrapper over [`Self::set_top_rels_ratio_raw`]:
    /// clamps to xOCD's hard envelope 0.7..=1.2, encodes U16.16 (0.9 keeps
    /// the exact hardware literal 0xE660), returns the readback as f64.
    pub fn set_top_rels_ratio(&self, ratio: f64) -> crate::Result<f64> {
        trace!("gpu.set_top_rels_ratio({ratio})");
        if !(0.7..=1.2).contains(&ratio) {
            return Err(crate::Error::ArgumentRange(Default::default()));
        }
        let raw =
            clock::undocumented::NV_GPU_CLOCK_CLIENT_CLK_PROP_TOP_RELS_CONTROL::encode_ratio(ratio)
                .ok_or_else(|| crate::Error::ArgumentRange(Default::default()))?;
        let readback = self.set_top_rels_ratio_raw(raw)?;
        Ok(readback as f64 / 65536.0)
    }

    /// Public Pstates20 GET for one explicit version tier: V2(3), V2(2), or
    /// V1(1) 0x11C94 (7316 B). The V1 response is normalized into the V2
    /// wrapper's leading `v1` block so callers can share indexing logic while
    /// [`Self::pstates20_set_ver`] sends the exact V1 ABI when needed.
    fn pstates20_get_ver(
        &self,
        ver: u16,
    ) -> crate::NvapiResult<pstate::NV_GPU_PERF_PSTATES20_INFO> {
        if ver == 1 {
            let mut raw = unsafe { std::mem::zeroed::<pstate::NV_GPU_PERF_PSTATES20_INFO_V1>() };
            raw.version = NvVersion::new(size_of::<pstate::NV_GPU_PERF_PSTATES20_INFO_V1>(), 1);
            let st =
                unsafe { sys::api::NvAPI_GPU_GetPstates20(self.0, ptr::from_mut(&mut raw).cast()) };
            crate::status_result(sys::Api::NvAPI_GPU_GetPstates20, st)?;
            let mut out = unsafe { std::mem::zeroed::<pstate::NV_GPU_PERF_PSTATES20_INFO>() };
            out.v1 = raw;
            return Ok(out);
        }
        let mut raw = unsafe { std::mem::zeroed::<pstate::NV_GPU_PERF_PSTATES20_INFO>() };
        raw.version = NvVersion::new(size_of::<pstate::NV_GPU_PERF_PSTATES20_INFO>(), ver);
        let st =
            unsafe { sys::api::NvAPI_GPU_GetPstates20(self.0, ptr::from_mut(&mut raw).cast()) };
        crate::status_result(sys::Api::NvAPI_GPU_GetPstates20, st)?;
        Ok(raw)
    }

    /// Build the V1 (0x11C94, 7316 B) request from a V2/V1 wrapper: identical
    /// pstate/clock records, NO over-voltage tail (`voltages` is V2-only).
    fn pstates20_v1_request(
        info: &pstate::NV_GPU_PERF_PSTATES20_INFO,
    ) -> pstate::NV_GPU_PERF_PSTATES20_INFO_V1 {
        let mut v1 = info.v1;
        v1.version = NvVersion::new(size_of::<pstate::NV_GPU_PERF_PSTATES20_INFO_V1>(), 1);
        v1
    }

    /// SET Pstates20 using the same explicit version tier that GET accepted.
    /// V2 tiers send 7416 B (`0x31CF8`/`0x21CF8`); V1 sends the 7316 B
    /// `0x11C94` request with no voltage array.
    fn pstates20_set_ver(
        &self,
        info: &pstate::NV_GPU_PERF_PSTATES20_INFO,
        ver: u16,
    ) -> crate::NvapiResult<()> {
        if ver == 1 {
            let v1 = Self::pstates20_v1_request(info);
            let st = unsafe { sys::api::NvAPI_GPU_SetPstates20(self.0, ptr::from_ref(&v1).cast()) };
            crate::status_result(sys::Api::NvAPI_GPU_SetPstates20, st)
        } else {
            let mut v2 = *info;
            v2.version = NvVersion::new(size_of::<pstate::NV_GPU_PERF_PSTATES20_INFO>(), ver);
            let st = unsafe { sys::api::NvAPI_GPU_SetPstates20(self.0, ptr::from_ref(&v2).cast()) };
            crate::status_result(sys::Api::NvAPI_GPU_SetPstates20, st)
        }
    }

    /// Public Pstates20 GET with the version cascade, returning the raw
    /// struct + the version stamp the driver accepted (3 = 0x31CF8, 2 =
    /// 0x21CF8, 1 = 0x11C94 V1). Mirrors [`Self::pstates`] stamping.
    fn pstates20_raw_stamped(&self) -> crate::Result<(pstate::NV_GPU_PERF_PSTATES20_INFO, u16)> {
        let mut last = Status::NotSupported;
        for ver in [3u16, 2u16, 1u16] {
            match self.pstates20_get_ver(ver) {
                Ok(raw) => return Ok((raw, ver)),
                Err(e) => last = e.status,
            }
        }
        Err(crate::Error::Nvapi(crate::NvapiError::new(
            sys::Api::NvAPI_GPU_GetPstates20,
            last,
        )))
    }

    /// Write one Pstate-20 clock delta via the public SetPstates20 RMW
    /// (xOCD `ApplyClockOffset` NVAPI fallback; RTX 50 core path). `pstate_index`
    /// is the 0-based record (P0 = 0), `domain` the public clock domain
    /// (GPC=0 / MEM=4 / PROC=7 / VIDEO=8). GET (stamp cascade) → locate the
    /// record's domain entry → clamp into its reported [min,max] → patch →
    /// SET with the SAME stamp → fresh GET readback → restore on mismatch.
    /// DANGEROUS clock write.
    pub fn set_pstate_clock_offset(
        &self,
        pstate_index: usize,
        domain: ClockDomain,
        delta_khz: i32,
    ) -> crate::Result<i32> {
        trace!("gpu.set_pstate_clock_offset(pstate[{pstate_index}], {domain:?}, {delta_khz} kHz)");
        let (snapshot, ver) = self.pstates20_raw_stamped()?;
        if pstate_index >= snapshot.numPstates as usize {
            return Err(crate::Error::ArgumentRange(Default::default()));
        }
        let rec = &snapshot.pstates[pstate_index];
        let entry = rec
            .clocks
            .iter()
            .take(snapshot.numClocks as usize)
            .find(|c| c.domainId.repr() == domain.repr())
            .ok_or_else(|| crate::Error::ArgumentRange(Default::default()))?;
        let lo = entry.freqDelta_kHz.min;
        let hi = entry.freqDelta_kHz.max;
        let clamped = if hi > lo {
            delta_khz.clamp(lo, hi)
        } else {
            delta_khz
        };

        let mut modified = snapshot;
        let entry = modified.pstates[pstate_index]
            .clocks
            .iter_mut()
            .find(|c| c.domainId.repr() == domain.repr())
            .ok_or_else(|| crate::Error::ArgumentRange(Default::default()))?;
        entry.freqDelta_kHz.value = clamped;

        self.pstates20_set_ver(&modified, ver)
            .map_err(crate::Error::from)?;

        // Readback with the SAME stamp that GET/SET accepted.
        let verify = self.pstates20_get_ver(ver).map_err(crate::Error::from)?;
        let retained = verify
            .pstates
            .get(pstate_index)
            .and_then(|rec| {
                rec.clocks
                    .iter()
                    .take(verify.numClocks as usize)
                    .find(|c| c.domainId.repr() == domain.repr())
            })
            .map(|c| c.freqDelta_kHz.value);
        match retained {
            Some(v) if v == clamped => Ok(v),
            _ => {
                // driver did not retain — restore the original snapshot via
                // the same version tier, propagating a restore failure (G17).
                let restore = self.pstates20_set_ver(&snapshot, ver);
                match restore {
                    Ok(()) => Err(crate::Error::ArgumentRange(Default::default())),
                    Err(restore_err) => {
                        warn!("set_pstate_clock_offset: rollback failed: {restore_err}");
                        Err(rollback_failed(crate::Error::from(restore_err)))
                    }
                }
            }
        }
    }

    /// xOCD `ReferenceClock` isolated-P0 template write (RTX 50 core-clock
    /// path, `ReferenceClock.cs`): a MINIMAL Pstates20 v2 request —
    /// numPstates=1, numClocks=1, numBaseVoltages=0, P0 record holding ONE
    /// clock entry — that the driver applies to P0 without touching the
    /// other pstates. No RMW (the template IS the request); verify with
    /// [`Self::pstates`]/[`Self::set_pstate_clock_offset`] readback.
    /// DANGEROUS clock write.
    pub fn set_p0_reference_clock_isolated(
        &self,
        domain: ClockDomain,
        clock_type_single: bool,
        value_khz: i32,
        min_khz: i32,
        max_khz: i32,
    ) -> crate::NvapiResult<()> {
        trace!(
            "gpu.set_p0_reference_clock_isolated({domain:?}, single={clock_type_single}, {value_khz} kHz [{min_khz},{max_khz}])"
        );
        use crate::sys::api::NvAPI_GPU_SetPstates20;
        use pstate::{
            NV_GPU_PERF_PSTATE20_CLOCK_TYPE_ID, NV_GPU_PERF_PSTATES20_PARAM_DELTA,
            NV_GPU_PERF_PSTATES20_PSTATE, NV_GPU_PSTATE20_CLOCK_ENTRY_V1,
        };

        let mut req = unsafe { std::mem::zeroed::<pstate::NV_GPU_PERF_PSTATES20_INFO>() };
        req.version = NvVersion::new(size_of::<pstate::NV_GPU_PERF_PSTATES20_INFO>(), 2);
        req.numPstates = 1;
        req.numClocks = 1;
        req.numBaseVoltages = 0;
        let mut rec: NV_GPU_PERF_PSTATES20_PSTATE = unsafe { std::mem::zeroed() };
        rec.pstateId = pstate::NV_GPU_PERF_PSTATE_ID::P0;
        rec.bIsEditable = true.into();
        rec.clocks[0] = NV_GPU_PSTATE20_CLOCK_ENTRY_V1 {
            domainId: domain.into(),
            typeId: if clock_type_single {
                NV_GPU_PERF_PSTATE20_CLOCK_TYPE_ID::Single
            } else {
                NV_GPU_PERF_PSTATE20_CLOCK_TYPE_ID::Range
            },
            bIsEditable: true.into(),
            freqDelta_kHz: NV_GPU_PERF_PSTATES20_PARAM_DELTA {
                value: value_khz,
                min: min_khz,
                max: max_khz,
            },
            data: unsafe { std::mem::zeroed() },
        };
        req.pstates[0] = rec;
        let st = unsafe { NvAPI_GPU_SetPstates20(self.0, ptr::from_ref(&req).cast()) };
        match crate::status_result(sys::Api::NvAPI_GPU_SetPstates20, st) {
            Ok(()) => Ok(()),
            Err(e) if e.status == Status::IncompatibleStructVersion => {
                // V1 fallback (0x11C94): same pstate/clock records, no
                // over-voltage array.
                let mut v1 = unsafe { std::mem::zeroed::<pstate::NV_GPU_PERF_PSTATES20_INFO_V1>() };
                v1.version = NvVersion::new(size_of::<pstate::NV_GPU_PERF_PSTATES20_INFO_V1>(), 1);
                v1.bIsEditable = req.bIsEditable;
                v1.numPstates = req.numPstates;
                v1.numClocks = req.numClocks;
                v1.numBaseVoltages = req.numBaseVoltages;
                v1.pstates[0] = rec;
                let st = unsafe { NvAPI_GPU_SetPstates20(self.0, ptr::from_ref(&v1).cast()) };
                crate::status_result(sys::Api::NvAPI_GPU_SetPstates20, st)
            }
            Err(e) => Err(e),
        }
    }

    /// OCP / power-channel policy descriptors (xOCD info v4, stamp
    /// (4<<16)+2672 = 264816). Same ID family as [`Self::tgp_watt_range`]
    /// (0x67F31384) but the xOCD layout: per-channel
    /// (policyId, subtype, min, default, max) with raw mA on the
    /// policyId-19 OCP channels. Empty on cards/drivers without the table.
    pub fn power_channel_policies(&self) -> crate::Result<Vec<crate::power::PowerChannelPolicy>> {
        trace!("gpu.power_channel_policies()");
        use crate::sys::api::NvAPI_GPU_ClientPowerPoliciesGetInfoPrivate;
        use power::undocumented::NV_GPU_CLIENT_POWER_CHANNELS_INFO;

        let mut buf: Vec<u8> = vec![0u8; std::mem::size_of::<NV_GPU_CLIENT_POWER_CHANNELS_INFO>()];
        let ver = <NV_GPU_CLIENT_POWER_CHANNELS_INFO as sys::nvapi::StructVersion>::NVAPI_VERSION;
        buf[..4].copy_from_slice(&ver.data.to_ne_bytes());
        unsafe {
            let status =
                NvAPI_GPU_ClientPowerPoliciesGetInfoPrivate(self.0, buf.as_mut_ptr() as *mut _);
            crate::status_result(
                sys::Api::NvAPI_GPU_ClientPowerPoliciesGetInfoPrivate,
                status,
            )
            .map_err(crate::Error::from)?;
        }
        let info = unsafe { &*(buf.as_ptr() as *const NV_GPU_CLIENT_POWER_CHANNELS_INFO) };
        let mut out = Vec::new();
        // The v4 converter materializes only 16 entries (bits 0..=15, stride
        // 88, base 56) while copying the full 32-bit mask. Keep bit 15 (P100
        // 0xc49f) but ignore higher mask bits: 621.40 AD107 sets bits 16/18
        // with no backing entry, which previously emitted phantom zeroed rows.
        for bit in 0..power::undocumented::power_channels_info_v4::MATERIALIZED_ENTRIES as u32 {
            if info.mask & (1 << bit) == 0 {
                continue;
            }
            let (policy_id, subtype) = info
                .channel_id(bit as usize)
                .ok_or_else(|| crate::Error::ArgumentRange(Default::default()))?;
            let (min_raw, default_raw, max_raw) = info
                .channel_range(bit as usize)
                .ok_or_else(|| crate::Error::ArgumentRange(Default::default()))?;
            out.push(crate::power::PowerChannelPolicy {
                index: bit,
                policy_id,
                subtype,
                min_raw,
                default_raw,
                max_raw,
            });
        }
        Ok(out)
    }

    /// Locate the NVVDD / MSVDD OCP channels in
    /// [`Self::power_channel_policies`] — exact (19,13)/(19,12) first,
    /// legacy (13,19)/(14,19) fallback (xOCD `ParsePowerChannelPolicies`).
    pub fn ocp_channels(
        &self,
    ) -> crate::Result<(
        Option<crate::power::PowerChannelPolicy>,
        Option<crate::power::PowerChannelPolicy>,
    )> {
        use power::undocumented::power_channels_info_v4;
        let all = self.power_channel_policies()?;
        let pick = |ids: &[(u32, u32)]| {
            ids.iter().find_map(|id| {
                // identity must resolve to exactly one row — duplicate
                // (policy_id, subtype) pairs exist (live GB10) and picking the
                // first match would alias an arbitrary row.
                let mut matches = all.iter().filter(|c| (c.policy_id, c.subtype) == *id);
                let first = matches.next()?;
                if matches.next().is_some() {
                    return None;
                }
                Some(*first)
            })
        };
        Ok((
            pick(&[
                power_channels_info_v4::OCP_NVVDD,
                power_channels_info_v4::OCP_NVVDD_AMPERE,
                power_channels_info_v4::OCP_NVVDD_TURING,
            ]),
            pick(&[
                power_channels_info_v4::OCP_MSVDD,
                power_channels_info_v4::OCP_MSVDD_LEGACY,
            ]),
        ))
    }

    /// Raw GET of the power-channel control block (0x8B3E7343, xOCD compact
    /// stamp 0x0001_0A4C = v1|2636 — NOT 0x0010_0A4C, see
    /// `NV_GPU_CLIENT_TGP_WATT_STATUS_10A4C_V1::STAMP`). The driver fills
    /// only the entries whose mask bits are set on the way in, and a seed
    /// with bits the card does not populate draws a refusal (-1) — xOCD
    /// seeds the info-returned mask before every control GET), so the GET
    /// is seeded with the union of the policy indices. Values are returned
    /// in `policies` order, each read from its own index's control entry;
    /// `compact_geometry` says which offset map the
    /// driver filled (true = xOCD 40B stride, false = R465 136B stride,
    /// None = ambiguous — see
    /// `NV_GPU_CLIENT_TGP_WATT_STATUS_10A4C_V1::detect_compact_geometry`).
    pub fn power_channel_control(
        &self,
        policies: &[crate::power::PowerChannelPolicy],
    ) -> crate::Result<(Vec<u32>, Option<bool>)> {
        trace!("gpu.power_channel_control({} policies)", policies.len());
        use crate::sys::api::NvAPI_GPU_ClientTgpWattGetStatus;
        use power::undocumented::NV_GPU_CLIENT_TGP_WATT_STATUS_10A4C_V1;

        let mut buf: Vec<u8> =
            vec![0u8; std::mem::size_of::<NV_GPU_CLIENT_TGP_WATT_STATUS_10A4C_V1>()];
        buf[..4].copy_from_slice(&NV_GPU_CLIENT_TGP_WATT_STATUS_10A4C_V1::STAMP.to_ne_bytes());
        let seed = policies
            .iter()
            .fold(0u32, |m, p| m | (1u32 << (p.index & 31)));
        buf[4..8].copy_from_slice(&seed.to_ne_bytes());
        unsafe {
            let status = NvAPI_GPU_ClientTgpWattGetStatus(self.0, buf.as_mut_ptr() as *mut _);
            crate::status_result(sys::Api::NvAPI_GPU_ClientTgpWattGetStatus, status)
                .map_err(crate::Error::from)?;
        }
        let ctrl = unsafe { &*(buf.as_ptr() as *const NV_GPU_CLIENT_TGP_WATT_STATUS_10A4C_V1) };
        // (entry index, min, default, max) — control entry i belongs to info
        // entry i, and the populated set can have mask gaps, so rows are
        // keyed by the policy index rather than positionally.
        let rows: Vec<(usize, u32, u32, u32)> = policies
            .iter()
            .map(|p| (p.index as usize, p.min_raw, p.default_raw, p.max_raw))
            .collect();
        let compact = ctrl.detect_compact_geometry(&rows);
        let values = match compact {
            Some(false) => policies
                .iter()
                .map(|p| ctrl.power_mw(p.index as usize).unwrap_or(0xFFFF_FFFF))
                .collect(),
            // compact (Some(true)) and the ambiguous fallback both read the
            // xOCD geometry
            _ => policies
                .iter()
                .map(|p| {
                    ctrl.channel_value_compact(p.index as usize)
                        .unwrap_or(0xFFFF_FFFF)
                })
                .collect(),
        };
        Ok((values, compact))
    }

    /// Write one power-channel control value **by its unique info-table
    /// index** (raw driver unit: mA on OCP current channels, mW on the
    /// board-power row). The index is the info-mask bit position reported by
    /// [`Self::power_channel_policies`] / `get-pwr-cur-info` and is the
    /// unique key of the table: `(policy_id, subtype)` is NOT unique on every
    /// platform (live GB10/GB20B 2026-12-15: `(19,8)` sits at bits 5 and 11
    /// and `(19,9)` at 6 and 12 — the NVAPI info view omits the RM-side
    /// domain field), so an identity lookup can silently hit the wrong row.
    /// Applies the xOCD RMW recipe mirroring non-50 `SetPowerChannelLimit`:
    /// info (index lookup + [min,max] clamp) → mask-seeded GET control
    /// (stamp 0x0001_0A4C) → geometry-detect → patch value, write mask =
    /// exactly `1<<index` → SET (0xAFFC2279) → mask-seeded GET readback →
    /// SET-restore on mismatch. The xOCD hard clamp 1000..=5001000 mA
    /// applies to the OCP current identities. DANGEROUS protection-limit
    /// write — raising an OCP ceiling disables a safety net; the caller owns
    /// the risk.
    pub fn set_power_channel_index(&self, index: u32, value_raw: u32) -> crate::Result<u32> {
        trace!("gpu.set_power_channel_index({index}, {value_raw} raw)");
        use power::undocumented::power_channels_info_v4;

        let all = self.power_channel_policies()?;
        let policy = all
            .iter()
            .find(|p| p.index == index)
            .ok_or_else(|| crate::Error::ArgumentRange(Default::default()))?;
        // F32: guard ALL current-like rows, not just the five fixed OCP
        // identities. GB10 current rails (25,10)/(25,12) carry min_raw==1
        // and previously slipped past this clamp, allowing 0/1 mA/u32::MAX
        // writes. `accepts_write_raw` also keeps u32::MAX rejected for every
        // current row (it is not a "no limit" escape there).
        if !policy.accepts_write_raw(value_raw) {
            return Err(crate::Error::ArgumentRange(Default::default()));
        }
        let _ = power_channels_info_v4::OCP_NVVDD;
        self.set_channel_raw_core(&all, index as usize, value_raw)
    }

    /// Legacy identity-keyed write — refuses when `(policy_id, subtype)`
    /// does not resolve to exactly ONE populated row (0 matches or ambiguous
    /// duplicates such as GB10's `(19,8)`/`(19,9)` pairs both return
    /// `ArgumentRange`). Prefer [`Self::set_power_channel_index`].
    pub fn set_power_channel_value(
        &self,
        policy_id: u32,
        subtype: u32,
        value_raw: u32,
    ) -> crate::Result<u32> {
        trace!("gpu.set_power_channel_value(({policy_id},{subtype}), {value_raw} raw)");
        let all = self.power_channel_policies()?;
        let mut matches = all
            .iter()
            .filter(|p| (p.policy_id, p.subtype) == (policy_id, subtype));
        let Some(first) = matches.next() else {
            return Err(crate::Error::ArgumentRange(Default::default()));
        };
        if matches.next().is_some() {
            // Ambiguous identity — an index-keyed write is required.
            return Err(crate::Error::ArgumentRange(Default::default()));
        }
        self.set_power_channel_index(first.index, value_raw)
    }

    /// Shared compact-table write core for the 0x8B3E7343/0xAFFC2279 power
    /// channel table — the xOCD non-50 `SetPowerChannelLimit` recipe:
    /// mask-seeded compact GET (stamp `0x0001_0A4C`) → geometry-detect →
    /// patch `value_raw` at entry `index`, write mask = exactly `1<<index` →
    /// SET → mask-seeded GET readback → SET-restore on mismatch. This is the
    /// single write path for BOTH the OCP/board rows
    /// ([`Self::set_power_channel_index`]) and the TGP slider
    /// ([`Self::set_tgp_watt`]) — the compact view is the more widely
    /// accepted stamp (R465+), where the wide 0x12720 view is 538+ only.
    ///
    /// `value_raw` is clamped to the row's driver `[min,max]` window; raw 0
    /// and `u32::MAX` are refused for every row (sentinel values are not
    /// valid ordinary writes). `all` must be the current
    /// [`Self::power_channel_policies`] snapshot.
    fn set_channel_raw_core(
        &self,
        all: &[crate::power::PowerChannelPolicy],
        index: usize,
        value_raw: u32,
    ) -> crate::Result<u32> {
        use crate::sys::api::{NvAPI_GPU_ClientTgpWattGetStatus, NvAPI_GPU_ClientTgpWattSetStatus};
        use power::undocumented::NV_GPU_CLIENT_TGP_WATT_STATUS_10A4C_V1;
        let arg = || crate::Error::ArgumentRange(Default::default());
        if index >= 32 {
            return Err(arg());
        }

        let policy = all
            .iter()
            .find(|p| p.index as usize == index)
            .ok_or_else(arg)?;
        // F32: current rows must obey the OCP hard clamp even when reached
        // through the shared core (set_tgp_watt) — 0/1 mA/u32::MAX must not
        // be clamped up to 1 or accepted as the non-current sentinel. The
        // same gate refuses 0/u32::MAX on non-current power rows, including
        // GB10 rows 11/12 whose min_raw is 0.
        if !policy.accepts_write_raw(value_raw) {
            return Err(arg());
        }
        if policy.max_raw < policy.min_raw {
            return Err(arg());
        }
        let clamped = value_raw.clamp(policy.min_raw, policy.max_raw);
        if clamped == 0 || clamped == u32::MAX {
            return Err(arg());
        }
        if clamped != value_raw {
            warn!(
                "set_channel_raw_core: {value_raw} clamped to {clamped} (driver [{},{}])",
                policy.min_raw, policy.max_raw
            );
        }

        // GET control snapshot — mask-seeded with the union of the policy
        // indices, mirroring xOCD (the driver fills only masked entries;
        // an unseeded GET comes back an all-zero payload).
        let seed = all.iter().fold(0u32, |m, p| m | (1u32 << (p.index & 31)));
        let mut buf: Vec<u8> =
            vec![0u8; std::mem::size_of::<NV_GPU_CLIENT_TGP_WATT_STATUS_10A4C_V1>()];
        buf[..4].copy_from_slice(&NV_GPU_CLIENT_TGP_WATT_STATUS_10A4C_V1::STAMP.to_ne_bytes());
        buf[4..8].copy_from_slice(&seed.to_ne_bytes());
        unsafe {
            let status = NvAPI_GPU_ClientTgpWattGetStatus(self.0, buf.as_mut_ptr() as *mut _);
            crate::status_result(sys::Api::NvAPI_GPU_ClientTgpWattGetStatus, status)
                .map_err(crate::Error::from)?;
        }
        let snapshot: &NV_GPU_CLIENT_TGP_WATT_STATUS_10A4C_V1 =
            unsafe { &*(buf.as_ptr() as *const _) };
        // index-keyed (entry index, min, default, max) rows — see
        // `power_channel_control` for why position is not the key.
        let rows: Vec<(usize, u32, u32, u32)> = all
            .iter()
            .map(|p| (p.index as usize, p.min_raw, p.default_raw, p.max_raw))
            .collect();
        let compact = snapshot.detect_compact_geometry(&rows).ok_or_else(arg)?;

        // patch a copy at the detected geometry; the write mask goes to
        // exactly the target entry's bit (xOCD `WriteMask` non-50 contract,
        // 1<<index), replacing the GET seed.
        let mut modified_buf = buf.clone();
        if compact {
            let modified: &mut NV_GPU_CLIENT_TGP_WATT_STATUS_10A4C_V1 =
                unsafe { &mut *(modified_buf.as_mut_ptr() as *mut _) };
            modified.set_channel_value_compact(index, clamped);
        } else {
            let off = <NV_GPU_CLIENT_TGP_WATT_STATUS_10A4C_V1>::ENTRY_BASE
                + <NV_GPU_CLIENT_TGP_WATT_STATUS_10A4C_V1>::ENTRY_STRIDE * index
                + <NV_GPU_CLIENT_TGP_WATT_STATUS_10A4C_V1>::ENTRY_MW_OFF
                - 8;
            let slot = modified_buf.get_mut(off..off + 4).ok_or_else(arg)?;
            slot.copy_from_slice(&clamped.to_le_bytes());
        }
        let modified: &mut NV_GPU_CLIENT_TGP_WATT_STATUS_10A4C_V1 =
            unsafe { &mut *(modified_buf.as_mut_ptr() as *mut _) };
        modified.mask = 1u32 << index;
        unsafe {
            let status =
                NvAPI_GPU_ClientTgpWattSetStatus(self.0, modified_buf.as_ptr() as *const _);
            crate::status_result(sys::Api::NvAPI_GPU_ClientTgpWattSetStatus, status)
                .map_err(crate::Error::from)?;
        }

        // readback — same single-entry seed contract as the write (xOCD
        // re-reads with its channelMask)
        let mut verify_buf = buf.clone();
        verify_buf[4..8].copy_from_slice(&(1u32 << index).to_ne_bytes());
        unsafe {
            let status =
                NvAPI_GPU_ClientTgpWattGetStatus(self.0, verify_buf.as_mut_ptr() as *mut _);
            crate::status_result(sys::Api::NvAPI_GPU_ClientTgpWattGetStatus, status)
                .map_err(crate::Error::from)?;
        }
        let verify: &NV_GPU_CLIENT_TGP_WATT_STATUS_10A4C_V1 =
            unsafe { &*(verify_buf.as_ptr() as *const _) };
        let retained = if compact {
            verify.channel_value_compact(index)
        } else {
            verify.power_mw(index)
        };
        match retained {
            Some(v) if v == clamped => Ok(v),
            // A filtered-away readback (None) is NOT retention — the old
            // `None if clamped == u32::MAX` branch would mask a dropped write
            // with a sentinel the policy layer now rejects before SET.
            _ => {
                // driver did not retain — restore the original snapshot under
                // the same single-entry mask xOCD's rollback uses; propagate
                // any restore failure (G17).
                let mut restore_buf = buf.clone();
                restore_buf[4..8].copy_from_slice(&(1u32 << index).to_ne_bytes());
                let restore_status = unsafe {
                    NvAPI_GPU_ClientTgpWattSetStatus(self.0, restore_buf.as_ptr() as *const _)
                };
                restore_set_status(sys::Api::NvAPI_GPU_ClientTgpWattSetStatus, restore_status)?;
                Err(crate::Error::ArgumentRange(Default::default()))
            }
        }
    }

    // ------------------------------------------------------------------
    // xOCD 2.0 ExtendedLimits surface (audit: docs/reverse-engineering/nvapi/
    // xocd-2.0.0-capability-delta.md §4; decompiled xOCD.ExtendedLimits
    // sources). This is the user-mode half of xOCD's kernel-driver flow: the
    // PwrPolicies command/lease pair, the power-graph policy roles, and the
    // input-policy CONTROL request state. xOCD's lease discipline (baseline
    // capture + restore, `BlackwellPowerCommandLease`) is session-level
    // policy and deliberately left to the caller — these wrappers do the
    // single-call validation and readback only.
    // ------------------------------------------------------------------

    /// xOCD's power-command packet contract: channel 0..=31, command ∈
    /// {0xF8 observed-only, 0xFE writable request}.
    fn power_command_packet_ok(channel: u8, command: u32) -> bool {
        use power::undocumented::NV_GPU_POWER_COMMAND_PACKET_V1 as Pkt;
        channel as usize <= Pkt::MAX_CHANNEL && matches!(command, Pkt::COMMAND_F8 | Pkt::COMMAND_FE)
    }

    // ------------------------------------------------------------------
    // PwrPolicies v3|3240 packet（mVolt+ 0.50.13 引擎二同款）。
    // 81 通道×40B 槽 + stamp 0x0003_0CA8。
    // 勘误（2026-11-16 调用链回溯）：上一轮「Turing v3 GET 全 -9」探的是
    // 0x33AB0353（引擎级 policies 接口，v1|1320 的读回半边），不是 mVolt
    // A670 大表回读的真接口 0xC12EB19E（host+24 槽，blob 解码确认）。本函数
    // 保留作对照实验；真接口封装见 power_readback_table_v3()。
    // ------------------------------------------------------------------

    /// v3 packet stamp `(3 << 16) | 3240`。
    pub const POWER_POLICIES_V3_STAMP: u32 = 0x0003_0CA8;
    /// v3 packet 总字节数。
    pub const POWER_POLICIES_V3_SIZE: usize = 3240;
    /// v3 通道槽 stride。
    pub const POWER_POLICIES_V3_STRIDE: usize = 40;

    /// GET the full v3|3240 PwrPolicies table via NDA 0x33AB0353（对照实验
    /// 形态——mVolt 真用的是 [`Self::power_readback_table_v3`]）. Read-only:
    /// sends stamp + zero payload and returns the raw 3240-byte table.
    pub fn power_policies_table_v3(&self) -> crate::Result<Vec<u8>> {
        use crate::sys::api::NvAPI_GPU_ClientPwrPoliciesGetControl;
        let mut buf = vec![0u8; Self::POWER_POLICIES_V3_SIZE];
        buf[..4].copy_from_slice(&Self::POWER_POLICIES_V3_STAMP.to_ne_bytes());
        let status =
            unsafe { NvAPI_GPU_ClientPwrPoliciesGetControl(self.0, buf.as_mut_ptr().cast()) };
        crate::status_result(sys::Api::NvAPI_GPU_ClientPwrPoliciesGetControl, status)
            .map_err(crate::Error::from)?;
        Ok(buf)
    }

    /// SET a dword into the v3|3240 PwrPolicies table at `offset` (NDA
    /// 0x17695269). Read-modify-write of the full table. DANGEROUS: the
    /// driver consumes the table at its next policy evaluation.
    pub fn set_power_policies_table_v3(&self, offset: usize, value: u32) -> crate::Result<()> {
        use crate::sys::api::{
            NvAPI_GPU_ClientPwrPoliciesGetControl, NvAPI_GPU_ClientPwrPoliciesSetControl,
        };
        let mut buf = vec![0u8; Self::POWER_POLICIES_V3_SIZE];
        buf[..4].copy_from_slice(&Self::POWER_POLICIES_V3_STAMP.to_ne_bytes());
        let status =
            unsafe { NvAPI_GPU_ClientPwrPoliciesGetControl(self.0, buf.as_mut_ptr().cast()) };
        crate::status_result(sys::Api::NvAPI_GPU_ClientPwrPoliciesGetControl, status)
            .map_err(crate::Error::from)?;
        let end = offset
            .checked_add(4)
            .ok_or_else(|| crate::Error::ArgumentRange(Default::default()))?;
        if end > buf.len() {
            return Err(crate::Error::ArgumentRange(Default::default()));
        }
        buf[offset..end].copy_from_slice(&value.to_le_bytes());
        let status = unsafe { NvAPI_GPU_ClientPwrPoliciesSetControl(self.0, buf.as_ptr().cast()) };
        crate::status_result(sys::Api::NvAPI_GPU_ClientPwrPoliciesSetControl, status)
            .map_err(crate::Error::from)?;
        Ok(())
    }

    /// 大表回读 GET via NDA 0xC12EB19E（`NvAPI_GPU_PowerMonitorGetInfo`，
    /// mVolt 引擎二 host+24 槽 / mini blob E）——mVolt sub_14026A670 的
    /// v3|3240(199848) 大表回读形态。这是「Turing 上 v3 表是否可用」的
    /// 终审对象（上一轮 -9 判决探错了接口）。Read-only。
    pub fn power_readback_table_v3(&self) -> crate::Result<Vec<u8>> {
        use crate::sys::api::NvAPI_GPU_PowerMonitorGetInfo;
        let mut buf = vec![0u8; Self::POWER_POLICIES_V3_SIZE];
        buf[..4].copy_from_slice(&Self::POWER_POLICIES_V3_STAMP.to_ne_bytes());
        let status = unsafe { NvAPI_GPU_PowerMonitorGetInfo(self.0, buf.as_mut_ptr().cast()) };
        crate::status_result(sys::Api::NvAPI_GPU_PowerMonitorGetInfo, status)
            .map_err(crate::Error::from)?;
        Ok(buf)
    }

    /// INFO 表类探测（mVolt sub_140251EE0 同款）via NDA 0x67F31384
    /// （`NvAPI_GPU_ClientPowerPoliciesGetInfoPrivate`，引擎二 host+16 槽）。
    /// 把 `geometry.info_stamp` 前置进零缓冲 GET；返回 `Err(Nvapi)` 时调用
    /// 方比对 [`sys::Status::IncompatibleStructVersion`]（-9）——mVolt 的
    /// class 1→2 自动降级信号。其余错误 = 硬失败。
    pub fn power_info_table_probe(
        &self,
        geometry: &PowerControlGeometry,
    ) -> crate::Result<Vec<u8>> {
        use crate::sys::api::NvAPI_GPU_ClientPowerPoliciesGetInfoPrivate;
        let mut buf = vec![0u8; geometry.info_buf_len];
        buf[..4].copy_from_slice(&geometry.info_stamp.to_ne_bytes());
        let status =
            unsafe { NvAPI_GPU_ClientPowerPoliciesGetInfoPrivate(self.0, buf.as_mut_ptr().cast()) };
        crate::status_result(
            sys::Api::NvAPI_GPU_ClientPowerPoliciesGetInfoPrivate,
            status,
        )
        .map_err(crate::Error::from)?;
        Ok(buf)
    }

    /// CONTROL 大包 GET via NDA 0x8B3E7343
    /// （`NvAPI_GPU_ClientTgpWattGetStatus` 同 ID 异 stamp）。mVolt
    /// sub_14026A340 同款：stamp 前置 + 单通道掩码置位（`1 << channel % 32`
    /// 落在 `channel / 32` 号掩码 dword）+ entry 头 request = 0xFFFFFFFF。
    /// 返回原始 `geometry.buf_len` 字节缓冲（entry 区自
    /// `geometry.entry_off` 起、stride `geometry.stride`）。
    pub fn power_control_table(
        &self,
        geometry: &PowerControlGeometry,
        channel: usize,
    ) -> crate::Result<Vec<u8>> {
        use crate::sys::api::NvAPI_GPU_ClientTgpWattGetStatus;
        let mut buf = vec![0u8; geometry.buf_len];
        buf[..4].copy_from_slice(&geometry.stamp.to_ne_bytes());
        let mask_pos = geometry.mask_off + 4 * (channel / 32);
        buf[mask_pos..mask_pos + 4].copy_from_slice(&(1u32 << (channel % 32)).to_ne_bytes());
        let entry = geometry.entry_off + geometry.stride * channel;
        buf[entry..entry + 4].copy_from_slice(&u32::MAX.to_ne_bytes());
        let status = unsafe { NvAPI_GPU_ClientTgpWattGetStatus(self.0, buf.as_mut_ptr().cast()) };
        crate::status_result(sys::Api::NvAPI_GPU_ClientTgpWattGetStatus, status)
            .map_err(crate::Error::from)?;
        Ok(buf)
    }

    /// CONTROL 大包 SET via NDA 0xAFFC2279
    /// （`NvAPI_GPU_ClientTgpWattSetStatus` 同 ID 异 stamp）。RMW：先
    /// [`Self::power_control_table`] 取快照，patch `entry + 68`（mVolt
    /// request 写点）为新值，写。**DANGEROUS protection-limit 面**——
    /// identity ∈ {0, 23} 两通道即 board-power / OCP request；越 [min,max]
    /// 边界与恢复语义由调用方自管（mVolt 用 12×100ms 轮询读回，本封装
    /// 只做单发，轮询在探针/CLI 层）。
    pub fn set_power_control_entry(
        &self,
        geometry: &PowerControlGeometry,
        channel: usize,
        value: u32,
    ) -> crate::Result<()> {
        use crate::sys::api::NvAPI_GPU_ClientTgpWattSetStatus;
        let mut buf = self.power_control_table(geometry, channel)?;
        let entry = geometry.entry_off + geometry.stride * channel + 68;
        buf[entry..entry + 4].copy_from_slice(&value.to_ne_bytes());
        let status = unsafe { NvAPI_GPU_ClientTgpWattSetStatus(self.0, buf.as_ptr().cast()) };
        crate::status_result(sys::Api::NvAPI_GPU_ClientTgpWattSetStatus, status)
            .map_err(crate::Error::from)?;
        Ok(())
    }

    /// CONTROL 大包类探测（mVolt sub_140251EE0 语义完整复刻）：class1 INFO
    /// 先行，-9（IncompatibleStructVersion）降级 class2，其余错误/双失败 =
    /// None（车道不适用）。2070/621.24 实测双 class INFO 均通，mVolt 语义
    /// 取 class1。
    pub fn power_control_geometry(&self) -> Option<&'static PowerControlGeometry> {
        match self.power_info_table_probe(&POWER_CONTROL_CLASS1) {
            Ok(_) => Some(&POWER_CONTROL_CLASS1),
            Err(e) => {
                if e.nvapi_status() == Some(sys::Status::IncompatibleStructVersion) {
                    self.power_info_table_probe(&POWER_CONTROL_CLASS2)
                        .ok()
                        .map(|_| &POWER_CONTROL_CLASS2)
                } else {
                    None
                }
            }
        }
    }

    /// 全槽位扫描：0..mask_dwords×32 逐通道 GET，驱动拒（-1）的通道跳过。
    /// Turing class1 mask 表 256 通道（populated ⊂ 0..32，其余 -1 秒拒）；
    /// class2 = 32 通道全扫。
    pub fn power_control_rows(
        &self,
        geometry: &PowerControlGeometry,
    ) -> crate::Result<Vec<PowerControlRow>> {
        let mut rows = Vec::new();
        for ch in 0..geometry.mask_dwords * 32 {
            if let Ok(buf) = self.power_control_table(geometry, ch) {
                let base = geometry.entry_off + geometry.stride * ch;
                let identity = u32::from_le_bytes(buf[base..base + 4].try_into().unwrap());
                let request = u32::from_le_bytes(buf[base + 68..base + 72].try_into().unwrap());
                rows.push(PowerControlRow {
                    channel: ch,
                    identity,
                    request,
                    writable: matches!(identity, 0 | 23),
                });
            }
        }
        Ok(rows)
    }

    /// 全配方写（mVolt RMW + 保留性判决同款）：identity ∈ {0,23} guard →
    /// SET → 12×100ms 轮询连续 2 次一致 → 返回写前值；不保留自动还原原值
    /// 并报 [`crate::Error::RetainMismatch`]。**DANGEROUS protection-limit
    /// 面**——identity-0 = 板载功耗 request（mW，2070 实证 175000 → 功耗墙
    /// 175W），identity-23 = NVVDD OCP request（mA）。返回 (previous,
    /// identity)。
    pub fn set_power_control_row_checked(
        &self,
        geometry: &PowerControlGeometry,
        channel: usize,
        value: u32,
    ) -> crate::Result<(u32, u32)> {
        let mut buf = self.power_control_table(geometry, channel)?;
        let base = geometry.entry_off + geometry.stride * channel;
        let identity = u32::from_le_bytes(buf[base..base + 4].try_into().unwrap());
        if !matches!(identity, 0 | 23) {
            // the offending value carries the row identity: "received value 6
            // out of range" = an identity-6 (driver mirror) row, matching the
            // live SET -1 refusal
            return Err(crate::Error::ArgumentRange(
                crate::sys::ArgumentRangeError::new(identity as i64),
            ));
        }
        let before = u32::from_le_bytes(buf[base + 68..base + 72].try_into().unwrap());
        buf[base + 68..base + 72].copy_from_slice(&value.to_ne_bytes());
        {
            use crate::sys::api::NvAPI_GPU_ClientTgpWattSetStatus;
            let status = unsafe { NvAPI_GPU_ClientTgpWattSetStatus(self.0, buf.as_ptr().cast()) };
            crate::status_result(sys::Api::NvAPI_GPU_ClientTgpWattSetStatus, status)
                .map_err(crate::Error::from)?;
        }
        let mut streak = 0u32;
        for _ in 0..12 {
            std::thread::sleep(std::time::Duration::from_millis(100));
            let rb = self.power_control_table(geometry, channel)?;
            let v = u32::from_le_bytes(rb[base + 68..base + 72].try_into().unwrap());
            if v == value {
                streak += 1;
                if streak >= 2 {
                    return Ok((before, identity));
                }
            } else {
                streak = 0;
            }
        }
        if value != before {
            if let Err(restore_err) = self.set_power_control_entry(geometry, channel, before) {
                warn!("set_power_control_entry: rollback failed: {restore_err}");
                return Err(rollback_failed(restore_err));
            }
        }
        Err(crate::Error::RetainMismatch {
            what: "power-control row request",
            wrote: value as i32,
            retained: before as i32,
        })
    }

    /// Read a power-command channel value (NDA 0x33AB0353 GET; xOCD 2.0
    /// `BlackwellNativePort.ReadPowerCommand`). `channel` 0..=31 and
    /// `command` ∈ {0xF8, 0xFE} (xOCD's packet contract). The response must
    /// echo the stamp, the channel mask and the command — any mismatch is an
    /// `Error::ArgumentRange`. Read-only.
    pub fn power_command(&self, channel: u8, command: u32) -> crate::Result<u32> {
        trace!("gpu.power_command({channel}, 0x{command:X})");
        use crate::sys::api::NvAPI_GPU_ClientPwrPoliciesGetControl;
        use power::undocumented::NV_GPU_POWER_COMMAND_PACKET_V1 as Pkt;
        if !Self::power_command_packet_ok(channel, command) {
            return Err(crate::Error::ArgumentRange(Default::default()));
        }
        let mut buf = vec![0u8; std::mem::size_of::<Pkt>()];
        buf[..4].copy_from_slice(&Pkt::STAMP.to_ne_bytes());
        buf[4..8].copy_from_slice(&(1u32 << channel).to_ne_bytes());
        let off = Pkt::slot_off(channel as usize)
            .ok_or_else(|| crate::Error::ArgumentRange(Default::default()))?;
        buf[off + 4..off + 8].copy_from_slice(&command.to_ne_bytes());
        let status =
            unsafe { NvAPI_GPU_ClientPwrPoliciesGetControl(self.0, buf.as_mut_ptr() as *mut _) };
        crate::status_result(sys::Api::NvAPI_GPU_ClientPwrPoliciesGetControl, status)
            .map_err(crate::Error::from)?;
        let pkt = unsafe { &*(buf.as_ptr() as *const Pkt) };
        if pkt.version.data != Pkt::STAMP
            || pkt.mask != 1u32 << channel
            || pkt.command(channel as usize) != Some(command)
        {
            return Err(crate::Error::ArgumentRange(Default::default()));
        }
        pkt.value(channel as usize)
            .ok_or_else(|| crate::Error::ArgumentRange(Default::default()))
    }

    /// Write a power-command channel value (NDA 0x17695269 SET; xOCD 2.0
    /// `BlackwellNativePort.SetPowerCommand`). Validates the value (0 and
    /// 0xFFFFFFFF are xOCD's unset sentinels), writes, and then re-reads via
    /// [`Self::power_command`] — a value that does not read back is an
    /// `Error::ArgumentRange`. No implicit restore (see the module note
    /// above). DANGEROUS where `command` = 0xFE — it drives the kernel-side
    /// power-cap request; the caller owns the baseline.
    pub fn set_power_command(&self, channel: u8, command: u32, value: u32) -> crate::Result<()> {
        trace!("gpu.set_power_command({channel}, 0x{command:X}, {value})");
        use crate::sys::api::NvAPI_GPU_ClientPwrPoliciesSetControl;
        use power::undocumented::NV_GPU_POWER_COMMAND_PACKET_V1 as Pkt;
        if value == 0 || value == u32::MAX || !Self::power_command_packet_ok(channel, command) {
            return Err(crate::Error::ArgumentRange(Default::default()));
        }
        let mut buf = vec![0u8; std::mem::size_of::<Pkt>()];
        buf[..4].copy_from_slice(&Pkt::STAMP.to_ne_bytes());
        buf[4..8].copy_from_slice(&(1u32 << channel).to_ne_bytes());
        let off = Pkt::slot_off(channel as usize)
            .ok_or_else(|| crate::Error::ArgumentRange(Default::default()))?;
        buf[off..off + 4].copy_from_slice(&value.to_ne_bytes());
        buf[off + 4..off + 8].copy_from_slice(&command.to_ne_bytes());
        let status =
            unsafe { NvAPI_GPU_ClientPwrPoliciesSetControl(self.0, buf.as_ptr() as *const _) };
        crate::status_result(sys::Api::NvAPI_GPU_ClientPwrPoliciesSetControl, status)
            .map_err(crate::Error::from)?;
        if self.power_command(channel, command)? != value {
            return Err(crate::Error::ArgumentRange(Default::default()));
        }
        Ok(())
    }

    /// The board-power default (policyId 0, mW) — the card-spec anchor the
    /// power-command envelope is sized against. `None` when the driver
    /// answers without a policyId-0 row.
    pub fn board_power_default_mw(&self) -> crate::Result<Option<u32>> {
        let rows = self.power_channel_policies()?;
        Ok(rows
            .iter()
            .find(|row| row.policy_id == 0)
            .map(|row| row.default_raw))
    }

    /// Checked write of one power-command lease cell: baseline capture,
    /// board-power envelope, then the raw write (which verifies by re-read).
    ///
    /// **Echo-layer semantics** (2026-10-06 P100 load test): the lease cell
    /// is what GET/NVML/`nvidia-smi` display as the cap, but load-time
    /// enforcement still clamps at the legal slider window — the lease does
    /// NOT move the enforced wall. The envelope therefore exists to keep the
    /// echo sane (no 300 kW unit slips), not to make the write safe.
    ///
    /// Refusals ([`crate::Error::ArgumentRange`]): no policyId-0 anchor
    /// (envelope undecidable — capability gate, per the nvpwrctl audit
    /// §7.6 layout/range/readback triple), value outside
    /// `[POWER_COMMAND_ENVELOPE_FLOOR_MW, power_command_envelope_max_mw]`.
    /// The unchecked [`Self::set_power_command`] remains for explicit
    /// opt-out callers.
    pub fn set_power_command_checked(
        &self,
        channel: u8,
        command: u32,
        value: u32,
    ) -> crate::Result<crate::power::PowerCommandWrite> {
        trace!("gpu.set_power_command_checked({channel}, 0x{command:X}, {value})");
        let baseline = self.power_command(channel, command).ok();
        let anchor = self.board_power_default_mw()?.ok_or_else(|| {
            trace!("set_power_command_checked: no policyId-0 default, envelope undecidable");
            crate::Error::ArgumentRange(Default::default())
        })?;
        let max = crate::power::power_command_envelope_max_mw(anchor);
        if value < crate::power::POWER_COMMAND_ENVELOPE_FLOOR_MW || value > max {
            trace!(
                "set_power_command_checked: {value} mW outside [{}, {max}]",
                crate::power::POWER_COMMAND_ENVELOPE_FLOOR_MW
            );
            return Err(crate::Error::ArgumentRange(Default::default()));
        }
        self.set_power_command(channel, command, value)?;
        Ok(crate::power::PowerCommandWrite {
            baseline,
            applied: value,
            board_default_mw: Some(anchor),
        })
    }

    /// Power-graph policy roles (NDA 0x67F31384; xOCD 2.0 `PolicyGraph` +
    /// `BlackwellNativePort.PowerGraph`).
    ///
    /// **GB10 / Linux-620 layout mismatch note [45]:** the shim's 0x2BA030
    /// response is NOT the desktop xOCD PolicyGraph (root bytes are 0xFFFF;
    /// entries at 1200+i*10604 carry policy_id/subtype/flag/min/default/max
    /// mirroring PowerChannels v4). `decode_power_graph_roles` therefore
    /// fails closed with `ArgumentRange` on GB10; row 11 (19,8) default 140000
    /// remains an unverified TGP hypothesis. Do not invert roles until a
    /// GB10-specific layout is pinned.
    ///
    /// Reads the 2,727,984-byte graph
    /// (stamp 0x2BA030); on INCOMPATIBLE_STRUCT_VERSION (-9) falls back to
    /// the 347,124-byte layout (stamp 0xF4BF4 — the struct
    /// [`Self::tgp_watt_range`] reads) and synthesizes the graph shape from
    /// it byte-for-byte the way xOCD does. Read-only; the roles are the
    /// policy indexes the driver's power objects hang off.
    pub fn power_graph_roles(&self) -> crate::Result<crate::power::PowerGraphRoles> {
        trace!("gpu.power_graph_roles()");
        use power::undocumented::NV_GPU_CLIENT_POWER_POLICIES_INFO_PRIVATE_BLACKWELL_V1 as Graph;
        let mut buf = vec![0u8; std::mem::size_of::<Graph>()];
        buf[..4].copy_from_slice(&Graph::STAMP.to_ne_bytes());
        let status = unsafe {
            sys::api::NvAPI_GPU_ClientPowerPoliciesGetInfoPrivate(
                self.0,
                buf.as_mut_ptr() as *mut _,
            )
        };
        match crate::status_result(
            sys::Api::NvAPI_GPU_ClientPowerPoliciesGetInfoPrivate,
            status,
        ) {
            Ok(()) => {
                let graph = unsafe { &*(buf.as_ptr() as *const Graph) };
                Self::decode_power_graph_roles(graph)
            }
            Err(err) if err.status == crate::Status::IncompatibleStructVersion => {
                trace!(
                    "gpu.power_graph_roles: 0x2BA030 rejected (-9); synthesizing from the 347124-byte layout"
                );
                // Same shape/stamp as `tgp_watt_range`'s primary read
                // (ver-15 0xF4BF4).
                let mut small = vec![0u8; 347_124];
                small[..4].copy_from_slice(&0xF4BF4u32.to_ne_bytes());
                let status = unsafe {
                    sys::api::NvAPI_GPU_ClientPowerPoliciesGetInfoPrivate(
                        self.0,
                        small.as_mut_ptr() as *mut _,
                    )
                };
                crate::status_result(
                    sys::Api::NvAPI_GPU_ClientPowerPoliciesGetInfoPrivate,
                    status,
                )
                .map_err(crate::Error::from)?;
                let graph_buf = Self::synthesize_power_graph(&small);
                let graph = unsafe { &*(graph_buf.as_ptr() as *const Graph) };
                Self::decode_power_graph_roles(graph)
            }
            Err(e) => Err(e.into()),
        }
    }

    /// xOCD `BlackwellNativePort.PowerGraph`'s -9 fallback: byte-copy the
    /// 347,124-byte layout into the 2,727,984-byte graph shape so a single
    /// decoder handles both (xOCD's five regions exactly — entry mask,
    /// relation mask, root bytes, the 32-entry policy table at its graph
    /// offset, and the 32-entry relation table).
    fn synthesize_power_graph(small: &[u8]) -> Vec<u8> {
        use power::undocumented::NV_GPU_CLIENT_POWER_POLICIES_INFO_PRIVATE_BLACKWELL_V1 as Graph;
        let mut graph = vec![0u8; Graph::SIZE];
        graph[..4].copy_from_slice(&Graph::STAMP.to_ne_bytes());
        graph[4..8].copy_from_slice(&small[4..8]); // entry-validity mask
        graph[100..104].copy_from_slice(&small[16..20]); // relation mask
        graph[132] = small[20]; // root policy index bytes
        graph[133] = small[21];
        graph[1_200..1_200 + 339_328].copy_from_slice(&small[1_088..1_088 + 339_328]);
        graph[2_705_220..2_705_220 + 2_304].copy_from_slice(&small[340_416..340_416 + 2_304]);
        graph
    }

    /// Decode xOCD `PolicyGraph.Roles` from a full graph image, mirroring the
    /// decompiled contracts (root unit/type, Ada's two clock roles with the
    /// +364 discriminator and equal channels, Blackwell's consecutive root
    /// relations → board/shared → core). Any contract violation is an
    /// `Error::ArgumentRange`.
    fn decode_power_graph_roles(
        graph: &power::undocumented::NV_GPU_CLIENT_POWER_POLICIES_INFO_PRIVATE_BLACKWELL_V1,
    ) -> crate::Result<crate::power::PowerGraphRoles> {
        use crate::power::{PowerGraphFamily, PowerGraphRoles};
        use power::undocumented::PolicyGraphEntry;
        let arg = || crate::Error::ArgumentRange(Default::default());
        let root = graph
            .root_index()
            .and_then(|i| graph.policy_entry(i))
            .ok_or_else(arg)?;
        if root.unit != 0 {
            trace!("power_graph_roles: root unit {} != 0", root.unit);
            return Err(arg());
        }
        if root.role_type == 0 {
            // Ada: two unit-1 clock roles (type 4) distinguished by the
            // entry+364 discriminator; board == root, no shared role.
            let mut core: Option<usize> = None;
            let mut memory: Option<usize> = None;
            let mut channel: Option<u8> = None;
            for i in 0..power::undocumented::NV_GPU_CLIENT_POWER_POLICIES_INFO_PRIVATE_BLACKWELL_V1::MAX_POLICIES {
                let Some(e) = graph.policy_entry(i) else {
                    continue;
                };
                if e.role_type != 4 || e.unit != 1 {
                    continue;
                }
                if let Some(c) = channel {
                    if c != e.channel {
                        return Err(arg());
                    }
                } else {
                    channel = Some(e.channel);
                }
                match graph.policy_clock_discriminator(i) {
                    Some(0) if core.is_none() => core = Some(i),
                    Some(1) if memory.is_none() => memory = Some(i),
                    _ => return Err(arg()),
                }
            }
            let core = core.ok_or_else(arg)?;
            return Ok(PowerGraphRoles {
                family: PowerGraphFamily::Ada,
                board: root.index,
                shared: None,
                root: root.index,
                core,
                memory: Some(memory.ok_or_else(arg)?),
            });
        }
        if root.role_type != 24 {
            trace!(
                "power_graph_roles: unrecognized root type {}",
                root.role_type
            );
            return Err(arg());
        }
        // Blackwell: the root's consecutive relation pair reaches the
        // board/shared entries; the shared entry's first relation reaches
        // the unit-1 type-25 core entry.
        let (r1, r2) = graph.policy_children(root.index).ok_or_else(arg)?;
        if r2 != r1.wrapping_add(1) {
            return Err(arg());
        }
        let rel = |ri: u16| -> crate::Result<PolicyGraphEntry> {
            let target = graph.relation_target(ri as usize).ok_or_else(arg)?;
            graph.policy_entry(target).ok_or_else(arg)
        };
        let (a, b) = (rel(r1)?, rel(r2)?);
        let (board, shared) = match ((a.role_type, a.unit), (b.role_type, b.unit)) {
            ((0, 0), (23, 0)) => (a.index, b.index),
            ((23, 0), (0, 0)) => (b.index, a.index),
            _ => return Err(arg()),
        };
        let (s1, _) = graph.policy_children(shared).ok_or_else(arg)?;
        let core = rel(s1)?;
        if core.role_type != 25 || core.unit != 1 {
            return Err(arg());
        }
        Ok(PowerGraphRoles {
            family: PowerGraphFamily::Blackwell,
            board,
            shared: Some(shared),
            root: root.index,
            core: core.index,
            memory: None,
        })
    }

    /// Input-policy CONTROL request state (xOCD 2.0
    /// `BlackwellNativePort.ReadPowerControlObservation`): the
    /// board/shared/root role entries of whichever control geometry the
    /// driver accepts — Modern (2,393,824 B, stamp 0x2786E0, entries at 2664)
    /// then Legacy (307,376 B, stamp 0x5B0B0, entries at 2608), continuing on
    /// INCOMPATIBLE_STRUCT_VERSION (-9). `board`/`shared`/`root` are policy
    /// indexes from [`Self::power_graph_roles`]; each entry's type tag must
    /// match its role (0/23/24) and the seeded mask must echo. Request state
    /// only — NOT an enforced maximum and not a physical measurement.
    /// `Ok(None)` when both formats are rejected.
    pub fn power_control_input(
        &self,
        board: usize,
        shared: usize,
        root: usize,
    ) -> crate::Result<Option<crate::power::PowerControlInput>> {
        trace!("gpu.power_control_input({board}, {shared}, {root})");
        use crate::sys::api::NvAPI_GPU_ClientTgpWattGetStatus;
        use power::undocumented::{
            NV_GPU_CLIENT_POWER_CONTROL_INPUT_LEGACY_V1 as Legacy,
            NV_GPU_CLIENT_POWER_CONTROL_INPUT_MODERN_V1 as Modern,
            NV_GPU_POWER_CONTROL_ROLE_TYPE_BOARD, NV_GPU_POWER_CONTROL_ROLE_TYPE_ROOT,
            NV_GPU_POWER_CONTROL_ROLE_TYPE_SHARED, power_control_input_entry,
        };
        if board >= 32 || shared >= 32 || root >= 32 {
            return Err(crate::Error::ArgumentRange(Default::default()));
        }
        let mask = (1u32 << board) | (1u32 << shared) | (1u32 << root);

        /// Probe one control geometry: seed the mask at byte 136, call the
        /// multiplexed GET with this geometry's size+stamp, then require the
        /// mask echo and the per-role type tags. `Ok(None)` = this format
        /// was rejected with -9; hard errors (including tag mismatches)
        /// abort the whole read like xOCD's `Check`.
        macro_rules! probe {
            ($ty:ty) => {{
                let mut buf = vec![0u8; std::mem::size_of::<$ty>()];
                buf[..4].copy_from_slice(&<$ty>::STAMP.to_ne_bytes());
                buf[136..140].copy_from_slice(&mask.to_ne_bytes());
                let status =
                    unsafe { NvAPI_GPU_ClientTgpWattGetStatus(self.0, buf.as_mut_ptr() as *mut _) };
                match crate::status_result(sys::Api::NvAPI_GPU_ClientTgpWattGetStatus, status) {
                    Ok(()) => {
                        let pkt = unsafe { &*(buf.as_ptr() as *const $ty) };
                        if pkt.mask != mask {
                            return Err(crate::Error::ArgumentRange(Default::default()));
                        }
                        let mut values = [0u32; 3];
                        for (slot, index) in [board, shared, root].into_iter().enumerate() {
                            let expected = if index == board {
                                NV_GPU_POWER_CONTROL_ROLE_TYPE_BOARD
                            } else if index == shared {
                                NV_GPU_POWER_CONTROL_ROLE_TYPE_SHARED
                            } else {
                                NV_GPU_POWER_CONTROL_ROLE_TYPE_ROOT
                            };
                            let (role_type, value) =
                                power_control_input_entry(&buf, <$ty>::ENTRY_BASE, index)
                                    .ok_or_else(|| {
                                        crate::Error::ArgumentRange(Default::default())
                                    })?;
                            if role_type != expected {
                                return Err(crate::Error::ArgumentRange(Default::default()));
                            }
                            values[slot] = value;
                        }
                        Ok(Some(crate::power::PowerControlInput {
                            stamp: <$ty>::STAMP,
                            mask,
                            board: values[0],
                            shared: values[1],
                            root: values[2],
                        }))
                    }
                    Err(e) if e.status == crate::Status::IncompatibleStructVersion => Ok(None),
                    Err(e) => Err(crate::Error::from(e)),
                }
            }};
        }

        if let Some(input) = probe!(Modern)? {
            return Ok(Some(input));
        }
        if let Some(input) = probe!(Legacy)? {
            return Ok(Some(input));
        }
        Ok(None)
    }

    /// Full PerfClientLimits 7-domain lock snapshot (xOCD `DecodeBoostLock`):
    /// seeds entries 0..=6 and decodes them; see
    /// [`crate::clock::BoostLockEntry`] for the lock semantics.
    pub fn boost_lock_snapshot(&self) -> crate::Result<Vec<crate::clock::BoostLockEntry>> {
        trace!("gpu.boost_lock_snapshot()");
        use crate::clock::PerfLimitId;
        use clock::undocumented::NV_GPU_PERF_CLIENT_LIMITS;

        let mut seed = NV_GPU_PERF_CLIENT_LIMITS::default();
        let ids = [
            PerfLimitId::Gpu,
            PerfLimitId::GpuLowerbound,
            PerfLimitId::Memory,
            PerfLimitId::MemoryLowerbound,
            PerfLimitId::PstateSelectLower,
            PerfLimitId::PstateSelectUpper,
            PerfLimitId::Voltage,
        ];
        for (entry, id) in seed.entries.iter_mut().zip(ids) {
            entry.id = id.into();
            seed.count += 1;
        }
        let status = self
            .perf_client_limits_get_seeded(&seed)
            .map_err(crate::Error::from)?;
        Ok(status
            .entries()
            .iter()
            .map(|e| crate::clock::BoostLockEntry {
                id: e.id.repr() as u32,
                mode: e.mode.repr() as u32,
                value: e.value,
            })
            .collect())
    }

    /// V/F curve points from the private ClockClient V/F-POINTS read path
    /// (GetInfo 0x8895B510 → GetStatus 0x7FEE9032, RM 0x20809021/0x20809022
    /// — the article's 127-point XBAR V/F table family). GetStatus's full
    /// 256-byte per-bank masks (+4 / +0xF4304) are seeded from GetInfo's mask
    /// output (mandatory — zero seed returns no records, garbage returns -1).
    /// GetStatus degrades by stamp
    /// whitelist — modern 0x1E8604 (R582+) → R535-canonical 0x49484 (full
    /// 292B records) → gen-1 legacy 0x14C18 (lossy: the driver's compaction
    /// drops curve-typed fields; warned on decode). Units live-calibrated
    /// against the public GPC VFP curve; see [`crate::clock::ClkVfPointPrivate`].
    pub fn clk_vf_points_private(&self) -> crate::Result<crate::clock::ClkVfPointsPrivate> {
        Self::clk_vf_points_private_ex(self, false)
    }

    /// Same read with the raw 488B GetStatus records attached (diagnostic —
    /// the `--dump-records` per-offset slot map; ~64KB per 132-point table).
    pub fn clk_vf_points_private_raw(&self) -> crate::Result<crate::clock::ClkVfPointsPrivate> {
        Self::clk_vf_points_private_ex(self, true)
    }

    fn clk_vf_points_private_ex(
        &self,
        include_raw: bool,
    ) -> crate::Result<crate::clock::ClkVfPointsPrivate> {
        #![allow(non_snake_case)]
        trace!("gpu.clk_vf_points_private()");
        use crate::sys::api::{
            NvAPI_GPU_ClockClkVfPointsGetInfo, NvAPI_GPU_ClockClkVfPointsGetStatus,
        };
        use clock::undocumented::{
            NV_GPU_CLOCK_CLIENT_CLK_VF_POINTS_INFO_PRIVATE,
            NV_GPU_CLOCK_CLIENT_CLK_VF_POINTS_STATUS_PRIVATE,
        };

        // NOTE: ~2.4 MB of zeroed buffers would overflow the stack. Boxing
        // alone is NOT enough: `Box::new(Big::default())` materializes the
        // temporary on the caller's stack before the heap copy in debug
        // builds (release inlines the construction straight into the box),
        // which overflows a 1-2 MB main thread stack. Allocate zeroed and
        // stamp the magic directly — both structs' Default is zeros + MAGIC.
        //
        // Legacy-driver fallback (R391.35/Kepler-Fermi): old drivers reject
        // the R610 large-table magics with IncompatibleStructVersion; their
        // handlers accept only the small-table stamps (MAGIC_LEGACY). We try
        // the R610 stamp first, and on IncompatibleStructVersion retry with
        // the legacy stamp. The large Box buffer covers both layouts (the
        // legacy handler only fills its smaller region). Live-verified on
        // GT730/391.35: 0x78604 → -9, 0x1481C → status=0.
        // GetInfo stamp ladder (whitelist per branch, IDA + live): modern
        // 493060 (R582+, 2048-bit mask windows) → R535-wide 369796 (512-bit
        // windows — REQUIRED so the canonical STATUS seed reaches points
        // ≥256, e.g. the 4th/5th mem pstate bins at 256..258) → gen-1
        // legacy 83996 (256-bit window; points ≥256 unseedable there).
        // GT730/391.35: 0x78604 → -9, 0x1481C → status=0.
        let mut info = None;
        let mut info_last = None;
        for magic in [
            NV_GPU_CLOCK_CLIENT_CLK_VF_POINTS_INFO_PRIVATE::MAGIC,
            NV_GPU_CLOCK_CLIENT_CLK_VF_POINTS_INFO_PRIVATE::MAGIC_R535_WIDE,
            NV_GPU_CLOCK_CLIENT_CLK_VF_POINTS_INFO_PRIVATE::MAGIC_LEGACY,
        ] {
            let mut attempt = unsafe {
                let b = Box::<NV_GPU_CLOCK_CLIENT_CLK_VF_POINTS_INFO_PRIVATE>::new_zeroed();
                let mut b = b.assume_init();
                b.version = NvVersion::with_version(magic);
                b
            };
            let st = unsafe {
                NvAPI_GPU_ClockClkVfPointsGetInfo(self.0, ptr::from_mut(&mut *attempt).cast())
            };
            match crate::status_result(sys::Api::NvAPI_GPU_ClockClkVfPointsGetInfo, st)
                .map_err(crate::Error::from)
            {
                Ok(()) => {
                    info = Some(attempt);
                    break;
                }
                Err(e) if e.nvapi_status() == Some(crate::Status::IncompatibleStructVersion) => {
                    info_last = Some(e);
                }
                Err(e) => return Err(e),
            }
        }
        let info = match info {
            Some(i) => i,
            None => return Err(info_last.expect("info ladder is non-empty")),
        };

        // STATUS stamp degradation chain — the whitelist per branch IS the
        // ABI (stamps are struct sizes in bytes; IDA on nvapi64_39135/
        // 47x-475.14/53878/58241 — the R47x and R53x whitelists are
        // identical):
        //   modern 0x1E8604 — R582+ only (2048-pt, 488B records)
        //   1525252 (gen23) — R582 mid rung (2048-pt, 292B records)
        //   canonical 0x49484 — R47x/R53x full-payload read (512-pt, 292B
        //     records; marshal-in zero-copies the user buffer, so curve-
        //     typed records keep their V/F fields — the gen-1/gen-2
        //     compactions drop them)
        //   214652 (gen3) — mid rung (255-pt, 292B records)
        //   158200 (gen2) — mid rung (255-pt, 620B records, lossy: curve-
        //     typed records dropped, types 3/4 partial)
        //   legacy 0x14C18 — gen-1 (255-pt, 76B records, lossy: only types
        //     0/1 round-trip values)
        // Each stamp needs its own header seed: the 292B geometries seed
        // their 64B mask windows per geometry, modern/gen-1 copy the
        // GetInfo mask into +4 (the legacy handler reads 32B of it).
        #[derive(Clone, Copy, PartialEq, Eq)]
        enum StatusLayout {
            Modern,
            Full292(&'static clock::undocumented::clk_vfp_status_canonical::ClkVfpGeo),
            Gen2,
            Legacy,
        }
        use clock::undocumented::clk_vfp_status_canonical::{GEO_CANONICAL, GEO_GEN3, GEO_GEN23};
        use clock::undocumented::clk_vfp_status_gen2 as g2;
        let status_chain = [
            (
                NV_GPU_CLOCK_CLIENT_CLK_VF_POINTS_STATUS_PRIVATE::MAGIC,
                StatusLayout::Modern,
            ),
            (
                NV_GPU_CLOCK_CLIENT_CLK_VF_POINTS_STATUS_PRIVATE::MAGIC_R582_MID,
                StatusLayout::Full292(&GEO_GEN23),
            ),
            (
                NV_GPU_CLOCK_CLIENT_CLK_VF_POINTS_STATUS_PRIVATE::MAGIC_R535_CANONICAL,
                StatusLayout::Full292(&GEO_CANONICAL),
            ),
            (
                NV_GPU_CLOCK_CLIENT_CLK_VF_POINTS_STATUS_PRIVATE::MAGIC_R535_MID[1],
                StatusLayout::Full292(&GEO_GEN3),
            ),
            (
                NV_GPU_CLOCK_CLIENT_CLK_VF_POINTS_STATUS_PRIVATE::MAGIC_R535_MID[0],
                StatusLayout::Gen2,
            ),
            (
                NV_GPU_CLOCK_CLIENT_CLK_VF_POINTS_STATUS_PRIVATE::MAGIC_LEGACY,
                StatusLayout::Legacy,
            ),
        ];
        let mut status_layout = StatusLayout::Modern;
        let mut status = None;
        let mut last_rejection = None;
        for (magic, layout) in status_chain {
            let mut attempt = unsafe {
                let b = Box::<NV_GPU_CLOCK_CLIENT_CLK_VF_POINTS_STATUS_PRIVATE>::new_zeroed();
                let mut b = b.assume_init();
                b.version = NvVersion::with_version(magic);
                b
            };
            match layout {
                StatusLayout::Full292(geo) => attempt.seed_geo_header(&info, geo),
                StatusLayout::Gen2 => attempt.seed_geo_header(&info, &g2::GEO),
                _ => info.seed_status_header(&mut attempt),
            }
            let st = unsafe {
                NvAPI_GPU_ClockClkVfPointsGetStatus(self.0, ptr::from_mut(&mut *attempt).cast())
            };
            match crate::status_result(sys::Api::NvAPI_GPU_ClockClkVfPointsGetStatus, st)
                .map_err(crate::Error::from)
            {
                Ok(()) => {
                    status = Some(attempt);
                    status_layout = layout;
                    break;
                }
                // stamp not in this branch's whitelist — fall through to
                // the next-smaller one
                Err(e) if e.nvapi_status() == Some(crate::Status::IncompatibleStructVersion) => {
                    last_rejection = Some(e);
                }
                Err(e) => return Err(e),
            }
        }
        let status = match status {
            Some(s) => s,
            None => {
                return Err(
                    last_rejection.expect("status chain is non-empty so a rejection is recorded")
                );
            }
        };

        // collapse the two per-bank present-point masks (2048 bits = 32
        // u64 words per bank) into u64 words, sized to the FULL point
        // space. A fixed [u64; 8] only covered the first 256 points/bank
        // and panicked the moment a generation set present bits past that
        // (V100/GV100 live 2026-08-31: "index out of bounds: the len is 8
        // but the index is 12").
        let words_per_bank = clock::undocumented::clk_vfp_info::POINTS.div_ceil(64);
        let mut masks = vec![0u64; 2 * words_per_bank];
        let mut points = Vec::new();
        // raw 488B records, 1:1 with `points` (same push order) — only when
        // the caller asked (the dump path); empty otherwise
        let mut raw_records: Vec<crate::clock::ClkVfRawRecord> = Vec::new();
        // Unified Blackwell/GB layout gate (was short_name.starts_with("GB")
        // only, which fell back to the Ada layout if the driver renamed the
        // short name; is_blackwell_vf_layout also catches GB10/GB200).
        let blackwell_layout = self.is_blackwell_vf_layout();
        if status_layout == StatusLayout::Legacy {
            let mut warned_lossy = false;
            // Volta/R391-generation LEGACY small-table decode (live-RE'd on
            // V100/GV100, 582.41, 2026-08-31 — the R610 stamp 0x78604 is
            // REJECTED with IncompatibleStructVersion and the driver fills
            // the legacy 0x1481C table; validated point-for-point against
            // get-public-vftable, probe: tests/volta_vfp_layout_probe.rs):
            //   mask = rest[0..0x14], BYTE-LSB bit i = record i present
            //          (V100: 132 bits = 128-pt GPC curve + 4 tail bins)
            //   rec  = rest[0x60 + i*0x4C ..]:
            //          +0 u32 flags (1 = curve point, 0 = untyped pstate
            //          bin), +4 u32 voltage_uV, +8 u32 freq MHz
            // Curve: 450 mV→405 MHz through 1243.75 mV→1717 MHz on a
            // 6.25 mV grid; bins: 877@675 (HBM — matches the NVML memory
            // clock), 810@668.75, 1080@725, 1325@812.5 (pstate ladder,
            // voltages populated unlike Pascal's all-zero bins).
            // Present window: the gen-1 INFO/STATUS responses carry a 32B
            // (256-bit) mask — the old 20B/160-bit read truncated the XBAR
            // half (points 160..253); records exist for 255 points.
            for idx in 0..255 {
                if info.rest[idx / 8] & (1 << (idx % 8)) == 0 {
                    continue;
                }
                masks[idx / 64] |= 1u64 << (idx % 64);
                // records live in the GetStatus buffer (the GetInfo buffer
                // carries its OWN 0x48-stride descriptor table at the same
                // offsets — reading info there yields grid voltages as
                // "freq" garbage); the mask header is identical in both
                let rec = 0x60 + idx * 0x4C;
                let rd = |o: usize| {
                    u32::from_le_bytes(
                        status.rest[rec + o..rec + o + 4]
                            .try_into()
                            .expect("in-bounds"),
                    )
                };
                // the gen-1 wire format only carries the +4/+8 value pair
                // for record types 0/1 (sub_18025A5A0 case 0x14C18);
                // curve-typed records arrive value-less BY CONSTRUCTION —
                // not a decode bug. The canonical stamp carries them.
                if rd(0) >= 2 && !warned_lossy {
                    warned_lossy = true;
                    warn!(
                        "legacy V/F stamp: type-{} records carry no V/F fields (the driver's \
                         gen-1 compaction drops types >= 2); the canonical 0x49484 stamp does",
                        rd(0)
                    );
                }
                points.push(crate::clock::ClkVfPointPrivate {
                    bank: 0,
                    index: idx as u16,
                    record_type: rd(0) as u8,
                    voltage_uV: rd(4),
                    freq_default_mhz: rd(8),
                    // the legacy record exposes no separate current term
                    freq_current_mhz: rd(8),
                    // no separate current-voltage term either — the single
                    // +4 voltage is left as the stock reading (0 = not
                    // reported, the renderer keeps the single-voltage form)
                    volt_current_uV: 0,
                    // no per-point voltage-offset term in the legacy layout
                    volt_offset_uV: 0,
                    // the legacy 0x4C record has no ext-section slots
                    domain_freqs_mhz: [0; 4],
                    domain_volts_uV: [0; 4],
                    pstate_bin_ext: [0; 2],
                });
                if include_raw {
                    // legacy records are 0x4C (76) bytes at rest[0x60 + i*0x4C]
                    // (rest-indexed — the GetStatus buffer, same slice the
                    // decoder reads above)
                    let rec = 0x60 + idx * 0x4C;
                    if let Some(bytes) = status.rest.get(rec..rec + 0x4C) {
                        raw_records.push(crate::clock::ClkVfRawRecord {
                            bank: 0,
                            index: idx as u16,
                            bytes: bytes.to_vec(),
                        });
                    }
                }
            }
        } else if let StatusLayout::Full292(geo) = status_layout {
            // 292B-record decode, geometry-parameterized (canonical 300164
            // / gen3 214652 / gen23 1525252 — same gen7-aligned field
            // slots, different bases/point counts). The driver zero-copied
            // OUR buffer as its internal image (canonical) or compacted
            // into it (gen3/gen23), so curve-typed records keep their V/F
            // fields — the gen-1/gen-2 compactions drop them; that is what
            // blanked 538.78's curve output. LIVE-VERIFIED (RTX A4000 /
            // 538.78, canonical): slots IDENTICAL to the gen7 488B layout
            // (freq default/current +0x24/+0x64, voltage default/current
            // +0x58/+0x68, ext markers +0x2C/+0x40, per-domain slots
            // +0x74+0x10*k), truncated at 292B. SMALL types (0/1/2) keep a
            // u16 freq @+0x24 + u32 volt @+0x28 instead — a u32 read at
            // +0x24 would be contaminated by the voltage's low half.
            use clock::undocumented::clk_vfp_status_canonical as cc;
            for bank in 0..2usize {
                for idx in 0..geo.points {
                    if status.geo_point_present(geo, bank, idx) != Some(true) {
                        continue;
                    }
                    masks[bank * words_per_bank + idx / 64] |= 1u64 << (idx % 64);
                    let typ = status.geo_type(geo, bank, idx).unwrap_or(0);
                    let small = typ <= 2;
                    let (freq_def, volt_def) = if small {
                        (
                            status.geo_freq_small_mhz(geo, bank, idx).unwrap_or(0),
                            status.geo_volt_small_uv(geo, bank, idx).unwrap_or(0),
                        )
                    } else {
                        (
                            status.geo_freq_default_mhz(geo, bank, idx).unwrap_or(0),
                            status
                                .geo_raw_dword(geo, bank, idx, cc::VOLTAGE_UV)
                                .unwrap_or(0),
                        )
                    };
                    // The +0x74+ slot window exists on every non-small
                    // record (the +0x2C/+0x40 dwords are Q16.16 payload
                    // fields, NOT extension-presence markers; they are
                    // non-zero on type-3 bins too). Empty windows read
                    // zero; segmentation separates curve slots from the
                    // pstate-bin slot-0 pair afterwards.
                    let mut domain_freqs = [0u32; 4];
                    let mut domain_volts = [0u32; 4];
                    if !small {
                        for (k, slot) in (0..cc::DOMAIN_CURRENT_SLOTS)
                            .map(|k| cc::DOMAIN_CURRENT_BASE + cc::DOMAIN_CURRENT_STRIDE * k)
                            .enumerate()
                        {
                            domain_freqs[k] =
                                status.geo_raw_dword(geo, bank, idx, slot).unwrap_or(0);
                            domain_volts[k] =
                                status.geo_raw_dword(geo, bank, idx, slot + 4).unwrap_or(0);
                        }
                    }
                    // small-typed records carry no current pair (2-field
                    // wire form) — mirror the defaults so offset reads stay 0
                    let (freq_cur, volt_cur) = if small {
                        (freq_def, 0)
                    } else {
                        (
                            status.geo_freq_current_mhz(geo, bank, idx).unwrap_or(0),
                            status.geo_volt_current_uv(geo, bank, idx).unwrap_or(0),
                        )
                    };
                    points.push(crate::clock::ClkVfPointPrivate {
                        bank: bank as u8,
                        index: idx as u16,
                        record_type: typ as u8,
                        voltage_uV: volt_def,
                        freq_default_mhz: freq_def,
                        freq_current_mhz: freq_cur,
                        volt_current_uV: volt_cur,
                        volt_offset_uV: 0,
                        domain_freqs_mhz: domain_freqs,
                        domain_volts_uV: domain_volts,
                        pstate_bin_ext: [0; 2],
                    });
                    if include_raw {
                        if let Some(bytes) = status.geo_raw_record(geo, bank, idx) {
                            raw_records.push(crate::clock::ClkVfRawRecord {
                                bank: bank as u8,
                                index: idx as u16,
                                bytes: bytes.to_vec(),
                            });
                        }
                    }
                }
            }
        } else if status_layout == StatusLayout::Gen2 {
            // gen2 (158200): 255×620B records @+100, bank-0 only. Lossy —
            // type 0/1 keep freq u16 @0x24 + volt u32 @0x28, types 3/4 a
            // partial payload, curve-typed (7/8) DROPPED by the driver's
            // compaction (R582.41 sub_1801E8310 case 0x269F8).
            let mut warned_lossy = false;
            for idx in 0..g2::POINTS {
                if status.geo_point_present(&g2::GEO, 0, idx) != Some(true) {
                    continue;
                }
                masks[idx / 64] |= 1u64 << (idx % 64);
                let typ = status.geo_type(&g2::GEO, 0, idx).unwrap_or(0) as u8;
                if typ >= 2 && !warned_lossy {
                    warned_lossy = true;
                    warn!(
                        "gen2 V/F stamp (0x269F8): type-{} records are lossy (3/4 partial, \
                         7/8 dropped by the driver's compaction); the canonical 0x49484 or \
                         gen3 0x3467C stamp carries them",
                        typ
                    );
                }
                let (freq, volt) = if typ <= 1 {
                    (
                        status.geo_freq_small_mhz(&g2::GEO, 0, idx).unwrap_or(0),
                        status.geo_volt_small_uv(&g2::GEO, 0, idx).unwrap_or(0),
                    )
                } else {
                    (0, 0)
                };
                points.push(crate::clock::ClkVfPointPrivate {
                    bank: 0,
                    index: idx as u16,
                    record_type: typ,
                    voltage_uV: volt,
                    freq_default_mhz: freq,
                    freq_current_mhz: freq,
                    volt_current_uV: 0,
                    volt_offset_uV: 0,
                    domain_freqs_mhz: [0; 4],
                    domain_volts_uV: [0; 4],
                    pstate_bin_ext: [0; 2],
                });
                if include_raw {
                    if let Some(bytes) = status.geo_raw_record(&g2::GEO, 0, idx) {
                        raw_records.push(crate::clock::ClkVfRawRecord {
                            bank: 0,
                            index: idx as u16,
                            bytes: bytes.to_vec(),
                        });
                    }
                }
            }
        } else {
            for bank in 0..2usize {
                for idx in 0..clock::undocumented::clk_vfp_info::POINTS {
                    if info.point_present(bank, idx) == Some(true) {
                        masks[bank * words_per_bank + idx / 64] |= 1u64 << (idx % 64);
                    }
                }
            }

            for bank in 0..2usize {
                for idx in 0..clock::undocumented::clk_vfp_info::POINTS {
                    if info.point_present(bank, idx) != Some(true) {
                        continue;
                    }
                    // type-0 present records are KEPT: on GP100/TCC they are the
                    // pstate frequency bins (live P100: 8 records @160..167,
                    // ladder 405/648/810/1080 doubled — values matching the
                    // VBIOS perf table's pstate-class clocks), and the reset
                    // path clears them by mask (168 vs 160 discrepancy).
                    // Consumer images so far show no type-0 present records, so
                    // this only widens what is surfaced.
                    let typ = status.record_type(bank, idx).unwrap_or(0);
                    // Pascal-generation parser: type-1 records report the
                    // +0x24 frequency term DOUBLED (live-observed on a
                    // 10-series: the parsed "default" is exactly 2× the
                    // running clock). Halve type-1 frequency terms; type 8/13/18
                    // (Ada+) are plain MHz.
                    let div = if typ == 1 { 2 } else { 1 };
                    // Blackwell (50-series) record variant: +0x64 is a SIGNED
                    // per-point voltage offset in µV, not the current
                    // frequency (live probe 2026-09-02: a −45 mV experiment
                    // read back as 4294922296 = 2³² + (−45000)). Field order
                    // 电压|电压偏置|当前|默认 maps to slots: current ← +0x24,
                    // offset ← +0x64 (i32), default ← +0x68 (UNVERIFIED —
                    // the Ada-verified +0x68 semantic is CURRENT VOLTAGE;
                    // GB10 sparse records leave +0x68 zero and derive the
                    // default from public VFP / static +0x24 below, so
                    // freq_current_mhz mirrors that static term there; the
                    // CLI derives live current from the control readback).
                    // Codename gate: GB* covers desktop/laptop/workstation/
                    // server Blackwell; Volta GV100 and Pascal GP* don't
                    // collide with the prefix.
                    let (volt_offset_uv, def_mhz, cur_mhz, volt_cur_uv) = if blackwell_layout {
                        use clock::undocumented::clk_vfp_status as bw;
                        (
                            status
                                .raw_dword(bank, idx, bw::BW_VOLT_OFFSET_UV)
                                .unwrap_or(0) as i32,
                            status
                                .raw_dword(bank, idx, bw::BW_FREQ_DEFAULT_MHZ)
                                .unwrap_or(0),
                            status
                                .raw_dword(bank, idx, bw::BW_FREQ_CURRENT_MHZ)
                                .unwrap_or(0),
                            0,
                        )
                    } else {
                        (
                            0,
                            status.freq_default_mhz(bank, idx).unwrap_or(0) / div,
                            status.freq_current_mhz(bank, idx).unwrap_or(0) / div,
                            status
                                .raw_dword(
                                    bank,
                                    idx,
                                    clock::undocumented::clk_vfp_status::VOLT_CURRENT_UV,
                                )
                                .unwrap_or(0),
                        )
                    };
                    // EXTENDED-section slots at +0x74+0x10*k (freq / volt),
                    // k=0..3. The +0x2C/+0x40 dwords are Q16.16 fields,
                    // NOT presence markers, so read the window directly:
                    // empty windows are zero, and segmentation routes a
                    // pstate-bin record's slot-0 pair to pstate_bin_ext
                    // instead of domain_currents. Blackwell excluded
                    // entirely (layout beyond +0x68 unverified).
                    let mut domain_freqs = [0u32; 4];
                    let mut domain_volts = [0u32; 4];
                    if !blackwell_layout {
                        use clock::undocumented::clk_vfp_status as dc;
                        for k in 0..dc::DOMAIN_CURRENT_SLOTS {
                            let base = dc::DOMAIN_CURRENT_BASE + dc::DOMAIN_CURRENT_STRIDE * k;
                            if let Some(f) = status.raw_dword(bank, idx, base) {
                                domain_freqs[k] = f / div;
                            }
                            if let Some(v) = status.raw_dword(bank, idx, base + 4) {
                                domain_volts[k] = v;
                            }
                        }
                    }
                    points.push(crate::clock::ClkVfPointPrivate {
                        bank: bank as u8,
                        index: idx as u16,
                        record_type: typ,
                        voltage_uV: status.voltage_uv(bank, idx).unwrap_or(0),
                        freq_default_mhz: def_mhz,
                        freq_current_mhz: cur_mhz,
                        volt_current_uV: volt_cur_uv,
                        volt_offset_uV: volt_offset_uv,
                        domain_freqs_mhz: domain_freqs,
                        domain_volts_uV: domain_volts,
                        pstate_bin_ext: [0; 2],
                    });
                    if include_raw {
                        if let Some(bytes) = status.raw_record(bank, idx) {
                            raw_records.push(crate::clock::ClkVfRawRecord {
                                bank: bank as u8,
                                index: idx as u16,
                                bytes: bytes.to_vec(),
                            });
                        }
                    }
                }
            }
        }

        // Blackwell sparse records (GB10) leave +0x68 zero while +0x24 is
        // populated; derive defaults safely BEFORE final segmentation: match
        // public VFP defaults per segment/point, else use the populated
        // +0x24 static term, else leave 0 (explicitly unavailable — never
        // fabricate). The provisional segmentation supplies domain attribution.
        if blackwell_layout
            && points
                .iter()
                .any(|p| !vf_freq_plausible_mhz(p.freq_default_mhz))
        {
            let provisional = segment_vf_points(&points);
            let public_curve = self.public_vfp_curve_for_defaults();
            derive_blackwell_vfp_defaults(&mut points, &provisional, public_curve.as_ref());
        }

        // Runs are the plottable units (bank 0 packs GPC curve, mem
        // pstate bins, XBAR curve, ... back-to-back), and the runs also
        // carry the kind / domain attribution — see `segment_vf_points`.
        let mut segments = segment_vf_points(&points);
        // Separate the +0x74+ slot window by record kind: V/F-curve records
        // keep domain_currents slots; pstate-bin records expose their
        // slot-0 pair as pstate_bin_ext (mem = PCIe gen mode, disp = Hub
        // MHz) and never as fabric domain currents.
        partition_vf_ext_slots(&mut points, &segments);

        // Driver-dependent Pascal scale defect: SOME Pascal driver builds
        // report the private type-1 frequency terms as f = 2×real − 51 MHz
        // (the existing unconditional /2 halving already ran, leaving
        // read ≈ real − 25.5 with the doubling residue ≫ visible). The
        // signature is a GPC curve whose max frequency blows past 3000 MHz
        // (live 1080/566.36: 3822 while the public curve tops at 1936);
        // the same nvoc-cli on a 580 driver + Pascal reads plain MHz, and
        // Turing-and-later legitimately exceed 3000 MHz boost — so the
        // >3000 threshold may only fire ON PASCAL (architecture GP100,
        // the GP10x family). Correct the whole GPC segment — current AND
        // default — with (f+50)/2 and flag it so UI layers annotate
        // "(corrected)".
        let is_pascal = self
            .architecture()
            .map(|a| matches!(a.arch, crate::Architecture::GP100(_)))
            .unwrap_or(false);
        let gpc_max = if !is_pascal {
            0
        } else {
            segments
                .iter()
                .filter(|s| {
                    s.domain_hint.is_gpc_curve_plane()
                        && s.kind == crate::clock::ClkVfSegmentKind::VfCurve
                })
                .map(|s| s.freq_default_mhz_max)
                .max()
                .unwrap_or(0)
        };
        if gpc_max > 3000 {
            let gpc_range: Vec<(u16, u16)> = segments
                .iter()
                .filter(|s| {
                    s.domain_hint.is_gpc_curve_plane()
                        && s.kind == crate::clock::ClkVfSegmentKind::VfCurve
                })
                .map(|s| (s.bank as u16, s.start_index..=s.end_index))
                .flat_map(|(bank, r)| r.map(move |i| (bank, i)))
                .collect();
            for p in points.iter_mut() {
                let in_gpc = gpc_range
                    .iter()
                    .any(|&(bank, i)| p.bank as u16 == bank && p.index == i);
                if in_gpc {
                    p.freq_default_mhz = (p.freq_default_mhz + 50) / 2;
                    p.freq_current_mhz = (p.freq_current_mhz + 50) / 2;
                }
            }
            for s in segments.iter_mut() {
                if s.domain_hint.is_gpc_curve_plane()
                    && s.kind == crate::clock::ClkVfSegmentKind::VfCurve
                {
                    s.freq_default_mhz_min = (s.freq_default_mhz_min + 50) / 2;
                    s.freq_default_mhz_max = (s.freq_default_mhz_max + 50) / 2;
                    s.freq_scale_corrected = true;
                }
            }
        }

        Ok(crate::clock::ClkVfPointsPrivate {
            masks,
            points,
            segments,
            raw_records,
            fabric_ext_unavailable: blackwell_layout,
        })
    }

    /// Shared private VFP GetInfo stamp ladder used by every private
    /// read/write path: modern 0x78604 → R535_WIDE 0x5A484 (512-bit mask
    /// windows, needed for points ≥256) → gen-1 legacy 0x1481C. Returns
    /// `(info, legacy_layout, accepted_magic)` where `legacy_layout` is true
    /// for anything below the modern stamp (R535/R47x/R391 control geometry).
    fn vfp_info_probe(
        &self,
    ) -> crate::Result<(
        Box<clock::undocumented::NV_GPU_CLOCK_CLIENT_CLK_VF_POINTS_INFO_PRIVATE>,
        bool,
        u32,
    )> {
        use crate::sys::api::NvAPI_GPU_ClockClkVfPointsGetInfo;
        use clock::undocumented::NV_GPU_CLOCK_CLIENT_CLK_VF_POINTS_INFO_PRIVATE as Info;
        let mut last = None;
        for magic in [Info::MAGIC, Info::MAGIC_R535_WIDE, Info::MAGIC_LEGACY] {
            let mut attempt = unsafe {
                let b = Box::<Info>::new_zeroed();
                let mut b = b.assume_init();
                b.version = NvVersion::with_version(magic);
                b
            };
            let st = unsafe {
                NvAPI_GPU_ClockClkVfPointsGetInfo(self.0, ptr::from_mut(&mut *attempt).cast())
            };
            match crate::status_result(sys::Api::NvAPI_GPU_ClockClkVfPointsGetInfo, st) {
                Ok(()) => return Ok((attempt, magic != Info::MAGIC, magic)),
                Err(e) if e.status == Status::IncompatibleStructVersion => {
                    last = Some(crate::Error::from(e));
                }
                Err(e) => return Err(e.into()),
            }
        }
        Err(last.unwrap_or_else(|| {
            crate::Error::Nvapi(crate::NvapiError::new(
                sys::Api::NvAPI_GPU_ClockClkVfPointsGetInfo,
                Status::IncompatibleStructVersion,
            ))
        }))
    }

    fn vfp_control_box(
        info: &clock::undocumented::NV_GPU_CLOCK_CLIENT_CLK_VF_POINTS_INFO_PRIVATE,
        legacy_info: bool,
        stamp: u32,
    ) -> Box<clock::undocumented::NV_GPU_CLOCK_CLIENT_CLK_VF_POINTS_CONTROL_PRIVATE> {
        use clock::undocumented::NV_GPU_CLOCK_CLIENT_CLK_VF_POINTS_CONTROL_PRIVATE as Ctrl;
        let mut b = unsafe {
            let b = Box::<Ctrl>::new_zeroed();
            b.assume_init()
        };
        b.version = NvVersion::with_version(stamp);
        if vfp_control_uses_legacy_seed(stamp, legacy_info) {
            b.legacy_seed_masks_from_info(info);
        } else {
            b.seed_masks_from_info(info);
        }
        b
    }

    fn vfp_control_clone(
        src: &clock::undocumented::NV_GPU_CLOCK_CLIENT_CLK_VF_POINTS_CONTROL_PRIVATE,
    ) -> Box<clock::undocumented::NV_GPU_CLOCK_CLIENT_CLK_VF_POINTS_CONTROL_PRIVATE> {
        use clock::undocumented::NV_GPU_CLOCK_CLIENT_CLK_VF_POINTS_CONTROL_PRIVATE as Ctrl;
        let mut b = unsafe {
            let b = Box::<Ctrl>::new_zeroed();
            b.assume_init()
        };
        b.version = src.version;
        b.rest.copy_from_slice(&src.rest);
        b
    }

    /// Fetch a mask-seeded private VFP GetControl snapshot across the
    /// accepted control stamp tiers. Canonical 0x474604 modern layout is
    /// tried first when the modern GetInfo answered; legacy-info drivers
    /// start at the 0x14420 snapshot tier. The unsupported 0x16004 stamp is
    /// NEVER sent (not accepted by Linux 620/GB10). Higher helper tiers
    /// (0x62040/0xB407C/0x149484) are accepted by the shim but their output
    /// geometry is unmodeled — only 0x474604 (Modern) and 0x14420 (Legacy)
    /// are decoded; an unmodeled-only accept degrades to NotSupported.
    fn vfp_control_get_snapshot(
        &self,
        info: &clock::undocumented::NV_GPU_CLOCK_CLIENT_CLK_VF_POINTS_INFO_PRIVATE,
        legacy_info: bool,
    ) -> crate::Result<(
        Box<clock::undocumented::NV_GPU_CLOCK_CLIENT_CLK_VF_POINTS_CONTROL_PRIVATE>,
        VfpControlLayout,
        u32,
    )> {
        use crate::sys::api::NvAPI_GPU_ClockClkVfPointsGetControl;
        use clock::undocumented::clk_vfp_control as cfg;
        let mut candidates: Vec<u32> = Vec::new();
        if !legacy_info {
            candidates.push(cfg::MAGIC);
        }
        candidates.extend_from_slice(&cfg::HELPER_TIERS);
        let mut last: Option<crate::Error> = None;
        for stamp in candidates {
            let mut ctrl = Self::vfp_control_box(info, legacy_info, stamp);
            let st = unsafe {
                NvAPI_GPU_ClockClkVfPointsGetControl(self.0, ptr::from_mut(&mut *ctrl).cast())
            };
            match crate::status_result(sys::Api::NvAPI_GPU_ClockClkVfPointsGetControl, st) {
                Ok(()) => {
                    let Some(layout) = vfp_control_layout_for_stamp(stamp) else {
                        // Candidates are ordered modeled-first, so an accept
                        // beyond Modern/Legacy means the driver only exposes
                        // an unmodeled helper geometry. Return explicit
                        // NotSupported immediately: continuing used to let a
                        // later candidate's -9 overwrite this verdict.
                        trace!(
                            "vfp_control_get_snapshot: unmodeled helper tier {stamp:#x} accepted; layout unmodeled -> NotSupported"
                        );
                        return Err(crate::Error::Nvapi(crate::NvapiError::new(
                            sys::Api::NvAPI_GPU_ClockClkVfPointsGetControl,
                            Status::NotSupported,
                        )));
                    };
                    return Ok((ctrl, layout, stamp));
                }
                Err(e) if e.status == Status::IncompatibleStructVersion => {
                    last = Some(crate::Error::from(e));
                }
                Err(e) => return Err(e.into()),
            }
        }
        Err(last.unwrap_or_else(|| {
            crate::Error::Nvapi(crate::NvapiError::new(
                sys::Api::NvAPI_GPU_ClockClkVfPointsGetControl,
                Status::IncompatibleStructVersion,
            ))
        }))
    }

    /// Read the private ClockClient V/F-POINTS CONTROL override table
    /// (GetControl 0xDA025C3E, 1060B records). This is the readback surface
    /// for everything `set_vfp_point_private` / `set_vfp_range_private`
    /// write: per-record mode@+36 (0 = absolute kHz offset, 1 = delta) and
    /// value@+56 (u32 kHz / low i16 raw control). The private GetStatus
    /// exposes NO raw-offset field (only current = default + offset), so
    /// this is the only direct readback of raw control values. All-zero at
    /// stock; masks must be seeded from GetInfo first (mandatory).
    pub fn clk_vf_control_private(&self) -> crate::Result<crate::clock::ClkVfControlPrivate> {
        #![allow(non_snake_case)]
        trace!("gpu.clk_vf_control_private()");
        let (info, legacy_layout, _info_magic) = self.vfp_info_probe()?;
        let (ctrl, control_layout, control_stamp) =
            self.vfp_control_get_snapshot(&info, legacy_layout)?;
        trace!(
            "gpu.clk_vf_control_private(): info legacy={legacy_layout}, control stamp {control_stamp:#x}, layout {control_layout:?}"
        );

        let mut points = Vec::new();
        if control_layout == VfpControlLayout::Legacy {
            // Volta legacy control records: the mode dword (rec+0x24) is
            // state-filled and readable (0 = stock/absolute, 1 = raw-delta
            // record stored by a SET); the value lives at rec+0x38 in USER
            // space, which GetControl echoes rather than fills, so a
            // stored value is NOT readable back here (check the legacy
            // GetStatus freq dword +8 instead).
            // 256-bit present window / 255 records (see the points decode
            // note) — the old 160-bit bound blanked mode/offset for the
            // XBAR half (points 160..253).
            for idx in 0..255 {
                if info.rest[idx / 8] & (1 << (idx % 8)) == 0 {
                    continue;
                }
                points.push(crate::clock::ClkVfControlPointPrivate {
                    bank: 0,
                    index: idx as u16,
                    mode: ctrl.legacy_mode(idx).unwrap_or(0),
                    value: 0, // user space — unreadable via GetControl
                });
            }
        } else {
            for bank in 0..2usize {
                for idx in 0..clock::undocumented::clk_vfp_info::POINTS {
                    if info.point_present(bank, idx) != Some(true) {
                        continue;
                    }
                    points.push(crate::clock::ClkVfControlPointPrivate {
                        bank: bank as u8,
                        index: idx as u16,
                        mode: ctrl.mode(bank, idx).unwrap_or(0),
                        value: ctrl.value(bank, idx).unwrap_or(0),
                    });
                }
            }
        }

        Ok(crate::clock::ClkVfControlPrivate { points })
    }

    /// Write one V/F curve point via the private ClockClient V/F-POINTS
    /// SetControl (RM 0x2080D024→0x07000049, ID 0xFEC00D04). DANGEROUS V/F
    /// curve write — the per-point analogue of the public `set_vfp_table`,
    /// but covering ALL fabric domains (GPC/XBAR/HOST/...) and supporting
    /// freq-offset mode (mode=0) which the public path cannot do.
    ///
    /// Implements the mandated RMW recipe (mirrors `set_clk_domain_offset`):
    /// GetInfo → seed bank masks → GetControl snapshot → patch one record →
    /// SetControl → GetControl readback → verify → restore on mismatch.
    ///
    /// `bank` is 0 (V/F curve points) or 1 (pstate-class records). `idx`
    /// is the point index (0..2048) within that bank. `freq_mode` selects
    /// mode 0 (kHz frequency OFFSET, same as public VFP freqDeltaKHz,
    /// max clamp ~990 MHz) vs mode 1 (reverse-volt lookup: delta → voltage
    /// shift → look up default freq at shifted voltage → becomes freq offset;
    /// non-linear mapping depends on local curve slope). Both modes produce
    /// identical curves after RM interpolation. `value` is the raw u32 to
    /// write (for reverse-volt mode, only the low i16 is used).
    /// Post-SetControl readback for the private V/F-POINTS family
    /// (NvAPI_GPU_ClockClkVfPointsGetControl on the same-stamped, mask-seeded
    /// verify block). On 580.173.02 AND 610 (4060 Laptop field report, both
    /// cross-checked live 2026-10-12) the RM answers -9
    /// (IncompatibleStructVersion) to this GET while the override it just
    /// accepted is still settling — and answers normally (same stamp, same
    /// seeds) once it has. The write itself always lands (DBG flow: snapshot
    /// st=0 → SET st=0 → verify st=-9 → reader shows the override). So: retry
    /// briefly, and if the window persists return Ok(false) — the SET status
    /// is then the only in-protocol gate and the caller reports what it sent.
    fn vfp_post_set_readback(
        &self,
        verify: &mut clock::undocumented::NV_GPU_CLOCK_CLIENT_CLK_VF_POINTS_CONTROL_PRIVATE,
    ) -> crate::Result<bool> {
        use crate::sys::api::NvAPI_GPU_ClockClkVfPointsGetControl;
        const RETRIES: usize = 2;
        for attempt in 0..=RETRIES {
            let st = unsafe {
                NvAPI_GPU_ClockClkVfPointsGetControl(self.0, ptr::from_mut(verify).cast())
            };
            match crate::status_result(sys::Api::NvAPI_GPU_ClockClkVfPointsGetControl, st)
                .map_err(crate::Error::from)
            {
                Ok(()) => return Ok(true),
                Err(e) if e.nvapi_status() == Some(crate::Status::IncompatibleStructVersion) => {
                    if attempt == RETRIES {
                        eprintln!(
                            "nvapi: post-SetControl readback -9 (override settling window, \
                             580/610-verified) — trusting SET status; verify via \
                             get-private-vftable once settled"
                        );
                        return Ok(false);
                    }
                    std::thread::sleep(std::time::Duration::from_millis(20));
                }
                Err(e) => return Err(e),
            }
        }
        Ok(true)
    }

    pub fn set_vfp_point_private(
        &self,
        bank: usize,
        idx: usize,
        freq_mode: bool,
        value: u32,
    ) -> crate::Result<u32> {
        trace!(
            "gpu.set_vfp_point_private(bank={bank}, idx={idx}, freq_mode={freq_mode}, value={value})"
        );
        use crate::sys::api::NvAPI_GPU_ClockClkVfPointsSetControl;

        if bank > 1 || idx >= clock::undocumented::clk_vfp_control::POINTS {
            return Err(crate::Error::ArgumentRange(Default::default()));
        }

        // 1. GetInfo → seed bank masks (mandatory, same as the read path).
        // Full ladder: modern → R535_WIDE → legacy (previously skipped
        // R535_WIDE, so R535-era drivers rejected the write with -9).
        let (info, legacy_info, _info_magic) = self.vfp_info_probe()?;
        // 2. GetControl snapshot with seeded masks — the RMW source (tries
        // the control helper tiers, never sends the unsupported 0x16004).
        let (mut snapshot, control_layout, control_stamp) =
            self.vfp_control_get_snapshot(&info, legacy_info)?;
        let original = Self::vfp_control_clone(&snapshot);

        // 3. Patch the snapshot IN PLACE (original copy kept for rollback).
        if control_layout == VfpControlLayout::Legacy {
            // Volta legacy SET (538.78 sub_180258570 case 0x14420): the
            // 0x44 records are read as mode@rec+0 (0 = abs u32 kHz, 1 =
            // delta i16, other = silently skipped) + value@rec+0x24. The
            // GET echo leaves rec+0 = curve/bin flag and rec+0x24 = state
            // — scrub EVERY masked record to neutral (mode 0, value 0)
            // before programming the target, or the snapshot RMW sends
            // 131 bogus "mode 1 delta 0" records plus a skipped target.
            if bank != 0 {
                return Err(crate::Error::ArgumentRange(Default::default()));
            }
            for r in 0..132usize {
                if r != idx {
                    snapshot.legacy_set_neutral(r);
                }
            }
            let (mode, raw) = if freq_mode {
                (0u32, value)
            } else {
                // mode-1 raw: low i16 control word, sign-extended to the full
                // dword (same convention as the R610 wire i16 path).
                (1u32, (value as i16 as i32) as u32)
            };
            snapshot
                .legacy_set_mode_value(idx, mode, raw)
                .ok_or_else(|| crate::Error::ArgumentRange(Default::default()))?;
        } else {
            let user_type = if bank == 0 { 8 } else { 6 };
            snapshot
                .set_mask_bit(bank, idx)
                .ok_or_else(|| crate::Error::ArgumentRange(Default::default()))?;
            snapshot
                .set_record_type(bank, idx, user_type)
                .ok_or_else(|| crate::Error::ArgumentRange(Default::default()))?;
            if freq_mode {
                snapshot.set_absolute(bank, idx, value)
            } else {
                snapshot.set_delta(bank, idx, value as i16)
            }
            .ok_or_else(|| crate::Error::ArgumentRange(Default::default()))?;
        }

        // 4. SetControl — pass the Box's inner pointer (not &Box)
        let st = unsafe {
            NvAPI_GPU_ClockClkVfPointsSetControl(self.0, ptr::from_ref(&*snapshot).cast())
        };
        crate::status_result(sys::Api::NvAPI_GPU_ClockClkVfPointsSetControl, st)
            .map_err(crate::Error::from)?;

        // 5. Readback + verify (same accepted control stamp/seeds).
        let mut verify = Self::vfp_control_box(&info, legacy_info, control_stamp);
        let readback = self.vfp_post_set_readback(&mut verify)?;

        // Readback unavailable (-9 persisted through retries): report what we
        // sent and pass — the SET status already gated the write, and reading
        // the not-yet-settled verify block here would invent wrong values.
        let retained_mode = if !readback {
            0
        } else if control_layout == VfpControlLayout::Legacy {
            // rec+0x24 is the ONE state-filled, readable-back field: the
            // marker probe showed the driver overwriting user input here.
            // A mode-1 SET reading back as 1 = storage proof; 0 = dropped.
            verify.legacy_mode(idx).unwrap_or(u32::MAX)
        } else {
            verify.mode(bank, idx).unwrap_or(0)
        };
        let retained_value = if !readback || control_layout == VfpControlLayout::Legacy {
            // -9 window: report what we sent. Legacy layout: the value dword
            // (rec+0x38) is USER space — GetControl echoes the current call's
            // input over it, so a stored value is structurally unreadable
            // back. The true effect check is the legacy GetStatus freq dword
            // (+8) at the call site.
            value
        } else {
            verify.value(bank, idx).unwrap_or(0)
        };

        // For mode 0: value must match exactly
        // For mode 1: low i16 must match
        let ok = if !readback || control_layout == VfpControlLayout::Legacy {
            // NO readback verify on legacy: both candidate readback fields
            // are structurally unusable (rec+0x38 is user-echo — a GET
            // overwrites it with the current call's input; rec+0x24 reads
            // back 0 even after a mode-1 SET, so it is not a user mode
            // mirror). Treating verify-mismatch as failure here would
            // auto-restore and silently WIPE writes that may have landed.
            // The SET status is the only in-protocol gate; retention is
            // arbitrated externally (legacy GetStatus freq +8, public
            // vftable delta, live clocks).
            true
        } else if freq_mode {
            retained_mode == 0 && retained_value == value
        } else {
            retained_mode == 1 && (retained_value as i16) == (value as i16)
        };

        if !ok {
            // restore the original pre-patch snapshot; propagate restore failure.
            let st = unsafe {
                NvAPI_GPU_ClockClkVfPointsSetControl(self.0, ptr::from_ref(&*original).cast())
            };
            restore_set_status(sys::Api::NvAPI_GPU_ClockClkVfPointsSetControl, st)?;
            return Err(crate::Error::ArgumentRange(Default::default()));
        }

        Ok(retained_value)
    }

    /// Sparse mode-1 (reverse-volt) calibration over ONE domain segment of
    /// the private V/F-points table (bank 0). For every `pt_step`-th
    /// present point in `idx_lo..=idx_hi` — pass one DOMAIN per call:
    /// GPC 0-127, XBAR 128-255, HOST 256+ — walks an ascending mode-1
    /// delta ladder (0..=`dmax` step `d_step`), reads the per-point effect
    /// from the STATUS current-frequency field, restores the point
    /// (mode-0 value 0) and fits the exact staircase
    /// ([`crate::clock::clk_vf_stair_fit`]).
    ///
    /// Purpose: validate the universal prior ([`crate::clock::clk_vf_g_prior`])
    /// or measure per-domain modulation (XBAR runs ~+20% hot below ~900
    /// MHz def). Cache the results per GPU + driver version; a handful of
    /// points (`pt_step` 16-32) confirms alignment.
    ///
    /// Pascal: type-1 records leave the STATUS current field empty — such
    /// points return [`crate::clock::ClkVfCalKind::CurAbsent`] (mode-1 writes DO
    /// take effect there; a MEASURE_FREQ effect source is a future
    /// extension behind the same ladder loop).
    pub fn clk_vf_calibrate_private(
        &self,
        idx_lo: usize,
        idx_hi: usize,
        pt_step: usize,
        d_step: i64,
        dmax: i64,
    ) -> crate::Result<Vec<crate::clock::ClkVfCalPoint>> {
        trace!(
            "gpu.clk_vf_calibrate_private({idx_lo}..={idx_hi}, pt_step={pt_step}, d_step={d_step}, dmax={dmax})"
        );
        use crate::sys::api::NvAPI_GPU_ClockClkVfPointsGetStatus;
        use clock::undocumented::{
            NV_GPU_CLOCK_CLIENT_CLK_VF_POINTS_INFO_PRIVATE,
            NV_GPU_CLOCK_CLIENT_CLK_VF_POINTS_STATUS_PRIVATE,
        };

        fn gcd(mut a: i64, mut b: i64) -> i64 {
            while b != 0 {
                let t = a % b;
                a = b;
                b = t;
            }
            a
        }

        const BANK: usize = 0;
        let idx_hi = idx_hi.min(clock::undocumented::clk_vfp_info::POINTS - 1);
        let pt_step = pt_step.max(1);
        let d_step = d_step.clamp(10, 500);
        let dmax = dmax.clamp(200, 1000);

        // baseline: info + seeded status read (the ladder reuses `info` to
        // re-read status after each write). Use the shared ladder so
        // R535_WIDE / legacy drivers calibrate too.
        let (info, _legacy_info, _info_magic) = self.vfp_info_probe()?;
        let read_status = |info: &NV_GPU_CLOCK_CLIENT_CLK_VF_POINTS_INFO_PRIVATE| {
            let mut s = Box::new(NV_GPU_CLOCK_CLIENT_CLK_VF_POINTS_STATUS_PRIVATE::default());
            info.seed_status_header(&mut s);
            let st = unsafe {
                NvAPI_GPU_ClockClkVfPointsGetStatus(self.0, ptr::from_mut(&mut *s).cast())
            };
            crate::status_result(sys::Api::NvAPI_GPU_ClockClkVfPointsGetStatus, st)
                .map_err(crate::Error::from)
                .map(|_| s)
        };
        let baseline = read_status(&info)?;

        let ladder: Vec<i64> = (0..=dmax).step_by(d_step as usize).collect();
        let blackwell_vf = self.is_blackwell_vf_layout();
        let mut out = Vec::new();
        let mut n = 0usize;
        for idx in idx_lo..=idx_hi {
            if info.point_present(BANK, idx) != Some(true) {
                continue;
            }
            n += 1;
            if !(n - 1).is_multiple_of(pt_step) {
                continue;
            }

            // Pascal type-1 decode: frequency terms are doubled
            let typ = baseline.record_type(BANK, idx).unwrap_or(0);
            let div: i64 = if typ == 1 { 2 } else { 1 };
            let mut def = baseline.freq_default_mhz(BANK, idx).unwrap_or(0) as i64 / div;
            let volt_mv = baseline.voltage_uv(BANK, idx).unwrap_or(0) / 1000;
            let base_cur = baseline.freq_current_mhz(BANK, idx).unwrap_or(0) as i64 / div;
            // Blackwell/GB sparse records zero +0x68; the populated +0x24
            // static/current term is the only grounded default source (and
            // matches the public VFP default 127/127 on GB10). Never
            // fabricate: only adopt it when nonzero and plausible.
            if def == 0 && (1..=10_000).contains(&base_cur) && blackwell_vf {
                def = base_cur;
            }
            let push = |out: &mut Vec<crate::clock::ClkVfCalPoint>,
                        kind: crate::clock::ClkVfCalKind| {
                out.push(crate::clock::ClkVfCalPoint {
                    bank: BANK as u8,
                    idx: idx as u16,
                    def_mhz: def as u32,
                    volt_mv,
                    kind,
                });
            };
            if base_cur == 0 || def == 0 {
                push(&mut out, crate::clock::ClkVfCalKind::CurAbsent);
                continue;
            }

            // ladder: write mode-1 delta → read effect; early-exit only on
            // the positive side (a flat NEGATIVE head is normal — the
            // backward slope cap clamps it within one grid step)
            let mut samples: Vec<crate::clock::ClkVfStairSample> = Vec::new();
            let mut first_e: Option<i64> = None;
            let mut flat_from_start = 0usize;
            for &d in &ladder {
                self.set_vfp_point_private(BANK, idx, false, d as u32)?;
                let s = read_status(&info)?;
                let cur = s.freq_current_mhz(BANK, idx).unwrap_or(0) as i64 / div;
                let e = cur - def;
                match first_e {
                    None => {
                        first_e = Some(e);
                        flat_from_start = 1;
                    }
                    Some(fe) if e == fe => flat_from_start += 1,
                    _ => flat_from_start = 0,
                }
                if flat_from_start >= 5 && d >= 200 {
                    break; // genuinely dead point (still flat at +200)
                }
                samples.push((d, e));
            }
            self.set_vfp_point_private(BANK, idx, true, 0)?; // restore

            // trim floor/flatten-clamped flats at both ends
            while samples.len() > 2 && samples[0].1 == samples[1].1 {
                samples.remove(0);
            }
            while samples.len() > 2 && samples[samples.len() - 1].1 == samples[samples.len() - 2].1
            {
                samples.pop();
            }
            // >=3 distinct effect levels required (2-level fits are noise)
            let mut levels: Vec<i64> = Vec::new();
            for &(_, e) in &samples {
                if levels.last() != Some(&e) {
                    levels.push(e);
                }
            }
            if levels.len() < 3 {
                push(
                    &mut out,
                    crate::clock::ClkVfCalKind::Pinned {
                        flat_effect_mhz: samples.first().map(|&(_, e)| e).unwrap_or(0),
                    },
                );
                continue;
            }
            // Q = GCD of nonzero |effects|
            let mut q_gcd = 0i64;
            for &(_, e) in &samples {
                if e != 0 {
                    q_gcd = gcd(q_gcd, e.abs());
                }
            }
            let q = if q_gcd > 0 { q_gcd } else { 15 };
            match crate::clock::clk_vf_stair_fit(&samples, q) {
                Some(fit) => push(
                    &mut out,
                    crate::clock::ClkVfCalKind::Fitted {
                        fit,
                        q_mhz: q,
                        n_used: samples.len(),
                    },
                ),
                None => push(&mut out, crate::clock::ClkVfCalKind::Unstable),
            }
        }
        Ok(out)
    }

    /// Write a RANGE of V/F curve points with the same delta — the
    /// private-path analogue of the public `set_vfp_range_delta_mhz`.
    /// Patches every point in `[start, end]` (inclusive) on `bank` in a
    /// single RMW cycle (one GetControl → patch N → SetControl), then
    /// readbacks the first and last point to verify.
    pub fn set_vfp_range_private(
        &self,
        bank: usize,
        start: usize,
        end: usize,
        delta_mhz: i16,
    ) -> crate::Result<()> {
        trace!("gpu.set_vfp_range_private(bank={bank}, {start}..={end}, delta={delta_mhz})");
        use crate::sys::api::NvAPI_GPU_ClockClkVfPointsSetControl;

        if bank > 1 || start > end || end >= clock::undocumented::clk_vfp_control::POINTS {
            return Err(crate::Error::ArgumentRange(Default::default()));
        }

        // 1. GetInfo ladder (modern → R535_WIDE → legacy); previously the
        // write path skipped R535_WIDE and failed -9 on R535-era drivers.
        let (info, legacy_info, _info_magic) = self.vfp_info_probe()?;
        // 2. GetControl snapshot across the accepted control tiers.
        let (mut snapshot, control_layout, control_stamp) =
            self.vfp_control_get_snapshot(&info, legacy_info)?;
        let original = Self::vfp_control_clone(&snapshot);

        // 3. Patch every point in [start, end] in-place
        if control_layout == VfpControlLayout::Legacy {
            // one RMW over the contiguous range (mode-1 delta i16 per
            // point, SET map = mode@rec+0 + value@rec+0x24); scrub every
            // other masked record to neutral so the GET-echoed flag bytes
            // don't become bogus delta records.
            if bank != 0 {
                return Err(crate::Error::ArgumentRange(Default::default()));
            }
            for r in 0..255usize {
                if !(start..=end).contains(&r) {
                    snapshot.legacy_set_neutral(r);
                }
            }
            for idx in start..=end {
                snapshot
                    .legacy_set_mode_value(idx, 1, (delta_mhz as i32) as u32)
                    .ok_or_else(|| crate::Error::ArgumentRange(Default::default()))?;
            }
        } else {
            let user_type = if bank == 0 { 8 } else { 6 };
            for idx in start..=end {
                snapshot
                    .set_mask_bit(bank, idx)
                    .ok_or_else(|| crate::Error::ArgumentRange(Default::default()))?;
                snapshot
                    .set_record_type(bank, idx, user_type)
                    .ok_or_else(|| crate::Error::ArgumentRange(Default::default()))?;
                snapshot
                    .set_delta(bank, idx, delta_mhz)
                    .ok_or_else(|| crate::Error::ArgumentRange(Default::default()))?;
            }
        }

        // 4. SetControl
        let st = unsafe {
            NvAPI_GPU_ClockClkVfPointsSetControl(self.0, ptr::from_ref(&*snapshot).cast())
        };
        crate::status_result(sys::Api::NvAPI_GPU_ClockClkVfPointsSetControl, st)
            .map_err(crate::Error::from)?;

        if control_layout == VfpControlLayout::Legacy {
            // no readback verify on legacy — the value field is user-echo
            // (unreadable) and the mode dword does not mirror user input
            // (see set_vfp_point_private); the SET status is the gate.
            return Ok(());
        }

        // 5. Readback first + last point's mode and delta value.
        let mut verify = Self::vfp_control_box(&info, legacy_info, control_stamp);
        if self.vfp_post_set_readback(&mut verify)? {
            let start_ok = verify.mode(bank, start).unwrap_or(0) == 1
                && (verify.value(bank, start).unwrap_or(0) as i16) == delta_mhz;
            let end_ok = verify.mode(bank, end).unwrap_or(0) == 1
                && (verify.value(bank, end).unwrap_or(0) as i16) == delta_mhz;
            if !start_ok || !end_ok {
                let st = unsafe {
                    NvAPI_GPU_ClockClkVfPointsSetControl(self.0, ptr::from_ref(&*original).cast())
                };
                restore_set_status(sys::Api::NvAPI_GPU_ClockClkVfPointsSetControl, st)?;
                return Err(crate::Error::Nvapi(crate::NvapiError::new(
                    sys::Api::NvAPI_GPU_ClockClkVfPointsSetControl,
                    Status::NotSupported,
                )));
            }
        }

        Ok(())
    }

    /// Like [`set_vfp_range_private`] but writes a DIFFERENT raw mode-1
    /// value per point (one RMW cycle, per-point patch). `deltas` must
    /// contain exactly `end - start + 1` entries in index order. Used by
    /// the CLI `--raw-converted` path, which translates a single MHz
    /// target through each point's own g(def) prior (C/D0 vary with def).
    pub fn set_vfp_range_per_point_private(
        &self,
        bank: usize,
        start: usize,
        end: usize,
        deltas: &[i16],
    ) -> crate::Result<()> {
        trace!(
            "gpu.set_vfp_range_per_point_private(bank={bank}, {start}..={end}, {} pts)",
            deltas.len()
        );
        use crate::sys::api::NvAPI_GPU_ClockClkVfPointsSetControl;

        if bank > 1 || start > end || end >= clock::undocumented::clk_vfp_control::POINTS {
            return Err(crate::Error::ArgumentRange(Default::default()));
        }
        if deltas.len() != end - start + 1 {
            return Err(crate::Error::ArgumentRange(Default::default()));
        }

        // Shared Info ladder + control tier probe (previously modern-only,
        // which failed -9 on Volta/R535-era drivers where reads still work).
        let (info, legacy_info, _info_magic) = self.vfp_info_probe()?;
        let (mut snapshot, control_layout, control_stamp) =
            self.vfp_control_get_snapshot(&info, legacy_info)?;
        let original = Self::vfp_control_clone(&snapshot);

        if control_layout == VfpControlLayout::Legacy {
            if bank != 0 {
                return Err(crate::Error::ArgumentRange(Default::default()));
            }
            for r in 0..255usize {
                if !(start..=end).contains(&r) {
                    snapshot.legacy_set_neutral(r);
                }
            }
            for (offset, idx) in (start..=end).enumerate() {
                snapshot
                    .legacy_set_mode_value(idx, 1, (deltas[offset] as i32) as u32)
                    .ok_or_else(|| crate::Error::ArgumentRange(Default::default()))?;
            }
        } else {
            let user_type = if bank == 0 { 8 } else { 6 };
            for (offset, idx) in (start..=end).enumerate() {
                snapshot
                    .set_mask_bit(bank, idx)
                    .ok_or_else(|| crate::Error::ArgumentRange(Default::default()))?;
                snapshot
                    .set_record_type(bank, idx, user_type)
                    .ok_or_else(|| crate::Error::ArgumentRange(Default::default()))?;
                snapshot
                    .set_delta(bank, idx, deltas[offset])
                    .ok_or_else(|| crate::Error::ArgumentRange(Default::default()))?;
            }
        }

        let st = unsafe {
            NvAPI_GPU_ClockClkVfPointsSetControl(self.0, ptr::from_ref(&*snapshot).cast())
        };
        crate::status_result(sys::Api::NvAPI_GPU_ClockClkVfPointsSetControl, st)
            .map_err(crate::Error::from)?;

        if control_layout == VfpControlLayout::Legacy {
            return Ok(());
        }

        // verify first + last point took mode=1 with the requested value
        let mut verify = Self::vfp_control_box(&info, legacy_info, control_stamp);
        if self.vfp_post_set_readback(&mut verify)? {
            let start_ok = verify.mode(bank, start).unwrap_or(0) == 1
                && (verify.value(bank, start).unwrap_or(0) as i16) == deltas[0];
            let end_ok = verify.mode(bank, end).unwrap_or(0) == 1
                && (verify.value(bank, end).unwrap_or(0) as i16) == deltas[deltas.len() - 1];
            if !start_ok || !end_ok {
                let st = unsafe {
                    NvAPI_GPU_ClockClkVfPointsSetControl(self.0, ptr::from_ref(&*original).cast())
                };
                restore_set_status(sys::Api::NvAPI_GPU_ClockClkVfPointsSetControl, st)?;
                return Err(crate::Error::Nvapi(crate::NvapiError::new(
                    sys::Api::NvAPI_GPU_ClockClkVfPointsSetControl,
                    Status::NotSupported,
                )));
            }
        }
        Ok(())
    }

    /// Reset every present V/F curve point on `bank` to its default
    /// frequency by clearing any applied mode-0 (absolute kHz) override —
    /// i.e. write mode 0 / value 0 to each present point in a single RMW
    /// cycle (one GetControl → patch all → SetControl → readback verify).
    ///
    /// This is the private-family analogue of the public `reset_vfp` /
    /// `core_reset_vfp`, but unlike those (which route through the pstate20
    /// or public Client VfPoints families and therefore cannot clear
    /// private mode-0 overrides), it writes the SAME 0xFEC00D04
    /// SetControl that `set_vfp_point_private` uses — so it actually clears
    /// the mode-0 raw/converted offsets the private write paths apply.
    ///
    /// Only points the driver reports as present (per GetInfo's per-bank
    /// masks) are touched; absent points keep their (zero) mask bit and
    /// are skipped by the SET handler. `bank` 0 is the V/F curve bank;
    /// bank 1 holds pstate-class records and is reset the same way.
    ///
    /// Returns the count of points written (present points patched), for
    /// caller-side diagnostics. `Ok(0)` means the family is present but
    /// the bank has no points (an empty GPU, e.g. during hot-remove).
    pub fn reset_vfp_private(&self, bank: usize, only_mode: Option<u32>) -> crate::Result<usize> {
        trace!("gpu.reset_vfp_private(bank={bank}, only_mode={only_mode:?})");
        use crate::sys::api::NvAPI_GPU_ClockClkVfPointsSetControl;

        if bank > 1 {
            return Err(crate::Error::ArgumentRange(Default::default()));
        }

        // Shared Info ladder + control tier probe: previously modern-only,
        // so whole-bank reset failed -9 on Volta/R535-era drivers.
        let (info, legacy_info, _info_magic) = self.vfp_info_probe()?;
        let (mut snapshot, control_layout, control_stamp) =
            self.vfp_control_get_snapshot(&info, legacy_info)?;
        let original = Self::vfp_control_clone(&snapshot);

        // 3. Patch every PRESENT point to mode 0 / value 0 (clear override).
        let mut written = 0usize;
        let mut first_patched: Option<usize> = None;
        let mut last_patched: Option<usize> = None;
        if control_layout == VfpControlLayout::Legacy {
            if bank != 0 {
                return Err(crate::Error::ArgumentRange(Default::default()));
            }
            // Legacy normalized geometry: mode@rec+0 + value@rec+0x24.
            // Scrub all records neutral (mode 0 / value 0); count present
            // bits from the info mask. Legacy SET is effectively inert on
            // R391 (write matrix), so the SET status is the gate.
            for r in 0..255usize {
                snapshot.legacy_set_neutral(r);
            }
            for r in 0..255usize {
                if info.rest[r / 8] & (1 << (r % 8)) != 0 {
                    first_patched.get_or_insert(r);
                    last_patched = Some(r);
                    written += 1;
                }
            }
        } else {
            let user_type = if bank == 0 { 8 } else { 6 };
            for idx in 0..clock::undocumented::clk_vfp_control::POINTS {
                if !info.point_present(bank, idx).unwrap_or(false) {
                    continue;
                }
                if let Some(want) = only_mode {
                    if snapshot.mode(bank, idx).unwrap_or(0) != want {
                        continue;
                    }
                }
                snapshot
                    .set_record_type(bank, idx, user_type)
                    .ok_or_else(|| crate::Error::ArgumentRange(Default::default()))?;
                snapshot
                    .set_absolute(bank, idx, 0)
                    .ok_or_else(|| crate::Error::ArgumentRange(Default::default()))?;
                first_patched.get_or_insert(idx);
                last_patched = Some(idx);
                written += 1;
            }
        }

        // 4. SetControl — pass the Box's inner pointer.
        let st = unsafe {
            NvAPI_GPU_ClockClkVfPointsSetControl(self.0, ptr::from_ref(&*snapshot).cast())
        };
        crate::status_result(sys::Api::NvAPI_GPU_ClockClkVfPointsSetControl, st)
            .map_err(crate::Error::from)?;

        // 5. Readback + verify the first and last patched points took
        // mode 0 / value 0. Present-but-empty bank (written==0) skips.
        if written > 0 && control_layout == VfpControlLayout::Modern {
            let mut verify = Self::vfp_control_box(&info, legacy_info, control_stamp);
            // The -9 settling window (see vfp_post_set_readback) skips the
            // check — the SET status is the gate, same as every write path.
            if self.vfp_post_set_readback(&mut verify)? {
                for idx in [first_patched, last_patched].into_iter().flatten() {
                    let mode = verify.mode(bank, idx).unwrap_or(1);
                    let value = verify.value(bank, idx).unwrap_or(1);
                    if mode != 0 || value != 0 {
                        let st = unsafe {
                            NvAPI_GPU_ClockClkVfPointsSetControl(
                                self.0,
                                ptr::from_ref(&*original).cast(),
                            )
                        };
                        restore_set_status(sys::Api::NvAPI_GPU_ClockClkVfPointsSetControl, st)?;
                        return Err(crate::Error::Nvapi(crate::NvapiError::new(
                            sys::Api::NvAPI_GPU_ClockClkVfPointsSetControl,
                            Status::NotSupported,
                        )));
                    }
                }
            }
        }

        Ok(written)
    }

    // --- PerfVfeEqu / PerfVfeVar family (escape 0x070001C6) ----------------
    //
    // The THIRD V/F edit surface: RM voltage-frequency EQUATIONS (Equ) and
    // VARIABLES (Var). GETs live-verified on Ada 4060 Laptop / R610.74
    // (probe_vfe example); SETs are elevation-gated and stay at this layer.

    /// PerfVfeEqu GET_INFO (ID 0x8D49471C, RM 0x2080A0B5): equation
    /// directory — mask + per-entry records with per-stamp geometry
    /// (621.01: 83996/209092/221508/885828, richest accepted tier first so
    /// the directory mask matches the paired EquControl tier). The echoed
    /// stamp is validated.
    pub fn vfe_equ_info(&self) -> crate::Result<crate::clock::VfeEquInfo> {
        trace!("gpu.vfe_equ_info()");
        let mut cache = BTreeMap::new();
        self.vfe_equ_info_cached(&mut cache)
    }

    /// Tier ladder over EquInfo with a per-call tier cache: each successful
    /// stamp is fetched at most once, so the paired 885828 mask needed by
    /// [`Self::vfe_equ_control_solver`] is not fetched again if it was
    /// already read for the directory result. Failed tiers are not cached
    /// (they may be retried once if queried again in the same call).
    fn vfe_equ_info_cached(
        &self,
        cache: &mut BTreeMap<u32, crate::clock::VfeEquInfo>,
    ) -> crate::Result<crate::clock::VfeEquInfo> {
        use clock::undocumented::vfe_tiers;
        let mut last = crate::Error::Nvapi(crate::NvapiError::new(
            sys::Api::NvAPI_GPU_PerfVfeEquGetInfo,
            Status::IncompatibleStructVersion,
        ));
        for stamp in vfe_tiers::EQU_INFO_RICHEST_FIRST {
            match fetch_cached_tier(cache, stamp, |s| self.vfe_equ_info_tier(s)) {
                Ok(v) => return Ok(v),
                Err(e) => {
                    trace!("vfe_equ_info: stamp {stamp} failed: {e}");
                    last = e;
                }
            }
        }
        Err(last)
    }

    /// Fetch + decode one PerfVfeEqu GetInfo tier. Buffer size equals the
    /// accepted stamp; mask width / entries base / record stride are
    /// selected per stamp from [`clock::undocumented::vfe_tiers`].
    fn vfe_equ_info_tier(&self, stamp: u32) -> crate::Result<crate::clock::VfeEquInfo> {
        use crate::sys::api::NvAPI_GPU_PerfVfeEquGetInfo;
        use clock::undocumented::vfe_tiers;
        let geo = vfe_tiers::equ_info_geometry(stamp)
            .ok_or_else(|| crate::Error::ArgumentRange(Default::default()))?;
        let size = stamp as usize;
        let required = geo.entries_base + geo.stride * geo.max_entries;
        if size < required || size < geo.entries_base {
            return Err(crate::Error::ArgumentRange(Default::default()));
        }
        let mut buf = vec![0u8; size];
        buf[0..4].copy_from_slice(&stamp.to_le_bytes());
        let st = unsafe { NvAPI_GPU_PerfVfeEquGetInfo(self.0, buf.as_mut_ptr().cast()) };
        crate::status_result(sys::Api::NvAPI_GPU_PerfVfeEquGetInfo, st)?;
        if read_u32(&buf, 0) != stamp {
            return Err(crate::Error::Nvapi(crate::NvapiError::new(
                sys::Api::NvAPI_GPU_PerfVfeEquGetInfo,
                Status::IncompatibleStructVersion,
            )));
        }
        parse_vfe_equ_info(stamp, &buf).ok_or_else(|| {
            crate::Error::Nvapi(crate::NvapiError::new(
                sys::Api::NvAPI_GPU_PerfVfeEquGetInfo,
                Status::DataNotFound,
            ))
        })
    }

    /// One EquControl attempt with the info mask copied at this tier's mask
    /// width (remaining bytes zero-padded, never expanded to u32::MAX).
    /// Returns None when the handler rejects or answers with a skeleton;
    /// the caller walks the tier table.
    fn vfe_equ_control_try(
        &self,
        stamp: u32,
        info_mask: &[u8],
    ) -> Option<crate::clock::VfeEquControl> {
        use crate::sys::api::NvAPI_GPU_PerfVfeEquGetControl;
        use clock::undocumented::vfe_equ_control;
        use clock::undocumented::vfe_tiers;
        let geo = vfe_tiers::equ_control_geometry(stamp)?;
        let size = stamp as usize;
        let required = geo.entries_base + geo.stride * geo.max_entries;
        if size < required || info_mask.len() < geo.mask_len {
            return None;
        }
        let mut buf = vec![0u8; size];
        buf[0..4].copy_from_slice(&stamp.to_le_bytes());
        buf[vfe_equ_control::MASK..vfe_equ_control::MASK + geo.mask_len]
            .copy_from_slice(&info_mask[..geo.mask_len]);
        let st = unsafe { NvAPI_GPU_PerfVfeEquGetControl(self.0, buf.as_mut_ptr().cast()) };
        if crate::status_result(sys::Api::NvAPI_GPU_PerfVfeEquGetControl, st).is_err() {
            return None;
        }
        if read_u32(&buf, 0) != stamp {
            return None;
        }
        parse_vfe_equ_control(stamp, &buf)
    }

    /// Solve EquControl over the paired tier table. Each EquInfo tier's mask
    /// is paired with its matching EquControl capacity stamps, strongest pair
    /// first (885828 -> 1410116/352580, then 221508 -> ..., 209092 -> ...,
    /// 83996 -> 85016). A fallback control stamp whose mask width cannot
    /// carry every bit of the info mask is skipped (no silent truncation).
    /// `cache` holds every EquInfo tier already fetched in this call, so a
    /// paired tier is never fetched twice and `vfe_tables()` can share its
    /// directory result with the solver.
    fn vfe_equ_control_solver(
        &self,
        cache: &mut BTreeMap<u32, crate::clock::VfeEquInfo>,
    ) -> crate::Result<crate::clock::VfeEquControl> {
        use clock::undocumented::vfe_tiers;
        let mut last = crate::Error::Nvapi(crate::NvapiError::new(
            sys::Api::NvAPI_GPU_PerfVfeEquGetControl,
            Status::IncompatibleStructVersion,
        ));
        for pair in vfe_tiers::EQU_TIERS {
            let info =
                match fetch_cached_tier(cache, pair.info_stamp, |s| self.vfe_equ_info_tier(s)) {
                    Ok(i) => i,
                    Err(e) => {
                        trace!("vfe_equ_control: info tier {} failed: {e}", pair.info_stamp);
                        last = e;
                        continue;
                    }
                };
            let mask = vfe_mask_bytes_from_bits(&info.mask_bits);
            for &control_stamp in pair.control_stamps {
                if !vfe_control_mask_fits_info_bits(&info.mask_bits, control_stamp) {
                    trace!(
                        "vfe_equ_control: pair info {} -> control {} would truncate mask bits; skipping",
                        pair.info_stamp, control_stamp
                    );
                    continue;
                }
                if let Some(ctrl) = self.vfe_equ_control_try(control_stamp, &mask) {
                    trace!(
                        "vfe_equ_control: paired info {} with control {} ({} entries)",
                        pair.info_stamp,
                        control_stamp,
                        ctrl.entries.len()
                    );
                    return Ok(ctrl);
                }
                trace!(
                    "vfe_equ_control: pair info {} -> control {} rejected/skeleton",
                    pair.info_stamp, control_stamp
                );
            }
            last = crate::Error::Nvapi(crate::NvapiError::new(
                sys::Api::NvAPI_GPU_PerfVfeEquGetControl,
                Status::NotSupported,
            ));
        }
        Err(last)
    }

    /// PerfVfeEqu GET_CONTROL (ID 0x4C75C9FE, RM 0x2080A0B6). Pairs each
    /// accepted EquInfo tier with its matching EquControl tier and copies
    /// the exact mask bits (no u32::MAX expansion). Falls back across all
    /// modeled capacity classes; zero-seed status-0 skeletons are rejected.
    /// `crate::clock::VfeTablesSnapshot` via [`Self::vfe_tables`] gives a
    /// partial-result view that preserves the other three tables on failure.
    pub fn vfe_equ_control(&self) -> crate::Result<crate::clock::VfeEquControl> {
        trace!("gpu.vfe_equ_control()");
        let mut cache = BTreeMap::new();
        self.vfe_equ_control_solver(&mut cache)
    }

    /// Partial-result PerfVFE reader: each of the four tables is queried
    /// independently and stored even if another sub-query fails. This is the
    /// API that closes F105/G34 (previously one EquControl failure discarded
    /// the three successful tables). `equ_info` is reused inside the
    /// EquControl pairing to avoid an unnecessary duplicate call.
    pub fn vfe_tables(&self) -> crate::clock::VfeTablesSnapshot {
        trace!("gpu.vfe_tables()");
        let mut out = crate::clock::VfeTablesSnapshot::default();
        match self.vfe_var_info() {
            Ok(v) => out.var_info = Some(v),
            Err(e) => out.var_info_error = Some(e.to_string()),
        }
        match self.vfe_var_control() {
            Ok(v) => out.var_control = Some(v),
            Err(e) => out.var_control_error = Some(e.to_string()),
        }
        // Shared per-call EquInfo tier cache: the directory query and the
        // paired control solver see every fetched stamp only once (no
        // duplicate 918-KB EquInfo tier fetches on GB10).
        let mut equ_info_cache: BTreeMap<u32, crate::clock::VfeEquInfo> = BTreeMap::new();
        match self.vfe_equ_info_cached(&mut equ_info_cache) {
            Ok(v) => out.equ_info = Some(v),
            Err(e) => out.equ_info_error = Some(e.to_string()),
        }
        match self.vfe_equ_control_solver(&mut equ_info_cache) {
            Ok(v) => out.equ_control = Some(v),
            Err(e) => out.equ_control_error = Some(e.to_string()),
        }
        out
    }

    /// PerfVfeEqu SET_CONTROL (ID 0x68B798C4) — DANGEROUS equation write,
    /// elevation-gated. Takes a prepared control block (snapshot from a
    /// GetControl buffer re-read via this method's buffer conventions).
    /// Only for privileged tooling; not exposed to hi/core/CLI.
    pub fn set_vfe_equ_control_raw(&self, block: &[u8]) -> crate::Result<()> {
        trace!("gpu.set_vfe_equ_control_raw(len={})", block.len());
        use crate::sys::api::NvAPI_GPU_PerfVfeEquSetControl;
        if block.len() < 4 || block.len() > clock::undocumented::vfe_equ_control::SIZE_MAX {
            return Err(crate::Error::ArgumentRange(Default::default()));
        }
        let st = unsafe { NvAPI_GPU_PerfVfeEquSetControl(self.0, block.as_ptr().cast()) };
        crate::status_result(sys::Api::NvAPI_GPU_PerfVfeEquSetControl, st)
            .map_err(crate::Error::from)?;
        Ok(())
    }

    /// PerfVfeVar GET_INFO (ID 0xB9DA41D6, RM 0x2080A0B1): variable
    /// directory. Tier ladder tries the rich 3118440 tier (32-byte mask@+4,
    /// 255 x 11200 B records at offset 0, type@+296) then the calibrated
    /// 70344 tier. Unmodeled accepted stamps (70600/489736/0x15F424) are
    /// deliberately not decoded.
    pub fn vfe_var_info(&self) -> crate::Result<crate::clock::VfeVarInfo> {
        trace!("gpu.vfe_var_info()");
        use clock::undocumented::vfe_var_info;
        let mut last = crate::Error::Nvapi(crate::NvapiError::new(
            sys::Api::NvAPI_GPU_PerfVfeVarGetInfo,
            Status::IncompatibleStructVersion,
        ));
        for stamp in [vfe_var_info::LARGE_MAGIC, vfe_var_info::MAGIC] {
            match self.vfe_var_info_tier(stamp) {
                Ok(v) => return Ok(v),
                Err(e) => {
                    trace!("vfe_var_info: stamp {stamp} failed: {e}");
                    last = e;
                }
            }
        }
        Err(last)
    }

    fn vfe_var_info_tier(&self, stamp: u32) -> crate::Result<crate::clock::VfeVarInfo> {
        use crate::sys::api::NvAPI_GPU_PerfVfeVarGetInfo;
        use clock::undocumented::vfe_var_info as layout;
        let large = stamp == layout::LARGE_MAGIC;
        let size = if large {
            layout::LARGE_SIZE
        } else {
            layout::SIZE
        };
        let mut buf = vec![0u8; size];
        buf[0..4].copy_from_slice(&stamp.to_le_bytes());
        let st = unsafe { NvAPI_GPU_PerfVfeVarGetInfo(self.0, buf.as_mut_ptr().cast()) };
        crate::status_result(sys::Api::NvAPI_GPU_PerfVfeVarGetInfo, st)?;
        parse_vfe_var_info(stamp, &buf)
    }
    /// PerfVfeVar GET_CONTROL (ID 0x5D387298, RM 0x2080A0B3). Tier ladder
    /// tries the rich 171976 tier (32-byte selection mask@+4; count@+0x24;
    /// 160 B records @+0x68 indexed by mask bit) then the calibrated 68300
    /// tier (mask 0xFFFF @+4, count@+8, 88 B records @+76). The accepted-but-
    /// unmodeled 0x3ABBC stamp is not sent.
    ///
    /// Mask selection matters: the handler echoes an empty table when the
    /// request mask contains bits it does not support (live RTX 2080 Ti /
    /// 620.70.10: mask 0xFFFFFFFF returns status 0 / count 0, mask 0xFFFF or
    /// 0x7FFFF populates records; mask bits 0..18 = the VarGetInfo output
    /// mask). The large tier therefore seeds the mask from `vfe_var_info()`
    /// when that reports the large-tier table, then retries 0xFFFF and
    /// finally 0xFFFFFFFF before falling back to the small tier.
    pub fn vfe_var_control(&self) -> crate::Result<crate::clock::VfeVarControl> {
        trace!("gpu.vfe_var_control()");
        use clock::undocumented::vfe_var_control as layout;
        let preferred_large_mask = self.vfe_large_control_mask();
        let mut last = crate::Error::Nvapi(crate::NvapiError::new(
            sys::Api::NvAPI_GPU_PerfVfeVarGetControl,
            Status::IncompatibleStructVersion,
        ));
        for stamp in [layout::LARGE_MAGIC, layout::MAGIC] {
            match self.vfe_var_control_tier(stamp, preferred_large_mask.as_ref()) {
                Ok(v) => return Ok(v),
                Err(e) => {
                    trace!("vfe_var_control: stamp {stamp} failed: {e}");
                    last = e;
                }
            }
        }
        Err(last)
    }

    /// 32-byte large-tier control mask derived from VarGetInfo's published
    /// mask bits, when VarGetInfo itself answered the large tier. None when
    /// VarGetInfo is absent/degraded (callers then use the probe ladder).
    fn vfe_large_control_mask(&self) -> Option<[u8; 32]> {
        let info = self.vfe_var_info().ok()?;
        if info.stamp != clock::undocumented::vfe_var_info::LARGE_MAGIC || info.mask_bits.is_empty()
        {
            return None;
        }
        let full = vfe_mask_bytes_from_bits(&info.mask_bits);
        let mut mask = [0u8; 32];
        mask.copy_from_slice(&full[..32]);
        (mask.iter().any(|&b| b != 0)).then_some(mask)
    }

    fn vfe_var_control_tier(
        &self,
        stamp: u32,
        preferred_large_mask: Option<&[u8; 32]>,
    ) -> crate::Result<crate::clock::VfeVarControl> {
        use clock::undocumented::vfe_var_control as layout;
        if stamp == layout::LARGE_MAGIC {
            let mut last = None;
            for mask in vfe_large_probe_masks(preferred_large_mask) {
                match self.vfe_var_control_read(stamp, Some(&mask)) {
                    Ok(v) => return Ok(v),
                    // An unsupported mask bit yields a status-0 empty echo;
                    // the parser reports DataNotFound. Retry the next mask.
                    Err(e) if e.nvapi_status() == Some(Status::DataNotFound) => {
                        last = Some(e);
                    }
                    Err(e) => return Err(e),
                }
            }
            return Err(last.unwrap_or_else(|| {
                crate::Error::Nvapi(crate::NvapiError::new(
                    sys::Api::NvAPI_GPU_PerfVfeVarGetControl,
                    Status::DataNotFound,
                ))
            }));
        }
        self.vfe_var_control_read(stamp, None)
    }

    fn vfe_var_control_read(
        &self,
        stamp: u32,
        large_mask: Option<&[u8; 32]>,
    ) -> crate::Result<crate::clock::VfeVarControl> {
        use crate::sys::api::NvAPI_GPU_PerfVfeVarGetControl;
        use clock::undocumented::vfe_var_control as layout;
        let size = if stamp == layout::LARGE_MAGIC {
            layout::LARGE_SIZE
        } else {
            layout::SIZE
        };
        let mut buf = vec![0u8; size];
        buf[0..4].copy_from_slice(&stamp.to_le_bytes());
        if stamp == layout::LARGE_MAGIC {
            let mask = large_mask.copied().unwrap_or_else(|| {
                let mut m = [0u8; 32];
                m[..4].copy_from_slice(&0xFFFFu32.to_le_bytes());
                m
            });
            buf[layout::LARGE_MASK..layout::LARGE_MASK + layout::LARGE_MASK_LEN]
                .copy_from_slice(&mask);
        } else {
            buf[layout::MASK..layout::MASK + 4].copy_from_slice(&0xFFFFu32.to_le_bytes());
        }
        let st = unsafe { NvAPI_GPU_PerfVfeVarGetControl(self.0, buf.as_mut_ptr().cast()) };
        crate::status_result(sys::Api::NvAPI_GPU_PerfVfeVarGetControl, st)?;
        parse_vfe_var_control(stamp, &buf)
    }

    /// PerfVfeVar SET_CONTROL (ID 0x79FA23A2) — DANGEROUS variable write,
    /// elevation-gated. Only for privileged tooling.
    pub fn set_vfe_var_control_raw(&self, block: &[u8]) -> crate::Result<()> {
        trace!("gpu.set_vfe_var_control_raw(len={})", block.len());
        use crate::sys::api::NvAPI_GPU_PerfVfeVarSetControl;
        // Validate the complete fixed-size block header BEFORE any gate or
        // read: mask@+4 / count@+8 require at least 12 bytes, and the driver
        // consumes the full NV_PERF_VFE_VAR_CONTROL struct (68300 B), so a
        // short buffer is both an out-of-bounds read here and an FFI overrun
        // there. The old >=4 check panicked in read_u32 on 4..11-byte blocks.
        let (mask, count) = validate_vfe_var_control_raw_block(block)?;
        // Same F119 preconditions as the typed entry write: boost must be 0%
        // and the documented identity bootstrap must verify (fails closed on
        // GB10). Also refuse any raw block that would write a record's
        // dword0 type tag (mask-selected records with nonzero byte0).
        self.vfe_var_write_boost_gate()?;
        self.vfe_var_identity_gate()?;
        for i in 0..count as usize {
            if mask & (1u32 << (i & 31)) == 0 {
                continue;
            }
            let base = clock::undocumented::vfe_var_control::ENTRIES
                + clock::undocumented::vfe_var_control::STRIDE * i;
            if base + 4 > block.len() {
                break;
            }
            // A nonzero type tag at record+0 is legitimate in a snapshot
            // block, so raw writes cannot distinguish a type-tag mutation
            // from an echoed snapshot; require the caller to use the typed
            // set_vfe_var_entry path instead.
            if read_u32(block, base) != 0 {
                return Err(crate::Error::ArgumentRange(Default::default()));
            }
        }
        let st = unsafe { NvAPI_GPU_PerfVfeVarSetControl(self.0, block.as_ptr().cast()) };
        crate::status_result(sys::Api::NvAPI_GPU_PerfVfeVarSetControl, st)
            .map_err(crate::Error::from)?;
        Ok(())
    }

    /// Typed PerfVfeVar write — the mVolt+ "BIOS override / experimental
    /// voltage offsets" push lane (mVolt+ 0.50.13 `sub_14028AEF0` a4=1 →
    /// `sub_14028C390` converge loop; IDs cracked 2026-11-14, see
    /// docs/reverse-engineering/nvapi/mvolt-0.50.13-write-paths.md §7).
    ///
    /// Protocol (mVolt+ recipe): snapshot GET (same 0xFFFF seeding as
    /// [`Self::vfe_var_control`]) → patch one dword of entry `index` →
    /// SET the whole block → re-GET until the field reads back at the
    /// target for **2 consecutive** polls (50 ms apart, ≤12 rounds) →
    /// on any failure SET the untouched snapshot back and report
    /// [`crate::Error::RetainMismatch`].
    ///
    /// `dword_off` indexes 4-byte words within the 88-byte record
    /// (payload starts at +4; valid 1..21 — word 0 is the record type tag
    /// and is refused). Entry semantics are type-tagged per
    /// the Var GetInfo directory — consult `vfe_var_info()` before writing;
    /// the driver is the final validator and will refuse nonsense fields by
    /// not retaining them.
    pub fn set_vfe_var_entry(
        &self,
        index: usize,
        dword_off: usize,
        value: u32,
    ) -> crate::Result<u32> {
        trace!("gpu.set_vfe_var_entry({index}, dword {dword_off}, {value:#x})");
        use crate::sys::api::{NvAPI_GPU_PerfVfeVarGetControl, NvAPI_GPU_PerfVfeVarSetControl};
        use clock::undocumented::{NV_PERF_VFE_VAR_CONTROL, vfe_var_control};

        // F119 semantic guards before touching the driver:
        //  * never write dword 0 (the record type tag) — payload starts at 1;
        //  * require the documented mVolt+ boost-0% precondition;
        //  * require the documented small-EquControl -> V2 1024-B identity
        //    bootstrap to verify; fail closed where it cannot be verified
        //    (the identity slices are rejected on GB10);
        //  * require the variable to be present in the Var GetInfo directory
        //    with a known type tag (2/3/5/7/8/9/10/11/13/15/17/18).
        if dword_off == 0 || dword_off >= vfe_var_control::STRIDE / 4 {
            return Err(crate::Error::ArgumentRange(sys::ArgumentRangeError::new(
                dword_off as i64,
            )));
        }
        if index >= vfe_var_control::MAX_ENTRIES {
            return Err(crate::Error::ArgumentRange(sys::ArgumentRangeError::new(
                index as i64,
            )));
        }
        self.vfe_var_write_boost_gate()?;
        self.vfe_var_identity_gate()?;
        let var_info = self.vfe_var_info()?;
        let present = var_info.mask_bits.contains(&(index as u32));
        let ty = var_info
            .entries
            .iter()
            .find(|e| e.index == index as u32)
            .map(|e| e.entry_type);
        if !present
            || !matches!(
                ty,
                Some(2 | 3 | 5 | 7 | 8 | 9 | 10 | 11 | 13 | 15 | 17 | 18)
            )
        {
            return Err(crate::Error::ArgumentRange(sys::ArgumentRangeError::new(
                index as i64,
            )));
        }

        // snapshot GET — the buffer comes back in the driver-sanctioned shape
        let mut buf = vec![0u8; vfe_var_control::SIZE];
        buf[0..4].copy_from_slice(&vfe_var_control::MAGIC.to_le_bytes());
        buf[4..8].copy_from_slice(&0xFFFF_u32.to_le_bytes());
        let st = unsafe { NvAPI_GPU_PerfVfeVarGetControl(self.0, buf.as_mut_ptr().cast()) };
        crate::status_result(sys::Api::NvAPI_GPU_PerfVfeVarGetControl, st)
            .map_err(crate::Error::from)?;
        if read_u32(&buf, 0) != vfe_var_control::MAGIC {
            return Err(crate::Error::Nvapi(crate::NvapiError::new(
                sys::Api::NvAPI_GPU_PerfVfeVarGetControl,
                Status::IncompatibleStructVersion,
            )));
        }
        let snapshot = buf.clone();

        let count =
            unsafe { (&*buf.as_ptr().cast::<NV_PERF_VFE_VAR_CONTROL>()).count() }.unwrap_or(0);
        if index >= count as usize {
            return Err(crate::Error::ArgumentRange(sys::ArgumentRangeError::new(
                index as i64,
            )));
        }

        // patch the target dword (absolute offset = header + index*stride + word*4)
        let abs = vfe_var_control::ENTRIES + index * vfe_var_control::STRIDE + dword_off * 4;
        let old = u32::from_le_bytes(buf[abs..abs + 4].try_into().unwrap());
        buf[abs..abs + 4].copy_from_slice(&value.to_le_bytes());

        let readback = || -> Option<u32> {
            let mut probe = vec![0u8; vfe_var_control::SIZE];
            probe[0..4].copy_from_slice(&vfe_var_control::MAGIC.to_le_bytes());
            probe[4..8].copy_from_slice(&0xFFFF_u32.to_le_bytes());
            let st = unsafe { NvAPI_GPU_PerfVfeVarGetControl(self.0, probe.as_mut_ptr().cast()) };
            if crate::status_result(sys::Api::NvAPI_GPU_PerfVfeVarGetControl, st).is_err() {
                return None;
            }
            Some(u32::from_le_bytes(probe[abs..abs + 4].try_into().unwrap()))
        };
        let restore = || -> crate::Result<()> {
            let st = unsafe { NvAPI_GPU_PerfVfeVarSetControl(self.0, snapshot.as_ptr().cast()) };
            crate::status_result(sys::Api::NvAPI_GPU_PerfVfeVarSetControl, st)
                .map_err(crate::Error::from)
        };

        // SET the patched block. If the SET fails, the driver may still have
        // consumed part of the buffer, so attempt the snapshot restore and
        // propagate the restore failure (if any) in preference to the original
        // error — a failed rollback is the more dangerous outcome.
        let st = unsafe { NvAPI_GPU_PerfVfeVarSetControl(self.0, buf.as_ptr().cast()) };
        if let Err(set_err) = crate::status_result(sys::Api::NvAPI_GPU_PerfVfeVarSetControl, st) {
            match restore() {
                Ok(()) => return Err(set_err.into()),
                Err(restore_err) => {
                    warn!(
                        "set_vfe_var_entry: SET failed ({set_err}); rollback also failed: {restore_err}"
                    );
                    return Err(rollback_failed(restore_err));
                }
            }
        }

        // converge: mVolt requires 2 consecutive matching reads (50 ms, ≤12)
        let mut consecutive = 0usize;
        let mut retained = None;
        for _ in 0..12 {
            std::thread::sleep(std::time::Duration::from_millis(50));
            match readback() {
                Some(v) if v == value => {
                    consecutive += 1;
                    retained = Some(v);
                    if consecutive >= 2 {
                        return Ok(old);
                    }
                }
                Some(v) => {
                    consecutive = 0;
                    retained = Some(v);
                }
                None => break,
            }
        }
        // not retained — roll the snapshot back and PROPAGATE the rollback
        // result: a successful restore reports RetainMismatch; a failed restore
        // surfaces RollbackFailed so callers know the GPU may hold the patch.
        match restore() {
            Ok(()) => Err(crate::Error::RetainMismatch {
                what: "PerfVfeVar entry dword",
                wrote: value as i32,
                retained: retained.map(|v| v as i32).unwrap_or(-1),
            }),
            Err(restore_err) => {
                warn!("set_vfe_var_entry: not retained and rollback failed: {restore_err}");
                Err(rollback_failed(restore_err))
            }
        }
    }

    /// Boost-0% precondition for the experimental VFE override lane:
    /// mVolt+ refuses to run unless Voltage Boost reads back exactly 0 %.
    /// Fail closed when the boost control cannot be read.
    fn vfe_var_write_boost_gate(&self) -> crate::Result<()> {
        let boost = self.core_voltage_boost()?;
        if boost.0 != 0 {
            warn!(
                "vfe_var_write_boost_gate: Voltage Boost is {}% (requires 0%) — refusing VFE write",
                boost.0
            );
            return Err(crate::Error::Nvapi(crate::NvapiError::new(
                sys::Api::NvAPI_GPU_ClientVoltRailsGetControl,
                Status::NotSupported,
            )));
        }
        Ok(())
    }

    /// Documented mVolt+ identity bootstrap check (read-only): GET the small
    /// EquControl 85016 with the exact 83996 EquInfo mask, take the first
    /// 1024 B of the response as the identity block, feed it to EquControl
    /// 1410116, and require a status-0 response with substantive payload
    /// (richness > 8 nonzero dwords). Zero/identity slices on GB10 are
    /// rejected (-1), so this fails closed there while passing on cards where
    /// the large VFE write lane is actually consumable.
    fn vfe_var_identity_gate(&self) -> crate::Result<()> {
        use crate::sys::api::{NvAPI_GPU_PerfVfeEquGetControl, NvAPI_GPU_PerfVfeEquGetInfo};
        use clock::undocumented::{vfe_equ_control, vfe_equ_info};
        let mut small_mask = vec![0u8; 32];
        {
            let mut buf = vec![0u8; vfe_equ_info::SIZE];
            buf[0..4].copy_from_slice(&vfe_equ_info::MAGIC.to_le_bytes());
            let st = unsafe { NvAPI_GPU_PerfVfeEquGetInfo(self.0, buf.as_mut_ptr().cast()) };
            crate::status_result(sys::Api::NvAPI_GPU_PerfVfeEquGetInfo, st)?;
            if read_u32(&buf, 0) != vfe_equ_info::MAGIC {
                return Err(crate::Error::Nvapi(crate::NvapiError::new(
                    sys::Api::NvAPI_GPU_PerfVfeEquGetInfo,
                    Status::IncompatibleStructVersion,
                )));
            }
            small_mask.copy_from_slice(
                &buf[vfe_equ_info::MASK..vfe_equ_info::MASK + vfe_equ_info::MASK_LEN],
            );
        }
        // Small tier GET for the identity block. 85016's mask is 32 B (the
        // 83996 EquInfo tier is 32 B / 256 bits); the remaining bytes of the
        // 1024-B identity slice are driver-filled data, not mask input.
        let mut small = vec![0u8; vfe_equ_control::MAGIC_MIN as usize];
        small[0..4].copy_from_slice(&vfe_equ_control::MAGIC_MIN.to_le_bytes());
        small[vfe_equ_control::MASK..vfe_equ_control::MASK + small_mask.len()]
            .copy_from_slice(&small_mask);
        let st = unsafe { NvAPI_GPU_PerfVfeEquGetControl(self.0, small.as_mut_ptr().cast()) };
        crate::status_result(sys::Api::NvAPI_GPU_PerfVfeEquGetControl, st)?;
        if read_u32(&small, 0) != vfe_equ_control::MAGIC_MIN || small.len() < 1024 {
            return Err(crate::Error::Nvapi(crate::NvapiError::new(
                sys::Api::NvAPI_GPU_PerfVfeEquGetControl,
                Status::NotSupported,
            )));
        }
        let identity = small[..1024].to_vec();
        let mut big = vec![0u8; vfe_equ_control::MAGIC_MAX as usize];
        big[0..4].copy_from_slice(&vfe_equ_control::MAGIC_MAX.to_le_bytes());
        big[4..1028].copy_from_slice(&identity);
        let st = unsafe { NvAPI_GPU_PerfVfeEquGetControl(self.0, big.as_mut_ptr().cast()) };
        let rich = crate::status_result(sys::Api::NvAPI_GPU_PerfVfeEquGetControl, st)
            .ok()
            .filter(|_| read_u32(&big, 0) == vfe_equ_control::MAGIC_MAX)
            .map(|_| {
                big.as_chunks::<4>()
                    .0
                    .iter()
                    .skip(1)
                    .filter(|c| u32::from_le_bytes(**c) != 0)
                    .count()
            })
            .unwrap_or(0);
        if rich <= 8 {
            warn!(
                "vfe_var_identity_gate: large-tier identity check failed (richness {rich}) — refusing VFE write"
            );
            return Err(crate::Error::Nvapi(crate::NvapiError::new(
                sys::Api::NvAPI_GPU_PerfVfeEquGetControl,
                Status::NotSupported,
            )));
        }
        Ok(())
    }

    #[allow(unused_assignments)]
    pub fn power_usage<C: IntoIterator<Item = crate::clock::PowerTopologyChannelId>>(
        &self,
        channels: C,
    ) -> crate::Result<
        <power::undocumented::NV_GPU_CLIENT_POWER_TOPOLOGY_STATUS as RawConversion>::Target,
    > {
        trace!("gpu.power_usage()");
        let mut status = power::undocumented::NV_GPU_CLIENT_POWER_TOPOLOGY_STATUS::default();
        for (channel, entry) in channels.into_iter().zip(&mut status.entries) {
            entry.channel = channel.into();
            status.count += 1;
        }
        status.count = status.count.saturating_sub(1);

        unsafe { nvcall!(NvAPI_GPU_ClientPowerTopologyGetStatus@get(self.0) => raw) }
    }

    pub fn power_usage_channels(&self) -> crate::Result<Vec<crate::clock::PowerTopologyChannelId>> {
        trace!("gpu.power_usage_channels()");
        unsafe { nvcall!(NvAPI_GPU_ClientPowerTopologyGetInfo@get(self.0) => raw) }
    }

    pub fn power_limit_info(
        &self,
    ) -> crate::Result<
        <power::undocumented::NV_GPU_CLIENT_POWER_POLICIES_INFO as RawConversion>::Target,
    > {
        trace!("gpu.power_limit_info()");

        // V2 first (default stamp). R391 on Kepler only accepts V1 (stamp
        // 0x100B8, 184B) and rejects V2 with IncompatibleStructVersion. The V1
        // INFO lacks a container RawConversion, but its entries carry the same
        // min/def/max_power fields the V2 path reads, so map them here.
        match unsafe { nvcall!(NvAPI_GPU_ClientPowerPoliciesGetInfo@get(self.0) => raw) } {
            Ok(v) => return Ok(v),
            Err(crate::Error::Nvapi(crate::NvapiError {
                status: crate::Status::IncompatibleStructVersion,
                ..
            })) => {}
            Err(e) => return Err(e),
        }
        let mut v1 = power::undocumented::NV_GPU_CLIENT_POWER_POLICIES_INFO_V1::zeroed();
        use crate::sys::nvapi::VersionedStructField;
        *v1.nvapi_version_mut() =
            <power::undocumented::NV_GPU_CLIENT_POWER_POLICIES_INFO_V1 as sys::nvapi::StructVersion<1>>::NVAPI_VERSION;
        let st = unsafe {
            sys::api::NvAPI_GPU_ClientPowerPoliciesGetInfo(self.0, ptr::from_mut(&mut v1).cast())
        };
        crate::status_result(sys::Api::NvAPI_GPU_ClientPowerPoliciesGetInfo, st)
            .map_err(crate::Error::from)?;
        Ok(crate::clock::PowerInfo {
            valid: v1.valid != 0,
            entries: sys::types::counted(&*v1.entries, v1.count as usize)
                .iter()
                .map(RawConversion::convert_raw)
                .collect::<Result<_, _>>()?,
        })
    }

    pub fn power_limit(
        &self,
    ) -> crate::Result<
        <power::undocumented::NV_GPU_CLIENT_POWER_POLICIES_STATUS as RawConversion>::Target,
    > {
        trace!("gpu.power_limit()");

        // V2 first (default stamp). R391 on Kepler only accepts V1 (stamp
        // 0x10048, 72B) and rejects V2 with IncompatibleStructVersion. The V1
        // STATUS lacks a container RawConversion, but its entries carry the
        // same power_target field the V2 path reads, so map them here.
        match unsafe { nvcall!(NvAPI_GPU_ClientPowerPoliciesGetStatus@get(self.0) => raw) } {
            Ok(v) => return Ok(v),
            Err(crate::Error::Nvapi(crate::NvapiError {
                status: crate::Status::IncompatibleStructVersion,
                ..
            })) => {}
            Err(e) => return Err(e),
        }
        let mut v1 = power::undocumented::NV_GPU_CLIENT_POWER_POLICIES_STATUS_V1::zeroed();
        use crate::sys::nvapi::VersionedStructField;
        *v1.nvapi_version_mut() =
            <power::undocumented::NV_GPU_CLIENT_POWER_POLICIES_STATUS_V1 as sys::nvapi::StructVersion<1>>::NVAPI_VERSION;
        let st = unsafe {
            sys::api::NvAPI_GPU_ClientPowerPoliciesGetStatus(self.0, ptr::from_mut(&mut v1).cast())
        };
        crate::status_result(sys::Api::NvAPI_GPU_ClientPowerPoliciesGetStatus, st)
            .map_err(crate::Error::from)?;
        sys::types::counted(&*v1.entries, v1.count as usize)
            .iter()
            .map(RawConversion::convert_raw)
            .collect::<Result<_, _>>()
            .map_err(Into::into)
    }

    pub fn set_power_limit<I: IntoIterator<Item = Percentage1000>>(
        &self,
        values: I,
    ) -> crate::NvapiResult<()> {
        trace!("gpu.set_power_limit()");
        let values: Vec<Percentage1000> = values.into_iter().collect();
        let mut data = power::undocumented::NV_GPU_CLIENT_POWER_POLICIES_STATUS::default();
        //data.valid = 1;
        for (entry, v) in data.entries.iter_mut().zip(&values) {
            trace!("gpu.set_power_limit({:?})", v);
            entry.power_target = v.0;
            data.count += 1;
        }

        match unsafe { nvcall!(NvAPI_GPU_ClientPowerPoliciesSetStatus(self.0, &data)) } {
            Ok(()) => return Ok(()),
            Err(crate::NvapiError {
                status: crate::Status::IncompatibleStructVersion,
                ..
            }) => {}
            Err(e) => return Err(e),
        }
        // R391/Kepler only accepts V1 (stamp 0x10048, 72B): retry the write
        // with the V1 STATUS layout. V1 entries carry the same power_target
        // field; the b/d padding words stay zero. The FFI decl is typed to the
        // V2 alias, so cast the V1 buffer through a raw pointer.
        let mut v1 = power::undocumented::NV_GPU_CLIENT_POWER_POLICIES_STATUS_V1::zeroed();
        use crate::sys::nvapi::VersionedStructField;
        *v1.nvapi_version_mut() =
            <power::undocumented::NV_GPU_CLIENT_POWER_POLICIES_STATUS_V1 as sys::nvapi::StructVersion<1>>::NVAPI_VERSION;
        for (entry, v) in v1.entries.iter_mut().zip(&values) {
            entry.power_target = v.0;
            v1.count += 1;
        }
        let st = unsafe {
            sys::api::NvAPI_GPU_ClientPowerPoliciesSetStatus(self.0, ptr::from_ref(&v1).cast())
        };
        crate::status_result(sys::Api::NvAPI_GPU_ClientPowerPoliciesSetStatus, st)?;
        Ok(())
    }

    /// Set the PPAB / Dynamic-Boost controller enable state (notebook platform
    /// power coordination between dGPU and CPU). `active = true` enables the
    /// controller (the "PPAB Enable" checkbox in OEM partner tools), `false`
    /// disables it. NDA-private ID 0x1504FC3D; GLOBAL single-arg boolean setter
    /// (no per-GPU handle — targets the implicitly-selected GPU, like the ref tool).
    /// Calls the private lifecycle init (0xAD298D3F) first, exactly as the ref tool's
    /// init stub does — without it the driver returns API_NOT_INITIALIZED.
    pub fn set_dynamic_boost(&self, active: bool) -> crate::NvapiResult<()> {
        trace!("gpu.set_dynamic_boost({})", active);
        self.private_lifecycle_init()?;
        unsafe { nvcall!(NvAPI_GPU_ClientDynamicBoostSetStatus(active.into())) }
    }

    /// Private NVAPI lifecycle/controller init (NDA 0xAD298D3F). the ref tool calls
    /// this with arg=1 at init, before any Dynamic-Boost/QBoost power setter, but
    /// does NOT gate later setters on its result. Mirror that: `NoImplementation`
    /// (observed on Linux `libnvidia-api`, where the TGP Get/Set private IDs ARE
    /// implemented but the lifecycle init is not) is swallowed as non-fatal — the
    /// real setter call surfaces its own status if it genuinely can't proceed.
    pub fn private_lifecycle_init(&self) -> crate::NvapiResult<()> {
        trace!("gpu.private_lifecycle_init()");
        match unsafe { nvcall!(NvAPI_GPU_PrivateLifecycleInit(true.into())) } {
            Ok(()) => Ok(()),
            Err(e) if e.status == crate::Status::NoImplementation => {
                warn!("private_lifecycle_init not implemented by this driver; continuing");
                Ok(())
            }
            Err(e) => Err(e),
        }
    }

    /// TGP-watts power range (min/default/max in **milliwatts**) + the
    /// selected policy-table index and its provenance, from the private
    /// ClientPowerPoliciesGetInfo variant (NDA, ID 0x67F31384). The driver's
    /// active index is preferred when it names a plausible row; otherwise the
    /// first plausible non-sentinel board row is selected. When no plausible
    /// row exists the range fields are `None`, the driver's active index is
    /// preserved if in-table, else `policy_index` is
    /// [`TGP_POLICY_INDEX_UNKNOWN`] with `policy_index_known == false`.
    ///
    /// Stamp cascade: ver-15 (`0xF4BF4`, the 347KB struct) is R560+; on
    /// INCOMPATIBLE_STRUCT_VERSION (-9) the universal pre-R560 small stamp
    /// (`0x612E4`, v6|4836B) is tried. Errors are never swallowed: when the
    /// cascade cannot produce a decoded range, the ORIGINAL ver-15 failure
    /// (e.g. -9) surfaces verbatim — `Ok(None)` is never returned.
    pub fn tgp_watt_range(&self) -> crate::NvapiResult<Option<TgpWattRange>> {
        trace!("gpu.tgp_watt_range()");
        // 347KB struct — allocate the backing bytes on the heap directly to
        // avoid a stack temporary, then cast in place. version is set via the
        // StructVersion::versioned() layout (dword0).
        let mut buf: Vec<u8> = vec![
            0u8;
            std::mem::size_of::<
                power::undocumented::NV_GPU_CLIENT_POWER_POLICIES_INFO_PRIVATE,
            >()
        ];
        // stamp the version magic the driver expects (StructVersion for ver 1)
        let ver = <power::undocumented::NV_GPU_CLIENT_POWER_POLICIES_INFO_PRIVATE as sys::nvapi::StructVersion>::NVAPI_VERSION;
        buf[..4].copy_from_slice(&ver.data.to_ne_bytes());
        let info: &power::undocumented::NV_GPU_CLIENT_POWER_POLICIES_INFO_PRIVATE =
            unsafe { &*(buf.as_ptr() as *const _) };
        let status = unsafe {
            sys::api::NvAPI_GPU_ClientPowerPoliciesGetInfoPrivate(
                self.0,
                buf.as_mut_ptr() as *mut _,
            )
        };
        match crate::status_result(
            sys::Api::NvAPI_GPU_ClientPowerPoliciesGetInfoPrivate,
            status,
        ) {
            Ok(()) => {
                // F29/F30: never blindly default to index 2 and never render
                // the 5_001_000 / 1_001_000 sentinels as real watt limits.
                // Prefer the driver-reported active index when its row is
                // plausible; otherwise scan for the first plausible board row
                // (GB10: index 2 is sentinel; index 11 default 140000 mW is
                // the candidate, current rails have min==1 and are skipped).
                let row = |idx: usize| -> Option<(u32, u32, u32)> {
                    let mn = info.min_mw(idx)?;
                    let def = info.default_mw(idx)?;
                    let mx = info.max_mw(idx)?;
                    if power_limit_raw_is_sentinel(def) || !(5_000..=1_500_000).contains(&def) {
                        return None;
                    }
                    if mn == 1 || mn > def {
                        return None;
                    }
                    if mx != 0 && !power_limit_raw_is_sentinel(mx) && mx < def {
                        return None;
                    }
                    Some((mn, def, mx))
                };
                let active = info.policy_index().map(|b| b as usize);
                let selected = active
                    .filter(|&i| i < 32 && row(i).is_some())
                    .or_else(|| (0..32usize).find(|&i| row(i).is_some()));
                Ok(Some(match selected {
                    Some(i) => {
                        let (mn, def, mx) = row(i).unwrap();
                        let mut range = tgp_watt_range_from_row(i, mn, def, mx);
                        if active == Some(i) {
                            range.policy_index_source = TgpPolicyIndexSource::DriverActive;
                        }
                        range
                    }
                    None => tgp_watt_range_no_plausible_row(active.filter(|&i| i < 32)),
                }))
            }
            Err(err) if err.status == crate::Status::IncompatibleStructVersion => {
                match self.tgp_watt_range_small() {
                    Ok(Some(range)) => Ok(Some(range)),
                    Ok(None) => Err(err),
                    Err(small_err) => {
                        trace!(
                            "gpu.tgp_watt_range: 0x612E4 fallback failed too ({small_err}); surfacing the primary ver-15 error verbatim"
                        );
                        Err(err)
                    }
                }
            }
            Err(e) => Err(e),
        }
    }

    /// ver-6 fallback for [`Self::tgp_watt_range`] (stamp `0x612E4`, 4836B).
    ///
    /// The small layout's min/default/max offsets are NOT yet pinned (the
    /// R465 handler scatters fills across +30..36/+362/+656..704 from an
    /// internal escape buffer); until a live calibration pins them, decode by
    /// bounded pattern scan: first dword-aligned (min, default, max) window
    /// with all three plausible TGP mW magnitudes, monotonic, and a sane
    /// min/max ratio (consumer TDP floors sit at 30-100% of max). `Ok(None)`
    /// (scan found nothing) and `Err` are BOTH surfaced by the caller as the
    /// original ver-15 error — the public [`Self::tgp_watt_range`] never
    /// returns `Ok(None)`.
    fn tgp_watt_range_small(&self) -> crate::NvapiResult<Option<TgpWattRange>> {
        const STAMP: u32 =
            power::undocumented::NV_GPU_CLIENT_POWER_POLICIES_INFO_PRIVATE_SMALL_V1::STAMP;
        let mut buf: Vec<u8> = vec![
            0u8;
            std::mem::size_of::<
                power::undocumented::NV_GPU_CLIENT_POWER_POLICIES_INFO_PRIVATE_SMALL_V1,
            >()
        ];
        buf[..4].copy_from_slice(&STAMP.to_ne_bytes());
        let status = unsafe {
            sys::api::NvAPI_GPU_ClientPowerPoliciesGetInfoPrivate(
                self.0,
                buf.as_mut_ptr() as *mut _,
            )
        };
        if crate::status_result(
            sys::Api::NvAPI_GPU_ClientPowerPoliciesGetInfoPrivate,
            status,
        )
        .is_err()
        {
            return Ok(None);
        }
        let dwords: Vec<u32> = buf[4..]
            .as_chunks::<4>()
            .0
            .iter()
            .map(|c| u32::from_le_bytes(*c))
            .collect();
        let plausible =
            |v: u32| (5_000..=1_500_000).contains(&v) && !power_limit_raw_is_sentinel(v);
        for (i, w) in dwords.windows(3).enumerate() {
            let (min, def, max) = (w[0], w[1], w[2]);
            if plausible(min)
                && plausible(def)
                && plausible(max)
                && min <= def
                && def <= max
                && min * 10 >= max * 3
            {
                let row_offset = 4 + i * 4;
                trace!(
                    "gpu.tgp_watt_range_small: scan hit at buffer byte +{} (payload dword {i}): min={min} def={def} max={max}",
                    row_offset,
                );
                return Ok(Some(tgp_watt_range_from_pattern_scan(
                    row_offset, min, def, max,
                )));
            }
        }
        Ok(None)
    }

    /// Currently-REQUESTED TGP watts (the TGP slider's live position — the
    /// "Requested" half of nvidia-smi's PPAB `GPU Ceiling Power Limit` trio),
    /// read standalone via the private `ClientTgpWattGetStatus` (0x8B3E7343) —
    /// the GET half of [`set_tgp_watt`]'s read-modify-write, never previously
    /// exposed on its own. Mirrors set_tgp_watt's proven call sequence:
    /// best-effort private lifecycle init → GetInfoPrivate prime (which also
    /// resolves the active policy index) → GET. Returns `Ok(None)` where the
    /// driver doesn't expose the private interface, no known policy-table index
    /// can be resolved, or when the GET reports the `0xFFFFFFFF` reset
    /// sentinel instead of a live value.
    pub fn tgp_watt_status(&self) -> crate::NvapiResult<Option<TgpWattStatus>> {
        trace!("gpu.tgp_watt_status()");
        if let Err(e) = self.private_lifecycle_init() {
            warn!(
                "tgp_watt_status: private_lifecycle_init failed ({:?}); attempting read anyway",
                e.status
            );
        }
        // Prime + resolve the active policy index exactly like set_tgp_watt.
        // Without a known policy-table index we cannot seed the GET mask, so
        // report no requested value rather than probing a fabricated slot.
        let idx = match self.tgp_watt_range()? {
            Some(range) if range.has_known_policy_index() => range.policy_index,
            _ => return Ok(None),
        };
        if idx >= 32 {
            return Ok(None);
        }
        // 10KB — heap-backed to be stack-safe (same as set_tgp_watt).
        let mut buf: Vec<u8> =
            vec![0u8; std::mem::size_of::<power::undocumented::NV_GPU_CLIENT_TGP_WATT_STATUS>()];
        let ver = <power::undocumented::NV_GPU_CLIENT_TGP_WATT_STATUS as sys::nvapi::StructVersion>::NVAPI_VERSION;
        buf[..4].copy_from_slice(&ver.data.to_ne_bytes());
        // Seed the request mask with the entry we want — the RM escape is
        // mask-seeded like the XBar ClockClient GET_CONTROL (an unseeded GET
        // fills no entries and every power dword reads 0). The SET path never
        // notices because set_power_mw ORs the same bit in before writing.
        buf[4..8].copy_from_slice(&(1u32.wrapping_shl(idx as u32)).to_ne_bytes());
        let status = unsafe {
            sys::api::NvAPI_GPU_ClientTgpWattGetStatus(self.0, buf.as_mut_ptr() as *mut _)
        };
        let current_mw =
            match crate::status_result(sys::Api::NvAPI_GPU_ClientTgpWattGetStatus, status) {
                Ok(()) => {
                    let data: &power::undocumented::NV_GPU_CLIENT_TGP_WATT_STATUS =
                        unsafe { &*(buf.as_ptr() as *const _) };
                    // 0xFFFFFFFF is the SET-side "reset to rated" sentinel; treat it
                    // as "no live requested value" rather than 4.29 million watts.
                    data.power_mw(idx)
                        .filter(|mw| !power_live_raw_is_sentinel(*mw))
                }
                // 0x12720 is 538+ only (R465 rejects it with -9, IDA-confirmed:
                // the handler's switch takes {0x10298, 0x106DC, 0x10A4C, 0x11F10}).
                // Retry the pre-R538 variants (same 136B entry geometry, mW at
                // entry+72). On fallback failure the PRIMARY 0x12720 error
                // surfaces verbatim.
                Err(primary) if primary.status == crate::Status::IncompatibleStructVersion => {
                    match self.tgp_watt_status_old(idx) {
                        Ok(mw) => mw,
                        Err(_small_err) => return Err(primary),
                    }
                }
                Err(e) => return Err(e),
            };
        Ok(Some(TgpWattStatus {
            policy_index: idx,
            current_mw,
        }))
    }

    /// Pre-R538 GET fallback for [`Self::tgp_watt_status`]: 0x11F10 (32
    /// entries @ +3536) then 0x10A4C (6 entries @ +1756), both with mW at
    /// entry+72 (R465 fill geometry). Errors propagate to the caller, which
    /// re-surfaces the primary 0x12720 failure verbatim.
    fn tgp_watt_status_old(&self, idx: usize) -> crate::NvapiResult<Option<u32>> {
        // 0x11F10 first (full 32-entry capacity, same capacity as 0x12720).
        let mut big = power::undocumented::NV_GPU_CLIENT_TGP_WATT_STATUS_11F10_V1::zeroed();
        big.version = sys::nvapi::NvVersion { data: 0x11F10 };
        big.mask = 1u32.wrapping_shl(idx as u32);
        let status = unsafe {
            sys::api::NvAPI_GPU_ClientTgpWattGetStatus(self.0, &mut big as *mut _ as *mut _)
        };
        if crate::status_result(sys::Api::NvAPI_GPU_ClientTgpWattGetStatus, status).is_ok() {
            return Ok(big.power_mw(idx));
        }
        // 0x10A4C second (6-entry capacity; universal pre-R538 stamp).
        let mut small = power::undocumented::NV_GPU_CLIENT_TGP_WATT_STATUS_10A4C_V1::zeroed();
        small.version = sys::nvapi::NvVersion { data: 0x10A4C };
        small.mask = 1u32.wrapping_shl(idx as u32);
        let status = unsafe {
            sys::api::NvAPI_GPU_ClientTgpWattGetStatus(self.0, &mut small as *mut _ as *mut _)
        };
        if crate::status_result(sys::Api::NvAPI_GPU_ClientTgpWattGetStatus, status).is_ok() {
            return Ok(small.power_mw(idx));
        }
        // Neither old stamp served. The family demonstrably exists (the
        // GetInfoPrivate prime answered), but no GET variant carries a live
        // value for this entry — report "no live value".
        Ok(None)
    }

    /// D-Notifier (D0-notify / "extern power state") current state + the D1..D5
    /// power-cap table, from the SAME private ClientPowerPoliciesGetInfo variant
    /// as [`tgp_watt_range`] (NDA, ID `0x67F31384`). The D-Notifier fields live
    /// in the TAIL of the 347KB struct (after the TGP policy table). RE'd from
    /// the ref tool `[GPUHandle::pollDNotifyLimit]`; power values cross-checked live
    /// on RTX 4060 Laptop (D2=55W, D3=45W, D4=33W, D5=10W, D1=Unlimited).
    ///
    /// Error policy: a genuine family absence (the driver answers
    /// NOT_SUPPORTED etc.) is a capability verdict → `Ok(None)`. A ver-15
    /// stamp refusal (INCOMPATIBLE_STRUCT_VERSION, -9) is NOT swallowed —
    /// the ver-6 layout's D-Notifier tail offsets are unpinned, so there is
    /// no decode to fall back to; the -9 surfaces verbatim.
    pub fn dnotify_info(&self) -> crate::NvapiResult<Option<DNotifierInfo>> {
        trace!("gpu.dnotify_info()");
        // Same 347KB GetInfo struct as tgp_watt_range; heap-backed.
        let mut buf: Vec<u8> = vec![
            0u8;
            std::mem::size_of::<
                power::undocumented::NV_GPU_CLIENT_POWER_POLICIES_INFO_PRIVATE,
            >()
        ];
        let ver = <power::undocumented::NV_GPU_CLIENT_POWER_POLICIES_INFO_PRIVATE as sys::nvapi::StructVersion>::NVAPI_VERSION;
        buf[..4].copy_from_slice(&ver.data.to_ne_bytes());
        let info: &power::undocumented::NV_GPU_CLIENT_POWER_POLICIES_INFO_PRIVATE =
            unsafe { &*(buf.as_ptr() as *const _) };
        let status = unsafe {
            sys::api::NvAPI_GPU_ClientPowerPoliciesGetInfoPrivate(
                self.0,
                buf.as_mut_ptr() as *mut _,
            )
        };
        if let Err(err) = crate::status_result(
            sys::Api::NvAPI_GPU_ClientPowerPoliciesGetInfoPrivate,
            status,
        ) {
            if err.status == crate::Status::IncompatibleStructVersion {
                return Err(err);
            }
            return Ok(None);
        }

        // Build the full D1..D5 table. D1 (idx -1) is conventionally Unlimited;
        // D2..D5 read their mW cap from the per-D power table.
        let mut levels: [DNotifierLevel; 5] = std::array::from_fn(|i| {
            // i = 0..4 → driver indices -1, 0, 1, 2, 3 (D1..D5).
            let didx = i as i32 - 1;
            let mut lvl = DNotifierLevel::from_index(didx).unwrap_or(DNotifierLevel {
                level: 0,
                index: didx,
                power_mw: None,
            });
            if didx != -1 {
                lvl.power_mw = clean_dnotify_power_mw(info.dnotify_power_mw(didx));
            }
            lvl
        });
        // Backfill D1's slot: it has no table value, conventionally Unlimited.
        levels[0].power_mw = None;

        let mut active = info
            .dnotify_active_index()
            .and_then(DNotifierLevel::from_index);
        // from_index() leaves power_mw at its Some(0) placeholder for D2..D5 —
        // fill the ACTIVE level's cap from the same table the levels array
        // reads, so `active.power_mw` is the real cap (D1 keeps None=Unlimited).
        if let Some(active) = active.as_mut() {
            active.power_mw = clean_dnotify_power_mw(info.dnotify_power_mw(active.index));
        }

        Ok(Some(DNotifierInfo { active, levels }))
    }

    /// Set the D-Notifier (D0-notify) limit to the given D level. `didx` is the
    /// signed driver level code: `-1`=D1/Unlimited, `0`=D2, `1`=D3, `2`=D4,
    /// `3`=D5 — exactly the values the ref tool's `setDNotifyLimit` switch maps from
    /// the D1..D5 CLI args. Raw two-arg NDA setter (NvAPI_GPU_ClientExtern
    /// PowerState set, ID `0x48E0847D`): `(hPhysicalGPU, level: u32)` — no struct
    /// buffer. The level is passed as a raw u32 (sign-extended for D1's -1).
    pub fn set_dnotify_limit(&self, didx: i32) -> crate::NvapiResult<()> {
        trace!("gpu.set_dnotify_limit({})", didx);
        // the ref tool's process performs a private lifecycle init at startup before
        // any power-control setter; mirror that (harmless if already done). Unlike
        // set_dynamic_boost — where the driver verifiably returns
        // API_NOT_INITIALIZED without the init — no observation ties THIS
        // setter's success to the init's result (the ref tool always has it
        // done by process start, so the no-init path was never observable),
        // so an init error is a warning and the SET reports its own status,
        // exactly like set_tgp_watt.
        if let Err(e) = self.private_lifecycle_init() {
            warn!(
                "set_dnotify_limit: private_lifecycle_init failed ({:?}); attempting set anyway",
                e.status
            );
        }
        // Pass the signed level as a u32 (0xFFFFFFFF for D1's -1, matching
        // the ref tool's mov v15, -1).
        unsafe { nvcall!(NvAPI_GPU_ClientExternPowerStateSet(self.0, didx as u32)) }
    }

    /// P-State level table (present pstates + per-pstate min/max clock in kHz
    /// for the given clock-domain) from the private PerfPstatesGetInfo
    /// (`0x7B30AE0D`). The source of the ref tool's `-pstate` GET listing. `domain`
    /// selects the clock dimension (0=GPC/core by default; the ref tool resolves the
    /// GPC index via 0x57B5A5DF). Returns `Ok(None)` where the driver doesn't
    /// expose the private interface.
    pub fn pstate_levels_domain(
        &self,
        domain: usize,
    ) -> crate::NvapiResult<Option<PStateLevelsInfo>> {
        trace!("gpu.pstate_levels_domain({})", domain);
        // V4 (R610-era, 275152 B) first. 275KB — heap-backed to be
        // stack-safe, same pattern as tgp_watt_range.
        let mut buf: Vec<u8> =
            vec![0u8; std::mem::size_of::<clock::undocumented::NV_GPU_PERF_PSTATES_INFO_PRIVATE>()];
        let ver = <clock::undocumented::NV_GPU_PERF_PSTATES_INFO_PRIVATE as sys::nvapi::StructVersion>::NVAPI_VERSION;
        buf[..4].copy_from_slice(&ver.data.to_ne_bytes());
        let info: &clock::undocumented::NV_GPU_PERF_PSTATES_INFO_PRIVATE =
            unsafe { &*(buf.as_ptr() as *const _) };
        let status = unsafe {
            sys::api::NvAPI_GPU_PerfPstatesGetInfoPrivate(self.0, buf.as_mut_ptr() as *mut _)
        };
        match crate::status_result(sys::Api::NvAPI_GPU_PerfPstatesGetInfoPrivate, status) {
            Ok(()) => {
                // Decode ONLY through a validated layout: GB10's V4 table is
                // the indexed record array (slot=mask bit, records at
                // slot+0x250 stride 0xDC, min+0x24/max+0x4C); reference 580
                // drivers keep the 0x22C8/0x22F0 frequency table indexed by
                // the actual mask bit. `checked` rejects implausible rows
                // (min<10 MHz, max==0, max<min) instead of emitting garbage.
                // On failure fall back to public GetPstates20 ranges, then
                // unsupported.
                if let Some(rows) = info.pstate_entries_domain_checked(domain) {
                    if let Some(levels) = Self::pstate_levels_from_rows(rows) {
                        return Ok(Some(levels));
                    }
                }
                warn!(
                    "gpu.pstate_levels_domain({domain}): V4 table layout/values implausible; \
                     falling back to public GetPstates20"
                );
                if let Some(levels) = self.pstate_levels_from_public(domain) {
                    return Ok(Some(levels));
                }
                return Ok(None);
            }
            // Pre-V4 drivers (IDA-verified on all audited branches: the
            // handler takes exactly 0x379C8/0x319C8/0x119C8) reject the V4
            // magic with -9 — degrade through the legacy layouts. Anything
            // else is a real family absence (NOT_SUPPORTED etc.) → None, no
            // fallback.
            Err(crate::NvapiError {
                status: Status::IncompatibleStructVersion,
                ..
            }) => {
                trace!("gpu.pstate_levels_domain(): V4 rejected (-9), trying legacy V3/V1");
            }
            Err(_) => return Ok(None),
        }
        match self.pstate_levels_legacy(domain)? {
            Some(levels) => Ok(Some(levels)),
            None => Ok(self.pstate_levels_from_public(domain)),
        }
    }

    fn pstate_levels_from_rows(
        rows: Vec<clock::undocumented::PStateEntryRaw>,
    ) -> Option<PStateLevelsInfo> {
        if rows.is_empty() {
            return None;
        }
        let mut pstates = Vec::with_capacity(rows.len());
        for row in rows {
            let min = row.min_khz?;
            let max = row.max_khz?;
            if row.pstate > 15 || !clock::undocumented::perf_pstates_range_plausible(min, max) {
                return None;
            }
            pstates.push(PStateClockRange {
                pstate: row.pstate,
                min_khz: Some(min),
                max_khz: Some(max),
            });
        }
        Some(PStateLevelsInfo { pstates })
    }

    /// Public GetPstates20 fallback for [`Self::pstate_levels_domain`] when
    /// the private table layout is unrecognized/implausible. Maps the legacy
    /// domain index (0=Graphics/core, 2=Memory, 3=Video, plus public clock ids
    /// 0/4/7/8) to the public clock-domain table. Returns `None` when the
    /// requested domain has no public entry or all ranges are implausible.
    fn pstate_levels_from_public(&self, domain: usize) -> Option<PStateLevelsInfo> {
        let public_domain = match domain {
            0 => ClockDomain::Graphics,
            2 => ClockDomain::Memory,
            3 | 8 => ClockDomain::Video,
            4 => ClockDomain::Memory,
            7 => ClockDomain::Processor,
            _ => return None,
        };
        let settings = self.pstates().ok()?;
        let mut pstates = Vec::new();
        for ps in settings.pstates {
            let Some(entry) = ps.clocks.iter().find(|c| c.domain() == public_domain) else {
                continue;
            };
            let (min, max) = match entry {
                crate::pstate::ClockEntry::Single { frequency, .. } => (frequency.0, frequency.0),
                crate::pstate::ClockEntry::Range {
                    frequency_range, ..
                } => (frequency_range.min.0, frequency_range.max.0),
            };
            if !clock::undocumented::perf_pstates_range_plausible(min, max) {
                continue;
            }
            pstates.push(PStateClockRange {
                pstate: ps.id.repr() as u8,
                min_khz: Some(min),
                max_khz: Some(max),
            });
        }
        (!pstates.is_empty()).then_some(PStateLevelsInfo { pstates })
    }

    /// Legacy-layout fallback for `pstate_levels_domain` (pre-V4 drivers):
    /// V3 (0x319C8, slot-ordered — every domain slot keeps its own record)
    /// preferred, V1 (0x119C8, mask re-indexed by pstate — multi-domain
    /// slots overwrite) second. Layouts and the accepted-magic set are IDA
    /// RE'd from nvapi64 538.78 `sub_1802E4570` (see the sys-side constants).
    /// The `domain` selector is not expressible in the legacy views (records
    /// carry a live-semantics domain type instead) — ALL present pstates are
    /// returned, one per mask bit.
    fn pstate_levels_legacy(&self, domain: usize) -> crate::NvapiResult<Option<PStateLevelsInfo>> {
        use clock::undocumented::{
            PERF_PSTATES_INFO_PRIVATE_V1_LEGACY_LEN, PERF_PSTATES_INFO_PRIVATE_V1_LEGACY_MAGIC,
            PERF_PSTATES_INFO_PRIVATE_V3_LEGACY_LEN, PERF_PSTATES_INFO_PRIVATE_V3_LEGACY_MAGIC,
            PERF_PSTATES_INFO_PRIVATE_V3_NATIVE_LEGACY_LEN,
            PERF_PSTATES_INFO_PRIVATE_V3_NATIVE_LEGACY_MAGIC, perf_pstates_legacy_domain_clock,
            perf_pstates_legacy_header_plausible, perf_pstates_legacy_id_from_header,
            perf_pstates_legacy_mask, perf_pstates_legacy_record,
        };

        for (len, magic, tag) in [
            // Native V3 (0x379C8, 227784 B) is accepted alongside the
            // normalized 0x319C8 V3 and 0x119C8 V1; try it first.
            (
                PERF_PSTATES_INFO_PRIVATE_V3_NATIVE_LEGACY_LEN,
                PERF_PSTATES_INFO_PRIVATE_V3_NATIVE_LEGACY_MAGIC,
                "V3native",
            ),
            (
                PERF_PSTATES_INFO_PRIVATE_V3_LEGACY_LEN,
                PERF_PSTATES_INFO_PRIVATE_V3_LEGACY_MAGIC,
                "V3",
            ),
            (
                PERF_PSTATES_INFO_PRIVATE_V1_LEGACY_LEN,
                PERF_PSTATES_INFO_PRIVATE_V1_LEGACY_MAGIC,
                "V1",
            ),
        ] {
            let mut buf: Vec<u8> = vec![0u8; len];
            buf[..4].copy_from_slice(&magic.to_ne_bytes());
            let status = unsafe {
                sys::api::NvAPI_GPU_PerfPstatesGetInfoPrivate(self.0, buf.as_mut_ptr() as *mut _)
            };
            match crate::status_result(sys::Api::NvAPI_GPU_PerfPstatesGetInfoPrivate, status) {
                Ok(()) => {
                    let mask = perf_pstates_legacy_mask(&buf);
                    // Pre-pass: the pstate-ID source is a per-buffer
                    // property of the driver generation — R465 carries the
                    // REAL pstate number in header +4 (P8/P5/P3/P2/P0 for a
                    // 1650 SUPER) with the slot index at +12, while
                    // R538/V100 keep the ID at +12. Deciding on the whole
                    // record set avoids per-record ambiguity.
                    let bits: Vec<u32> = (0..32u32).filter(|b| mask & (1 << b) != 0).collect();
                    let records: Vec<(u32, u32, u32, u8)> = bits
                        .iter()
                        .map(|&b| perf_pstates_legacy_record(&buf, b))
                        .collect();
                    let id_from_header = perf_pstates_legacy_id_from_header(&records);
                    let pstates = bits
                        .into_iter()
                        .map(|b| {
                            let (ty, min, max, slot_pstate) = perf_pstates_legacy_record(&buf, b);
                            let pstate = if id_from_header {
                                // R465-era: +4 IS the pstate number.
                                min as u8
                            } else {
                                slot_pstate
                            };
                            trace!(
                                "gpu.pstate_levels_domain(): legacy {tag} bit {b} → \
                                 P{pstate} (id from {}) type {ty} hdr {min}-{max} kHz",
                                if id_from_header { "+4" } else { "+12" }
                            );
                            // 0 = the driver didn't fill the legacy header
                            // min/max (live V100: the clocks live in the
                            // record SUB-TABLE) — keep the V4 convention of
                            // None over a fake 0. The sub-table entry for
                            // THIS domain (GPC=0, Xbar=1, Mem=2, …) rescues
                            // both: +12 is NVML's P0-min parity value
                            // (nvidia-smi "Core Min 135" the same instant),
                            // +16 the ladder-anchored max (1530 == NVML
                            // boost). Header fields take precedence when a
                            // driver does fill them.
                            let clocks = perf_pstates_legacy_domain_clock(&buf, b, domain);
                            // Header min/max are kHz only when plausible:
                            // R465 fills +4 with the pstate number
                            // (8/5/3/2/0 for P8/P5/P3/P2/P0 — surfaced as
                            // "Min 0.008 MHz" when trusted) and V100 leaves
                            // them zero. The per-domain sub-table is stable
                            // across all decoded generations — fall back
                            // to it for implausible header values.
                            let min = if perf_pstates_legacy_header_plausible(min) {
                                Some(min)
                            } else {
                                clocks.map(|(_, live_min, _)| live_min)
                            };
                            let max = if perf_pstates_legacy_header_plausible(max) {
                                Some(max)
                            } else {
                                clocks.map(|(_, _, mx)| mx)
                            };
                            PStateClockRange {
                                pstate,
                                min_khz: min.filter(|v| *v > 0),
                                max_khz: max.filter(|v| *v > 0),
                            }
                        })
                        .filter(|p| {
                            // Reject implausible rows (e.g. the GB10 legacy
                            // sample decodes record headers as 8/15 kHz and
                            // zeros) instead of returning garbage.
                            p.pstate <= 15
                                && matches!(
                                    (p.min_khz, p.max_khz),
                                    (Some(mn), Some(mx))
                                        if clock::undocumented::perf_pstates_range_plausible(mn, mx)
                                )
                        })
                        .collect::<Vec<_>>();
                    if pstates.is_empty() {
                        continue;
                    }
                    return Ok(Some(PStateLevelsInfo { pstates }));
                }
                Err(crate::NvapiError {
                    status: Status::IncompatibleStructVersion,
                    ..
                }) => continue, // try the older layout
                Err(_) => return Ok(None),
            }
        }
        Ok(None)
    }
    /// P-State level table for the default (GPC/core) clock-domain. Convenience
    /// for [`pstate_levels_domain`](Self::pstate_levels_domain)(0).
    pub fn pstate_levels(&self) -> crate::NvapiResult<Option<PStateLevelsInfo>> {
        self.pstate_levels_domain(0)
    }

    /// The set of P-State numbers currently locked (via PerfClientLimitsSetStatus
    /// 0x39442CFB), from the private ClientPStateLimitStatus (NDA 0x9962C97C).
    /// Empty when nothing is locked (default/cleared state). Returns `Ok(None)`
    /// where the driver doesn't expose the private interface.
    ///
    /// Only verified lock entry types (`0x1A`, `0x7B`, `0x7E`) are promoted;
    /// non-lock status rows such as Turing's `0x54` are ignored. Use
    /// [`Self::pstate_lock_status_detailed`] for the raw entry diagnostics.
    pub fn pstate_lock_status(&self) -> crate::NvapiResult<Option<Vec<u8>>> {
        trace!("gpu.pstate_lock_status()");
        Ok(self
            .pstate_lock_status_detailed()?
            .map(|status| status.locked_pstates))
    }

    /// Detailed ClientPStateLimitStatus read including raw `{type, pstate}`
    /// entries and their lock classification. `Ok(None)` when the driver
    /// doesn't expose the private interface.
    pub fn pstate_lock_status_detailed(&self) -> crate::NvapiResult<Option<PStateLockStatusInfo>> {
        trace!("gpu.pstate_lock_status_detailed()");
        // 164-byte struct — stack-backed aligned buffer. The driver's
        // version magic 0x10088 reports size 136 (v1); write the raw literal
        // (not the size-derived 0x100A4) since 580 handler 0x18ac0 requires
        // the exact stamp 0x10088. `AlignedBuffer` guarantees the cast below
        // satisfies the struct's alignment (Vec<u8> only guarantees
        // alignment 1).
        const PSTATE_LIMIT_STATUS_SIZE: usize =
            std::mem::size_of::<clock::undocumented::NV_GPU_CLIENT_PSTATE_LIMIT_STATUS>();
        let mut storage =
            AlignedBuffer::<PSTATE_LIMIT_STATUS_SIZE>([0u8; PSTATE_LIMIT_STATUS_SIZE]);
        let buf = &mut storage.0;
        buf[..4].copy_from_slice(
            &clock::undocumented::NV_GPU_CLIENT_PSTATE_LIMIT_STATUS_V1_STAMP.to_ne_bytes(),
        );
        // Issue the FFI first and only then build the shared-borrow view:
        // taking `&T` over `buf` before the call and then handing the same
        // buffer's raw pointer to the driver would be an aliasing violation
        // (the FFI writes through `&T`).
        let res = unsafe {
            sys::api::NvAPI_GPU_ClientPStateLimitStatus(self.0, buf.as_mut_ptr() as *mut _)
        };
        // Only NotSupported/NoImplementation mean "interface absent" (callers
        // treat None as unsupported). Generic Error/IncompatibleStructVersion
        // are deliberately NOT swallowed here: this private interface has one
        // fixed stamp/geometry, so those statuses indicate a real driver or
        // transport fault rather than an expected fallback. All other
        // failures stay visible instead of becoming a silently empty set.
        if let Err(err) = crate::status_result(sys::Api::NvAPI_GPU_ClientPStateLimitStatus, res) {
            return if pstate_lock_status_is_unsupported(err.status) {
                Ok(None)
            } else {
                Err(err)
            };
        }
        let status = unsafe {
            &*(buf.as_ptr() as *const clock::undocumented::NV_GPU_CLIENT_PSTATE_LIMIT_STATUS)
        };
        use clock::undocumented::NV_GPU_CLIENT_PSTATE_LIMIT_STATUS_V1;
        let entries = status
            .raw_entries()
            .into_iter()
            .map(|(entry_type, pstate)| PStateLockEntry {
                entry_type,
                pstate,
                locked: NV_GPU_CLIENT_PSTATE_LIMIT_STATUS_V1::is_lock_entry_type(entry_type),
            })
            .collect();
        Ok(Some(PStateLockStatusInfo {
            locked_pstates: status.locked_pstates(),
            entries,
        }))
    }

    /// Set the native NVAPI P-State lock (the the ref tool `-pstate:<index>` SETTER,
    /// PerfClientLimitsSetStatus NDA 0x39442CFB). RE'd byte-exact from the ref tool's
    /// `[GPUHandle::setPState]`:
    ///
    /// - `PStateNativeLock::Reset` → 4 entries clearing limit IDs 0,1,4,5
    ///   (Gpu, GpuLowerbound, PstateSelectLower, PstateSelectUpper) to mode 0
    ///   (None).
    /// - `PStateNativeLock::PstateOnly(n)` → 2 entries (id 5,4 mode 1 value n)
    ///   selecting pstate `n` without touching frequency.
    /// - `PStateNativeLock::PstateAndFreq { pstate, freq_khz }` → 4 entries:
    ///   id 0/1 (Gpu/GpuLowerbound) mode 2 (ManualFrequency) value=freq_kHz,
    ///   id 5/4 mode 1 (PstateSelect) value=pstate.
    ///
    /// Calls the private lifecycle init + clearRatedTdp (0xC9E9BB33 mode 0)
    /// first, mirroring the ref tool's setPState. The lifecycle init is
    /// best-effort: on this Turing card the 0x39442CFB SET applies fine
    /// without it (elevated `Applied: yes` with the init call removed), and on
    /// desktop Linux `libnvidia-api` does not implement the init at all yet the
    /// private setters are live — so its failure must not abort the lock. Any
    /// init error is logged and the SET proceeds regardless (it surfaces its own
    /// status if it genuinely cannot proceed). `clear_rated_tdp` stays fatal.
    /// `freq_khz` is in kHz (MHz × 1000). Returns Ok if the lock applied. The
    /// same path serves `reset-pstate-lock` (the `Reset` variant), so the
    /// best-effort init covers both.
    pub fn set_pstate_native(&self, lock: PStateNativeLock) -> crate::NvapiResult<()> {
        trace!("gpu.set_pstate_native({:?})", lock);
        if let Err(e) = self.private_lifecycle_init() {
            warn!(
                "set_pstate_native: private_lifecycle_init failed ({:?}); attempting {:?} anyway",
                e.status, lock
            );
        }
        self.clear_rated_tdp()?;

        // 780-byte PerfClientLimits V2 buffer. Heap-backed.
        let mut buf: Vec<u8> =
            vec![0u8; std::mem::size_of::<clock::undocumented::NV_GPU_PERF_CLIENT_LIMITS>()];
        // version magic 0x2030C (v2 | 780).
        buf[..4].copy_from_slice(&0x2030Cu32.to_ne_bytes());
        let data: &mut clock::undocumented::NV_GPU_PERF_CLIENT_LIMITS =
            unsafe { &mut *(buf.as_mut_ptr() as *mut _) };

        // Raw mode codes (NV_GPU_CLOCK_LOCK_MODE is a c_int alias).
        let mode_pstate = clock::undocumented::ClockLockMode::PstateSelect.repr();
        let mode_freq = clock::undocumented::ClockLockMode::ManualFrequency.repr();
        // Helper: write entry[k] = {id, mode, value} (other fields stay 0).
        let mut set_entry = |k: usize, id: i32, mode: i32, value: u32| {
            if let Some(e) = data.entries.get_mut(k) {
                e.id = id.into();
                e.mode = mode.into();
                e.value = value;
            }
        };

        match lock {
            PStateNativeLock::Reset => {
                data.count = 4;
                // Clear limit IDs 0,1,4,5 to mode None (reset all locks).
                for (k, id) in [0i32, 1, 4, 5].iter().enumerate() {
                    set_entry(k, *id, 0, 0);
                }
            }
            PStateNativeLock::PstateOnly { pstate } => {
                data.count = 2;
                set_entry(0, 5, mode_pstate, pstate as u32);
                set_entry(1, 4, mode_pstate, pstate as u32);
            }
            PStateNativeLock::PstateAndFreq { pstate, freq_khz } => {
                data.count = 4;
                set_entry(0, 0, mode_freq, freq_khz); // Gpu upperbound
                set_entry(1, 1, mode_freq, freq_khz); // Gpu lowerbound
                set_entry(2, 5, mode_pstate, pstate as u32);
                set_entry(3, 4, mode_pstate, pstate as u32);
            }
        }

        // Copy into the typed buffer and use the V2->V1 stamp ladder.
        let mut typed = clock::undocumented::NV_GPU_PERF_CLIENT_LIMITS::zeroed();
        let dst = unsafe {
            std::slice::from_raw_parts_mut(
                (&mut typed as *mut clock::undocumented::NV_GPU_PERF_CLIENT_LIMITS).cast::<u8>(),
                size_of::<clock::undocumented::NV_GPU_PERF_CLIENT_LIMITS>(),
            )
        };
        dst.copy_from_slice(&buf);
        self.perf_client_limits_set(&typed)
    }

    /// Set the GPU frequency perf-cap (the ref tool `-gpuclk:<MHz>` SETTER,
    /// PerfLimitsSetStatus NDA 0x32CA4983). RE'd byte-exact from ref tool 2's
    /// `GPUHandle::setGpcClock`: clamps the perf max/min frequency to a cap
    /// value — NOT an offset, NOT a P-state lock (that's [`set_pstate_native`]).
    ///
    /// `PerfFreqCap::Cap { max_khz, min_khz }` writes two entries (max + min);
    /// `PerfFreqCap::Reset` clears both (the `-gpuclk:-1` path). `freq_khz` is
    /// MHz × 1000. Faithful to source: does NOT call `private_lifecycle_init`
    /// (setGpcClock calls the raw setter directly, unlike setPState).
    pub fn set_perf_freq_cap(&self, cap: PerfFreqCap) -> crate::NvapiResult<()> {
        trace!("gpu.set_perf_freq_cap({:?})", cap);
        let buf = build_perf_freq_cap_buffer(cap);
        unsafe {
            nvcall!(NvAPI_GPU_PerfLimitsSetStatus(
                self.0,
                buf.as_ptr() as *const _
            ))
        }
    }

    /// Read back the active GPU frequency perf-caps (PerfLimitsGetStatus NDA
    /// 0xEFCEDD1F). RE'd from ref tool 2 `isPStateLocked`: the 3-step query —
    /// GetInfo (count) → large GetStatus. Returns one entry per active cap
    /// (max/min); `locked` is true where the cap is currently applied.
    pub fn perf_freq_caps(&self) -> crate::NvapiResult<Vec<PerfFreqCapEntry>> {
        trace!("gpu.perf_freq_caps()");
        // Linux 620 shim requires count seed 0xF5 (GetInfo also reports 245);
        // fall back to the documented seed if GetInfo returned 0/unreadable.
        let mut count = self.perf_limits_info_count().unwrap_or(0);
        if count == 0 {
            count = PERF_LIMITS_SHIM_COUNT_SEED;
        }

        // The Linux 620 shim requires count seed 0xF5 (245); seed the GetInfo
        // count first and retry with the documented 0xF5 seed if the handler
        // rejects the count (e.g. -5 INVALID_ARGUMENT).
        let mut seeds = vec![count];
        if count != PERF_LIMITS_SHIM_COUNT_SEED {
            seeds.push(PERF_LIMITS_SHIM_COUNT_SEED);
        }
        let mut last = crate::NvapiError::new(
            sys::Api::NvAPI_GPU_PerfLimitsGetStatus,
            crate::Status::Error,
        );
        for seed_count in seeds {
            let mut buf = vec![0u8; PERF_LIMITS_SIZE];
            buf[..4].copy_from_slice(&PERF_LIMITS_MAGIC.to_ne_bytes());
            buf[PERF_LIMITS_OFF_COUNT..PERF_LIMITS_OFF_COUNT + 4]
                .copy_from_slice(&seed_count.to_ne_bytes());
            let st = unsafe {
                sys::api::NvAPI_GPU_PerfLimitsGetStatus(self.0, buf.as_mut_ptr() as *mut _)
            };
            match crate::status_result(sys::Api::NvAPI_GPU_PerfLimitsGetStatus, st) {
                Ok(()) => {
                    if read_u32(&buf, 0) != PERF_LIMITS_MAGIC {
                        last = crate::NvapiError::new(
                            sys::Api::NvAPI_GPU_PerfLimitsGetStatus,
                            crate::Status::IncompatibleStructVersion,
                        );
                        continue;
                    }
                    return Ok(parse_perf_limits_status(&buf));
                }
                Err(e) => {
                    trace!(
                        "perf_freq_caps: count seed {seed_count} rejected ({e:?}){}",
                        if seed_count != PERF_LIMITS_SHIM_COUNT_SEED {
                            "; retrying with 0xF5"
                        } else {
                            ""
                        }
                    );
                    last = e;
                }
            }
        }
        Err(last)
    }

    /// Decode the full `PerfLimitsGetInfo` (0x1300C) capability/policy table:
    /// count@+8 and `count` 48-byte records at +0x0C (4 raw fields + 16-byte
    /// ASCII name + 16 pad; live: `UTIL_DOMAIN_GROUP0`, `NO_CLIENT`, ...).
    pub fn perf_limits_info(&self) -> crate::NvapiResult<PerfLimitsInfo> {
        trace!("gpu.perf_limits_info()");
        let mut buf = vec![0u8; PERF_LIMITS_INFO_SIZE];
        buf[..4].copy_from_slice(&PERF_LIMITS_INFO_MAGIC.to_ne_bytes());
        unsafe {
            nvcall!(NvAPI_GPU_PerfLimitsGetInfo(
                self.0,
                buf.as_mut_ptr() as *mut _
            ))?;
        }
        if read_u32(&buf, 0) != PERF_LIMITS_INFO_MAGIC {
            return Err(crate::NvapiError::new(
                sys::Api::NvAPI_GPU_PerfLimitsGetInfo,
                crate::Status::IncompatibleStructVersion,
            ));
        }
        Ok(parse_perf_limits_info(&buf))
    }

    /// Raw dump of the private pstates-2.0 delta table (GetPstates20Private
    /// NDA 0xC5DDF56E, escape 0x07000169). This is the "plane A" storage:
    /// the ONLY table whose deltas move the frequency-request ceiling (the
    /// CLFC V/F curve write never touches it — see
    /// [[p100-gpc-cap-two-planes]]). `stamp` selects the caller-layout tier:
    /// `81044` (`0x13C94`, V1 `0x3C94` B) or `146840` (`0x23D98`, V2
    /// `0x3D98` B with the extended tail at `+0x3C94`).
    pub fn pstates20_private_raw(&self, stamp: u32) -> crate::NvapiResult<Vec<u8>> {
        trace!("gpu.pstates20_private_raw(stamp={stamp})");
        // The 621.40 GET handler accepts both stamps and writes only the
        // caller layout selected by the stamp (V1 0x3C94 / V2 0x3D98); its
        // internal RM allocation is 0x7F10 (32528) and is not caller space.
        // Keep the requested stamp first, then fall back to the other tier
        // on -9. The handler does not write the stamp dword at +0 back, so
        // `buf[..4]` stays our caller-seeded candidate; checking it is a
        // prefill invariant, not a driver echo. Acceptance rests on status.
        if !is_pstates20_private_stamp(stamp) {
            return Err(crate::NvapiError::new(
                sys::Api::NvAPI_GPU_GetPstates20Private,
                Status::InvalidArgument,
            ));
        }
        let candidates: [u32; 2] = if stamp == PSTATE20_PRIVATE_STAMP_BASE {
            [PSTATE20_PRIVATE_STAMP_BASE, PSTATE20_PRIVATE_STAMP_EXTENDED]
        } else {
            [PSTATE20_PRIVATE_STAMP_EXTENDED, PSTATE20_PRIVATE_STAMP_BASE]
        };
        let mut last_err: Option<crate::NvapiError> = None;
        for candidate in candidates {
            let size =
                pstates20_private_table_size(candidate).expect("candidate stamps are validated");
            let mut buf = vec![0u8; size];
            buf[..4].copy_from_slice(&candidate.to_ne_bytes());
            let st =
                unsafe { sys::api::NvAPI_GPU_GetPstates20Private(self.0, buf.as_mut_ptr().cast()) };
            match crate::status_result(sys::Api::NvAPI_GPU_GetPstates20Private, st) {
                Ok(()) => {
                    let prefilled = read_u32(&buf, 0);
                    if prefilled == candidate {
                        return Ok(buf);
                    }
                    warn!(
                        "pstates20_private_raw: requested stamp {candidate} but caller-prefilled dword at +0 is {prefilled:#x} (prefill invariant violated)"
                    );
                    last_err = Some(crate::NvapiError::new(
                        sys::Api::NvAPI_GPU_GetPstates20Private,
                        Status::IncompatibleStructVersion,
                    ));
                }
                Err(e) if e.status == Status::IncompatibleStructVersion => {
                    trace!(
                        "pstates20_private_raw: stamp {candidate} rejected (-9), trying next tier"
                    );
                    last_err = Some(e);
                }
                Err(e) => return Err(e),
            }
        }
        Err(last_err.unwrap_or_else(|| {
            crate::NvapiError::new(
                sys::Api::NvAPI_GPU_GetPstates20Private,
                Status::IncompatibleStructVersion,
            )
        }))
    }

    /// Write a raw private pstates-2.0 delta table (SetPstates20Private NDA
    /// 0x4C0B519A, escape 0x0700016A). `table` is the caller-layout buffer as
    /// produced by [`Gpu::pstates20_private_raw`] and MUST carry the layout
    /// selected by its +0 stamp: V1 `0x13C94` needs at least
    /// [`PSTATE20_PRIVATE_TABLE_V1_SIZE`] (0x3C94 B), V2 `0x23D98` needs at
    /// least [`PSTATE20_PRIVATE_TABLE_V2_SIZE`] (0x3D98 B). The handler's
    /// internal RM block (32524 B) is not caller space; shorter slices are
    /// rejected before any raw pointer is handed to the driver. Validates the
    /// stamp and, on a -9 for the base 81044 tier, retries once with the same
    /// payload restamped to the 146840 extended tier, zero-padding to the V2
    /// layout if the input was V1-sized. Otherwise whatever deltas are in the
    /// buffer go to the kernel as-is.
    pub fn set_pstates20_private_raw(&self, table: &[u8]) -> crate::NvapiResult<()> {
        trace!("gpu.set_pstates20_private_raw(len={})", table.len());
        let stamp = validate_pstates20_private_table(table)?;
        let st =
            unsafe { sys::api::NvAPI_GPU_SetPstates20Private(self.0, table.as_ptr() as *const _) };
        match crate::status_result(sys::Api::NvAPI_GPU_SetPstates20Private, st) {
            Ok(()) => Ok(()),
            Err(e)
                if e.status == Status::IncompatibleStructVersion
                    && stamp == PSTATE20_PRIVATE_STAMP_BASE =>
            {
                trace!(
                    "set_pstates20_private_raw: stamp 81044 rejected (-9), retrying with 146840"
                );
                let retry = restamp_pstates20_private_extended(table);
                let st2 = unsafe {
                    sys::api::NvAPI_GPU_SetPstates20Private(self.0, retry.as_ptr().cast())
                };
                crate::status_result(sys::Api::NvAPI_GPU_SetPstates20Private, st2)
            }
            Err(e) => Err(e),
        }
    }

    /// Read the entry count from the medium PerfLimitsGetInfo struct (NDA
    /// 0xE63AE22B, magic 0x1300C). ref tool 2's `isPStateLocked` uses this as the
    /// entry count for the paired large GetStatus struct.
    fn perf_limits_info_count(&self) -> crate::NvapiResult<u32> {
        let mut buf = vec![0u8; PERF_LIMITS_INFO_SIZE];
        buf[..4].copy_from_slice(&PERF_LIMITS_INFO_MAGIC.to_ne_bytes());
        unsafe {
            nvcall!(NvAPI_GPU_PerfLimitsGetInfo(
                self.0,
                buf.as_mut_ptr() as *mut _
            ))?;
        }
        Ok(read_u32(&buf, PERF_LIMITS_INFO_OFF_COUNT))
    }

    /// Clear the rated-TDP control (NDA 0xC9E9BB33, mode 0). the ref tool's setPState
    /// calls this before applying a new P-State/frequency lock. "Rated TDP" =
    /// the nominal default power baseline.
    fn clear_rated_tdp(&self) -> crate::NvapiResult<()> {
        trace!("gpu.clear_rated_tdp()");
        // 12-byte struct {version: 0x1000C, dword1: 1, mode: 0}. Heap-backed.
        let mut buf = [0u8; 12];
        buf[..4].copy_from_slice(&0x1000Cu32.to_ne_bytes());
        buf[4..8].copy_from_slice(&1u32.to_ne_bytes());
        // mode 0 (clear) — dword2 stays 0.
        unsafe {
            nvcall!(NvAPI_GPU_ClientRatedTdpControl(
                self.0,
                buf.as_ptr() as *const _
            ))
        }
    }

    /// Rated-TDP readback trio (RE'd R610.74). Returns
    /// `(control_mode, info_capabilities, status)`:
    /// - control: the 12B SET-struct view — input selector dword @+4, current
    ///   mode filled @+8 (0xED2BEA09, sub-cmd 0x207E004E); `control_mode` is
    ///   the post-GET current mode from +8.
    /// - info: one capability byte (0x87BD35EF, 0x10008)
    /// - status: `[dword_04, byte_08, dword_0c, slot0, slot1, slot2, slot3,
    ///   slot4, 0, 0]` where the five mode slots are exported in the
    ///   DOCUMENTED driver fill order (+16,+32,+20,+24,+28), i.e. the logical
    ///   `buf+0x48` array order — not the memory-sequential Rust field order.
    pub fn rated_tdp_readback(&self) -> crate::NvapiResult<(u32, u8, [u32; 10])> {
        trace!("gpu.rated_tdp_readback()");
        use crate::sys::nvapi::VersionedStructField;
        use clock::undocumented::{
            NV_GPU_RATED_TDP_CONTROL, NV_GPU_RATED_TDP_INFO, NV_GPU_RATED_TDP_STATUS,
        };
        let mut control = unsafe { std::mem::zeroed::<NV_GPU_RATED_TDP_CONTROL>() };
        *control.nvapi_version_mut() = NvVersion::with_version(0x1000C);
        let st = unsafe { sys::api::NvAPI_GPU_PerfRatedTdpGetControl(self.0, &mut control) };
        crate::status_result(sys::Api::NvAPI_GPU_PerfRatedTdpGetControl, st)?;

        let mut info = unsafe { std::mem::zeroed::<NV_GPU_RATED_TDP_INFO>() };
        *info.nvapi_version_mut() = NvVersion::with_version(0x10008);
        let st = unsafe { sys::api::NvAPI_GPU_PerfRatedTdpGetInfo(self.0, &mut info) };
        crate::status_result(sys::Api::NvAPI_GPU_PerfRatedTdpGetInfo, st)?;

        let mut status = unsafe { std::mem::zeroed::<NV_GPU_RATED_TDP_STATUS>() };
        *status.nvapi_version_mut() = NvVersion::with_version(0x10024);
        let st = unsafe { sys::api::NvAPI_GPU_PerfRatedTdpGetStatus(self.0, &mut status) };
        crate::status_result(sys::Api::NvAPI_GPU_PerfRatedTdpGetStatus, st)?;

        let slots = rated_tdp_status_documented_slots(&status);
        let raw = [
            status.dword_04,
            status.byte_08 as u32,
            status.dword_0c,
            slots[0],
            slots[1],
            slots[2],
            slots[3],
            slots[4],
            0,
            0,
        ];
        Ok((control.mode, info.capabilities, raw))
    }

    // ------------------------------------------------------------------
    // Driver-side ("OEM"/NVIDIA) OC Scanner control — the family MSI's
    // MSIOCScanner uses on drivers >= 455.00 instead of the legacy
    // user-mode scanner.dll. The scan runs INSIDE the driver; user mode
    // only starts/stops/reverts it and observes results on the V/F curve.
    // 68-byte control struct, version magic 0x10044; per the MSIOCScanner
    // host the payload beyond the version is left zeroed.
    // ------------------------------------------------------------------

    fn oem_oc_scanner_call(&self, start: bool, stop: bool, revert: bool) -> crate::NvapiResult<()> {
        trace!("gpu.oem_oc_scanner_call(start={start}, stop={stop}, revert={revert})");
        let mut buf = [0u8; 68];
        buf[..4].copy_from_slice(&0x10044u32.to_ne_bytes());
        let (id, st) = if start {
            (sys::Api::NvAPI_GPU_ClientStartOcScanner, unsafe {
                sys::api::undocumented::NvAPI_GPU_ClientStartOcScanner(
                    self.0,
                    buf.as_mut_ptr() as *mut _,
                )
            })
        } else if stop {
            (sys::Api::NvAPI_GPU_ClientStopOcScanner, unsafe {
                sys::api::undocumented::NvAPI_GPU_ClientStopOcScanner(
                    self.0,
                    buf.as_mut_ptr() as *mut _,
                )
            })
        } else if revert {
            (sys::Api::NvAPI_GPU_ClientRevertOc, unsafe {
                sys::api::undocumented::NvAPI_GPU_ClientRevertOc(self.0, buf.as_mut_ptr() as *mut _)
            })
        } else {
            return Err(crate::NvapiError::new(
                sys::Api::NvAPI_GPU_ClientStartOcScanner,
                crate::Status::Error,
            ));
        };
        crate::status_result(id, st)
    }

    /// Start the driver-side OC scanner (NDA 0xBC4AEE25). Subscribes the
    /// status callback first (VelocityX protocol: start = subscribe + start,
    /// both errors tolerated separately), then starts the scan — the driver
    /// scans in the background and applies the resulting V/F offsets itself.
    /// Progress is observable via `oem_oc_scanner_last_update()`.
    pub fn oem_oc_scanner_start(&self) -> crate::NvapiResult<()> {
        let _ = self.oem_oc_scanner_subscribe();
        self.oem_oc_scanner_call(true, false, false)
    }

    /// Stop the driver-side OC scanner (NDA 0xC28B73DE).
    pub fn oem_oc_scanner_stop(&self) -> crate::NvapiResult<()> {
        self.oem_oc_scanner_call(false, true, false)
    }

    /// Revert the OC applied by the driver-side scanner (NDA 0xCC727B22) —
    /// restores the pre-scan curve.
    pub fn oem_oc_scanner_revert(&self) -> crate::NvapiResult<()> {
        self.oem_oc_scanner_call(false, false, true)
    }

    /// Query the last OC scanner run status (NDA 0x593E8E72). Uses the same
    /// 68-byte control struct (magic 0x10044). Returns a status code
    /// describing the scanner state: OK = idle/has-result, -104 = busy/
    /// scanning, -1 = generic error, -191 = not-on-bus. Per IDA this is a
    /// STATUS-ONLY call — it does NOT write per-point results into the
    /// struct; per-point data arrives via the Register callback.
    pub fn oem_oc_scanner_status(&self) -> crate::NvapiResult<()> {
        trace!("gpu.oem_oc_scanner_status()");
        let mut buf = [0u8; 68];
        buf[..4].copy_from_slice(&0x10044u32.to_ne_bytes());
        let st = unsafe {
            sys::api::undocumented::NvAPI_GPU_ClientGetLastOcScannerResults(
                self.0,
                buf.as_mut_ptr() as *mut _,
            )
        };
        crate::status_result(sys::Api::NvAPI_GPU_ClientGetLastOcScannerResults, st)
    }

    /// Query the last INCOMPLETE OC-scanner run's partial results (NDA
    /// 0xBE371D0A, @0x180073550). Same 68B control struct / 0x10044 magic
    /// as `oem_oc_scanner_status`; RPC cmd 13 (2→-104, 4→-191). Companion
    /// to the status call for runs that did not finish.
    pub fn oem_oc_scanner_incomplete_results(&self) -> crate::NvapiResult<()> {
        trace!("gpu.oem_oc_scanner_incomplete_results()");
        let mut buf = [0u8; 68];
        buf[..4].copy_from_slice(&0x10044u32.to_ne_bytes());
        let st = unsafe {
            sys::api::undocumented::NvAPI_GPU_GetLastIncompleteOcScannerResults(
                self.0,
                buf.as_mut_ptr() as *mut _,
            )
        };
        crate::status_result(sys::Api::NvAPI_GPU_GetLastIncompleteOcScannerResults, st)
    }

    /// Enable/disable the background OC scanner (NDA 0x06DC7CE8,
    /// @0x1800717C0). 72B struct, magic 0x10048; enable byte @+4 and the
    /// 9-byte feature GUID 0B 0A 0E 08 E8 72 9D D9 F3 @+10 (validated).
    pub fn oem_oc_scanner_set_background(&self, enable: bool) -> crate::NvapiResult<()> {
        trace!("gpu.oem_oc_scanner_set_background({enable})");
        use crate::sys::nvapi::VersionedStructField;
        use clock::undocumented::NV_GPU_OC_BACKGROUND_SCANNER_CONTROL;
        let mut control = unsafe { std::mem::zeroed::<NV_GPU_OC_BACKGROUND_SCANNER_CONTROL>() };
        *control.nvapi_version_mut() = NvVersion::with_version(0x10048);
        control.enable = enable as u8;
        control.feature_guid = [0x0B, 0x0A, 0x0E, 0x08, 0xE8, 0x72, 0x9D, 0xD9, 0xF3];
        let st = unsafe {
            sys::api::undocumented::NvAPI_GPU_ClientEnableBackgroundOcScanner(self.0, &mut control)
        };
        crate::status_result(sys::Api::NvAPI_GPU_ClientEnableBackgroundOcScanner, st)
    }

    /// Register the OC Scanner status callback (NDA 0x1CB41116). Uses the
    /// PNY VelocityX V1-EX register layout (magic 0x100D8, 216B, callback at
    /// +0x50 — the newer sibling of MSI's 0x10098/152B). The trampoline
    /// stores the latest notification into process-global statics readable
    /// via `oem_oc_scanner_last_update()`.
    ///
    /// Driver note (version-coverage audit): 0x100D8 is rejected with -9 on
    /// every audited branch (391.35/538.78/560.94/582.41/610.88 — all accept
    /// only 0x10098 here), so the V1EX attempt below is effectively a probe
    /// and the MSI-era fallback always carries the call on current drivers.
    /// Kept for older/OEM drivers where the VelocityX layout may exist.
    pub fn oem_oc_scanner_subscribe(&self) -> crate::NvapiResult<()> {
        trace!("gpu.oem_oc_scanner_subscribe()");
        use clock::undocumented::{
            NV_GPU_OC_SCANNER_STATUS_UPDATE_PARM_V1EX, NV_OC_SCANNER_STATUS_CALLBACK,
        };
        let mut parm: NV_GPU_OC_SCANNER_STATUS_UPDATE_PARM_V1EX = unsafe { std::mem::zeroed() };
        parm.version = NvVersion::with_struct::<NV_GPU_OC_SCANNER_STATUS_UPDATE_PARM_V1EX>(1);
        parm.callback = Some(oc_scanner_status_trampoline as NV_OC_SCANNER_STATUS_CALLBACK);
        let st = unsafe {
            sys::api::undocumented::NvAPI_GPU_ClientRegisterForOcScannerStatusUpdates(
                self.0,
                ptr::from_mut(&mut parm).cast(),
            )
        };
        match crate::status_result(
            sys::Api::NvAPI_GPU_ClientRegisterForOcScannerStatusUpdates,
            st,
        ) {
            // Older drivers expect the MSI-era 152B layout (magic 0x10098,
            // callback at +0x78, cookie at +0x30) — fall back to it.
            Err(e) if e.status == crate::Status::IncompatibleStructVersion => self
                .oem_oc_scanner_register_v1(Some(
                    oc_scanner_status_trampoline as NV_OC_SCANNER_STATUS_CALLBACK,
                )),
            other => other,
        }
    }

    /// Raw MSI-era register (magic 0x10098/152B, cookie@+0x30,
    /// validity@+0x50, callback@+0x78).
    fn oem_oc_scanner_register_v1(
        &self,
        callback: Option<clock::undocumented::NV_OC_SCANNER_STATUS_CALLBACK>,
    ) -> crate::NvapiResult<()> {
        let mut buf = [0u8; 152];
        buf[..4].copy_from_slice(&0x10098u32.to_ne_bytes());
        if let Some(cb) = callback {
            buf[0x78..0x80].copy_from_slice(&(cb as usize).to_ne_bytes());
        }
        let st = unsafe {
            sys::api::undocumented::NvAPI_GPU_ClientRegisterForOcScannerStatusUpdates(
                self.0,
                buf.as_mut_ptr().cast(),
            )
        };
        crate::status_result(
            sys::Api::NvAPI_GPU_ClientRegisterForOcScannerStatusUpdates,
            st,
        )
    }

    /// Unregister the OC Scanner status callback — the same 0x1CB41116 call
    /// with a NULL callback (VelocityX Unsubscribe protocol).
    pub fn oem_oc_scanner_unsubscribe(&self) -> crate::NvapiResult<()> {
        trace!("gpu.oem_oc_scanner_unsubscribe()");
        use clock::undocumented::NV_GPU_OC_SCANNER_STATUS_UPDATE_PARM_V1EX;
        let mut parm: NV_GPU_OC_SCANNER_STATUS_UPDATE_PARM_V1EX = unsafe { std::mem::zeroed() };
        parm.version = NvVersion::with_struct::<NV_GPU_OC_SCANNER_STATUS_UPDATE_PARM_V1EX>(1);
        parm.callback = None;
        let st = unsafe {
            sys::api::undocumented::NvAPI_GPU_ClientRegisterForOcScannerStatusUpdates(
                self.0,
                ptr::from_mut(&mut parm).cast(),
            )
        };
        match crate::status_result(
            sys::Api::NvAPI_GPU_ClientRegisterForOcScannerStatusUpdates,
            st,
        ) {
            Err(e) if e.status == crate::Status::IncompatibleStructVersion => {
                self.oem_oc_scanner_register_v1(None)
            }
            other => other,
        }
    }

    /// Latest OC Scanner callback snapshot (process-global). `state` uses
    /// the VelocityX 3-state mapping (0 idle / 1 scanning / 2 failed-or-
    /// finished); `progress` is the raw +0x50 dword. Returns
    /// `(scan_state, progress, status_0x60, status_0x64)`.
    pub fn oem_oc_scanner_last_update() -> (u32, u32, u32, u32) {
        use std::sync::atomic::Ordering;
        (
            OC_SCANNER_LAST.scan_state.load(Ordering::Relaxed),
            OC_SCANNER_LAST.progress.load(Ordering::Relaxed),
            OC_SCANNER_LAST.status_0x60.load(Ordering::Relaxed),
            OC_SCANNER_LAST.status_0x64.load(Ordering::Relaxed),
        )
    }

    /// Battery Boost 2.0 enable/disable (NDA 0xD2561B69, private).
    /// (state 1=enable, 0=disable). Mobile-only.
    pub fn set_bb2_active(&self, enable: bool) -> crate::NvapiResult<()> {
        trace!("gpu.set_bb2_active(enable={})", enable);
        use power::undocumented::NV_SYS_CLIENT_JPAC_CONTROL;
        let mut ctrl = NV_SYS_CLIENT_JPAC_CONTROL::bb2_active(enable);
        let st = unsafe {
            sys::api::undocumented::NvAPI_SYS_ClientJpacSetControl(ptr::from_mut(&mut ctrl).cast())
        };
        crate::status_result(sys::Api::NvAPI_SYS_ClientJpacSetControl, st)
    }

    /// Whisper Mode 2.0 enable/disable (NDA 0xD2561B69, private).
    /// (state 1=enable, 0=disable). Mobile-only.
    pub fn set_wm2_active(&self, enable: bool) -> crate::NvapiResult<()> {
        trace!("gpu.set_wm2_active(enable={})", enable);
        use power::undocumented::NV_SYS_CLIENT_JPAC_CONTROL;
        let mut ctrl = NV_SYS_CLIENT_JPAC_CONTROL::wm2_active(enable);
        let st = unsafe {
            sys::api::undocumented::NvAPI_SYS_ClientJpacSetControl(ptr::from_mut(&mut ctrl).cast())
        };
        crate::status_result(sys::Api::NvAPI_SYS_ClientJpacSetControl, st)
    }

    /// Whisper Mode 2.0 acoustic mode (NDA 0xD2561B69, private).
    ///  (0=Quieter, 1=Quiet, 2=Balanced).
    pub fn set_wm2_mode(
        &self,
        mode: power::undocumented::Wm2AcousticMode,
    ) -> crate::NvapiResult<()> {
        trace!("gpu.set_wm2_mode(mode={:?})", mode);
        use power::undocumented::NV_SYS_CLIENT_JPAC_CONTROL;
        let mut ctrl = NV_SYS_CLIENT_JPAC_CONTROL::wm2_mode(mode);
        let st = unsafe {
            sys::api::undocumented::NvAPI_SYS_ClientJpacSetControl(ptr::from_mut(&mut ctrl).cast())
        };
        crate::status_result(sys::Api::NvAPI_SYS_ClientJpacSetControl, st)
    }

    /// Force the GPU into a given P-State (NDA 0x025BFB10, private).
    ///
    /// `set_type` live-tested on 4060L: 0/1/2 ALL force-lock the pstate —
    /// NONE release. IDA (handler sub_1801D60C0) confirms why: set_type is
    /// validated to {0,1,2} (else -5) and encoded as a 2-bit mode field at RM
    /// buffer offset 56, but all three values take the SAME RM escape
    /// (0x7000056) with no branching — the mode distinction is internal to
    /// the kernel RM and not observable here. No release path exists in this
    /// handler.
    ///
    /// `pstate`: 0..15 accepted (bitmask = 1<<pstate); **16 is special =
    /// all pstates** (bitmask 0); ≥17 → -5. nvapioc uses set_type=2.
    ///
    /// To RELEASE a forced pstate use a different API: `EnableDynamicPstates`
    /// (0xFA579A0F, enable=0) is the likely unlock — SetForcePstateEx
    /// (0xE7B1198D) is also force-only (just +1 flag bit vs base, no min/max).
    pub fn set_force_pstate(&self, pstate: u32, set_type: u32) -> crate::NvapiResult<()> {
        trace!(
            "gpu.set_force_pstate(pstate={}, set_type={})",
            pstate, set_type
        );
        let st =
            unsafe { sys::api::undocumented::NvAPI_GPU_SetForcePstate(self.0, pstate, set_type) };
        crate::status_result(sys::Api::NvAPI_GPU_SetForcePstate, st)
    }

    /// Extended forced-P-State write (NDA 0xE7B1198D). Handler 0x1ac00
    /// consumes a FOURTH argument `flags` (w3): bit0 is ORed into the request
    /// block at +72. The base [`Self::set_force_pstate`] thunk supplies
    /// w3 = 0, so `flags = 0` is equivalent to the base call.
    pub fn set_force_pstate_ex(
        &self,
        pstate: u32,
        set_type: u32,
        flags: u32,
    ) -> crate::NvapiResult<()> {
        trace!(
            "gpu.set_force_pstate_ex(pstate={}, set_type={}, flags={flags:#x})",
            pstate, set_type
        );
        let st = unsafe {
            sys::api::undocumented::NvAPI_GPU_SetForcePstateEx(self.0, pstate, set_type, flags)
        };
        crate::status_result(sys::Api::NvAPI_GPU_SetForcePstateEx, st)
    }

    /// Kepler-era pstate floor/ceiling clamps GET (private
    /// GetPstateClientLimits 0x88C82104). The Linux shim handler 0x1a2e0
    /// takes THREE arguments: `(h, selector 1|2, u32* out)` — the historical
    /// 2-arg struct declaration returned -5 INVALID_ARGUMENT. Returns the
    /// raw driver u32 for `selector` (must be 1 or 2).
    pub fn pstate_client_limit(&self, selector: u32) -> crate::NvapiResult<u32> {
        trace!("gpu.pstate_client_limit(selector={selector})");
        if !matches!(
            selector,
            pstate::undocumented::NVAPI_GPU_PSTATE_CLIENT_LIMIT_SELECTOR_FIRST
                | pstate::undocumented::NVAPI_GPU_PSTATE_CLIENT_LIMIT_SELECTOR_SECOND
        ) {
            return Err(crate::NvapiError::new(
                sys::Api::NvAPI_GPU_GetPstateClientLimits,
                sys::Status::InvalidArgument,
            ));
        }
        let mut out = 0u32;
        let st = unsafe {
            sys::api::undocumented::NvAPI_GPU_GetPstateClientLimits(
                self.0,
                selector,
                ptr::from_mut(&mut out),
            )
        };
        crate::status_result(sys::Api::NvAPI_GPU_GetPstateClientLimits, st)?;
        Ok(out)
    }

    /// Convenience GET of both selector values (1 and 2) from
    /// GetPstateClientLimits. Returns `(selector_1, selector_2)`.
    pub fn pstate_client_limits(&self) -> crate::NvapiResult<(u32, u32)> {
        trace!("gpu.pstate_client_limits()");
        let first = self.pstate_client_limit(
            pstate::undocumented::NVAPI_GPU_PSTATE_CLIENT_LIMIT_SELECTOR_FIRST,
        )?;
        let second = self.pstate_client_limit(
            pstate::undocumented::NVAPI_GPU_PSTATE_CLIENT_LIMIT_SELECTOR_SECOND,
        )?;
        Ok((first, second))
    }

    /// Kepler-era pstate clamp SET (NDA 0xFDFC7D49, private — nvidiaInspector
    /// legacy OC family). Handler 0x1a3f0 takes THREE arguments:
    /// `(h, selector {1,2,3}, pstate <= 15)`; selector 3 issues two RM
    /// opcode-0x57 writes. This is the RELEASE path for a force-locked pstate
    /// ([`set_force_pstate`]); prefer the modern PerfClientLimits
    /// (0x39442CFB) family on Pascal+.
    ///
    /// BREAKING CHANGE: replaces the old 2-arg struct-pointer
    /// `set_pstate_client_limits(&[PstateClientLimit])` API, which passed a
    /// pointer where the selector belongs.
    pub fn set_pstate_client_limit(&self, selector: u32, pstate: u32) -> crate::NvapiResult<()> {
        trace!("gpu.set_pstate_client_limit(selector={selector}, pstate={pstate})");
        if !(1..=pstate::undocumented::NVAPI_GPU_SET_PSTATE_CLIENT_LIMIT_SELECTOR_COUNT)
            .contains(&selector)
            || pstate > 15
        {
            return Err(crate::NvapiError::new(
                sys::Api::NvAPI_GPU_SetPstateClientLimits,
                sys::Status::InvalidArgument,
            ));
        }
        let st = unsafe {
            sys::api::undocumented::NvAPI_GPU_SetPstateClientLimits(self.0, selector, pstate)
        };
        crate::status_result(sys::Api::NvAPI_GPU_SetPstateClientLimits, st)
    }

    /// Kepler-era per-pstate clock table SET (0x07BCF4AC, from
    /// nvidiaInspector's legacy OC family — the SET sibling of the bound
    /// GetPerfClocks 0x1EA54A3B). `num_clocks` is the table count the legacy
    /// API expects (vertminer's SET wrapper never observed working; value 1
    /// alongside the 10868-byte V2 table is the best guess). Expect
    /// NotSupported on Pascal+ — modern cards go through SetPstates20.
    pub fn set_perf_clocks(
        &self,
        num_clocks: u32,
        clocks: &clock::NV_GPU_PERF_CLOCKS,
    ) -> crate::NvapiResult<()> {
        trace!("gpu.set_perf_clocks(num_clocks={})", num_clocks);
        let st =
            unsafe { sys::api::NvAPI_GPU_SetPerfClocks(self.0, num_clocks, ptr::from_ref(clocks)) };
        crate::status_result(sys::Api::NvAPI_GPU_SetPerfClocks, st)
    }

    /// Legacy pstate table SET (0xCDF27911, from nvidiaInspector's legacy OC
    /// family — pre-pstates20 OC path). `input_flags` observed 0. Expect
    /// NotSupported on Pascal+; use [`set_pstates20`][Self::set_pstates]
    /// instead on modern drivers.
    pub fn set_pstates_info(
        &self,
        input_flags: u32,
        info: &pstate::NV_GPU_PERF_PSTATES_INFO,
    ) -> crate::NvapiResult<()> {
        trace!("gpu.set_pstates_info(flags={})", input_flags);
        // 621.40 handler takes the struct pointer in rdx and ignores the
        // legacy inputFlags/r8 argument; keep the public parameter for API
        // compatibility but do not pass it across the ABI.
        let _ = input_flags;
        let st = unsafe { sys::api::NvAPI_GPU_SetPstatesInfo(self.0, ptr::from_ref(info)) };
        crate::status_result(sys::Api::NvAPI_GPU_SetPstatesInfo, st)
    }

    /// Restart the display driver (NDA 0xB4B26B65). The classic "apply OC"
    /// trigger used by legacy OC CLIs after writing clock/voltage settings.
    /// No arguments. Modern drivers apply most settings without a restart,
    /// so this is mostly vestigial.
    pub fn restart_display_driver(&self) -> crate::NvapiResult<()> {
        trace!("gpu.restart_display_driver()");
        let st = unsafe { sys::api::NvAPI_RestartDisplayDriver() };
        crate::status_result(sys::Api::NvAPI_RestartDisplayDriver, st)
    }

    /// GC6 / RTD3 force-wake control (NDA 0xD387D414). Commands the RM driver
    /// to query (cmd=0), force-sleep (cmd=1), or force-wake (cmd=2) the dGPU's
    /// GC6 power state. Returns the driver-decoded `result` state
    /// (`NV_GPU_GC6_STATE_*`: D0_ACTIVE=3, GC6_IDLE=2, OK=0). Use cmd=0 after a
    /// wake to confirm the transition. On 610 mobile drivers this reaches the
    /// kernel driver with no per-call GCOFF guard, so it can wake a powered-down
    /// dGPU that would otherwise make overclock ops fail with -220.
    pub fn gc6_control(&self, cmd: u32) -> crate::NvapiResult<u32> {
        trace!("gpu.gc6_control(cmd={})", cmd);
        use crate::sys::nvapi::VersionedStructField;
        let mut data = unsafe { std::mem::zeroed::<power::undocumented::NV_GPU_GC6_CONTROL_V1>() };
        *data.nvapi_version_mut() =
            NvVersion::with_struct::<power::undocumented::NV_GPU_GC6_CONTROL_V1>(1);
        data.cmd = cmd;
        let status =
            unsafe { sys::api::NvAPI_GPU_GC6Control(self.0, ptr::from_mut(&mut data).cast()) };
        crate::status_result(sys::Api::NvAPI_GPU_GC6Control, status)?;
        Ok(data.result)
    }

    /// Query the current GC6 power state (GC6Control cmd=0). Returns the
    /// driver-decoded state: 3 = D0/active, 2 = GC6/idle, 0 = OK/no report.
    /// NOTE: on the 610 mobile driver the query path returns NVAPI_ERROR (-1)
    /// even though wake (cmd=2) succeeds — only the SET half of GC6Control is
    /// implemented there. Treat an `Err` here as "query unsupported", not a
    /// wake failure; use [`force_gc6_exit`] + a follow-up op to confirm wakes.
    pub fn gc6_query_state(&self) -> crate::NvapiResult<u32> {
        self.gc6_control(power::undocumented::NV_GPU_GC6_CONTROL_CMD_QUERY)
    }

    /// Force the dGPU into GC6 / idle (GC6Control cmd=1) — the sleep path.
    pub fn gc6_force_sleep(&self) -> crate::NvapiResult<u32> {
        self.gc6_control(power::undocumented::NV_GPU_GC6_CONTROL_CMD_SLEEP)
    }

    /// Force the dGPU out of GC6 via the GC6Control cmd=2 path (NDA 0xD387D414).
    /// Returns the post-wake state. Prefer [`PhysicalGpu::force_gc6_exit`] for a
    /// simpler one-shot wake unless you need the struct-based result.
    pub fn gc6_force_wake(&self) -> crate::NvapiResult<u32> {
        self.gc6_control(power::undocumented::NV_GPU_GC6_CONTROL_CMD_WAKE)
    }

    /// Force the dGPU out of GC6 / GCOFF — the one-shot wake (NDA 0x55590CB2).
    /// Single-arg escape (0x10000FC); no struct, no version magic. The
    /// purpose-built counterpart to `gc6_force_wake` but simpler and the
    /// recommended first call before any overclock op on a 610 mobile driver
    /// where the dGPU may have powered off. Returns -104 (mapped to an error)
    /// on SKUs without GC6 support.
    pub fn force_gc6_exit(&self) -> crate::NvapiResult<()> {
        trace!("gpu.force_gc6_exit()");
        unsafe { nvcall!(NvAPI_GPU_ForceGC6Exit(self.0)) }
    }

    /// Set the GPU TGP in **watts** (the watts-form TGP slider). Writes through
    /// the shared compact power-channel core ([`Self::set_channel_raw_core`]):
    /// the R465+ compact stamp `0x0001_0A4C` is the more widely accepted view
    /// of the control table (the wide 0x12720 / V2 view is 538+ only), and the
    /// core applies the same mask-scoped RMW + readback + rollback the OCP path
    /// uses (`mask = 1<<policy_index` never touches the OCP rows). The value is
    /// clamped to the row's driver window, so the write cannot exceed the
    /// driver's rated TGP. `policy_index` selects the control entry (==
    /// info-mask bit; use the index from [`tgp_watt_range`]). Returns the
    /// milliwatts the driver retained.
    pub fn set_tgp_watt(&self, watts: u32, policy_index: usize) -> crate::Result<u32> {
        trace!("gpu.set_tgp_watt({} W, idx {})", watts, policy_index);
        // the ref tool's init stub calls the private lifecycle init 0xAD298D3F(1)
        // at process startup before ANY power-control NVAPI call. Mirror that —
        // but best-effort: on desktop Linux `libnvidia-api` does not implement
        // it (resolves to no implementation) yet the endpoints are live. Any
        // other init error is logged and the SET reports its own status.
        if let Err(e) = self.private_lifecycle_init() {
            warn!(
                "set_tgp_watt: private_lifecycle_init failed ({:?}); attempting set anyway",
                e.status
            );
        }
        // the ref tool's setTgpWatt runs AFTER queryPowerPolicy (GetInfoPrivate)
        // has populated the GPUHandle's policy state. Mirror that priming, then
        // fetch the channel rows the shared core keys on (same private GetInfo
        // 0x67F31384 the range read uses).
        let _ = self.tgp_watt_range()?;
        let all = self.power_channel_policies()?;
        let Some(target) = all.iter().find(|p| p.index as usize == policy_index) else {
            return Err(crate::Error::ArgumentRange(Default::default()));
        };
        // F30: the active index 2 on GB10 is the unbounded sentinel row —
        // refuse to write to it by default (and never treat a current rail
        // as a TGP target). Callers must resolve a plausible board row.
        if target.is_unbounded_sentinel() || target.is_current_like() {
            return Err(crate::Error::ArgumentRange(Default::default()));
        }
        let milliwatts = if watts == u32::MAX {
            u32::MAX
        } else {
            watts.saturating_mul(1000)
        };
        self.set_channel_raw_core(&all, policy_index, milliwatts)
    }

    /// Reset the GPU TGP to its rated/default value (the TGP slider's "Reset").
    /// Same shared compact core as [`set_tgp_watt`], writing the default mW
    /// reported by [`tgp_watt_range`]. Returns that default mW, or `None` when
    /// the driver reports no default / the row is absent (nothing to write).
    ///
    /// The private lifecycle init is best-effort (logged, never fatal) — same
    /// rationale as [`set_tgp_watt`]; reset is a recovery path and must not
    /// abort on it.
    pub fn reset_tgp_watt(&self, policy_index: usize) -> crate::Result<Option<u32>> {
        trace!("gpu.reset_tgp_watt(idx {})", policy_index);
        if let Err(e) = self.private_lifecycle_init() {
            warn!(
                "reset_tgp_watt: private_lifecycle_init failed ({:?}); attempting reset anyway",
                e.status
            );
        }
        // F31: use the TARGET row's own default, never the active range's
        // default (which on GB10 is the 5001000 sentinel and used to be
        // written into a caller-selected row). Refuse missing / sentinel /
        // current rows without writing.
        let _ = self.tgp_watt_range().ok();
        let all = self.power_channel_policies()?;
        let Some(target) = all.iter().find(|p| p.index as usize == policy_index) else {
            return Ok(None);
        };
        if target.is_unbounded_sentinel() || target.is_current_like() {
            return Ok(None);
        }
        let mw = target.default_raw;
        if power_limit_raw_is_sentinel(mw) || !(5_000..=1_500_000).contains(&mw) {
            return Ok(None);
        }
        self.set_channel_raw_core(&all, policy_index, mw)?;
        Ok(Some(mw))
    }

    pub fn thermal_settings(
        &self,
        index: Option<u32>,
    ) -> crate::Result<<thermal::NV_GPU_THERMAL_SETTINGS as RawConversion>::Target> {
        trace!("gpu.thermal_settings({:?})", index);

        unsafe {
            nvcall!(NvAPI_GPU_GetThermalSettings@get(self.0, index.unwrap_or(thermal::NVAPI_THERMAL_TARGET_ALL.repr() as _)) => raw)
        }
    }

    /// Thermal-channel capability descriptor (undocumented
    /// `NvAPI_GPU_ThermChannelGetInfo`, 0x0bc8163d). Best-effort: callers
    /// must tolerate failure (pre-Pascal GPUs may not expose it). On success
    /// it provides the authoritative `priChIdx` LUT (which channel index is
    /// the hot spot / VRAM reading) plus per-channel metadata (ch_type /
    /// offset_sw / offset_hw / scaling / range) — feed its `channel_mask` to
    /// [`Self::thermal_channel_status`] and index the result by priChIdx.
    /// (Verified on Pascal/Turing/Ampere laptop + desktop GPUs: returns OK,
    /// e.g. 1080Ti channel_mask=0x03, priChIdx GPU_AVG=0/GPU_MAX=1.)
    pub fn thermal_channel_info(
        &self,
    ) -> crate::Result<
        <thermal::undocumented::NV_GPU_THERMAL_THERM_CHANNEL_INFO as RawConversion>::Target,
    > {
        trace!("gpu.thermal_channel_info()");
        use crate::sys::api::NvAPI_GPU_ThermChannelGetInfo;
        use thermal::undocumented::{
            NV_GPU_THERMAL_THERM_CHANNEL_INFO_PARAMS_V2,
            NV_GPU_THERMAL_THERM_CHANNEL_INFO_V3_MAGIC, NV_GPU_THERMAL_THERM_CHANNEL_INFO_V3_SIZE,
            NV_GPU_THERMAL_THERM_CHANNEL_INFO_V4_MAGIC, NV_GPU_THERMAL_THERM_CHANNEL_INFO_V4_SIZE,
        };
        // Baseline-first Info stamp ladder: V2 0x20AB0 (32 x 84 B + LUT)
        // -> V3 0x33650 (96 x 144 B) -> V4 0x48FC0 (255 x 144 B) ->
        // V1 0x101CC (5 x 84 B). Every verified driver accepts V2 (Pascal,
        // Turing, Ampere, GB10/Linux 620, Windows 621, H100), so starting
        // here avoids probing unsupported newer stamps. Rejected stamps make
        // NVAPI print a diagnostic to stderr (H100 allows only Info
        // V1/V2/V3 and Status V1/V2/V3); V3/V4 remain fallbacks for newer
        // drivers and V1 for legacy ones. Each rung validates the echoed
        // stamp.
        enum Tier {
            V4,
            V3,
            V2,
            V1,
        }
        let tiers = [
            (
                Tier::V2,
                0x20AB0,
                size_of::<NV_GPU_THERMAL_THERM_CHANNEL_INFO_PARAMS_V2>(),
            ),
            (
                Tier::V3,
                NV_GPU_THERMAL_THERM_CHANNEL_INFO_V3_MAGIC,
                NV_GPU_THERMAL_THERM_CHANNEL_INFO_V3_SIZE,
            ),
            (
                Tier::V4,
                NV_GPU_THERMAL_THERM_CHANNEL_INFO_V4_MAGIC,
                NV_GPU_THERMAL_THERM_CHANNEL_INFO_V4_SIZE,
            ),
            (Tier::V1, 0x101CC, 460),
        ];
        let mut last = crate::NvapiError::new(
            sys::Api::NvAPI_GPU_ThermChannelGetInfo,
            Status::IncompatibleStructVersion,
        );
        for (tier, stamp, size) in tiers {
            let mut buf = vec![0u8; size];
            buf[..4].copy_from_slice(&stamp.to_ne_bytes());
            let st = unsafe { NvAPI_GPU_ThermChannelGetInfo(self.0, buf.as_mut_ptr().cast()) };
            match crate::status_result(sys::Api::NvAPI_GPU_ThermChannelGetInfo, st) {
                Ok(()) => {
                    if read_u32(&buf, 0) != stamp {
                        trace!("thermal_channel_info: stamp {stamp:#x} echoed mismatch");
                        last = crate::NvapiError::new(
                            sys::Api::NvAPI_GPU_ThermChannelGetInfo,
                            Status::IncompatibleStructVersion,
                        );
                        continue;
                    }
                    let decoded = match tier {
                        Tier::V4 => crate::thermal::decode_therm_channel_info_v3_v4(&buf, true),
                        Tier::V3 => crate::thermal::decode_therm_channel_info_v3_v4(&buf, false),
                        Tier::V2 => {
                            let mut raw = NV_GPU_THERMAL_THERM_CHANNEL_INFO_PARAMS_V2::zeroed();
                            let mut b = buf.as_slice();
                            // SAFETY: both are plain-old-data 2736-byte structs.
                            let dst = unsafe {
                                std::slice::from_raw_parts_mut(
                                    (&mut raw as *mut NV_GPU_THERMAL_THERM_CHANNEL_INFO_PARAMS_V2)
                                        .cast::<u8>(),
                                    size_of::<NV_GPU_THERMAL_THERM_CHANNEL_INFO_PARAMS_V2>(),
                                )
                            };
                            dst.copy_from_slice(b);
                            let _ = &mut b;
                            raw.convert_raw()
                        }
                        Tier::V1 => crate::thermal::decode_therm_channel_info_v1(&buf),
                    };
                    return decoded.map_err(crate::Error::from);
                }
                Err(e)
                    if matches!(
                        e.status,
                        Status::IncompatibleStructVersion
                            | Status::NotSupported
                            | Status::NoImplementation
                            | Status::DataNotFound
                    ) =>
                {
                    trace!(
                        "thermal_channel_info: stamp {stamp:#x} rejected ({e:?}); trying older tier"
                    );
                    last = e;
                }
                Err(e) => return Err(e.into()),
            }
        }
        Err(last.into())
    }

    /// Live thermal-channel readings (the STATUS half of the ThermChannel
    /// pair; ID 0x65fe3aad, `channel[32]` layout). `channel_mask` should come
    /// from [`Self::thermal_channel_info`]'s `channel_mask`; the returned
    /// temps are indexed directly by channel number, so `get(priChIdx[GPU_MAX])`
    /// is the authoritative hot-spot temperature.
    pub fn thermal_channel_status(
        &self,
        channel_mask: u32,
    ) -> crate::Result<
        <thermal::undocumented::NV_GPU_THERMAL_THERM_CHANNEL_STATUS as RawConversion>::Target,
    > {
        trace!("gpu.thermal_channel_status(0x{:x})", channel_mask);
        use crate::sys::api::NvAPI_GPU_ThermChannelGetStatus;
        use thermal::undocumented::{
            NV_GPU_THERMAL_THERM_CHANNEL_STATUS_PARAMS_V2,
            NV_GPU_THERMAL_THERM_CHANNEL_STATUS_V1_MAGIC,
            NV_GPU_THERMAL_THERM_CHANNEL_STATUS_V1_SIZE,
            NV_GPU_THERMAL_THERM_CHANNEL_STATUS_V3_MAGIC,
            NV_GPU_THERMAL_THERM_CHANNEL_STATUS_V3_SIZE,
            NV_GPU_THERMAL_THERM_CHANNEL_STATUS_V5_MAGIC,
            NV_GPU_THERMAL_THERM_CHANNEL_STATUS_V5_SIZE,
        };
        // Baseline-first Status ladder: V2 0x200A8 (168 B, mask@+4) ->
        // V3 0x334C8 (96 x 140 B, mask@+8) -> V5 0x5F258 (124 x 500 B,
        // mask@+8) -> V1 0x1003C (60 B, mask@+4). V2 is accepted on every
        // verified driver (H100 allows Status V1/V2/V3; Linux 620 and
        // Windows 621 accept it too), so starting here avoids noisy
        // rejected-stamp diagnostics from the newer V3/V5 probes.
        //
        // Mask seeding is platform-dependent: Windows/Turing accepts V5/V3
        // only with the caller's `channel_mask` (e.g. 0x7C00FF) and returns
        // NVAPI_ERROR (-1) for 0xFFFF; V2/V1 expect the caller mask too.
        // Linux 620 (GB10) accepts V5/V3 only with 0xFFFF (smaller masks ->
        // -121 DATA_NOT_FOUND). Try the caller mask first, then 0xFFFF for
        // V5/V3, and treat any rejection (including generic Error -1) as
        // "try next seed/tier" rather than aborting the whole ladder. A
        // version-level rejection (-9/-104/-3) skips the remaining seed(s)
        // for that stamp: the mask cannot fix an unsupported version and a
        // second call would only duplicate the driver diagnostic. If every
        // rung fails, surface the last error.
        enum Tier {
            V5,
            V3,
            V2,
            V1,
        }
        let tiers = [
            (
                Tier::V2,
                0x200A8,
                size_of::<NV_GPU_THERMAL_THERM_CHANNEL_STATUS_PARAMS_V2>(),
                4usize,
            ),
            (
                Tier::V3,
                NV_GPU_THERMAL_THERM_CHANNEL_STATUS_V3_MAGIC,
                NV_GPU_THERMAL_THERM_CHANNEL_STATUS_V3_SIZE,
                8usize,
            ),
            (
                Tier::V5,
                NV_GPU_THERMAL_THERM_CHANNEL_STATUS_V5_MAGIC,
                NV_GPU_THERMAL_THERM_CHANNEL_STATUS_V5_SIZE,
                8usize,
            ),
            (
                Tier::V1,
                NV_GPU_THERMAL_THERM_CHANNEL_STATUS_V1_MAGIC,
                NV_GPU_THERMAL_THERM_CHANNEL_STATUS_V1_SIZE,
                4usize,
            ),
        ];
        let mut last = crate::NvapiError::new(
            sys::Api::NvAPI_GPU_ThermChannelGetStatus,
            Status::IncompatibleStructVersion,
        );
        'tiers: for (tier, stamp, size, mask_off) in tiers {
            let seeds =
                thermal_status_seed_masks(matches!(tier, Tier::V5 | Tier::V3), channel_mask);
            for seed_mask in seeds {
                let mut buf = vec![0u8; size];
                buf[..4].copy_from_slice(&stamp.to_ne_bytes());
                buf[mask_off..mask_off + 4].copy_from_slice(&seed_mask.to_ne_bytes());
                let st =
                    unsafe { NvAPI_GPU_ThermChannelGetStatus(self.0, buf.as_mut_ptr().cast()) };
                match crate::status_result(sys::Api::NvAPI_GPU_ThermChannelGetStatus, st) {
                    Ok(()) => {
                        if read_u32(&buf, 0) != stamp {
                            trace!(
                                "thermal_channel_status: stamp {stamp:#x} seed {seed_mask:#x} echoed mismatch"
                            );
                            last = crate::NvapiError::new(
                                sys::Api::NvAPI_GPU_ThermChannelGetStatus,
                                Status::IncompatibleStructVersion,
                            );
                            continue 'tiers;
                        }
                        let decoded = match tier {
                            Tier::V5 => {
                                crate::thermal::decode_therm_channel_status_v5(&buf, channel_mask)
                            }
                            Tier::V3 => {
                                crate::thermal::decode_therm_channel_status_v3(&buf, channel_mask)
                            }
                            Tier::V2 => {
                                let mut raw =
                                    NV_GPU_THERMAL_THERM_CHANNEL_STATUS_PARAMS_V2::zeroed();
                                let dst = unsafe {
                                    std::slice::from_raw_parts_mut(
                                        (&mut raw
                                            as *mut NV_GPU_THERMAL_THERM_CHANNEL_STATUS_PARAMS_V2)
                                            .cast::<u8>(),
                                        size_of::<NV_GPU_THERMAL_THERM_CHANNEL_STATUS_PARAMS_V2>(),
                                    )
                                };
                                dst.copy_from_slice(&buf);
                                raw.convert_raw()
                            }
                            Tier::V1 => {
                                crate::thermal::decode_therm_channel_status_v1(&buf, channel_mask)
                            }
                        };
                        return decoded.map_err(crate::Error::from);
                    }
                    Err(e) if thermal_status_stamp_rejected(&e) => {
                        trace!(
                            "thermal_channel_status: stamp {stamp:#x} rejected ({e:?}); trying next tier"
                        );
                        last = e;
                        continue 'tiers;
                    }
                    Err(e) => {
                        trace!(
                            "thermal_channel_status: stamp {stamp:#x} seed {seed_mask:#x} rejected ({e:?}); trying next seed/tier"
                        );
                        last = e;
                    }
                }
            }
        }
        Err(last.into())
    }

    /// Thermal-channel CONTROL state (undocumented `NvAPI_GPU_ThermChannelGetControl`,
    /// 0xa933ce98; 10444 B, version (3<<16)|10444). Entry index = driver channel
    /// number; `entry[ch].sim_temp_q8` is the per-channel temperature-sim
    /// override (celsius*256, 0 = follow the real sensor) that the mVolt+
    /// "Thermal inputs" lane writes. `channel_mask` comes from
    /// [`Self::thermal_channel_info`] and must be a subset of the populated
    /// channels (unpopulated bits are rejected).
    ///
    /// Live-verified: 5060 Ti / 621.24 (mVolt overlay consumed kernel-side)
    /// and 2070 / 621.01.
    pub fn thermal_channel_control(
        &self,
        channel_mask: u32,
    ) -> crate::Result<thermal::undocumented::NV_GPU_THERMAL_THERM_CHANNEL_CONTROL> {
        trace!("gpu.thermal_channel_control(0x{:x})", channel_mask);
        let mut data = thermal::undocumented::NV_GPU_THERMAL_THERM_CHANNEL_CONTROL_PARAMS_V3 {
            version: NvVersion::new(
                size_of::<thermal::undocumented::NV_GPU_THERMAL_THERM_CHANNEL_CONTROL_PARAMS_V3>(),
                3,
            ),
            ..Default::default()
        };
        data.channel_mask = channel_mask;
        unsafe {
            let st = sys::api::NvAPI_GPU_ThermChannelGetControl(self.0, &mut data);
            crate::status_result(sys::Api::NvAPI_GPU_ThermChannelGetControl, st)?;
        }
        Ok(data)
    }

    /// Apply one channel's temperature-sim override (the read half is primed
    /// from live state so opaque fields survive). `celsius` is the simulated
    /// reading for `channel` (channels 0..=5 only — the six UI-mappable set
    /// `dword_1403746B0=[1,3,4,5,2,0]`); pass the current real temp (or 0.0
    /// with [`Self::clear_thermal_channel_sim_temps`]) to follow the sensor.
    ///
    /// Uses the PRIVATE ThermChannel RMW pair (GET 0xa933ce98 +
    /// SET 0x8df19fa2, 10444 B version-3 control) with the mVolt+ 0.50.13
    /// exact apply recipe (reverse-engineered sub_14021A360, probe T6d):
    /// prime with mask 0x3F, patch applied@entry+4 + value@entry+8, then
    /// SET with `channel_mask = touched bitmap` (⊆ 0x3F). **This lane WORKS
    /// standalone on RTX 5060 Ti / 621.24** — probe T6d CONSUMED (Status
    /// pinned exactly, retain verified, restore clean) in default state
    /// with no mVolt arming — making it the first confirmed writable
    /// thermal surface on Blackwell+621.
    ///
    /// # Safety contract
    /// NDA write path. The caller is responsible for restoring the previous
    /// sim value (capture with [`Self::thermal_channel_control`] before
    /// patching); sim temps alter DVFS/thermal behavior (the mVolt+ "LN2"
    /// workflow exists because a cold-reported GPU boosts harder).
    pub fn set_thermal_channel_sim_temp(&self, channel: usize, celsius: f32) -> crate::Result<()> {
        trace!("gpu.set_thermal_channel_sim_temp(ch{channel}, {celsius} C)");
        if channel >= 6 {
            return Err(crate::Error::ArgumentRange(sys::ArgumentRangeError::new(
                channel as i64,
            )));
        }
        // Prime from the SET-marker view (mask 0x3F = mVolt's cached retry
        // mask; the wide info mask reads fine but the SET handler consumes
        // mask@+8 as the touched-channel bitmap).
        let mut data = self
            .thermal_channel_control(0x3F)
            .or_else(|_| self.thermal_channel_control(0x1cfff))?;
        // Patch: applied@entry+4 + value@entry+8 (Q8). The T7-era empirical
        // 0x2F/0x65/0x80 byte writes were driver-side echoes, not request
        // fields — dropped with the T6d verdict.
        data.set_sim_temp_q8(channel, (celsius * 256.0) as i32);
        data.set_applied_flag(channel);
        // mask@+8 = touched bitmap (nonzero, subset of 0x3F).
        data.channel_mask = 1u32 << channel;
        // SET: apply the patched buffer.
        unsafe {
            let st = sys::api::NvAPI_GPU_ThermChannelSetControl(self.0, &mut data);
            crate::status_result(sys::Api::NvAPI_GPU_ThermChannelSetControl, st)?;
        }
        Ok(())
    }

    /// Write one slot's thermal-policy throttle curve (the mVolt+ "Thermal
    /// limits" write face, RE'd 2026-11-15 round 22/23): TARGET RMW with the
    /// **v2|984** stamp — GET-prime (0xC4554575, single-bit mask 1<<slot),
    /// patch the live throttle-curve quad at buffer bytes 60·slot+60..76 to
    /// f(celsius) = [c+1, c, c-1, c-3] (Q8), SET (0xE097144F), then verify by
    /// re-GET. **The static temp dword (15·slot+7) is a read-only info output
    /// — patching it instead is rejected (SET=-1) on 5060 Ti/621.24**; the
    /// curve quad is the consumed representation (GPU-Z "thermal limit"
    /// throttle follows it). Live-verified: SET=0 + retain on RTX 5060 Ti.
    ///
    /// Slot identity: 0=GPU wall (87C stock), 1=Hotspot (105C), 4=Memory
    /// (105C) on RTX 50 — same numbering as
    /// [`Self::target_temperature_policies_with_info`].
    ///
    /// # Safety contract
    /// NDA write path onto a protective thermal wall: raising the curve
    /// delays throttling. The caller owns restore (re-write the stock curve
    /// = f(stock temp), readable via [`Self::target_temperature`]).
    pub fn set_thermal_policy_curve(&self, slot: usize, celsius: f32) -> crate::Result<()> {
        trace!("gpu.set_thermal_policy_curve(slot{slot}, {celsius} C)");
        if slot >= 16 {
            return Err(crate::Error::ArgumentRange(sys::ArgumentRangeError::new(
                slot as i64,
            )));
        }
        if !celsius.is_finite() {
            return Err(crate::Error::ArgumentRange(sys::ArgumentRangeError::new(
                slot as i64,
            )));
        }
        let (stamp, mut buf) = self.thermal_target_get_buf(1u32 << slot)?;
        let base = 60 * slot + 60;
        if base + 16 > buf.len() {
            return Err(crate::Error::ArgumentRange(sys::ArgumentRangeError::new(
                slot as i64,
            )));
        }
        let q8 = (celsius * 256.0) as i32 as u32;
        let curve = [
            q8.wrapping_add(256),
            q8,
            q8.wrapping_sub(256),
            q8.wrapping_sub(768),
        ];
        for (k, v) in curve.iter().enumerate() {
            buf[base + 4 * k..base + 4 * k + 4].copy_from_slice(&v.to_le_bytes());
        }
        self.thermal_target_set_buf(stamp, &buf)?;

        // retain verify: the written quad must come back verbatim
        let (_rb_stamp, rb) = self.thermal_target_get_buf(1u32 << slot)?;
        for (k, v) in curve.iter().enumerate() {
            let off = base + 4 * k;
            if off + 4 > rb.len() || read_u32(&rb, off) != *v {
                return Err(crate::Error::Nvapi(crate::NvapiError {
                    nvid: sys::Api::NvAPI_GPU_ClientThermalTargetSetStatus,
                    status: crate::Status::Error,
                    raw_status: None,
                }));
            }
        }
        Ok(())
    }

    /// Apply a full control buffer as-is (RMW discipline: prime with
    /// [`Self::thermal_channel_control`], patch, then apply). See
    /// [`Self::set_thermal_channel_sim_temp`] for the safety contract.
    pub fn set_thermal_channel_control(
        &self,
        data: &mut thermal::undocumented::NV_GPU_THERMAL_THERM_CHANNEL_CONTROL,
    ) -> crate::Result<()> {
        unsafe {
            let st = sys::api::NvAPI_GPU_ThermChannelSetControl(self.0, data);
            crate::status_result(sys::Api::NvAPI_GPU_ThermChannelSetControl, st)?;
        }
        Ok(())
    }

    /// Restore channels in `channel_mask` to "follow the real sensor"
    /// (applied = 0, sim_temp_q8 = 0). Only the six settable channels
    /// (0..=5) are addressable — same contract as
    /// [`Self::set_thermal_channel_sim_temp`]. Use after experiments.
    pub fn clear_thermal_channel_sim_temps(&self, channel_mask: u32) -> crate::Result<()> {
        trace!("gpu.clear_thermal_channel_sim_temps(0x{channel_mask:x})");
        let mask = channel_mask & 0x3F;
        if mask == 0 {
            return Err(crate::Error::ArgumentRange(sys::ArgumentRangeError::new(
                channel_mask as i64,
            )));
        }
        let mut data = self
            .thermal_channel_control(0x3F)
            .or_else(|_| self.thermal_channel_control(0x1cfff))?;
        for ch in 0..6 {
            if mask & (1u32 << ch) != 0 {
                data.entry[ch].applied = 0;
                data.entry[ch].sim_temp_q8 = 0;
            }
        }
        data.channel_mask = mask;
        unsafe {
            let st = sys::api::NvAPI_GPU_ThermChannelSetControl(self.0, &mut data);
            crate::status_result(sys::Api::NvAPI_GPU_ThermChannelSetControl, st)?;
        }
        Ok(())
    }

    pub fn thermal_limit_info(
        &self,
    ) -> crate::Result<
        <thermal::undocumented::NV_GPU_CLIENT_THERMAL_POLICIES_INFO as RawConversion>::Target,
    > {
        trace!("gpu.thermal_limit_info()");

        // V3 first (default stamp). Old drivers — e.g. R391 on Kepler — only
        // accept V2 (stamp 0x20068, 104B) and reject V3 with
        // IncompatibleStructVersion. The V2 layout carries the same min/max/
        // default temperature fields (just no pff_curve); its RawConversion
        // yields the same Vec<ThermalInfo> target with pff=None.
        match unsafe { nvcall!(NvAPI_GPU_ClientThermalPoliciesGetInfo@get(self.0) => raw) } {
            Ok(v) => return Ok(v),
            Err(crate::Error::Nvapi(crate::NvapiError {
                status: crate::Status::IncompatibleStructVersion,
                ..
            })) => {}
            Err(e) => return Err(e),
        }
        let mut v2 = thermal::undocumented::NV_GPU_CLIENT_THERMAL_POLICIES_INFO_V2::zeroed();
        use crate::sys::nvapi::VersionedStructField;
        *v2.nvapi_version_mut() =
            <thermal::undocumented::NV_GPU_CLIENT_THERMAL_POLICIES_INFO_V2 as sys::nvapi::StructVersion<2>>::NVAPI_VERSION;
        let st = unsafe {
            sys::api::NvAPI_GPU_ClientThermalPoliciesGetInfo(self.0, ptr::from_mut(&mut v2).cast())
        };
        match crate::status_result(sys::Api::NvAPI_GPU_ClientThermalPoliciesGetInfo, st) {
            Ok(()) => return v2.convert_raw().map_err(Into::into),
            Err(e) if e.status == Status::IncompatibleStructVersion => {
                trace!("thermal_limit_info: V2 rejected (-9); trying V1 0x10058");
            }
            Err(e) => return Err(e.into()),
        }
        // V1 fallback model (0x10058 = 88 B). Entry field layout is not
        // live-decoded; a zero-count table is a valid empty result, while a
        // populated V1 body is reported as unsupported rather than guessed.
        let mut v1 = thermal::undocumented::NV_GPU_CLIENT_THERMAL_POLICIES_INFO_V1::zeroed();
        v1.version = NvVersion {
            data: thermal::undocumented::NV_GPU_CLIENT_THERMAL_POLICIES_INFO_V1_MAGIC,
        };
        let st = unsafe {
            sys::api::NvAPI_GPU_ClientThermalPoliciesGetInfo(self.0, ptr::from_mut(&mut v1).cast())
        };
        crate::status_result(sys::Api::NvAPI_GPU_ClientThermalPoliciesGetInfo, st)?;
        if v1.version.data != thermal::undocumented::NV_GPU_CLIENT_THERMAL_POLICIES_INFO_V1_MAGIC {
            return Err(crate::Error::Nvapi(crate::NvapiError::new(
                sys::Api::NvAPI_GPU_ClientThermalPoliciesGetInfo,
                Status::IncompatibleStructVersion,
            )));
        }
        if v1.count == 0 && v1.payload.data.iter().all(|&b| b == 0) {
            Ok(Vec::new())
        } else {
            warn!("thermal_limit_info: V1 populated table layout unmodeled; reporting unsupported");
            Err(crate::Error::Nvapi(crate::NvapiError::new(
                sys::Api::NvAPI_GPU_ClientThermalPoliciesGetInfo,
                Status::NotSupported,
            )))
        }
    }

    pub fn thermal_limit(
        &self,
    ) -> crate::Result<
        <thermal::undocumented::NV_GPU_CLIENT_THERMAL_POLICIES_STATUS as RawConversion>::Target,
    > {
        trace!("gpu.thermal_limit()");

        // V3 first. Old drivers accept at most V2 (stamp 0x20038, 56B); fall
        // back to it on IncompatibleStructVersion. V2 STATUS lacks the
        // remove_tdp_limit/pff fields (both default to false/None) but maps to
        // the same Vec<ThermalLimit> target.
        match unsafe { nvcall!(NvAPI_GPU_ClientThermalPoliciesGetStatus@get(self.0) => raw) } {
            Ok(v) => return Ok(v),
            Err(crate::Error::Nvapi(crate::NvapiError {
                status: crate::Status::IncompatibleStructVersion,
                ..
            })) => {}
            Err(e) => return Err(e),
        }
        let mut v2 = thermal::undocumented::NV_GPU_CLIENT_THERMAL_POLICIES_STATUS_V2::zeroed();
        use crate::sys::nvapi::VersionedStructField;
        *v2.nvapi_version_mut() =
            <thermal::undocumented::NV_GPU_CLIENT_THERMAL_POLICIES_STATUS_V2 as sys::nvapi::StructVersion<2>>::NVAPI_VERSION;
        let st = unsafe {
            sys::api::NvAPI_GPU_ClientThermalPoliciesGetStatus(
                self.0,
                ptr::from_mut(&mut v2).cast(),
            )
        };
        match crate::status_result(sys::Api::NvAPI_GPU_ClientThermalPoliciesGetStatus, st) {
            Ok(()) => return v2.convert_raw().map_err(Into::into),
            Err(e) if e.status == Status::IncompatibleStructVersion => {
                trace!("thermal_limit: V2 rejected (-9); trying V1 0x10028");
            }
            Err(e) => return Err(e.into()),
        }
        // V1 fallback model (0x10028 = 40 B): only the header count is
        // modeled; populated V1 entry bodies are reported unsupported.
        let mut v1 = thermal::undocumented::NV_GPU_CLIENT_THERMAL_POLICIES_STATUS_V1::zeroed();
        v1.version = NvVersion {
            data: thermal::undocumented::NV_GPU_CLIENT_THERMAL_POLICIES_STATUS_V1_MAGIC,
        };
        let st = unsafe {
            sys::api::NvAPI_GPU_ClientThermalPoliciesGetStatus(
                self.0,
                ptr::from_mut(&mut v1).cast(),
            )
        };
        crate::status_result(sys::Api::NvAPI_GPU_ClientThermalPoliciesGetStatus, st)?;
        if v1.version.data != thermal::undocumented::NV_GPU_CLIENT_THERMAL_POLICIES_STATUS_V1_MAGIC
        {
            return Err(crate::Error::Nvapi(crate::NvapiError::new(
                sys::Api::NvAPI_GPU_ClientThermalPoliciesGetStatus,
                Status::IncompatibleStructVersion,
            )));
        }
        if v1.count == 0 && v1.payload.data.iter().all(|&b| b == 0) {
            Ok(Vec::new())
        } else {
            warn!("thermal_limit: V1 populated status layout unmodeled; reporting unsupported");
            Err(crate::Error::Nvapi(crate::NvapiError::new(
                sys::Api::NvAPI_GPU_ClientThermalPoliciesGetStatus,
                Status::NotSupported,
            )))
        }
    }

    /// Flip the documented STATUS family's `bRemoveTdpLimit` for every armed
    /// policy — raw field-level RMW (GET v3|1352, patch each armed entry's
    /// remove_tdp dword @ entry+12, SET 0x34C0B13D, re-GET verify).
    ///
    /// Full-struct writes that touch or clear the armed pff bits are
    /// accepted-but-dropped on desktop drivers (live 2070/621: the temp wall
    /// applies while flag+curve silently drop); keeping the armed pff bits
    /// untouched is the only TRUE-write recipe that retains (probe T13:
    /// SET=0, retained, and the TARGET v2|984 slot-entry dword14 mirror
    /// moved 1→0 — that mirror is ACTIVE-LOW, 0 = clamp released).
    /// Returns whether the flip survived the re-read (false when nothing is
    /// armed or the driver dropped it). HIGH RISK: TRUE releases the
    /// TDP-derived thermal clamp.
    pub fn set_thermal_policy_remove_tdp(&self, enable: bool) -> crate::Result<bool> {
        trace!("gpu.set_thermal_policy_remove_tdp({enable})");
        const SZ: usize = 1352;
        const MAGIC: u32 = (3 << 16) | 1352;
        type StatusFn = unsafe extern "C" fn(
            sys::handles::NvPhysicalGpuHandle,
            *mut core::ffi::c_void,
            usize,
        ) -> sys::NvAPI_Status;
        let resolve = |id: u32| -> crate::Result<StatusFn> {
            match sys::nvapi_QueryInterface(id) {
                Ok(p) if !p.is_null() => {
                    Ok(unsafe { core::mem::transmute::<*mut core::ffi::c_void, StatusFn>(p) })
                }
                _ => Err(crate::Error::Nvapi(crate::NvapiError {
                    nvid: sys::Api::NvAPI_GPU_ClientThermalPoliciesGetStatus,
                    status: crate::Status::NoImplementation,
                    raw_status: None,
                })),
            }
        };
        let get_f = resolve(0xE9C425A1)?;
        let set_f = resolve(0x34C0B13D)?;

        let mut buf = vec![0u8; SZ];
        buf[0..4].copy_from_slice(&MAGIC.to_le_bytes());
        let st = unsafe { get_f(self.0, buf.as_mut_ptr().cast(), SZ) };
        crate::status_result(sys::Api::NvAPI_GPU_ClientThermalPoliciesGetStatus, st)?;
        let count = u32::from_le_bytes(buf[4..8].try_into().unwrap()) as usize;
        if count == 0 {
            return Ok(false);
        }
        let stride = (SZ - 8) / 4; // 336 B per armed-policy entry
        for i in 0..count {
            let off = 8 + i * stride + 12;
            buf[off..off + 4].copy_from_slice(&(enable as u32).to_le_bytes());
        }
        let st_set = unsafe { set_f(self.0, buf.as_mut_ptr().cast(), SZ) };
        crate::status_result(sys::Api::NvAPI_GPU_ClientThermalPoliciesSetStatus, st_set)?;

        std::thread::sleep(std::time::Duration::from_millis(300));
        let mut rb = vec![0u8; SZ];
        rb[0..4].copy_from_slice(&MAGIC.to_le_bytes());
        let st_rb = unsafe { get_f(self.0, rb.as_mut_ptr().cast(), SZ) };
        crate::status_result(sys::Api::NvAPI_GPU_ClientThermalPoliciesGetStatus, st_rb)?;
        let rb_count = u32::from_le_bytes(rb[4..8].try_into().unwrap()) as usize;
        let retained = rb_count == count
            && (0..count).all(|i| {
                let off = 8 + i * stride + 12;
                u32::from_le_bytes(rb[off..off + 4].try_into().unwrap()) == enable as u32
            });
        Ok(retained)
    }

    /// Per-slot `bRemoveTdpLimit` mirror readout from the raw TARGET v2|984
    /// buffer (entry dword14, ACTIVE-LOW: 0 = TDP clamp released /
    /// remove_tdp TRUE, 1 = clamp armed / FALSE — live-verified on 2070/621
    /// via probe T13's flag flip). `None` when the slot GET refused
    /// (unpopulated slot). This is the readout lane for GPUs where the
    /// documented STATUS family arms nothing (RTX 50 desktop).
    pub fn thermal_target_remove_tdp_flags(&self) -> crate::Result<Vec<Option<bool>>> {
        trace!("gpu.thermal_target_remove_tdp_flags()");
        let mut out = Vec::new();
        for slot in 0..16usize {
            let Ok((_stamp, buf)) = self.thermal_target_get_buf(1u32 << slot) else {
                out.push(None);
                continue;
            };
            // entry dword14 = buffer dword (15*slot + 19) = bytes 60*slot+76..80
            let off = (15 * slot + 19) * 4;
            if off + 4 > buf.len() {
                out.push(None);
                continue;
            }
            let d = read_u32(&buf, off);
            out.push(Some(d == 0));
        }
        Ok(out)
    }

    /// Non-Windows stub: the compact thermal-policy lane scans the loaded
    /// `nvapi64_impl.dll` for a build-stable transport signature — Windows
    /// only (kernel32 externs in the body). Linux/POSIX reports None.
    #[cfg(not(windows))]
    pub fn thermal_policy_compact_status(
        &self,
    ) -> crate::Result<Option<Vec<crate::thermal::CompactThermalPolicy>>> {
        trace!("gpu.thermal_policy_compact_status()");
        let _ = self;
        Ok(None)
    }

    /// Compact per-slot thermal-policy STATUS via the RM lane — the mVolt+
    /// 0.50.13 "Thermal limits" readout, live-verified on RTX 2070/621.01 and
    /// RTX 5060 Ti/621.24. NOT a QueryInterface surface: the transport is an
    /// unregistered internal fn of nvapi64_impl.dll, located by scanning the
    /// loaded module for the build-stable signature `mov ecx, 0x0700018F;
    /// call rel32` (28 call sites converging on two transports across the
    /// 610/621.01/621.24 builds). Request = mVolt-exact 1496 B escape:
    /// [+48] device id (low 32 bits of the physical handle), [+52] RM control
    /// 0x2080852C, [+64] slot mask (server validates ⊆ the armed set, taken
    /// from PRIVATE INFO v4|15732 when available), 0xFF sentinels per 88 B
    /// slot; response guards +44==1 / id / cmd / mask echo with the C payload
    /// (1440 B) at +56. Returns `Ok(None)` when nvapi64_impl.dll is not
    /// loaded (the shim loads it on the first QueryInterface — any prior
    /// NVAPI call primes it) or the signature scan finds no transport.
    #[cfg(windows)]
    pub fn thermal_policy_compact_status(
        &self,
    ) -> crate::Result<Option<Vec<crate::thermal::CompactThermalPolicy>>> {
        trace!("gpu.thermal_policy_compact_status()");
        #[link(name = "kernel32")]
        extern "system" {
            fn GetModuleHandleW(name: *const u16) -> isize;
            fn VirtualQuery(addr: *const u8, info: *mut u8, len: usize) -> usize;
        }
        let mut modname: Vec<u16> = "nvapi64_impl.dll\0".encode_utf16().collect();
        let base = unsafe { GetModuleHandleW(modname.as_mut_ptr()) } as usize;
        if base == 0 {
            return Ok(None);
        }
        // Resolve the transport by signature vote (B9 8F 01 00 07 E8 + rel32).
        const SIG: [u8; 6] = [0xB9, 0x8F, 0x01, 0x00, 0x07, 0xE8];
        let mut targets: Vec<(usize, usize)> = Vec::new();
        let mut addr = base;
        let mut mbi = [0u8; 48];
        loop {
            let n = unsafe { VirtualQuery(addr as *const u8, mbi.as_mut_ptr(), mbi.len()) };
            if n == 0 {
                break;
            }
            let rb = usize::from_le_bytes(mbi[0..8].try_into().unwrap());
            let rs = usize::from_le_bytes(mbi[24..32].try_into().unwrap());
            let state = u32::from_le_bytes(mbi[32..36].try_into().unwrap());
            let prot = u32::from_le_bytes(mbi[36..40].try_into().unwrap());
            if rb > base + 0x2000_0000 {
                break;
            }
            if state == 0x1000 && (prot & 0xEE) != 0 && (prot & 0x100) == 0 {
                let s = rb.max(base);
                let e = (rb + rs).min(base + 0x2000_0000);
                let sl = unsafe { std::slice::from_raw_parts(s as *const u8, e.saturating_sub(s)) };
                for w in sl.windows(10) {
                    if w[..6] == SIG {
                        let rel = i32::from_le_bytes(w[6..10].try_into().unwrap());
                        let site = s + (w.as_ptr() as usize - sl.as_ptr() as usize);
                        let tgt = site.wrapping_add(10).wrapping_add(rel as usize);
                        if let Some(t) = targets.iter_mut().find(|(a, _)| *a == tgt) {
                            t.1 += 1;
                        } else {
                            targets.push((tgt, 1));
                        }
                    }
                }
            }
            addr = rb.wrapping_add(rs);
            if addr <= rb {
                break;
            }
        }
        targets.sort_by_key(|t| std::cmp::Reverse(t.1));
        let Some(&(transport_addr, votes)) = targets.first() else {
            return Ok(None);
        };
        if votes < 3 {
            return Ok(None);
        }
        // Armed mask from PRIVATE INFO v4|15732 (accepted on 621.01/621.24);
        // fall back to slot 0 when unavailable.
        let mut mask = 1u32;
        let armed_info_fn = || {
            sys::nvapi_QueryInterface(0x2F69F8E5)
                .ok()
                .filter(|p| !p.is_null())
                .map(|p| unsafe {
                    core::mem::transmute::<
                        *mut core::ffi::c_void,
                        unsafe extern "C" fn(
                            sys::handles::NvPhysicalGpuHandle,
                            *mut core::ffi::c_void,
                            usize,
                        ) -> sys::NvAPI_Status,
                    >(p)
                })
        };
        if let Some(f) = armed_info_fn() {
            let mut info = vec![0u8; 15732];
            info[0..4].copy_from_slice(&((4u32 << 16) | 15732).to_le_bytes());
            if unsafe { f(self.0, info.as_mut_ptr().cast(), 15732) } == 0 {
                mask = u32::from_le_bytes(info[4..8].try_into().unwrap());
                if mask == 0 {
                    mask = 1;
                }
            }
        }
        let idv = self.0.as_ptr() as usize as u32;
        let mut req = vec![0u8; 1496];
        req[48..52].copy_from_slice(&idv.to_le_bytes());
        req[52..56].copy_from_slice(&0x2080_852Cu32.to_le_bytes());
        req[64..68].copy_from_slice(&mask.to_le_bytes());
        req[88] = 0xFF;
        let mut k = 2usize;
        while 88 * k < 1496 {
            req[88 * k - 4] = 0xFF;
            req[88 * k] = 0xFF;
            k += 1;
        }
        type Transport = unsafe extern "system" fn(u32, *mut u8, u32, usize, u8, u8, usize) -> u32;
        let transport: Transport = unsafe { core::mem::transmute(transport_addr) };
        let st = unsafe { transport(0x0700_018F, req.as_mut_ptr(), 1496, 0, 0, 0, 0) };
        let lane_error = || {
            crate::Error::Nvapi(crate::NvapiError {
                nvid: sys::Api::NvAPI_GPU_ClientThermalPoliciesGetStatus,
                status: crate::Status::Error,
                raw_status: None,
            })
        };
        if st != 0 {
            return Err(lane_error());
        }
        let guard = u32::from_le_bytes(req[44..48].try_into().unwrap());
        let echo_cmd = u32::from_le_bytes(req[52..56].try_into().unwrap());
        let echo_mask = u32::from_le_bytes(req[64..68].try_into().unwrap());
        if guard != 1 || echo_cmd != 0x2080_852C || echo_mask != mask {
            return Err(lane_error());
        }
        let mut out = Vec::new();
        for slot in 0..16usize {
            if mask & (1 << slot) == 0 {
                continue;
            }
            let e = 56 + 32 + 88 * slot; // payload @+56, C entry @32+88i
            if e + 88 > req.len() {
                break;
            }
            if req[e] != 4 {
                continue; // identity byte: 4 = GPU thermal policy
            }
            let temp = u32::from_le_bytes(req[e + 4..e + 8].try_into().unwrap());
            let mut pff = Vec::new();
            // entry +16 = policy-level pff presence; the three 12 B points
            // {enabled, freq, temp} start at +20 (live-verified on 2070/621.01:
            // (1, 1652 MHz, 81C) x (86C, 88C) triple).
            for p in 0..3usize {
                let po = e + 20 + 12 * p;
                let enabled = u32::from_le_bytes(req[po..po + 4].try_into().unwrap());
                if enabled == 0 {
                    continue;
                }
                let freq = u32::from_le_bytes(req[po + 4..po + 8].try_into().unwrap());
                let ptemp = u32::from_le_bytes(req[po + 8..po + 12].try_into().unwrap());
                pff.push((
                    crate::types::CelsiusShifted(ptemp as i32),
                    crate::types::Kilohertz(freq),
                ));
            }
            let q = |i: usize| {
                crate::types::CelsiusShifted(u32::from_le_bytes(
                    req[e + 60 + 4 * i..e + 64 + 4 * i].try_into().unwrap(),
                ) as i32)
            };
            out.push(crate::thermal::CompactThermalPolicy {
                slot,
                temp_c: crate::types::CelsiusShifted(temp as i32),
                remove_tdp_limit: req[e + 84] == 1,
                pff_points: pff,
                quad: [q(2), q(3), q(4), q(5)],
            });
        }
        Ok(Some(out))
    }

    pub fn set_thermal_limit<I: IntoIterator<Item = crate::thermal::ThermalLimit>>(
        &self,
        value: I,
    ) -> crate::NvapiResult<()> {
        trace!("gpu.set_thermal_limit()");
        let values: Vec<crate::thermal::ThermalLimit> = value.into_iter().collect();
        let mut data = thermal::undocumented::NV_GPU_CLIENT_THERMAL_POLICIES_STATUS::default();
        for (entry, v) in data.entries.iter_mut().zip(&values) {
            trace!("gpu.set_thermal_limit({:?})", v);
            *entry = v.to_raw();
            data.count += 1;
        }

        match unsafe { nvcall!(NvAPI_GPU_ClientThermalPoliciesSetStatus(self.0, &data)) } {
            Ok(()) => return Ok(()),
            Err(crate::NvapiError {
                status: crate::Status::IncompatibleStructVersion,
                ..
            }) => {}
            Err(e) => return Err(e),
        }
        // R391/Fermi only accepts V2 (stamp 0x20038, 56B): retry the write
        // with the V2 STATUS layout. V2 entries carry policy_id +
        // temp_limit_C + pstate only — remove_tdp_limit and pff are V3-only
        // fields that old drivers don't support anyway, so dropping them is
        // faithful (the hardware can't act on them).
        let mut v2 = thermal::undocumented::NV_GPU_CLIENT_THERMAL_POLICIES_STATUS_V2::zeroed();
        use crate::sys::nvapi::VersionedStructField;
        *v2.nvapi_version_mut() =
            <thermal::undocumented::NV_GPU_CLIENT_THERMAL_POLICIES_STATUS_V2 as sys::nvapi::StructVersion<2>>::NVAPI_VERSION;
        for (entry, v) in v2.entries.iter_mut().zip(&values) {
            entry.policy_id = v.policy.into();
            entry.temp_limit_C = v.value.0 as u32;
            v2.count += 1;
        }
        let st = unsafe {
            sys::api::NvAPI_GPU_ClientThermalPoliciesSetStatus(self.0, ptr::from_ref(&v2).cast())
        };
        match crate::status_result(sys::Api::NvAPI_GPU_ClientThermalPoliciesSetStatus, st) {
            Ok(()) => Ok(()),
            Err(e) if e.status == Status::IncompatibleStructVersion => {
                // V1 SET (0x10028) has no modeled entry layout. An empty
                // request can still be sent as a zero-count V1 header; a
                // populated V1 write is reported unsupported rather than
                // guessed.
                if values.is_empty() {
                    let v1 =
                        thermal::undocumented::NV_GPU_CLIENT_THERMAL_POLICIES_STATUS_V1::zeroed();
                    let mut v1 = v1;
                    v1.version = NvVersion {
                        data: thermal::undocumented::NV_GPU_CLIENT_THERMAL_POLICIES_STATUS_V1_MAGIC,
                    };
                    let st = unsafe {
                        sys::api::NvAPI_GPU_ClientThermalPoliciesSetStatus(
                            self.0,
                            ptr::from_ref(&v1).cast(),
                        )
                    };
                    crate::status_result(sys::Api::NvAPI_GPU_ClientThermalPoliciesSetStatus, st)?;
                    Ok(())
                } else {
                    Err(crate::NvapiError::new(
                        sys::Api::NvAPI_GPU_ClientThermalPoliciesSetStatus,
                        Status::NotSupported,
                    ))
                }
            }
            Err(e) => Err(e),
        }
    }

    /// Read the current target-temperature wall (mobile "targettemp") for the
    /// given policy index, in degrees Celsius. Uses the PRIVATE
    /// ClientThermalPolicies GET-prime (NDA 0xC4554575) — the read half of the
    /// RMW pair that actually works on mobile GPUs (the documented
    /// ClientThermalPoliciesGetStatus 0xE9C425A1 returns a transient/no-op value
    /// on mobile). Returns None if the index is out of range or unsupported.
    ///
    /// `policy_index`: on RTX 4060 Laptop the wall ("GPU Target Temperature" in
    /// nvidia-smi) is **index 2** (reads 87C = nvidia-smi's value). idx 0/1/4
    /// are other thermal policies, idx 3/5/6/7 are invalid (return Error).
    /// Thermal-target stamp ladder: V3|1020 0x303FC (1020 B) -> V3|984
    /// 0x303D8 -> V2 0x203D8 (984 B) -> V1 0x103D8 (984 B). All four return
    /// identical target/quad fields at the V2 offsets; the echoed stamp is
    /// validated. Returns `(stamp, buffer)` so SET can reuse the same layout.
    fn thermal_target_get_buf(&self, mask: u32) -> crate::Result<(u32, Vec<u8>)> {
        use crate::sys::api::NvAPI_GPU_ClientThermalTargetGetStatus;
        use thermal::undocumented::{
            NV_GPU_CLIENT_THERMAL_TARGET_STATUS_V1_MAGIC,
            NV_GPU_CLIENT_THERMAL_TARGET_STATUS_V3_984_MAGIC,
            NV_GPU_CLIENT_THERMAL_TARGET_STATUS_V3_1020_MAGIC,
            NV_GPU_CLIENT_THERMAL_TARGET_STATUS_V3_1020_SIZE,
        };
        let tiers = [
            (
                NV_GPU_CLIENT_THERMAL_TARGET_STATUS_V3_1020_MAGIC,
                NV_GPU_CLIENT_THERMAL_TARGET_STATUS_V3_1020_SIZE,
            ),
            (NV_GPU_CLIENT_THERMAL_TARGET_STATUS_V3_984_MAGIC, 984usize),
            (0x203D8, 984usize),
            (NV_GPU_CLIENT_THERMAL_TARGET_STATUS_V1_MAGIC, 984usize),
        ];
        let mut last = crate::NvapiError::new(
            sys::Api::NvAPI_GPU_ClientThermalTargetGetStatus,
            Status::IncompatibleStructVersion,
        );
        for (stamp, size) in tiers {
            let mut buf = vec![0u8; size];
            buf[..4].copy_from_slice(&stamp.to_ne_bytes());
            buf[4..8].copy_from_slice(&mask.to_ne_bytes());
            let st =
                unsafe { NvAPI_GPU_ClientThermalTargetGetStatus(self.0, buf.as_mut_ptr().cast()) };
            match crate::status_result(sys::Api::NvAPI_GPU_ClientThermalTargetGetStatus, st) {
                Ok(()) => {
                    if read_u32(&buf, 0) == stamp {
                        return Ok((stamp, buf));
                    }
                    last = crate::NvapiError::new(
                        sys::Api::NvAPI_GPU_ClientThermalTargetGetStatus,
                        Status::IncompatibleStructVersion,
                    );
                }
                Err(e)
                    if matches!(
                        e.status,
                        Status::IncompatibleStructVersion
                            | Status::NotSupported
                            | Status::DataNotFound
                    ) =>
                {
                    trace!("thermal_target_get_buf: stamp {stamp:#x} rejected ({e:?})");
                    last = e;
                }
                Err(e) => return Err(e.into()),
            }
        }
        Err(last.into())
    }

    /// SET the target-temp buffer with the GET stamp; on -9/-104/-3 fall back
    /// to the 984-B V2 stamp (values are identical).
    fn thermal_target_set_buf(&self, stamp: u32, buf: &[u8]) -> crate::NvapiResult<()> {
        use crate::sys::api::NvAPI_GPU_ClientThermalTargetSetStatus;
        let st = unsafe { NvAPI_GPU_ClientThermalTargetSetStatus(self.0, buf.as_ptr().cast()) };
        match crate::status_result(sys::Api::NvAPI_GPU_ClientThermalTargetSetStatus, st) {
            Ok(()) => Ok(()),
            Err(e)
                if stamp != 0x203D8
                    && matches!(
                        e.status,
                        Status::IncompatibleStructVersion
                            | Status::NotSupported
                            | Status::NoImplementation
                    ) =>
            {
                trace!(
                    "thermal_target_set_buf: stamp {stamp:#x} rejected ({e:?}); retrying V2 0x203D8"
                );
                let mut v2 = buf[..984.min(buf.len())].to_vec();
                v2.resize(984, 0);
                v2[..4].copy_from_slice(&0x203D8u32.to_ne_bytes());
                let st =
                    unsafe { NvAPI_GPU_ClientThermalTargetSetStatus(self.0, v2.as_ptr().cast()) };
                crate::status_result(sys::Api::NvAPI_GPU_ClientThermalTargetSetStatus, st)
            }
            Err(e) => Err(e),
        }
    }

    /// Read a target-temp value (Q8) from the 984-B V2 prefix of a ladder
    /// buffer for slot `idx` (buffer byte offset 28 + 60*idx).
    fn thermal_target_temp_from_buf(buf: &[u8], idx: usize) -> Option<f32> {
        if idx >= thermal::undocumented::NV_GPU_CLIENT_THERMAL_TARGET_ENTRIES_MAX {
            return None;
        }
        let off = 28usize.checked_add(60usize.checked_mul(idx)?)?;
        if off + 4 > buf.len() {
            return None;
        }
        let q8 = read_u32(buf, off) as i32;
        Some(q8 as f32 / 256.0)
    }

    pub fn target_temperature(&self, policy_index: usize) -> crate::Result<Option<f32>> {
        trace!("gpu.target_temperature({})", policy_index);
        if policy_index >= thermal::undocumented::NV_GPU_CLIENT_THERMAL_TARGET_ENTRIES_MAX {
            return Ok(None);
        }
        let (_stamp, buf) = self.thermal_target_get_buf(1u32 << policy_index)?;
        Ok(Self::thermal_target_temp_from_buf(&buf, policy_index))
    }

    /// Scan every target-temp policy slot (idx 0..ENTRIES_MAX) and return the
    /// ones the driver actually exposes (single-bit GET per index — multi-bit
    /// masks like 0xFFFF are rejected by the driver, so we probe one at a time).
    /// Each entry is `(policy_index, target_temp_celsius)`; `Ok(vec)` is empty
    /// when no policies are exposed (desktop GPUs typically). Used for
    /// `get-temp-thresholds --nvapi` and for per-GPU discovery of which
    /// index is the "GPU Target Temperature" wall (on RTX 4060 Laptop that's
    /// idx 2; it reads 87C and matches nvidia-smi's "GPU Target Temperature").
    pub fn target_temperature_policies(&self) -> crate::Result<Vec<(usize, f32)>> {
        trace!("gpu.target_temperature_policies()");
        let max = thermal::undocumented::NV_GPU_CLIENT_THERMAL_TARGET_ENTRIES_MAX;
        let mut out = Vec::new();
        for idx in 0..max {
            // A single-bit mask is mandatory; 1<<idx for idx >= 32 would wrap,
            // but ENTRIES_MAX (16) is well below 32, so this is safe.
            match self.target_temperature(idx) {
                Ok(Some(c)) => out.push((idx, c)),
                Ok(None) => {} // index out of range inside the buffer (shouldn't happen)
                Err(_) => {}   // driver doesn't expose this policy slot — skip
            }
        }
        Ok(out)
    }

    /// Private ClientThermalPolicies GetInfo raw ladder:
    /// V4 0x43D74 (15732 B) -> V3 0x33D58 (15704 B) -> V2 0x2038C (908 B)
    /// -> V1 0x1034C (844 B; 621.40 handler 0x1801EBE80 accepts it).
    /// Returns `(stamp, buffer)` with the echoed stamp validated. V1's
    /// populated field layout is unmodeled; the range/index decoders treat
    /// it as unknown rather than guessing offsets.
    fn private_thermal_policy_info_raw(&self) -> crate::Result<(u32, Vec<u8>)> {
        use crate::sys::api::NvAPI_GPU_ClientThermalPoliciesPrivateGetInfo;
        use thermal::undocumented::{
            NV_GPU_CLIENT_THERMAL_POLICIES_PRIVATE_INFO_V1_MAGIC,
            NV_GPU_CLIENT_THERMAL_POLICIES_PRIVATE_INFO_V1_SIZE,
            NV_GPU_CLIENT_THERMAL_POLICIES_PRIVATE_INFO_V2_MAGIC,
            NV_GPU_CLIENT_THERMAL_POLICIES_PRIVATE_INFO_V2_SIZE,
            NV_GPU_CLIENT_THERMAL_POLICIES_PRIVATE_INFO_V3_MAGIC,
            NV_GPU_CLIENT_THERMAL_POLICIES_PRIVATE_INFO_V3_SIZE,
            NV_GPU_CLIENT_THERMAL_POLICIES_PRIVATE_INFO_V4_MAGIC,
            NV_GPU_CLIENT_THERMAL_POLICIES_PRIVATE_INFO_V4_SIZE,
        };
        let tiers = [
            (
                NV_GPU_CLIENT_THERMAL_POLICIES_PRIVATE_INFO_V4_MAGIC,
                NV_GPU_CLIENT_THERMAL_POLICIES_PRIVATE_INFO_V4_SIZE,
            ),
            (
                NV_GPU_CLIENT_THERMAL_POLICIES_PRIVATE_INFO_V3_MAGIC,
                NV_GPU_CLIENT_THERMAL_POLICIES_PRIVATE_INFO_V3_SIZE,
            ),
            (
                NV_GPU_CLIENT_THERMAL_POLICIES_PRIVATE_INFO_V2_MAGIC,
                NV_GPU_CLIENT_THERMAL_POLICIES_PRIVATE_INFO_V2_SIZE,
            ),
            (
                NV_GPU_CLIENT_THERMAL_POLICIES_PRIVATE_INFO_V1_MAGIC,
                NV_GPU_CLIENT_THERMAL_POLICIES_PRIVATE_INFO_V1_SIZE,
            ),
        ];
        let mut last = crate::NvapiError::new(
            sys::Api::NvAPI_GPU_ClientThermalPoliciesPrivateGetInfo,
            Status::IncompatibleStructVersion,
        );
        for (stamp, size) in tiers {
            let mut buf = vec![0u8; size];
            buf[..4].copy_from_slice(&stamp.to_ne_bytes());
            let st = unsafe {
                NvAPI_GPU_ClientThermalPoliciesPrivateGetInfo(self.0, buf.as_mut_ptr().cast())
            };
            match crate::status_result(sys::Api::NvAPI_GPU_ClientThermalPoliciesPrivateGetInfo, st)
            {
                Ok(()) => {
                    if read_u32(&buf, 0) == stamp {
                        return Ok((stamp, buf));
                    }
                    last = crate::NvapiError::new(
                        sys::Api::NvAPI_GPU_ClientThermalPoliciesPrivateGetInfo,
                        Status::IncompatibleStructVersion,
                    );
                }
                Err(e)
                    if matches!(
                        e.status,
                        Status::IncompatibleStructVersion
                            | Status::NotSupported
                            | Status::DataNotFound
                    ) =>
                {
                    trace!("private_thermal_policy_info_raw: stamp {stamp:#x} rejected ({e:?})");
                    last = e;
                }
                Err(e) => return Err(e.into()),
            }
        }
        Err(last.into())
    }

    /// Decode packed GPS/acoustic indices at +8. Bytes >= 16 are invalid
    /// (0xFF marker; GB10 packs 0x00FFFFFF so both reject).
    fn private_thermal_policy_index(buf: &[u8]) -> Option<usize> {
        let packed = read_u32(buf, 8);
        let gps = packed as u8;
        let acoustic = (packed >> 8) as u8;
        let max = thermal::undocumented::NV_GPU_CLIENT_THERMAL_TARGET_ENTRIES_MAX as u8;
        [gps, acoustic]
            .into_iter()
            .find(|&b| b < max)
            .map(|b| b as usize)
    }

    /// Decode one target-temp entry's (min, default, max) Q8 range from a
    /// ladder buffer. V4 shifts all post-+0x0c fields +0x1c; V2 only entry 0
    /// is modeled (live range at +0x54/+0x58/+0x5c).
    fn private_thermal_target_range(buf: &[u8], stamp: u32, idx: u8) -> Option<(f32, f32, f32)> {
        use thermal::undocumented::{
            NV_GPU_CLIENT_THERMAL_POLICIES_PRIVATE_INFO_V2_MAGIC,
            NV_GPU_CLIENT_THERMAL_POLICIES_PRIVATE_INFO_V4_MAGIC,
        };
        let read_q8 = |byte_off: usize| -> Option<f32> {
            let bytes = buf.get(byte_off..byte_off + 4)?;
            Some(u32::from_le_bytes(bytes.try_into().ok()?) as i32 as f32 / 256.0)
        };
        if stamp == NV_GPU_CLIENT_THERMAL_POLICIES_PRIVATE_INFO_V2_MAGIC {
            if idx != 0 {
                return None;
            }
            return Some((read_q8(0x54)?, read_q8(0x58)?, read_q8(0x5c)?));
        }
        if stamp == thermal::undocumented::NV_GPU_CLIENT_THERMAL_POLICIES_PRIVATE_INFO_V1_MAGIC {
            return None; // V1 field layout unmodeled
        }
        let shift = if stamp == NV_GPU_CLIENT_THERMAL_POLICIES_PRIVATE_INFO_V4_MAGIC {
            0x1c
        } else {
            0
        };
        let base_byte = 0x3a0usize
            .checked_add(231usize.checked_mul(4)?.checked_mul(idx as usize)?)?
            .checked_add(shift)?;
        Some((
            read_q8(base_byte)?,
            read_q8(base_byte + 4)?,
            read_q8(base_byte + 8)?,
        ))
    }

    /// Query the private ClientThermalPolicies GetInfo (0x2F69F8E5) across
    /// the V4/V3/V2/V1 ladder (V1 0x1034C's field layout is unmodeled and
    /// only falls back to live slot scanning) and return the policy index the
    /// ref tool itself
    /// uses for target-temp control: GPS index if the VBIOS exposes one,
    /// else the acoustics index, else None. If the driver reports both
    /// packed indices invalid (0x00FFFFFF on GB10), fall back to the sole
    /// live-exposed target slot (slot 0 on GB10) instead of letting callers
    /// default to the unexposed slot 2 (F81).
    pub fn target_temp_policy_index(&self) -> crate::Result<Option<usize>> {
        trace!("gpu.target_temp_policy_index()");
        let (stamp, buf) = self.private_thermal_policy_info_raw()?;
        // V1 (0x1034C) header layout is unmodeled — do not interpret its +8
        // dword as packed GPS/acoustic indices; fall through to live slots.
        if stamp == thermal::undocumented::NV_GPU_CLIENT_THERMAL_POLICIES_PRIVATE_INFO_V1_MAGIC {
            let exposed = self.target_temperature_policies()?;
            return Ok(exposed.first().map(|(i, _)| *i));
        }
        if let Some(idx) = Self::private_thermal_policy_index(&buf) {
            // Only trust the packed discovery index if that slot is actually
            // exposed by a live GET (F81: avoid returning an unexposed slot
            // that callers would write blindly).
            if self.target_temperature(idx).ok().flatten().is_some() {
                return Ok(Some(idx));
            }
            warn!(
                "target_temp_policy_index: packed index {idx} is not exposed; scanning live slots"
            );
        }
        let exposed = self.target_temperature_policies()?;
        Ok(exposed.first().map(|(i, _)| *i))
    }

    /// VBIOS min/default/max target temp (celsius) for one policy slot, from
    /// the private GetInfo ladder (V4 shifts V3's offsets +0x1c; V2 models
    /// entry 0 at 0x54/0x58/0x5c; V1 0x1034C is unmodeled and returns None).
    /// `Ok(None)` if the index is out of table.
    pub fn target_temperature_info(
        &self,
        policy_index: usize,
    ) -> crate::Result<Option<(f32, f32, f32)>> {
        trace!("gpu.target_temperature_info({})", policy_index);
        if policy_index >= thermal::undocumented::NV_GPU_CLIENT_THERMAL_TARGET_ENTRIES_MAX {
            return Ok(None);
        }
        let (stamp, buf) = self.private_thermal_policy_info_raw()?;
        Ok(Self::private_thermal_target_range(
            &buf,
            stamp,
            policy_index as u8,
        ))
    }

    /// Combined view of every target-temp policy slot the driver exposes:
    /// each entry carries its live current temp (GET-prime) and, when GetInfo
    /// has it, the VBIOS min/default/max range. Drives
    /// `get-temp-thresholds --nvapi`. Performs one GetInfo call + one GET per
    /// exposed slot.
    pub fn target_temperature_policies_with_info(
        &self,
    ) -> crate::Result<Vec<TargetTempPolicyEntry>> {
        trace!("gpu.target_temperature_policies_with_info()");
        // One GetInfo call covers all slots' ranges.
        let info = self.private_thermal_policy_info_raw().ok();
        let max = thermal::undocumented::NV_GPU_CLIENT_THERMAL_TARGET_ENTRIES_MAX;
        let mut out = Vec::new();
        for idx in 0..max {
            let current = match self.target_temperature(idx) {
                Ok(Some(c)) => c,
                _ => continue, // driver doesn't expose this slot
            };
            let range = info.as_ref().and_then(|(stamp, buf)| {
                Self::private_thermal_target_range(buf, *stamp, idx as u8)
            });
            out.push(TargetTempPolicyEntry {
                policy_index: idx,
                current,
                min: range.map(|(mn, _def, _mx)| mn),
                default: range.map(|(_mn, def, _mx)| def),
                max: range.map(|(_mn, _def, mx)| mx),
            });
        }
        Ok(out)
    }

    /// Raw GET-prime of the target-temp control buffer with a caller-supplied
    /// mask. Returns the full opaque buffer for diagnostics (e.g. locating the
    /// real target-temp field by scanning for a known Q8 value). Use
    /// `mask = 0xFFFF` to read all entries.
    pub fn target_temperature_raw(
        &self,
        mask: u32,
    ) -> crate::Result<thermal::undocumented::NV_GPU_CLIENT_THERMAL_TARGET_STATUS> {
        trace!("gpu.target_temperature_raw(mask=0x{:X})", mask);
        let (stamp, buf) = self.thermal_target_get_buf(mask)?;
        let mut data = thermal::undocumented::NV_GPU_CLIENT_THERMAL_TARGET_STATUS::zeroed();
        let n = 984.min(buf.len());
        let dst = unsafe {
            std::slice::from_raw_parts_mut(
                (&mut data as *mut thermal::undocumented::NV_GPU_CLIENT_THERMAL_TARGET_STATUS)
                    .cast::<u8>(),
                size_of::<thermal::undocumented::NV_GPU_CLIENT_THERMAL_TARGET_STATUS>(),
            )
        };
        dst[..n].copy_from_slice(&buf[..n]);
        data.version = NvVersion { data: stamp };
        Ok(data)
    }

    /// Diagnostic raw target GET returning `(echoed_stamp, full_buffer)` —
    /// includes the V3|1020 tail that the typed 984-B view cannot carry.
    pub fn target_temperature_raw_stamped(&self, mask: u32) -> crate::Result<(u32, Vec<u8>)> {
        trace!("gpu.target_temperature_raw_stamped(mask=0x{:X})", mask);
        self.thermal_target_get_buf(mask)
    }

    /// Set the target-temperature wall (mobile "targettemp") to `celsius` for the
    /// given policy index. Uses the PRIVATE ClientThermalPolicies RMW pair (NDA
    /// GET-prime 0xC4554575 + SET 0xE097144F) — the path the ref-tool CLI
    /// `-targettemp:<C>` uses and that persists on mobile GPUs (nvidia-smi
    /// confirms). The documented ClientThermalPoliciesSetStatus 0x34C0B13D
    /// returns OK on mobile but does NOT persist; this private pair does.
    ///
    /// `policy_index`: on RTX 4060 Laptop the target-temp ("GPU Target
    /// Temperature") policy is **index 2** (confirmed via nvidia-smi cross-check;
    /// idx 2 reads/writes the 87C wall). idx 0/1/4 are other thermal policies
    /// (slowdown/etc), idx 3/5/6/7 are invalid. Callers should discover the
    /// right index per-GPU (the ref tool stores it in its GPUHandle at `v9[776]`,
    /// populated from ClientThermalPoliciesGetInfo 0x0D258BB5).
    ///
    /// Mirrors the ref-tool CLI sub_140013090: GET-prime to fill the buffer, patch the
    /// entry's Q8 temp field (celsius*256 at dword 15*idx+7), SET it back.
    /// Caller is responsible for clamping `celsius` to the VBIOS range (the ref tool
    /// enforces [min, max] from the GPUHandle; out-of-range values make SET
    /// return a generic Error).
    pub fn set_target_temperature(
        &self,
        celsius: f32,
        policy_index: usize,
    ) -> crate::NvapiResult<()> {
        trace!(
            "gpu.set_target_temperature({} C, idx {})",
            celsius, policy_index
        );
        let max_idx = thermal::undocumented::NV_GPU_CLIENT_THERMAL_TARGET_ENTRIES_MAX;
        if policy_index >= max_idx {
            return Err(crate::NvapiError::new(
                sys::Api::NvAPI_GPU_ClientThermalTargetSetStatus,
                Status::InvalidArgument,
            ));
        }
        if !celsius.is_finite() {
            return Err(crate::NvapiError::new(
                sys::Api::NvAPI_GPU_ClientThermalTargetSetStatus,
                Status::InvalidArgument,
            ));
        }
        // Clamp/validate against the VBIOS-reported [min,max] window when the
        // private GetInfo is available (F81: previously unbounded).
        if let Ok(Some((min, _default, max))) = self.target_temperature_info(policy_index) {
            if max > 0.0 && (celsius < min || celsius > max) {
                warn!(
                    "set_target_temperature: {celsius} C outside VBIOS window [{min}, {max}] for slot {policy_index}"
                );
                return Err(crate::NvapiError::new(
                    sys::Api::NvAPI_GPU_ClientThermalTargetSetStatus,
                    Status::InvalidArgument,
                ));
            }
        }
        // GET-prime with the ladder; preserve opaque fields/tail across RMW.
        let (stamp, mut buf) = self
            .thermal_target_get_buf(1u32 << policy_index)
            .map_err(|e| match e {
                crate::Error::Nvapi(ne) => ne,
                _ => crate::NvapiError::new(
                    sys::Api::NvAPI_GPU_ClientThermalTargetGetStatus,
                    Status::InvalidArgument,
                ),
            })?;
        let off = 28usize + 60 * policy_index;
        if off + 4 > buf.len() {
            return Err(crate::NvapiError::new(
                sys::Api::NvAPI_GPU_ClientThermalTargetSetStatus,
                Status::InvalidArgument,
            ));
        }
        let q8 = (celsius * 256.0) as i32;
        buf[off..off + 4].copy_from_slice(&q8.to_le_bytes());
        buf[4..8].copy_from_slice(&(1u32 << policy_index).to_ne_bytes());
        self.thermal_target_set_buf(stamp, &buf)?;
        // Readback verify the written Q8 field.
        let (_rb_stamp, rb) =
            self.thermal_target_get_buf(1u32 << policy_index)
                .map_err(|e| match e {
                    crate::Error::Nvapi(ne) => ne,
                    _ => crate::NvapiError::new(
                        sys::Api::NvAPI_GPU_ClientThermalTargetGetStatus,
                        Status::Error,
                    ),
                })?;
        let retained = read_u32(&rb, off) as i32;
        if retained != q8 {
            return Err(crate::NvapiError::new(
                sys::Api::NvAPI_GPU_ClientThermalTargetSetStatus,
                Status::Error,
            ));
        }
        Ok(())
    }

    /// Admin-free pstate lock via `NvAPI_GPU_SetPerfLevel` (0x75dd3e6a,
    /// escape 0x7000040). 2026-08-26 correction — NOT the NVCP power-mode
    /// dropdown: `level` is an INDEX into the GPU's actual available
    /// P-State list (see `pstate_levels` / get-pstate-native), not a fixed
    /// enum — on the 4060 Laptop (P3/P4/P5/P8+P0) the measured mapping is
    /// 0=P8, 1=P5, 2=P4, 3=P3, 4=P0, but other GPUs expose a different
    /// P-State set. No release argument exists (RM accepts only valid
    /// indices; -1/16 and every other value return NVAPI_ERROR), the lock
    /// survives reset-force-pstate / reset-pstate-native /
    /// EnableDynamicPstates(0) / SetPowerMizerInfo, and only a driver
    /// reload/reboot clears it. Re-locking another index re-targets.
    pub fn set_pstate_lock(&self, level: u32) -> crate::NvapiResult<()> {
        trace!("gpu.set_pstate_lock({level})");
        unsafe { nvcall!(NvAPI_GPU_SetPerfLevel(self.0, level)) }
    }

    /// NVCP "电源模式" GET — reads the current PowerMizer mode via
    /// `NvAPI_GPU_GetPowerMizerInfo` (0x76bfa16b, RE'd R610.74: 4-arg).
    /// `powerSource` 1|2 (AC/DC selector), queryType fixed 3. Returns the
    /// public mode ∈ {6,7} (6=first mode, 7=second — the Adaptive/Prefer-Max
    /// pair the SET validates).
    pub fn power_mizer_info(&self, power_source: u32) -> crate::NvapiResult<u32> {
        trace!("gpu.power_mizer_info({power_source})");
        let mut data: u32 = 0;
        let st =
            unsafe { sys::api::NvAPI_GPU_GetPowerMizerInfo(self.0, power_source, 3, &mut data) };
        crate::status_result(sys::Api::NvAPI_GPU_GetPowerMizerInfo, st)?;
        Ok(data)
    }

    /// NVCP "电源模式" SET — `NvAPI_GPU_SetPowerMizerInfo` (0x50016c78,
    /// RE'd R610.74: 4-arg by-value). `mode` must be 6 or 7 (the only two
    /// valid public values, same pair the GET reports).
    pub fn set_power_mizer(&self, power_source: u32, mode: u32) -> crate::NvapiResult<()> {
        trace!("gpu.set_power_mizer({power_source}, {mode})");
        unsafe { nvcall!(NvAPI_GPU_SetPowerMizerInfo(self.0, power_source, 3, mode)) }
    }

    /// PCF platform dynamic-boost status — `NvAPI_PCF_DynamicBoostGetStatus`
    /// (0xc80068a1, RE'd R610.74: single `*mut bool` out, no GPU handle).
    /// Reads the PCF controller table (`rec[0]==1 && rec[+60]!=2 &&
    /// rec[+61]!=2`); NOT the effective PPAB enable readback — live-probed
    /// 2026-08-26: both status bytes read 2 with PPAB enforcing (see
    /// examples/probe_pcf_dynamic_boost.rs).
    pub fn dynamic_boost_status(&self) -> crate::NvapiResult<bool> {
        trace!("gpu.dynamic_boost_status()");
        // The PCF table requires the private lifecycle init (0xAD298D3F
        // arg=1) or every PCF query returns API_NOT_INITIALIZED (live
        // observed R610.74). Best-effort — ignore failures.
        let _ = self.private_lifecycle_init();
        let mut active = crate::sys::types::BoolU32(0);
        let st = unsafe { sys::api::NvAPI_PCF_DynamicBoostGetStatus(&mut active) };
        crate::status_result(sys::Api::NvAPI_PCF_DynamicBoostGetStatus, st)?;
        Ok(active.0 != 0)
    }

    /// Direct core-voltage read — `NvAPI_GPU_GetCoreVoltage` (0x58337FA3,
    /// RE'd R610.74: `fn(selector, *value)`, escape 0x07000043). A distinct
    /// RM surface from the VoltVoltRails family.
    pub fn core_voltage_scalar(&self) -> crate::NvapiResult<u32> {
        trace!("gpu.core_voltage_scalar()");
        let mut value: u32 = 0;
        let st = unsafe { sys::api::NvAPI_GPU_GetCoreVoltage(self.0, &mut value) };
        crate::status_result(sys::Api::NvAPI_GPU_GetCoreVoltage, st)?;
        Ok(value)
    }

    /// Core-voltage control-object read — `NvAPI_GPU_GetCoreVoltageControl`
    /// (0xA91F88EB, escape 0x07000045).
    pub fn core_voltage_control(&self) -> crate::NvapiResult<u32> {
        trace!("gpu.core_voltage_control()");
        let mut value: u32 = 0;
        let st = unsafe { sys::api::NvAPI_GPU_GetCoreVoltageControl(self.0, &mut value) };
        crate::status_result(sys::Api::NvAPI_GPU_GetCoreVoltageControl, st)?;
        Ok(value)
    }

    /// Core-voltage control SET — `NvAPI_GPU_SetCoreVoltageControl`
    /// (0xDC2BD4A6, escape 0x07000044, `fn(selector, value)`).
    /// Elevation-gated (-104 without admin).
    pub fn set_core_voltage_control(&self, value: u32) -> crate::NvapiResult<()> {
        trace!("gpu.set_core_voltage_control({value})");
        unsafe { nvcall!(NvAPI_GPU_SetCoreVoltageControl(self.0, value)) }
    }

    /// PMGR voltage-request arbiter GET — `NvAPI_GPU_GetPMGRVoltage
    /// RequestArbiterValues` (0x717648FD, escape 0x0700019F get-flag 0,
    /// v2 struct magic 0x20030). Returns the 11 raw arbiter dwords.
    /// Distinct RM surface from both VoltVoltRails (0x07000191) and the
    /// ClientVoltRails percent family.
    pub fn pmgr_voltage_arbiter(&self) -> crate::NvapiResult<[u32; 11]> {
        trace!("gpu.pmgr_voltage_arbiter()");
        use crate::sys::nvapi::VersionedStructField;
        use power::undocumented::{
            NV_PMGR_VOLTAGE_ARBITER_VALUES, NV_PMGR_VOLTAGE_ARBITER_VALUES_V1,
        };
        let mut values = unsafe { std::mem::zeroed::<NV_PMGR_VOLTAGE_ARBITER_VALUES>() };
        *values.nvapi_version_mut() = NvVersion::with_version(0x20030);
        let st =
            unsafe { sys::api::NvAPI_GPU_GetPMGRVoltageRequestArbiterValues(self.0, &mut values) };
        match crate::status_result(sys::Api::NvAPI_GPU_GetPMGRVoltageRequestArbiterValues, st) {
            Ok(()) => Ok(values.values),
            Err(e) if e.status == Status::IncompatibleStructVersion => {
                trace!("pmgr_voltage_arbiter: V2 0x20030 rejected (-9); retrying V1 0x10024");
                let mut v1 = unsafe { std::mem::zeroed::<NV_PMGR_VOLTAGE_ARBITER_VALUES_V1>() };
                *v1.nvapi_version_mut() = NvVersion::with_version(0x10024);
                let st = unsafe {
                    sys::api::NvAPI_GPU_GetPMGRVoltageRequestArbiterValues(
                        self.0,
                        (&mut v1 as *mut NV_PMGR_VOLTAGE_ARBITER_VALUES_V1)
                            .cast::<NV_PMGR_VOLTAGE_ARBITER_VALUES>(),
                    )
                };
                crate::status_result(sys::Api::NvAPI_GPU_GetPMGRVoltageRequestArbiterValues, st)?;
                let mut out = [0u32; 11];
                out[..8].copy_from_slice(&v1.values);
                Ok(out)
            }
            Err(e) => Err(e),
        }
    }

    /// PMGR voltage-request arbiter SET — `NvAPI_GPU_SetPMGRVoltage
    /// RequestArbiterValues` (0x9C4BB8D0, escape 0x0700019F set-flag 1).
    /// Elevation-gated (-104). Prefer the GET→patch→SET RMW pattern.
    pub fn set_pmgr_voltage_arbiter(&self, values: &[u32; 11]) -> crate::NvapiResult<()> {
        trace!("gpu.set_pmgr_voltage_arbiter({:?})", &values[..3]);
        use crate::sys::nvapi::VersionedStructField;
        use power::undocumented::{
            NV_PMGR_VOLTAGE_ARBITER_VALUES, NV_PMGR_VOLTAGE_ARBITER_VALUES_V1,
        };
        let mut buf = unsafe { std::mem::zeroed::<NV_PMGR_VOLTAGE_ARBITER_VALUES>() };
        *buf.nvapi_version_mut() = NvVersion::with_version(0x20030);
        buf.values = *values;
        let st = unsafe {
            sys::api::NvAPI_GPU_SetPMGRVoltageRequestArbiterValues(self.0, &buf as *const _)
        };
        match crate::status_result(sys::Api::NvAPI_GPU_SetPMGRVoltageRequestArbiterValues, st) {
            Ok(()) => Ok(()),
            Err(e)
                if e.status == Status::IncompatibleStructVersion
                    && values[8..].iter().all(|&v| v == 0) =>
            {
                trace!("set_pmgr_voltage_arbiter: V2 rejected (-9); retrying V1 0x10024");
                let mut v1 = unsafe { std::mem::zeroed::<NV_PMGR_VOLTAGE_ARBITER_VALUES_V1>() };
                *v1.nvapi_version_mut() = NvVersion::with_version(0x10024);
                v1.values.copy_from_slice(&values[..8]);
                let st = unsafe {
                    sys::api::NvAPI_GPU_SetPMGRVoltageRequestArbiterValues(
                        self.0,
                        (&v1 as *const NV_PMGR_VOLTAGE_ARBITER_VALUES_V1)
                            .cast::<NV_PMGR_VOLTAGE_ARBITER_VALUES>(),
                    )
                };
                crate::status_result(sys::Api::NvAPI_GPU_SetPMGRVoltageRequestArbiterValues, st)
            }
            Err(e) => Err(e),
        }
    }

    /// Read the NVCP power-mode (均衡/高性能 = Balanced/Max) capability:
    /// `(mode_mask, max_mode_idx)`. The feature exists only when
    /// `max_mode_idx == 1` (0xFFFF on unsupported GPUs, e.g. 4060L).
    pub fn power_modes_capability(&self) -> crate::NvapiResult<(u16, u16)> {
        trace!("gpu.power_modes_capability()");
        let mut info =
            unsafe { std::mem::zeroed::<power::undocumented::NV_GPU_CLIENT_POWER_MODES_INFO>() };
        use crate::sys::nvapi::VersionedStructField;
        *info.nvapi_version_mut() =
            NvVersion::with_struct::<power::undocumented::NV_GPU_CLIENT_POWER_MODES_INFO>(1);
        let st = unsafe { sys::api::NvAPI_GPU_ClientPowerModesGetInfo(self.0, &mut info) };
        crate::status_result(sys::Api::NvAPI_GPU_ClientPowerModesGetInfo, st)?;
        Ok((info.mode_mask, info.max_mode_idx))
    }

    /// Read the active NVCP power mode (`Balanced`/`Max`).
    pub fn power_mode(&self) -> crate::NvapiResult<&'static str> {
        trace!("gpu.power_mode()");
        let control = self.power_modes_primed_control()?;
        Ok(if control.active_mode_idx == 1 {
            "Max"
        } else {
            "Balanced"
        })
    }

    /// Set the NVCP power mode (均衡/高性能). Implements the App's
    /// instruction-verified GET-prime RMW protocol: GetInfo → seed
    /// CONTROL+0x04 → GetControl → write ONLY the u16 mode → SetControl.
    pub fn set_power_mode(&self, max: bool) -> crate::NvapiResult<()> {
        trace!("gpu.set_power_mode(max={max})");
        let mut control = self.power_modes_primed_control()?;
        control.active_mode_idx = max as u16;
        unsafe { nvcall!(NvAPI_GPU_ClientPowerModesSetControl(self.0, &control)) }
    }

    /// GET-prime helper shared by read/write: seeds CONTROL+0x04 from
    /// INFO+0x04 (required in BOTH paths per the UXDriver RE), then
    /// GetControl so every untouched byte passes through as the driver
    /// returned it.
    fn power_modes_primed_control(
        &self,
    ) -> crate::NvapiResult<power::undocumented::NV_GPU_CLIENT_POWER_MODES_CONTROL> {
        let mut info =
            unsafe { std::mem::zeroed::<power::undocumented::NV_GPU_CLIENT_POWER_MODES_INFO>() };
        let mut control =
            unsafe { std::mem::zeroed::<power::undocumented::NV_GPU_CLIENT_POWER_MODES_CONTROL>() };
        use crate::sys::nvapi::VersionedStructField;
        *info.nvapi_version_mut() =
            NvVersion::with_struct::<power::undocumented::NV_GPU_CLIENT_POWER_MODES_INFO>(1);
        *control.nvapi_version_mut() =
            NvVersion::with_struct::<power::undocumented::NV_GPU_CLIENT_POWER_MODES_CONTROL>(1);
        let st = unsafe { sys::api::NvAPI_GPU_ClientPowerModesGetInfo(self.0, &mut info) };
        crate::status_result(sys::Api::NvAPI_GPU_ClientPowerModesGetInfo, st)?;
        control.seed = info.seed;
        let st = unsafe { sys::api::NvAPI_GPU_ClientPowerModesGetControl(self.0, &mut control) };
        crate::status_result(sys::Api::NvAPI_GPU_ClientPowerModesGetControl, st)?;
        Ok(control)
    }

    /// Fake the GPU thermal sensor reading so the driver's thermal policy
    /// (boost/throttle) reacts to a synthetic temperature. Requires VBIOS
    /// "Secured Overrides" table with `<Temp faking allowed>` enabled;
    /// otherwise returns `NotSupported` (observed on Ada mobile).
    /// RE'd from ref tool 2 + ThermSpyPremium (both use the same 4-arg
    /// signature on `NvAPI_GPU_SetExtendedThermalSimulationMode`).
    /// Falls back to the BASIC variant `NvAPI_GPU_SetThermalSimulationMode`
    /// (0x8CD42541, same 4-arg shape per R610.74 RE) when the Extended call
    /// is rejected — same function family, no separate API surface.
    pub fn set_temp_sim(&self, temperature_celsius: i32) -> crate::NvapiResult<()> {
        trace!("gpu.set_temp_sim({temperature_celsius} C)");
        let ext = unsafe {
            nvcall!(NvAPI_GPU_SetExtendedThermalSimulationMode(
                self.0,
                0, // flags
                1, // enable
                temperature_celsius,
            ))
        };
        match ext {
            Err(ref e) if matches!(e.status, Status::NotSupported | Status::NoImplementation) => unsafe {
                nvcall!(NvAPI_GPU_SetThermalSimulationMode(
                    self.0,
                    0,
                    1,
                    temperature_celsius,
                ))
            },
            result => result,
        }
    }

    /// Disable temperature simulation (restore real sensor reading).
    pub fn disable_temp_sim(&self) -> crate::NvapiResult<()> {
        trace!("gpu.disable_temp_sim()");
        let ext = unsafe {
            nvcall!(NvAPI_GPU_SetExtendedThermalSimulationMode(
                self.0, 0, // flags
                0, // disable
                0, // temperature ignored
            ))
        };
        match ext {
            Err(ref e) if matches!(e.status, Status::NotSupported | Status::NoImplementation) => unsafe {
                nvcall!(NvAPI_GPU_SetThermalSimulationMode(self.0, 0, 0, 0))
            },
            result => result,
        }
    }

    /// Read back the current temperature-simulation state. Returns
    /// `(enable, temperature_celsius)` when supported.
    pub fn temp_sim(&self) -> crate::NvapiResult<(bool, i32)> {
        trace!("gpu.temp_sim()");
        let mut flags = 0u32;
        let mut enable = 0u32;
        let mut temp = 0i32;
        unsafe {
            nvcall!(NvAPI_GPU_GetThermalSimulationMode(
                self.0,
                &mut flags,
                &mut enable,
                &mut temp,
            ))?
        };
        Ok((enable != 0, temp))
    }

    pub fn cooler_info(
        &self,
    ) -> crate::Result<BTreeMap<crate::thermal::FanCoolerId, crate::thermal::CoolerInfo>> {
        trace!("gpu.cooler_info()");

        let res = unsafe { nvcall!(NvAPI_GPU_ClientFanCoolersGetInfo@get(self.0) => raw) };

        match res {
            Err(crate::Error::Nvapi(crate::NvapiError {
                status: Status::NotSupported,
                ..
            })) => (),
            res => return res,
        }

        self.cooler_settings_()
            .map(|c| c.into_iter().map(|(i, c)| (i, c.info)).collect())
    }

    pub fn cooler_status(
        &self,
    ) -> crate::Result<BTreeMap<crate::thermal::FanCoolerId, crate::thermal::CoolerStatus>> {
        trace!("gpu.cooler_status()");

        let res = unsafe { nvcall!(NvAPI_GPU_ClientFanCoolersGetStatus@get(self.0) => raw) };

        match res {
            Err(crate::Error::Nvapi(crate::NvapiError {
                status: Status::NotSupported,
                ..
            })) => (),
            res => return res,
        }

        self.cooler_settings_()
            .map(|c| c.into_iter().map(|(i, c)| (i, c.status)).collect())
    }

    pub fn cooler_control(
        &self,
    ) -> crate::Result<BTreeMap<crate::thermal::FanCoolerId, crate::thermal::CoolerSettings>> {
        trace!("gpu.cooler_status()");

        let res = unsafe { nvcall!(NvAPI_GPU_ClientFanCoolersGetControl@get(self.0) => raw) };

        match res {
            Err(crate::Error::Nvapi(crate::NvapiError {
                status: Status::NotSupported,
                ..
            })) => (),
            res => return res,
        }

        self.cooler_settings_()
            .map(|c| c.into_iter().map(|(i, c)| (i, c.control)).collect())
    }

    /// Translate `IncompatibleStructVersion` to `NotSupported` for NDA fan-policy
    /// families whose legacy V1 stamps (R391-era and legacy Windows/Turing
    /// fallback drivers) carry a fundamentally different layout
    /// (policy-id/flag mapping) than the V2 curve-table layout nvoc expects —
    /// no faithful downgrade is possible, so the call is genuinely unsupported
    /// on those drivers.
    fn map_legacy_struct_version<T>(result: crate::NvapiResult<T>) -> crate::NvapiResult<T> {
        match result {
            Ok(v) => Ok(v),
            Err(ne) if ne.status == crate::Status::IncompatibleStructVersion => {
                Err(crate::NvapiError::new(ne.nvid, crate::Status::NotSupported))
            }
            Err(e) => Err(e),
        }
    }

    /// Read the fan-policy capabilities block (`ClientFanPoliciesGetInfo` NDA
    /// 0x52B76D12). Modern drivers fill the V2 block (magic `0x2004C`, 76B —
    /// size/magic corroborated by EVGA Precision X1; fields beyond the
    /// version dword opaque, returned raw). Older drivers (R391-era and legacy
    /// Windows/Turing fallback paths) may reject the V2 stamp and accept the
    /// V1 block (magic `0x1003C`, 60B) — the "which fan policies exist /
    /// which is active" query — which is faithfully decoded into `entries`.
    /// Unlike the curve GetControl/SetControl family there is no semantic
    /// loss: this call never carries curve points in either layout.
    pub fn fan_policy_info(&self) -> crate::NvapiResult<FanPolicyInfo> {
        trace!("gpu.fan_policy_info()");

        let v2 = unsafe {
            nvcall!(NvAPI_GPU_ClientFanPoliciesGetInfo@get{
                cooler::undocumented::NV_GPU_CLIENT_FAN_POLICIES_INFO::new()
            }(self.0))
        };
        match v2 {
            Ok(raw) => {
                let raw_bytes = raw.data.to_vec();
                let supported = !fan_policy_v2_payload_is_empty(&raw_bytes);
                if !supported {
                    trace!(
                        "fan_policy_info: V2 0x2004C block is all-zero (fanless/SoC or EC-managed mobile GPU); degrading to unsupported"
                    );
                }
                return Ok(FanPolicyInfo {
                    stamp: cooler::undocumented::NV_GPU_CLIENT_FAN_POLICIES_INFO::MAGIC,
                    raw: raw_bytes,
                    entries: Vec::new(),
                    supported,
                    reason: (!supported).then_some(
                        "driver returned an all-zero V2 fan-policy block (fanless/SoC or EC-managed mobile GPU with no NVAPI-visible fan policy)",
                    ),
                });
            }
            Err(e) if fan_info_v2_falls_back_to_legacy(e.status) => {
                // legacy driver → retry with the V1 stamp below. Windows
                // 621.01 rejects V2 0x2004C with NOT_SUPPORTED (-104), not
                // just INCOMPATIBLE_STRUCT_VERSION (-9), while V1 works.
            }
            Err(e) => return Err(e),
        }

        let mut v1 = cooler::undocumented::NV_GPU_CLIENT_FAN_POLICIES_INFO_LEGACY_V1::new();
        let st = unsafe {
            crate::sys::api::NvAPI_GPU_ClientFanPoliciesGetInfo(
                self.0,
                ptr::from_mut(&mut v1).cast(),
            )
        };
        crate::status_result(sys::Api::NvAPI_GPU_ClientFanPoliciesGetInfo, st)?;
        Ok(decode_fan_policy_info_v1(&v1))
    }

    /// Read the GPU fan-curve table (`ClientFanPoliciesGetControl` NDA
    /// 0xE543C540, structure magic `0x200DC`). RE'd from ref tool 2
    /// `pollFanCurve`: one table snapshot holds up to 4 curve slots, each
    /// with 3 monotonic (temperature, RPM) points. Returns one `FanCurve`
    /// per slot reported by the driver's `count` byte.
    ///
    /// Point encodings (matching ref tool's dialog round-trip): temperature
    /// stored Q8.8 (`temp << 8`, read back as `(x + 128) >> 8`), RPM stored
    /// Q16-scaled (`(x * 100 + 32768) / 65536`).
    pub fn fan_curves(&self) -> crate::NvapiResult<Vec<FanCurve>> {
        self.fan_curves_detailed().map(|info| info.curves)
    }

    /// Detailed fan-curve read: curves plus explicit support/layout metadata.
    ///
    /// Ladder: 4-slot V2 `0x200DC` -> (only on -9/-3) single-slot V2
    /// `0x2004C` -> legacy V1 `0x10038` (policy-id/enable-flag table only, no
    /// curve points). 621.40-class drivers answer -104 for 0x200DC and reject
    /// 0x2004C with -9, so the small probe is skipped there and the legacy V1
    /// table is consulted directly. The legacy probe distinguishes a driver
    /// that exposes a policy-id table from a fanless/SoC GPU or EC-managed
    /// mobile GPU with no NVAPI-visible table at all; neither case is silently
    /// degraded to an unexplained empty list.
    /// Generic errors from a supported layout still propagate (primary
    /// `0x200DC` error verbatim when the small fallback fails non-absent).
    pub fn fan_curves_detailed(&self) -> crate::NvapiResult<FanCurvesInfo> {
        trace!("gpu.fan_curves_detailed()");

        let raw = unsafe {
            nvcall!(NvAPI_GPU_ClientFanPoliciesGetControl@get{
                cooler::undocumented::NV_GPU_CLIENT_FAN_POLICIES_CONTROL::new()
            }(self.0))
        };
        match raw {
            Ok(raw) => {
                let count = raw.count.min(4) as usize;
                let mut out = Vec::with_capacity(count);
                for k in 0..count {
                    let curve = &raw.curves[k];
                    let mut points = Vec::with_capacity(3);
                    for p in &curve.points[..3] {
                        points.push(FanCurvePoint {
                            temp_c: ((p.temp_q8.wrapping_add(128)) >> 8) as u16,
                            rpm: (p.rpm_q16 as u64 * 100).div_ceil(65536) as u32,
                        });
                    }
                    out.push(FanCurve {
                        index: curve.index,
                        points,
                    });
                }
                let supported = !out.is_empty();
                Ok(FanCurvesInfo {
                    curves: out,
                    supported,
                    layout: "v2_4slot",
                    reason: (!supported)
                        .then_some("driver returned an empty 0x200DC fan-curve table".to_string()),
                    legacy_flags: Vec::new(),
                })
            }
            Err(big_err)
                if matches!(
                    big_err.status,
                    crate::Status::IncompatibleStructVersion
                        | crate::Status::NotSupported
                        | crate::Status::NoImplementation
                ) =>
            {
                if !fan_curve_small_probe_allowed(big_err.status) {
                    // 621.40-class drivers reject V2 0x200DC with -104 and
                    // reject the old 0x2004C GetControl stamp with -9 before
                    // any RM call; skip that dead probe and go straight to the
                    // legacy 0x10038 table.
                    trace!(
                        "gpu.fan_curves_detailed: 0x200DC absent ({big_err}); skipping 0x2004C and probing legacy 0x10038"
                    );
                    return Ok(self.fan_curves_legacy_fallback(format!("0x200DC: {big_err}")));
                }
                match self.fan_curves_small() {
                    Ok(curves) => {
                        let supported = !curves.is_empty();
                        Ok(FanCurvesInfo {
                            curves,
                            supported,
                            layout: "v2_1slot",
                            reason: (!supported).then_some(
                                "driver returned an empty 0x2004C fan-curve table".to_string(),
                            ),
                            legacy_flags: Vec::new(),
                        })
                    }
                    Err(small_err)
                        if fan_curves_degrade_to_empty(big_err.status, small_err.status) =>
                    {
                        trace!(
                            "gpu.fan_curves_detailed: both curve tables report absent ({big_err} / {small_err}); probing legacy 0x10038 table"
                        );
                        Ok(self.fan_curves_legacy_fallback(format!(
                            "0x200DC: {big_err}; 0x2004C: {small_err}"
                        )))
                    }
                    Err(small_err) => {
                        trace!(
                            "gpu.fan_curves_detailed: 0x2004C fallback failed too ({small_err}); surfacing the primary 0x200DC error verbatim"
                        );
                        Err(big_err)
                    }
                }
            }
            Err(e) => Err(e),
        }
    }

    /// Shared absent-table fallback: probe the legacy 0x10038 policy-id table
    /// and degrade to an explained empty result on refusal.
    fn fan_curves_legacy_fallback(&self, context: String) -> FanCurvesInfo {
        match self.fan_policy_flags() {
            Ok(Some(flags)) => FanCurvesInfo {
                curves: Vec::new(),
                supported: false,
                layout: "legacy_v1",
                reason: Some(
                    "legacy 0x10038 fan-policy table exposes policy IDs only; temperature/RPM curve points are not available on this driver"
                        .to_string(),
                ),
                legacy_flags: flags,
            },
            Ok(None) => FanCurvesInfo {
                curves: Vec::new(),
                supported: false,
                layout: "none",
                reason: Some(
                    "driver reports no fan-policy table (fanless/SoC or EC-managed mobile GPU with no NVAPI-visible fan policy)"
                        .to_string(),
                ),
                legacy_flags: Vec::new(),
            },
            Err(legacy_err) => {
                // Both curve tables are absent and the legacy fan-policy
                // probe is metadata-only; a generic legacy failure (e.g.
                // fanless SoC returning an undocumented status) must still
                // degrade to the historical empty/unsupported result rather
                // than turning get-fan-curve into an error. Keep the
                // underlying driver error text in the returned reason so
                // library/Python callers retain it without the CLI ledger.
                trace!(
                    "gpu.fan_curves_detailed: legacy 0x10038 probe failed ({legacy_err}); reporting no fan-policy table"
                );
                FanCurvesInfo {
                    curves: Vec::new(),
                    supported: false,
                    layout: "none",
                    reason: Some(format!(
                        "driver reports no fan-policy table ({context}; legacy 0x10038: {legacy_err})"
                    )),
                    legacy_flags: Vec::new(),
                }
            }
        }
    }

    /// Decode one (index, 3-point) curve slot into the public `FanCurve`.
    fn fan_curve_from_slot(
        index: u8,
        points: &[cooler::undocumented::NV_GPU_CLIENT_FAN_POLICIES_POINT_V1],
    ) -> FanCurve {
        let mut decoded = Vec::with_capacity(3);
        for p in points {
            decoded.push(FanCurvePoint {
                temp_c: ((p.temp_q8.wrapping_add(128)) >> 8) as u16,
                rpm: (p.rpm_q16 as u64 * 100).div_ceil(65536) as u32,
            });
        }
        FanCurve {
            index,
            points: decoded,
        }
    }

    /// The small single-curve table (magic `0x2004C`, 76B) — a curve surface
    /// exposed by R465-era drivers for `ClientFanPoliciesGetControl` when the
    /// 4-slot layout is rejected. Older drivers and legacy Windows/Turing
    /// fallback paths use the 56B `0x10038` flag block instead, which carries
    /// no points (see [`Self::fan_policy_flags`]). The driver fills slot 0 only.
    fn fan_curves_small(&self) -> crate::NvapiResult<Vec<FanCurve>> {
        let mut small = cooler::undocumented::NV_GPU_CLIENT_FAN_POLICIES_CONTROL_SMALL_V2::new();
        let status = unsafe {
            sys::api::NvAPI_GPU_ClientFanPoliciesGetControl(
                self.0,
                &mut small as *mut _
                    as *mut cooler::undocumented::NV_GPU_CLIENT_FAN_POLICIES_CONTROL,
            )
        };
        crate::status_result(sys::Api::NvAPI_GPU_ClientFanPoliciesGetControl, status)?;
        let count = (small.count as usize).min(1);
        let mut out = Vec::with_capacity(count);
        if count == 1 {
            let curve = &small.curve;
            out.push(Self::fan_curve_from_slot(
                curve.index,
                &curve.points.data[..3],
            ));
        }
        Ok(out)
    }

    /// Set one fan-curve slot (`ClientFanPoliciesSetControl` NDA 0xC181947A,
    /// structure magic `0x200DC`). RE'd from ref tool 2's `setFanCurve`: mirror
    /// the RMW protocol — GET the current table, overwrite the `index` slot's
    /// three (temperature, RPM) points, SET the whole table back. This leaves
    /// the driver-owned reserved lane untouched.
    ///
    /// The driver's Set handler enforces **strict monotonicity** on all three
    /// dword lanes (temperature must increase across points, RPM must
    /// increase, reserved must increase) — pass an increasing curve or you
    /// get `NvapiError(-5)`. Curves are typically only settable on desktop
    /// boards (mobile laptops drive their fans through the EC, not NVAPI).
    pub fn set_fan_curve(&self, curve: &FanCurve) -> crate::NvapiResult<()> {
        trace!("gpu.set_fan_curve({:?})", curve);
        if curve.points.len() > 3 {
            return Err(crate::NvapiError::new(
                sys::Api::NvAPI_GPU_ClientFanPoliciesSetControl,
                sys::Status::InvalidArgument,
            ));
        }

        let r = unsafe {
            nvcall!(NvAPI_GPU_ClientFanPoliciesGetControl@get{
                cooler::undocumented::NV_GPU_CLIENT_FAN_POLICIES_CONTROL::new()
            }(self.0))
        };
        match r {
            Ok(mut raw) => {
                if curve.index >= 4 {
                    return Err(crate::NvapiError::new(
                        sys::Api::NvAPI_GPU_ClientFanPoliciesSetControl,
                        sys::Status::InvalidArgument,
                    ));
                }
                let slot = &mut raw.curves[curve.index as usize];
                slot.index = curve.index;
                for (i, p) in curve.points.iter().enumerate() {
                    slot.points[i].temp_q8 = (p.temp_c as u32) << 8;
                    slot.points[i].rpm_q16 = p.rpm * 65536 / 100;
                }
                unsafe { nvcall!(NvAPI_GPU_ClientFanPoliciesSetControl(self.0, &raw)) }
            }
            // R465-era: the small table (0x2004C) is the only writable curve
            // surface (single slot). On fallback failure the PRIMARY
            // 0x200DC error surfaces verbatim — never remapped, never swallowed.
            Err(big_err)
                if big_err.status == crate::Status::IncompatibleStructVersion
                    || big_err.status == crate::Status::NotSupported =>
            {
                if let Err(small_err) = self.set_fan_curve_small(curve) {
                    trace!(
                        "gpu.set_fan_curve: 0x2004C fallback failed too ({small_err}); surfacing the primary 0x200DC error verbatim"
                    );
                    return Err(big_err);
                }
                Ok(())
            }
            Err(e) => Err(e),
        }
    }

    /// RMW one curve through the small single-slot table (magic `0x2004C`):
    /// GET the driver-filled slot, require it to be the requested index, patch
    /// the points, SET back. The driver-owned reserved lane stays untouched.
    fn set_fan_curve_small(&self, curve: &FanCurve) -> crate::NvapiResult<()> {
        let mut small = cooler::undocumented::NV_GPU_CLIENT_FAN_POLICIES_CONTROL_SMALL_V2::new();
        let status = unsafe {
            sys::api::NvAPI_GPU_ClientFanPoliciesGetControl(
                self.0,
                &mut small as *mut _
                    as *mut cooler::undocumented::NV_GPU_CLIENT_FAN_POLICIES_CONTROL,
            )
        };
        crate::status_result(sys::Api::NvAPI_GPU_ClientFanPoliciesGetControl, status)?;
        if small.count == 0 || curve.index != small.curve.index {
            // The small table exposes exactly the driver's slot; other slots
            // have no addressable surface on this driver generation.
            return Err(crate::NvapiError::new(
                sys::Api::NvAPI_GPU_ClientFanPoliciesSetControl,
                sys::Status::NotSupported,
            ));
        }
        for (i, p) in curve.points.iter().enumerate() {
            small.curve.points.data[i].temp_q8 = (p.temp_c as u32) << 8;
            small.curve.points.data[i].rpm_q16 = p.rpm * 65536 / 100;
        }
        let status = unsafe {
            sys::api::NvAPI_GPU_ClientFanPoliciesSetControl(
                self.0,
                &small as *const _
                    as *const cooler::undocumented::NV_GPU_CLIENT_FAN_POLICIES_CONTROL,
            )
        };
        crate::status_result(sys::Api::NvAPI_GPU_ClientFanPoliciesSetControl, status)
    }

    /// Read the legacy per-fan-policy enable-flag table
    /// (`ClientFanPoliciesGetControl` NDA 0xE543C540, structure magic
    /// `0x10038`). The only fan-policy control surface some pre-R538 boards
    /// serve — on the R465 reference card (GTX 1650 SUPER) the handler's
    /// internal policy state (`v13 == 2`) rejects the 0x200DC and 0x2004C
    /// stamps outright, leaving V1 as the sole writable surface there.
    /// The driver refreshes its internal table via GetInfo when the caller
    /// sends count = 0, then fills the per-slot policy ids. GET does NOT
    /// echo the flag bytes (ids only) — flags are write-only here.
    /// Returns `Ok(None)` when the driver reports no policies.
    pub fn fan_policy_flags(&self) -> crate::NvapiResult<Option<Vec<FanPolicyFlag>>> {
        trace!("gpu.fan_policy_flags()");
        let mut raw = cooler::undocumented::NV_GPU_CLIENT_FAN_POLICIES_CONTROL_LEGACY_V1::new();
        let status = unsafe {
            sys::api::NvAPI_GPU_ClientFanPoliciesGetControl(
                self.0,
                &mut raw as *mut _ as *mut cooler::undocumented::NV_GPU_CLIENT_FAN_POLICIES_CONTROL,
            )
        };
        crate::status_result(sys::Api::NvAPI_GPU_ClientFanPoliciesGetControl, status)?;
        let count = (raw.count as usize).min(4);
        let mut out = Vec::with_capacity(count);
        for slot in &raw.slots.data[..count] {
            out.push(FanPolicyFlag {
                policy_id: slot.policy_id,
                enabled: slot.flag & 1 != 0,
            });
        }
        Ok((count > 0).then_some(out))
    }

    /// Write the legacy per-fan-policy enable flags
    /// (`ClientFanPoliciesSetControl` NDA 0xC181947A, structure magic
    /// `0x10038`). The driver resolves each `policy_id` against its internal
    /// table (unknown id → InvalidArgument) and consumes the flag's bit 0
    /// per policy, building the selected-policy mask. NOTE: this is an
    /// enable-flag write, not a fan-curve write — curve points have no V1
    /// surface (see [`Self::fan_policy_flags`]).
    pub fn set_fan_policy_flags(&self, flags: &[FanPolicyFlag]) -> crate::NvapiResult<()> {
        trace!("gpu.set_fan_policy_flags({:?})", flags);
        if flags.is_empty() || flags.len() > 4 {
            return Err(crate::NvapiError::new(
                sys::Api::NvAPI_GPU_ClientFanPoliciesSetControl,
                sys::Status::InvalidArgument,
            ));
        }
        let mut raw = cooler::undocumented::NV_GPU_CLIENT_FAN_POLICIES_CONTROL_LEGACY_V1::new();
        raw.count = flags.len() as u8;
        for (slot, f) in raw.slots.data.iter_mut().zip(flags) {
            slot.policy_id = f.policy_id;
            slot.flag = f.enabled as u8;
        }
        let status = unsafe {
            sys::api::NvAPI_GPU_ClientFanPoliciesSetControl(
                self.0,
                &raw as *const _ as *const cooler::undocumented::NV_GPU_CLIENT_FAN_POLICIES_CONTROL,
            )
        };
        crate::status_result(sys::Api::NvAPI_GPU_ClientFanPoliciesSetControl, status)
    }

    /// Reset one fan-curve slot to factory (`FanPolicySetControl` NDA
    /// 0x2B2A2A45, structure magic `0x214AC`). RE'd byte-exact from ref tool 2
    /// `GPUHandle::resetFanCurve` and cross-checked against the impl.dll
    /// handler: GET the full 0x14AC policy block, write `1 << curve_index`
    /// into the reset bitmask at +0x04, set flag bit0 at +0x08, SET back.
    ///
    /// This is ref tool 2's NVAPI fan reset — NOT the public
    /// `RestoreCoolerSettings`, which the driver rejects with
    /// NOT_SUPPORTED(-104) on GPUs whose user-mode cooler table isn't
    /// exposed (observed on desktop RTX 3060/2070; NVML's
    /// SetDefaultFanSpeed_v2 uses a separate RM arbiter channel and works
    /// there). `curve_index` is the slot to reset (0..=3; ref tool 2's reset
    /// button uses 0).
    pub fn reset_fan_curve(&self, curve_index: u32) -> crate::NvapiResult<()> {
        trace!("gpu.reset_fan_curve({})", curve_index);
        if curve_index >= 4 {
            return Err(crate::NvapiError::new(
                sys::Api::NvAPI_GPU_FanPolicySetControl,
                sys::Status::InvalidArgument,
            ));
        }
        use cooler::undocumented::{
            NV_GPU_FAN_POLICY_CONTROL_MAGIC, NV_GPU_FAN_POLICY_CONTROL_SIZE,
            NV_GPU_FAN_POLICY_OFF_FLAGS, NV_GPU_FAN_POLICY_OFF_RESET_MASK,
        };
        let mut buf = vec![0u8; NV_GPU_FAN_POLICY_CONTROL_SIZE];
        buf[..4].copy_from_slice(&NV_GPU_FAN_POLICY_CONTROL_MAGIC.to_ne_bytes());
        let get_res = unsafe {
            nvcall!(NvAPI_GPU_FanPolicyGetControl(
                self.0,
                buf.as_mut_ptr() as *mut _
            ))
        };
        // Same legacy-struct incompatibility as the curve table — the 0x214AC
        // reset block has no V1 equivalent on R391/Fermi.
        Self::map_legacy_struct_version(get_res)?;
        // Reset bitmask at +0x04 (ref tool 2 assigns, not ORs) + apply flag
        // bit0 at +0x08 (ref tool 2 sets it unconditionally on the reset path).
        let mask = 1u32 << curve_index;
        buf[NV_GPU_FAN_POLICY_OFF_RESET_MASK..NV_GPU_FAN_POLICY_OFF_RESET_MASK + 4]
            .copy_from_slice(&mask.to_ne_bytes());
        let mut flags = [0u8; 4];
        flags.copy_from_slice(&buf[NV_GPU_FAN_POLICY_OFF_FLAGS..NV_GPU_FAN_POLICY_OFF_FLAGS + 4]);
        let flags = u32::from_ne_bytes(flags) | 1;
        buf[NV_GPU_FAN_POLICY_OFF_FLAGS..NV_GPU_FAN_POLICY_OFF_FLAGS + 4]
            .copy_from_slice(&flags.to_ne_bytes());
        unsafe {
            nvcall!(NvAPI_GPU_FanPolicySetControl(
                self.0,
                buf.as_ptr() as *const _
            ))
        }
    }

    /// Toggle fan stop / zero-RPM for a curve slot (`FanArbiterSet` NDA
    /// 0x44CD3014, versioned struct `0x10124` = the 292-byte V1). RE'd from
    /// ref tool 2's `setFanCurve`'s tail call: count=1 at +0x04, then
    /// arbiters[0] at +0x24 = {arbiter_index = curve_index, flags bit0 =
    /// FAN_STOP enable}.
    pub fn set_fan_stop(&self, curve_index: u32, enable: bool) -> crate::NvapiResult<()> {
        trace!("gpu.set_fan_stop({}, {})", curve_index, enable);
        use cooler::undocumented::{
            NV_GPU_CLIENT_FAN_ARBITER_CONTROL_V1, NV_GPU_CLIENT_FAN_ARBITERS_CONTROL,
            NV_GPU_CLIENT_FAN_ARBITERS_CONTROL_V1,
        };
        let mut ctrl = NV_GPU_CLIENT_FAN_ARBITERS_CONTROL_V1 {
            version:
                <NV_GPU_CLIENT_FAN_ARBITERS_CONTROL as sys::nvapi::StructVersion>::NVAPI_VERSION,
            count: 1,
            ..Default::default()
        };
        ctrl.arbiters[0] = NV_GPU_CLIENT_FAN_ARBITER_CONTROL_V1 {
            arbiter_index: curve_index,
            flags: if enable {
                cooler::undocumented::FanArbiterControlFlags::FAN_STOP.value()
            } else {
                cooler::undocumented::NV_FAN_ARBITER_CONTROL_FLAGS::default()
            },
        };
        unsafe { nvcall!(NvAPI_GPU_ClientFanArbitersSetControl(self.0, &ctrl)) }
    }

    /// GET the private FanCooler control buffer with the V2 0x210AC (4268 B)
    /// -> V1 0x10A2C (2604 B) stamp ladder. Echoes the requested stamp.
    fn fan_cooler_get_control_buf(&self, mask: u32) -> crate::NvapiResult<(u32, Vec<u8>)> {
        use crate::sys::api::NvAPI_GPU_FanCoolerGetControl;
        use cooler::undocumented::{
            NV_GPU_FAN_COOLER_CONTROL_MAGIC, NV_GPU_FAN_COOLER_CONTROL_SIZE,
            NV_GPU_FAN_COOLER_CONTROL_V1_MAGIC, NV_GPU_FAN_COOLER_CONTROL_V1_SIZE,
        };
        let mut last = crate::NvapiError::new(
            sys::Api::NvAPI_GPU_FanCoolerGetControl,
            Status::IncompatibleStructVersion,
        );
        for (stamp, size) in [
            (
                NV_GPU_FAN_COOLER_CONTROL_MAGIC,
                NV_GPU_FAN_COOLER_CONTROL_SIZE,
            ),
            (
                NV_GPU_FAN_COOLER_CONTROL_V1_MAGIC,
                NV_GPU_FAN_COOLER_CONTROL_V1_SIZE,
            ),
        ] {
            let mut buf = vec![0u8; size];
            buf[0..4].copy_from_slice(&stamp.to_ne_bytes());
            buf[4..8].copy_from_slice(&mask.to_ne_bytes());
            let st = unsafe { NvAPI_GPU_FanCoolerGetControl(self.0, buf.as_mut_ptr().cast()) };
            match crate::status_result(sys::Api::NvAPI_GPU_FanCoolerGetControl, st) {
                Ok(()) => {
                    if read_u32(&buf, 0) == stamp {
                        return Ok((stamp, buf));
                    }
                    last = crate::NvapiError::new(
                        sys::Api::NvAPI_GPU_FanCoolerGetControl,
                        Status::IncompatibleStructVersion,
                    );
                }
                Err(e) if e.status == Status::IncompatibleStructVersion => {
                    last = e;
                    trace!("fan_cooler_get_control_buf: stamp {stamp:#x} rejected (-9)");
                }
                Err(e) => return Err(e),
            }
        }
        Err(last)
    }

    /// GET the private FanCooler status buffer with the V2 0x210A8 (4264 B)
    /// -> V1 0x108A8 (2216 B) stamp ladder.
    fn fan_cooler_get_status_buf(&self, mask: u32) -> crate::NvapiResult<(u32, Vec<u8>)> {
        use crate::sys::api::NvAPI_GPU_FanCoolerGetStatus;
        use cooler::undocumented::{
            NV_GPU_FAN_COOLER_STATUS_MAGIC, NV_GPU_FAN_COOLER_STATUS_SIZE,
            NV_GPU_FAN_COOLER_STATUS_V1_MAGIC, NV_GPU_FAN_COOLER_STATUS_V1_SIZE,
        };
        let mut last = crate::NvapiError::new(
            sys::Api::NvAPI_GPU_FanCoolerGetStatus,
            Status::IncompatibleStructVersion,
        );
        for (stamp, size) in [
            (
                NV_GPU_FAN_COOLER_STATUS_MAGIC,
                NV_GPU_FAN_COOLER_STATUS_SIZE,
            ),
            (
                NV_GPU_FAN_COOLER_STATUS_V1_MAGIC,
                NV_GPU_FAN_COOLER_STATUS_V1_SIZE,
            ),
        ] {
            let mut buf = vec![0u8; size];
            buf[0..4].copy_from_slice(&stamp.to_ne_bytes());
            buf[4..8].copy_from_slice(&mask.to_ne_bytes());
            let st = unsafe { NvAPI_GPU_FanCoolerGetStatus(self.0, buf.as_mut_ptr().cast()) };
            match crate::status_result(sys::Api::NvAPI_GPU_FanCoolerGetStatus, st) {
                Ok(()) => {
                    if read_u32(&buf, 0) == stamp {
                        return Ok((stamp, buf));
                    }
                    last = crate::NvapiError::new(
                        sys::Api::NvAPI_GPU_FanCoolerGetStatus,
                        Status::IncompatibleStructVersion,
                    );
                }
                Err(e) if e.status == Status::IncompatibleStructVersion => {
                    last = e;
                    trace!("fan_cooler_get_status_buf: stamp {stamp:#x} rejected (-9)");
                }
                Err(e) => return Err(e),
            }
        }
        Err(last)
    }

    /// Query per-cooler info via the private FanCoolerGetInfo (NDA 0x65CE5BFC,
    /// struct magic 0x108A8 — driver-verified on 391.35–610.88; the historic
    /// 0x10888 here was stale). Returns one entry per cooler with its type
    /// (0=active, 1=pwm, 2=pwm-tach) and min/max RPM range. RE'd from
    /// ref tool 2's `setFanSim` — this is the private path, richer than the
    /// public `GetCoolerSettings` (which only returns level/defaultPolicy).
    pub fn cooler_info_private(&self) -> crate::NvapiResult<Vec<PrivateCoolerInfo>> {
        trace!("gpu.cooler_info_private()");
        use crate::sys::api::NvAPI_GPU_FanCoolerGetInfo;
        use cooler::undocumented::{NV_GPU_FAN_COOLER_INFO_MAGIC, NV_GPU_FAN_COOLER_INFO_SIZE};
        let mut info = vec![0u8; NV_GPU_FAN_COOLER_INFO_SIZE];
        info[..4].copy_from_slice(&NV_GPU_FAN_COOLER_INFO_MAGIC.to_ne_bytes());
        let st = unsafe { NvAPI_GPU_FanCoolerGetInfo(self.0, info.as_mut_ptr().cast()) };
        crate::status_result(sys::Api::NvAPI_GPU_FanCoolerGetInfo, st)?;
        if read_u32(&info, 0) != NV_GPU_FAN_COOLER_INFO_MAGIC {
            return Err(crate::NvapiError::new(
                sys::Api::NvAPI_GPU_FanCoolerGetInfo,
                Status::IncompatibleStructVersion,
            ));
        }
        // info+0x04 is a 32-bit presence MASK, not a count (ref tool 2
        // pollFanSpeed iterates set bits — a 2-fan GPU can report 3 bits).
        let mask = read_u32(&info, 0x04);
        // Fanless -104 phase (F-06): a zero presence mask means no coolers;
        // return empty BEFORE touching GetControl/GetStatus (which return
        // -104 NOT_SUPPORTED on fanless GB10).
        if mask == 0 {
            return Ok(Vec::new());
        }

        // Control struct: type + min/max per cooler. V2 0x210AC -> V1 0x10A2C.
        let (_ctrl_stamp, ctrl) = match self.fan_cooler_get_control_buf(mask) {
            Ok(v) => v,
            Err(e)
                if matches!(
                    e.status,
                    Status::Error | Status::NotSupported | Status::NoImplementation
                ) =>
            {
                return Ok(Vec::new());
            }
            Err(e) => return Err(e),
        };
        // Status struct: current speed + fan level + PWM duty per cooler. V2 -> V1.
        let (st_stamp, status) = self.fan_cooler_get_status_buf(mask)?;
        Ok(parse_private_cooler_info(mask, &ctrl, &status, st_stamp))
    }

    /// Set fan speed by RPM via the private FanCoolerSetControl (NDA
    /// 0xEB44E8AA, struct 0x210AC). RE'd byte-exact from ref tool 2
    /// `GPUHandle::setFanSim`: GET the control snapshot, patch the target
    /// cooler's enable + level per its cooler type, SET back.
    ///
    /// `cooler_index` picks the cooler (0-based); `None` targets EVERY
    /// cooler present in the info mask (single RMW round-trip). `rpm` is the
    /// target RPM; pass `None` to disable simulation (clear the enable bit →
    /// return to driver/auto control). The input is clamped into the cooler's
    /// `[min_rpm, max_rpm]` physical range (queried from the control
    /// struct) and linearly mapped onto the 0..65536 level scale
    /// (`level = rpm / max × 65536`) — for every cooler type. Returns one
    /// entry per targeted cooler.
    pub fn set_fan_rpm(
        &self,
        cooler_index: Option<u32>,
        rpm: Option<u32>,
    ) -> crate::NvapiResult<Vec<SetFanRpmResult>> {
        trace!("gpu.set_fan_rpm({:?}, {:?})", cooler_index, rpm);
        self.fan_cooler_rmw(
            cooler_index,
            |slot| {
                let Some(target) = rpm else {
                    return Ok(None);
                };
                // min/max from the control struct are the cooler's PHYSICAL
                // RPM range (2070 live-verified: fan0 max = 3300 = full
                // speed). The level register is a 0..65536 scale where
                // 65536 = 100% = max RPM, so the conversion is a direct
                // linear map: raw = rpm / max × 65536. (The relative
                // interpolation ((v-min)<<16)/(max-min) double-converts —
                // it first normalizes into the min..max span and then the
                // driver scales again.)
                // Guard: clamp the input into [min, max] (u64 math, no
                // overflow). The 0..65536 level scale applies to ALL cooler
                // types — 2070 live test showed the pwm-tach (type 2) raw
                // RPM write lands at rpm/65536 ≈ 5% at full speed.
                if slot.max_rpm == 0 {
                    // No range reported: reject rather than divide by 0.
                    return Err(crate::NvapiError::new(
                        sys::Api::NvAPI_GPU_FanCoolerSetControl,
                        sys::Status::InvalidArgument,
                    ));
                }
                let v = if slot.min_rpm <= slot.max_rpm {
                    target.clamp(slot.min_rpm, slot.max_rpm)
                } else {
                    target
                };
                Ok(Some((((v as u64) << 16) / (slot.max_rpm as u64)) as u32))
            },
            |slot, _| SetFanRpmResult {
                cooler_index: slot.index,
                cooler_type: slot.cooler_type,
                min_rpm: slot.min_rpm,
                max_rpm: slot.max_rpm,
                applied_rpm: rpm,
            },
        )
    }

    /// Set fan duty by PERCENT through the same private fan-simulation
    /// surface as [`Self::set_fan_rpm`] (NDA 0xEB44E8AA family). The level
    /// register is an ABSOLUTE 0..65536 duty scale (65536 = 100% = max RPM,
    /// live-verified), so a percentage maps linearly with no min/max
    /// knowledge: `level = percent × 65536 / 100`.
    ///
    /// This is the percent fallback pin for drivers where the
    /// ClientFanCoolers control-block SET (`set_cooler`) is rejected but the
    /// simulation surface lives — 472.12 live: the percent path's
    /// `--fan all` count=2 names a phantom Cooler2 and the whole SET returns
    /// generic -1, while a count matching the presence mask succeeds here.
    /// `percent = None` disables simulation (clear the enable bit → return
    /// to driver/auto control), identical to `set_fan_rpm(None)`.
    pub fn set_fan_percent(
        &self,
        cooler_index: Option<u32>,
        percent: Option<u32>,
    ) -> crate::NvapiResult<Vec<SetFanPercentResult>> {
        trace!("gpu.set_fan_percent({:?}, {:?})", cooler_index, percent);
        if let Some(p) = percent {
            if p > 100 {
                return Err(crate::NvapiError::new(
                    sys::Api::NvAPI_GPU_FanCoolerSetControl,
                    sys::Status::InvalidArgument,
                ));
            }
        }
        self.fan_cooler_rmw(
            cooler_index,
            |_slot| Ok(percent.map(|p| (((p as u64) * 65536) / 100) as u32)),
            |slot, _| SetFanPercentResult {
                cooler_index: slot.index,
                cooler_type: slot.cooler_type,
                applied_percent: percent,
            },
        )
    }

    /// Shared RMW core of `set_fan_rpm`/`set_fan_percent` (RE'd byte-exact
    /// from ref tool 2 `GPUHandle::setFanSim`): GET info → presence mask →
    /// GET the control snapshot → per-target `patch` (returns the raw
    /// 0..65536 level, or `None` = clear the enable bit / return to auto) →
    /// SET back. `build` turns each patched slot into the caller's result
    /// row; errors abort before the SET.
    fn fan_cooler_rmw<T>(
        &self,
        cooler_index: Option<u32>,
        mut patch: impl FnMut(&FanCoolerSlot) -> crate::NvapiResult<Option<u32>>,
        mut build: impl FnMut(FanCoolerSlot, Option<u32>) -> T,
    ) -> crate::NvapiResult<Vec<T>> {
        if let Some(i) = cooler_index {
            if i >= 32 {
                return Err(crate::NvapiError::new(
                    sys::Api::NvAPI_GPU_FanCoolerSetControl,
                    sys::Status::InvalidArgument,
                ));
            }
        }
        use crate::sys::api::{NvAPI_GPU_FanCoolerGetInfo, NvAPI_GPU_FanCoolerSetControl};
        use cooler::undocumented::{
            NV_GPU_FAN_COOLER_CONTROL_MAGIC, NV_GPU_FAN_COOLER_CONTROL_V1_MAGIC,
            NV_GPU_FAN_COOLER_CONTROL_V1_SIZE, NV_GPU_FAN_COOLER_ENTRY_STRIDE,
            NV_GPU_FAN_COOLER_ENTRY0_BASE, NV_GPU_FAN_COOLER_INFO_MAGIC,
            NV_GPU_FAN_COOLER_INFO_SIZE, NV_GPU_FAN_COOLER_OFF_ENABLE, NV_GPU_FAN_COOLER_OFF_LEVEL,
            NV_GPU_FAN_COOLER_OFF_MAX_RPM, NV_GPU_FAN_COOLER_OFF_MIN_RPM,
            NV_GPU_FAN_COOLER_OFF_TYPE,
        };
        let mask = {
            let mut info = vec![0u8; NV_GPU_FAN_COOLER_INFO_SIZE];
            info[..4].copy_from_slice(&NV_GPU_FAN_COOLER_INFO_MAGIC.to_ne_bytes());
            let st = unsafe { NvAPI_GPU_FanCoolerGetInfo(self.0, info.as_mut_ptr().cast()) };
            crate::status_result(sys::Api::NvAPI_GPU_FanCoolerGetInfo, st)?;
            let mask = read_u32(&info, 0x04);
            // Guard: the requested cooler must actually exist (presence
            // mask from info, NOT a count — see pollFanSpeed).
            if let Some(i) = cooler_index {
                if mask & (1u32 << i) == 0 {
                    return Err(crate::NvapiError::new(
                        sys::Api::NvAPI_GPU_FanCoolerSetControl,
                        sys::Status::InvalidArgument,
                    ));
                }
            }
            mask
        };
        // Fanless phase: no present coolers -> nothing to target/patch.
        if mask == 0 {
            return Ok(Vec::new());
        }
        let (ctrl_stamp, mut buf) = self.fan_cooler_get_control_buf(mask)?;
        // Targets: the requested cooler, or every present cooler.
        let targets: Vec<u32> = match cooler_index {
            Some(i) => vec![i],
            None => (0..32u32).filter(|&k| mask & (1u32 << k) != 0).collect(),
        };
        let mut out = Vec::with_capacity(targets.len());
        for k in targets {
            let base = NV_GPU_FAN_COOLER_ENTRY0_BASE + k as usize * NV_GPU_FAN_COOLER_ENTRY_STRIDE;
            if base + NV_GPU_FAN_COOLER_OFF_LEVEL + 4 > buf.len() {
                return Err(crate::NvapiError::new(
                    sys::Api::NvAPI_GPU_FanCoolerSetControl,
                    sys::Status::InvalidArgument,
                ));
            }
            let slot = FanCoolerSlot {
                index: k,
                cooler_type: read_u32(&buf, base + NV_GPU_FAN_COOLER_OFF_TYPE),
                min_rpm: read_u32(&buf, base + NV_GPU_FAN_COOLER_OFF_MIN_RPM),
                max_rpm: read_u32(&buf, base + NV_GPU_FAN_COOLER_OFF_MAX_RPM),
            };
            let level = patch(&slot)?;
            // None = disable simulation: clear enable bit; Some = enable and
            // write the patched duty level.
            let en = read_u32(&buf, base + NV_GPU_FAN_COOLER_OFF_ENABLE);
            write_u32(
                &mut buf,
                base + NV_GPU_FAN_COOLER_OFF_ENABLE,
                if level.is_some() { en | 1 } else { en & !1 },
            );
            if let Some(level) = level {
                write_u32(&mut buf, base + NV_GPU_FAN_COOLER_OFF_LEVEL, level);
            }
            out.push(build(slot, level));
        }
        // SET with the same stamp the GET used; on -9 retry the V1 stamp with
        // the buffer resized to the V1 capacity.
        let res = unsafe { NvAPI_GPU_FanCoolerSetControl(self.0, buf.as_ptr().cast()) };
        match crate::status_result(sys::Api::NvAPI_GPU_FanCoolerSetControl, res) {
            Ok(()) => Ok(out),
            Err(e)
                if ctrl_stamp == NV_GPU_FAN_COOLER_CONTROL_MAGIC
                    && e.status == Status::IncompatibleStructVersion =>
            {
                let mut v1 = buf.clone();
                v1.resize(NV_GPU_FAN_COOLER_CONTROL_V1_SIZE, 0);
                v1[..4].copy_from_slice(&NV_GPU_FAN_COOLER_CONTROL_V1_MAGIC.to_ne_bytes());
                let res = unsafe { NvAPI_GPU_FanCoolerSetControl(self.0, v1.as_ptr().cast()) };
                crate::status_result(sys::Api::NvAPI_GPU_FanCoolerSetControl, res)?;
                Ok(out)
            }
            Err(e) => Err(e),
        }
    }

    pub fn getcooler_settings(
        &self,
        index: Option<u32>,
    ) -> crate::Result<Vec<crate::thermal::Cooler>> {
        trace!("gpu.getcooler_settings({:?})", index);
        use crate::sys::api::NvAPI_GPU_GetCoolerSettings;
        use cooler::undocumented::{
            NV_GPU_GETCOOLER_SETTINGS_V1_MAGIC, NV_GPU_GETCOOLER_SETTINGS_V2_MAGIC_V1,
            NV_GPU_GETCOOLER_SETTINGS_V2_MAGIC_V2, NV_GPU_GETCOOLER_SETTINGS_V3_MAGIC,
            NV_GPU_GETCOOLER_SETTINGS_V4_MAGIC, NVAPI_COOLER_TARGET_ALL,
        };
        // Accepted stamp ladder (handler 0x25e90): V4 0x40558 (1368 B) -> V3
        // 0x30508 (1288 B) -> V2 0x203C8/0x103C8 (968 B) -> V1 0x10098 (152 B).
        // Each rung validates the echoed version dword and decodes via its own
        // RawConversion; fall back only on IncompatibleStructVersion so a
        // fanless -104 returns immediately instead of mass-probing tiers.
        macro_rules! attempt {
            ($ty:ty, $stamp:expr, $is_v4:expr) => {{
                let mut raw = <$ty>::zeroed();
                raw.version = NvVersion { data: $stamp };
                let idx = index.unwrap_or(if $is_v4 {
                    0
                } else {
                    NVAPI_COOLER_TARGET_ALL.repr() as u32
                });
                let st = unsafe {
                    NvAPI_GPU_GetCoolerSettings(self.0, idx, ptr::from_mut(&mut raw).cast())
                };
                match crate::status_result(sys::Api::NvAPI_GPU_GetCoolerSettings, st) {
                    Ok(()) => {
                        if raw.version.data != $stamp {
                            Err(crate::Error::Nvapi(crate::NvapiError::new(
                                sys::Api::NvAPI_GPU_GetCoolerSettings,
                                Status::IncompatibleStructVersion,
                            )))
                        } else {
                            raw.convert_raw().map_err(crate::Error::from)
                        }
                    }
                    Err(e) => Err(crate::Error::from(e)),
                }
            }};
        }
        let mut last = crate::Error::Nvapi(crate::NvapiError::new(
            sys::Api::NvAPI_GPU_GetCoolerSettings,
            Status::IncompatibleStructVersion,
        ));
        enum Tier {
            V4,
            V3,
            V2,
            V1,
        }
        let tiers = [
            (Tier::V4, NV_GPU_GETCOOLER_SETTINGS_V4_MAGIC),
            (Tier::V3, NV_GPU_GETCOOLER_SETTINGS_V3_MAGIC),
            (Tier::V2, NV_GPU_GETCOOLER_SETTINGS_V2_MAGIC_V2),
            (Tier::V2, NV_GPU_GETCOOLER_SETTINGS_V2_MAGIC_V1),
            (Tier::V1, NV_GPU_GETCOOLER_SETTINGS_V1_MAGIC),
        ];
        for (tier, stamp) in tiers {
            let res = match tier {
                Tier::V4 => attempt!(
                    cooler::undocumented::NV_GPU_GETCOOLER_SETTINGS_V4,
                    stamp,
                    true
                ),
                Tier::V3 => attempt!(
                    cooler::undocumented::NV_GPU_GETCOOLER_SETTINGS_V3,
                    stamp,
                    false
                ),
                Tier::V2 => attempt!(
                    cooler::undocumented::NV_GPU_GETCOOLER_SETTINGS_V2,
                    stamp,
                    false
                ),
                Tier::V1 => attempt!(
                    cooler::undocumented::NV_GPU_GETCOOLER_SETTINGS_V1,
                    stamp,
                    false
                ),
            };
            match res {
                Ok(v) => return Ok(v),
                Err(e) if e.nvapi_status() == Some(Status::IncompatibleStructVersion) => {
                    trace!("getcooler_settings: stamp {stamp:#x} rejected (-9); trying older tier");
                    last = e;
                }
                Err(e) => return Err(e),
            }
        }
        Err(last)
    }

    fn cooler_settings_(
        &self,
    ) -> crate::Result<BTreeMap<crate::thermal::FanCoolerId, crate::thermal::Cooler>> {
        self.getcooler_settings(None).and_then(|c| {
            c.into_iter()
                .enumerate()
                .map(|(i, c)| {
                    (i as i32 + 1)
                        .try_into()
                        .map_err(Into::into)
                        .map(|i| (i, c))
                })
                .collect()
        })
    }

    pub fn cooler_settings(
        &self,
    ) -> crate::Result<BTreeMap<crate::thermal::FanCoolerId, crate::thermal::Cooler>> {
        match self.cooler_settings_() {
            Err(crate::Error::Nvapi(crate::NvapiError {
                status: Status::NotSupported,
                ..
            })) => (),
            res => return res,
        }

        self.cooler_info()?
            .into_iter()
            .zip(self.cooler_status()?)
            .zip(self.cooler_control()?)
            .map(|(((id, info), (ids, status)), (idc, control))| match id {
                id if id == ids && id == idc => Ok((
                    id,
                    crate::thermal::Cooler {
                        info,
                        status,
                        control,
                        unknown: 0,
                    },
                )),
                _ => Err(sys::ArgumentRangeError::new(id.repr() as _).into()),
            })
            .collect()
    }

    /// Set cooler levels through the public `NvAPI_GPU_SetCoolerLevels`
    /// surface with the accepted stamp ladder: large 0x100A4 (20 entries,
    /// 164 B) first, V1 0x1001C (3 entries, 28 B) on -9. Levels are validated
    /// to 0..=100 before raw construction.
    fn set_cooler_levels_raw(
        &self,
        index: u32,
        values: &[crate::thermal::CoolerSettings],
    ) -> crate::NvapiResult<()> {
        use crate::sys::api::NvAPI_GPU_SetCoolerLevels;
        use cooler::undocumented::{
            NV_GPU_SETCOOLER_LEVEL_LARGE_MAGIC, NV_GPU_SETCOOLER_LEVEL_LARGE_V1,
        };
        if values.iter().any(|v| v.level.is_some_and(|p| p.0 > 100)) {
            return Err(crate::NvapiError::new(
                sys::Api::NvAPI_GPU_SetCoolerLevels,
                Status::InvalidArgument,
            ));
        }
        // Large tier (0x100A4, 20 entries).
        let mut large = NV_GPU_SETCOOLER_LEVEL_LARGE_V1::zeroed();
        large.version = NvVersion {
            data: NV_GPU_SETCOOLER_LEVEL_LARGE_MAGIC,
        };
        for (entry, level) in large.cooler.iter_mut().zip(values) {
            entry.currentLevel = level.level.unwrap_or_default().0;
            entry.currentPolicy = level.policy.value();
        }
        let st = unsafe { NvAPI_GPU_SetCoolerLevels(self.0, index, ptr::from_ref(&large).cast()) };
        match crate::status_result(sys::Api::NvAPI_GPU_SetCoolerLevels, st) {
            Ok(()) => return Ok(()),
            Err(e) if e.status == Status::IncompatibleStructVersion => {
                trace!("set_cooler_levels: large stamp 0x100A4 rejected (-9); trying V1 0x1001C");
            }
            Err(e) => return Err(e),
        }
        // V1 fallback (0x1001C, 3 entries).
        let mut v1 = cooler::undocumented::NV_GPU_SETCOOLER_LEVEL::default();
        for (entry, level) in v1.cooler.iter_mut().zip(values) {
            entry.currentLevel = level.level.unwrap_or_default().0;
            entry.currentPolicy = level.policy.value();
        }
        let st = unsafe { NvAPI_GPU_SetCoolerLevels(self.0, index, ptr::from_ref(&v1).cast()) };
        crate::status_result(sys::Api::NvAPI_GPU_SetCoolerLevels, st)
    }

    #[deprecated]
    pub fn set_cooler_levels<I: IntoIterator<Item = crate::thermal::CoolerSettings>>(
        &self,
        index: Option<u32>,
        values: I,
    ) -> crate::NvapiResult<()> {
        trace!("gpu.set_cooler_levels({:?})", index);
        let values: Vec<_> = values.into_iter().collect();
        self.set_cooler_levels_raw(
            index.unwrap_or(cooler::undocumented::NVAPI_COOLER_TARGET_ALL.repr() as u32),
            &values,
        )
    }

    pub fn set_cooler<
        I: IntoIterator<Item = (crate::thermal::FanCoolerId, crate::thermal::CoolerSettings)>,
    >(
        &self,
        values: I,
    ) -> crate::NvapiResult<()> {
        trace!("gpu.set_cooler()");
        let values: Vec<(crate::thermal::FanCoolerId, crate::thermal::CoolerSettings)> =
            values.into_iter().collect();
        if values
            .iter()
            .any(|(_, s)| s.level.is_some_and(|p| p.0 > 100))
        {
            return Err(crate::NvapiError::new(
                sys::Api::NvAPI_GPU_ClientFanCoolersSetControl,
                Status::InvalidArgument,
            ));
        }
        let mut data = cooler::undocumented::NV_GPU_CLIENT_FAN_COOLERS_CONTROL::default();
        for (entry, (id, settings)) in data.coolers.iter_mut().zip(&values) {
            trace!("gpu.set_cooler({:?})", settings);
            *entry = settings.to_raw(*id);
            data.count += 1;
        }

        let res = unsafe { nvcall!(NvAPI_GPU_ClientFanCoolersSetControl(self.0, &data)) };

        match res {
            // NDA→public downgrade. Legacy drivers reject the NDA ID with
            // different codes: R391 (Fermi/Kepler) has no implementation at
            // all (-3 NO_IMPLEMENTATION); some others report -4
            // NOT_SUPPORTED. Both mean "fall back to the public
            // NvAPI_GPU_SetCoolerLevels", which exists since the R3xx era.
            Err(crate::NvapiError {
                status: Status::NotSupported | Status::NoImplementation,
                ..
            }) => {
                let levels: Vec<_> = values.iter().map(|(_, s)| *s).collect();
                self.set_cooler_levels_raw(
                    cooler::undocumented::NVAPI_COOLER_TARGET_ALL.repr() as u32,
                    &levels,
                )
            }
            res => res,
        }
    }

    pub fn restore_cooler_settings(&self, index: &[u32]) -> crate::NvapiResult<()> {
        trace!("gpu.restore_cooler_settings({:?})", index);
        let ptr = if index.is_empty() {
            ptr::null()
        } else {
            index.as_ptr()
        };
        unsafe {
            nvcall!(NvAPI_GPU_RestoreCoolerSettings(
                self.0,
                ptr,
                index.len() as u32
            ))
        }
    }

    pub fn cooler_policy_table(
        &self,
        index: u32,
        policy: crate::thermal::CoolerPolicy,
    ) -> crate::Result<<cooler::undocumented::NV_GPU_COOLER_POLICY_TABLE as RawConversion>::Target>
    {
        trace!("gpu.cooler_policy_table({:?})", index);
        let mut data = cooler::undocumented::NV_GPU_COOLER_POLICY_TABLE {
            policy: policy.value(),
            ..Default::default()
        };

        unsafe {
            nvcall!(NvAPI_GPU_GetCoolerPolicyTable@get(self.0, index, &mut data) => err).and_then(
                |count| {
                    data.convert_raw().map_err(From::from).map(|mut c| {
                        c.levels.truncate(count as usize);
                        // TODO: ensure remaining levels are null?
                        c
                    })
                },
            )
        }
    }

    pub fn set_cooler_policy_table(
        &self,
        index: u32,
        value: &<cooler::undocumented::NV_GPU_COOLER_POLICY_TABLE as RawConversion>::Target,
    ) -> crate::NvapiResult<()> {
        trace!("gpu.set_cooler_policy_table({:?}, {:?})", index, value);
        let data = cooler::undocumented::NV_GPU_COOLER_POLICY_TABLE {
            policy: value.policy.value(),
            ..Default::default()
        };
        // TODO: data.policyCoolerLevel

        unsafe {
            nvcall!(NvAPI_GPU_SetCoolerPolicyTable(
                self.0,
                index,
                &data,
                value.levels.len() as u32
            ))
        }
    }

    pub fn restore_cooler_policy_table(
        &self,
        index: &[u32],
        policy: crate::thermal::CoolerPolicy,
    ) -> crate::NvapiResult<()> {
        trace!("gpu.restore_cooler_policy_table({:?}, {:?})", index, policy);
        let ptr = if index.is_empty() {
            ptr::null()
        } else {
            index.as_ptr()
        };
        unsafe {
            nvcall!(NvAPI_GPU_RestoreCoolerPolicyTable(
                self.0,
                ptr,
                index.len() as u32,
                policy.value()
            ))
        }
    }

    pub fn fan_arbiter_info(
        &self,
    ) -> crate::Result<
        <cooler::undocumented::NV_GPU_CLIENT_FAN_ARBITERS_INFO_V1 as RawConversion>::Target,
    > {
        trace!("gpu.fan_arbiter_info()");

        unsafe { nvcall!(NvAPI_GPU_ClientFanArbitersGetInfo@get(self.0) => raw) }
    }

    pub fn fan_arbiter_status(
        &self,
    ) -> crate::Result<
        <cooler::undocumented::NV_GPU_CLIENT_FAN_ARBITERS_STATUS_V1 as RawConversion>::Target,
    > {
        trace!("gpu.fan_arbiter_status()");

        unsafe { nvcall!(NvAPI_GPU_ClientFanArbitersGetStatus@get(self.0) => raw) }
    }

    pub fn fan_arbiter_control(
        &self,
    ) -> crate::Result<
        <cooler::undocumented::NV_GPU_CLIENT_FAN_ARBITERS_CONTROL_V1 as RawConversion>::Target,
    > {
        trace!("gpu.fan_arbiter_control()");

        unsafe { nvcall!(NvAPI_GPU_ClientFanArbitersGetControl@get(self.0) => raw) }
    }

    pub fn perf_info(
        &self,
    ) -> crate::Result<
        <power::undocumented::NV_GPU_PERF_POLICIES_INFO_PARAMS as RawConversion>::Target,
    > {
        trace!("gpu.perf_info()");

        unsafe { nvcall!(NvAPI_GPU_PerfPoliciesGetInfo@get(self.0) => raw) }
    }

    pub fn perf_status(
        &self,
    ) -> crate::Result<
        <power::undocumented::NV_GPU_PERF_POLICIES_STATUS_PARAMS as RawConversion>::Target,
    > {
        trace!("gpu.perf_status()");

        unsafe { nvcall!(NvAPI_GPU_PerfPoliciesGetStatus@get(self.0) => raw) }
    }

    pub fn voltage_domains_status(
        &self,
    ) -> crate::Result<<power::undocumented::NV_VOLT_STATUS as RawConversion>::Target> {
        trace!("gpu.voltage_domains_status()");

        unsafe { nvcall!(NvAPI_GPU_GetVoltageDomainsStatus@get(self.0) => raw) }
    }

    pub fn voltage_step(
        &self,
    ) -> crate::Result<<power::undocumented::NV_VOLT_STATUS as RawConversion>::Target> {
        trace!("gpu.voltage_step()");

        unsafe { nvcall!(NvAPI_GPU_GetVoltageStep@get(self.0) => raw) }
    }

    pub fn voltage_table(
        &self,
    ) -> crate::Result<<power::undocumented::NV_VOLT_TABLE as RawConversion>::Target> {
        trace!("gpu.voltage_table()");

        unsafe { nvcall!(NvAPI_GPU_GetVoltages@get(self.0) => raw) }
    }

    pub fn performance_decrease(&self) -> crate::NvapiResult<PerformanceDecreaseReason> {
        trace!("gpu.performance_decrease()");

        unsafe {
            nvcall!(NvAPI_GPU_GetPerfDecreaseInfo@get(self.0))
                .map(|v| PerformanceDecreaseReason::from_bits_truncate(v.value))
        }
    }

    pub fn current_thermal_level(&self) -> crate::NvapiResult<u32> {
        trace!("gpu.current_thermal_level()");
        unsafe { nvcall!(NvAPI_GPU_GetCurrentThermalLevel@get(self.0)) }
    }

    pub fn current_fan_speed_level(&self) -> crate::NvapiResult<u32> {
        trace!("gpu.current_fan_speed_level()");
        unsafe { nvcall!(NvAPI_GPU_GetCurrentFanSpeedLevel@get(self.0)) }
    }

    pub fn display_ids_all(
        &self,
    ) -> crate::Result<Vec<<display::NV_GPU_DISPLAYIDS as RawConversion>::Target>> {
        trace!("gpu.display_ids_all()");
        let mut count =
            unsafe { nvcall!(NvAPI_GPU_GetAllDisplayIds@get(self.0, ptr::null_mut())) }?;
        if count == 0 {
            return Ok(Vec::new());
        }
        let mut data = vec![display::NV_GPU_DISPLAYIDS::default(); count as usize];

        unsafe {
            nvcall!(NvAPI_GPU_GetAllDisplayIds(self.0, data.as_mut_ptr(), &mut count) => err)
                .and_then(|()| {
                    data.into_iter()
                        .map(|v| v.convert_raw().map_err(From::from))
                        .collect()
                })
        }
    }

    pub fn display_ids_connected(
        &self,
        flags: ConnectedIdsFlags,
    ) -> crate::Result<Vec<<display::NV_GPU_DISPLAYIDS as RawConversion>::Target>> {
        trace!("gpu.display_ids_connected({:?})", flags);
        let mut count = unsafe {
            let mut count = 0;
            nvcall!(NvAPI_GPU_GetConnectedDisplayIds(
                self.0,
                ptr::null_mut(),
                &mut count,
                flags.bits().into()
            ))
            .map(|()| count)
        }?;
        if count == 0 {
            return Ok(Vec::new());
        }
        let mut data = vec![display::NV_GPU_DISPLAYIDS::default(); count as usize];

        unsafe {
            nvcall!(NvAPI_GPU_GetConnectedDisplayIds(self.0, data.as_mut_ptr(), &mut count, flags.bits().into()) => err)
                .and_then(|()| data.into_iter().map(|v| v.convert_raw().map_err(From::from)).collect())
        }
    }

    pub fn get_edid(&self, display_id: u32) -> crate::NvapiResult<Vec<u8>> {
        trace!("gpu.get_edid(0x{:08x})", display_id);
        let mut edid = display::NV_EDID::default();
        unsafe {
            nvcall!(NvAPI_GPU_GetEDID(self.0, display_id, &mut edid))?;
        }
        let size = edid.sizeofEDID as usize;
        Ok(edid.EDID_Data[..size.min(256)].to_vec())
    }

    pub fn set_edid(&self, display_id: u32, data: &[u8]) -> crate::NvapiResult<()> {
        trace!("gpu.set_edid(0x{:08x}, {} bytes)", display_id, data.len());
        let mut edid = display::NV_EDID::default();
        let len = data.len().min(256);
        edid.EDID_Data[..len].copy_from_slice(&data[..len]);
        edid.sizeofEDID = len as u32;
        unsafe {
            nvcall!(NvAPI_GPU_SetEDID(self.0, display_id, &mut edid))?;
        }
        Ok(())
    }

    pub fn clear_edid(&self, display_id: u32) -> crate::NvapiResult<()> {
        trace!("gpu.clear_edid(0x{:08x})", display_id);
        let mut edid = display::NV_EDID::default();
        unsafe {
            nvcall!(NvAPI_GPU_SetEDID(self.0, display_id, &mut edid))?;
        }
        Ok(())
    }

    /// The Ex handler's +0x2C field takes real kHz (3/10/33/100/200/400),
    /// not the enum ordinal — it bucket-matches those exact thresholds.
    fn speed_to_khz(speed: i2c::I2cSpeed) -> u32 {
        match speed {
            i2c::I2cSpeed::_3Khz => 3,
            i2c::I2cSpeed::_10Khz => 10,
            i2c::I2cSpeed::_33Khz => 33,
            i2c::I2cSpeed::_100Khz => 100,
            i2c::I2cSpeed::_200Khz => 200,
            i2c::I2cSpeed::_400Khz => 400,
            _ => 0,
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn i2c_read(
        &self,
        display_mask: u32,
        port: Option<u8>,
        port_is_ddc: bool,
        address: u8,
        register: &[u8],
        bytes: &mut [u8],
        speed: i2c::I2cSpeed,
    ) -> crate::NvapiResult<usize> {
        trace!(
            "i2c_read({}, {:?}, {:?}, 0x{:02x}, {:?}, {:?})",
            display_mask, port, port_is_ddc, address, register, speed
        );
        let mut data = i2c::NV_I2C_INFO {
            displayMask: display_mask,
            bIsDDCPort: if port_is_ddc {
                sys::NV_TRUE
            } else {
                sys::NV_FALSE
            } as _,
            i2cDevAddress: address << 1,
            pbI2cRegAddress: if register.is_empty() {
                core::ptr::null()
            } else {
                register.as_ptr()
            },
            regAddrSize: register.len() as _,
            pbData: bytes.as_mut_ptr(),
            cbSize: bytes.len() as _,
            i2cSpeed: i2c::NVAPI_I2C_SPEED_DEPRECATED,
            i2cSpeedKhz: speed.value(),
            portId: port.unwrap_or_default(),
            bIsPortIdSet: if port.is_some() {
                sys::NV_TRUE as _
            } else {
                sys::NV_FALSE as _
            },
            ..Default::default()
        };

        match unsafe { nvcall!(NvAPI_I2CRead(self.0, &mut data)) } {
            Ok(()) => Ok(data.cbSize as usize), // TODO: not actually sure if this ever changes?
            // Modern drivers (live R610.47: -104 NOT_SUPPORTED) removed the
            // plain call; AB 19412's I2CRead wrapper always drives
            // I2CReadEx (0x4D7B0709) with the NV_I2C_INFO V3 stamp (0x3002C)
            // and a zeroed 2×u32 pData out-param — mirror that exactly.
            Err(crate::NvapiError {
                status: crate::Status::NotSupported,
                ..
            }) => unsafe {
                // Plain I2CRead is gone on R610+ (-104). The Ex entry takes
                // the classic NV_I2C_INFO family with EXACT stamps
                // {0x10030/0x20038/0x30040} — RE'd from the loaded
                // nvapi64_impl.dll worker 0x18017D7E0 (older capture showed
                // 0x10050; that build's gate differs). Send the 64-byte V3
                // form; read results are copied back by the handler itself.
                let (display_mask, ddc, port_id, port_set) = match port {
                    Some(p) if p < 3 => (1u32 << p, 1u8, 0u8, 0u32),
                    Some(p) => (0, 0, p, 1),
                    None => (display_mask, u8::from(port_is_ddc), 0, 0),
                };
                let speed_khz = Self::speed_to_khz(speed);
                let mut drv = i2c::driver_v1::NV_I2C_INFO_DRIVER_V3 {
                    version: i2c::driver_v1::NV_I2C_INFO_DRIVER_V3_STAMP,
                    display_mask,
                    b_is_ddc_port: ddc,
                    i2c_dev_address: address << 1,
                    reg_addr_ptr: register.as_ptr(),
                    reg_addr_size: register.len() as u32,
                    data_ptr: bytes.as_mut_ptr(),
                    cb_size: bytes.len() as u32,
                    i2c_speed_khz: speed_khz,
                    port_id,
                    b_is_port_id_set: port_set,
                    ..Default::default()
                };
                let mut out_params = [0u32; 2];
                nvcall!(NvAPI_I2CReadEx(
                    self.0,
                    ptr::from_mut(&mut drv).cast(),
                    out_params.as_mut_ptr()
                ))
                .map(|()| bytes.len())
            },
            Err(e) => Err(e),
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn i2c_write(
        &self,
        display_mask: u32,
        port: Option<u8>,
        port_is_ddc: bool,
        address: u8,
        register: &[u8],
        bytes: &[u8],
        speed: i2c::I2cSpeed,
    ) -> crate::NvapiResult<()> {
        trace!(
            "i2c_write({}, {:?}, {:?}, 0x{:02x}, {:?}, {:?})",
            display_mask, port, port_is_ddc, address, register, speed
        );
        let mut data = i2c::NV_I2C_INFO {
            displayMask: display_mask,
            bIsDDCPort: if port_is_ddc {
                sys::NV_TRUE
            } else {
                sys::NV_FALSE
            } as _,
            i2cDevAddress: address << 1,
            pbI2cRegAddress: if register.is_empty() {
                core::ptr::null()
            } else {
                register.as_ptr()
            },
            regAddrSize: register.len() as _,
            // the driver only reads from pbData on write; the const→mut cast
            // keeps the API ergonomic without an unsafe caller obligation
            pbData: bytes.as_ptr() as *mut u8,
            cbSize: bytes.len() as _,
            i2cSpeed: i2c::NVAPI_I2C_SPEED_DEPRECATED,
            i2cSpeedKhz: speed.value(),
            portId: port.unwrap_or_default(),
            bIsPortIdSet: if port.is_some() {
                sys::NV_TRUE as _
            } else {
                sys::NV_FALSE as _
            },
            ..Default::default()
        };

        match unsafe { nvcall!(NvAPI_I2CWrite(self.0, &mut data)) } {
            Ok(()) => Ok(()),
            Err(crate::NvapiError {
                status: crate::Status::NotSupported,
                ..
            }) => unsafe {
                // Write twin: same V3 form; direction is carried by the Ex
                // entry point, not the struct.
                let (display_mask, ddc, port_id, port_set) = match port {
                    Some(p) if p < 3 => (1u32 << p, 1u8, 0u8, 0u32),
                    Some(p) => (0, 0, p, 1),
                    None => (display_mask, u8::from(port_is_ddc), 0, 0),
                };
                let mut drv = i2c::driver_v1::NV_I2C_INFO_DRIVER_V3 {
                    version: i2c::driver_v1::NV_I2C_INFO_DRIVER_V3_STAMP,
                    display_mask,
                    b_is_ddc_port: ddc,
                    i2c_dev_address: address << 1,
                    reg_addr_ptr: register.as_ptr(),
                    reg_addr_size: register.len() as u32,
                    data_ptr: bytes.as_ptr() as *mut u8,
                    cb_size: bytes.len() as u32,
                    i2c_speed_khz: Self::speed_to_khz(speed),
                    port_id,
                    b_is_port_id_set: port_set,
                    ..Default::default()
                };
                let mut out_params = [0u32; 2];
                nvcall!(NvAPI_I2CWriteEx(
                    self.0,
                    ptr::from_mut(&mut drv).cast(),
                    out_params.as_mut_ptr()
                ))
            },
            Err(e) => Err(e),
        }
    }

    // --- ClockClkVoltController(s) family -----------------------------------
    // Per-clock-domain VOLTAGE controller object tree (IDs 0xEC6FCD0B /
    // 0x8506C02E / 0xDD41633C / 0xF9833206; sys/gpu/clock.rs carries the
    // full RE record). Layouts verified byte-level on R610.88 + R462.96;
    // live 462.96 GTX 1650 SUPER exposes NO voltage controllers (INFO mask
    // 0, STATUS -1) — the freq sibling DOES return records there, so the
    // object tree works and these getters simply return Ok(None) on such
    // parts. Field semantics await a laptop 610 A/B.

    /// Voltage-controller descriptor read. `Ok(None)` = this part exposes
    /// no voltage controllers (driver-filled mask is 0).
    pub fn clk_volt_controllers_info(
        &self,
    ) -> crate::Result<Option<crate::clock::ClkVoltControllersInfo>> {
        trace!("gpu.clk_volt_controllers_info()");
        use clock::undocumented::NV_GPU_CLOCK_CLK_VOLT_CONTROLLERS_INFO;

        let mut raw = NV_GPU_CLOCK_CLK_VOLT_CONTROLLERS_INFO::default();
        let st = unsafe {
            sys::api::NvAPI_GPU_ClockClkVoltControllerGetInfo(
                self.0,
                ptr::from_mut(&mut raw).cast(),
            )
        };
        crate::status_result(sys::Api::NvAPI_GPU_ClockClkVoltControllerGetInfo, st)
            .map_err(crate::Error::from)?;
        let mask = raw.mask();
        if mask == 0 {
            return Ok(None);
        }
        let entries = (0..32)
            .filter(|bit| mask & (1 << bit) != 0)
            .filter(|&bit| {
                raw.rec_u32(bit, clock::undocumented::clk_volt_info_entry::ACTIVE) == Some(1)
            })
            .map(|bit| crate::clock::ClkVoltControllerInfoEntry {
                bit,
                b04: raw
                    .rec_u32(bit, clock::undocumented::clk_volt_info_entry::B04)
                    .unwrap_or(0) as u8,
                b05: raw
                    .rec_u32(bit, clock::undocumented::clk_volt_info_entry::B05)
                    .unwrap_or(0) as u8,
                b06: raw
                    .rec_u32(bit, clock::undocumented::clk_volt_info_entry::B06)
                    .unwrap_or(0) as u8,
                u16_08: raw
                    .rec_u32(bit, clock::undocumented::clk_volt_info_entry::U16_08)
                    .unwrap_or(0) as u16,
                u32_0c: raw
                    .rec_u32(bit, clock::undocumented::clk_volt_info_entry::U32_0C)
                    .unwrap_or(0),
                u32_10: raw
                    .rec_u32(bit, clock::undocumented::clk_volt_info_entry::U32_10)
                    .unwrap_or(0),
                u32_14: raw
                    .rec_u32(bit, clock::undocumented::clk_volt_info_entry::U32_14)
                    .unwrap_or(0),
                i32_38: raw.rec_i32_38(bit).unwrap_or(0),
                i32_3c: raw.rec_i32_3c(bit).unwrap_or(0),
                u32_40: raw
                    .rec_u32(bit, clock::undocumented::clk_volt_info_entry::U32_40)
                    .unwrap_or(0),
            })
            .collect();
        Ok(Some(crate::clock::ClkVoltControllersInfo { mask, entries }))
    }

    /// Voltage-controller live-status read (mask-seeded). Seeded from
    /// [`Self::clk_volt_controllers_info`]; `Ok(None)` when this part
    /// exposes no voltage controllers (INFO empty) — otherwise driver
    /// errors propagate (empty-table parts return NVAPI_ERROR(-1) here).
    pub fn clk_volt_controllers_status(
        &self,
    ) -> crate::Result<Option<crate::clock::ClkVoltControllersStatus>> {
        trace!("gpu.clk_volt_controllers_status()");
        use clock::undocumented::{
            NV_GPU_CLOCK_CLK_VOLT_CONTROLLERS_STATUS, clk_volt_status_entry,
        };

        let Some(info) = self.clk_volt_controllers_info()? else {
            return Ok(None);
        };
        let mut raw = NV_GPU_CLOCK_CLK_VOLT_CONTROLLERS_STATUS::default();
        raw.set_mask(info.mask);
        let st = unsafe {
            sys::api::NvAPI_GPU_ClockClkVoltControllerGetStatus(
                self.0,
                ptr::from_mut(&mut raw).cast(),
            )
        };
        crate::status_result(sys::Api::NvAPI_GPU_ClockClkVoltControllerGetStatus, st)
            .map_err(crate::Error::from)?;
        let entries = (0..32)
            .filter(|bit| info.mask & (1 << bit) != 0)
            .filter(|&bit| raw.rec_u32(bit, clk_volt_status_entry::ACTIVE) == Some(1))
            .map(|bit| crate::clock::ClkVoltControllerStatusEntry {
                bit,
                u32_04: raw.rec_u32(bit, clk_volt_status_entry::U32_04).unwrap_or(0),
                u32_28: raw.rec_u32(bit, clk_volt_status_entry::U32_28).unwrap_or(0),
                u32_2c: raw.rec_u32(bit, clk_volt_status_entry::U32_2C).unwrap_or(0),
                u32_30: raw.rec_u32(bit, clk_volt_status_entry::U32_30).unwrap_or(0),
            })
            .collect();
        Ok(Some(crate::clock::ClkVoltControllersStatus {
            mask: info.mask,
            entries,
        }))
    }

    /// Raw GET_CONTROL snapshot of the voltage-controller block, seeded
    /// from the descriptor mask. `Ok(None)` when the part exposes no
    /// voltage controllers.
    pub fn clk_volt_controllers_control(
        &self,
    ) -> crate::Result<Option<crate::clock::ClkVoltControllersControl>> {
        trace!("gpu.clk_volt_controllers_control()");
        use clock::undocumented::NV_GPU_CLOCK_CLK_VOLT_CONTROLLERS_CONTROL;

        let Some(info) = self.clk_volt_controllers_info()? else {
            return Ok(None);
        };
        let mut raw = NV_GPU_CLOCK_CLK_VOLT_CONTROLLERS_CONTROL::default();
        raw.set_mask(info.mask);
        let st = unsafe {
            sys::api::NvAPI_GPU_ClockClkVoltControllersGetControl(
                self.0,
                ptr::from_mut(&mut raw).cast(),
            )
        };
        crate::status_result(sys::Api::NvAPI_GPU_ClockClkVoltControllersGetControl, st)
            .map_err(crate::Error::from)?;
        let entries = (0..32)
            .filter(|bit| info.mask & (1 << bit) != 0)
            .filter_map(|bit| {
                let vals = raw.record_full(bit)?;
                (vals[0] != 0).then(|| crate::clock::ClkVoltControllerControlEntry {
                    bit,
                    active: vals[0],
                    b04: vals[1] as u8,
                    u16_06: vals[2] as u16,
                    u32_08: vals[3],
                    u32_0c: vals[4],
                    u32_10: vals[5],
                    u32_34: vals[6],
                    u32_38: vals[7],
                    u32_3c: vals[8],
                })
            })
            .collect();
        Ok(Some(crate::clock::ClkVoltControllersControl {
            mask: info.mask,
            entries,
        }))
    }

    /// Write ONE voltage-controller record via SET_CONTROL with the
    /// mandated safety recipe (snapshot → patch a copy → SET → read back →
    /// verify → restore the snapshot on mismatch). Refuses records whose
    /// snapshot is not `active == 1` — the driver commits only active
    /// records and fabricating/activating controllers synthetically is
    /// untested territory. Elevation-gated by the driver (-104 without
    /// admin). **Field semantics are UNCONFIRMED (no laptop 610 A/B yet):
    /// pass only values snapshotted via
    /// [`Self::clk_volt_controllers_control`].** Returns the re-read
    /// record on success.
    pub fn set_clk_volt_controller_record(
        &self,
        record: &crate::clock::ClkVoltControllerControlEntry,
    ) -> crate::Result<crate::clock::ClkVoltControllerControlEntry> {
        trace!("gpu.set_clk_volt_controller_record(bit={})", record.bit);
        use clock::undocumented::NV_GPU_CLOCK_CLK_VOLT_CONTROLLERS_CONTROL;

        if record.bit >= 32 {
            return Err(crate::Error::ArgumentRange(Default::default()));
        }
        // snapshot (single-bit seed; the record must already be active)
        let mut snap = NV_GPU_CLOCK_CLK_VOLT_CONTROLLERS_CONTROL::default();
        snap.set_mask(1 << record.bit);
        let st = unsafe {
            sys::api::NvAPI_GPU_ClockClkVoltControllersGetControl(
                self.0,
                ptr::from_mut(&mut snap).cast(),
            )
        };
        crate::status_result(sys::Api::NvAPI_GPU_ClockClkVoltControllersGetControl, st)
            .map_err(crate::Error::from)?;
        let existing = snap
            .record_full(record.bit)
            .ok_or(crate::Error::ArgumentRange(Default::default()))?;
        if existing[0] != 1 {
            return Err(crate::Error::ArgumentRange(Default::default()));
        }

        // patch a copy of the snapshot
        let mut patch = NV_GPU_CLOCK_CLK_VOLT_CONTROLLERS_CONTROL::default();
        patch.set_mask(1 << record.bit);
        patch.rest.copy_from_slice(&snap.rest);
        let vals: [u32; 9] = [
            record.active,
            record.b04 as u32,
            record.u16_06 as u32,
            record.u32_08,
            record.u32_0c,
            record.u32_10,
            record.u32_34,
            record.u32_38,
            record.u32_3c,
        ];
        patch
            .set_record_full(record.bit, vals)
            .ok_or(crate::Error::ArgumentRange(Default::default()))?;
        let st = unsafe {
            sys::api::NvAPI_GPU_ClockClkVoltControllersSetControl(
                self.0,
                ptr::from_ref(&patch).cast(),
            )
        };
        crate::status_result(sys::Api::NvAPI_GPU_ClockClkVoltControllersSetControl, st)
            .map_err(crate::Error::from)?;

        // read back + verify (the driver may partially accept)
        let mut verify = NV_GPU_CLOCK_CLK_VOLT_CONTROLLERS_CONTROL::default();
        verify.set_mask(1 << record.bit);
        let st = unsafe {
            sys::api::NvAPI_GPU_ClockClkVoltControllersGetControl(
                self.0,
                ptr::from_mut(&mut verify).cast(),
            )
        };
        crate::status_result(sys::Api::NvAPI_GPU_ClockClkVoltControllersGetControl, st)
            .map_err(crate::Error::from)?;
        let retained = verify
            .record_full(record.bit)
            .ok_or(crate::Error::ArgumentRange(Default::default()))?;
        if retained != vals {
            // restore the snapshot; a failed restore is propagated so the
            // caller knows the GPU may still hold the partial write.
            let st = unsafe {
                sys::api::NvAPI_GPU_ClockClkVoltControllersSetControl(
                    self.0,
                    ptr::from_ref(&snap).cast(),
                )
            };
            restore_set_status(sys::Api::NvAPI_GPU_ClockClkVoltControllersSetControl, st)?;
            return Err(crate::Error::ArgumentRange(Default::default()));
        }
        Ok(crate::clock::ClkVoltControllerControlEntry {
            bit: record.bit,
            ..*record
        })
    }

    // --- nvClocks.spec P2 batch (2026-09-06 audit) --------------------------
    // Read surfaces with broken-out layouts from the audit; medium-only
    // (no CLI). Live-data verdicts in nvclocks-audit/nafll-adc-freqctrl.md.

    /// NAFLL device directory (ID 0x2BC9F805, v2 0x20C58). Live TU116:
    /// mask 0x7F, 7 NAFLL devices with domain ids {3,4,5,2,0,A,B}.
    pub fn nafll_devices_info(&self) -> crate::Result<Option<crate::clock::NafllDevicesInfo>> {
        trace!("gpu.nafll_devices_info()");
        use clock::undocumented::{NV_GPU_CLOCK_NAFLL_DEVICES_INFO, nafll_info_entry};

        let mut raw = NV_GPU_CLOCK_NAFLL_DEVICES_INFO::default();
        let st = unsafe {
            sys::api::NvAPI_GPU_ClockNafllDevicesGetInfo(self.0, ptr::from_mut(&mut raw).cast())
        };
        crate::status_result(sys::Api::NvAPI_GPU_ClockNafllDevicesGetInfo, st)
            .map_err(crate::Error::from)?;
        let mask = raw.mask();
        if mask == 0 {
            return Ok(None);
        }
        let entries = (0..32)
            .filter(|bit| mask & (1 << bit) != 0)
            .map(|bit| crate::clock::NafllDeviceInfo {
                bit,
                device_type: raw
                    .rec_u32(bit, nafll_info_entry::REC_DEV_TYPE)
                    .unwrap_or(0),
                domain_id: raw
                    .rec_u32(bit, nafll_info_entry::REC_DOMAIN_ID)
                    .unwrap_or(0) as u8,
                steps: raw.rec_u32(bit, nafll_info_entry::REC_STEPS).unwrap_or(0),
                mode: raw.rec_u32(bit, nafll_info_entry::REC_MODE).unwrap_or(0),
                base_mhz: raw
                    .rec_u32(bit, nafll_info_entry::REC_BASE_MHZ)
                    .unwrap_or(0) as u16,
                b1c: raw.rec_u32(bit, nafll_info_entry::REC_B1C).unwrap_or(0) as u8,
            })
            .collect();
        Ok(Some(crate::clock::NafllDevicesInfo { mask, entries }))
    }

    /// NAFLL devices status (ID 0xAFA4113C, v1 0x10F48) — static
    /// 80-entry u16 ladder per device (unit unclosed: voltage×10mV or
    /// freq÷15MHz). Returns the raw table per device by design.
    pub fn nafll_devices_status(&self) -> crate::Result<Option<crate::clock::NafllDevicesStatus>> {
        trace!("gpu.nafll_devices_status()");
        use clock::undocumented::{NV_GPU_CLOCK_NAFLL_DEVICES_STATUS, nafll_status_entry};

        let Some(info) = self.nafll_devices_info()? else {
            return Ok(None);
        };
        let mut raw = NV_GPU_CLOCK_NAFLL_DEVICES_STATUS::default();
        raw.set_mask(info.mask);
        let st = unsafe {
            sys::api::NvAPI_GPU_ClockNafllDevicesGetStatus(self.0, ptr::from_mut(&mut raw).cast())
        };
        crate::status_result(sys::Api::NvAPI_GPU_ClockNafllDevicesGetStatus, st)
            .map_err(crate::Error::from)?;
        let entries = (0..32)
            .filter(|bit| info.mask & (1 << bit) != 0)
            .map(|bit| {
                let base = nafll_status_entry::BASE + bit as usize * nafll_status_entry::STRIDE;
                let table: Vec<u32> = (0..80)
                    .filter_map(|k| {
                        let o = base + nafll_status_entry::REC_TABLE0 + k * 4 - 4;
                        let v = u32::from_le_bytes(raw.rest.get(o..o + 4)?.try_into().ok()?);
                        (v != 0).then_some(v)
                    })
                    .collect();
                crate::clock::NafllDeviceStatusEntry {
                    bit,
                    tail_flag: raw
                        .rest
                        .get(base + nafll_status_entry::REC_B140 - 4)
                        .copied()
                        .unwrap_or(0),
                    table,
                }
            })
            .collect();
        Ok(Some(crate::clock::NafllDevicesStatus {
            mask: info.mask,
            entries,
        }))
    }

    /// ClkFreqController directory (ID 0x58F4F4C1, 0x10C4C) — per-domain
    /// {max VF kHz, ±offset pair} envelope. Live-anchored: 1638400 kHz
    /// max, ±18750 offset pair.
    pub fn clk_freq_controller_info(
        &self,
    ) -> crate::Result<Option<crate::clock::ClkFreqControllerInfo>> {
        trace!("gpu.clk_freq_controller_info()");
        use clock::undocumented::{
            NV_GPU_CLOCK_CLK_FREQ_CONTROLLER_INFO, clk_freq_ctrl_info_entry,
        };

        let mut raw = NV_GPU_CLOCK_CLK_FREQ_CONTROLLER_INFO::default();
        let st = unsafe {
            sys::api::NvAPI_GPU_ClockClkFreqControllerGetInfo(
                self.0,
                ptr::from_mut(&mut raw).cast(),
            )
        };
        crate::status_result(sys::Api::NvAPI_GPU_ClockClkFreqControllerGetInfo, st)
            .map_err(crate::Error::from)?;
        let mask = raw.mask();
        if mask == 0 {
            return Ok(None);
        }
        let entries = (0..32)
            .filter(|bit| mask & (1 << bit) != 0)
            .map(|bit| crate::clock::ClkFreqControllerInfoEntry {
                bit,
                supported: raw
                    .rec_u32(bit, clk_freq_ctrl_info_entry::REC_SUPPORTED)
                    .unwrap_or(0),
                ctype: raw
                    .rec_u32(bit, clk_freq_ctrl_info_entry::REC_TYPE)
                    .unwrap_or(0) as u8,
                steps: raw
                    .rec_u32(bit, clk_freq_ctrl_info_entry::REC_STEPS)
                    .unwrap_or(0),
                max_khz: raw
                    .rec_u32(bit, clk_freq_ctrl_info_entry::REC_MAX_KHZ)
                    .unwrap_or(0),
                min_offset: raw
                    .rec_u32(bit, clk_freq_ctrl_info_entry::REC_MIN_OFFSET)
                    .unwrap_or(0) as i32,
                max_offset: raw
                    .rec_u32(bit, clk_freq_ctrl_info_entry::REC_MAX_OFFSET)
                    .unwrap_or(0) as i32,
            })
            .collect();
        Ok(Some(crate::clock::ClkFreqControllerInfo { mask, entries }))
    }

    /// HWFS control GET (ID 0x14277C24, 0x10034 flat struct) — hardware
    /// forced-slowdown config. `selector` 2 is the only live-answering
    /// domain on TU116 (0/1/3/4 → -104).
    pub fn hwfs_control_get(&self, selector: u32) -> crate::Result<crate::clock::HwfsControl> {
        trace!("gpu.hwfs_control_get(selector={selector})");
        use clock::undocumented::NV_GPU_THERMAL_HWFS_CONTROL;

        let mut raw = NV_GPU_THERMAL_HWFS_CONTROL {
            version: <NV_GPU_THERMAL_HWFS_CONTROL as sys::nvapi::StructVersion>::NVAPI_VERSION,
            ..Default::default()
        };
        raw.b04_in = selector as u8;
        raw.selector = selector;
        let st = unsafe {
            sys::api::NvAPI_GPU_ThermalHwFsGetInfo(self.0, ptr::from_mut(&mut raw).cast())
        };
        crate::status_result(sys::Api::NvAPI_GPU_ThermalHwFsGetInfo, st)
            .map_err(crate::Error::from)?;
        Ok(crate::clock::HwfsControl {
            out_byte: raw.b05_out,
            out_a: raw.out_a,
            out_b: raw.out_b,
            out_c: raw.out_c,
        })
    }

    /// Thermal slowdown state (ID 0x6683EE65) — 0 = normal,
    /// 0xFFFF = thermally slowed (escape 0x0700011, cross-generation
    /// stable; cheapest slowdown gate).
    pub fn thermal_slowdown_state(&self) -> crate::Result<u32> {
        trace!("gpu.thermal_slowdown_state()");
        use clock::undocumented::NV_GPU_THERMAL_SLOWDOWN_STATE;

        let mut raw = NV_GPU_THERMAL_SLOWDOWN_STATE::default();
        let st = unsafe {
            sys::api::NvAPI_GPU_GetThermalSlowdownState(self.0, ptr::from_mut(&mut raw).cast())
        };
        crate::status_result(sys::Api::NvAPI_GPU_GetThermalSlowdownState, st)
            .map_err(crate::Error::from)?;
        Ok(raw.state)
    }

    // --- nvClocks.spec P1 batch (2026-09-06 audit) --------------------------
    // Six read surfaces + the ADC-info seed source. sys/gpu/clock.rs
    // carries the layouts; reverse/version-audit/nvclocks-audit/ carries
    // the RE evidence. Read-only — none of these has a wired SET in this
    // crate (audit verdicts: the SET siblings stay unwired by design until
    // write semantics are proven on hardware that exposes the objects).

    /// ADC device directory (ID 0x68789E2A) — the mask seed source for
    /// [`Self::adc_devices_status`]. `Ok(None)` when the part exposes no
    /// ADC devices.
    pub fn adc_devices_info(&self) -> crate::Result<Option<crate::clock::AdcDevicesInfo>> {
        trace!("gpu.adc_devices_info()");
        // V1 (10 slots) first; parts exposing more devices reject it with
        // -174 INSUFFICIENT_BUFFER (live 4060 Laptop/R610) — retry with the
        // 32-slot V2 stamp (same QI id, buffer stamp selects the size).
        match self.adc_devices_info_v1() {
            Ok(v) => return Ok(v),
            Err(crate::Error::Nvapi(e)) if e.status == crate::Status::InsufficientBuffer => {}
            Err(e) => return Err(e),
        }
        use clock::undocumented::{NV_GPU_CLOCK_ADC_DEVICES_INFO2, adc_devices_info_entry};
        let mut raw = NV_GPU_CLOCK_ADC_DEVICES_INFO2 {
            version: <NV_GPU_CLOCK_ADC_DEVICES_INFO2 as sys::nvapi::StructVersion>::NVAPI_VERSION,
            ..Default::default()
        };
        let st = unsafe {
            sys::api::NvAPI_GPU_ClockAdcDevicesGetInfoV2(self.0, ptr::from_mut(&mut raw).cast())
        };
        crate::status_result(sys::Api::NvAPI_GPU_ClockAdcDevicesGetInfo, st)
            .map_err(crate::Error::from)?;
        let mask = raw.mask();
        if mask == 0 {
            return Ok(None);
        }
        let entries = (0..32)
            .filter(|bit| mask & (1 << bit) != 0)
            .map(|bit| crate::clock::AdcDeviceInfo {
                bit,
                device_type: raw
                    .rec_u32(bit, adc_devices_info_entry::REC_TYPE)
                    .unwrap_or(0),
                channel: raw
                    .rec_u32(bit, adc_devices_info_entry::REC_CHANNEL)
                    .unwrap_or(0),
                name: raw
                    .rec_name(bit)
                    .and_then(|s| <[u8; 16]>::try_from(s).ok())
                    .unwrap_or([0; 16]),
            })
            .collect();
        Ok(Some(crate::clock::AdcDevicesInfo { mask, entries }))
    }

    fn adc_devices_info_v1(&self) -> crate::Result<Option<crate::clock::AdcDevicesInfo>> {
        use clock::undocumented::{NV_GPU_CLOCK_ADC_DEVICES_INFO, adc_devices_info_entry};

        let mut raw = NV_GPU_CLOCK_ADC_DEVICES_INFO::default();
        let st = unsafe {
            sys::api::NvAPI_GPU_ClockAdcDevicesGetInfo(self.0, ptr::from_mut(&mut raw).cast())
        };
        crate::status_result(sys::Api::NvAPI_GPU_ClockAdcDevicesGetInfo, st)
            .map_err(crate::Error::from)?;
        let mask = raw.mask();
        if mask == 0 {
            return Ok(None);
        }
        let entries = (0..10)
            .filter(|bit| mask & (1 << bit) != 0)
            .map(|bit| crate::clock::AdcDeviceInfo {
                bit,
                device_type: raw
                    .rec_u32(bit, adc_devices_info_entry::REC_TYPE)
                    .unwrap_or(0),
                channel: raw
                    .rec_u32(bit, adc_devices_info_entry::REC_CHANNEL)
                    .unwrap_or(0),
                name: raw
                    .rec_name(bit)
                    .and_then(|s| <[u8; 16]>::try_from(s).ok())
                    .unwrap_or([0; 16]),
            })
            .collect();
        Ok(Some(crate::clock::AdcDevicesInfo { mask, entries }))
    }

    /// ADC live status (ID 0x43D9B26A) — ★P1: per-rail voltage µV +
    /// temperature-hypothesis bytes, the only dynamic telemetry in the
    /// nvClocks audit. Mask-seeded from [`Self::adc_devices_info`];
    /// `Ok(None)` when the part exposes no ADC devices.
    pub fn adc_devices_status(&self) -> crate::Result<Option<crate::clock::AdcDevicesStatus>> {
        trace!("gpu.adc_devices_status()");
        use clock::undocumented::{NV_GPU_CLOCK_ADC_DEVICES_STATUS, adc_devices_status_entry};

        let Some(info) = self.adc_devices_info()? else {
            return Ok(None);
        };
        // V1 (10 slots) first; >10-device parts reject it with -174 —
        // retry with the 32-slot V2 stamp 0x109C8 (same QI id).
        #[allow(clippy::large_enum_variant)] // caller-local handshake buffer, never stored
        enum Raw {
            V1(NV_GPU_CLOCK_ADC_DEVICES_STATUS),
            V2(clock::undocumented::NV_GPU_CLOCK_ADC_DEVICES_STATUS_V2),
        }
        let raw = {
            let mut v1 = NV_GPU_CLOCK_ADC_DEVICES_STATUS::default();
            v1.set_mask(info.mask);
            match unsafe {
                sys::api::NvAPI_GPU_ClockAdcDevicesGetStatus(self.0, ptr::from_mut(&mut v1).cast())
            } {
                0 => Raw::V1(v1),
                st_v1 => {
                    if st_v1 == -174 {
                        let mut v2 =
                            clock::undocumented::NV_GPU_CLOCK_ADC_DEVICES_STATUS_V2::default();
                        v2.set_mask(info.mask);
                        let st2 = unsafe {
                            sys::api::NvAPI_GPU_ClockAdcDevicesGetStatusV2(
                                self.0,
                                ptr::from_mut(&mut v2).cast(),
                            )
                        };
                        crate::status_result(sys::Api::NvAPI_GPU_ClockAdcDevicesGetStatus, st2)
                            .map_err(crate::Error::from)?;
                        Raw::V2(v2)
                    } else {
                        crate::status_result(sys::Api::NvAPI_GPU_ClockAdcDevicesGetStatus, st_v1)
                            .map_err(crate::Error::from)?;
                        unreachable!()
                    }
                }
            }
        };
        let entries = (0..32)
            .filter(|bit| info.mask & (1 << bit) != 0)
            .map(|bit| {
                let get = |field: usize| match &raw {
                    Raw::V1(r) => r.rec_u32(bit, field).unwrap_or(0),
                    Raw::V2(r) => r.rec_u32(bit, field).unwrap_or(0),
                };
                crate::clock::AdcDeviceStatusEntry {
                    bit,
                    state: get(adc_devices_status_entry::REC_STATE),
                    value_uv: get(adc_devices_status_entry::REC_VALUE_UV),
                    vf_point_id_a: get(adc_devices_status_entry::REC_VFPID_A) as u8,
                    reserved: get(adc_devices_status_entry::REC_ZERO) as u8,
                    vf_point_id_b: get(adc_devices_status_entry::REC_VFPID_B) as u8,
                    value_format: get(adc_devices_status_entry::REC_TYPE) as u8,
                    value2: get(adc_devices_status_entry::REC_VALUE2),
                }
            })
            .collect();
        Ok(Some(crate::clock::AdcDevicesStatus {
            mask: info.mask,
            entries,
        }))
    }

    /// ClkPropRegimes directory (ID 0xCF08E934) — P1; the regime table
    /// behind the archived "scaling-sibling" mystery ID. `Ok(None)` when
    /// the driver reports an empty regime mask.
    pub fn clk_prop_regimes_info(&self) -> crate::Result<Option<crate::clock::ClkPropRegimesInfo>> {
        trace!("gpu.clk_prop_regimes_info()");
        use clock::undocumented::{
            NV_GPU_CLOCK_CLK_PROP_REGIMES_INFO, clk_prop_regimes_info_entry,
        };

        let mut raw = NV_GPU_CLOCK_CLK_PROP_REGIMES_INFO::default();
        let st = unsafe {
            sys::api::NvAPI_GPU_ClockClkPropRegimesGetInfo(self.0, ptr::from_mut(&mut raw).cast())
        };
        crate::status_result(sys::Api::NvAPI_GPU_ClockClkPropRegimesGetInfo, st)
            .map_err(crate::Error::from)?;
        let mask = raw.mask();
        if mask == 0 {
            return Ok(None);
        }
        let entries = (0..32)
            .filter(|bit| mask & (1 << bit) != 0)
            .map(|bit| crate::clock::ClkPropRegimeInfoEntry {
                bit,
                status: raw
                    .rec_u32(bit, clk_prop_regimes_info_entry::REC_STATUS)
                    .unwrap_or(0),
                regime_type: raw
                    .rec_u32(bit, clk_prop_regimes_info_entry::REC_TYPE)
                    .unwrap_or(0),
                value: raw
                    .rec_u32(bit, clk_prop_regimes_info_entry::REC_VALUE)
                    .unwrap_or(0),
            })
            .collect();
        Ok(Some(crate::clock::ClkPropRegimesInfo {
            availability: raw.status(),
            mask,
            entries,
        }))
    }

    /// ClkPropRegimes control snapshot (ID 0x4F11EAA4) — mask-seeded from
    /// [`Self::clk_prop_regimes_info`]. `Ok(None)` when there is nothing
    /// to seed.
    pub fn clk_prop_regimes_control(
        &self,
    ) -> crate::Result<Option<crate::clock::ClkPropRegimesControl>> {
        trace!("gpu.clk_prop_regimes_control()");
        use clock::undocumented::{
            NV_GPU_CLOCK_CLK_PROP_REGIMES_CONTROL, clk_prop_regimes_ctrl_entry,
        };

        let Some(info) = self.clk_prop_regimes_info()? else {
            return Ok(None);
        };
        let mut raw = NV_GPU_CLOCK_CLK_PROP_REGIMES_CONTROL::default();
        raw.set_mask(info.mask);
        let st = unsafe {
            sys::api::NvAPI_GPU_ClockClkPropRegimesGetControl(
                self.0,
                ptr::from_mut(&mut raw).cast(),
            )
        };
        crate::status_result(sys::Api::NvAPI_GPU_ClockClkPropRegimesGetControl, st)
            .map_err(crate::Error::from)?;
        let entries = (0..32)
            .filter(|bit| info.mask & (1 << bit) != 0)
            .map(|bit| crate::clock::ClkPropRegimeControlEntry {
                bit,
                status: raw
                    .rec_u32(bit, clk_prop_regimes_ctrl_entry::REC_STATUS)
                    .unwrap_or(0),
                value: raw
                    .rec_u32(bit, clk_prop_regimes_ctrl_entry::REC_VALUE)
                    .unwrap_or(0),
            })
            .collect();
        Ok(Some(crate::clock::ClkPropRegimesControl {
            mask: info.mask,
            entries,
        }))
    }

    /// Per-domain legal frequency enumeration (ID 0x40BDDB36) — **MHz**
    /// table (the family's only non-kHz unit, magnitude-verified live).
    /// Known selectors on TU116/462.96: 0 = core (141 pts 30..2130 step
    /// 15), 2 = memory [405, 810, 5001, 5751, 6001], 4 = [147, 324, 405,
    /// 540, 648, 810]; 0xFF rejected.
    pub fn clk_domain_freqs_enum(
        &self,
        selector: u8,
    ) -> crate::Result<crate::clock::ClkDomainFreqsEnum> {
        trace!("gpu.clk_domain_freqs_enum(selector={selector})");
        use clock::undocumented::NV_GPU_CLOCK_CLK_DOMAIN_FREQS_ENUM;

        let arch = self.architecture();
        let blocked = freqs_enum_architecture_blocked(
            self.is_gb10_soc(),
            arch.as_ref().ok().map(|info| &info.arch),
        );
        if blocked && !self.freqs_enum_opt_in() {
            let arch_label = match arch {
                Ok(info) => format!("{:?}", info.arch),
                Err(err) => format!("unreadable architecture ({err})"),
            };
            return Err(crate::Error::UnsafeArchitecture(format!(
                concat!(
                    "ClockClkDomainFreqsEnum (0x40BDDB36, selector {selector}) is blocked on ",
                    "{arch_label} (GB10/Hopper/unknown/unreadable architecture); set ",
                    "NVOC_ALLOW_FREQS_ENUM=1 or NVOC_FREQ_ENUM_SWEEP=<max> to opt in"
                ),
                selector = selector,
                arch_label = arch_label
            )));
        }

        let mut raw = NV_GPU_CLOCK_CLK_DOMAIN_FREQS_ENUM::default();
        raw.set_selector(selector);
        let st = unsafe {
            sys::api::NvAPI_GPU_ClockClkDomainFreqsEnum(self.0, ptr::from_mut(&mut raw).cast())
        };
        crate::status_result(sys::Api::NvAPI_GPU_ClockClkDomainFreqsEnum, st)
            .map_err(crate::Error::from)?;
        Ok(crate::clock::ClkDomainFreqsEnum {
            selector,
            freqs_mhz: raw.freqs_mhz(),
        })
    }

    /// Public clock info (ID 0x1B46D4CC) — per-domain {value, flag, max}
    /// triples at type-dependent slots, over a {32, 0, 100} preset.
    pub fn public_clock_info(&self) -> crate::Result<crate::clock::PublicClockInfo> {
        trace!("gpu.public_clock_info()");
        use clock::undocumented::NV_GPU_PUBLIC_CLOCK_INFO;

        let mut raw = NV_GPU_PUBLIC_CLOCK_INFO::default();
        raw.preset_defaults();
        let st = unsafe {
            sys::api::NvAPI_GPU_GetPublicClockInfo(self.0, ptr::from_mut(&mut raw).cast())
        };
        crate::status_result(sys::Api::NvAPI_GPU_GetPublicClockInfo, st)
            .map_err(crate::Error::from)?;
        let count = raw.count();
        let slots = (0..32usize)
            .map(|k| {
                let base = 8 + k * 12;
                crate::clock::PublicClockInfoSlot {
                    index: k,
                    value: raw.u32_at(base).unwrap_or(0),
                    flag: raw.u32_at(base + 4).unwrap_or(0),
                    max: raw.u32_at(base + 8).unwrap_or(0),
                }
            })
            .collect();
        Ok(crate::clock::PublicClockInfo { count, slots })
    }

    /// Locked-clock mode status (ID 0xC4733F19) — NOT a readback of the
    /// PerfClientLimits/NVML lock planes (live 0 with both lock types
    /// active); the mirrored control surface is unidentified.
    pub fn locked_clock_mode_status(&self) -> crate::Result<crate::clock::LockedClockModeStatus> {
        trace!("gpu.locked_clock_mode_status()");
        use clock::undocumented::NV_GPU_LOCKED_CLOCK_MODE_STATUS;

        let mut raw = NV_GPU_LOCKED_CLOCK_MODE_STATUS::default();
        let st = unsafe {
            sys::api::NvAPI_GPU_GetLockedClockModeStatus(self.0, ptr::from_mut(&mut raw).cast())
        };
        crate::status_result(sys::Api::NvAPI_GPU_GetLockedClockModeStatus, st)
            .map_err(crate::Error::from)?;
        Ok(crate::clock::LockedClockModeStatus {
            mode_mask: raw.mode_mask,
        })
    }
}

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Copy, Clone, Default, PartialOrd, Ord, PartialEq, Eq, Hash)]
pub struct PciIdentifiers {
    pub device_id: u32,
    pub subsystem_id: u32,
    pub revision_id: u32,
    pub ext_device_id: u32,
}

impl fmt::Display for PciIdentifiers {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "{:08x} - {:08x} - {:08x} - {:x}",
            self.device_id, self.subsystem_id, self.ext_device_id, self.revision_id
        )
    }
}

impl PciIdentifiers {
    pub fn vendor_id(&self) -> u16 {
        self.ids().0
    }

    pub fn product_id(&self) -> u16 {
        self.ids().1
    }

    pub fn ids(&self) -> (u16, u16) {
        let pid = (self.device_id >> 16) as u16;
        let vid = self.device_id as u16;
        if vid == 0x10de && self.subsystem_id != 0 {
            let spid = (self.subsystem_id >> 16) as u16;
            (
                self.subsystem_id as u16,
                if spid == 0 {
                    // Colorful and Inno3D
                    pid
                } else {
                    spid
                },
            )
        } else {
            (vid, pid)
        }
    }

    pub fn vendor(&self) -> Result<Vendor, sys::ArgumentRangeError> {
        Vendor::try_from(self.vendor_id() as i32)
    }
}

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Copy, Clone, Default, PartialOrd, Ord, PartialEq, Eq, Hash)]
pub struct BusInfo {
    pub id: u32,
    pub slot_id: u32,
    pub irq: u32,
    pub bus: Bus,
}

impl BusInfo {
    pub fn vendor(&self) -> Result<Option<Vendor>, sys::ArgumentRangeError> {
        self.bus.vendor()
    }
}

impl fmt::Display for BusInfo {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "{} ({}:{} routed to IRQ {})",
            self.bus, self.id, self.slot_id, self.irq
        )
    }
}

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Copy, Clone, PartialOrd, Ord, PartialEq, Eq, Hash)]
pub enum Bus {
    Pci { ids: PciIdentifiers },
    PciExpress { ids: PciIdentifiers, lanes: u32 },
    Other(BusType),
}

impl Bus {
    pub fn bus_type(&self) -> BusType {
        match self {
            Bus::Pci { .. } => BusType::Pci,
            Bus::PciExpress { .. } => BusType::PciExpress,
            &Bus::Other(ty) => ty,
        }
    }

    pub fn pci_ids(&self) -> Option<&PciIdentifiers> {
        match self {
            Bus::Pci { ids } => Some(ids),
            Bus::PciExpress { ids, .. } => Some(ids),
            _ => None,
        }
    }

    pub fn vendor(&self) -> Result<Option<Vendor>, sys::ArgumentRangeError> {
        match self.pci_ids() {
            Some(ids) => ids.vendor().map(Some),
            None => Ok(None),
        }
    }
}

impl fmt::Display for Bus {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Bus::PciExpress { lanes, .. } => {
                fmt::Display::fmt(&BusType::PciExpress, f)?;
                if *lanes > 0 {
                    write!(f, " x{}", lanes)?;
                }
                Ok(())
            }
            Bus::Pci { .. } => fmt::Display::fmt(&BusType::Pci, f),
            Bus::Other(ty) => fmt::Display::fmt(ty, f),
        }
    }
}

impl Default for Bus {
    fn default() -> Self {
        Bus::Other(Default::default())
    }
}

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Copy, Clone, PartialOrd, Ord, PartialEq, Eq, Hash)]
pub struct MemoryInfo {
    pub dedicated: Kibibytes,
    pub dedicated_available: Kibibytes,
    pub system: Kibibytes,
    pub shared: Kibibytes,
    pub dedicated_available_current: Kibibytes,
    pub dedicated_evictions_size: Kibibytes,
    pub dedicated_evictions: u32,
}

impl RawConversion for driverapi::NV_DISPLAY_DRIVER_MEMORY_INFO {
    type Target = MemoryInfo;
    type Error = Infallible;

    fn convert_raw(&self) -> Result<Self::Target, Self::Error> {
        Ok(MemoryInfo {
            dedicated: Kibibytes(self.dedicatedVideoMemory),
            dedicated_available: Kibibytes(self.availableDedicatedVideoMemory),
            system: Kibibytes(self.systemVideoMemory),
            shared: Kibibytes(self.sharedSystemMemory),
            dedicated_available_current: Kibibytes(self.curAvailableDedicatedVideoMemory),
            dedicated_evictions_size: Kibibytes(self.dedicatedVideoMemoryEvictionsSize),
            dedicated_evictions: self.dedicatedVideoMemoryEvictionCount,
        })
    }
}

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Copy, Clone, PartialOrd, Ord, PartialEq, Eq, Hash)]
pub struct DriverModel {
    pub value: u32,
}

impl DriverModel {
    pub fn new(value: u32) -> Self {
        DriverModel { value }
    }

    pub fn wddm(&self) -> (u8, u8) {
        // Packed nibbles: major = bits 12-15, minor = bits 8-11. WDDM 2.x
        // spans 2.0-2.9 (the old "2.x == 2.0" special case was wrong: e.g.
        // Win10 1709 reports 0x00002300 = WDDM 2.3), 3.x the same encoding.
        let major = ((self.value >> 12) & 0xf) as u8;
        let minor = ((self.value >> 8) & 0xf) as u8;
        (major, minor)
    }
}

impl fmt::Display for DriverModel {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let wddm = self.wddm();
        write!(f, "WDDM {}.{}", wddm.0, wddm.1)
    }
}

impl fmt::Debug for DriverModel {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} ({:08x})", self, self.value)
    }
}

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Copy, Clone, PartialOrd, Ord, PartialEq, Eq, Hash)]
pub struct DisplayId {
    pub connector: MonitorConnectorType,
    pub display_id: u32,
    pub flags: DisplayIdsFlags,
}

impl RawConversion for display::NV_GPU_DISPLAYIDS {
    type Target = DisplayId;
    type Error = sys::ArgumentRangeError;

    fn convert_raw(&self) -> Result<Self::Target, Self::Error> {
        Ok(DisplayId {
            connector: MonitorConnectorType::try_from(self.connectorType)?,
            display_id: self.displayId,
            flags: DisplayIdsFlags::from_bits_truncate(self.flags.value),
        })
    }
}

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Copy, Clone, PartialOrd, Ord, PartialEq, Eq, Hash)]
pub enum Architecture {
    T2X(sys::gpu::ArchitectureImplementationT2X),
    T3X(sys::gpu::ArchitectureImplementationT3X),
    NV40(sys::gpu::ArchitectureImplementationNV40),
    NV50(sys::gpu::ArchitectureImplementationNV50),
    G78(sys::gpu::NV_GPU_ARCH_IMPLEMENTATION_ID),
    G80(sys::gpu::ArchitectureImplementationG80),
    G90(sys::gpu::ArchitectureImplementationG90),
    GT200(sys::gpu::ArchitectureImplementationGT200),
    GF100(sys::gpu::ArchitectureImplementationGF100),
    GK100(sys::gpu::ArchitectureImplementationGK100),
    GK110(sys::gpu::ArchitectureImplementationGK110),
    GK200(sys::gpu::ArchitectureImplementationGK200),
    GM000(sys::gpu::NV_GPU_ARCH_IMPLEMENTATION_ID),
    GM200(sys::gpu::ArchitectureImplementationGM200),
    GP100(sys::gpu::ArchitectureImplementationGP100),
    GV100(sys::gpu::ArchitectureImplementationGV100),
    GV110(sys::gpu::NV_GPU_ARCH_IMPLEMENTATION_ID),
    TU100(sys::gpu::ArchitectureImplementationTU100),
    GA100(sys::gpu::ArchitectureImplementationGA100),
    // Hopper (GH) — H100/H200/H800/H20/GH200. 0x180 was originally modeled as
    // a hypothesis because public nvapi.h has no GH100 enum; live H200 SXM
    // (10de:2335, driver 580.173.02) confirmed GetArchInfo raw id 0x180,
    // implementation 0, revision 0xA1 (161), short name GH100GL-A, VBIOS
    // 96.00.cf.00.02 and RamBusWidth 6016. GH100Raw keeps any unenumerated
    // implementation in the Hopper family so it never falls into Unknown or
    // the pre-Ampere denylist.
    GH100(sys::gpu::ArchitectureImplementationGH100),
    GH100Raw(sys::gpu::NV_GPU_ARCH_IMPLEMENTATION_ID),
    // Ada Lovelace (AD) — RTX 40 / RTX 50 consumer, L4/L40 server. The
    // authoritative NVIDIA nvapi.h assigns AD100 = 0x190 (Ada was previously
    // assumed to be 0x180). AD106/AD107 are reported by the driver even
    // though upstream nvapi.h only enumerates AD102/AD103/AD104; e.g. an
    // RTX 4060 Laptop (AD107) reports implementation=7.
    AD100(sys::gpu::ArchitectureImplementationAD100),
    // Blackwell (GB) — RTX 50 consumer + B100/B200 server.
    GB200(sys::gpu::ArchitectureImplementationGB200),
    /// Any other GB200 (0x1B0) implementation value not yet enumerated
    /// (e.g. a future GB20x SKU). Kept in the Blackwell family so it never
    /// falls into Unknown/pre-Ampere.
    GB200Raw(sys::gpu::NV_GPU_ARCH_IMPLEMENTATION_ID),
    Unknown {
        id: sys::gpu::NV_GPU_ARCHITECTURE_ID,
        implementation: sys::gpu::NV_GPU_ARCH_IMPLEMENTATION_ID,
    },
}

impl Default for Architecture {
    fn default() -> Self {
        Architecture::Unknown {
            id: Default::default(),
            implementation: Default::default(),
        }
    }
}

impl Architecture {
    pub fn new<I: Into<sys::gpu::NV_GPU_ARCH_IMPLEMENTATION_ID>>(
        id: ArchitectureId,
        implementation: I,
    ) -> Self {
        Self::from_raw(id.into(), implementation.into())
    }

    pub fn from_raw(
        id: sys::gpu::NV_GPU_ARCHITECTURE_ID,
        implementation: sys::gpu::NV_GPU_ARCH_IMPLEMENTATION_ID,
    ) -> Self {
        Self::from_raw_inner(id, implementation).unwrap_or(Self::Unknown { id, implementation })
    }

    fn from_raw_inner(
        id: sys::gpu::NV_GPU_ARCHITECTURE_ID,
        implementation: sys::gpu::NV_GPU_ARCH_IMPLEMENTATION_ID,
    ) -> Result<Self, sys::ArgumentRangeError> {
        let implementation = implementation.repr();
        Ok(match id {
            sys::gpu::NV_GPU_ARCHITECTURE_T2X => Architecture::T2X(implementation.try_into()?),
            sys::gpu::NV_GPU_ARCHITECTURE_T3X => Architecture::T3X(implementation.try_into()?),
            sys::gpu::NV_GPU_ARCHITECTURE_NV40 => Architecture::NV40(implementation.try_into()?),
            sys::gpu::NV_GPU_ARCHITECTURE_NV50 => Architecture::NV50(implementation.try_into()?),
            sys::gpu::NV_GPU_ARCHITECTURE_G78 => Architecture::G78(
                sys::gpu::NV_GPU_ARCH_IMPLEMENTATION_ID::with_repr(implementation),
            ),
            sys::gpu::NV_GPU_ARCHITECTURE_G80 => Architecture::G80(implementation.try_into()?),
            sys::gpu::NV_GPU_ARCHITECTURE_G90 => Architecture::G90(implementation.try_into()?),
            sys::gpu::NV_GPU_ARCHITECTURE_GT200 => Architecture::GT200(implementation.try_into()?),
            sys::gpu::NV_GPU_ARCHITECTURE_GF100 => Architecture::GF100(implementation.try_into()?),
            sys::gpu::NV_GPU_ARCHITECTURE_GK100 => Architecture::GK100(implementation.try_into()?),
            sys::gpu::NV_GPU_ARCHITECTURE_GK110 => Architecture::GK110(implementation.try_into()?),
            sys::gpu::NV_GPU_ARCHITECTURE_GK200 => Architecture::GK200(implementation.try_into()?),
            sys::gpu::NV_GPU_ARCHITECTURE_GM000 => Architecture::GM000(
                sys::gpu::NV_GPU_ARCH_IMPLEMENTATION_ID::with_repr(implementation),
            ),
            sys::gpu::NV_GPU_ARCHITECTURE_GM200 => Architecture::GM200(implementation.try_into()?),
            sys::gpu::NV_GPU_ARCHITECTURE_GP100 => Architecture::GP100(implementation.try_into()?),
            sys::gpu::NV_GPU_ARCHITECTURE_GV100 => Architecture::GV100(implementation.try_into()?),
            sys::gpu::NV_GPU_ARCHITECTURE_GV110 => Architecture::GV110(
                sys::gpu::NV_GPU_ARCH_IMPLEMENTATION_ID::with_repr(implementation),
            ),
            sys::gpu::NV_GPU_ARCHITECTURE_TU100 => Architecture::TU100(implementation.try_into()?),
            sys::gpu::NV_GPU_ARCHITECTURE_GA100 => Architecture::GA100(implementation.try_into()?),
            sys::gpu::NV_GPU_ARCHITECTURE_GH100 => match implementation.try_into() {
                Ok(impl_id) => Architecture::GH100(impl_id),
                Err(_) => Architecture::GH100Raw(
                    sys::gpu::NV_GPU_ARCH_IMPLEMENTATION_ID::with_repr(implementation),
                ),
            },
            sys::gpu::NV_GPU_ARCHITECTURE_AD100 => Architecture::AD100(implementation.try_into()?),
            sys::gpu::NV_GPU_ARCHITECTURE_GB200 => match implementation.try_into() {
                Ok(impl_id) => Architecture::GB200(impl_id),
                Err(_) => Architecture::GB200Raw(
                    sys::gpu::NV_GPU_ARCH_IMPLEMENTATION_ID::with_repr(implementation),
                ),
            },
            _ => return Err(Default::default()),
        })
    }

    pub fn id(&self) -> Result<ArchitectureId, sys::gpu::NV_GPU_ARCHITECTURE_ID> {
        Ok(match *self {
            Architecture::T2X(..) => ArchitectureId::T2X,
            Architecture::T3X(..) => ArchitectureId::T3X,
            Architecture::NV40(..) => ArchitectureId::NV40,
            Architecture::NV50(..) => ArchitectureId::NV50,
            Architecture::G78(..) => ArchitectureId::G78,
            Architecture::G80(..) => ArchitectureId::G80,
            Architecture::G90(..) => ArchitectureId::G90,
            Architecture::GT200(..) => ArchitectureId::GT200,
            Architecture::GF100(..) => ArchitectureId::GF100,
            Architecture::GK100(..) => ArchitectureId::GK100,
            Architecture::GK110(..) => ArchitectureId::GK110,
            Architecture::GK200(..) => ArchitectureId::GK200,
            Architecture::GM000(..) => ArchitectureId::GM000,
            Architecture::GM200(..) => ArchitectureId::GM200,
            Architecture::GP100(..) => ArchitectureId::GP100,
            Architecture::GV100(..) => ArchitectureId::GV100,
            Architecture::GV110(..) => ArchitectureId::GV110,
            Architecture::TU100(..) => ArchitectureId::TU100,
            Architecture::GA100(..) => ArchitectureId::GA100,
            Architecture::GH100(..) | Architecture::GH100Raw(..) => ArchitectureId::GH100,
            Architecture::AD100(..) => ArchitectureId::AD100,
            Architecture::GB200(..) | Architecture::GB200Raw(..) => ArchitectureId::GB200,
            Architecture::Unknown { id, .. } => return id.try_into().map_err(|_| id),
        })
    }

    pub fn raw_id(&self) -> sys::gpu::NV_GPU_ARCHITECTURE_ID {
        self.id().map(|id| id.into()).unwrap_or_else(|id| id)
    }

    pub fn raw_implementation(&self) -> sys::gpu::NV_GPU_ARCH_IMPLEMENTATION_ID {
        match *self {
            Architecture::T2X(i) => i.repr().into(),
            Architecture::T3X(i) => i.repr().into(),
            Architecture::NV40(i) => i.repr().into(),
            Architecture::NV50(i) => i.repr().into(),
            Architecture::G78(i) => i,
            Architecture::G80(i) => i.repr().into(),
            Architecture::G90(i) => i.repr().into(),
            Architecture::GT200(i) => i.repr().into(),
            Architecture::GF100(i) => i.repr().into(),
            Architecture::GK100(i) => i.repr().into(),
            Architecture::GK110(i) => i.repr().into(),
            Architecture::GK200(i) => i.repr().into(),
            Architecture::GM000(i) => i,
            Architecture::GM200(i) => i.repr().into(),
            Architecture::GP100(i) => i.repr().into(),
            Architecture::GV100(i) => i.repr().into(),
            Architecture::GV110(i) => i,
            Architecture::TU100(i) => i.repr().into(),
            Architecture::GA100(i) => i.repr().into(),
            Architecture::GH100(i) => i.repr().into(),
            Architecture::GH100Raw(i) => i,
            Architecture::AD100(i) => i.repr().into(),
            Architecture::GB200(i) => i.repr().into(),
            Architecture::GB200Raw(i) => i,
            Architecture::Unknown { implementation, .. } => implementation,
        }
    }

    /// Pre-Ampere (everything before GA100, plus any unrecognized id): the
    /// ClientTgpWattSetStatus power-channel SET (0xAFFC2279) faults these
    /// stacks — nvlddmkm event 14/153 bursts, the value applies and the
    /// control table then reverts to defaults (Turing TU106 r610 desktop and
    /// Pascal GP100 r582 TCC, probe + event-log correlation 2026-10-07).
    /// Ampere (GA10x) and later answer Ok cleanly. This is a denylist of the
    /// verified-good architectures, so unrecognized ids classify as
    /// pre-Ampere and stay refused.
    pub fn is_pre_ampere(&self) -> bool {
        !matches!(
            self,
            Architecture::GA100(..)
                | Architecture::GH100(..)
                | Architecture::GH100Raw(..)
                | Architecture::AD100(..)
                | Architecture::GB200(..)
                | Architecture::GB200Raw(..)
        )
    }
}

impl fmt::Display for Architecture {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Architecture::T2X(i) => fmt::Display::fmt(i, f),
            Architecture::T3X(i) => fmt::Display::fmt(i, f),
            Architecture::NV40(i) => fmt::Display::fmt(i, f),
            Architecture::NV50(i) => fmt::Display::fmt(i, f),
            Architecture::G80(i) => fmt::Display::fmt(i, f),
            Architecture::G90(i) => fmt::Display::fmt(i, f),
            Architecture::GT200(i) => fmt::Display::fmt(i, f),
            Architecture::GF100(i) => fmt::Display::fmt(i, f),
            Architecture::GK100(i) => fmt::Display::fmt(i, f),
            Architecture::GK110(i) => fmt::Display::fmt(i, f),
            Architecture::GK200(i) => fmt::Display::fmt(i, f),
            Architecture::GM200(i) => fmt::Display::fmt(i, f),
            Architecture::GP100(i) => fmt::Display::fmt(i, f),
            Architecture::GV100(i) => fmt::Display::fmt(i, f),
            Architecture::TU100(i) => fmt::Display::fmt(i, f),
            Architecture::GA100(i) => fmt::Display::fmt(i, f),
            Architecture::GH100(i) => fmt::Display::fmt(i, f),
            Architecture::GH100Raw(implementation) => {
                write!(f, "{}:{}", ArchitectureId::GH100, implementation)
            }
            Architecture::AD100(i) => fmt::Display::fmt(i, f),
            Architecture::GB200(i) => fmt::Display::fmt(i, f),
            Architecture::GB200Raw(implementation) => {
                write!(f, "{}:{}", ArchitectureId::GB200, implementation)
            }
            Architecture::G78(implementation)
            | Architecture::GM000(implementation)
            | Architecture::GV110(implementation)
            | Architecture::Unknown { implementation, .. } => match self.id() {
                Ok(ref id) if *implementation == 0 => fmt::Display::fmt(id, f),
                Ok(id) => write!(f, "{}:{}", id, implementation),
                Err(id) => write!(f, "Unknown:{}:{}", id, implementation),
            },
        }
    }
}

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Default, Copy, Clone, PartialOrd, Ord, PartialEq, Eq, Hash)]
pub struct ArchInfo {
    pub arch: Architecture,
    pub revision: sys::gpu::NV_GPU_CHIP_REVISION,
}

impl ArchInfo {
    pub fn revision(&self) -> Result<ChipRevision, sys::gpu::NV_GPU_CHIP_REVISION> {
        self.revision.try_into().map_err(|_| self.revision)
    }
}

impl fmt::Display for ArchInfo {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        fmt::Display::fmt(&self.arch, f)?;
        match self.revision() {
            Ok(rev) => write!(f, ":{}", rev),
            Err(rev) => write!(f, ":{}", rev),
        }
    }
}

impl RawConversion for sys::gpu::NV_GPU_ARCH_INFO_V1 {
    type Target = ArchInfo;
    type Error = Infallible;

    fn convert_raw(&self) -> Result<Self::Target, Self::Error> {
        trace!("convert_raw({:?})", self);
        Ok(ArchInfo {
            arch: Architecture::from_raw(self.architecture, self.implementation),
            revision: self.revision,
        })
    }
}

/// Static compute/PhysX/framebuffer capability flags for a GPU, from
/// `NvAPI_GPU_GetComputeCapabilities`. See [sys::gpu::NV_GPU_COMPUTE_CAPS] for the
/// individual flag bits (base-compute, compute-capable, board-DB match, PhysX installed,
/// VRAM >= 256 MiB, PhysX GPU selected).
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Default, Copy, Clone, PartialOrd, Ord, PartialEq, Eq, Hash)]
pub struct ComputeCapabilities {
    pub flags: sys::gpu::NV_GPU_COMPUTE_CAPS,
}

impl RawConversion for sys::gpu::NV_GPU_COMPUTE_CAPS_INFO_V1 {
    type Target = ComputeCapabilities;
    type Error = Infallible;

    fn convert_raw(&self) -> Result<Self::Target, Self::Error> {
        trace!("convert_raw({:?})", self);
        Ok(ComputeCapabilities { flags: self.flags })
    }
}

/// TGP-watts range + active policy index (from the private
/// One target-temperature (温度墙) policy slot: live current temp plus the
/// VBIOS min/default/max range from the private ClientThermalPolicies GetInfo
/// (0x2F69F8E5). `current` is always present; the range fields are None when
/// GetInfo didn't cover this slot. All values are celsius.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Clone, Default)]
pub struct TargetTempPolicyEntry {
    pub policy_index: usize,
    /// Live current target temp (private GET-prime 0xC4554575).
    pub current: f32,
    /// VBIOS minimum (the writable floor; idx 2 = 75C on RTX 4060 Laptop).
    pub min: Option<f32>,
    /// VBIOS rated/default target temp.
    pub default: Option<f32>,
    /// VBIOS maximum (the writable ceiling; idx 2 = 87C).
    pub max: Option<f32>,
}

/// Runtime ClkDomains record-type slot map: normal routed layout plus the
/// undocumented `privateId == 0` alternative layout. Mirrors xOCD
/// `clk_ctrl_entry_v2_semantics` (`sys::gpu::clock::undocumented`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClkDomainFieldSlots {
    /// Record type byte at rec+0 (0x0F = modern Blackwell-family semantics).
    pub record_type: u8,
    /// VALUES[] slot of the signed kHz frequency offset under the normal
    /// (`privateId != 0`) routed map; None only when freq lives pre-VALUES.
    pub freq_slot: Option<usize>,
    /// VALUES[] slot of the µV voltage demand under the normal routed map.
    pub volt_slot: usize,
    /// `privateId == 0` variant: freq slot (`Some(1)` for 0x0F, `None` for
    /// legacy records whose freq is at rec+264 outside VALUES[]).
    pub freq_slot_private_id_zero: Option<usize>,
    /// `privateId == 0` variant: voltage slot (`Some(3)` for 0x0F,
    /// `Some(0)` for legacy — xOCD's `VOLT_SLOT_LEGACY_PID0`).
    pub volt_slot_private_id_zero: Option<usize>,
    /// Always false today — resolving privateId needs the 0x57B5A5DF
    /// routing table, so callers must report the ambiguity explicitly.
    pub private_id_zero_auto_detected: bool,
}

/// Sentinel stored in [`TgpWattRange::policy_index`] when no policy-table
/// index is known (driver reported no active byte and no plausible row was
/// found, or the small-stamp pattern-scan fallback decoded values without an
/// index mapping). Callers must check [`TgpWattRange::policy_index_known`].
pub const TGP_POLICY_INDEX_UNKNOWN: usize = usize::MAX;

/// Provenance of a [`TgpWattRange::policy_index`] value.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum TgpPolicyIndexSource {
    /// Driver-reported active policy index (GetInfo header byte != 0xFF).
    DriverActive,
    /// First plausible non-sentinel policy-table row selected by scan.
    ScannedPolicyRow,
    /// Small-stamp (`0x612E4`) bounded pattern scan located a plausible
    /// triplet but its policy-table row index is unmodeled; `raw_row_offset`
    /// holds the buffer byte offset of that triplet.
    UnindexedPatternScan,
    /// No plausible row and no usable driver active index.
    #[default]
    Unavailable,
}

/// TGP-watts range (NDA 0x67F31384). All values are in **milliwatts**.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Clone, Default)]
pub struct TgpWattRange {
    /// Selected power-policy table entry index. Resolved from the driver's
    /// active index when reported (preserved even when its row is not
    /// plausible), else the first plausible non-sentinel board row (no
    /// unconditional index-2 default). When no policy-table index is known
    /// (no active byte and no plausible row, or the small-stamp pattern-scan
    /// fallback), this is [`TGP_POLICY_INDEX_UNKNOWN`] and
    /// `policy_index_known` is false.
    pub policy_index: usize,
    /// Whether `policy_index` names an actual policy-table entry index.
    #[cfg_attr(feature = "serde", serde(default))]
    pub policy_index_known: bool,
    /// Provenance of `policy_index`.
    #[cfg_attr(feature = "serde", serde(default))]
    pub policy_index_source: TgpPolicyIndexSource,
    /// Byte offset of the decoded triplet in the raw GetInfo buffer for the
    /// small-stamp (`0x612E4`) pattern-scan fallback; `None` for the
    /// offset-modeled ver-15 table.
    #[cfg_attr(feature = "serde", serde(default))]
    pub raw_row_offset: Option<usize>,
    /// Minimum TGP (mW), if the entry exposed a real floor. Documented
    /// sentinels (0 — live GB10 row 11 — plus 1001000/5001000, and the
    /// min==1 current-channel marker) are filtered to `None`, never 0.0 W.
    pub min_mw: Option<u32>,
    /// Rated/default TGP (mW), if the entry exposed it (sentinels filtered out).
    pub default_mw: Option<u32>,
    /// Maximum TGP (mW), if the entry exposed a real ceiling. The
    /// 5001000/1001000 unbounded sentinels and 0 map to `None`.
    pub max_mw: Option<u32>,
    /// True when the filtered max is absent by design (the row carried an
    /// unbounded sentinel or 0, or no plausible row existed): `max_mw` is
    /// `None` and callers must render unbounded/unsupported rather than
    /// fabricate a 5001 W ceiling. The default/min may still be real values
    /// (GB10: default 140 W, min None).
    pub unbounded: bool,
}

impl TgpWattRange {
    /// True when this range is the documented unbounded sentinel, not a real
    /// watt ceiling.
    pub fn is_unbounded(&self) -> bool {
        self.unbounded
    }

    /// True when `policy_index` names an actual policy-table entry (never
    /// true for [`TGP_POLICY_INDEX_UNKNOWN`]).
    pub fn has_known_policy_index(&self) -> bool {
        self.policy_index_known && self.policy_index != TGP_POLICY_INDEX_UNKNOWN
    }
}

/// Currently-requested TGP watts (NDA 0x8B3E7343, the GET half of the
/// set_tgp_watt read-modify-write). Values are in **milliwatts**.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Clone, Default)]
pub struct TgpWattStatus {
    /// The power-policy entry index the value was read at (same source as
    /// [`TgpWattRange::policy_index`]).
    pub policy_index: usize,
    /// The requested TGP (mW) — what the TGP slider last wrote, i.e. the
    /// "Requested Power Limit" nvidia-smi prints on PPAB platforms. `None`
    /// when the GET returned the 0xFFFFFFFF reset sentinel.
    pub current_mw: Option<u32>,
}

/// One D-Notifier (D0-notify / "extern power state") level: the named D level
/// (D1..D5) and the power cap it imposes when active. `None` power means
/// "Unlimited" (only ever true for D1).
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DNotifierLevel {
    /// D level number, 1..5 (D1..D5). Render as `format!("D{}", level)`.
    pub level: u8,
    /// The signed level code the driver uses (-1=D1, 0=D2, 1=D3, 2=D4, 3=D5).
    pub index: i32,
    /// Power cap in **milliwatts** when this level is active; `None` = Unlimited
    /// (D1). RE'd from the ref tool's "D{n}({power}mW)" string.
    pub power_mw: Option<u32>,
}

impl DNotifierLevel {
    /// Map a driver D-index code (-1..3) to the canonical D level, or `None`
    /// for an invalid sentinel.
    pub fn from_index(index: i32) -> Option<Self> {
        let (level, unlimited) = match index {
            -1 => (1u8, true),
            0 => (2, false),
            1 => (3, false),
            2 => (4, false),
            3 => (5, false),
            _ => return None,
        };
        Some(Self {
            level,
            index,
            power_mw: if unlimited { None } else { Some(0) },
        })
    }

    /// Convenience label, "D1".."D5".
    pub fn label(&self) -> String {
        format!("D{}", self.level)
    }
}

/// D-Notifier current state read from the private ClientPowerPoliciesGetInfo
/// (`0x67F31384`): the active D level plus the full D1..D5 power-cap table.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Clone, Default)]
pub struct DNotifierInfo {
    /// The currently-active D level (None when the driver reports the N/A sentinel).
    pub active: Option<DNotifierLevel>,
    /// The D1..D5 power-cap table (always 5 entries, in D1→D5 order).
    pub levels: [DNotifierLevel; 5],
}

/// One P-State entry from the private PerfPstatesGetInfo table (`0x7B30AE0D`):
/// the pstate number and its min/max core clock in kHz. RE'd from the ref tool's
/// `queryPStateInfo` (the source of `-pstate` GET).
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PStateClockRange {
    /// P-State number, 0..31 (e.g. 0 for P0).
    pub pstate: u8,
    /// Min core clock (kHz), if the driver exposed it.
    pub min_khz: Option<u32>,
    /// Max core clock (kHz), if the driver exposed it.
    pub max_khz: Option<u32>,
}

/// One raw `{type, pstate}` entry from ClientPStateLimitStatus
/// (`0x9962C97C`, stamp `0x10088`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PStateLockEntry {
    /// Raw entry type byte (e.g. `0x1A` general lock, `0x7B`/`0x7E` P0
    /// max/min locks, `0x54` non-lock active-limit row on Turing).
    pub entry_type: u8,
    /// P-State number carried by the entry.
    pub pstate: u8,
    /// True only for verified lock entry types (`0x1A`, `0x7B`, `0x7E`).
    pub locked: bool,
}

/// Detailed ClientPStateLimitStatus decode: filtered locked set plus the raw
/// entries retained for diagnostics.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PStateLockStatusInfo {
    /// P-State numbers whose entry type is a verified lock marker, in entry
    /// order.
    pub locked_pstates: Vec<u8>,
    /// Every raw `{type, pstate}` entry reported by the driver.
    pub entries: Vec<PStateLockEntry>,
}

/// P-State level table from the private PerfPstatesGetInfo (`0x7B30AE0D`).
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Clone, Default)]
pub struct PStateLevelsInfo {
    /// Present P-States in ascending order, each with min/max core clock (kHz).
    pub pstates: Vec<PStateClockRange>,
}

/// Accepted GetPstates20Private/SetPstates20Private caller stamps.
///
/// The 621.40 handler gates (`0x1801D72A0` GET, `0x18015F4B0` SET) accept
/// `0x13C94` (`81044`, V1 base) and `0x23D98` (`146840`, V2 with extended
/// tail). Each stamp's low 16 bits encode the **caller** table layout size;
/// the handler allocates a separate internal RM block (32528 B GET / 32524 B
/// SET), which is not the caller buffer size.
pub const PSTATE20_PRIVATE_STAMP_BASE: u32 = 0x0001_3C94;
pub const PSTATE20_PRIVATE_STAMP_EXTENDED: u32 = 0x0002_3D98;

/// V1 caller table size (`0x3C94` = 15508 B), matching the base stamp low16.
pub const PSTATE20_PRIVATE_TABLE_V1_SIZE: usize = 0x3C94;
/// V2 caller table size (`0x3D98` = 15768 B), including the extended tail
/// (count dword at `+0x3C94`; up to 8 x 32 B entries from `+0x3C98`).
pub const PSTATE20_PRIVATE_TABLE_V2_SIZE: usize = 0x3D98;
/// Maximum caller table size (V2). The old 32528 value came from the handler's
/// internal RM allocation, not the caller layout.
pub const PSTATE20_PRIVATE_TABLE_SIZE: usize = PSTATE20_PRIVATE_TABLE_V2_SIZE;

/// Minimum caller table size required for an accepted stamp, or `None` when
/// `stamp` is not an accepted Get/SetPstates20Private tier.
pub const fn pstates20_private_table_size(stamp: u32) -> Option<usize> {
    match stamp {
        PSTATE20_PRIVATE_STAMP_BASE => Some(PSTATE20_PRIVATE_TABLE_V1_SIZE),
        PSTATE20_PRIVATE_STAMP_EXTENDED => Some(PSTATE20_PRIVATE_TABLE_V2_SIZE),
        _ => None,
    }
}

/// Validate a caller-supplied Pstates20Private table before the raw driver
/// call: accepted stamp at +0 and at least that tier's documented caller
/// layout length.
pub fn validate_pstates20_private_table(table: &[u8]) -> crate::NvapiResult<u32> {
    if table.len() < 4 {
        return Err(crate::NvapiError::new(
            sys::Api::NvAPI_GPU_SetPstates20Private,
            Status::InvalidArgument,
        ));
    }
    let stamp = read_u32(table, 0);
    let Some(required) = pstates20_private_table_size(stamp) else {
        return Err(crate::NvapiError::new(
            sys::Api::NvAPI_GPU_SetPstates20Private,
            Status::InvalidArgument,
        ));
    };
    if table.len() < required {
        return Err(crate::NvapiError::new(
            sys::Api::NvAPI_GPU_SetPstates20Private,
            Status::InvalidArgument,
        ));
    }
    Ok(stamp)
}

/// Restamp a base-tier table for the extended retry: ensure the V2 extended
/// tail is addressable and zero-initialized, then write the extended stamp.
///
/// The caller may pass a base-stamped buffer longer than V1 (extra trailing
/// bytes are accepted by validation), so always truncate to the exact V2
/// layout and clear the extended tail `[V1_SIZE..V2_SIZE)` before restamping.
/// Otherwise stale caller bytes would become active extended entries on retry.
fn restamp_pstates20_private_extended(table: &[u8]) -> Vec<u8> {
    let keep = table.len().min(PSTATE20_PRIVATE_TABLE_V2_SIZE);
    let mut retry = table[..keep].to_vec();
    retry.resize(PSTATE20_PRIVATE_TABLE_V2_SIZE, 0);
    retry[PSTATE20_PRIVATE_TABLE_V1_SIZE..].fill(0);
    retry[..4].copy_from_slice(&PSTATE20_PRIVATE_STAMP_EXTENDED.to_ne_bytes());
    retry
}

pub fn is_pstates20_private_stamp(stamp: u32) -> bool {
    pstates20_private_table_size(stamp).is_some()
}

/// Native NVAPI P-State lock request (the the ref tool `-pstate:<index>` SETTER,
/// PerfClientLimitsSetStatus 0x39442CFB). RE'd from the ref tool's setPState.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PStateNativeLock {
    /// Reset all P-State locks to default (the ref tool `-pstate:-1`).
    Reset,
    /// Pin the active P-State to `pstate` without locking a frequency
    /// (the ref tool setPState with freq=-1).
    PstateOnly { pstate: u8 },
    /// Pin the active P-State AND lock its frequency to `freq_khz`
    /// (the ref tool setPState with both pstate and freq). `freq_khz` is MHz × 1000.
    PstateAndFreq { pstate: u8, freq_khz: u32 },
}

/// GPU frequency perf-cap request (the ref tool `-gpuclk:<MHz>` SETTER,
/// PerfLimitsSetStatus NDA 0x32CA4983). RE'd byte-exact from ref tool 2's
/// `GPUHandle::setGpcClock`: clamps the perf max/min frequency to a cap value
/// (NOT an offset, NOT a P-state lock — see [[PStateNativeLock]] for that).
/// `freq_khz` is MHz × 1000.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PerfFreqCap {
    /// Clear the perf frequency cap (`-gpuclk:-1`): both entries enable=0,
    /// no frequency written.
    Reset,
    /// Clamp perf frequency to `[min_khz, max_khz]`. Either bound may be 0 to
    /// leave that side unset (ref tool 2 sets both to the same cap value).
    Cap { max_khz: u32, min_khz: u32 },
}

/// One entry read back by `Gpu::perf_freq_caps` (PerfLimitsGetStatus NDA
/// 0xEFCEDD1F). `type_marker` is the driver's entry-type code (0x5D='Pmax',
/// 0x49='I'=Pmin observed in ref tool 2); `freq_khz` is the cap (MHz × 1000);
/// `locked` is non-zero when the cap is active.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PerfFreqCapEntry {
    pub type_marker: u32,
    pub freq_khz: u32,
    pub locked: bool,
    /// Enable dword at entry+0x30 (Windows-RE layout; 2=apply, 0=reset).
    pub enable_raw: u32,
    /// Linux-620 shim marker dword at entry+0x45c (live: 0x20 per entry
    /// with the 0xF5 count seed; Windows fields are zero).
    pub raw_marker_45c: u32,
    /// True when the shim marker layout was detected instead of the
    /// Windows-RE type/enable/freq/locked fields.
    pub shim_layout: bool,
}

/// One capability/policy table row from `PerfLimitsGetInfo` (0x1300C).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct PerfLimitsInfoEntry {
    /// Four raw header dwords (live entry0 [0,0,1,1], entry1 [1,1,2,22];
    /// semantics not pinned — exposed raw rather than guessed).
    pub fields: [u32; 4],
    /// NUL-trimmed ASCII name (e.g. `UTIL_DOMAIN_GROUP0`, `NO_CLIENT`).
    pub name: String,
}

/// Decoded `PerfLimitsGetInfo` capability/policy table (0x1300C).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct PerfLimitsInfo {
    pub count: u32,
    pub entries: Vec<PerfLimitsInfoEntry>,
}

/// ClkDomains V2 GET_CONTROL caller-prefill invariant: the 621.40 handler
/// copies output records but does NOT write the version/mask fields back to
/// the caller's buffer. This checks only that our caller-seeded magic
/// (`0x261A4`) and mask are intact (catching a clobbered/zeroed buffer), not
/// a driver echo; acceptance rests on status 0 plus structural record checks.
fn clk_domains_v2_prefill_ok(version: u32, prefilled_mask: u32, seed: u32) -> bool {
    version == 0x261A4 && prefilled_mask == seed
}

/// ClkDomains V1 GET_CONTROL caller-prefill invariant: magic `0x10964` and
/// caller-seeded mask `0xFF` (same non-echo caveat as the V2 helper).
fn clk_domains_v1_prefill_ok(version: u32, prefilled_mask: u32, seed: u32) -> bool {
    version == 0x10964 && prefilled_mask == seed
}

/// Version-level rejection for the ThermChannel Status ladder: the handler
/// refused the struct stamp itself, so re-calling with another seed mask
/// cannot succeed and would only duplicate the driver's stderr diagnostic.
/// `DataNotFound`/generic `Error` remain seed-level failures (Linux 620
/// returns -121 for a wrong V3/V5 mask; Windows/Turing returns -1 for 0xFFFF).
fn thermal_status_stamp_rejected(err: &crate::NvapiError) -> bool {
    matches!(
        err.status,
        Status::IncompatibleStructVersion | Status::NotSupported | Status::NoImplementation
    )
}

/// Candidate seed masks for the ThermChannel Status ladder. V5/V3 seed the
/// caller mask first (Windows/Turing accepts e.g. 0x7C00FF and rejects
/// 0xFFFF with -1), then the historical full mask (Linux 620/GB10 accepts
/// only 0xFFFF). V2/V1 take the caller mask verbatim, including zero.
fn thermal_status_seed_masks(v5_or_v3: bool, channel_mask: u32) -> Vec<u32> {
    use crate::sys::gpu::thermal::undocumented::NV_GPU_THERMAL_THERM_CHANNEL_STATUS_FULL_MASK as FULL;
    if !v5_or_v3 {
        return vec![channel_mask];
    }
    let mut seeds = Vec::with_capacity(2);
    if channel_mask != 0 {
        seeds.push(channel_mask);
    }
    if channel_mask != FULL {
        seeds.push(FULL);
    }
    seeds
}

/// Decode the legacy 60-byte (`0x1003C`) ClientFanPolicies GetInfo block,
/// preserving the complete wire image in `raw` just like the V2 branch.
fn decode_fan_policy_info_v1(
    v1: &cooler::undocumented::NV_GPU_CLIENT_FAN_POLICIES_INFO_LEGACY_V1,
) -> FanPolicyInfo {
    let count = v1.count.min(4) as usize;
    let supported = count > 0;
    FanPolicyInfo {
        stamp: cooler::undocumented::NV_GPU_CLIENT_FAN_POLICIES_INFO_LEGACY_V1::MAGIC,
        raw: wire_bytes(v1).to_vec(),
        entries: v1.entries[..count]
            .iter()
            .map(|e| FanPolicyInfoEntry {
                dword0: e.dword0,
                active: e.active != 0,
                flags: e.flags,
            })
            .collect(),
        supported,
        reason: (!supported).then_some("legacy V1 fan-policy block reports zero policies"),
    }
}

/// An all-zero V2 ClientFanPolicies GetInfo payload is the live GB10/fanless
/// shape — the handler returned status 0 but filled nothing. Treat it as
/// unsupported rather than a supported empty capability table.
fn fan_policy_v2_payload_is_empty(payload: &[u8]) -> bool {
    payload.iter().all(|&b| b == 0)
}

/// Whether a V2 ClientFanPolicies GetInfo refusal should fall back to the
/// legacy `0x1003C` V1 block. Drivers signal the absence of the V2 layout
/// with INCOMPATIBLE_STRUCT_VERSION (-9), NOT_SUPPORTED (-104), or
/// NO_IMPLEMENTATION (-3); Windows 621.01 uses -104 while V1 still succeeds.
fn fan_info_v2_falls_back_to_legacy(status: Status) -> bool {
    matches!(
        status,
        Status::IncompatibleStructVersion | Status::NotSupported | Status::NoImplementation
    )
}

/// Whether both family capacity stamps answered "absent" (NotSupported /
/// NoImplementation), which is how fanless SoCs report the curve table
/// (-104 on both 0x200DC and 0x2004C). Only then is degrading to an empty
/// curve list safe; generic errors keep propagating.
/// Whether the old single-slot 0x2004C GetControl fallback is worth trying
/// after the 0x200DC request failed. 621.40-class drivers answer -104
/// (NotSupported) for 0x200DC and then reject 0x2004C with -9 before any RM
/// call; older drivers that actually serve the small table report an
/// incompatible/no-implementation status for the big layout instead.
fn fan_curve_small_probe_allowed(big: Status) -> bool {
    matches!(
        big,
        Status::IncompatibleStructVersion | Status::NoImplementation
    )
}

fn fan_curves_degrade_to_empty(big: Status, small: Status) -> bool {
    let absent = |s: Status| {
        matches!(
            s,
            Status::NotSupported | Status::NoImplementation | Status::IncompatibleStructVersion
        )
    };
    absent(big) && absent(small)
}

/// Fan-policy capabilities, normalized across the two GetInfo layouts:
/// modern drivers fill the V2 block (magic `0x2004C`, 76B — fields beyond
/// the version dword opaque, returned raw), older drivers (R391-era and legacy
/// Windows/Turing fallback) fill the V1 block (magic `0x1003C`, 60B — decoded
/// into `entries`).
#[derive(Debug, Clone)]
pub struct FanPolicyInfo {
    /// Which layout the driver filled: 0x2004C (V2, raw) or 0x1003C (V1).
    pub stamp: u32,
    /// Raw response wire bytes: the opaque 72B V2 payload, or the full 60B
    /// legacy V1 block (`version`, `flags`, `count` + 4 × 12B entries).
    pub raw: Vec<u8>,
    /// V1 path: decoded per-policy entries (which policies exist, which is
    /// active, two capability flag bits each); V2: empty.
    pub entries: Vec<FanPolicyInfoEntry>,
    /// False when the driver answered with an all-zero V2 block or a
    /// zero-count V1 block (fanless/SoC or EC-managed mobile GPU). Callers must
    /// render this as unsupported plus `reason`, not as a supported empty table.
    pub supported: bool,
    /// Human-readable reason when `supported` is false.
    pub reason: Option<&'static str>,
}

/// One policy entry of the legacy (`0x1003C`) FanPolicies GetInfo block.
#[derive(Debug, Clone, Copy)]
pub struct FanPolicyInfoEntry {
    /// Entry dword 0 — not written by the 391.35 GET handler (request
    /// field or policy id of another revision); surfaced raw.
    pub dword0: u32,
    /// 1 on the entry whose mask-bit index equals the driver's
    /// active-policy byte.
    pub active: bool,
    /// bit0 from per-policy record byte [14·i+13], bit1 from [14·i+14].
    pub flags: u32,
}

/// Exact Q16.16 (65536 = 100%) to integer percent conversion, clamped to
/// 100. Overflow-safe in u64; values above 65536 clamp instead of wrapping.
fn q16_16_percent(raw: u32) -> u32 {
    (((raw as u64) * 100) / 65536).min(100) as u32
}

/// Parse the private FanCooler control + status buffers into per-cooler
/// entries. Kept separate from the FFI wrapper so V1/V2 raw fixtures can be
/// unit-tested without a live driver.
fn parse_private_cooler_info(
    mask: u32,
    ctrl: &[u8],
    status: &[u8],
    status_stamp: u32,
) -> Vec<PrivateCoolerInfo> {
    use crate::sys::gpu::cooler::undocumented::{
        NV_GPU_FAN_COOLER_ENTRY_STRIDE, NV_GPU_FAN_COOLER_OFF_MAX_RPM,
        NV_GPU_FAN_COOLER_OFF_MIN_RPM, NV_GPU_FAN_COOLER_OFF_ST_CURRENT,
        NV_GPU_FAN_COOLER_OFF_ST_LEVEL, NV_GPU_FAN_COOLER_OFF_ST_PWM, NV_GPU_FAN_COOLER_OFF_TYPE,
        NV_GPU_FAN_COOLER_STATUS_MAGIC,
    };
    // dword20 (fan level) / dword24 (PWM duty) geometry is proven for the V2
    // stamp only; a V1-accepted driver must not get V2 offsets decoded into
    // its payload.
    let status_fields_proven = status_stamp == NV_GPU_FAN_COOLER_STATUS_MAGIC;
    let mut out = Vec::new();
    for k in 0..32u32 {
        if mask & (1 << k) == 0 {
            continue;
        }
        let base = k as usize * NV_GPU_FAN_COOLER_ENTRY_STRIDE;
        let max_off = base + NV_GPU_FAN_COOLER_OFF_MAX_RPM + 4;
        // The highest status field we decode is ST_PWM (dword 24); the
        // ST_LEVEL (dword 20) read is covered by the same bounds check.
        let st_off = base + NV_GPU_FAN_COOLER_OFF_ST_PWM + 4;
        if max_off > ctrl.len() || st_off > status.len() {
            continue;
        }
        let level = read_u32(status, base + NV_GPU_FAN_COOLER_OFF_ST_LEVEL);
        let pwm = read_u32(status, base + NV_GPU_FAN_COOLER_OFF_ST_PWM);
        out.push(PrivateCoolerInfo {
            index: k,
            cooler_type: read_u32(ctrl, base + NV_GPU_FAN_COOLER_OFF_TYPE),
            min: read_u32(ctrl, base + NV_GPU_FAN_COOLER_OFF_MIN_RPM),
            max: read_u32(ctrl, base + NV_GPU_FAN_COOLER_OFF_MAX_RPM),
            current: read_u32(status, base + NV_GPU_FAN_COOLER_OFF_ST_CURRENT),
            current_level_percent: status_fields_proven.then(|| q16_16_percent(level)),
            current_pwm_percent: status_fields_proven.then(|| q16_16_percent(pwm)),
        });
    }
    out
}

/// Per-cooler info aggregated from the private FanCoolers family (NDA):
/// GetInfo (mask) + GetControl (type/min/max) + GetStatus (current speed,
/// fan level, PWM duty). RE'd from ref tool 2's pollFanSpeed. NOTE the speed
/// fields are in the DRIVER's scale — on some GPUs (2070 desktop observed)
/// that grid is the normalized 0..65536 duty scale, not physical RPM.
/// `current_level_percent` is the tach/public fan-speed level (status dword
/// 20, Q16.16, matches public ClientFanCoolersGetStatus level and NVML
/// fan.speed); `current_pwm_percent` is the distinct raw PWM duty (status
/// dword 24, Q16.16) and can legitimately differ from the fan-speed level.
/// Both are `None` when the accepted GetStatus stamp is the V1 magic (its
/// payload geometry is unproven — magic/size level only).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PrivateCoolerInfo {
    pub index: u32,
    /// 0=active, 1=pwm, 2=pwm-tach
    pub cooler_type: u32,
    /// Driver-scale minimum (see struct doc).
    pub min: u32,
    /// Driver-scale maximum.
    pub max: u32,
    /// Current speed in the same driver scale (status dword 19).
    pub current: u32,
    /// Current fan-speed level in percent (status dword 20 Q16.16 × 100 /
    /// 65536, clamped). Cross-checkable against public ClientFanCoolersGetStatus
    /// / NVML fan speed.
    /// `None` when the accepted GetStatus stamp is the V1 magic: only that
    /// stamp's magic/size are proven (live verification was magic/size-level
    /// on a fanless GB10), so the V2 dword-20/24 geometry must not be read
    /// into a V1 payload.
    pub current_level_percent: Option<u32>,
    /// Current PWM duty in percent (status dword 24 Q16.16 × 100 / 65536,
    /// clamped). Distinct from `current_level_percent`. `None` on the V1
    /// GetStatus stamp (unproven payload geometry).
    pub current_pwm_percent: Option<u32>,
}

/// Result of a `set_fan_rpm` call (private FanCoolerSetControl NDA 0xEB44E8AA).
/// RE'd from ref tool 2's setFanSim. `cooler_type`: 0=active, 1=pwm, 2=pwm-tach.
/// `applied_rpm` is `None` when simulation was disabled.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SetFanRpmResult {
    pub cooler_index: u32,
    pub cooler_type: u32,
    pub min_rpm: u32,
    pub max_rpm: u32,
    pub applied_rpm: Option<u32>,
}

/// Result of a `set_fan_percent` call (percent → 0..65536 duty on the
/// FanCoolerSetControl simulation surface).
/// `applied_percent` is `None` when simulation was disabled.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SetFanPercentResult {
    pub cooler_index: u32,
    /// 0=active, 1=pwm, 2=pwm-tach
    pub cooler_type: u32,
    pub applied_percent: Option<u32>,
}

/// One cooler slot of the control block, as handed to the
/// `fan_cooler_rmw` patch/build closures.
struct FanCoolerSlot {
    index: u32,
    cooler_type: u32,
    min_rpm: u32,
    max_rpm: u32,
}

// ── Legacy PerfLimits family (IDs 0xE63AE22B / 0xEFCEDD1F / 0x32CA4983) ──
// These direct wrappers are a different family from the newer nvPerf
// `NvAPI_GPU_PerfPerfLimits*` wrappers (IDs 0x4D2C0A9C / 0x0B62B9E2 /
// 0xA59BE705 / 0x8159B63F; stamps 0x18FA4/0x32308/0x33D34/0x227D90/...).
// 621.40 handler gates prove the constants below are current for the legacy
// family: GetInfo `0x1802962A0` requires exact magic 0x1300C (0x300C B);
// GetStatus `0x180297630` and SetStatus `0x180296760` accept 0x6642C among
// their legacy tiers, whose branch uses entry base +0x2C and stride 0x464
// (256 entries -> 0x4642C B caller buffer).
// RE'd from ref tool 2's setGpcClock (sub_140023FE0) / isPStateLocked
// (sub_14002C8E0). Entry stride 0x464; entry0 data @ +0x2C, entry1 @ +0x490.
pub(super) const PERF_LIMITS_MAGIC: u32 = 0x6642C;
pub(super) const PERF_LIMITS_SIZE: usize = 0x4642C;
pub(super) const PERF_LIMITS_OFF_COUNT: usize = 0x08;
pub(super) const PERF_LIMITS_ENTRY_STRIDE: usize = 0x464;
pub(super) const PERF_LIMITS_ENTRY0_BASE: usize = 0x2C; // entry0 type_marker
pub(super) const PERF_LIMITS_ENTRY1_BASE: usize = 0x490; // = 0x2C + 0x464
pub(super) const PERF_LIMITS_OFF_TYPE: usize = 0x00; // rel to entry base
pub(super) const PERF_LIMITS_OFF_ENABLE: usize = 0x30; // rel to entry base
pub(super) const PERF_LIMITS_OFF_FREQ: usize = 0x58; // rel to entry base
pub(super) const PERF_LIMITS_OFF_LOCKED: usize = 0x458; // rel to entry base (GET only; struct+0x484)
/// Linux-620 shim GetStatus marker dword (live: every entry carries 0x20 at
/// entry+0x45c = struct+0x488 for entry0; Windows-RE offsets are all zero).
pub(super) const PERF_LIMITS_OFF_SHIM_MARKER: usize = 0x45C;
/// Count seed the Linux shim requires for GetStatus (live: count=245=0xF5;
/// a mismatched count returns -5 INVALID_ARGUMENT).
pub(super) const PERF_LIMITS_SHIM_COUNT_SEED: u32 = 0xF5;
/// GetInfo 0x1300C ASCII table geometry (live GB10): 12-byte header then
/// `count` 48-byte records {4 raw u32 fields, 16-byte ASCII name, 16 pad}.
pub(super) const PERF_LIMITS_INFO_ASCII_BASE: usize = 0x0C;
pub(super) const PERF_LIMITS_INFO_ASCII_STRIDE: usize = 0x30;
pub(super) const PERF_LIMITS_INFO_ASCII_NAME_OFF: usize = 0x10;
pub(super) const PERF_LIMITS_INFO_ASCII_NAME_LEN: usize = 0x20;
// SET type markers (entry0=max, entry1=min).
pub(super) const PERF_LIMITS_TYPE_MAX: u32 = 0x58;
pub(super) const PERF_LIMITS_TYPE_MIN: u32 = 0x5B;
pub(super) const PERF_LIMITS_ENABLE_APPLY: u32 = 2;
pub(super) const PERF_LIMITS_ENABLE_RESET: u32 = 0;
// ── Legacy PerfLimits medium-struct (GetInfo, magic 0x1300C) ──
// Exact gate at 621.40 handler 0x1802962A0 (`*a2 == 0x1300C`). Not to be
// confused with PerfPerfLimitsGetInfo stamps 0x18FA4 / 0x32308.
pub(super) const PERF_LIMITS_INFO_MAGIC: u32 = 0x1300C;
pub(super) const PERF_LIMITS_INFO_SIZE: usize = 0x300C;
pub(super) const PERF_LIMITS_INFO_OFF_COUNT: usize = 0x08;

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Clone, PartialOrd, Ord, PartialEq, Eq, Hash)]
pub struct VfpInfo {
    pub domains: ClockDomainInfo,
    pub mask: VfpMask,
}

impl VfpInfo {
    pub fn iter<'s>(&'s self, domain: ClockDomain) -> impl Iterator<Item = usize> + 's {
        self.domains
            .get(domain)
            .into_iter()
            .flat_map(|d| d.vfp_index.range().filter(|&i| self.mask.mask.get_bit(i)))
    }

    pub fn index<'s, 'a, T: 'static>(
        &'s self,
        domain: ClockDomain,
        entries: &'a [T],
    ) -> impl Iterator<Item = (usize, &'a T)> + 's
    where
        'a: 's,
    {
        self.iter(domain).map(move |i| (i, &entries[i]))
    }

    pub fn index_mut<'s, 'a, T: 'static>(
        &'s self,
        domain: ClockDomain,
        entries: &'a mut [T],
    ) -> impl Iterator<Item = (usize, &'a mut T)> + 's
    where
        'a: 's,
    {
        let mut entries = entries.iter_mut().enumerate();
        self.iter(domain).map(move |i| {
            loop {
                match entries.next() {
                    None => panic!("entries out of range of {:?}", self),
                    Some((ei, _)) if ei < i => (),
                    Some(t) => break t,
                }
            }
        })
    }
}

/// One temperature→RPM point of a GPU fan curve (`ClientFanPolicies` table,
/// structure magic `0x200DC`). RE'd from ref tool 2's `DialogFanCurve` pane:
/// the dialog edits three monotonic (temp, RPM) pairs per curve slot, and the
/// driver's Set handler rejects non-strictly-increasing input with -5.
#[derive(Clone, Copy, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct FanCurvePoint {
    /// input temperature in °C (stored in the driver struct as Q8.8, ×256)
    pub temp_c: u16,
    /// target fan speed in RPM (stored Q16, ×65536/100)
    pub rpm: u32,
}

/// One per-fan-policy enable flag from the legacy `0x10038` table (see
/// [`PhysicalGpu::fan_policy_flags`]). The V1 surface carries enable bits,
/// not curve points.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct FanPolicyFlag {
    /// driver-side policy identifier (echoed by GET, resolved by SET)
    pub policy_id: u32,
    /// enable flag (SET consumes bit 0)
    pub enabled: bool,
}

/// A single fan-curve slot as reported by [`PhysicalGpu::fan_curves`] /
/// targeted by [`PhysicalGpu::set_fan_curve`]. The table holds up to 4 slots
/// (ref tool 2's runtime "Next Curve" cycles `(idx + 1) % count`); `count` — the
/// table's first byte after the magic — is the authoritative curve count.
#[derive(Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct FanCurve {
    /// curve slot index
    pub index: u8,
    /// 3 monotonic (temperature, RPM) points
    pub points: Vec<FanCurvePoint>,
}

/// Result of [`PhysicalGpu::fan_curves_detailed`]: the curve table plus
/// truthful support/layout metadata so callers never render an absent or
/// legacy-only fan-policy surface as a supported empty curve list.
#[derive(Clone, Debug)]
pub struct FanCurvesInfo {
    /// Decoded curve slots (empty unless `layout` is `v2_4slot`/`v2_1slot`).
    pub curves: Vec<FanCurve>,
    /// True only when a V2 curve table was actually read.
    pub supported: bool,
    /// `"v2_4slot"` (0x200DC), `"v2_1slot"` (0x2004C), `"legacy_v1"`
    /// (0x10038 policy-ID/enable-flag table, no curve points), or `"none"`.
    pub layout: &'static str,
    /// Human-readable reason when `supported` is false. Owned because
    /// driver error text may be embedded in the degradation reason.
    pub reason: Option<String>,
    /// Legacy `0x10038` policy id/flags when `layout == "legacy_v1"`.
    pub legacy_flags: Vec<FanPolicyFlag>,
}

/// Apply public VFP point deltas through a snapshot-first state machine:
/// patch a COPY of `snapshot`, SET it, read back, and on mismatch restore the
/// UNPATCHED snapshot. A failed restore is propagated as
/// [`crate::Error::RollbackFailed`] instead of being swallowed. Split out so
/// rollback ordering/fault handling can be unit-tested without a driver.
fn apply_vfp_table_checked(
    snapshot: &clock::undocumented::NV_GPU_CLOCK_CLIENT_CLK_VF_POINTS_CONTROL,
    updates: &[(usize, Kilohertz2Delta)],
    mut set: impl FnMut(
        &clock::undocumented::NV_GPU_CLOCK_CLIENT_CLK_VF_POINTS_CONTROL,
    ) -> crate::Result<()>,
    mut read: impl FnMut() -> crate::Result<
        clock::undocumented::NV_GPU_CLOCK_CLIENT_CLK_VF_POINTS_CONTROL,
    >,
) -> crate::Result<()> {
    const MAX_PUBLIC_VFP_POINTS: usize = 255;
    let mut data = *snapshot;
    for &(i, delta) in updates {
        trace!("gpu.set_vfp_table({:?}, {:?})", i, delta);
        if i < MAX_PUBLIC_VFP_POINTS {
            data.points[i].freqDeltaKHz = delta.0 / 2;
            data.mask.set_bit(i);
        }
    }
    set(&data)?;
    if updates.is_empty() {
        return Ok(());
    }
    let verify = read()?;
    let retained = updates.iter().all(|&(i, delta)| {
        i < MAX_PUBLIC_VFP_POINTS && verify.points[i].freqDeltaKHz == delta.0 / 2
    });
    if retained {
        return Ok(());
    }
    let mismatch = crate::Error::Nvapi(crate::NvapiError::new(
        sys::Api::NvAPI_GPU_ClockClientClkVfPointsSetControl,
        Status::NotSupported,
    ));
    match set(snapshot) {
        Ok(()) => Err(mismatch),
        Err(restore_err) => {
            warn!("set_vfp_table: readback mismatch and rollback failed: {restore_err}");
            Err(rollback_failed(restore_err))
        }
    }
}

/// Wrap a restore/rollback failure so callers can distinguish "write did not
/// stick" from "GPU may still hold the partially-applied write".
fn rollback_failed<E: Into<crate::Error>>(err: E) -> crate::Error {
    crate::Error::RollbackFailed(Box::new(err.into()))
}

/// Run a restore SET and translate its status into a propagated
/// [`crate::Error::RollbackFailed`].
fn restore_set_status(nvid: sys::Api, status: sys::NvAPI_Status) -> crate::Result<()> {
    crate::status_result(nvid, status).map_err(|e| rollback_failed(crate::Error::from(e)))
}

/// Export the five Rated-TDP status mode dwords in the documented driver
/// fill order. The Rust struct fields are memory-sequential (+16,+20,+24,
/// +28,+32) while the 621.40 handler 0x1802B3320 fills the driver array
/// into +16,+32,+20,+28,+24, so logical array slots are `[mode_0, mode_4,
/// mode_1, mode_3, mode_2]`.
fn rated_tdp_status_documented_slots(
    status: &clock::undocumented::NV_GPU_RATED_TDP_STATUS,
) -> [u32; 5] {
    [
        status.mode_0, // +16 <- array[0]
        status.mode_4, // +32 <- array[1]
        status.mode_1, // +20 <- array[2]
        status.mode_3, // +28 <- array[3]
        status.mode_2, // +24 <- array[4]
    ]
}

/// One decoded private ClkDomainsGetInfo record. `raw_type` is the driver
/// type dword (e.g. 15/12), `route_id` is the xOCD routing identity at
/// record+4 (unique per present domain).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct PrivateClkDomainRecord {
    bit: u32,
    raw_type: u32,
    route_id: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct PrivateClkDomainsInfo {
    mask: u32,
    records: Vec<PrivateClkDomainRecord>,
}

/// Conservative caller-buffer capacity for the two hidden ClkDomainsGetInfo
/// tiers whose declared low-16 sizes are far too small for their writes.
/// Covers the 0x506AC copy-out extent (0x106AC), the 0x70700 fixed-field
/// extent (0x10458) and the handler's type-0x10 sub-record loop worst case
/// (bit 31 + sub-mask bit 31: 31*0x830 + 68*31 + 396 + 4 = 0x1079C).
const CLK_DOMAINS_PRIVATE_HIDDEN_TIER_CAPACITY: usize = 0x11000;

/// Safe caller-buffer length for one private ClkDomainsGetInfo tier.
///
/// The modeled tiers' declared low-16 size exactly matches 32 bit-indexed
/// record slots. The unmodeled hidden tiers accept stamps whose low-16 size
/// field (0x06AC / 0x0700) is much smaller than what handler 0x37bf0 writes:
/// - 0x506AC copies present bit-indexed 0x830-byte records to caller
///   `0xac + bit*0x830`; a full mask reaches `0xac + 32*0x830 = 0x106AC`.
/// - 0x70700 writes directly into the caller buffer at the same `0x830`
///   stride; bit 31's fixed fields write up to
///   `31*0x830 + 0x684 + 4 = 0x10458`, and its type-0x10 sub-record loop
///   can reach `31*0x830 + 68*31 + 396 + 4 = 0x1079C`.
///
/// Use the conservative 0x11000 capacity for both rather than trusting the
/// declared low-16 size.
fn clk_domains_info_private_tier_buf_len(stamp: u32) -> Option<usize> {
    Some(match stamp {
        0x109D8 => 0x9D8,
        0x21624 => 0x1624,
        0x34128 => 0x4128,
        0x486AC => 0x86AC,
        0x506AC | 0x70700 => CLK_DOMAINS_PRIVATE_HIDDEN_TIER_CAPACITY,
        _ => return None,
    })
}

/// Decode a private ClkDomainsGetInfo response for the modeled capacity
/// tiers. Layouts recovered from the Linux 620 shim handler 0x37bf0:
///   stamp 0x109D8 (2520 B): record slots @0x58 stride 0x4c
///   stamp 0x21624 (5668 B): record slots @0xa4 stride 0xac
///   stamp 0x34128 (16680 B): record slots @0xa8 stride 0x204
///   stamp 0x486ac (34476 B): record slots @0xac stride 0x430
/// The handler advances its destination slot for every bit 0..32 regardless
/// of the mask bit, so slots are bit-indexed (absent bits leave zero holes;
/// present records are NOT compacted). Each present record starts with
/// `{raw_type u32, route_id u32}` and the mask lives at +8. Higher tiers
/// (0x506ac/0x70700) remain unmodeled and return None.
fn decode_private_clk_domains_info(stamp: u32, buf: &[u8]) -> Option<PrivateClkDomainsInfo> {
    if buf.len() < 0x20 || read_u32(buf, 0) != stamp {
        return None;
    }
    let mask = read_u32(buf, 8);
    if mask == 0 {
        return None;
    }
    let (base, stride) = match stamp {
        0x109D8 => (0x58usize, 0x4cusize),
        0x21624 => (0xa4, 0xac),
        0x34128 => (0xa8, 0x204),
        0x486ac => (0xac, 0x430),
        _ => return None,
    };
    let mut records = Vec::new();
    let mut seen_route = [false; 256];
    for bit in 0..32u32 {
        if mask & (1 << bit) == 0 {
            continue;
        }
        let off = base.checked_add((bit as usize).checked_mul(stride)?)?;
        if off + 8 > buf.len() {
            return None;
        }
        let raw_type = read_u32(buf, off);
        let route_id = read_u32(buf, off + 4);
        if raw_type == 0 || route_id > 255 || seen_route[route_id as usize] {
            return None;
        }
        seen_route[route_id as usize] = true;
        records.push(PrivateClkDomainRecord {
            bit,
            raw_type,
            route_id,
        });
    }
    Some(PrivateClkDomainsInfo { mask, records })
}

/// Fetch one cached VFE tier, invoking the reader only on a cache miss.
/// Keyed by capacity stamp; the cached value is cloned to the caller.
fn fetch_cached_tier<T: Clone>(
    cache: &mut BTreeMap<u32, T>,
    stamp: u32,
    fetch: impl FnOnce(u32) -> crate::Result<T>,
) -> crate::Result<T> {
    if let Some(hit) = cache.get(&stamp) {
        return Ok(hit.clone());
    }
    let value = fetch(stamp)?;
    cache.insert(stamp, value.clone());
    Ok(value)
}

/// Probe masks for the large PerfVfeVar GetControl tier, in order: the
/// VarGetInfo-published mask (when available), then the working 16-bit mask
/// 0xFFFF, then the historical all-ones probe. Deduplicated; each is a
/// 32-byte mask placed at `LARGE_MASK`.
fn vfe_large_probe_masks(preferred: Option<&[u8; 32]>) -> Vec<[u8; 32]> {
    let mut out: Vec<[u8; 32]> = Vec::new();
    if let Some(mask) = preferred {
        out.push(*mask);
    }
    let mut short = [0u8; 32];
    short[..4].copy_from_slice(&0xFFFFu32.to_le_bytes());
    if !out.contains(&short) {
        out.push(short);
    }
    let mut all = [0u8; 32];
    all[..4].copy_from_slice(&u32::MAX.to_le_bytes());
    if !out.contains(&all) {
        out.push(all);
    }
    out
}

/// Parse one PerfVfeVar GetControl response buffer for `stamp`. Large tier
/// (171976): count@+0x24, 160-byte records @+0x68 indexed by the echoed
/// 32-byte mask bit; an echoed empty mask/count (unsupported request bit) is
/// DataNotFound. Small tier (68300): count@+8, 88-byte records @+76.
fn parse_vfe_var_control(stamp: u32, buf: &[u8]) -> crate::Result<crate::clock::VfeVarControl> {
    use clock::undocumented::vfe_var_control as layout;
    if buf.len() < 4 || read_u32(buf, 0) != stamp {
        return Err(crate::Error::Nvapi(crate::NvapiError::new(
            sys::Api::NvAPI_GPU_PerfVfeVarGetControl,
            Status::IncompatibleStructVersion,
        )));
    }
    let large = stamp == layout::LARGE_MAGIC;
    let mut entries = Vec::new();
    let count;
    if large {
        if buf.len() < layout::LARGE_ENTRIES + layout::LARGE_STRIDE {
            return Err(crate::Error::Nvapi(crate::NvapiError::new(
                sys::Api::NvAPI_GPU_PerfVfeVarGetControl,
                Status::DataNotFound,
            )));
        }
        count = read_u32(buf, layout::LARGE_COUNT);
        let mask_bits: Vec<u32> = vfe_mask_bits(buf, layout::LARGE_MASK, layout::LARGE_MASK_LEN)
            .into_iter()
            .filter(|&bit| (bit as usize) < layout::MAX_ENTRIES)
            .collect();
        if mask_bits.is_empty() {
            return Err(crate::Error::Nvapi(crate::NvapiError::new(
                sys::Api::NvAPI_GPU_PerfVfeVarGetControl,
                Status::DataNotFound,
            )));
        }
        for &bit in &mask_bits {
            let base = layout::LARGE_ENTRIES + layout::LARGE_STRIDE * bit as usize;
            if base + layout::LARGE_STRIDE > buf.len() {
                continue;
            }
            let mut dwords = Vec::with_capacity(8);
            for k in 0..8 {
                dwords.push(read_u32(buf, base + 4 * k));
            }
            if dwords.iter().any(|&d| d != 0) {
                entries.push(crate::clock::VfeVarControlEntry { index: bit, dwords });
            }
        }
        if entries.is_empty() {
            return Err(crate::Error::Nvapi(crate::NvapiError::new(
                sys::Api::NvAPI_GPU_PerfVfeVarGetControl,
                Status::DataNotFound,
            )));
        }
    } else {
        // The small tier reads COUNT@+8 (needs ≥12 bytes) before the
        // per-entry bounds check below can protect the loop — a truncated
        // 4..12-byte buffer must refuse here, not panic in read_u32.
        if buf.len() < layout::COUNT + 4 {
            return Err(crate::Error::Nvapi(crate::NvapiError::new(
                sys::Api::NvAPI_GPU_PerfVfeVarGetControl,
                Status::DataNotFound,
            )));
        }
        count = read_u32(buf, layout::COUNT);
        let n = (count as usize).min(layout::MAX_ENTRIES);
        for i in 0..n {
            let base = layout::ENTRIES + layout::STRIDE * i;
            if base + layout::STRIDE > buf.len() {
                break;
            }
            let mut dwords = Vec::with_capacity(8);
            for k in 0..8 {
                dwords.push(read_u32(buf, base + 4 * k));
            }
            if dwords.iter().any(|&d| d != 0) {
                entries.push(crate::clock::VfeVarControlEntry {
                    index: i as u32,
                    dwords,
                });
            }
        }
        // Small tier may legitimately have no nonzero records (static
        // projection); the stamp/count echo above is the validity gate.
        if entries.is_empty() && count == 0 {
            return Err(crate::Error::Nvapi(crate::NvapiError::new(
                sys::Api::NvAPI_GPU_PerfVfeVarGetControl,
                Status::DataNotFound,
            )));
        }
    }
    Ok(crate::clock::VfeVarControl {
        stamp,
        count,
        entries,
    })
}

/// Parse one PerfVfeVar GetInfo response buffer. Both the 70344 tier and the
/// large 3118440 tier carry a 32-byte (256-bit) selection mask at +4; the
/// old small-tier decoder read only 4 bytes and silently dropped every mask
/// bit >= 32. The echoed stamp at +0 must match `stamp`.
///
/// Payload windows are verified against the **Linux 580** shim (not a
/// platform-generic layout claim):
/// - large 3118440 tier: type dword at record+296 (`LARGE_TYPE`), populated
///   payload fields starting at record+0x234 (`LARGE_PAYLOAD`) per handler
///   `0x5e670`; the old payload@296+4k read only saw [type, 0, ...] because
///   0x12C..0x143 is never written.
/// - small 70344 tier: type at entry+0 (`TYPE`), populated payload slots
///   from entry+0x24 (`PAYLOAD`) per converter `0x5b0d0`; entry+4..35 is
///   zero. The small-tier entry geometry itself was pinned on R610.74, while
///   the payload offset is the 580-verified contract (module docs in
///   `sys::gpu::clock::undocumented::vfe_var_info`).
///
/// No OS/driver gating is applied: the verified offsets replace reads of
/// never-written zero bytes, and the echoed stamp + per-entry bounds checks
/// remain the gate. Mask bits >= `MAX_ENTRIES` (255) are ignored, matching
/// [`NV_PERF_VFE_VAR_INFO::mask_bit`].
fn parse_vfe_var_info(stamp: u32, buf: &[u8]) -> crate::Result<crate::clock::VfeVarInfo> {
    use clock::undocumented::vfe_var_info as layout;
    if buf.len() < 4 {
        return Err(crate::Error::Nvapi(crate::NvapiError::new(
            sys::Api::NvAPI_GPU_PerfVfeVarGetInfo,
            Status::InvalidArgument,
        )));
    }
    if read_u32(buf, 0) != stamp {
        return Err(crate::Error::Nvapi(crate::NvapiError::new(
            sys::Api::NvAPI_GPU_PerfVfeVarGetInfo,
            Status::IncompatibleStructVersion,
        )));
    }
    let large = stamp == layout::LARGE_MAGIC;
    let (mask_off, mask_len) = if large {
        (layout::LARGE_MASK, layout::LARGE_MASK_LEN)
    } else {
        (layout::MASK, layout::MASK_LEN)
    };
    let mask_bits: Vec<u32> = vfe_mask_bits(buf, mask_off, mask_len)
        .into_iter()
        .filter(|&bit| (bit as usize) < layout::MAX_ENTRIES)
        .collect();
    if mask_bits.is_empty() {
        return Err(crate::Error::Nvapi(crate::NvapiError::new(
            sys::Api::NvAPI_GPU_PerfVfeVarGetInfo,
            Status::DataNotFound,
        )));
    }
    let (entries_base, stride, type_off, payload_off) = if large {
        (
            layout::LARGE_ENTRIES,
            layout::LARGE_STRIDE,
            layout::LARGE_TYPE,
            layout::LARGE_PAYLOAD,
        )
    } else {
        (
            layout::ENTRIES,
            layout::STRIDE,
            layout::TYPE,
            layout::PAYLOAD,
        )
    };
    let mut entries = Vec::new();
    for &bit in &mask_bits {
        let Some(rel) = (bit as usize).checked_mul(stride) else {
            continue;
        };
        let Some(base) = entries_base.checked_add(rel) else {
            continue;
        };
        let Some(type_end) = base.checked_add(type_off).and_then(|o| o.checked_add(4)) else {
            continue;
        };
        if type_end > buf.len() {
            continue;
        }
        let ty = read_u32(buf, base + type_off) as i32;
        if ty == 0 {
            continue;
        }
        let mut dwords = Vec::with_capacity(8);
        for k in 0..8 {
            let Some(off) = base
                .checked_add(payload_off)
                .and_then(|o| o.checked_add(4 * k))
            else {
                break;
            };
            let Some(end) = off.checked_add(4) else {
                break;
            };
            if end > buf.len() {
                break;
            }
            dwords.push(read_u32(buf, off));
        }
        entries.push(crate::clock::VfeVarInfoEntry {
            index: bit,
            entry_type: ty,
            dwords,
        });
    }
    Ok(crate::clock::VfeVarInfo {
        stamp,
        entries_decoded: true,
        mask_bits,
        entries,
    })
}

/// Parse one PerfVfeEqu GetInfo buffer using the per-stamp 621.01 geometry.
fn parse_vfe_equ_info(stamp: u32, buf: &[u8]) -> Option<crate::clock::VfeEquInfo> {
    use clock::undocumented::{vfe_equ_info, vfe_tiers};
    let geo = vfe_tiers::equ_info_geometry(stamp)?;
    if buf.len() < geo.entries_base || read_u32(buf, 0) != stamp {
        return None;
    }
    let mask_bits = vfe_mask_bits(buf, vfe_equ_info::MASK, geo.mask_len);
    if mask_bits.is_empty() {
        return None;
    }
    let small = stamp == vfe_equ_info::MAGIC;
    let mut entries = Vec::new();
    for &idx in &mask_bits {
        if idx as usize >= geo.max_entries {
            continue;
        }
        let base = geo.entries_base + geo.stride * idx as usize;
        if base + geo.stride > buf.len() {
            continue;
        }
        let t = read_u32(buf, base);
        if t == 0 {
            continue;
        }
        let (b4, w6, b8, w42, w44) = if small {
            (
                buf[base + vfe_equ_info::SMALL_B4],
                u16::from(buf[base + vfe_equ_info::SMALL_W6]),
                buf[base + vfe_equ_info::SMALL_B8],
                u16::from(buf[base + vfe_equ_info::SMALL_W42]),
                u16::from(buf[base + vfe_equ_info::SMALL_W44]),
            )
        } else {
            (
                buf[base + vfe_equ_info::B4],
                u16::from_le_bytes(
                    buf[base + vfe_equ_info::W6..base + vfe_equ_info::W6 + 2]
                        .try_into()
                        .ok()?,
                ),
                buf[base + vfe_equ_info::B8],
                u16::from_le_bytes(
                    buf[base + vfe_equ_info::W42..base + vfe_equ_info::W42 + 2]
                        .try_into()
                        .ok()?,
                ),
                u16::from_le_bytes(
                    buf[base + vfe_equ_info::W44..base + vfe_equ_info::W44 + 2]
                        .try_into()
                        .ok()?,
                ),
            )
        };
        let mut dwords = Vec::with_capacity(8);
        for k in 0..8 {
            if base + 4 * k + 4 > buf.len() {
                break;
            }
            dwords.push(read_u32(buf, base + 4 * k));
        }
        entries.push(crate::clock::VfeEquInfoEntry {
            index: idx,
            entry_type: t,
            b4,
            w6,
            b8,
            w42,
            w44,
            dwords,
        });
    }
    Some(crate::clock::VfeEquInfo {
        stamp,
        entries_decoded: true,
        mask_bits,
        entries,
    })
}

/// Parse one PerfVfeEqu GetControl buffer using the per-stamp 621.01
/// geometry. Returns None for a status-0 skeleton (empty mask or no payload).
fn parse_vfe_equ_control(stamp: u32, buf: &[u8]) -> Option<crate::clock::VfeEquControl> {
    use clock::undocumented::{vfe_equ_control, vfe_tiers};
    let geo = vfe_tiers::equ_control_geometry(stamp)?;
    if buf.len() < geo.entries_base || read_u32(buf, 0) != stamp {
        return None;
    }
    let mask_bits = vfe_mask_bits(buf, vfe_equ_control::MASK, geo.mask_len);
    if mask_bits.is_empty() {
        return None;
    }
    let payload_nz = buf[geo.entries_base..]
        .as_chunks::<4>()
        .0
        .iter()
        .any(|c| u32::from_le_bytes(*c) != 0);
    if !payload_nz {
        return None;
    }
    let mut entries = Vec::new();
    for &idx in &mask_bits {
        if idx as usize >= geo.max_entries {
            continue;
        }
        let base = geo.entries_base + geo.stride * idx as usize;
        if base + geo.stride > buf.len() {
            continue;
        }
        let t = read_u32(buf, base + vfe_equ_control::TYPE);
        if t == 0 {
            continue;
        }
        let mut dwords = Vec::with_capacity(8);
        for k in 0..8 {
            if base + 4 * k + 4 > buf.len() {
                break;
            }
            dwords.push(read_u32(buf, base + 4 * k));
        }
        entries.push(crate::clock::VfeEquControlEntry {
            index: idx,
            type_raw: t,
            dwords,
        });
    }
    if entries.is_empty() {
        return None;
    }
    Some(crate::clock::VfeEquControl {
        stamp,
        mask_bits,
        entries,
    })
}

/// Whether every bit of an EquInfo mask fits in the EquControl tier's mask
/// width (no silent truncation of high bits).
fn vfe_control_mask_fits_info_bits(info_bits: &[u32], control_stamp: u32) -> bool {
    use clock::undocumented::vfe_tiers;
    vfe_tiers::equ_control_geometry(control_stamp).is_some_and(|geo| {
        // A tier cannot carry more bits than its mask width OR its entry
        // slot capacity (the 32B tiers hold 255 slots even though the mask
        // is 256 bits; bit 255 is ignored by the 621.01 converter).
        let width = vfe_tiers::equ_control_mask_bits(geo).min(geo.max_entries);
        info_bits.iter().all(|&b| (b as usize) < width)
    })
}

/// Decode a per-tier selection mask (`mask_len` bytes, multiple of 4) at
/// `mask_off` into set bit indices.
fn vfe_mask_bits(buf: &[u8], mask_off: usize, mask_len: usize) -> Vec<u32> {
    let mut out = Vec::new();
    for dw in 0..mask_len / 4 {
        let off = mask_off + 4 * dw;
        if off + 4 > buf.len() {
            break;
        }
        let w = read_u32(buf, off);
        if w == 0 {
            continue;
        }
        for b in 0..32u32 {
            if w & (1u32 << b) != 0 {
                out.push(dw as u32 * 32 + b);
            }
        }
    }
    out
}

/// Inverse of [`vfe_mask_bits`] into a fixed 1024-byte mask buffer (exact
/// bits, never expanded to u32::MAX).
fn vfe_mask_bytes_from_bits(bits: &[u32]) -> [u8; 1024] {
    let mut out = [0u8; 1024];
    for &bit in bits {
        let dw = (bit / 32) as usize;
        if dw < 256 {
            let cur = u32::from_le_bytes(out[4 * dw..4 * dw + 4].try_into().unwrap());
            let next = cur | (1u32 << (bit % 32));
            out[4 * dw..4 * dw + 4].copy_from_slice(&next.to_le_bytes());
        }
    }
    out
}

/// Little-endian u32 write at a byte offset (heap-backed NVAPI struct helper).
#[inline]
fn write_u32(buf: &mut [u8], off: usize, v: u32) {
    buf[off..off + 4].copy_from_slice(&v.to_ne_bytes());
}

/// Exact V2 capacity required by the 621.40 `GetVbiosImage` handler
/// (stamp 0x20010; any other size returns -174 before RM).
const VBIOS_IMAGE_V2_EXACT_CAP: usize = 1_024_000;

/// Ordered capacities to attempt: the 621.40 exact V2 size first, then the
/// historical descending rungs for drivers with larger/variable snapshots.
fn vbios_image_attempt_caps() -> Vec<usize> {
    let mut caps = Vec::with_capacity(VBIOS_IMAGE_CAP_LADDER.len() + 1);
    caps.push(VBIOS_IMAGE_V2_EXACT_CAP);
    caps.extend(
        VBIOS_IMAGE_CAP_LADDER
            .iter()
            .copied()
            .filter(|&cap| cap != VBIOS_IMAGE_V2_EXACT_CAP),
    );
    caps
}

/// Descending buffer-capacity ladder for `NvAPI_GPU_GetVbiosImage`. Largest
/// first so a driver that accepts 4 MiB returns the full image; intermediate
/// rungs cover the kernel handler's per-version size cap (GA106 rejected
/// 4 MiB while RM's full extraction was 563,200 B; Blackwell's legacy+E0
/// chain is ~1.1 MB). The historical 1,024,000 rung stays for old shims.
const VBIOS_IMAGE_CAP_LADDER: &[usize] = &[
    4 * 1024 * 1024,
    3 * 1024 * 1024,
    5 * 512 * 1024,
    2 * 1024 * 1024,
    2_048_000,
    3 * 512 * 1024,
    5 * 256 * 1024,
    1_048_576,
    1_024_000,
    3 * 256 * 1024,
    2 * 256 * 1024,
    256 * 1024,
    64 * 1024,
];

/// Structural validation report for a validated VBIOS image.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VbiosImageValidation {
    /// PCI vendor ID from the NVIDIA legacy PCIR image (0x10de).
    pub legacy_vendor: u16,
    /// PCI device ID from the NVIDIA legacy PCIR image.
    pub legacy_device: u16,
    /// Legacy image start offset in the returned bytes (always 0 on success).
    pub legacy_offset: usize,
    /// Number of contiguous chain images (legacy + EFI + NPDS data images).
    pub chain_len: usize,
    /// PCIR images in the chain (legacy + EFI).
    pub pci_image_count: usize,
    /// NPDS data images in the chain (0xE0/0x70).
    pub npds_image_count: usize,
    /// Every chain image has additive checksum 0.
    pub checksums_ok: bool,
    /// The chain ends on an image carrying the last-image flag.
    pub complete: bool,
}

/// Decoded V1 VBIOS security info (`NvAPI_GPU_GetVbiosSecurityInfo`,
/// stamp 0x1000C). The 12-byte payload is not an opaque bitmask: bytes +4..+8
/// hold status/mode/day/month and +8 holds the year. `flags` preserves the
/// raw +4 dword exactly.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct VbiosSecurityInfo {
    pub flags: u32,
    /// Security status byte (handler switches 1..6; 0 = unspecified).
    pub status: u8,
    /// Security mode byte (0..2; V1 mode 3 is coerced to 2 on stamps <0x31014).
    pub mode: u8,
    /// Day of month (0..31; 0 = unset).
    pub day: u8,
    /// Month (1..12; 0 = unset).
    pub month: u8,
    /// Year from the +8 word (0 = unset).
    pub year: u16,
}

impl VbiosSecurityInfo {
    pub fn decode(flags: u32, year_word: u32) -> Self {
        let b = flags.to_le_bytes();
        Self {
            flags,
            status: b[0],
            mode: b[1],
            day: b[2],
            month: b[3],
            year: (year_word & 0xFFFF) as u16,
        }
    }

    /// `YYYY-MM-DD` when the driver filled a plausible date, else None.
    pub fn date_string(&self) -> Option<String> {
        format_security_date(self.day, self.month, self.year)
    }
}

fn format_security_date(day: u8, month: u8, year: u16) -> Option<String> {
    if (2000..=2200).contains(&year) && (1..=12).contains(&month) && (1..=31).contains(&day) {
        Some(format!("{year:04}-{month:02}-{day:02}"))
    } else {
        None
    }
}

/// Decoded V2 VBIOS security info (`NvAPI_GPU_GetVbiosSecurityInfo`,
/// stamp 0x21010). Adds the second handler-local date and the RM block slot-1
/// string (`escDataOEMInfo`); field semantics for the dates/string beyond the
/// neutral API layout are not proven.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VbiosSecurityInfoV2 {
    pub flags: u32,
    pub status: u8,
    pub mode: u8,
    pub day: u8,
    pub month: u8,
    pub year: u16,
    pub second_day: u8,
    pub second_month: u8,
    pub second_year: u16,
    /// RM block slot 1 (`escDataOEMInfo`, 4096-byte NUL-terminated field).
    pub esc_data_oem_info: String,
}

impl VbiosSecurityInfoV2 {
    fn decode(wire: &sys::gpu::NV_GPU_VBIOS_SECURITY_INFO_V2) -> Self {
        Self {
            flags: u32::from_le_bytes([wire.status, wire.mode, wire.day, wire.month]),
            status: wire.status,
            mode: wire.mode,
            day: wire.day,
            month: wire.month,
            year: wire.year,
            second_day: wire.second_day,
            second_month: wire.second_month,
            second_year: wire.second_year,
            esc_data_oem_info: wire.esc_data_oem_info.to_string_lossy().into_owned(),
        }
    }

    pub fn date_string(&self) -> Option<String> {
        format_security_date(self.day, self.month, self.year)
    }

    pub fn second_date_string(&self) -> Option<String> {
        format_security_date(self.second_day, self.second_month, self.second_year)
    }
}

/// Decoded V3 VBIOS security info (`NvAPI_GPU_GetVbiosSecurityInfo`,
/// stamp 0x31014). Same fields as V2 plus the two trailing words derived from
/// internal subcommand 11 and auxiliary command 0x07000024.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VbiosSecurityInfoV3 {
    pub flags: u32,
    pub status: u8,
    /// Mode byte; V3 is the only stamp that preserves mode 3.
    pub mode: u8,
    pub day: u8,
    pub month: u8,
    pub year: u16,
    pub second_day: u8,
    pub second_month: u8,
    pub second_year: u16,
    /// RM block slot 1 (`escDataOEMInfo`, 4096-byte NUL-terminated field).
    pub esc_data_oem_info: String,
    /// Low 16 bits of internal subcommand 11 response (semantics unproven).
    pub subcmd11_low16: u16,
    /// High 16 bits of the first dword from auxiliary command 0x07000024
    /// (semantics unproven).
    pub aux_24_word: u16,
}

impl VbiosSecurityInfoV3 {
    fn decode(wire: &sys::gpu::NV_GPU_VBIOS_SECURITY_INFO_V3) -> Self {
        Self {
            flags: u32::from_le_bytes([wire.status, wire.mode, wire.day, wire.month]),
            status: wire.status,
            mode: wire.mode,
            day: wire.day,
            month: wire.month,
            year: wire.year,
            second_day: wire.second_day,
            second_month: wire.second_month,
            second_year: wire.second_year,
            esc_data_oem_info: wire.esc_data_oem_info.to_string_lossy().into_owned(),
            subcmd11_low16: wire.subcmd11_low16,
            aux_24_word: wire.aux_24_word,
        }
    }

    pub fn date_string(&self) -> Option<String> {
        format_security_date(self.day, self.month, self.year)
    }

    pub fn second_date_string(&self) -> Option<String> {
        format_security_date(self.second_day, self.second_month, self.second_year)
    }
}

/// Result of [`PhysicalGpu::vbios_security_info_ex`]: the newest accepted
/// `GetVbiosSecurityInfo` layout on this driver.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VbiosSecurityInfoEx {
    V1(VbiosSecurityInfo),
    V2(VbiosSecurityInfoV2),
    V3(VbiosSecurityInfoV3),
}

/// Validated VBIOS image read: bytes + rung metadata + chain validation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VbiosImage {
    /// The validated image bytes (truncated to the driver-reported length).
    pub bytes: Vec<u8>,
    /// Actual image length reported by the driver (`bytes.len()`).
    pub image_len: usize,
    /// Buffer capacity of the ladder rung that returned the image.
    pub cap: usize,
    /// First capacity requested by the ladder (1,024,000 on 621.40-class V2).
    pub requested_cap: usize,
    /// True when a rung larger than the accepted `cap` failed with
    /// `INSUFFICIENT_BUFFER` (driver-side larger-buffer cap detected).
    pub driver_capped: bool,
    /// Chain/identity/checksum validation report.
    pub validation: VbiosImageValidation,
}

#[derive(Debug, Clone, Copy)]
struct ScannedVbiosImage {
    start: usize,
    end: usize,
    npds: bool,
    vendor: u16,
    device: u16,
    image_type: u8,
    last: bool,
}

fn vbios_u16(data: &[u8], off: usize) -> Option<u16> {
    data.get(off..off + 2)
        .map(|b| u16::from_le_bytes([b[0], b[1]]))
}

/// Scan 512-byte-aligned PCIR (`55 AA`) and NPDS (`VN`) image headers with
/// the same bounds/overlap rules as core's `vbios::image_chain::scan_images`.
fn scan_vbios_images(data: &[u8]) -> Result<Vec<ScannedVbiosImage>, String> {
    if data.len() < 0x1A {
        return Err(format!(
            "image is too small for an expansion-ROM header ({} bytes)",
            data.len()
        ));
    }
    let mut images = Vec::new();
    for start in (0..=data.len() - 0x1A).step_by(512) {
        let npds = match &data[start..start + 2] {
            [0x55, 0xAA] => false,
            [b'V', b'N'] => true,
            _ => continue,
        };
        let magic: &[u8; 4] = if npds { b"NPDS" } else { b"PCIR" };
        let Some(hdr_rel) = vbios_u16(data, start + 0x18) else {
            continue;
        };
        let Some(header) = start.checked_add(hdr_rel as usize) else {
            return Err(format!("image header offset overflow at {start:#x}"));
        };
        // A payload byte pair that merely looks like a signature is not an
        // image: the pointer at +0x18 must land on the matching magic.
        if data.get(header..header + 4) != Some(magic.as_slice()) {
            continue;
        }
        if header < start + 0x1A || header + 0x18 > data.len() {
            return Err(format!("invalid image header bounds at {start:#x}"));
        }
        let header_size = vbios_u16(data, header + 0x0A).unwrap_or(0);
        let blocks = vbios_u16(data, header + 0x10).unwrap_or(0);
        let size = (blocks as usize).saturating_mul(512);
        let end = start.saturating_add(size);
        if header_size < 0x18
            || size == 0
            || end > data.len()
            || header + header_size as usize > end
        {
            return Err(format!(
                "truncated/invalid {} image at {start:#x}: declared {size} bytes (buffer {} bytes), header size {header_size:#x}",
                if npds { "NPDS" } else { "PCIR" },
                data.len()
            ));
        }
        let vendor = vbios_u16(data, header + 4).unwrap_or(0);
        let device = vbios_u16(data, header + 6).unwrap_or(0);
        let image_type = data[header + 0x14];
        let last = data[header + 0x15] & 0x80 != 0;
        images.push(ScannedVbiosImage {
            start,
            end,
            npds,
            vendor,
            device,
            image_type,
            last,
        });
    }
    images.sort_by_key(|i| i.start);
    for pair in images.windows(2) {
        if pair[0].end > pair[1].start {
            return Err(format!(
                "overlapping VBIOS images at {:#x} (ends {:#x}) and {:#x}",
                pair[0].start, pair[0].end, pair[1].start
            ));
        }
    }
    Ok(images)
}

/// Validate an expansion-ROM image chain: one NVIDIA legacy image at offset 0,
/// contiguous PCIR/EFI/NPDS chain with matching identity, last-image flag on
/// the final image, and additive checksum 0 on every chain image.
pub fn validate_vbios_image_bytes(
    data: &[u8],
    expected_pci: Option<(u16, u16)>,
) -> Result<VbiosImageValidation, String> {
    validate_vbios_image_bytes_mode(data, expected_pci, true)
}

/// Shared validator. `require_checksums=true` is the strict offline/write
/// contract; `false` is the live-read contract where active registry
/// romOverride fragments can flip live bytes without fixing the ROM
/// checksum. Structure/identity/chain checks stay strict in both modes.
fn validate_vbios_image_bytes_mode(
    data: &[u8],
    expected_pci: Option<(u16, u16)>,
    require_checksums: bool,
) -> Result<VbiosImageValidation, String> {
    let images = scan_vbios_images(data)?;
    let legacy_images: Vec<ScannedVbiosImage> = images
        .iter()
        .copied()
        .filter(|im| !im.npds && im.image_type == 0 && im.vendor == 0x10DE)
        .collect();
    if legacy_images.len() != 1 {
        return Err(format!(
            "expected exactly one NVIDIA (10de) legacy PCIR image, found {}",
            legacy_images.len()
        ));
    }
    let legacy = legacy_images[0];
    if legacy.start != 0 {
        return Err(format!(
            "NVIDIA legacy image starts at {:#x}, expected offset 0",
            legacy.start
        ));
    }
    if legacy.device == 0 {
        return Err("NVIDIA legacy image carries PCI device ID 0000".to_string());
    }
    if let Some((ev, ed)) = expected_pci {
        if ev != 0 && legacy.vendor != ev {
            return Err(format!(
                "legacy image PCI ID {:04x}:{:04x} does not match expected {:04x}:{:04x}",
                legacy.vendor, legacy.device, ev, ed
            ));
        }
        if ed != 0 && legacy.device != ed {
            return Err(format!(
                "legacy image PCI ID {:04x}:{:04x} does not match GPU {:04x}:{:04x}",
                legacy.vendor, legacy.device, ev, ed
            ));
        }
    }

    let mut chain: Vec<ScannedVbiosImage> = vec![legacy];
    loop {
        let cur = *chain.last().expect("chain seeded");
        let Some(next) = images.iter().copied().find(|im| im.start == cur.end) else {
            break;
        };
        if chain.len() >= images.len() {
            return Err(format!("VBIOS image chain cycle at {:#x}", next.start));
        }
        let identity_ok = if next.npds {
            if !matches!(next.image_type, 0xE0 | 0x70) {
                return Err(format!(
                    "unexpected NPDS image type {:#04x} at {:#x}",
                    next.image_type, next.start
                ));
            }
            next.vendor == 0x10DE
                && (next.device == 0 || (next.device & 0xFF80) == (legacy.device & 0xFF80))
        } else {
            if next.image_type != 3 {
                return Err(format!(
                    "unexpected PCIR code type {} at {:#x} after legacy image",
                    next.image_type, next.start
                ));
            }
            match (next.vendor, next.device) {
                (0, _) => true,
                (0x10DE, 0) => true,
                (0x10DE, d) => d == legacy.device || (d & 0xFF80) == (legacy.device & 0xFF80),
                _ => false,
            }
        };
        if !identity_ok {
            return Err(format!(
                "image at {:#x} PCI identity {:04x}:{:04x} disagrees with legacy {:04x}:{:04x}",
                next.start, next.vendor, next.device, legacy.vendor, legacy.device
            ));
        }
        chain.push(next);
    }
    let last = chain.last().expect("chain seeded");
    if !last.last {
        return Err(format!(
            "VBIOS image chain is incomplete/truncated: last image at {:#x} lacks last-image flag (chain length {}, data {} bytes)",
            last.start,
            chain.len(),
            data.len()
        ));
    }
    let mut bad_checks = Vec::new();
    for im in &chain {
        let sum = data[im.start..im.end]
            .iter()
            .fold(0u8, |acc, &b| acc.wrapping_add(b));
        if sum != 0 {
            bad_checks.push(format!("{:#x} (sum {sum:#04x})", im.start));
        }
    }
    let checksums_ok = bad_checks.is_empty();
    if require_checksums && !checksums_ok {
        return Err(format!(
            "VBIOS chain additive checksum invalid for image(s) {}",
            bad_checks.join(", ")
        ));
    }
    Ok(VbiosImageValidation {
        legacy_vendor: legacy.vendor,
        legacy_device: legacy.device,
        legacy_offset: legacy.start,
        chain_len: chain.len(),
        pci_image_count: chain.iter().filter(|im| !im.npds).count(),
        npds_image_count: chain.iter().filter(|im| im.npds).count(),
        checksums_ok,
        complete: true,
    })
}

/// Normalize one plausible TGP info-table row into the public range.
///
/// Sentinel filtering is uniform: `min_mw` drops the documented sentinel
/// values (notably GB10's `min=0` row and the 1001/5001 markers) instead of
/// rendering them as `0.0 W`; `max_mw` drops 5001000/1001000/0 and reports
/// `unbounded = true` whenever the max is absent by design. The default is
/// already validated non-sentinel by the row selector.
fn tgp_watt_range_from_row(policy_index: usize, mn: u32, def: u32, mx: u32) -> TgpWattRange {
    let clean_min = (!power_limit_raw_is_sentinel(mn) && mn != 1).then_some(mn);
    let clean_max = (!power_limit_raw_is_sentinel(mx)).then_some(mx);
    TgpWattRange {
        policy_index,
        policy_index_known: true,
        policy_index_source: TgpPolicyIndexSource::ScannedPolicyRow,
        raw_row_offset: None,
        min_mw: clean_min,
        default_mw: Some(def),
        max_mw: clean_max,
        unbounded: clean_max.is_none(),
    }
}

/// Result when GetInfo succeeded but no policy row looked plausible: never
/// invent an index. Preserve a usable driver-active index; otherwise mark the
/// index unknown explicitly.
fn tgp_watt_range_no_plausible_row(active: Option<usize>) -> TgpWattRange {
    match active {
        Some(i) => TgpWattRange {
            policy_index: i,
            policy_index_known: true,
            policy_index_source: TgpPolicyIndexSource::DriverActive,
            raw_row_offset: None,
            min_mw: None,
            default_mw: None,
            max_mw: None,
            unbounded: true,
        },
        None => TgpWattRange {
            policy_index: TGP_POLICY_INDEX_UNKNOWN,
            policy_index_known: false,
            policy_index_source: TgpPolicyIndexSource::Unavailable,
            raw_row_offset: None,
            min_mw: None,
            default_mw: None,
            max_mw: None,
            unbounded: true,
        },
    }
}

/// Result from the small-stamp (`0x612E4`) bounded pattern scan: the triplet
/// values are plausible, but the row's policy-table index mapping is
/// unmodeled. Report `policy_index` as unknown and identify the row by its
/// raw buffer byte offset instead of hardcoding index 2.
fn tgp_watt_range_from_pattern_scan(row_offset: usize, mn: u32, def: u32, mx: u32) -> TgpWattRange {
    let clean_min = (!power_limit_raw_is_sentinel(mn) && mn != 1).then_some(mn);
    let clean_max = (!power_limit_raw_is_sentinel(mx)).then_some(mx);
    TgpWattRange {
        policy_index: TGP_POLICY_INDEX_UNKNOWN,
        policy_index_known: false,
        policy_index_source: TgpPolicyIndexSource::UnindexedPatternScan,
        raw_row_offset: Some(row_offset),
        min_mw: clean_min,
        default_mw: Some(def),
        max_mw: clean_max,
        unbounded: clean_max.is_none(),
    }
}

/// Drop documented power sentinels from the D-Notifier table. An unpopulated
/// D2..D5 slot reads 0 (live GB10), and 1001000/5001000 are the same
/// unbounded markers the TGP range filters; expose all of them as "no cap
/// reported" (`None`) rather than `0 W`/`5001 W`.
fn clean_dnotify_power_mw(raw: Option<u32>) -> Option<u32> {
    raw.filter(|mw| !power_limit_raw_is_sentinel(*mw))
}

/// Parse and validate a raw PerfVfeVar SET_CONTROL block header.
///
/// Requires the full fixed struct size (so no header read can index past the
/// slice and the FFI call passes the driver's expected 68300-byte object),
/// the live-verified magic at +0, and returns the mask (+4) plus count (+8,
/// clamped to MAX_ENTRIES).
fn validate_vfe_var_control_raw_block(block: &[u8]) -> crate::Result<(u32, u32)> {
    use clock::undocumented::vfe_var_control as layout;
    if block.len() != layout::SIZE {
        return Err(crate::Error::ArgumentRange(Default::default()));
    }
    if read_u32(block, 0) != layout::MAGIC {
        return Err(crate::Error::ArgumentRange(Default::default()));
    }
    let mask = read_u32(block, layout::MASK);
    let count = read_u32(block, layout::COUNT).min(layout::MAX_ENTRIES as u32);
    Ok((mask, count))
}

/// Stack buffer aligned to 16 bytes for FFI writes into otherwise byte-only
/// structures. 16 exceeds every NVAPI wire struct alignment used here.
#[repr(C, align(16))]
struct AlignedBuffer<const N: usize>([u8; N]);

fn pstate_lock_status_is_unsupported(status: Status) -> bool {
    matches!(status, Status::NotSupported | Status::NoImplementation)
}

/// Little-endian u32 read at a byte offset (heap-backed NVAPI struct helper).
#[inline]
fn read_u32(buf: &[u8], off: usize) -> u32 {
    let mut b = [0u8; 4];
    b.copy_from_slice(&buf[off..off + 4]);
    u32::from_ne_bytes(b)
}

/// Parse a PerfLimits GetStatus buffer (magic 0x6642C, 287788 B). Windows-RE
/// fields are type/enable/freq/locked at entry+0/+0x30/+0x58/+0x458; the
/// Linux-620 shim populates only entry+0x45c (live 0x20) — detect that
/// layout and expose the raw marker alongside the parsed fields.
pub(super) fn parse_perf_limits_status(buf: &[u8]) -> Vec<PerfFreqCapEntry> {
    if buf.len() < PERF_LIMITS_ENTRY0_BASE {
        return Vec::new();
    }
    let n = (read_u32(buf, PERF_LIMITS_OFF_COUNT) as usize)
        .min((buf.len().saturating_sub(PERF_LIMITS_ENTRY0_BASE)) / PERF_LIMITS_ENTRY_STRIDE);
    let mut raw_entries = Vec::with_capacity(n);
    let mut shim_markers = 0usize;
    let mut windows_fields = 0usize;
    for k in 0..n {
        let base = PERF_LIMITS_ENTRY0_BASE + k * PERF_LIMITS_ENTRY_STRIDE;
        if base + PERF_LIMITS_OFF_SHIM_MARKER + 4 > buf.len() {
            break;
        }
        let type_marker = read_u32(buf, base + PERF_LIMITS_OFF_TYPE);
        let enable_raw = read_u32(buf, base + PERF_LIMITS_OFF_ENABLE);
        let freq_khz = read_u32(buf, base + PERF_LIMITS_OFF_FREQ);
        let locked_byte = buf[base + PERF_LIMITS_OFF_LOCKED];
        let marker = read_u32(buf, base + PERF_LIMITS_OFF_SHIM_MARKER);
        if marker != 0 {
            shim_markers += 1;
        }
        if type_marker != 0 || enable_raw != 0 || freq_khz != 0 || locked_byte != 0 {
            windows_fields += 1;
        }
        raw_entries.push((type_marker, enable_raw, freq_khz, locked_byte, marker));
    }
    let shim_layout = shim_markers > 0 && windows_fields == 0;
    let mut out = Vec::with_capacity(n);
    for (type_marker, enable_raw, freq_khz, locked_byte, marker) in raw_entries {
        let entry = PerfFreqCapEntry {
            type_marker,
            freq_khz,
            locked: locked_byte != 0,
            enable_raw,
            raw_marker_45c: marker,
            shim_layout,
        };
        if entry.locked
            || entry.type_marker != 0
            || entry.freq_khz != 0
            || entry.enable_raw != 0
            || entry.raw_marker_45c != 0
        {
            out.push(entry);
        }
    }
    out
}

/// Parse the PerfLimitsGetInfo (0x1300C) capability/policy table: count@+8
/// and 48-byte records at +0x0C (4 raw u32 fields + 16-byte ASCII name + pad).
pub(super) fn parse_perf_limits_info(buf: &[u8]) -> PerfLimitsInfo {
    let count = if buf.len() >= PERF_LIMITS_INFO_OFF_COUNT + 4 {
        read_u32(buf, PERF_LIMITS_INFO_OFF_COUNT)
    } else {
        0
    };
    let max = buf.len().saturating_sub(PERF_LIMITS_INFO_ASCII_BASE) / PERF_LIMITS_INFO_ASCII_STRIDE;
    let mut entries = Vec::with_capacity(count as usize);
    for k in 0..(count as usize).min(max) {
        let base = PERF_LIMITS_INFO_ASCII_BASE + k * PERF_LIMITS_INFO_ASCII_STRIDE;
        if base + PERF_LIMITS_INFO_ASCII_STRIDE > buf.len() {
            break;
        }
        let mut fields = [0u32; 4];
        for (j, f) in fields.iter_mut().enumerate() {
            *f = read_u32(buf, base + 4 * j);
        }
        let name_bytes = &buf[base + PERF_LIMITS_INFO_ASCII_NAME_OFF
            ..base + PERF_LIMITS_INFO_ASCII_NAME_OFF + PERF_LIMITS_INFO_ASCII_NAME_LEN];
        let end = name_bytes
            .iter()
            .position(|&b| b == 0)
            .unwrap_or(name_bytes.len());
        let name = String::from_utf8_lossy(&name_bytes[..end]).into_owned();
        entries.push(PerfLimitsInfoEntry { fields, name });
    }
    PerfLimitsInfo { count, entries }
}

/// Build the PerfLimits SetStatus buffer (magic 0x6642C, 0x4642C B) for a
/// [`PerfFreqCap`]. Extracted from `set_perf_freq_cap` so the byte layout is
/// unit-testable without a live GPU handle. RE'd from ref tool's setGpcClock.
fn build_perf_freq_cap_buffer(cap: PerfFreqCap) -> Vec<u8> {
    let mut buf = vec![0u8; PERF_LIMITS_SIZE];
    buf[..4].copy_from_slice(&PERF_LIMITS_MAGIC.to_ne_bytes());
    // count = 2 (entry0 = max, entry1 = min).
    write_u32(&mut buf, PERF_LIMITS_OFF_COUNT, 2);

    let (enable, max_khz, min_khz) = match cap {
        PerfFreqCap::Reset => (PERF_LIMITS_ENABLE_RESET, 0, 0),
        PerfFreqCap::Cap { max_khz, min_khz } => (PERF_LIMITS_ENABLE_APPLY, max_khz, min_khz),
    };
    // entry0 (max): type_marker @ +0x2C, enable @ +0x5C, freq @ +0x84.
    write_u32(
        &mut buf,
        PERF_LIMITS_ENTRY0_BASE + PERF_LIMITS_OFF_TYPE,
        PERF_LIMITS_TYPE_MAX,
    );
    write_u32(
        &mut buf,
        PERF_LIMITS_ENTRY0_BASE + PERF_LIMITS_OFF_ENABLE,
        enable,
    );
    write_u32(
        &mut buf,
        PERF_LIMITS_ENTRY0_BASE + PERF_LIMITS_OFF_FREQ,
        max_khz,
    );
    // entry1 (min): type_marker @ +0x490, enable @ +0x4C0, freq @ +0x508.
    write_u32(
        &mut buf,
        PERF_LIMITS_ENTRY1_BASE + PERF_LIMITS_OFF_TYPE,
        PERF_LIMITS_TYPE_MIN,
    );
    write_u32(
        &mut buf,
        PERF_LIMITS_ENTRY1_BASE + PERF_LIMITS_OFF_ENABLE,
        enable,
    );
    write_u32(
        &mut buf,
        PERF_LIMITS_ENTRY1_BASE + PERF_LIMITS_OFF_FREQ,
        min_khz,
    );
    buf
}

/// Plausible V/F default frequency range in MHz (0 and >10 GHz are decode
/// garbage/unavailable on every observed part).
fn vf_freq_plausible_mhz(mhz: u32) -> bool {
    (1..=10_000).contains(&mhz)
}

fn public_vfp_entry_default_mhz(entry: &crate::clock::VfpEntry<crate::Kilohertz>) -> Option<u32> {
    // VfpEntry frequency is in KHz for the public VFP curve; convert to
    // MHz before plausibility/matching.
    let def = entry.default.frequency.0 / 1000;
    if vf_freq_plausible_mhz(def) {
        Some(def)
    } else {
        let cur = entry.current.frequency.0 / 1000;
        vf_freq_plausible_mhz(cur).then_some(cur)
    }
}

/// Blackwell/GB sparse-record safe default derivation (struct-version audit
/// [13]/F66). GB10 leaves +0x68 zero in every 488-byte record while +0x24 is
/// populated (208..2619 MHz, matching the public VFP default 127/127). We:
///   1. Keep a plausible driver +0x68 value unchanged.
///   2. Else match the public VFP curve per segment/point (Gpc curve →
///      Graphics, Mem bins → Memory) by index, ordinal or unique voltage.
///   3. Else adopt the populated +0x24 term as the static/default frequency
///      only when it is nonzero and plausible (the sparse Blackwell layout's
///      standard FREQ_DEFAULT_MHZ slot).
///   4. Else leave 0 = explicitly unavailable. Never fabricate.
fn derive_blackwell_vfp_defaults(
    points: &mut [crate::clock::ClkVfPointPrivate],
    segments: &[crate::clock::ClkVfSegment],
    public: Option<&crate::clock::VfpCurve>,
) {
    use crate::clock::{ClkVfDomainHint, ClockDomain};
    for seg in segments {
        let public_domain = match seg.domain_hint {
            ClkVfDomainHint::Gpc | ClkVfDomainHint::GpcPreOc | ClkVfDomainHint::GpcOc => {
                Some(ClockDomain::Graphics)
            }
            ClkVfDomainHint::Mem => Some(ClockDomain::Memory),
            _ => None,
        };
        let entries =
            public_domain.and_then(|d| public.and_then(|c| c.points.get(&d).map(|v| v.as_slice())));
        for p in points.iter_mut() {
            if p.bank != seg.bank
                || p.index < seg.start_index
                || p.index > seg.end_index
                || vf_freq_plausible_mhz(p.freq_default_mhz)
            {
                continue;
            }
            let mut matched = None;
            if let Some(entries) = entries {
                let voltage_compatible = |e: &crate::clock::VfpEntry<crate::Kilohertz>| {
                    let pv = e.default.voltage.0;
                    pv == 0 || p.voltage_uV == 0 || pv.abs_diff(p.voltage_uV) <= 1000
                };
                // Exact point index (GB10 private GPC 0..126 == public 0..126).
                if let Some((_, e)) = entries.iter().find(|(i, _)| *i == p.index as usize) {
                    if voltage_compatible(e) {
                        matched = public_vfp_entry_default_mhz(e);
                    }
                }
                // Ordinal within the segment (mem bins etc).
                if matched.is_none() {
                    let ord = (p.index - seg.start_index) as usize;
                    if let Some((_, e)) = entries.get(ord) {
                        if voltage_compatible(e) {
                            matched = public_vfp_entry_default_mhz(e);
                        }
                    }
                }
                // Unique voltage match fallback.
                if matched.is_none() && p.voltage_uV != 0 {
                    let mut hit = None;
                    let mut unique = true;
                    for (_, e) in entries.iter() {
                        if e.default.voltage.0 == p.voltage_uV {
                            if hit.is_some() {
                                unique = false;
                                break;
                            }
                            hit = Some(e);
                        }
                    }
                    if unique {
                        if let Some(e) = hit {
                            matched = public_vfp_entry_default_mhz(e);
                        }
                    }
                }
            }
            if let Some(mhz) = matched {
                p.freq_default_mhz = mhz;
            } else if vf_freq_plausible_mhz(p.freq_current_mhz) {
                p.freq_default_mhz = p.freq_current_mhz;
            } else {
                // Explicitly unavailable: leave 0.
                p.freq_default_mhz = 0;
            }
        }
    }
}

/// Segment the filled points into contiguous same-type runs — bank 0
/// packs multiple domains back-to-back (GPC curve, mem pstate bins,
/// XBAR curve, ...), so runs are the plottable units.
///
/// Pure (no GPU handle): unit-tested in `segment_tests` below, whose
/// fixtures are the live dumps quoted in the merge rule's comment.
/// Run length at (and above) which a same-type run is classified as a V/F
/// CURVE rather than a pstate-bin list — curves run 80/127/128 points, bin
/// lists 2-8. Shared with the merge rule's voltage-drawdown exemption so the
/// two bars cannot drift apart.
// 9, not 8: Blackwell bank0 packs an 8-point typed (type-12) DISP pstate
// list right after the five curves — exactly at the old bar, it classified
// as a fake curve. Every REAL curve observed is 80+ points; bin lists are
// 2/4/5/7/8 points (mem, Turing, Ada mem/disp, Blackwell disp).
const CURVE_MIN_POINTS: u16 = 9;

/// Partition the raw +0x74+ extended window after segmentation.
///
/// V/F-curve runs keep `domain_freqs_mhz` / `domain_volts_uV` (positional
/// roster-minus-owner slots). Pstate-bin runs move slot 0 into
/// `pstate_bin_ext` and clear the domain arrays: on type-3/7 bin records
/// the same offsets carry the live-certified per-pstate semantics
/// (mem = PCIe gen mode 1/2/3, disp = Hub frequency MHz), not domain V/F
/// currents — and the +0x2C/+0x40 dwords that were once mistaken for
/// extension markers are merely Q16.16 payload fields.
fn partition_vf_ext_slots(
    points: &mut [crate::clock::ClkVfPointPrivate],
    segments: &[crate::clock::ClkVfSegment],
) {
    for s in segments
        .iter()
        .filter(|s| s.kind == crate::clock::ClkVfSegmentKind::PstateBins)
    {
        for p in points
            .iter_mut()
            .filter(|p| p.bank == s.bank && p.index >= s.start_index && p.index <= s.end_index)
        {
            let pair = [p.domain_freqs_mhz[0], p.domain_volts_uV[0]];
            if pair[0] != 0 || pair[1] != 0 {
                p.pstate_bin_ext = pair;
            }
            p.domain_freqs_mhz = [0; 4];
            p.domain_volts_uV = [0; 4];
        }
    }
}

fn segment_vf_points(
    points: &[crate::clock::ClkVfPointPrivate],
) -> Vec<crate::clock::ClkVfSegment> {
    let mut segments: Vec<crate::clock::ClkVfSegment> = Vec::new();
    // ordinal of each kind within the current bank — the empirical
    // domain_hint is keyed on it (vf #1=GPC, #2=XBAR, #3=MSD; bins
    // #1=Mem, #2=Disp; live A/B on 4060 Laptop / R610.74)
    let mut vf_ordinal = [0usize; 2];
    let mut bins_ordinal = [0usize; 2];
    for p in points {
        // Merge decision: same bank/type/index-contiguity, frequency
        // non-decreasing, and the voltage either non-decreasing too or
        // in a drawdown the run is still short enough to absorb.
        // FREQUENCY is the primary invariant — a V/F table ascends in
        // frequency inside one domain, so a reset there is the reliable
        // boundary marker (same-type CONCATENATION: GPC then XBAR, both
        // type 8; HBM Pascal's two 80-pt curves; two bin lists). It is
        // also the only axis that is never degenerate, so it can carry
        // the decision alone.
        // VOLTAGE is the co-criterion, not a co-equal: it catches
        // boundaries the frequency axis cannot see, but its own
        // drawdowns are NOT boundaries inside a bin list — a bin list's
        // voltage is not pstate-ordered. Live 30-series bank 0
        // (2026-09-28, user-confirmed ground truth): mem is ONE 5-pt
        // list 254..258 whose voltage dips 643.8 → 631.2 mV at 256
        // while frequency climbs 810 → 5001; disp is ONE 7-pt list
        // 259..265 whose voltage dips again at 265 (712.5 → 706.2).
        // Splitting there shifted every ordinal below the seam, so both
        // lists were mislabeled (the disp list rendered as "unknown",
        // ext legends PCIe gen / Hub included). A pure voltage rule
        // does exactly that, and a drawdown exemption gated on
        // frequency alone would glue the GPC curve to a following
        // same-type curve that happens to start higher — so the
        // exemption is additionally bounded by CURVE_MIN_POINTS, the
        // same bar the classifier below uses to call a run a CURVE: it
        // can only ever bridge short bin lists, never two long curves.
        // (Known limit: a bin list longer than that bar that wobbles in
        // voltage would still shatter — none observed, and the bar is
        // not a new magic number. Blackwell's 8-pt DISP list is the
        // longest bin run on file and sits one below the bar.)
        // NON-decreasing, not strict: plateaus are normal on both axes
        // (voltage 643.8/643.8 and 737.5/737.5 in that same dump; the
        // P100 80-pt ladder holds 405 MHz across points) and a strict
        // rule would shred every run at its first plateau. Degenerate
        // drivers need no special case: GP100/TCC 582.41 never fills
        // the voltage fields (every type-1 record reads 0 µV,
        // live-verified) so that axis is 0 >= 0 throughout and the
        // frequency term decides alone — same split as the old
        // voltage-degenerate fallback (P100 bank 0: 80-pt core curve
        // 405→1328 MHz, then the second 80-pt curve restarts at 405).
        let merges = segments.last().is_some_and(|s| {
            s.bank == p.bank
                && s.record_type == p.record_type
                && s.end_index + 1 == p.index
                && p.freq_default_mhz >= s.freq_default_mhz_max
                && (p.voltage_uV >= s.voltage_uV_max || s.count < CURVE_MIN_POINTS)
        });
        if merges {
            let s = segments.last_mut().expect("is_some_and just verified");
            s.end_index = p.index;
            s.count += 1;
            s.voltage_uV_min = s.voltage_uV_min.min(p.voltage_uV);
            s.voltage_uV_max = s.voltage_uV_max.max(p.voltage_uV);
            s.freq_default_mhz_min = s.freq_default_mhz_min.min(p.freq_default_mhz);
            s.freq_default_mhz_max = s.freq_default_mhz_max.max(p.freq_default_mhz);
        } else {
            segments.push(crate::clock::ClkVfSegment {
                bank: p.bank,
                record_type: p.record_type,
                // provisional — re-classified after the runs are built
                kind: crate::clock::ClkVfSegmentKind::VfCurve,
                domain_hint: crate::clock::ClkVfDomainHint::Unknown,
                start_index: p.index,
                end_index: p.index,
                count: 1,
                voltage_uV_min: p.voltage_uV,
                voltage_uV_max: p.voltage_uV,
                freq_default_mhz_min: p.freq_default_mhz,
                freq_default_mhz_max: p.freq_default_mhz,
                freq_scale_corrected: false,
            });
        }
    }

    // CLASSIFY by run LENGTH, per the multi-generation census
    // (Pascal/Turing/Ampere/Ada + A100): every segment is
    // voltage-and-frequency ascending internally, and a new segment
    // starts at a reset of EITHER axis (the merge rule above). Curves
    // are long (80 / 127 / 128 points observed); pstate-bin lists
    // (mem-style: one freq/voltage per pstate) are 4-5 points.
    // Record TYPE is useless here — generations reuse types across
    // the two kinds (Turing's GPC curve and Ada's bins share a type).
    // UNTYPED (type-0) runs are always pstate bins regardless of length —
    // they are the driver's pstate frequency ladder (P100: 405/648/810/
    // 1080 doubled), never a V/F curve. Kept even though the bar now
    // clears the 8-record run: a longer untyped ladder must never plot.
    for s in segments.iter_mut() {
        s.kind = if s.record_type == 0 {
            crate::clock::ClkVfSegmentKind::PstateBins
        } else if s.count >= CURVE_MIN_POINTS {
            crate::clock::ClkVfSegmentKind::VfCurve
        } else {
            crate::clock::ClkVfSegmentKind::PstateBins
        };
    }
    // Pascal server dual-plane detection (GP100/V100 compute cards): bank 0
    // packs exactly TWO V/F curves of 80 points each — plane A 0..79 (the
    // voltage-side PRE-OC plane) then plane B 80..159 (the frequency-side OC
    // plane, index = A + 80). The 2nd was long mislabeled XBAR, then MEM
    // ("MEM domain offset hits 80..159"); the 2026-09-30 P100 paired-write
    // campaign re-identified it: equal-offset writes to BOTH planes move the
    // REAL frequency axis (+100 MHz at constant voltage, live 750 mV lock →
    // 1328 MHz), while single-plane writes only shift voltage or soft-hang
    // the GPU on a non-monotonic table. This is a STRUCTURAL marker, not a
    // freq-ladder match: it is immune to the default-frequency drift an
    // active OC introduces, and it cannot false-fire on consumer Pascal
    // (single 80-pt GPC curve, no 2nd segment) nor on Ada (127-pt curves,
    // not 80). Only HBM Pascal produces the 80+80 split.
    let mut first_vf_curve_count: [u16; 2] = [0; 2];
    let mut second_vf_curve_is_80: [bool; 2] = [false; 2];
    for s in segments.iter() {
        if s.kind == crate::clock::ClkVfSegmentKind::VfCurve && s.bank as usize <= 1 {
            // record the FIRST vf_curve's count per bank (others stay 0)
            if first_vf_curve_count[s.bank as usize] == 0 {
                first_vf_curve_count[s.bank as usize] = s.count;
            } else if s.count == 80 {
                second_vf_curve_is_80[s.bank as usize] = true;
            }
        }
    }
    let dual_plane =
        |bank: usize| -> bool { first_vf_curve_count[bank] == 80 && second_vf_curve_is_80[bank] };
    for s in segments.iter_mut() {
        let ord = &mut (match s.kind {
            crate::clock::ClkVfSegmentKind::VfCurve => &mut vf_ordinal,
            crate::clock::ClkVfSegmentKind::PstateBins => &mut bins_ordinal,
        }[s.bank as usize]);
        s.domain_hint = match (s.kind, *ord) {
            (crate::clock::ClkVfSegmentKind::VfCurve, 0) => {
                // Pascal server dual-plane: plane A = voltage-side PRE-OC;
                // every other generation: the plain GPC curve.
                if dual_plane(s.bank as usize) {
                    crate::clock::ClkVfDomainHint::GpcPreOc
                } else {
                    crate::clock::ClkVfDomainHint::Gpc
                }
            }
            (crate::clock::ClkVfSegmentKind::VfCurve, 1) => {
                // Pascal server dual-plane: plane B = frequency-side OC
                // (index = plane A + 80). Otherwise Ada: GPC(127) then a
                // distinct XBAR(127) curve.
                if dual_plane(s.bank as usize) {
                    crate::clock::ClkVfDomainHint::GpcOc
                } else {
                    crate::clock::ClkVfDomainHint::Xbar
                }
            }
            // attribution history HOST → SYS → MSD: the bit-5 offset
            // A/B (+200 MHz shifted every point, Host MEASURE unmoved)
            // pinned MSD (see ClkVfSegment::domain_hint doc)
            (crate::clock::ClkVfSegmentKind::VfCurve, 2) => crate::clock::ClkVfDomainHint::Msd,
            // Blackwell (RTX PRO 6000, 580.173.02): ordinals 3 and 4 are
            // real curves the older generations never unpacked — the
            // operator-pinned A/B names them SYS and PWR/UPROC (see
            // ClkVfDomainHint docs)
            (crate::clock::ClkVfSegmentKind::VfCurve, 3) => crate::clock::ClkVfDomainHint::Sys,
            (crate::clock::ClkVfSegmentKind::VfCurve, 4) => crate::clock::ClkVfDomainHint::PwrUproc,
            (crate::clock::ClkVfSegmentKind::PstateBins, 0) => crate::clock::ClkVfDomainHint::Mem,
            // 4060: disp pstate ceiling (675/1080/1350 observed live;
            // initially mislabeled HOST); Turing: unknown 5-bin list —
            // pstate-family either way
            (crate::clock::ClkVfSegmentKind::PstateBins, 1) => crate::clock::ClkVfDomainHint::Disp,
            _ => crate::clock::ClkVfDomainHint::Unknown,
        };
        *ord += 1;
    }
    segments
}

#[cfg(test)]
mod segment_tests {
    use super::*;
    use crate::clock::{ClkVfDomainHint, ClkVfPointPrivate, ClkVfSegmentKind};

    fn pt(index: u16, typ: u8, volt_uv: u32, def_mhz: u32) -> ClkVfPointPrivate {
        ClkVfPointPrivate {
            bank: 0,
            index,
            record_type: typ,
            voltage_uV: volt_uv,
            freq_default_mhz: def_mhz,
            freq_current_mhz: def_mhz,
            volt_current_uV: volt_uv,
            volt_offset_uV: 0,
            domain_freqs_mhz: [0; 4],
            domain_volts_uV: [0; 4],
            pstate_bin_ext: [0; 2],
        }
    }

    /// Live 30-series dump, bank 0 — TWO pstate-bin lists back-to-back
    /// (the user's own readout, 2026-09-28, with the user's ground truth:
    /// "254-258都是mem，ext是pcie gen；后面那个才是disp ext是hub"):
    ///   mem  254-258: 643.8/643.8/631.2/737.5/737.5 mV @ 405/810/5001/7301/7501
    ///   disp 259-265: 643.8 → 712.5 → 706.2 mV @ 675 → 1283 → 1350 MHz
    /// Each list dips in voltage internally (mem at 256, disp at 265) while
    /// its frequency ladder keeps climbing; only the seam between them
    /// resets frequency (7501 → 675). The drawdowns are therefore NOT
    /// boundaries: a voltage rule splits mem 2+3 and disp 6+1, shifting
    /// every ordinal below the seam — the disp list then renders as
    /// "unknown" and the ext legends (PCIe gen / Hub) go with it. Bin
    /// lists are short, so the exemption's CURVE_MIN_POINTS bound can
    /// never swallow a real curve boundary either.
    #[test]
    fn pstate_bin_lists_absorb_voltage_dips_and_keep_their_ordinals() {
        let pts = vec![
            pt(254, 7, 643_800, 405),
            pt(255, 7, 643_800, 810),
            pt(256, 7, 631_200, 5001),
            pt(257, 7, 737_500, 7301),
            pt(258, 7, 737_500, 7501),
            pt(259, 7, 643_800, 675),
            pt(260, 7, 681_200, 900),
            pt(261, 7, 693_800, 1013),
            pt(262, 7, 693_800, 1067),
            pt(263, 7, 700_000, 1175),
            pt(264, 7, 712_500, 1283),
            pt(265, 7, 706_200, 1350),
        ];
        let segs = segment_vf_points(&pts);
        let shape: Vec<(u16, u16, u16, ClkVfSegmentKind, ClkVfDomainHint)> = segs
            .iter()
            .map(|s| (s.start_index, s.end_index, s.count, s.kind, s.domain_hint))
            .collect();
        assert_eq!(
            shape,
            vec![
                (
                    254,
                    258,
                    5,
                    ClkVfSegmentKind::PstateBins,
                    ClkVfDomainHint::Mem
                ),
                (
                    259,
                    265,
                    7,
                    ClkVfSegmentKind::PstateBins,
                    ClkVfDomainHint::Disp
                ),
            ]
        );
        // The drawdowns are inside the lists (observed per list) …
        assert_eq!(segs[0].voltage_uV_min, 631_200);
        assert_eq!(segs[1].voltage_uV_min, 643_800);
        // … while the seam the rule DOES split on resets frequency, not
        // just voltage (7501 → 675), and each list keeps its own ordinal.
        assert_eq!(segs[0].freq_default_mhz_max, 7501);
        assert_eq!(segs[1].freq_default_mhz_max, 1350);
        assert_eq!(segs[0].voltage_uV_max, 737_500);
        assert_eq!(segs[1].voltage_uV_max, 712_500);
    }

    /// The drawdown exemption is bounded by CURVE_MIN_POINTS: once a run has
    /// crossed the curve bar, a voltage reset splits again — two long curves
    /// can never be glued by a wobble in the middle of one of them.
    #[test]
    fn voltage_drawdown_splits_once_the_run_reaches_curve_length() {
        let mut pts = Vec::new();
        for i in 0..13u16 {
            // frequency climbs throughout; voltage climbs, then drops at
            // index 9 — where the open run is already 9 points long.
            let volt = if i < 9 {
                700_000 + i as u32 * 1_000
            } else {
                700_000
            };
            pts.push(pt(i, 7, volt, 405 + i as u32 * 100));
        }
        let segs = segment_vf_points(&pts);
        assert_eq!(
            segs.iter()
                .map(|s| (s.start_index, s.end_index))
                .collect::<Vec<_>>(),
            vec![(0, 8), (9, 12)]
        );
    }

    /// Two same-type bin lists on a SHARED, non-decreasing voltage axis
    /// whose frequency ladder restarts low. This is what the old
    /// voltage-only rule got wrong: 700000 >= 700000 holds across the
    /// seam, so all 8 points merged into one run, crossed the >=8 curve
    /// bar and plotted as a fake V/F curve attributed to GPC. The
    /// frequency axis splits them — and each keeps its own ordinal.
    #[test]
    fn frequency_reset_splits_when_voltage_never_resets() {
        let mut pts = Vec::new();
        for i in 0..4u16 {
            pts.push(pt(i, 7, 700_000, 405 + (i as u32) * 400));
        }
        for i in 4..8u16 {
            pts.push(pt(i, 7, 700_000, 405 + ((i - 4) as u32) * 400));
        }
        let segs = segment_vf_points(&pts);
        assert_eq!(segs.len(), 2);
        assert_eq!(
            (segs[0].start_index, segs[0].end_index, segs[0].count),
            (0, 3, 4)
        );
        assert_eq!(
            (segs[1].start_index, segs[1].end_index, segs[1].count),
            (4, 7, 4)
        );
        assert_eq!(
            segs.iter()
                .map(|s| (s.kind, s.domain_hint))
                .collect::<Vec<_>>(),
            vec![
                (ClkVfSegmentKind::PstateBins, ClkVfDomainHint::Mem),
                (ClkVfSegmentKind::PstateBins, ClkVfDomainHint::Disp),
            ]
        );
    }

    /// Voltage-degenerate driver — GP100/TCC 582.41 never fills the
    /// voltage fields (every type-1 record reads 0 µV, live-verified).
    /// 0 >= 0 holds throughout, so the frequency term decides alone and
    /// no special case is needed: P100 bank 0's 80-pt core curve
    /// (405→) is followed by a second 80-pt curve restarting at 405 —
    /// the frequency-side OC plane of the dual-plane GPC curve.
    #[test]
    fn zero_voltage_axis_splits_on_frequency_alone() {
        let mut pts = Vec::new();
        for i in 0..80u16 {
            pts.push(pt(i, 1, 0, 405 + (i as u32) * 12));
        }
        for i in 80..160u16 {
            pts.push(pt(i, 1, 0, 405 + ((i - 80) as u32) * 12));
        }
        let segs = segment_vf_points(&pts);
        assert_eq!(segs.len(), 2);
        assert_eq!(
            (segs[0].start_index, segs[0].end_index, segs[0].count),
            (0, 79, 80)
        );
        assert_eq!(
            (segs[1].start_index, segs[1].end_index, segs[1].count),
            (80, 159, 80)
        );
        assert_eq!(
            segs.iter()
                .map(|s| (s.kind, s.domain_hint))
                .collect::<Vec<_>>(),
            vec![
                (ClkVfSegmentKind::VfCurve, ClkVfDomainHint::GpcPreOc),
                // 80+80 in bank 0 = the dual-plane OC marker
                (ClkVfSegmentKind::VfCurve, ClkVfDomainHint::GpcOc),
            ]
        );
        // plane correspondence: B starts exactly at A's end + 1
        assert_eq!(segs[1].start_index, segs[0].end_index + 1);
        assert_eq!(segs[1].count, segs[0].count);
    }

    /// A SINGLE 80-pt curve (consumer Pascal) must stay plain `Gpc` — the
    /// dual-plane rename requires a second 80-pt curve in the same bank.
    #[test]
    fn single_80pt_curve_keeps_plain_gpc() {
        let pts: Vec<_> = (0..80u16)
            .map(|i| pt(i, 1, 0, 405 + (i as u32) * 12))
            .collect();
        let segs = segment_vf_points(&pts);
        assert_eq!(segs.len(), 1);
        assert_eq!(segs[0].domain_hint, ClkVfDomainHint::Gpc);
    }

    /// A second curve that is NOT 80 points (Ada-style 127-pt XBAR after a
    /// 127-pt GPC, or any other shape) must not trip the dual-plane gate.
    #[test]
    fn non_80_second_curve_stays_xbar() {
        let mut pts: Vec<_> = (0..80u16)
            .map(|i| pt(i, 1, 0, 405 + (i as u32) * 12))
            .collect();
        pts.extend((80..207u16).map(|i| pt(i, 1, 0, 405 + ((i - 80) as u32) * 12)));
        let segs = segment_vf_points(&pts);
        assert_eq!(segs.len(), 2);
        assert_eq!(segs[0].domain_hint, ClkVfDomainHint::Gpc);
        assert_eq!(segs[1].domain_hint, ClkVfDomainHint::Xbar);
    }

    /// Plateaus are normal on BOTH axes (voltage 643.8/643.8 and
    /// 737.5/737.5 in the dump above; the P100 ladder holds 405 MHz
    /// across points) — the axes must be NON-decreasing, not strict, or
    /// every run would be shredded at its first plateau.
    #[test]
    fn plateaus_on_either_axis_do_not_split() {
        let pts = vec![
            pt(0, 7, 600_000, 405),
            pt(1, 7, 600_000, 405),
            pt(2, 7, 650_000, 810),
            pt(3, 7, 650_000, 810),
        ];
        let segs = segment_vf_points(&pts);
        assert_eq!(segs.len(), 1);
        assert_eq!(segs[0].count, 4);
        assert_eq!(segs[0].voltage_uV_min, 600_000);
        assert_eq!(segs[0].freq_default_mhz_max, 810);
    }
}

#[cfg(test)]
mod vf_ext_slot_tests {
    use super::{partition_vf_ext_slots, segment_vf_points};
    use crate::clock::{ClkVfPointPrivate, ClkVfSegmentKind};

    // First 0xAC bytes of the captured RTX 2080 Ti / 620.70.10 raw records
    // (private VFP GetStatus 0x7FEE9032, 488B stride):
    // mem point 128 (type 3) and GPC point 0 (type 4).
    const MEM128: &str = "03000000000000000000000000000000000000000000000000000000000000000000000095010000000000000000010000000000000000009501000000000000000095010000000000000000950100000000000000000000c0270900000000000000000095010000c0270900000000000000000001000000c0270900000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000";
    const GPC0: &str = "04000000000000000000000000000000000000000000000000000000000000000000000095010000000000000000770100000000000000009501000000000000000077010000000000000000680100000000000000000000d0dd06000000000000000000d1010000d0dd06000000000000000000b3010000d0dd06000000000000000000d1010000d0dd06000000000000000000a4010000d0dd0600000000000000000095010000d0dd0600";

    fn raw(hex: &str) -> Vec<u8> {
        (0..hex.len() / 2)
            .map(|i| u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).unwrap())
            .collect()
    }

    fn dw(bytes: &[u8], off: usize) -> u32 {
        u32::from_le_bytes(bytes[off..off + 4].try_into().unwrap())
    }

    fn point_from(raw: &[u8], bank: u8, index: u16) -> ClkVfPointPrivate {
        let mut p = ClkVfPointPrivate {
            bank,
            index,
            record_type: dw(raw, 0) as u8,
            voltage_uV: dw(raw, 0x58),
            freq_default_mhz: dw(raw, 0x24),
            freq_current_mhz: dw(raw, 0x64),
            volt_current_uV: dw(raw, 0x68),
            ..Default::default()
        };
        for k in 0..4 {
            p.domain_freqs_mhz[k] = dw(raw, 0x74 + 0x10 * k);
            p.domain_volts_uV[k] = dw(raw, 0x78 + 0x10 * k);
        }
        p
    }

    #[test]
    fn turing_type3_bin_ext_is_pcie_gen_not_domain_current() {
        let mem = raw(MEM128);
        // +0x2C/+0x40 are Q16.16 payload fields (1.0 and 405.0), NOT
        // extension-presence markers; reading the slot window directly is
        // what finds the bin pair at +0x74/+0x78.
        assert_eq!(dw(&mem, 0x2C), 0x0001_0000);
        assert_eq!(dw(&mem, 0x40), 0x0195_0000);
        assert_eq!(dw(&mem, 0x74), 1);
        assert_eq!(dw(&mem, 0x78), 600_000);

        // Captured type-3 mem pstate rows 128..132.
        let specs = [
            (128u16, 405u32, 600_000u32, 1u32),
            (129, 810, 600_000, 2),
            (130, 5_000, 662_500, 3),
            (131, 6_800, 662_500, 3),
            (132, 7_000, 662_500, 3),
        ];
        let mut points = Vec::new();
        for (i, &(index, freq, volt, gen)) in specs.iter().enumerate() {
            let mut p = point_from(&mem, 0, index);
            p.freq_default_mhz = freq;
            p.freq_current_mhz = freq;
            p.voltage_uV = volt;
            p.domain_freqs_mhz[0] = gen;
            p.domain_volts_uV[0] = volt;
            if i > 0 {
                p.domain_freqs_mhz = [gen, 0, 0, 0];
                p.domain_volts_uV = [volt, 0, 0, 0];
            }
            points.push(p);
        }
        // A GPC curve sample from the type-4 raw record (9 points clears the
        // CURVE_MIN_POINTS bar).
        let gpc = raw(GPC0);
        assert_eq!(dw(&gpc, 0x74), 435);
        assert_eq!(dw(&gpc, 0x84), 465);
        assert_eq!(dw(&gpc, 0x64), 465); // ext1 == main current on Turing
        for i in 0..9u16 {
            let mut p = point_from(&gpc, 0, i);
            p.freq_default_mhz = 405 + u32::from(i) * 10;
            p.freq_current_mhz = 465 + u32::from(i) * 10;
            p.voltage_uV = 450_000 + u32::from(i) * 1_000;
            p.domain_freqs_mhz = [435 + u32::from(i), 465 + u32::from(i), 420, 405];
            p.domain_volts_uV = [p.voltage_uV; 4];
            points.push(p);
        }

        let segments = segment_vf_points(&points);
        assert!(
            segments
                .iter()
                .any(|s| s.kind == ClkVfSegmentKind::PstateBins
                    && s.start_index == 128
                    && s.end_index == 132)
        );
        assert!(segments.iter().any(|s| s.kind == ClkVfSegmentKind::VfCurve
            && s.start_index == 0
            && s.end_index == 8));

        partition_vf_ext_slots(&mut points, &segments);

        // Type-3 rows: bin pair retained under its own field, domain arrays
        // empty (no bogus domain_currents[0] = [1, 600000]).
        for (p, &(_, _, volt, gen)) in points.iter().zip(specs.iter()) {
            assert_eq!(p.pstate_bin_ext, [gen, volt], "index {}", p.index);
            assert_eq!(p.domain_freqs_mhz, [0; 4]);
            assert_eq!(p.domain_volts_uV, [0; 4]);
        }
        // Type-4 curve rows keep all four domain slots.
        for p in points.iter().skip(specs.len()) {
            assert_eq!(p.pstate_bin_ext, [0; 2]);
            assert!(
                p.domain_freqs_mhz.iter().all(|v| *v > 0),
                "index {}",
                p.index
            );
            assert!(p.domain_volts_uV.iter().all(|v| *v > 0));
        }
    }
}

#[cfg(test)]
mod perflimits_tests {
    use super::*;

    /// The large-struct layout RE'd from ref tool's setGpcClock must hold.
    #[test]
    fn perf_limits_layout_constants() {
        assert_eq!(PERF_LIMITS_MAGIC, 0x6642C);
        assert_eq!(PERF_LIMITS_SIZE, 0x4642C);
        assert_eq!(PERF_LIMITS_OFF_COUNT, 0x08);
        assert_eq!(PERF_LIMITS_ENTRY_STRIDE, 0x464);
        assert_eq!(PERF_LIMITS_ENTRY0_BASE, 0x2C);
        assert_eq!(PERF_LIMITS_ENTRY1_BASE, 0x2C + 0x464); // 0x490
        assert_eq!(PERF_LIMITS_OFF_TYPE, 0x00);
        assert_eq!(PERF_LIMITS_OFF_ENABLE, 0x30); // entry+0x30 = struct+0x5C
        assert_eq!(PERF_LIMITS_OFF_FREQ, 0x58); // entry+0x58 = struct+0x84
        assert_eq!(PERF_LIMITS_OFF_LOCKED, 0x458); // entry+0x458 = struct+0x484
        assert_eq!(PERF_LIMITS_TYPE_MAX, 0x58);
        assert_eq!(PERF_LIMITS_TYPE_MIN, 0x5B);
        assert_eq!(PERF_LIMITS_ENABLE_APPLY, 2);
        assert_eq!(PERF_LIMITS_ENABLE_RESET, 0);
        // Legacy medium GetInfo struct. Separate API family from nvPerf
        // PerfPerfLimits* (0x18FA4/0x32308/...): 621.40 legacy handlers
        // 0x1802962A0 / 0x180297630 / 0x180296760 accept 0x1300C / 0x6642C.
        assert_eq!(PERF_LIMITS_INFO_MAGIC, 0x1300C);
        assert_ne!(PERF_LIMITS_INFO_MAGIC, 0x18FA4);
        assert_ne!(PERF_LIMITS_MAGIC, 0x227D90);
        assert_eq!(PERF_LIMITS_INFO_SIZE, 0x300C);
        assert_eq!(PERF_LIMITS_INFO_OFF_COUNT, 0x08);
    }

    #[test]
    fn build_perf_freq_cap_buffer_cap_writes_both_entries() {
        // -gpuclk:300 → max=min=300 MHz = 300_000 kHz (the ref tool's pattern).
        let buf = build_perf_freq_cap_buffer(PerfFreqCap::Cap {
            max_khz: 300_000,
            min_khz: 300_000,
        });
        assert_eq!(buf.len(), PERF_LIMITS_SIZE);
        assert_eq!(read_u32(&buf, 0), PERF_LIMITS_MAGIC);
        assert_eq!(read_u32(&buf, PERF_LIMITS_OFF_COUNT), 2);
        // entry0 (max)
        assert_eq!(
            read_u32(&buf, PERF_LIMITS_ENTRY0_BASE + PERF_LIMITS_OFF_TYPE),
            PERF_LIMITS_TYPE_MAX
        );
        assert_eq!(
            read_u32(&buf, PERF_LIMITS_ENTRY0_BASE + PERF_LIMITS_OFF_ENABLE),
            PERF_LIMITS_ENABLE_APPLY
        );
        assert_eq!(
            read_u32(&buf, PERF_LIMITS_ENTRY0_BASE + PERF_LIMITS_OFF_FREQ),
            300_000
        );
        // entry1 (min) @ +0x490
        assert_eq!(
            read_u32(&buf, PERF_LIMITS_ENTRY1_BASE + PERF_LIMITS_OFF_TYPE),
            PERF_LIMITS_TYPE_MIN
        );
        assert_eq!(
            read_u32(&buf, PERF_LIMITS_ENTRY1_BASE + PERF_LIMITS_OFF_ENABLE),
            PERF_LIMITS_ENABLE_APPLY
        );
        assert_eq!(
            read_u32(&buf, PERF_LIMITS_ENTRY1_BASE + PERF_LIMITS_OFF_FREQ),
            300_000
        );
    }

    #[test]
    fn build_perf_freq_cap_buffer_reset_clears_enable() {
        // -gpuclk:-1 → enable=0 on both entries, freq stays 0.
        let buf = build_perf_freq_cap_buffer(PerfFreqCap::Reset);
        assert_eq!(read_u32(&buf, 0), PERF_LIMITS_MAGIC);
        assert_eq!(read_u32(&buf, PERF_LIMITS_OFF_COUNT), 2);
        assert_eq!(
            read_u32(&buf, PERF_LIMITS_ENTRY0_BASE + PERF_LIMITS_OFF_ENABLE),
            0
        );
        assert_eq!(
            read_u32(&buf, PERF_LIMITS_ENTRY1_BASE + PERF_LIMITS_OFF_ENABLE),
            0
        );
        // type markers still written (ref tool 2 writes them even on reset path).
        assert_eq!(
            read_u32(&buf, PERF_LIMITS_ENTRY0_BASE + PERF_LIMITS_OFF_TYPE),
            PERF_LIMITS_TYPE_MAX
        );
    }

    #[test]
    fn perf_freq_caps_parses_get_buffer() {
        // Simulate a GET-status buffer with 2 entries: entry0 locked max,
        // entry1 unlocked min — mirrors the isPStateLocked read loop.
        // (We can't call perf_freq_caps without a GPU handle, so test the
        // field offsets the parse path uses.)
        let mut buf = vec![0u8; PERF_LIMITS_SIZE];
        write_u32(&mut buf, 0, PERF_LIMITS_MAGIC);
        write_u32(&mut buf, PERF_LIMITS_OFF_COUNT, 2);
        write_u32(
            &mut buf,
            PERF_LIMITS_ENTRY0_BASE + PERF_LIMITS_OFF_TYPE,
            0x5D, // Pmax
        );
        write_u32(
            &mut buf,
            PERF_LIMITS_ENTRY0_BASE + PERF_LIMITS_OFF_FREQ,
            300_000,
        );
        buf[PERF_LIMITS_ENTRY0_BASE + PERF_LIMITS_OFF_LOCKED] = 1; // locked
        write_u32(
            &mut buf,
            PERF_LIMITS_ENTRY1_BASE + PERF_LIMITS_OFF_TYPE,
            0x49, // Pmin
        );
        write_u32(
            &mut buf,
            PERF_LIMITS_ENTRY1_BASE + PERF_LIMITS_OFF_FREQ,
            200_000,
        );
        // entry1 locked byte stays 0

        // Re-implement the parse loop the getter uses, against this buffer.
        let n = read_u32(&buf, PERF_LIMITS_OFF_COUNT) as usize;
        let mut entries = Vec::with_capacity(n);
        for k in 0..n {
            let base = PERF_LIMITS_ENTRY0_BASE + k * PERF_LIMITS_ENTRY_STRIDE;
            entries.push(PerfFreqCapEntry {
                type_marker: read_u32(&buf, base + PERF_LIMITS_OFF_TYPE),
                freq_khz: read_u32(&buf, base + PERF_LIMITS_OFF_FREQ),
                locked: buf[base + PERF_LIMITS_OFF_LOCKED] != 0,
                enable_raw: read_u32(&buf, base + PERF_LIMITS_OFF_ENABLE),
                raw_marker_45c: read_u32(&buf, base + PERF_LIMITS_OFF_SHIM_MARKER),
                shim_layout: false,
            });
        }
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].type_marker, 0x5D);
        assert_eq!(entries[0].freq_khz, 300_000);
        assert!(entries[0].locked);
        assert_eq!(entries[1].type_marker, 0x49);
        assert_eq!(entries[1].freq_khz, 200_000);
        assert!(!entries[1].locked);
    }
}

#[cfg(test)]
mod fan_curve_tests {
    use super::*;

    /// The `0x200DC` curve-table layout RE'd from ref tool 2 + impl.dll: magic
    /// at +0, count byte at +4, slots at +20 with a 52-byte stride, each slot's
    /// 3 points at +4h/+10h/+1Ch (12-byte points, {temp<<8, reserved, rpm}).
    #[test]
    fn fan_curve_table_layout() {
        assert_eq!(
            cooler::undocumented::NV_GPU_CLIENT_FAN_POLICIES_CONTROL_V1::MAGIC,
            0x200DC
        );
        let mut raw = cooler::undocumented::NV_GPU_CLIENT_FAN_POLICIES_CONTROL::new();
        raw.version = 0x200DC;
        raw.count = 1;
        let slot = &mut raw.curves[0];
        slot.index = 0;
        slot.points[0].temp_q8 = 40 << 8;
        slot.points[0].rpm_q16 = 1200 * 65536 / 100;
        slot.points[1].temp_q8 = 60 << 8;
        slot.points[1].rpm_q16 = 2000 * 65536 / 100;
        slot.points[2].temp_q8 = 80 << 8;
        slot.points[2].rpm_q16 = 3000 * 65536 / 100;

        // The NV_GPU_CLIENT_FAN_POLICIES_CONTROL_V1 layout is enforced via
        // its struct definition (repr(C) + Padding<T> wrappers): version u32
        // + count u8 + 15 header + 4 slot × 52 B. Each slot: index u8 + 3 pad
        // + 3 point {temp_q8, reserved, rpm_q16} + 12 tail — so point0.temp
        // lands at struct byte 20 + 4 = 24 and point0.rpm at 20 + 12 = 32.
        assert_eq!(
            std::mem::size_of::<cooler::undocumented::NV_GPU_CLIENT_FAN_POLICIES_CONTROL_V1>(),
            4 + 1 + 15 + 4 * 52
        );
        assert_eq!(
            std::mem::size_of::<cooler::undocumented::NV_GPU_CLIENT_FAN_POLICIES_CURVE_V1>(),
            52
        );
        assert_eq!(
            std::mem::offset_of!(
                cooler::undocumented::NV_GPU_CLIENT_FAN_POLICIES_CURVE_V1,
                points
            ),
            4
        );
        assert_eq!(
            std::mem::offset_of!(
                cooler::undocumented::NV_GPU_CLIENT_FAN_POLICIES_POINT_V1,
                rpm_q16
            ),
            8
        );
    }

    /// Legacy `0x10038` table canary: same 220-byte table geometry as the
    /// 0x200DC table (R465 handler fills/reads 52-byte slots at +12 for up
    /// to 4 policies; stamp's 56-byte size field does NOT bound the buffer —
    /// same pattern as ClientPStateLimitStatus's 164B-buffer/0x10088-stamp).
    #[test]
    fn fan_policy_flags_legacy_layout() {
        assert_eq!(
            cooler::undocumented::NV_GPU_CLIENT_FAN_POLICIES_CONTROL_LEGACY_V1::MAGIC,
            0x10038
        );
        assert_eq!(
            std::mem::size_of::<cooler::undocumented::NV_GPU_CLIENT_FAN_POLICIES_CONTROL_LEGACY_V1>(
            ),
            4 + 1 + 7 + 4 * 52
        );
        assert_eq!(
            std::mem::offset_of!(
                cooler::undocumented::NV_GPU_CLIENT_FAN_POLICIES_CONTROL_LEGACY_V1,
                slots
            ),
            12
        );
        assert_eq!(
            std::mem::size_of::<cooler::undocumented::NV_GPU_CLIENT_FAN_POLICIES_SLOT_LEGACY_V1>(),
            52
        );
        // slot +0 = policy id (table +12), slot +4 = flag (table +16) — the
        // two fields the R465 SET path consumes (`52*k + a2 + 12` / `+ 16`).
        assert_eq!(
            std::mem::offset_of!(
                cooler::undocumented::NV_GPU_CLIENT_FAN_POLICIES_SLOT_LEGACY_V1,
                policy_id
            ),
            0
        );
        assert_eq!(
            std::mem::offset_of!(
                cooler::undocumented::NV_GPU_CLIENT_FAN_POLICIES_SLOT_LEGACY_V1,
                flag
            ),
            4
        );
    }

    /// Round-trip encoding matches ref tool's dialog read logic
    /// ((x + 128) >> 8 for temp, (x*100 + 32768) / 65536 for RPM).
    #[test]
    fn fan_curve_encode_roundtrip() {
        let mut raw = cooler::undocumented::NV_GPU_CLIENT_FAN_POLICIES_CONTROL::new();
        raw.count = 1;
        let slot = &mut raw.curves[0];
        slot.points[0].temp_q8 = 42 << 8;
        slot.points[0].rpm_q16 = 1600 * 65536 / 100;

        assert_eq!((slot.points[0].temp_q8.wrapping_add(128)) >> 8, 42);
        assert_eq!(
            (slot.points[0].rpm_q16 as u64 * 100).div_ceil(65536) as u32,
            1600
        );
    }
}

#[cfg(test)]
mod xocd2_power_graph_decode_tests {
    use super::PhysicalGpu;
    use crate::sys::gpu::power::undocumented::NV_GPU_CLIENT_POWER_POLICIES_INFO_PRIVATE_BLACKWELL_V1 as Graph;

    const ENTRY: usize = Graph::ENTRY_BASE;
    const STRIDE: usize = Graph::ENTRY_STRIDE;
    const REL: usize = Graph::REL_BASE;
    const REL_STRIDE: usize = Graph::REL_STRIDE;

    fn entry(i: usize) -> usize {
        ENTRY + i * STRIDE
    }

    fn rel(i: usize) -> usize {
        REL + i * REL_STRIDE
    }

    fn put_dword(buf: &mut [u8], at: usize, v: u32) {
        buf[at..at + 4].copy_from_slice(&v.to_le_bytes());
    }

    fn put_word(buf: &mut [u8], at: usize, v: u16) {
        buf[at..at + 2].copy_from_slice(&v.to_le_bytes());
    }

    fn graph(bytes: &[u8]) -> &Graph {
        unsafe { &*(bytes.as_ptr() as *const Graph) }
    }

    fn decode(bytes: &[u8]) -> crate::Result<crate::power::PowerGraphRoles> {
        PhysicalGpu::decode_power_graph_roles(graph(bytes))
    }

    /// Byte-replay of xOCD `PolicyGraph.Roles` (Blackwell): root 10 (type 24,
    /// children 20/21) → relations 20→board 2 (type 0) and 21→shared 3
    /// (type 23, children 22) → relation 22→core 4 (type 25, unit 1).
    #[test]
    fn decode_power_graph_roles_blackwell() {
        let mut g = vec![0u8; Graph::SIZE];
        put_dword(&mut g, 0, Graph::STAMP);
        let mut mask = 0u32;
        for i in [2usize, 3, 4, 10] {
            mask |= 1 << i;
        }
        put_dword(&mut g, 4, mask);
        g[132] = 10;
        g[133] = 10;
        put_dword(&mut g, entry(10), 24);
        put_word(&mut g, entry(10) + 364, 20);
        put_word(&mut g, entry(10) + 366, 21);
        put_dword(&mut g, entry(2), 0);
        put_dword(&mut g, entry(3), 23);
        put_word(&mut g, entry(3) + 364, 22);
        put_dword(&mut g, entry(4), 25);
        put_dword(&mut g, entry(4) + 8, 1);
        let mut rel_mask = 0u32;
        for r in [20usize, 21, 22] {
            rel_mask |= 1 << r;
        }
        put_dword(&mut g, 100, rel_mask);
        for (r, target) in [(20usize, 2usize), (21, 3), (22, 4)] {
            put_dword(&mut g, rel(r), 0);
            put_word(&mut g, rel(r) + 24, 4096);
            g[rel(r) + 4] = target as u8;
        }

        let roles = decode(&g).expect("blackwell roles");
        assert_eq!(roles.family, crate::power::PowerGraphFamily::Blackwell);
        assert_eq!((roles.board, roles.shared, roles.core), (2, Some(3), 4));
        assert_eq!((roles.root, roles.memory), (10, None));

        // non-consecutive root relation pair → contract error
        put_word(&mut g, entry(10) + 366, 23);
        assert!(decode(&g).is_err());
        put_word(&mut g, entry(10) + 366, 21);

        // broken relation contract (+24 u16 must be 4096) → contract error
        put_word(&mut g, rel(20) + 24, 4095);
        assert!(decode(&g).is_err());
        put_word(&mut g, rel(20) + 24, 4096);

        // core entry must be type 25/unit 1
        put_dword(&mut g, entry(4), 24);
        assert!(decode(&g).is_err());
        put_dword(&mut g, entry(4), 25);

        assert!(decode(&g).is_ok());
    }

    /// Ada branch: root 5 (type 0, unit 0) with the two type-4/unit-1 clock
    /// roles 6/7 discriminated by +364 = 0/1 and sharing channel 9.
    #[test]
    fn decode_power_graph_roles_ada() {
        let mut g = vec![0u8; Graph::SIZE];
        put_dword(&mut g, 0, Graph::STAMP);
        let mut mask = 0u32;
        for i in [5usize, 6, 7] {
            mask |= 1 << i;
        }
        put_dword(&mut g, 4, mask);
        g[132] = 5;
        g[133] = 5;
        for (i, disc) in [(6usize, 0u8), (7, 1)] {
            put_dword(&mut g, entry(i), 4);
            put_dword(&mut g, entry(i) + 8, 1);
            g[entry(i) + 4] = 9;
            g[entry(i) + 364] = disc;
        }

        let roles = decode(&g).expect("ada roles");
        assert_eq!(roles.family, crate::power::PowerGraphFamily::Ada);
        assert_eq!(
            (roles.board, roles.root, roles.core, roles.memory),
            (5, 5, 6, Some(7))
        );
        assert_eq!(roles.shared, None);

        // channels of the two clock roles must match
        g[entry(7) + 4] = 8;
        assert!(decode(&g).is_err());
        g[entry(7) + 4] = 9;

        // duplicate discriminator (both 0) → contract error
        g[entry(7) + 364] = 0;
        assert!(decode(&g).is_err());
        g[entry(7) + 364] = 1;

        // root unit must be 0
        put_dword(&mut g, entry(5) + 8, 3);
        assert!(decode(&g).is_err());
        put_dword(&mut g, entry(5) + 8, 0);

        assert!(decode(&g).is_ok());
    }
}

#[cfg(test)]
mod pre_ampere_tests {
    use super::Architecture;
    use crate::sys::gpu;

    #[test]
    fn pre_ampere_matches_everything_before_ga100() {
        // (GP100, impl GP100=0) = the P100 capture machine; (TU100, impl
        // TU106=6) = the Turing desktop that faults+reverts.
        let cases = [
            (gpu::NV_GPU_ARCHITECTURE_GP100, 0i32),
            (gpu::NV_GPU_ARCHITECTURE_TU100, 6),
        ];
        for (id, impl_repr) in cases {
            let arch = Architecture::from_raw(
                id,
                gpu::NV_GPU_ARCH_IMPLEMENTATION_ID::with_repr(impl_repr),
            );
            assert!(arch.is_pre_ampere(), "{arch} must classify pre-Ampere");
        }
    }

    #[test]
    fn unknown_ids_classify_pre_ampere_conservatively() {
        // 0x01D0 is an architecture id outside the enum (future/unknown
        // silicon) — from_raw falls back to Unknown, which must stay refused.
        let arch = Architecture::from_raw(
            gpu::NV_GPU_ARCHITECTURE_ID::with_repr(0x0000_01D0),
            gpu::NV_GPU_ARCH_IMPLEMENTATION_ID::with_repr(0),
        );
        assert!(matches!(arch, Architecture::Unknown { .. }));
        assert!(arch.is_pre_ampere(), "Unknown must classify pre-Ampere");
    }

    #[test]
    fn ampere_and_later_are_not_pre_ampere() {
        let cases = [
            (gpu::NV_GPU_ARCHITECTURE_GA100, 2i32), // GA102
            (gpu::NV_GPU_ARCHITECTURE_GH100, 0),    // GH100
            (gpu::NV_GPU_ARCHITECTURE_AD100, 7),    // AD107 (RTX 4060 Laptop)
            (gpu::NV_GPU_ARCHITECTURE_GB200, 2),    // GB202
        ];
        for (id, impl_repr) in cases {
            let arch = Architecture::from_raw(
                id,
                gpu::NV_GPU_ARCH_IMPLEMENTATION_ID::with_repr(impl_repr),
            );
            assert!(
                !arch.is_pre_ampere(),
                "{arch} must classify Ampere-or-later"
            );
        }
    }

    #[test]
    fn hopper_gh100_is_arch_not_unknown_or_pre_ampere() {
        let arch = Architecture::from_raw(
            gpu::NV_GPU_ARCHITECTURE_GH100,
            gpu::NV_GPU_ARCH_IMPLEMENTATION_ID::with_repr(0),
        );
        assert_eq!(
            arch,
            Architecture::GH100(gpu::ArchitectureImplementationGH100::GH100)
        );
        assert_eq!(arch.id().unwrap(), gpu::ArchitectureId::GH100);
        assert_eq!(arch.raw_id(), gpu::NV_GPU_ARCHITECTURE_GH100);
        assert_eq!(arch.raw_implementation().repr(), 0);
        assert_eq!(format!("{arch}"), "GH100");
        assert!(!arch.is_pre_ampere());

        let raw = Architecture::from_raw(
            gpu::NV_GPU_ARCHITECTURE_GH100,
            gpu::NV_GPU_ARCH_IMPLEMENTATION_ID::with_repr(1),
        );
        assert!(matches!(raw, Architecture::GH100Raw(_)), "{raw:?}");
        assert_eq!(raw.id().unwrap(), gpu::ArchitectureId::GH100);
        assert_eq!(raw.raw_implementation().repr(), 1);
        assert_eq!(format!("{raw}"), "GH100:1");
        assert!(!raw.is_pre_ampere());
    }
}

#[cfg(test)]
mod gb10_remediation_tests {
    use super::*;
    use crate::clock::{
        ClkVfDomainHint, ClkVfPointPrivate, ClkVfSegment, ClkVfSegmentKind, ClockDomain,
        VfPointType, VfpCurve, VfpEntry,
    };
    use crate::sys::gpu;

    #[test]
    fn gb10_identity_positive_signals() {
        let gb10_pci = (0x2E12_10DEu32, 0x21EC_10DEu32);
        assert_eq!(
            classify_gb10_soc_identity(
                Some("GB20B"),
                Some("NVIDIA GB10"),
                Some(gb10_pci),
                Some(0x1B0),
                Some(0x0B)
            ),
            Gb10SocIdentity::Soc
        );
        // Each individual positive signal is sufficient.
        assert_eq!(
            classify_gb10_soc_identity(Some("gb20b"), None, None, None, None),
            Gb10SocIdentity::Soc
        );
        assert_eq!(
            classify_gb10_soc_identity(None, Some("NVIDIA GB10"), None, None, None),
            Gb10SocIdentity::Soc
        );
        assert_eq!(
            classify_gb10_soc_identity(None, None, Some((0x2E12_10DE, 0)), None, None),
            Gb10SocIdentity::Soc
        );
        assert_eq!(
            classify_gb10_soc_identity(None, None, Some((0, 0x21EC_10DE)), None, None),
            Gb10SocIdentity::Soc
        );
        assert_eq!(
            classify_gb10_soc_identity(None, None, None, Some(0x1B0), Some(0x0B)),
            Gb10SocIdentity::Soc
        );
        // Alternate (swapped-endian) encodings are accepted too.
        assert_eq!(
            classify_gb10_soc_identity(None, None, Some((0x10DE_2E12, 0)), None, None),
            Gb10SocIdentity::Soc
        );
    }

    #[test]
    fn gb10_identity_token_does_not_overmatch_gb100() {
        assert!(full_name_is_gb10_token("NVIDIA GB10"));
        assert!(full_name_is_gb10_token("nvidia gb10"));
        assert!(!full_name_is_gb10_token("NVIDIA GB100"));
        assert!(!full_name_is_gb10_token("NVIDIA GB102"));
        // Token must match the full product token, not a prefix.
        assert!(!full_name_is_gb10_token("GB10B"));
        assert!(!full_name_is_gb10_token("GB10x"));
    }

    #[test]
    fn gb10_identity_negatives_and_fail_closed_unknown() {
        assert_eq!(
            classify_gb10_soc_identity(
                Some("GB202"),
                Some("NVIDIA GeForce RTX 5090"),
                Some((0x2B85_10DE, 0x0000_10DE)),
                Some(0x1B0),
                Some(0x02)
            ),
            Gb10SocIdentity::NotSoc
        );
        assert_eq!(
            classify_gb10_soc_identity(Some("AD107"), None, None, Some(0x190), Some(7)),
            Gb10SocIdentity::NotSoc
        );
        // All queries failed / zeroed → Unknown (fail-closed in is_gb10_soc).
        assert_eq!(
            classify_gb10_soc_identity(None, None, None, None, None),
            Gb10SocIdentity::Unknown
        );
        assert_eq!(
            classify_gb10_soc_identity(None, None, Some((0, 0)), None, None),
            Gb10SocIdentity::Unknown
        );
        // Unknown GB200 implementation (not GB202) stays Unknown, not NotSoc.
        assert_eq!(
            classify_gb10_soc_identity(None, None, None, Some(0x1B0), Some(3)),
            Gb10SocIdentity::Unknown
        );
        // Known GH100 (Hopper) architecture is an authoritative non-SoC
        // negative even when all other identity queries are absent.
        assert_eq!(
            classify_gb10_soc_identity(None, None, None, Some(0x180), Some(0)),
            Gb10SocIdentity::NotSoc
        );
    }

    #[test]
    fn freqs_enum_gate_covers_gb10_hopper_unknown_and_unreadable() {
        let gh100 = Architecture::from_raw(
            gpu::NV_GPU_ARCHITECTURE_GH100,
            gpu::NV_GPU_ARCH_IMPLEMENTATION_ID::with_repr(0),
        );
        assert!(
            freqs_enum_architecture_blocked(false, Some(&gh100)),
            "GH100 must be blocked"
        );
        let gh100_raw = Architecture::from_raw(
            gpu::NV_GPU_ARCHITECTURE_GH100,
            gpu::NV_GPU_ARCH_IMPLEMENTATION_ID::with_repr(9),
        );
        assert!(freqs_enum_architecture_blocked(false, Some(&gh100_raw)));

        let gb202 = Architecture::from_raw(
            gpu::NV_GPU_ARCHITECTURE_GB200,
            gpu::NV_GPU_ARCH_IMPLEMENTATION_ID::with_repr(0x02),
        );
        assert!(
            !freqs_enum_architecture_blocked(false, Some(&gb202)),
            "verified Blackwell desktop must not be blocked by architecture alone"
        );
        // GB10/GB20B reports GB200:0x0B, so it needs the explicit SoC signal.
        let gb20b = Architecture::from_raw(
            gpu::NV_GPU_ARCHITECTURE_GB200,
            gpu::NV_GPU_ARCH_IMPLEMENTATION_ID::with_repr(0x0B),
        );
        assert!(freqs_enum_architecture_blocked(true, Some(&gb20b)));
        assert!(freqs_enum_architecture_blocked(true, Some(&gb202)));
        let unknown = Architecture::from_raw(
            0x9999i32.into(),
            gpu::NV_GPU_ARCH_IMPLEMENTATION_ID::with_repr(0),
        );
        assert!(
            matches!(unknown, Architecture::Unknown { .. }),
            "{unknown:?}"
        );
        assert!(freqs_enum_architecture_blocked(false, Some(&unknown)));
        // Unreadable architecture query (None) stays fail-closed.
        assert!(freqs_enum_architecture_blocked(false, None));
    }

    #[test]
    fn env_truthy_parser_rejects_empty_zero_and_false() {
        for raw in ["1", "true", "TRUE", " yes ", "On"] {
            assert!(env_value_enabled(Some(raw)), "{raw}");
        }
        for raw in [
            None,
            Some(""),
            Some("0"),
            Some("false"),
            Some("no"),
            Some("off"),
            Some("2"),
        ] {
            assert!(!env_value_enabled(raw), "{raw:?}");
        }
    }

    #[test]
    fn register_poison_filter_rejects_badf_and_bad0() {
        assert!(PhysicalGpu::register_value_is_poison(0x0000_0000_BADF_1100));
        assert!(PhysicalGpu::register_value_is_poison(0x0000_0000_BAD0_1100));
        assert!(!PhysicalGpu::register_value_is_poison(0x2E00));
        assert!(!PhysicalGpu::register_value_is_poison(0x0090_24D0));
    }

    #[test]
    fn gb20b_arch_is_blackwell_not_unknown_or_pre_ampere() {
        let arch = Architecture::from_raw(
            gpu::NV_GPU_ARCHITECTURE_GB200,
            gpu::NV_GPU_ARCH_IMPLEMENTATION_ID::with_repr(0x0B),
        );
        assert_eq!(
            arch,
            Architecture::GB200(gpu::ArchitectureImplementationGB200::GB20B)
        );
        assert!(!arch.is_pre_ampere());
        assert!(arch.raw_implementation().repr() == 0x0B);
        // Unenumerated GB200 implementations stay in the Blackwell family.
        let raw = Architecture::from_raw(
            gpu::NV_GPU_ARCHITECTURE_GB200,
            gpu::NV_GPU_ARCH_IMPLEMENTATION_ID::with_repr(0x0C),
        );
        assert!(matches!(raw, Architecture::GB200Raw(_)));
        assert!(!raw.is_pre_ampere());
    }

    #[test]
    fn effective_clocks_v1_shim_v2_domain_overlay() {
        let mut buf = vec![0u8; 260];
        buf[..4].copy_from_slice(&0x10104u32.to_ne_bytes());
        let put = |buf: &mut [u8], off: usize, v: u32| {
            buf[off..off + 4].copy_from_slice(&v.to_le_bytes());
        };
        // V2 8-byte domain records written at +4: domain i freq at +4+8i,
        // flags at +8+8i (bit0 present).
        put(&mut buf, 4, 2_561_000);
        put(&mut buf, 8, 1);
        put(&mut buf, 4 + 8, 2_264_000); // domain1 Xbar (not public)
        put(&mut buf, 8 + 8, 1);
        let out = crate::clock::effective_clocks_from_v1_bytes(&buf);
        assert_eq!(
            out.get(&ClockDomain::Graphics),
            Some(&crate::Kilohertz(2_561_000))
        );
        assert_eq!(out.get(&ClockDomain::Memory), None);
        assert_eq!(out.get(&ClockDomain::Processor), None);
    }

    #[test]
    fn effective_clocks_v1_legacy_slots_still_decode() {
        let mut buf = vec![0u8; 260];
        buf[..4].copy_from_slice(&0x10104u32.to_ne_bytes());
        let put = |buf: &mut [u8], off: usize, v: u32| {
            buf[off..off + 4].copy_from_slice(&v.to_le_bytes());
        };
        // Legacy V1 clocks[]: clocks[i] at +4+4*i. Keep odd-index flags 0 so
        // the V2-style overlay does not trigger.
        put(&mut buf, 4, 135_000); // clocks[0] core
        put(&mut buf, 4 + 4 * 8, 8_000_000); // clocks[8] memory
        put(&mut buf, 4 + 4 * 14, 135_000); // clocks[14] shader
        let out = crate::clock::effective_clocks_from_v1_bytes(&buf);
        assert_eq!(
            out.get(&ClockDomain::Graphics),
            Some(&crate::Kilohertz(135_000))
        );
        assert_eq!(
            out.get(&ClockDomain::Memory),
            Some(&crate::Kilohertz(8_000_000))
        );
        assert_eq!(
            out.get(&ClockDomain::Processor),
            Some(&crate::Kilohertz(135_000))
        );
    }

    #[test]
    fn private_pstates_stamp_validation() {
        assert!(is_pstates20_private_stamp(81_044));
        assert!(is_pstates20_private_stamp(146_840));
        assert!(!is_pstates20_private_stamp(0));
        assert!(!is_pstates20_private_stamp(0x13C94 + 1));
        assert_eq!(pstates20_private_table_size(81_044), Some(0x3C94));
        assert_eq!(pstates20_private_table_size(146_840), Some(0x3D98));
        assert_eq!(pstates20_private_table_size(0), None);
    }

    fn test_vf_point(index: u16, volt: u32, def: u32, cur: u32) -> ClkVfPointPrivate {
        ClkVfPointPrivate {
            bank: 0,
            index,
            record_type: 13,
            voltage_uV: volt,
            freq_default_mhz: def,
            freq_current_mhz: cur,
            volt_current_uV: 0,
            domain_freqs_mhz: [0; 4],
            domain_volts_uV: [0; 4],
            pstate_bin_ext: [0; 2],
            volt_offset_uV: 0,
        }
    }

    fn public_point(freq_mhz: u32, volt_uv: u32) -> VfpEntry<crate::Kilohertz> {
        let p = crate::clock::VfPoint {
            frequency: crate::Kilohertz(freq_mhz * 1000),
            voltage: crate::Microvolts(volt_uv),
        };
        VfpEntry {
            point_type: VfPointType::Fixed,
            current: p,
            default: p,
            overclocked: crate::clock::VfPoint {
                frequency: crate::Kilohertz(0),
                voltage: crate::Microvolts(0),
            },
        }
    }

    #[test]
    fn blackwell_private_defaults_derive_from_public_then_024() {
        let mut points = vec![
            test_vf_point(0, 900_000, 0, 2_000),
            test_vf_point(1, 950_000, 0, 2_050),
            test_vf_point(2, 900_000, 0, 2_100), // second segment (Xbar-like)
        ];
        let segments = vec![
            ClkVfSegment {
                bank: 0,
                record_type: 13,
                kind: ClkVfSegmentKind::VfCurve,
                domain_hint: ClkVfDomainHint::Gpc,
                start_index: 0,
                end_index: 1,
                count: 2,
                ..Default::default()
            },
            ClkVfSegment {
                bank: 0,
                record_type: 13,
                kind: ClkVfSegmentKind::VfCurve,
                domain_hint: ClkVfDomainHint::Xbar,
                start_index: 2,
                end_index: 2,
                count: 1,
                ..Default::default()
            },
        ];
        let mut map = std::collections::BTreeMap::new();
        map.insert(
            ClockDomain::Graphics,
            vec![
                (0usize, public_point(1_900, 900_000)),
                (1, public_point(1_950, 950_000)),
            ],
        );
        let public = VfpCurve { points: map };
        derive_blackwell_vfp_defaults(&mut points, &segments, Some(&public));
        // GPC matched public defaults.
        assert_eq!(points[0].freq_default_mhz, 1_900);
        assert_eq!(points[1].freq_default_mhz, 1_950);
        // Xbar has no public counterpart → falls back to the populated +0x24
        // static term, never fabricated.
        assert_eq!(points[2].freq_default_mhz, 2_100);

        // No public curve: +0x24 fallback; zero current → unavailable (0).
        let mut points = vec![
            test_vf_point(0, 900_000, 0, 2_000),
            test_vf_point(1, 950_000, 0, 0),
        ];
        derive_blackwell_vfp_defaults(&mut points, &segments[..1], None);
        assert_eq!(points[0].freq_default_mhz, 2_000);
        assert_eq!(points[1].freq_default_mhz, 0);
    }

    #[test]
    fn vf_domain_hint_parser_exposes_sys_and_pwr_uproc() {
        assert_eq!(
            ClkVfDomainHint::parse_name("gpc"),
            Some(ClkVfDomainHint::Gpc)
        );
        assert_eq!(
            ClkVfDomainHint::parse_name("xbar"),
            Some(ClkVfDomainHint::Xbar)
        );
        assert_eq!(
            ClkVfDomainHint::parse_name("msd"),
            Some(ClkVfDomainHint::Msd)
        );
        assert_eq!(
            ClkVfDomainHint::parse_name("sys"),
            Some(ClkVfDomainHint::Sys)
        );
        assert_eq!(
            ClkVfDomainHint::parse_name("pwr_uproc"),
            Some(ClkVfDomainHint::PwrUproc)
        );
        // Legacy "host" alias must not silently select MSD.
        assert_eq!(ClkVfDomainHint::parse_name("host"), None);
        assert_eq!(ClkVfDomainHint::Sys.as_str(), "sys");
        assert_eq!(ClkVfDomainHint::PwrUproc.as_str(), "pwr_uproc");
    }
}

#[cfg(test)]
mod remediation_group2_tests {
    use super::*;

    #[test]
    fn group2_struct_tier_sizes_match_documented_stamps() {
        assert_eq!(
            size_of::<cooler::undocumented::NV_GPU_GETCOOLER_SETTINGS_V2>(),
            968
        );
        assert_eq!(
            size_of::<cooler::undocumented::NV_GPU_SETCOOLER_LEVEL_LARGE_V1>(),
            164
        );
        assert_eq!(
            size_of::<thermal::undocumented::NV_GPU_THERMAL_THERM_CHANNEL_INFO_PARAMS_V3>(),
            13904
        );
        assert_eq!(
            size_of::<thermal::undocumented::NV_GPU_THERMAL_THERM_CHANNEL_INFO_PARAMS_V4>(),
            36800
        );
        assert_eq!(
            size_of::<thermal::undocumented::NV_GPU_THERMAL_THERM_CHANNEL_STATUS_PARAMS_V1>(),
            60
        );
        assert_eq!(
            size_of::<thermal::undocumented::NV_GPU_THERMAL_THERM_CHANNEL_STATUS_PARAMS_V3>(),
            13512
        );
        assert_eq!(
            size_of::<thermal::undocumented::NV_GPU_THERMAL_THERM_CHANNEL_STATUS_PARAMS_V5>(),
            62040
        );
        assert_eq!(
            size_of::<thermal::undocumented::NV_GPU_CLIENT_THERMAL_POLICIES_INFO_V1>(),
            88
        );
        assert_eq!(
            size_of::<thermal::undocumented::NV_GPU_CLIENT_THERMAL_POLICIES_STATUS_V1>(),
            40
        );
        assert_eq!(
            size_of::<thermal::undocumented::NV_GPU_CLIENT_THERMAL_POLICIES_PRIVATE_INFO_V4>(),
            15732
        );
        assert_eq!(
            size_of::<thermal::undocumented::NV_GPU_CLIENT_THERMAL_POLICIES_PRIVATE_INFO_V2>(),
            908
        );
        assert_eq!(
            size_of::<thermal::undocumented::NV_GPU_CLIENT_THERMAL_TARGET_STATUS_V3_1020>(),
            1020
        );
        assert_eq!(
            size_of::<power::undocumented::NV_GPU_VOLT_RAILS_INFO_V3>(),
            6604
        );
        assert_eq!(
            size_of::<power::undocumented::NV_GPU_POWER_MONITOR_GET_INFO_V5>(),
            50216
        );
        assert_eq!(
            size_of::<power::undocumented::NV_GPU_POWER_MONITOR_GET_INFO_V1_404>(),
            404
        );
    }

    #[test]
    fn vfe_mask_copy_is_exact_not_expanded() {
        // Exact bits must round-trip; old code expanded each used dword to
        // 0xFFFFFFFF, adding invalid mask bits and making RM return 0x1F.
        let bits = [0u32, 1, 5, 31, 32, 33, 399, 1398, 8191];
        let bytes = vfe_mask_bytes_from_bits(&bits);
        let got = vfe_mask_bits(&bytes, 0, 1024);
        assert_eq!(got, bits);
        // Only the exact dwords containing bits are nonzero.
        assert_eq!(
            u32::from_le_bytes(bytes[0..4].try_into().unwrap()),
            0x8000_0023
        );
        assert_eq!(
            u32::from_le_bytes(bytes[4..8].try_into().unwrap()),
            0x0000_0003
        );
        // A single bit 1398 must NOT set all 32 bits of its dword.
        let dword = 1398 / 32;
        assert_eq!(
            u32::from_le_bytes(bytes[4 * dword..4 * dword + 4].try_into().unwrap()),
            1u32 << (1398 % 32)
        );
    }

    #[test]
    fn vfe_tier_pairing_invariants() {
        use clock::undocumented::vfe_tiers;
        let mut infos: Vec<u32> = vfe_tiers::EQU_TIERS.iter().map(|t| t.info_stamp).collect();
        infos.sort_unstable();
        assert_eq!(infos, vfe_tiers::EQU_INFO_STAMPS.to_vec());
        let mut richest = vfe_tiers::EQU_INFO_RICHEST_FIRST.to_vec();
        richest.sort_unstable();
        assert_eq!(richest, vfe_tiers::EQU_INFO_STAMPS.to_vec());
        assert_eq!(vfe_tiers::EQU_INFO_RICHEST_FIRST[0], 885828);
        for g in vfe_tiers::EQU_INFO_GEOMETRY {
            assert!(vfe_tiers::equ_info_geometry(g.stamp).is_some());
            assert_eq!(g.entries_base, 4 + g.mask_len + 64);
            assert!(g.entries_base + g.stride * g.max_entries <= g.stamp as usize);
            assert!(g.max_entries >= g.mask_len * 8 - 1);
        }
        for g in vfe_tiers::EQU_CONTROL_GEOMETRY {
            assert!(vfe_tiers::equ_control_geometry(g.stamp).is_some());
            assert_eq!(g.entries_base, 4 + g.mask_len + 64);
            assert!(g.entries_base + g.stride * g.max_entries <= g.stamp as usize);
            assert!(g.max_entries >= g.mask_len * 8 - 1);
        }
        for t in vfe_tiers::EQU_TIERS {
            assert!(!t.control_stamps.is_empty());
            for c in t.control_stamps {
                assert!(vfe_tiers::EQU_CONTROL_STAMPS.contains(c));
            }
        }
        let pair = |info: u32| {
            vfe_tiers::EQU_TIERS
                .iter()
                .find(|t| t.info_stamp == info)
                .unwrap()
                .control_stamps
        };
        assert_eq!(pair(885828)[0], 1410116);
        assert_eq!(pair(83996)[0], 85016);
        // 209092 info (128-byte mask) keeps the larger-capacity 221508
        // control fallback when the same-tier control handler refuses.
        assert_eq!(pair(209092)[0], 209092);
        assert!(pair(209092).contains(&221508));
        for c in vfe_tiers::EQU_CONTROL_STAMPS {
            assert!(
                vfe_tiers::EQU_TIERS
                    .iter()
                    .any(|t| t.control_stamps.contains(&c)),
                "control stamp {c} unpaired"
            );
        }
        // 352580's 256-bit mask cannot carry a used bit >= 2048; 1410116 can.
        assert!(vfe_control_mask_fits_info_bits(&[2047], 352580));
        assert!(!vfe_control_mask_fits_info_bits(&[2048], 352580));
        assert!(vfe_control_mask_fits_info_bits(&[2048], 1410116));
        assert!(vfe_control_mask_fits_info_bits(&[8191], 1410116));
        assert!(!vfe_control_mask_fits_info_bits(&[8192], 1410116));
        assert!(!vfe_control_mask_fits_info_bits(&[256], 85016));
    }

    #[test]
    fn parse_vfe_equ_info_83996_projection_and_885828_geometry() {
        // 83996: 32-byte mask, entries base 100 stride 72, lossy projection.
        let mut buf = vec![0u8; 83996];
        write_u32(&mut buf, 0, 83996);
        // Bits 0,1,3..=120 => 120 mask bits (max bit 120 < 256).
        let mut set_mask = |bit: usize| {
            let off = 4 + 4 * (bit / 32);
            let cur = read_u32(&buf, off);
            write_u32(&mut buf, off, cur | (1u32 << (bit % 32)));
        };
        set_mask(0);
        set_mask(1);
        for bit in 3..=120 {
            set_mask(bit);
        }
        // e0 @100: type=3, b4=10, b5=255, b6=2.
        let e0 = 100;
        write_u32(&mut buf, e0, 3);
        buf[e0 + 4] = 10;
        buf[e0 + 5] = 255;
        buf[e0 + 6] = 2;
        // e11 @100+72*11: type=1, b39=13, b40=12.
        let e11 = 100 + 72 * 11;
        write_u32(&mut buf, e11, 1);
        buf[e11 + 39] = 13;
        buf[e11 + 40] = 12;
        let info = parse_vfe_equ_info(83996, &buf).unwrap();
        assert_eq!(info.mask_bits.len(), 120);
        assert!(info.mask_bits.iter().all(|&b| b < 256));
        assert_eq!(info.entries.len(), 2);
        let e = info.entries.iter().find(|e| e.index == 0).unwrap();
        assert_eq!(e.entry_type, 3);
        assert_eq!((e.b4, e.w6, e.b8), (10, 255, 2));
        assert_eq!(e.dwords[0], 3);
        let e = info.entries.iter().find(|e| e.index == 11).unwrap();
        assert_eq!(e.entry_type, 1);
        assert_eq!((e.w42, e.w44), (13, 12));
        assert!(info.entries_decoded);

        // 885828: 1024-byte mask, base 1092 stride 76, raw u16 at +6/+42/+44.
        let mut big = vec![0u8; 885828];
        write_u32(&mut big, 0, 885828);
        write_u32(&mut big, 4, (1 << 0) | (1 << 11));
        let b11 = 1092 + 76 * 11;
        write_u32(&mut big, b11, 1);
        big[b11 + 4] = 9;
        big[b11 + 6..b11 + 8].copy_from_slice(&0x1234u16.to_le_bytes());
        big[b11 + 8] = 7;
        big[b11 + 42..b11 + 44].copy_from_slice(&13u16.to_le_bytes());
        big[b11 + 44..b11 + 46].copy_from_slice(&12u16.to_le_bytes());
        let info = parse_vfe_equ_info(885828, &big).unwrap();
        assert_eq!(info.stamp, 885828);
        assert_eq!(info.mask_bits, vec![0, 11]);
        assert_eq!(info.entries.len(), 1);
        let e = &info.entries[0];
        assert_eq!(e.index, 11);
        assert_eq!(e.entry_type, 1);
        assert_eq!(e.b4, 9);
        assert_eq!(e.w6, 0x1234);
        assert_eq!(e.b8, 7);
        assert_eq!((e.w42, e.w44), (13, 12));
    }

    #[test]
    fn parse_vfe_equ_control_tier_geometry_not_payload_as_type() {
        // 1410116: base 1092 stride 172; entry0 type=3, payload float at +4
        // and opcode at +44 both 0x49827670 (1068750.0).
        let mut buf = vec![0u8; 1410116];
        write_u32(&mut buf, 0, 1410116);
        write_u32(&mut buf, 4, (1 << 0) | (1 << 4));
        let e0 = 1092;
        write_u32(&mut buf, e0, 3);
        write_u32(&mut buf, e0 + 4, 0x4982_7670);
        write_u32(&mut buf, e0 + 44, 0x4982_7670);
        let e4 = 1092 + 172 * 4;
        write_u32(&mut buf, e4, 1);
        write_u32(&mut buf, e4 + 8, 0x1122_3344);
        let ctrl = parse_vfe_equ_control(1410116, &buf).unwrap();
        assert_eq!(ctrl.stamp, 1410116);
        assert_eq!(ctrl.mask_bits, vec![0, 4]);
        assert_eq!(ctrl.entries.len(), 2);
        assert_eq!(ctrl.entries[0].index, 0);
        assert_eq!(ctrl.entries[0].type_raw, 3);
        assert_eq!(ctrl.entries[0].dwords[0], 3);
        assert_eq!(ctrl.entries[0].dwords[1], 0x4982_7670);
        assert_eq!(ctrl.entries[1].index, 4);
        assert_eq!(ctrl.entries[1].type_raw, 1);
        assert_eq!(ctrl.entries[1].dwords[2], 0x1122_3344);

        // 85016: 32-byte mask, base 100 stride 76.
        let mut small = vec![0u8; 85016];
        write_u32(&mut small, 0, 85016);
        write_u32(&mut small, 4, 1);
        write_u32(&mut small, 100, 3);
        write_u32(&mut small, 104, 0x4982_7670);
        let ctrl = parse_vfe_equ_control(85016, &small).unwrap();
        assert_eq!(ctrl.stamp, 85016);
        assert_eq!(ctrl.mask_bits, vec![0]);
        assert_eq!(ctrl.entries.len(), 1);
        assert_eq!(ctrl.entries[0].type_raw, 3);
        assert_eq!(ctrl.entries[0].dwords[1], 0x4982_7670);

        // No payload -> status-0 skeleton rejected.
        let mut skeleton = vec![0u8; 85016];
        write_u32(&mut skeleton, 0, 85016);
        write_u32(&mut skeleton, 4, 1);
        assert!(parse_vfe_equ_control(85016, &skeleton).is_none());
    }

    #[test]
    fn perf_limits_shim_marker_and_ascii_table_decode() {
        // Shim layout: count 2, only entry+0x45c = 0x20 populated.
        let mut buf = vec![0u8; PERF_LIMITS_SIZE];
        write_u32(&mut buf, 0, PERF_LIMITS_MAGIC);
        write_u32(&mut buf, PERF_LIMITS_OFF_COUNT, 2);
        for k in 0..2 {
            let base = PERF_LIMITS_ENTRY0_BASE + k * PERF_LIMITS_ENTRY_STRIDE;
            write_u32(&mut buf, base + PERF_LIMITS_OFF_SHIM_MARKER, 0x20);
        }
        let parsed = parse_perf_limits_status(&buf);
        assert_eq!(parsed.len(), 2);
        assert!(
            parsed
                .iter()
                .all(|e| e.shim_layout && e.raw_marker_45c == 0x20)
        );
        assert!(
            parsed
                .iter()
                .all(|e| e.type_marker == 0 && e.freq_khz == 0 && !e.locked)
        );

        // Windows-RE layout still decodes normally.
        let mut win = vec![0u8; PERF_LIMITS_SIZE];
        write_u32(&mut win, 0, PERF_LIMITS_MAGIC);
        write_u32(&mut win, PERF_LIMITS_OFF_COUNT, 2);
        write_u32(
            &mut win,
            PERF_LIMITS_ENTRY0_BASE + PERF_LIMITS_OFF_TYPE,
            0x5D,
        );
        write_u32(
            &mut win,
            PERF_LIMITS_ENTRY0_BASE + PERF_LIMITS_OFF_ENABLE,
            2,
        );
        write_u32(
            &mut win,
            PERF_LIMITS_ENTRY0_BASE + PERF_LIMITS_OFF_FREQ,
            300_000,
        );
        win[PERF_LIMITS_ENTRY0_BASE + PERF_LIMITS_OFF_LOCKED] = 1;
        let parsed = parse_perf_limits_status(&win);
        assert_eq!(parsed.len(), 1);
        assert!(!parsed[0].shim_layout);
        assert_eq!(parsed[0].type_marker, 0x5D);
        assert_eq!(parsed[0].freq_khz, 300_000);
        assert!(parsed[0].locked);
        assert_eq!(parsed[0].enable_raw, 2);

        // GetInfo ASCII table: count=2 + 2 records at +0x0C stride 0x30.
        let mut info = vec![0u8; PERF_LIMITS_INFO_SIZE];
        write_u32(&mut info, 0, PERF_LIMITS_INFO_MAGIC);
        write_u32(&mut info, PERF_LIMITS_INFO_OFF_COUNT, 2);
        let rec = |buf: &mut [u8], k: usize, fields: [u32; 4], name: &str| {
            let base = PERF_LIMITS_INFO_ASCII_BASE + k * PERF_LIMITS_INFO_ASCII_STRIDE;
            for (j, f) in fields.iter().enumerate() {
                write_u32(buf, base + 4 * j, *f);
            }
            let nb = name.as_bytes();
            buf[base + PERF_LIMITS_INFO_ASCII_NAME_OFF
                ..base + PERF_LIMITS_INFO_ASCII_NAME_OFF + nb.len()]
                .copy_from_slice(nb);
        };
        rec(&mut info, 0, [0, 0, 1, 1], "UTIL_DOMAIN_GROUP0");
        rec(&mut info, 1, [1, 1, 2, 22], "NO_CLIENT");
        let parsed = parse_perf_limits_info(&info);
        assert_eq!(parsed.count, 2);
        assert_eq!(parsed.entries.len(), 2);
        assert_eq!(parsed.entries[0].name, "UTIL_DOMAIN_GROUP0");
        assert_eq!(parsed.entries[0].fields, [0, 0, 1, 1]);
        assert_eq!(parsed.entries[1].name, "NO_CLIENT");
        assert_eq!(parsed.entries[1].fields, [1, 1, 2, 22]);
    }

    #[test]
    fn private_thermal_v4_and_v2_offsets() {
        use thermal::undocumented::*;
        let q8 = |c: f32| (c * 256.0) as u32;
        // V4 (15732 B): range idx0 at 0x3bc/0x3c0/0x3c4.
        let mut v4 = vec![0u8; NV_GPU_CLIENT_THERMAL_POLICIES_PRIVATE_INFO_V4_SIZE];
        v4[0..4]
            .copy_from_slice(&NV_GPU_CLIENT_THERMAL_POLICIES_PRIVATE_INFO_V4_MAGIC.to_le_bytes());
        v4[8..12].copy_from_slice(&0x00FF_FFFFu32.to_le_bytes());
        v4[0x3bc..0x3c0].copy_from_slice(&q8(0.0).to_le_bytes());
        v4[0x3c0..0x3c4].copy_from_slice(&q8(99.0).to_le_bytes());
        v4[0x3c4..0x3c8].copy_from_slice(&q8(99.0).to_le_bytes());
        assert_eq!(
            PhysicalGpu::private_thermal_policy_index(&v4),
            None,
            "0x00FFFFFF packs both invalid indices"
        );
        assert_eq!(
            PhysicalGpu::private_thermal_target_range(
                &v4,
                NV_GPU_CLIENT_THERMAL_POLICIES_PRIVATE_INFO_V4_MAGIC,
                0
            ),
            Some((0.0, 99.0, 99.0))
        );
        // V3 (15704 B): range idx0 at 0x3a0/0x3a4/0x3a8.
        let mut v3 = vec![0u8; NV_GPU_CLIENT_THERMAL_POLICIES_PRIVATE_INFO_V3_SIZE];
        v3[0..4]
            .copy_from_slice(&NV_GPU_CLIENT_THERMAL_POLICIES_PRIVATE_INFO_V3_MAGIC.to_le_bytes());
        v3[0x3a4..0x3a8].copy_from_slice(&q8(87.0).to_le_bytes());
        v3[0x3a8..0x3ac].copy_from_slice(&q8(95.0).to_le_bytes());
        assert_eq!(
            PhysicalGpu::private_thermal_target_range(
                &v3,
                NV_GPU_CLIENT_THERMAL_POLICIES_PRIVATE_INFO_V3_MAGIC,
                0
            ),
            Some((0.0, 87.0, 95.0))
        );
        // V2 (908 B): only entry 0 range modeled at 0x54/0x58/0x5c.
        let mut v2 = vec![0u8; NV_GPU_CLIENT_THERMAL_POLICIES_PRIVATE_INFO_V2_SIZE];
        v2[0..4]
            .copy_from_slice(&NV_GPU_CLIENT_THERMAL_POLICIES_PRIVATE_INFO_V2_MAGIC.to_le_bytes());
        v2[8..12].copy_from_slice(&0x00FF_FF02u32.to_le_bytes()); // GPS index 2
        v2[0x58..0x5c].copy_from_slice(&q8(99.0).to_le_bytes());
        v2[0x5c..0x60].copy_from_slice(&q8(99.0).to_le_bytes());
        assert_eq!(PhysicalGpu::private_thermal_policy_index(&v2), Some(2));
        assert_eq!(
            PhysicalGpu::private_thermal_target_range(
                &v2,
                NV_GPU_CLIENT_THERMAL_POLICIES_PRIVATE_INFO_V2_MAGIC,
                0
            ),
            Some((0.0, 99.0, 99.0))
        );
        assert_eq!(
            PhysicalGpu::private_thermal_target_range(
                &v2,
                NV_GPU_CLIENT_THERMAL_POLICIES_PRIVATE_INFO_V2_MAGIC,
                1
            ),
            None
        );
    }

    #[test]
    fn volt_rails_status_v2_entry_offsets_match_live_blob() {
        use power::undocumented::NV_GPU_VOLT_RAILS_STATUS_V2;
        let mut st = NV_GPU_VOLT_RAILS_STATUS_V2 {
            rail_mask: 1,
            ..Default::default()
        };
        // Live GB10 blob: entry base 0xa0 (struct absolute), type 3,
        // values [1020000,1025000,0,1200000,1025000,650000,0,650000,0],
        // enum 0, extra at 0x10c = 1020000. Write through an absolute view.
        let abs = unsafe {
            std::slice::from_raw_parts_mut(
                (&mut st as *mut NV_GPU_VOLT_RAILS_STATUS_V2).cast::<u8>(),
                size_of::<NV_GPU_VOLT_RAILS_STATUS_V2>(),
            )
        };
        let put = |buf: &mut [u8], off: usize, v: u32| {
            buf[off..off + 4].copy_from_slice(&v.to_le_bytes());
        };
        put(abs, 0, 0x21620);
        put(abs, 4, 1);
        put(abs, 0xa0, 3);
        let vals = [
            1020000u32, 1025000, 0, 1200000, 1025000, 650000, 0, 650000, 0,
        ];
        for (k, v) in vals.iter().enumerate() {
            put(abs, 0xa4 + 4 * k, *v);
        }
        put(abs, 0x10c, 1020000);
        let (typ, values, enum_byte, _tail) = st.entry(0).unwrap();
        assert_eq!(typ, 3);
        assert_eq!(values, vals);
        assert_eq!(enum_byte, 0);
        assert_eq!(st.entry_extra_0x6c(0), Some(1020000));
    }

    #[test]
    fn volt_rails_info_v1_v2_v3_layouts_decode() {
        let put = |buf: &mut [u8], off: usize, v: u32| {
            buf[off..off + 4].copy_from_slice(&v.to_le_bytes());
        };
        // V2: stride 192, mask 3, two rails.
        let mut v2 = vec![0u8; 6220];
        put(&mut v2, 0, 0x2184C);
        put(&mut v2, 4, 3);
        put(&mut v2, 0x4c, 3);
        put(&mut v2, 0x50, 1);
        put(&mut v2, 0x58, 815_000);
        put(&mut v2, 0x7c, 815_000);
        put(&mut v2, 0x4c + 192, 3);
        put(&mut v2, 0x50 + 192, 3);
        put(&mut v2, 0x58 + 192, 800_000);
        put(&mut v2, 0x7c + 192, 800_000);
        let info = VoltRailsInfoRaw {
            layout: RailDescriptorLayout::V2Stride192,
            buf: v2,
            rail_mask: 3,
        };
        assert_eq!(info.rail_type(0), Some(3));
        assert_eq!(info.rail_type(1), Some(3));
        let raw0 = info.rail_entry_raw(0).unwrap();
        let raw1 = info.rail_entry_raw(1).unwrap();
        assert_eq!(raw0.len(), 48);
        assert_eq!(raw0[19], 3);
        assert_eq!(raw0[20], 1);
        assert_eq!(raw0[22], 815_000);
        assert_eq!(raw0[31], 815_000);
        assert_eq!(raw1[20], 3);
        assert_eq!(raw1[22], 800_000);
        let d = RailDescriptor {
            rail_bit: 0,
            raw_u32: raw0,
            layout: RailDescriptorLayout::V2Stride192,
        };
        assert_eq!(
            (d.entry_type(), d.class(), d.uv_a(), d.uv_b()),
            (3, 1, 815_000, 815_000)
        );

        // V3: stride 204 (entry1 base 0xcc, type at 0x118).
        let mut v3 = vec![0u8; 6604];
        put(&mut v3, 0, 0x319CC);
        put(&mut v3, 4, 3);
        put(&mut v3, 0x4c, 3);
        put(&mut v3, 0x50, 1);
        put(&mut v3, 0x58, 815_000);
        put(&mut v3, 0x7c, 815_000);
        put(&mut v3, 0x118, 3);
        put(&mut v3, 0x11c, 3);
        put(&mut v3, 0x124, 800_000);
        put(&mut v3, 0x148, 800_000);
        let info = VoltRailsInfoRaw {
            layout: RailDescriptorLayout::V3Stride204,
            buf: v3,
            rail_mask: 3,
        };
        assert_eq!(info.base_for(1), Some(204));
        assert_eq!(info.rail_type(1), Some(3));
        let raw1 = info.rail_entry_raw(1).unwrap();
        assert_eq!(raw1.len(), 51);
        assert_eq!(raw1[20], 3);
        assert_eq!(raw1[22], 800_000);
        assert_eq!(raw1[31], 800_000);

        // V1: bit-indexed 84-B stride; type/class +0x4c, uvA +0x54, uvB +0x70.
        let mut v1 = vec![0u8; 2764];
        put(&mut v1, 0, 0x10ACC);
        put(&mut v1, 4, 0x5);
        // Sparse mask 0x5 (bits 0 and 2): slot 2 is at byte 168, not the
        // old dense slot 1 (byte 84). Put decoys at the dense slot 1 fields
        // (type at 84+0x4c, uvA at 84+0x54) to prove they are not read.
        put(&mut v1, 0x4c, 1);
        put(&mut v1, 0x54, 815_000);
        put(&mut v1, 0x70, 815_000);
        put(&mut v1, 84 + 0x4c, 9);
        put(&mut v1, 84 + 0x54, 0xDEAD);
        let slot2 = 2 * 84;
        put(&mut v1, slot2 + 0x4c, 3);
        put(&mut v1, slot2 + 0x54, 800_000);
        put(&mut v1, slot2 + 0x70, 801_000);
        let info = VoltRailsInfoRaw {
            layout: RailDescriptorLayout::V1Dense84,
            buf: v1,
            rail_mask: 0x5,
        };
        assert_eq!(info.base_for(0), Some(0));
        assert_eq!(info.base_for(1), None); // bit 1 absent from mask
        assert_eq!(info.base_for(2), Some(168));
        assert_eq!(info.rail_type(0), Some(1));
        assert_eq!(info.rail_type(2), Some(3));
        let raw0 = info.rail_entry_raw(0).unwrap();
        let raw2 = info.rail_entry_raw(2).unwrap();
        let d0 = RailDescriptor {
            rail_bit: 0,
            raw_u32: raw0,
            layout: RailDescriptorLayout::V1Dense84,
        };
        let d2 = RailDescriptor {
            rail_bit: 2,
            raw_u32: raw2,
            layout: RailDescriptorLayout::V1Dense84,
        };
        assert_eq!(
            (d0.entry_type(), d0.class(), d0.uv_a(), d0.uv_b()),
            (1, 1, 815_000, 815_000)
        );
        assert_eq!(
            (d2.entry_type(), d2.class(), d2.uv_a(), d2.uv_b()),
            (3, 3, 800_000, 801_000)
        );

        // Sparse mask 0x2 (bit 1 only): slot 1 is at byte 84, NOT dense slot 0.
        let mut v1b = vec![0u8; 2764];
        put(&mut v1b, 0, 0x10ACC);
        put(&mut v1b, 4, 2);
        let slot1 = 84;
        put(&mut v1b, slot1 + 0x4c, 2);
        put(&mut v1b, slot1 + 0x54, 700_000);
        put(&mut v1b, slot1 + 0x70, 705_000);
        let info = VoltRailsInfoRaw {
            layout: RailDescriptorLayout::V1Dense84,
            buf: v1b,
            rail_mask: 0x2,
        };
        assert_eq!(info.base_for(0), None);
        assert_eq!(info.base_for(1), Some(84));
        assert_eq!(info.rail_type(1), Some(2));
        let raw1 = info.rail_entry_raw(1).unwrap();
        let d1 = RailDescriptor {
            rail_bit: 1,
            raw_u32: raw1,
            layout: RailDescriptorLayout::V1Dense84,
        };
        assert_eq!(
            (d1.entry_type(), d1.class(), d1.uv_a(), d1.uv_b()),
            (2, 2, 700_000, 705_000)
        );
    }
}

#[cfg(test)]
mod fixer_regression_tests {
    use super::*;
    use crate::sys::gpu::clock as sys_clock;
    use std::cell::Cell;

    #[test]
    fn set_vfp_table_rollback_restores_pre_patch_snapshot() {
        let mut snapshot =
            sys_clock::undocumented::NV_GPU_CLOCK_CLIENT_CLK_VF_POINTS_CONTROL::default();
        snapshot.points[0].freqDeltaKHz = 111;
        snapshot.points[1].freqDeltaKHz = 222;
        let updates = vec![(0usize, Kilohertz2Delta(400))];
        let mut set_history = Vec::new();
        let result = apply_vfp_table_checked(
            &snapshot,
            &updates,
            |table| {
                set_history.push(*table);
                Ok(())
            },
            || Ok(snapshot),
        );
        assert!(matches!(
            result,
            Err(crate::Error::Nvapi(ref e)) if e.status == Status::NotSupported
        ));
        assert_eq!(set_history.len(), 2, "write + rollback");
        assert_eq!(set_history[0].points[0].freqDeltaKHz, 200);
        // Rollback must restore the UNPATCHED pre-write snapshot, not the
        // patched block.
        assert_eq!(set_history[1].points[0].freqDeltaKHz, 111);
        assert_eq!(set_history[1].mask.mask, snapshot.mask.mask);
    }

    #[test]
    fn set_vfp_table_rollback_failure_is_propagated() {
        let mut snapshot =
            sys_clock::undocumented::NV_GPU_CLOCK_CLIENT_CLK_VF_POINTS_CONTROL::default();
        snapshot.points[0].freqDeltaKHz = 111;
        let updates = vec![(0usize, Kilohertz2Delta(400))];
        let mut calls = 0usize;
        let result = apply_vfp_table_checked(
            &snapshot,
            &updates,
            |_table| {
                calls += 1;
                if calls == 1 {
                    Ok(())
                } else {
                    Err(crate::Error::ArgumentRange(Default::default()))
                }
            },
            || Ok(snapshot),
        );
        assert!(
            matches!(result, Err(crate::Error::RollbackFailed(_))),
            "restore failure must not be swallowed, got {result:?}"
        );
        assert_eq!(calls, 2);
    }

    #[test]
    fn volt_rails_v1_rail_mask_normalization() {
        // Nonzero reported mask is honored bit-indexed as-is.
        assert_eq!(
            PhysicalGpu::normalize_v1_rail_mask(&[0u8; 2764], 0x5),
            Some(0x5)
        );
        // Zero mask + populated slot 0 (type/class @+0x4c) => single rail bit 0.
        let mut buf = vec![0u8; 2764];
        buf[0x4c..0x50].copy_from_slice(&1u32.to_le_bytes());
        assert_eq!(PhysicalGpu::normalize_v1_rail_mask(&buf, 0), Some(1));
        // Zero mask + all-zero table (R391/Fermi V1 accept) => reject.
        assert_eq!(PhysicalGpu::normalize_v1_rail_mask(&[0u8; 2764], 0), None);
        // Truncated buffer cannot confirm a populated rail.
        assert_eq!(PhysicalGpu::normalize_v1_rail_mask(&[0u8; 0x4c], 0), None);
    }

    #[test]
    fn vfe_var_info_small_tier_decodes_multiple_mask_dwords() {
        use clock::undocumented::vfe_var_info as layout;
        let mut buf = vec![0u8; layout::SIZE];
        write_u32(&mut buf, 0, layout::MAGIC);
        let bits = [0u32, 31, 32, 40, 70, 254];
        for &bit in &bits {
            let dw = (bit / 32) as usize;
            let off = layout::MASK + 4 * dw;
            let cur = read_u32(&buf, off);
            write_u32(&mut buf, off, cur | (1u32 << (bit % 32)));
            let base = layout::ENTRIES + layout::STRIDE * bit as usize;
            write_u32(&mut buf, base + layout::TYPE, 13);
        }
        let parsed = parse_vfe_var_info(layout::MAGIC, &buf).unwrap();
        assert_eq!(parsed.mask_bits, bits);
        let indices: Vec<u32> = parsed.entries.iter().map(|e| e.index).collect();
        assert_eq!(indices, bits);
        assert!(parsed.mask_bits.iter().any(|&b| b >= 32));
    }

    #[test]
    fn vfe_var_info_small_tier_reads_payload_at_580_entry_0x24() {
        use clock::undocumented::vfe_var_info as layout;
        let mut buf = vec![0u8; layout::SIZE];
        write_u32(&mut buf, 0, layout::MAGIC);
        let bit = 3u32;
        write_u32(&mut buf, layout::MASK, 1u32 << bit);
        let base = layout::ENTRIES + layout::STRIDE * bit as usize;
        write_u32(&mut buf, base + layout::TYPE, 13);
        // Decoy at entry+4 (the old wrong payload window).
        write_u32(&mut buf, base + 4, 0xDEAD_BEEF);
        let payload = [11u32, 22, 33, 44, 55, 66, 77, 88];
        for (k, &v) in payload.iter().enumerate() {
            write_u32(&mut buf, base + layout::PAYLOAD + 4 * k, v);
        }
        let parsed = parse_vfe_var_info(layout::MAGIC, &buf).unwrap();
        assert_eq!(parsed.entries.len(), 1);
        let entry = &parsed.entries[0];
        assert_eq!(entry.index, bit);
        assert_eq!(entry.entry_type, 13);
        assert_eq!(entry.dwords, payload);
    }

    #[test]
    fn vfe_var_info_large_tier_reads_payload_at_580_record_0x234() {
        use clock::undocumented::vfe_var_info as layout;
        let mut buf = vec![0u8; layout::LARGE_SIZE];
        write_u32(&mut buf, 0, layout::LARGE_MAGIC);
        let bit = 2u32;
        write_u32(&mut buf, layout::LARGE_MASK, 1u32 << bit);
        let base = layout::LARGE_ENTRIES + layout::LARGE_STRIDE * bit as usize;
        write_u32(&mut buf, base + layout::LARGE_TYPE, 5);
        // Decoys in the old wrong window (type+4 / type+8).
        write_u32(&mut buf, base + layout::LARGE_TYPE + 4, 0xDEAD_BEEF);
        write_u32(&mut buf, base + layout::LARGE_TYPE + 8, 0xBAD0_F00D);
        let payload = [101u32, 202, 303, 404, 505, 606, 707, 808];
        for (k, &v) in payload.iter().enumerate() {
            write_u32(&mut buf, base + layout::LARGE_PAYLOAD + 4 * k, v);
        }
        let parsed = parse_vfe_var_info(layout::LARGE_MAGIC, &buf).unwrap();
        assert_eq!(parsed.entries.len(), 1);
        let entry = &parsed.entries[0];
        assert_eq!(entry.index, bit);
        assert_eq!(entry.entry_type, 5);
        assert_eq!(entry.dwords, payload);
    }

    #[test]
    fn vfe_var_info_rejects_mask_bit_255_and_handles_truncation() {
        use clock::undocumented::vfe_var_info as layout;
        // Small tier: valid bit 3 plus out-of-range bit 255 (mask dword 7,
        // bit 31). MAX_ENTRIES = 255 means indices 0..=254 only.
        let mut buf = vec![0u8; layout::SIZE];
        write_u32(&mut buf, 0, layout::MAGIC);
        write_u32(&mut buf, layout::MASK, 1u32 << 3);
        write_u32(&mut buf, layout::MASK + 4 * 7, 1u32 << 31);
        let base = layout::ENTRIES + layout::STRIDE * 3;
        write_u32(&mut buf, base + layout::TYPE, 7);
        let payload: Vec<u32> = (0..8).map(|k| 100 + k).collect();
        for (k, &v) in payload.iter().enumerate() {
            write_u32(&mut buf, base + layout::PAYLOAD + 4 * k, v);
        }
        let parsed = parse_vfe_var_info(layout::MAGIC, &buf).unwrap();
        assert_eq!(parsed.mask_bits, vec![3]);
        assert_eq!(parsed.entries.len(), 1);
        assert_eq!(parsed.entries[0].index, 3);
        assert_eq!(parsed.entries[0].entry_type, 7);
        assert_eq!(parsed.entries[0].dwords, payload);

        let mut only_255 = vec![0u8; layout::SIZE];
        write_u32(&mut only_255, 0, layout::MAGIC);
        write_u32(&mut only_255, layout::MASK + 4 * 7, 1u32 << 31);
        assert!(matches!(
            parse_vfe_var_info(layout::MAGIC, &only_255),
            Err(crate::Error::Nvapi(e)) if e.status == Status::DataNotFound
        ));

        // Truncated buffer: type fits, payload does not — no panic, dwords
        // come back empty rather than reading past the allocation.
        let base4 = layout::ENTRIES + layout::STRIDE * 4;
        let trunc_len = base4 + layout::TYPE + 4;
        let mut trunc = vec![0u8; trunc_len];
        write_u32(&mut trunc, 0, layout::MAGIC);
        write_u32(&mut trunc, layout::MASK, 1u32 << 4);
        write_u32(&mut trunc, base4 + layout::TYPE, 5);
        let parsed = parse_vfe_var_info(layout::MAGIC, &trunc).unwrap();
        assert_eq!(parsed.entries.len(), 1);
        assert_eq!(parsed.entries[0].entry_type, 5);
        assert!(parsed.entries[0].dwords.is_empty());
    }

    #[test]
    fn volt_rails_seed_entries_uses_mask_bit_slots() {
        let put = |buf: &mut [u8], off: usize, v: u32| {
            buf[off..off + 4].copy_from_slice(&v.to_le_bytes());
        };
        // V1 84-B info table, sparse mask 0x5 (bits 0 and 2).
        let mut v1 = vec![0u8; 2764];
        put(&mut v1, 0, 0x10ACC);
        put(&mut v1, 4, 0x5);
        let slot = |bit: usize| bit * 84;
        put(&mut v1, slot(0) + 0x4c, 1);
        put(&mut v1, slot(2) + 0x4c, 3);
        // Dense decoy type at slot 1 must not be used for bit 2.
        put(&mut v1, slot(1) + 0x4c, 9);
        let info = VoltRailsInfoRaw {
            layout: RailDescriptorLayout::V1Dense84,
            buf: v1,
            rail_mask: 0x5,
        };
        let mut mask_out = 0u32;
        let mut rest = vec![0u8; 2752];
        info.seed_entries(&mut mask_out, &mut rest);
        assert_eq!(mask_out, 0x5);
        let type_at = |buf: &[u8], bit: usize| -> u32 {
            let off = slot(bit) + 72 - 8;
            u32::from_le_bytes(buf[off..off + 4].try_into().unwrap())
        };
        assert_eq!(type_at(&rest, 0), 1);
        assert_eq!(type_at(&rest, 2), 3);
        assert_eq!(type_at(&rest, 1), 0, "dense slot 1 must stay untouched");
    }

    #[test]
    fn volt_rail_payload_offset_uses_mask_bit_for_sparse_mask() {
        use power::undocumented::{NV_GPU_VOLT_RAILS_CONTROL_V2, ctrl_entry};
        // Sparse mask 0x6 (rails 1 and 2): bit 2's payload must sit in slot
        // 2 (base 168), never dense slot 1 (base 84).
        assert_eq!(
            PhysicalGpu::volt_rail_payload_offset(0x6, 1, 0).unwrap(),
            ctrl_entry::STRIDE * 1 + ctrl_entry::VALUES - 8
        );
        assert_eq!(
            PhysicalGpu::volt_rail_payload_offset(0x6, 2, 0).unwrap(),
            ctrl_entry::STRIDE * 2 + ctrl_entry::VALUES - 8
        );
        assert_eq!(
            PhysicalGpu::volt_rail_payload_offset(0x6, 2, 3).unwrap(),
            ctrl_entry::STRIDE * 2 + ctrl_entry::VALUES - 8 + 3 * 4
        );
        // Rail bit absent from the mask, out of range bit, and bad slot.
        assert!(PhysicalGpu::volt_rail_payload_offset(0x6, 0, 0).is_err());
        assert!(PhysicalGpu::volt_rail_payload_offset(0x6, 32, 0).is_err());
        assert!(PhysicalGpu::volt_rail_payload_offset(0x6, 2, ctrl_entry::VALUES_LEN).is_err());

        // Patch slot 0 for bit 2 the same way set_volt_rail_slot does and
        // verify only bit 2's entry sees it (dense slot 1 stays clean).
        let mut control = NV_GPU_VOLT_RAILS_CONTROL_V2 {
            rail_mask: 0x6,
            ..Default::default()
        };
        for bit in [1u32, 2] {
            let type_off = ctrl_entry::STRIDE * bit as usize + ctrl_entry::TYPE - 8;
            control.rest[type_off..type_off + 4].copy_from_slice(&(bit + 10).to_le_bytes());
        }
        let off = PhysicalGpu::volt_rail_payload_offset(0x6, 2, 0).unwrap();
        control.rest[off..off + 4].copy_from_slice(&123_456i32.to_le_bytes());
        let rows: Vec<_> = control.entries().collect();
        assert_eq!(rows.len(), 2);
        let rail1 = rows.iter().find(|(bit, _, _)| *bit == 1).unwrap();
        let rail2 = rows.iter().find(|(bit, _, _)| *bit == 2).unwrap();
        assert_eq!(rail1.2[0], 0);
        assert_eq!(rail2.2[0], 123_456);
        let dense_decoy = ctrl_entry::STRIDE * 1 + ctrl_entry::VALUES - 8;
        assert_ne!(off, dense_decoy);
    }

    #[test]
    fn zero_freq_stale_voltage_planes_do_not_exclude_valid_vfp_point() {
        use crate::clock::{VfPoint, VfPointType, VfpEntry};
        let stale = 0x00B4_00C3;
        let valid = VfpEntry::<crate::Kilohertz> {
            point_type: VfPointType::Prog,
            current: VfPoint {
                frequency: crate::Kilohertz(1_000_000),
                voltage: crate::Microvolts(800_000),
            },
            default: VfPoint {
                frequency: crate::Kilohertz(0),
                voltage: crate::Microvolts(stale),
            },
            overclocked: VfPoint {
                frequency: crate::Kilohertz(0),
                voltage: crate::Microvolts(stale),
            },
        };
        let mut points: BTreeMap<ClockDomain, Vec<(usize, VfpEntry<crate::Kilohertz>)>> =
            BTreeMap::new();
        points.insert(ClockDomain::Graphics, vec![(0, valid)]);
        let mut domains = vec![crate::clock::ClockRange {
            domain: ClockDomain::Graphics,
            range: crate::types::Range {
                min: Kilohertz2Delta(0),
                max: Kilohertz2Delta(0),
            },
            vfp_index: crate::types::Range { min: 0, max: 0 },
        }];
        let derived = PhysicalGpu::derive_vfp_ranges_from_points(&points, &mut domains);
        assert!(derived);
        assert_eq!(domains[0].range.min.0, 2_000_000);
        assert_eq!(domains[0].range.max.0, 2_000_000);
    }

    #[test]
    fn h200_malformed_public_vfp_memory_points_stay_raw_but_not_derived() {
        use crate::clock::{VfPoint, VfPointType, VfpCurve, VfpEntry};
        use crate::hi::VfpTable;
        let make_valid = |freq_khz: u32| VfpEntry::<crate::Kilohertz> {
            point_type: VfPointType::Prog,
            current: VfPoint {
                frequency: crate::Kilohertz(freq_khz),
                voltage: crate::Microvolts(800_000),
            },
            default: VfPoint::default(),
            overclocked: VfPoint::default(),
        };
        let bad_volt_uv = 0x00B4_00C3; // H200 public memory placeholder: 11,796,675 µV
        let make_malformed = || VfpEntry::<crate::Kilohertz> {
            point_type: VfPointType::Prog,
            current: VfPoint {
                frequency: crate::Kilohertz(210_000),
                voltage: crate::Microvolts(bad_volt_uv),
            },
            default: VfPoint::default(),
            overclocked: VfPoint {
                frequency: crate::Kilohertz(210_000),
                voltage: crate::Microvolts(bad_volt_uv),
            },
        };
        let mut points: BTreeMap<ClockDomain, Vec<(usize, VfpEntry<crate::Kilohertz>)>> =
            BTreeMap::new();
        let graphics = (0..127u32)
            .map(|i| (i as usize, make_valid(210_000 + i * 15_000)))
            .collect();
        points.insert(ClockDomain::Graphics, graphics);
        points.insert(
            ClockDomain::Memory,
            vec![(127, make_malformed()), (128, make_malformed())],
        );
        assert_eq!(points.values().map(Vec::len).sum::<usize>(), 129);

        let mut domains = vec![
            crate::clock::ClockRange {
                domain: ClockDomain::Graphics,
                range: crate::types::Range {
                    min: Kilohertz2Delta(0),
                    max: Kilohertz2Delta(0),
                },
                vfp_index: crate::types::Range { min: 0, max: 126 },
            },
            crate::clock::ClockRange {
                domain: ClockDomain::Memory,
                range: crate::types::Range {
                    min: Kilohertz2Delta(0),
                    max: Kilohertz2Delta(0),
                },
                vfp_index: crate::types::Range { min: 127, max: 128 },
            },
        ];
        let derived = PhysicalGpu::derive_vfp_ranges_from_points(&points, &mut domains);
        assert!(derived);
        assert_eq!(domains[0].range.min.0, 210_000 * 2);
        assert_eq!(domains[0].range.max.0, 2_100_000 * 2);
        // Memory has only malformed placeholder records → no derived span.
        assert_eq!(domains[1].range.min.0, 0);
        assert_eq!(domains[1].range.max.0, 0);

        // Raw points remain present (129 total) and unchanged in VfpTable.
        let table = VfpTable::from(VfpCurve { points });
        assert_eq!(table.graphics.len(), 127);
        assert_eq!(table.memory.len(), 2);
        assert_eq!(table.graphics.len() + table.memory.len(), 129);
        for idx in [127usize, 128] {
            let p = &table.memory[&idx];
            assert_eq!(p.frequency, crate::Kilohertz(210_000));
            assert_eq!(p.voltage, crate::Microvolts(bad_volt_uv));
        }

        // VfpRange marks derived zero-width spans as suspect.
        let mem_range = crate::hi::VfpRange::from_clock_range(domains[1], true);
        assert!(mem_range.derived_from_vfp);
        assert!(mem_range.suspect);
        let gfx_range = crate::hi::VfpRange::from_clock_range(domains[0], true);
        assert!(!gfx_range.suspect);
    }

    #[test]
    fn volt_rails_v2_status_accepts_gb10_order_and_rejects_p100_permutation() {
        use power::undocumented::NV_GPU_VOLT_RAILS_STATUS_V2;
        let put = |buf: &mut [u8], off: usize, v: u32| {
            buf[off..off + 4].copy_from_slice(&v.to_le_bytes());
        };
        // Live GB10 V2 entry: type 3, values 0..8, enum 0.
        let mut ok = NV_GPU_VOLT_RAILS_STATUS_V2 {
            rail_mask: 1,
            ..Default::default()
        };
        let abs = unsafe {
            std::slice::from_raw_parts_mut(
                (&mut ok as *mut NV_GPU_VOLT_RAILS_STATUS_V2).cast::<u8>(),
                size_of::<NV_GPU_VOLT_RAILS_STATUS_V2>(),
            )
        };
        put(abs, 0, 0x21620);
        put(abs, 4, 1);
        put(abs, 0xa0, 3);
        let vals = [
            1_020_000u32,
            1_025_000,
            0,
            1_200_000,
            1_025_000,
            650_000,
            0,
            650_000,
            0,
        ];
        for (k, v) in vals.iter().enumerate() {
            put(abs, 0xa4 + 4 * k, *v);
        }
        let decoded = decode_volt_rails_status_v2(&ok, 1).expect("GB10 V2 order is valid");
        assert_eq!(decoded.len(), 1);
        assert_eq!(decoded[0].entry_type, 3);
        assert_eq!(decoded[0].values[0], 1_020_000);
        assert_eq!(decoded[0].values[5], 650_000);

        // Live 582.41 P100 shape: V2 accepted but fields permuted; the type
        // dword position reads a voltage and min-hold exceeds effective wall.
        let mut bad = NV_GPU_VOLT_RAILS_STATUS_V2 {
            rail_mask: 1,
            ..Default::default()
        };
        let abs_bad = unsafe {
            std::slice::from_raw_parts_mut(
                (&mut bad as *mut NV_GPU_VOLT_RAILS_STATUS_V2).cast::<u8>(),
                size_of::<NV_GPU_VOLT_RAILS_STATUS_V2>(),
            )
        };
        put(abs_bad, 0, 0x21620);
        put(abs_bad, 4, 1);
        put(abs_bad, 0xa0, 706_250);
        for (k, v) in [0u32, 1_125_000, 1_068_750, 706_250, 0, 706_250, 0, 0, 0]
            .iter()
            .enumerate()
        {
            put(abs_bad, 0xa4 + 4 * k, *v);
        }
        assert!(decode_volt_rails_status_v2(&bad, 1).is_none());
    }

    #[test]
    fn pstates20_v1_request_keeps_records_and_drops_voltage_tail() {
        use crate::sys::gpu::pstate as sys_pstate;
        assert_eq!(size_of::<sys_pstate::NV_GPU_PERF_PSTATES20_INFO_V1>(), 7316);
        assert_eq!(size_of::<sys_pstate::NV_GPU_PERF_PSTATES20_INFO>(), 7416);
        let mut info = unsafe { std::mem::zeroed::<sys_pstate::NV_GPU_PERF_PSTATES20_INFO>() };
        info.bIsEditable = true.into();
        info.numPstates = 1;
        info.numClocks = 2;
        info.numBaseVoltages = 0;
        info.pstates[0].pstateId = sys_pstate::NV_GPU_PERF_PSTATE_ID::P0;
        info.pstates[0].bIsEditable = true.into();
        info.pstates[0].clocks[0].domainId = ClockDomain::Graphics.into();
        info.pstates[0].clocks[0].freqDelta_kHz.value = 12_345;
        info.pstates[0].clocks[0].freqDelta_kHz.min = -100_000;
        info.pstates[0].clocks[0].freqDelta_kHz.max = 200_000;
        info.pstates[0].clocks[1].domainId = ClockDomain::Video.into();
        info.pstates[0].clocks[1].freqDelta_kHz.value = -5_000;
        let v1 = PhysicalGpu::pstates20_v1_request(&info);
        assert_eq!(v1.version.data, (1u32 << 16) | 7316);
        assert_eq!(v1.numPstates, 1);
        assert_eq!(v1.numClocks, 2);
        assert_eq!(v1.numBaseVoltages, 0);
        assert_eq!(v1.pstates[0].clocks[0].freqDelta_kHz.value, 12_345);
        assert_eq!(v1.pstates[0].clocks[1].freqDelta_kHz.value, -5_000);
    }

    #[test]
    fn pstates20_private_table_requires_tier_layout_length() {
        assert_eq!(PSTATE20_PRIVATE_TABLE_V1_SIZE, 0x3C94);
        assert_eq!(PSTATE20_PRIVATE_TABLE_V2_SIZE, 0x3D98);
        assert_eq!(PSTATE20_PRIVATE_TABLE_SIZE, 0x3D98);
        assert!(validate_pstates20_private_table(&[]).is_err());
        assert!(validate_pstates20_private_table(&[0u8; 4]).is_err());

        let mut v1 = vec![0u8; PSTATE20_PRIVATE_TABLE_V1_SIZE];
        write_u32(&mut v1, 0, PSTATE20_PRIVATE_STAMP_BASE);
        assert_eq!(
            validate_pstates20_private_table(&v1).unwrap(),
            PSTATE20_PRIVATE_STAMP_BASE
        );
        assert!(
            validate_pstates20_private_table(&v1[..PSTATE20_PRIVATE_TABLE_V1_SIZE - 1]).is_err()
        );

        // Extended stamp requires the V2 tail; a V1-length buffer must fail.
        let mut short_extended = vec![0u8; PSTATE20_PRIVATE_TABLE_V1_SIZE];
        write_u32(&mut short_extended, 0, PSTATE20_PRIVATE_STAMP_EXTENDED);
        assert!(validate_pstates20_private_table(&short_extended).is_err());

        let mut v2 = vec![0u8; PSTATE20_PRIVATE_TABLE_V2_SIZE];
        write_u32(&mut v2, 0, PSTATE20_PRIVATE_STAMP_EXTENDED);
        assert_eq!(
            validate_pstates20_private_table(&v2).unwrap(),
            PSTATE20_PRIVATE_STAMP_EXTENDED
        );

        // Extra space remains accepted (handler reads only the tier layout).
        let mut longer = vec![0u8; 32_528];
        write_u32(&mut longer, 0, PSTATE20_PRIVATE_STAMP_BASE);
        assert_eq!(
            validate_pstates20_private_table(&longer).unwrap(),
            PSTATE20_PRIVATE_STAMP_BASE
        );

        let mut bad = vec![0u8; PSTATE20_PRIVATE_TABLE_V2_SIZE];
        write_u32(&mut bad, 0, 12_345);
        assert!(validate_pstates20_private_table(&bad).is_err());
    }

    #[test]
    fn pstates20_private_extended_retry_pads_to_v2_layout() {
        let mut v1 = vec![0u8; PSTATE20_PRIVATE_TABLE_V1_SIZE];
        write_u32(&mut v1, 0, PSTATE20_PRIVATE_STAMP_BASE);
        v1[PSTATE20_PRIVATE_TABLE_V1_SIZE - 1] = 0xA5;
        let retry = restamp_pstates20_private_extended(&v1);
        assert_eq!(retry.len(), PSTATE20_PRIVATE_TABLE_V2_SIZE);
        assert_eq!(read_u32(&retry, 0), PSTATE20_PRIVATE_STAMP_EXTENDED);
        assert_eq!(retry[PSTATE20_PRIVATE_TABLE_V1_SIZE - 1], 0xA5);
        // Extended count at +0x3C94 is zero-padded so the handler takes no tail.
        assert_eq!(read_u32(&retry, 0x3C94), 0);
        assert!(retry[0x3C94..].iter().all(|&b| b == 0));
    }

    #[test]
    fn pstates20_private_extended_retry_clears_stale_or_oversized_tail() {
        // A base-stamped buffer may be longer than V1 (validation accepts extra
        // bytes); on restamp its tail must not surface as extended entries.
        let mut oversized = vec![0xA5u8; PSTATE20_PRIVATE_TABLE_V2_SIZE + 64];
        write_u32(&mut oversized, 0, PSTATE20_PRIVATE_STAMP_BASE);
        oversized[0x100] = 0x5A;
        let retry = restamp_pstates20_private_extended(&oversized);
        assert_eq!(retry.len(), PSTATE20_PRIVATE_TABLE_V2_SIZE);
        assert_eq!(read_u32(&retry, 0), PSTATE20_PRIVATE_STAMP_EXTENDED);
        assert_eq!(retry[0x100], 0x5A);
        assert!(
            retry[PSTATE20_PRIVATE_TABLE_V1_SIZE..]
                .iter()
                .all(|&b| b == 0)
        );

        // A base-stamped buffer between V1 and V2 length is padded/cleared too.
        let mut mid = vec![0x3Cu8; PSTATE20_PRIVATE_TABLE_V1_SIZE + 17];
        write_u32(&mut mid, 0, PSTATE20_PRIVATE_STAMP_BASE);
        let retry = restamp_pstates20_private_extended(&mid);
        assert_eq!(retry.len(), PSTATE20_PRIVATE_TABLE_V2_SIZE);
        assert_eq!(
            retry[4..PSTATE20_PRIVATE_TABLE_V1_SIZE],
            mid[4..PSTATE20_PRIVATE_TABLE_V1_SIZE]
        );
        assert!(
            retry[PSTATE20_PRIVATE_TABLE_V1_SIZE..]
                .iter()
                .all(|&b| b == 0)
        );
    }

    #[test]
    fn clk_domains_prefill_invariant_rejects_magic_or_mask_mismatch() {
        assert!(clk_domains_v2_prefill_ok(0x261A4, 0x3FF, 0x3FF));
        assert!(!clk_domains_v2_prefill_ok(0, 0x3FF, 0x3FF));
        assert!(!clk_domains_v2_prefill_ok(0x261A4, 0, 0x3FF));
        assert!(!clk_domains_v2_prefill_ok(0x10964, 0x3FF, 0x3FF));
        assert!(clk_domains_v1_prefill_ok(0x10964, 0xFF, 0xFF));
        assert!(!clk_domains_v1_prefill_ok(0x10964, 0x3FF, 0xFF));
        assert!(!clk_domains_v1_prefill_ok(0x261A4, 0xFF, 0xFF));
    }

    #[test]
    fn thermal_status_seed_prefers_caller_mask_then_full_for_v5_v3() {
        use crate::sys::gpu::thermal::undocumented::NV_GPU_THERMAL_THERM_CHANNEL_STATUS_FULL_MASK as FULL;
        assert_eq!(
            thermal_status_seed_masks(true, 0x7C00FF),
            vec![0x7C00FF, FULL]
        );
        assert_eq!(thermal_status_seed_masks(true, FULL), vec![FULL]);
        assert_eq!(thermal_status_seed_masks(true, 0), vec![FULL]);
        assert_eq!(thermal_status_seed_masks(false, 0x7C00FF), vec![0x7C00FF]);
        assert_eq!(thermal_status_seed_masks(false, 0), vec![0]);
    }

    #[test]
    fn thermal_status_version_rejection_skips_remaining_seed() {
        let err = |status| {
            crate::NvapiError::new(crate::sys::Api::NvAPI_GPU_ThermChannelGetStatus, status)
        };
        for status in [
            Status::IncompatibleStructVersion,
            Status::NotSupported,
            Status::NoImplementation,
        ] {
            assert!(
                thermal_status_stamp_rejected(&err(status)),
                "{status:?} rejects the stamp regardless of seed mask"
            );
        }
        // Wrong-mask / transport failures may succeed with the alternate
        // seed mask, so they must keep the seed retry alive.
        for status in [Status::DataNotFound, Status::Error, Status::InvalidArgument] {
            assert!(
                !thermal_status_stamp_rejected(&err(status)),
                "{status:?} must still try the alternate seed/tier"
            );
        }
    }

    #[test]
    fn volt_device_decode_preserves_opaque_domain_ref_and_type_code() {
        let mut e = [0u32; 30];
        e[16] = 0; // handler-mapped type code (live RTX 2070)
        e[17] = 0x0001_ff01;
        e[19] = 1_300_000;
        e[20] = 6_250;
        e[21] = 300_000;
        e[22] = 1_000_000;
        e[23] = 4; // opaque driver domain/rail reference, not a rail bit
        let d = volt_device_from_entry(0, &e);
        assert_eq!(d.index, 0);
        assert_eq!(d.id, 0x0001_ff01);
        assert_eq!(d.device_type, 1);
        assert_eq!(d.domain, 1);
        assert_eq!(d.min_uV, 300_000);
        assert_eq!(d.step_uV, 6_250);
        assert_eq!(d.max_uV, 1_300_000);
        assert_eq!(d.default_uV, 1_000_000);
        assert_eq!(d.domain_ref, 4);
        assert_eq!(d.type_code, 0);
        let mut e2 = e;
        e2[17] = 0x0004_ff01;
        e2[23] = 18;
        let d2 = volt_device_from_entry(1, &e2);
        assert_eq!(d2.index, 1);
        assert_eq!(d2.domain, 4);
        assert_eq!(d2.domain_ref, 18);
    }

    #[test]
    fn private_cooler_status_distinguishes_level_from_pwm_duty_v1_and_v2() {
        use cooler::undocumented::{
            NV_GPU_FAN_COOLER_ENTRY_STRIDE, NV_GPU_FAN_COOLER_OFF_LEVEL,
            NV_GPU_FAN_COOLER_OFF_MAX_PWM, NV_GPU_FAN_COOLER_OFF_MAX_RPM,
            NV_GPU_FAN_COOLER_OFF_MIN_RPM, NV_GPU_FAN_COOLER_OFF_PWM_LEVEL,
            NV_GPU_FAN_COOLER_OFF_ST_CURRENT, NV_GPU_FAN_COOLER_OFF_ST_LEVEL,
            NV_GPU_FAN_COOLER_OFF_ST_LEVEL_MAX, NV_GPU_FAN_COOLER_OFF_ST_PWM,
            NV_GPU_FAN_COOLER_OFF_ST_PWM_V2, NV_GPU_FAN_COOLER_OFF_TYPE,
            NV_GPU_FAN_COOLER_STATUS_MAGIC, NV_GPU_FAN_COOLER_STATUS_V1_MAGIC,
            NV_GPU_FAN_COOLER_STATUS_V1_SIZE, NV_GPU_FAN_COOLER_STATUS_V2_SIZE,
        };

        let put = |buf: &mut [u8], off: usize, v: u32| {
            buf[off..off + 4].copy_from_slice(&v.to_le_bytes());
        };
        // Live Turing 620.70.10 shape: two pwm-tach coolers; dword20 carries
        // the fan-speed level (~41%/public/NVML), dword24 the PWM duty (~31%).
        let build = |stamp: u32, size: usize, mask: u32| -> (Vec<u8>, Vec<u8>) {
            let mut ctrl = vec![0u8; 0x10AC];
            let mut status = vec![0u8; size];
            put(&mut ctrl, 0, 0x210AC);
            put(&mut ctrl, 4, mask);
            put(&mut status, 0, stamp);
            put(&mut status, 4, mask);
            for (k, (kind, min, max, cur, level, pwm)) in [
                (2u32, 1500u32, 3700u32, 1499u32, 26569u32, 20382u32),
                (2, 1500, 3700, 1501, 27000, 21365),
            ]
            .into_iter()
            .enumerate()
            {
                let base = k * NV_GPU_FAN_COOLER_ENTRY_STRIDE;
                put(&mut ctrl, base + NV_GPU_FAN_COOLER_OFF_TYPE, kind);
                put(&mut ctrl, base + NV_GPU_FAN_COOLER_OFF_MIN_RPM, min);
                put(&mut ctrl, base + NV_GPU_FAN_COOLER_OFF_MAX_RPM, max);
                put(&mut ctrl, base + NV_GPU_FAN_COOLER_OFF_LEVEL, 65536);
                put(&mut ctrl, base + NV_GPU_FAN_COOLER_OFF_MAX_PWM, 65536);
                put(&mut ctrl, base + NV_GPU_FAN_COOLER_OFF_PWM_LEVEL, 0);
                put(&mut status, base + NV_GPU_FAN_COOLER_OFF_ST_CURRENT, cur);
                put(&mut status, base + NV_GPU_FAN_COOLER_OFF_ST_LEVEL, level);
                put(
                    &mut status,
                    base + NV_GPU_FAN_COOLER_OFF_ST_LEVEL_MAX,
                    65536,
                );
                put(&mut status, base + NV_GPU_FAN_COOLER_OFF_ST_PWM, pwm);
                put(&mut status, base + NV_GPU_FAN_COOLER_OFF_ST_PWM_V2, 20414);
            }
            (ctrl, status)
        };

        for (stamp, size) in [
            (
                NV_GPU_FAN_COOLER_STATUS_MAGIC,
                NV_GPU_FAN_COOLER_STATUS_V2_SIZE,
            ),
            (
                NV_GPU_FAN_COOLER_STATUS_V1_MAGIC,
                NV_GPU_FAN_COOLER_STATUS_V1_SIZE,
            ),
        ] {
            let (ctrl, status) = build(stamp, size, 0b11);
            let infos = parse_private_cooler_info(0b11, &ctrl, &status, stamp);
            assert_eq!(infos.len(), 2);
            assert_eq!(infos[0].index, 0);
            assert_eq!(infos[0].current, 1499);
            // dword20/24 geometry is proven for the V2 stamp only; a V1-only
            // driver must carry None rather than V2 offsets decoded blind.
            if stamp == NV_GPU_FAN_COOLER_STATUS_MAGIC {
                assert_eq!(infos[0].current_level_percent, Some(40));
                assert_eq!(infos[0].current_pwm_percent, Some(31));
                assert_eq!(infos[1].index, 1);
                assert_eq!(infos[1].current, 1501);
                assert_eq!(infos[1].current_level_percent, Some(41));
                assert_eq!(infos[1].current_pwm_percent, Some(32));
                // V2 dword25 is not used to override the dword24 PWM reading.
                assert_ne!(infos[1].current_pwm_percent, Some(q16_16_percent(20414)));
            } else {
                assert_eq!(infos[0].current_level_percent, None);
                assert_eq!(infos[0].current_pwm_percent, None);
                assert_eq!(infos[1].current_level_percent, None);
                assert_eq!(infos[1].current_pwm_percent, None);
            }
        }

        // Q16.16 conversion: exact raw*100/65536 (not raw/655), clamped to
        // 100 for values above 65536.
        assert_eq!(q16_16_percent(0), 0);
        assert_eq!(q16_16_percent(655), 0); // old /655 gave 1
        assert_eq!(q16_16_percent(32768), 50);
        assert_eq!(q16_16_percent(65535), 99);
        assert_eq!(q16_16_percent(65536), 100);
        assert_eq!(q16_16_percent(70000), 100);
        assert_eq!(q16_16_percent(u32::MAX), 100);

        // Sparse mask + values >65536 stay in bounds and clamp (V2 stamp —
        // the only one whose dword20/24 geometry is proven).
        let mut ctrl = vec![0u8; 0x10AC];
        let mut status = vec![0u8; NV_GPU_FAN_COOLER_STATUS_V2_SIZE];
        let base = 2 * NV_GPU_FAN_COOLER_ENTRY_STRIDE;
        put(&mut ctrl, base + NV_GPU_FAN_COOLER_OFF_TYPE, 2);
        put(&mut ctrl, base + NV_GPU_FAN_COOLER_OFF_MIN_RPM, 1500);
        put(&mut ctrl, base + NV_GPU_FAN_COOLER_OFF_MAX_RPM, 3700);
        put(&mut status, base + NV_GPU_FAN_COOLER_OFF_ST_CURRENT, 3500);
        put(&mut status, base + NV_GPU_FAN_COOLER_OFF_ST_LEVEL, 70000);
        put(&mut status, base + NV_GPU_FAN_COOLER_OFF_ST_PWM, u32::MAX);
        let infos =
            parse_private_cooler_info(1 << 2, &ctrl, &status, NV_GPU_FAN_COOLER_STATUS_MAGIC);
        assert_eq!(infos.len(), 1);
        assert_eq!(infos[0].index, 2);
        assert_eq!(infos[0].current_level_percent, Some(100));
        assert_eq!(infos[0].current_pwm_percent, Some(100));
    }

    #[test]
    fn legacy_v1_fan_policy_preserves_raw_wire_bytes_and_entries() {
        use cooler::undocumented::{
            NV_GPU_CLIENT_FAN_POLICIES_INFO_LEGACY_ENTRY, NV_GPU_CLIENT_FAN_POLICIES_INFO_LEGACY_V1,
        };
        let v1 = NV_GPU_CLIENT_FAN_POLICIES_INFO_LEGACY_V1 {
            version: NV_GPU_CLIENT_FAN_POLICIES_INFO_LEGACY_V1::MAGIC,
            flags: 1,
            count: 2,
            padding: [0; 3],
            entries: [
                NV_GPU_CLIENT_FAN_POLICIES_INFO_LEGACY_ENTRY {
                    dword0: 0,
                    active: 1,
                    flags: 0,
                },
                NV_GPU_CLIENT_FAN_POLICIES_INFO_LEGACY_ENTRY {
                    dword0: 0,
                    active: 0,
                    flags: 2,
                },
                Default::default(),
                Default::default(),
            ],
        };
        let info = decode_fan_policy_info_v1(&v1);
        assert_eq!(info.stamp, 0x1003C);
        assert!(info.supported);
        assert!(info.reason.is_none());
        assert_eq!(info.raw.len(), 60);
        assert_eq!(
            std::mem::size_of::<NV_GPU_CLIENT_FAN_POLICIES_INFO_LEGACY_V1>(),
            60
        );
        let dw = |off: usize| u32::from_le_bytes(info.raw[off..off + 4].try_into().unwrap());
        assert_eq!(dw(0), 0x1003C);
        assert_eq!(dw(4), 1); // flags
        assert_eq!(info.raw[8], 2); // count
        assert_eq!(dw(0x0C), 0); // entry0 dword0
        assert_eq!(dw(0x10), 1); // entry0 active
        assert_eq!(dw(0x14), 0); // entry0 flags
        assert_eq!(dw(0x18), 0); // entry1 dword0
        assert_eq!(dw(0x1C), 0); // entry1 active
        assert_eq!(dw(0x20), 2); // entry1 flags
        assert_eq!(info.entries.len(), 2);
        assert!(info.entries[0].active);
        assert_eq!(info.entries[1].flags, 2);
        // Zero-count legacy block: unsupported with raw preserved.
        let mut empty = v1;
        empty.count = 0;
        let info = decode_fan_policy_info_v1(&empty);
        assert!(!info.supported);
        assert!(info.entries.is_empty());
        assert_eq!(info.raw.len(), 60);
    }

    #[test]
    fn vfe_large_tier_mask_ladder_handles_empty_echo_and_populates() {
        use clock::undocumented::vfe_var_control as layout;

        // Raw live shape: mask 0xFFFF populates records 0..15 (count@+0x24
        // still reads 200); mask 0xFFFFFFFF returns a status-0 empty echo
        // (count 0, mask bits zero) that must be rejected as DataNotFound.
        let build = |mask: u32, populate: &[u32]| -> Vec<u8> {
            let mut buf = vec![0u8; layout::LARGE_SIZE];
            buf[0..4].copy_from_slice(&layout::LARGE_MAGIC.to_le_bytes());
            buf[layout::LARGE_MASK..layout::LARGE_MASK + 4].copy_from_slice(&mask.to_le_bytes());
            if !populate.is_empty() {
                buf[layout::LARGE_COUNT..layout::LARGE_COUNT + 4]
                    .copy_from_slice(&200u32.to_le_bytes());
            }
            for &bit in populate {
                let base = layout::LARGE_ENTRIES + layout::LARGE_STRIDE * bit as usize;
                buf[base..base + 4].copy_from_slice(&7u32.to_le_bytes());
                buf[base + 4..base + 8].copy_from_slice(&0x427c_0000u32.to_le_bytes());
            }
            buf
        };

        let full = (0..16u32).collect::<Vec<_>>();
        let raw = build(0xFFFF, &full);
        let parsed = parse_vfe_var_control(layout::LARGE_MAGIC, &raw).unwrap();
        assert_eq!(parsed.count, 200);
        assert_eq!(parsed.entries.len(), 16);
        assert_eq!(parsed.entries[0].index, 0);
        assert_eq!(parsed.entries[15].index, 15);
        assert_eq!(parsed.entries[0].dwords[0], 7);

        let empty = build(u32::MAX, &[]);
        let err = parse_vfe_var_control(layout::LARGE_MAGIC, &empty).unwrap_err();
        assert_eq!(err.nvapi_status(), Some(Status::DataNotFound));

        // Published mask from VarGetInfo (bits 0..18 = 0x7FFFF) goes first;
        // then the 0xFFFF working mask and the historical all-ones probe.
        let full_bits = vfe_mask_bytes_from_bits(&(0..19u32).collect::<Vec<_>>());
        let mut preferred = [0u8; 32];
        preferred.copy_from_slice(&full_bits[..32]);
        assert_eq!(
            u32::from_le_bytes(preferred[..4].try_into().unwrap()),
            0x7FFFF
        );
        let masks = vfe_large_probe_masks(Some(&preferred));
        assert_eq!(masks.len(), 3);
        assert_eq!(
            u32::from_le_bytes(masks[0][..4].try_into().unwrap()),
            0x7FFFF
        );
        assert_eq!(
            u32::from_le_bytes(masks[1][..4].try_into().unwrap()),
            0xFFFF
        );
        assert_eq!(
            u32::from_le_bytes(masks[2][..4].try_into().unwrap()),
            u32::MAX
        );
        // No published mask: 0xFFFF precedes all-ones.
        let masks = vfe_large_probe_masks(None);
        assert_eq!(masks.len(), 2);
        assert_eq!(
            u32::from_le_bytes(masks[0][..4].try_into().unwrap()),
            0xFFFF
        );
        assert_eq!(
            u32::from_le_bytes(masks[1][..4].try_into().unwrap()),
            u32::MAX
        );
    }

    #[test]
    fn fanless_fan_policy_and_curve_degradation_rules() {
        assert!(fan_policy_v2_payload_is_empty(&[0u8; 72]));
        let mut nonempty = [0u8; 72];
        nonempty[71] = 1;
        assert!(!fan_policy_v2_payload_is_empty(&nonempty));
        assert!(fan_curves_degrade_to_empty(
            Status::NotSupported,
            Status::NotSupported
        ));
        assert!(!fan_curve_small_probe_allowed(Status::NotSupported));
        assert!(fan_curve_small_probe_allowed(
            Status::IncompatibleStructVersion
        ));
        assert!(fan_curve_small_probe_allowed(Status::NoImplementation));
        assert!(fan_curves_degrade_to_empty(
            Status::NotSupported,
            Status::IncompatibleStructVersion
        ));
        assert!(!fan_curves_degrade_to_empty(
            Status::Error,
            Status::NotSupported
        ));
        assert!(!fan_curves_degrade_to_empty(
            Status::NotSupported,
            Status::Error
        ));
        // Windows 621.01 signals V2 GetInfo absence with -104 while V1 works;
        // -9/-3 must also fall back.
        assert!(fan_info_v2_falls_back_to_legacy(Status::NotSupported));
        assert!(fan_info_v2_falls_back_to_legacy(
            Status::IncompatibleStructVersion
        ));
        assert!(fan_info_v2_falls_back_to_legacy(Status::NoImplementation));
        assert!(!fan_info_v2_falls_back_to_legacy(Status::Error));
    }

    #[test]
    fn bar_info_versioned_and_legacy_layouts_parse_records() {
        use crate::sys::gpu::{NV_GPU_BAR_INFO, NV_GPU_BAR_INFO_LEGACY};
        assert_eq!(size_of::<NV_GPU_BAR_INFO>(), 328);
        assert_eq!(size_of::<NV_GPU_BAR_INFO_LEGACY>(), 136);
        // The legacy probe backs its 136-byte view with this full allocation.
        assert_eq!(std::mem::offset_of!(NV_GPU_BAR_INFO, bars), 8);
        assert_eq!(std::mem::offset_of!(NV_GPU_BAR_INFO_LEGACY, bars), 8);
        let mut bar = unsafe { std::mem::zeroed::<NV_GPU_BAR_INFO>() };
        bar.version = NV_GPU_BAR_INFO::MAGIC_V2;
        bar.bar_count = 4;
        // Record 0: 16 MiB MMIO at 0xde000000, raw size 0x0100_0000.
        bar.bars.data[0][0..4].copy_from_slice(&0u32.to_le_bytes());
        bar.bars.data[0][4..8].copy_from_slice(&16u32.to_le_bytes());
        bar.bars.data[0][8..16].copy_from_slice(&0xde00_0000u64.to_le_bytes());
        bar.bars.data[0][16..24].copy_from_slice(&0x0100_0000u64.to_le_bytes());
        // Record 1 starts at byte 40 (not 16): 256 MiB VRAM aperture.
        bar.bars.data[1][0..4].copy_from_slice(&1u32.to_le_bytes());
        bar.bars.data[1][4..8].copy_from_slice(&256u32.to_le_bytes());
        bar.bars.data[1][8..16].copy_from_slice(&0xc000_0000u64.to_le_bytes());
        assert_eq!(bar.bar_count(), 4);
        assert_eq!(bar.record(0), Some((0, 16, 0xde00_0000)));
        assert_eq!(bar.record(1), Some((1, 256, 0xc000_0000)));
        assert_eq!(bar.record_size_bytes(0), Some(0x0100_0000));
        assert_eq!(bar.record(4), None);

        let mut legacy = unsafe { std::mem::zeroed::<NV_GPU_BAR_INFO_LEGACY>() };
        legacy.bar_count = 2;
        legacy.bars.data[0] = [7, 16, 0xde00_0000, 0];
        legacy.bars.data[1] = [8, 256, 0xc000_0000, 0];
        assert_eq!(legacy.record(0), Some((7, 16, 0xde00_0000)));
        assert_eq!(legacy.record(1), Some((8, 256, 0xc000_0000)));
        assert_eq!(legacy.record(2), None);
    }

    #[test]
    fn rated_tdp_status_exports_documented_slot_order() {
        use crate::sys::gpu::clock::undocumented::NV_GPU_RATED_TDP_STATUS;
        let mut st = unsafe { std::mem::zeroed::<NV_GPU_RATED_TDP_STATUS>() };
        // 621.40 handler fills array elements into memory slots
        // +16,+32,+20,+28,+24, so logical slots are
        // [mode_0(+16), mode_4(+32), mode_1(+20), mode_3(+28), mode_2(+24)].
        st.mode_0 = 10;
        st.mode_1 = 20;
        st.mode_2 = 30;
        st.mode_3 = 40;
        st.mode_4 = 50;
        assert_eq!(rated_tdp_status_documented_slots(&st), [10, 50, 20, 40, 30]);
    }

    #[test]
    fn vfe_equ_info_tier_cache_fetches_each_stamp_once() {
        let mut cache = BTreeMap::new();
        let calls = Cell::new(0u32);
        let fetch = |stamp: u32| {
            calls.set(calls.get() + 1);
            Ok::<u32, crate::Error>(stamp * 10)
        };
        assert_eq!(
            fetch_cached_tier(&mut cache, 885_828, fetch).unwrap(),
            8_858_280
        );
        assert_eq!(
            fetch_cached_tier(&mut cache, 885_828, fetch).unwrap(),
            8_858_280
        );
        assert_eq!(calls.get(), 1);
        assert_eq!(
            fetch_cached_tier(&mut cache, 83_996, fetch).unwrap(),
            839_960
        );
        assert_eq!(calls.get(), 2);
    }

    fn vbios_test_push_image(
        buf: &mut Vec<u8>,
        sig: [u8; 2],
        vendor: u16,
        device: u16,
        image_type: u8,
        last: bool,
    ) {
        assert!(buf.len().is_multiple_of(512));
        let start = buf.len();
        let size = 512usize;
        buf.resize(start + size, 0xFF);
        let header = start + 0x40;
        buf[start..start + 2].copy_from_slice(&sig);
        buf[start + 0x18..start + 0x1A].copy_from_slice(&0x40u16.to_le_bytes());
        buf[header..header + 4].copy_from_slice(if sig == [0x55, 0xAA] {
            b"PCIR".as_slice()
        } else {
            b"NPDS".as_slice()
        });
        buf[header + 4..header + 6].copy_from_slice(&vendor.to_le_bytes());
        buf[header + 6..header + 8].copy_from_slice(&device.to_le_bytes());
        buf[header + 0x0A..header + 0x0C].copy_from_slice(&0x18u16.to_le_bytes());
        buf[header + 0x10..header + 0x12].copy_from_slice(&1u16.to_le_bytes());
        buf[header + 0x14] = image_type;
        buf[header + 0x15] = if last { 0x80 } else { 0 };
        let sum = buf[start..start + size - 1]
            .iter()
            .fold(0u8, |acc, &b| acc.wrapping_add(b));
        buf[start + size - 1] = sum.wrapping_neg();
    }

    fn vbios_test_chain() -> Vec<u8> {
        let mut img = Vec::new();
        vbios_test_push_image(&mut img, [0x55, 0xAA], 0x10DE, 0x2504, 0, false);
        vbios_test_push_image(&mut img, [0x55, 0xAA], 0, 0, 3, false);
        vbios_test_push_image(&mut img, *b"VN", 0x10DE, 0x2500, 0xE0, false);
        vbios_test_push_image(&mut img, *b"VN", 0x10DE, 0x2504, 0xE0, true);
        img
    }

    #[test]
    fn vbios_image_cap_ladder_is_descending_and_intermediate() {
        assert!(VBIOS_IMAGE_CAP_LADDER.len() >= 8);
        assert_eq!(VBIOS_IMAGE_CAP_LADDER[0], 4 * 1024 * 1024);
        assert!(VBIOS_IMAGE_CAP_LADDER.contains(&1_024_000));
        assert!(
            VBIOS_IMAGE_CAP_LADDER
                .windows(2)
                .all(|w| w[0] > w[1] && w[1] > 0),
            "caps must be strictly descending"
        );
        // Intermediate rungs between the old [4 MiB, 1,024,000] pair cover
        // 1.5/2/2.5/3 MiB driver caps.
        for mib in [3usize, 2] {
            assert!(VBIOS_IMAGE_CAP_LADDER.contains(&(mib * 1024 * 1024)));
        }
        assert!(VBIOS_IMAGE_CAP_LADDER.contains(&2_048_000));
    }

    #[test]
    fn vbios_image_attempt_order_starts_with_62140_exact_cap() {
        let caps = vbios_image_attempt_caps();
        assert_eq!(caps[0], 1_024_000);
        assert_eq!(caps[1], 4 * 1024 * 1024);
        // The exact cap is already present in the historical ladder and is
        // filtered from the tail, so the total length equals the ladder len.
        assert_eq!(caps.len(), VBIOS_IMAGE_CAP_LADDER.len());
        assert_eq!(
            caps.iter().filter(|&&c| c == 1_024_000).count(),
            1,
            "exact cap must not be duplicated"
        );
        assert!(
            caps.windows(2).skip(1).all(|w| w[0] > w[1]),
            "fallback rungs stay descending after the exact-cap first rung"
        );
    }

    #[test]
    fn vbios_security_v1_decode_preserves_raw_and_fields() {
        let info = VbiosSecurityInfo::decode(0x061e_0006, 2026);
        assert_eq!(info.flags, 0x061e_0006);
        assert_eq!(
            (info.status, info.mode, info.day, info.month),
            (6, 0, 30, 6)
        );
        assert_eq!(info.year, 2026);
        assert_eq!(info.date_string().as_deref(), Some("2026-06-30"));
        // zero-date stays unset and is not invented
        let empty = VbiosSecurityInfo::decode(0x0000_0003, 0);
        assert_eq!((empty.status, empty.mode), (3, 0));
        assert_eq!(empty.date_string(), None);
        // P100 0x0203 shape
        let p100 = VbiosSecurityInfo::decode(0x0000_0203, 0);
        assert_eq!((p100.status, p100.mode, p100.day, p100.month), (3, 2, 0, 0));
    }

    #[test]
    fn vbios_security_v2_v3_decode_layouts_and_esc_data() {
        use crate::sys::gpu::{NV_GPU_VBIOS_SECURITY_INFO_V2, NV_GPU_VBIOS_SECURITY_INFO_V3};

        let mut v2 = NV_GPU_VBIOS_SECURITY_INFO_V2 {
            status: 6,
            mode: 2,
            day: 30,
            month: 6,
            year: 2026,
            second_day: 15,
            second_month: 7,
            second_year: 2025,
            ..Default::default()
        };
        for (dst, src) in v2
            .esc_data_oem_info
            .iter_mut()
            .zip(b"N152G614JV hidden".iter())
        {
            *dst = *src as _;
        }
        let d2 = VbiosSecurityInfoV2::decode(&v2);
        assert_eq!(d2.flags, 0x061e_0206);
        assert_eq!(
            (d2.status, d2.mode, d2.day, d2.month, d2.year),
            (6, 2, 30, 6, 2026)
        );
        assert_eq!(
            (d2.second_day, d2.second_month, d2.second_year),
            (15, 7, 2025)
        );
        assert_eq!(d2.date_string().as_deref(), Some("2026-06-30"));
        assert_eq!(d2.second_date_string().as_deref(), Some("2025-07-15"));
        assert_eq!(d2.esc_data_oem_info, "N152G614JV");

        let mut v3 = NV_GPU_VBIOS_SECURITY_INFO_V3 {
            status: 4,
            mode: 3,
            day: 1,
            month: 12,
            year: 2025,
            second_day: 2,
            second_month: 1,
            second_year: 2026,
            subcmd11_low16: 0x1234,
            aux_24_word: 0xABCD,
            ..Default::default()
        };
        for (dst, src) in v3.esc_data_oem_info.iter_mut().zip(b"GPU Board".iter()) {
            *dst = *src as _;
        }
        let d3 = VbiosSecurityInfoV3::decode(&v3);
        assert_eq!(d3.flags, u32::from_le_bytes([4, 3, 1, 12]));
        assert_eq!(
            (d3.status, d3.mode, d3.day, d3.month, d3.year),
            (4, 3, 1, 12, 2025)
        );
        assert_eq!(d3.date_string().as_deref(), Some("2025-12-01"));
        assert_eq!(d3.second_date_string().as_deref(), Some("2026-01-02"));
        assert_eq!(d3.esc_data_oem_info, "GPU Board");
        assert_eq!(d3.subcmd11_low16, 0x1234);
        assert_eq!(d3.aux_24_word, 0xABCD);

        // Full 4096-byte non-NUL field decodes lossily without panic.
        let mut full = NV_GPU_VBIOS_SECURITY_INFO_V2::default();
        for (i, dst) in full.esc_data_oem_info.iter_mut().enumerate() {
            *dst = if i % 2 == 0 { 0xFFu8 } else { b'A' } as _;
        }
        let decoded = VbiosSecurityInfoV2::decode(&full);
        assert_eq!(decoded.esc_data_oem_info.chars().count(), 4096);
    }

    #[test]
    fn vbios_validation_accepts_complete_nvidia_chain() {
        let img = vbios_test_chain();
        let v = validate_vbios_image_bytes(&img, Some((0x10DE, 0x2504))).unwrap();
        assert_eq!(v.legacy_vendor, 0x10DE);
        assert_eq!(v.legacy_device, 0x2504);
        assert_eq!(v.legacy_offset, 0);
        assert_eq!(v.chain_len, 4);
        assert_eq!(v.pci_image_count, 2);
        assert_eq!(v.npds_image_count, 2);
        assert!(v.checksums_ok);
        assert!(v.complete);
        // Without an expected pair the vendor/device identity still validates.
        assert!(validate_vbios_image_bytes(&img, None).is_ok());
    }

    #[test]
    fn vbios_validation_rejects_truncated_corrupt_and_mismatched_images() {
        let img = vbios_test_chain();
        // Expected GPU PCI ID mismatch.
        let err = validate_vbios_image_bytes(&img, Some((0x10DE, 0x2684))).unwrap_err();
        assert!(err.contains("does not match GPU"), "{err}");

        // Truncation at a 512-byte image boundary: dropping the last NPDS
        // leaves the chain without a last-image flag.
        let truncated = img[..img.len() - 512].to_vec();
        let err = validate_vbios_image_bytes(&truncated, None).unwrap_err();
        assert!(err.contains("incomplete/truncated"), "{err}");

        // Truncation inside an image trips the declared-length check.
        let cut = img[..img.len() - 100].to_vec();
        let err = validate_vbios_image_bytes(&cut, None).unwrap_err();
        assert!(err.contains("truncated"), "{err}");

        // Bad additive checksum on a chain image.
        let mut bad_sum = img.clone();
        let last = bad_sum.len() - 1;
        bad_sum[last] = bad_sum[last].wrapping_add(1);
        let err = validate_vbios_image_bytes(&bad_sum, None).unwrap_err();
        assert!(err.contains("checksum"), "{err}");

        // Live-read mode (require_checksums=false) keeps structure/identity
        // strict but returns checksums_ok=false instead of rejecting the
        // image; active romOverride fragments produce this shape.
        let live_bad = validate_vbios_image_bytes_mode(&bad_sum, None, false).unwrap();
        assert!(!live_bad.checksums_ok);
        assert!(live_bad.complete);
        let cut_live = validate_vbios_image_bytes_mode(&cut, None, false).unwrap_err();
        assert!(cut_live.contains("truncated"), "{cut_live}");

        // Identity disagreement on an NPDS image (checksum repaired so the
        // identity gate is what fires).
        let mut bad_id = img.clone();
        let third = 1024 + 0x40; // NPDS data image start 0x400, header +0x40
        bad_id[third + 6..third + 8].copy_from_slice(&0x2684u16.to_le_bytes());
        let start = 1024usize;
        let end = start + 512;
        bad_id[end - 1] = 0;
        let sum = bad_id[start..end - 1]
            .iter()
            .fold(0u8, |acc, &b| acc.wrapping_add(b));
        bad_id[end - 1] = sum.wrapping_neg();
        let err = validate_vbios_image_bytes(&bad_id, None).unwrap_err();
        assert!(err.contains("disagrees"), "{err}");
    }

    #[test]
    fn tgp_watt_range_filters_gb10_min_max_sentinels_and_sets_unbounded() {
        // GB10 board row: min=0 sentinel, default=140 W, max=5001000 sentinel.
        let r = tgp_watt_range_from_row(11, 0, 140_000, 5_001_000);
        assert_eq!(r.policy_index, 11);
        assert!(r.policy_index_known);
        assert_eq!(
            r.policy_index_source,
            TgpPolicyIndexSource::ScannedPolicyRow
        );
        assert_eq!(r.raw_row_offset, None);
        assert_eq!(r.min_mw, None, "min=0 is a sentinel, never 0.0 W");
        assert_eq!(r.default_mw, Some(140_000));
        assert_eq!(r.max_mw, None);
        assert!(r.unbounded, "absent max after sentinel filter is unbounded");
        assert!(r.is_unbounded());
        assert!(r.has_known_policy_index());

        // Fully real row stays bounded.
        let r = tgp_watt_range_from_row(2, 100_000, 140_000, 160_000);
        assert_eq!(r.min_mw, Some(100_000));
        assert_eq!(r.max_mw, Some(160_000));
        assert!(!r.unbounded);

        // 1001 sentinel markers filter on both ends; max=0 also unbounded.
        let r = tgp_watt_range_from_row(3, 1_001_000, 140_000, 1_001_000);
        assert_eq!(r.min_mw, None);
        assert_eq!(r.max_mw, None);
        assert!(r.unbounded);
        let r = tgp_watt_range_from_row(4, 0, 140_000, 0);
        assert_eq!(r.min_mw, None);
        assert_eq!(r.max_mw, None);
        assert!(r.unbounded);
    }

    #[test]
    fn tgp_watt_range_unknown_policy_index_and_scan_identity_are_explicit() {
        // No plausible row but the driver reported an active index: preserve
        // it instead of replacing it with a legacy hardcoded 2.
        let r = tgp_watt_range_no_plausible_row(Some(7));
        assert_eq!(r.policy_index, 7);
        assert!(r.policy_index_known);
        assert_eq!(r.policy_index_source, TgpPolicyIndexSource::DriverActive);
        assert_eq!(r.raw_row_offset, None);
        assert_eq!((r.min_mw, r.default_mw, r.max_mw), (None, None, None));
        assert!(r.unbounded);
        assert!(r.has_known_policy_index());

        // No active index either: clearly unknown, never fabricated as 2.
        let r = tgp_watt_range_no_plausible_row(None);
        assert_eq!(r.policy_index, TGP_POLICY_INDEX_UNKNOWN);
        assert!(!r.policy_index_known);
        assert_eq!(r.policy_index_source, TgpPolicyIndexSource::Unavailable);
        assert_eq!(r.raw_row_offset, None);
        assert_eq!((r.min_mw, r.default_mw, r.max_mw), (None, None, None));
        assert!(r.unbounded);
        assert!(!r.has_known_policy_index());

        // Small-stamp pattern scan found values but no policy-table index:
        // report unknown index + raw row byte offset identity.
        let r = tgp_watt_range_from_pattern_scan(64, 100_000, 140_000, 160_000);
        assert_eq!(r.policy_index, TGP_POLICY_INDEX_UNKNOWN);
        assert!(!r.policy_index_known);
        assert_eq!(
            r.policy_index_source,
            TgpPolicyIndexSource::UnindexedPatternScan
        );
        assert_eq!(r.raw_row_offset, Some(64));
        assert_eq!(r.min_mw, Some(100_000));
        assert_eq!(r.default_mw, Some(140_000));
        assert_eq!(r.max_mw, Some(160_000));
        assert!(!r.unbounded);
        assert!(!r.has_known_policy_index());
    }

    #[test]
    fn vfe_raw_control_rejects_short_or_wrong_header_without_panicking() {
        use clock::undocumented::vfe_var_control as layout;
        // 4..11-byte blocks used to panic in read_u32 after the gates;
        // every non-full-size block is now a clean ArgumentRange error.
        for len in [0usize, 4, 8, 11, 12, layout::ENTRIES, layout::SIZE - 1] {
            let mut buf = vec![0u8; len];
            if len >= 4 {
                buf[..4].copy_from_slice(&layout::MAGIC.to_le_bytes());
            }
            assert!(
                validate_vfe_var_control_raw_block(&buf).is_err(),
                "len {len} must be rejected"
            );
        }
        let mut oversized = vec![0u8; layout::SIZE + 1];
        oversized[..4].copy_from_slice(&layout::MAGIC.to_le_bytes());
        assert!(validate_vfe_var_control_raw_block(&oversized).is_err());

        let mut buf = vec![0u8; layout::SIZE];
        assert!(validate_vfe_var_control_raw_block(&buf).is_err());
        buf[..4].copy_from_slice(&layout::MAGIC.to_le_bytes());
        let (mask, count) = validate_vfe_var_control_raw_block(&buf).unwrap();
        assert_eq!((mask, count), (0, 0));
        buf[layout::MASK..layout::MASK + 4].copy_from_slice(&0x1F00u32.to_le_bytes());
        buf[layout::COUNT..layout::COUNT + 4].copy_from_slice(&300u32.to_le_bytes());
        let (mask, count) = validate_vfe_var_control_raw_block(&buf).unwrap();
        assert_eq!(mask, 0x1F00);
        assert_eq!(count, layout::MAX_ENTRIES as u32);
    }

    #[test]
    fn dnotify_cap_filters_unpopulated_and_unbounded_sentinels() {
        assert_eq!(clean_dnotify_power_mw(None), None);
        assert_eq!(clean_dnotify_power_mw(Some(0)), None);
        assert_eq!(clean_dnotify_power_mw(Some(1_001_000)), None);
        assert_eq!(clean_dnotify_power_mw(Some(5_001_000)), None);
        assert_eq!(clean_dnotify_power_mw(Some(55_000)), Some(55_000));
    }

    #[test]
    fn private_clk_domains_info_decoder_reads_v1_route_records() {
        let put = |buf: &mut [u8], off: usize, v: u32| {
            buf[off..off + 4].copy_from_slice(&v.to_le_bytes());
        };
        let mut buf = vec![0u8; 0x9d8];
        put(&mut buf, 0, 0x109D8);
        put(&mut buf, 8, 0x1f);
        let types = [15u32, 15, 12, 15, 15];
        let routes = [0u32, 1, 4, 21, 20];
        for i in 0..5usize {
            let base = 0x58 + i * 0x4c;
            put(&mut buf, base, types[i]);
            put(&mut buf, base + 4, routes[i]);
        }
        let decoded = decode_private_clk_domains_info(0x109D8, &buf).unwrap();
        assert_eq!(decoded.mask, 0x1f);
        assert_eq!(decoded.records.len(), 5);
        assert_eq!(
            decoded
                .records
                .iter()
                .map(|r| r.route_id)
                .collect::<Vec<_>>(),
            routes
        );
        // Duplicate route IDs violate the routing-table invariant.
        put(&mut buf, 0x58 + 0x4c + 4, 0);
        assert!(decode_private_clk_domains_info(0x109D8, &buf).is_none());
        // Unmodeled higher tier remains honest None.
        assert!(decode_private_clk_domains_info(0x70700, &buf).is_none());
    }

    #[test]
    fn private_clk_domains_tier_buffers_cover_handler_write_extents() {
        use clock::undocumented::CLK_DOMAINS_INFO_PRIVATE_ACCEPTED_STAMPS;
        // Every accepted tier must have an explicit safe geometry.
        for stamp in CLK_DOMAINS_INFO_PRIVATE_ACCEPTED_STAMPS {
            let len = clk_domains_info_private_tier_buf_len(stamp)
                .unwrap_or_else(|| panic!("stamp {stamp:#x} has no buffer geometry"));
            assert!(len >= (stamp & 0xFFFF) as usize);
        }
        // Modeled tiers: handler fills 32 bit-indexed slots; declared low-16
        // size is exactly base + 32*stride.
        for (stamp, base, stride) in [
            (0x109D8u32, 0x58usize, 0x4cusize),
            (0x21624, 0xa4, 0xac),
            (0x34128, 0xa8, 0x204),
            (0x486AC, 0xac, 0x430),
        ] {
            let len = clk_domains_info_private_tier_buf_len(stamp).unwrap();
            assert_eq!(len, (stamp & 0xFFFF) as usize);
            assert_eq!(len, base + 32 * stride, "tier {stamp:#x}");
            assert!(base + 31 * stride + 8 <= len, "bit 31 record fits");
        }
        // Hidden 0x506AC copy-out: base 0xac + 32 bit-indexed 0x830 records.
        let copy_out_extent = 0xac + 32 * 0x830usize;
        assert_eq!(copy_out_extent, 0x106AC);
        assert!(
            clk_domains_info_private_tier_buf_len(0x506AC).unwrap() >= copy_out_extent,
            "0x506AC full-mask copy-out must fit"
        );
        // Hidden 0x70700 direct-write path: bit-31 record base + fixed
        // field max (0x684 + 4 bytes) and the type-0x10 sub-record loop
        // worst case (68*31 + 396 + 4 bytes).
        let fixed_extent = 31 * 0x830usize + 0x684 + 4;
        assert_eq!(fixed_extent, 0x10458);
        let subrecord_extent = 31 * 0x830usize + 68 * 31 + 396 + 4;
        assert_eq!(subrecord_extent, 0x1079C);
        assert!(
            clk_domains_info_private_tier_buf_len(0x70700).unwrap() >= subrecord_extent,
            "0x70700 bit-31 direct write must fit"
        );
        assert!(CLK_DOMAINS_PRIVATE_HIDDEN_TIER_CAPACITY >= subrecord_extent);
        assert_eq!(clk_domains_info_private_tier_buf_len(0x12345), None);
    }

    #[test]
    fn private_clk_domains_info_decoder_uses_bit_indexed_slots_all_tiers() {
        let put = |buf: &mut [u8], off: usize, v: u32| {
            buf[off..off + 4].copy_from_slice(&v.to_le_bytes());
        };
        // Sparse mask: bits 0, 2, 4 and 31 present (non-contiguous + top bit).
        let mask = 0x8000_0015u32;
        let bits = [0u32, 2, 4, 31];
        let routes = [0u32, 21, 20, 4];
        for (stamp, base, stride) in [
            (0x109D8u32, 0x58usize, 0x4cusize),
            (0x21624, 0xa4, 0xac),
            (0x34128, 0xa8, 0x204),
            (0x486AC, 0xac, 0x430),
        ] {
            let len = clk_domains_info_private_tier_buf_len(stamp).unwrap();
            let mut buf = vec![0u8; len];
            put(&mut buf, 0, stamp);
            put(&mut buf, 8, mask);
            for (slot, &bit) in bits.iter().enumerate() {
                let off = base + bit as usize * stride;
                put(&mut buf, off, 15);
                put(&mut buf, off + 4, routes[slot]);
            }
            // Decoy at the old dense-compacted slot for bit 2 would be
            // base+1*stride; its route duplicates 0 so reading it fails.
            put(&mut buf, base + stride, 12);
            put(&mut buf, base + stride + 4, 0);
            let decoded = decode_private_clk_domains_info(stamp, &buf).unwrap();
            assert_eq!(decoded.mask, mask, "tier {stamp:#x}");
            assert_eq!(
                decoded.records.iter().map(|r| r.bit).collect::<Vec<_>>(),
                bits,
                "tier {stamp:#x} must index slots by bit, not dense count"
            );
            assert_eq!(
                decoded
                    .records
                    .iter()
                    .map(|r| r.route_id)
                    .collect::<Vec<_>>(),
                routes,
                "tier {stamp:#x}"
            );
        }
    }

    #[test]
    fn vfp_control_unmodeled_helper_tiers_map_to_no_layout() {
        use clock::undocumented::clk_vfp_control as cfg;
        assert_eq!(
            vfp_control_layout_for_stamp(cfg::MAGIC),
            Some(VfpControlLayout::Modern)
        );
        assert_eq!(
            vfp_control_layout_for_stamp(cfg::MAGIC_SNAPSHOT),
            Some(VfpControlLayout::Legacy)
        );
        // Accepted-but-unmodeled helper tiers and the explicitly unsupported
        // 0x16004 stamp must not be decoded with either modeled geometry.
        for stamp in [0x62040u32, 0xB407C, 0x149484, cfg::MAGIC_LEGACY] {
            assert_eq!(
                vfp_control_layout_for_stamp(stamp),
                None,
                "stamp {stamp:#x} must be treated as unmodeled"
            );
        }
        // Seeding follows the accepted control layout, not the GetInfo age:
        // a modern-info driver that falls back to 0x14420 must still seed the
        // legacy bitmap, and 0x474604 always gets the canonical masks.
        for legacy_info in [false, true] {
            assert!(!vfp_control_uses_legacy_seed(cfg::MAGIC, legacy_info));
            assert!(vfp_control_uses_legacy_seed(
                cfg::MAGIC_SNAPSHOT,
                legacy_info
            ));
            // Unmodeled helper probe keeps the GetInfo-age hint.
            assert_eq!(
                vfp_control_uses_legacy_seed(0x62040, legacy_info),
                legacy_info
            );
        }
    }
}

// ---------------------------------------------------------------------------
// Promoted safe read-only helpers (canonical GPU family home).
// ---------------------------------------------------------------------------

use crate::sys::gpu::{
    NV_GPU_PCIE_INFO_V1, NV_GPU_PCIE_INFO_V1_STAMP, NV_GPU_PCIE_INFO_V2, NV_GPU_PCIE_INFO_V2_STAMP,
    NV_GPU_PCIE_INFO_V3, NV_GPU_PCIE_INFO_V3_STAMP, NV_GPU_PCIE_INFO_V4, NV_GPU_PCIE_INFO_V4_STAMP,
    NV_GPU_PCIE_LINK_SWITCH_ERROR_INFO_V1, NV_GPU_PCIE_LINK_SWITCH_ERROR_INFO_V1_STAMP,
    NV_GPU_PCIE_LTR_INFO_V1, NV_GPU_PCIE_LTR_INFO_V1_STAMP, NV_GPU_PERF_VF_TABLES_GET_INFO_V1_SIZE,
    NV_GPU_PERF_VF_TABLES_GET_INFO_V1_STAMP, NV_GPU_PERF_VF_TABLES_GET_INFO_V2_SIZE,
    NV_GPU_PERF_VF_TABLES_GET_INFO_V2_STAMP, NV_GPU_VBIOS_OEM_INFO_V1,
    NV_GPU_VBIOS_OEM_INFO_V1_STAMP,
};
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

/// Structured raw result from `NvAPI_GPU_PerfVfTablesGetInfo` (0x3F475F9B).
///
/// Reference 620.73.04 handler `0x6dfa0` / local x86_64 620.70.10 handler
/// `0x7a5d0` (RM `0x2080A0A0`/`0x2080A0A1`) accept V1 stamp `0x10a0c`
/// (2572 B) and V2 stamp `0x2100c` (4108 B). They leave the version dword
/// untouched, write the primary entry count at +0x04 (capped at 64) and a
/// secondary count at +0x408 (capped at 64 for V1 / 128 for V2). The entry
/// record tables themselves are not modeled, so only the stamps/counts are
/// decoded and `raw` carries the untouched bytes for later analysis. This is a
/// raw-only read: no GUI/CLI projection currently interprets the record
/// tables.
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

    /// Read-only structured helper for `NvAPI_GPU_PerfVfTablesGetInfo`
    /// (0x3F475F9B).
    ///
    /// Tries the V2 stamp `0x2100c` (4108 B) first, then falls back to V1
    /// `0x10a0c` (2572 B) on `NVAPI_INCOMPATIBLE_STRUCT_VERSION (-9)` (both are
    /// accepted by the reference 620.73.04 handler `0x6dfa0` and local
    /// 620.70.10 handler `0x7a5d0`; live GB10 returned status 0 with empty
    /// tables for both, per `09-gap-fill-1.stage2a-archive.md` §4.1).
    /// Validates the echoed stamp and the handler's count caps (64 primary;
    /// 64 V1 / 128 V2 secondary), and decodes only the counts written at +0x04
    /// and +0x408 from the shim handler disassembly; entry record tables
    /// remain opaque in `raw` (raw-only limitation — no high-level projection
    /// decodes them). This is a read-only GET; no safe write API is exposed for
    /// this family.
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

/// One link record decoded from `NvAPI_GPU_GetPCIEInfo` (0xE3795199).
///
/// Field names mirror the wire layout; semantics beyond the documented value
/// sets (speed codes, lane counts, opaque 2-bit flags) are not asserted.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Default, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PcieLinkRecord {
    /// Speed code (`0/2500/5000/8000/16000`; overrides also `32000/64000`).
    pub speed_max: u32,
    /// Raw B generation nibble/value or `0xFFFFFFFF` sentinel; `None` for V1.
    pub gen_b: Option<u32>,
    /// Maximum lane count (6-bit field).
    pub width_max: u32,
    /// Opaque 2-bit B field.
    pub flags_b: u32,
    /// Side A speed code.
    pub speed_a: u32,
    /// Side A generation; `None` for V1 compressed records.
    pub gen_a: Option<u32>,
    /// Side A lane count (6-bit field).
    pub width_a: u32,
    /// Opaque 2-bit A field.
    pub flags_a: u32,
}

/// V3/V4 trailer fields from `NvAPI_GPU_GetPCIEInfo`.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Default, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PcieTrailer {
    pub a4: u32,
    pub a8: u32,
    pub flags_ac: u32,
    pub flag_ac_bit0: bool,
    /// V4 `link_state_b0` (0..3 observed); `None` for V3.
    pub mode_b0: Option<u32>,
}

/// Decoded `NvAPI_GPU_GetPCIEInfo` result.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Default, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PcieInfo {
    /// Accepted stamp sent to the handler and left untouched at `+0x00`.
    pub stamp: u32,
    /// Wire layout version (1..=4).
    pub version: u8,
    pub records: Vec<PcieLinkRecord>,
    /// V3/V4 trailer; `None` for V1/V2.
    pub trailer: Option<PcieTrailer>,
    /// True for V3/V4: the handler returns OK even if the final
    /// D3DKMTEscape fails, so zero trailer fields may mean "unavailable", not
    /// a measured zero.
    pub trailer_may_be_zero: bool,
    /// Full raw wire buffer (0x64/0xA4/0xB0/0xB4 bytes for V1..V4); omitted
    /// from serialized output to keep `get-info` compact.
    #[cfg_attr(feature = "serde", serde(skip_serializing, default))]
    pub raw: Vec<u8>,
}

impl PcieInfo {
    fn check_stamp(version: u32, expected: u32) -> crate::NvapiResult<()> {
        if version == expected {
            Ok(())
        } else {
            Err(crate::NvapiError::new(
                sys::Api::NvAPI_GPU_GetPCIEInfo,
                sys::Status::Error,
            ))
        }
    }

    fn decode_record(
        raw: &sys::gpu::NV_GPU_PCIE_INFO_RECORD,
    ) -> crate::NvapiResult<PcieLinkRecord> {
        if raw.width_max > 0x3f || raw.width_a > 0x3f || raw.flags_a > 3 || raw.flags_b > 3 {
            return Err(crate::NvapiError::new(
                sys::Api::NvAPI_GPU_GetPCIEInfo,
                sys::Status::Error,
            ));
        }
        Ok(PcieLinkRecord {
            speed_max: raw.speed_max,
            gen_b: Some(raw.gen_b),
            width_max: raw.width_max,
            flags_b: raw.flags_b,
            speed_a: raw.speed_a,
            gen_a: Some(raw.gen_a),
            width_a: raw.width_a,
            flags_a: raw.flags_a,
        })
    }

    fn decode_record_v1(
        raw: &sys::gpu::NV_GPU_PCIE_INFO_RECORD_V1,
    ) -> crate::NvapiResult<PcieLinkRecord> {
        if raw.width_max > 0x3f || raw.width_a > 0x3f || raw.flags_a > 3 || raw.flags_b > 3 {
            return Err(crate::NvapiError::new(
                sys::Api::NvAPI_GPU_GetPCIEInfo,
                sys::Status::Error,
            ));
        }
        Ok(PcieLinkRecord {
            speed_max: raw.speed_max,
            gen_b: None,
            width_max: raw.width_max,
            flags_b: raw.flags_b,
            speed_a: raw.speed_a,
            gen_a: None,
            width_a: raw.width_a,
            flags_a: raw.flags_a,
        })
    }

    fn from_v4(wire: NV_GPU_PCIE_INFO_V4) -> crate::NvapiResult<Self> {
        Self::check_stamp(wire.version, NV_GPU_PCIE_INFO_V4_STAMP)?;
        let raw = wire_bytes(&wire).to_vec();
        let records = wire
            .records
            .iter()
            .map(Self::decode_record)
            .collect::<crate::NvapiResult<Vec<_>>>()?;
        let trailer = PcieTrailer {
            a4: wire.trailer_a4,
            a8: wire.trailer_a8,
            flags_ac: wire.flags_ac,
            flag_ac_bit0: (wire.flags_ac & 1) != 0,
            mode_b0: Some(wire.link_state_b0),
        };
        Ok(Self {
            stamp: wire.version,
            version: 4,
            records,
            trailer: Some(trailer),
            trailer_may_be_zero: true,
            raw,
        })
    }

    fn from_v3(wire: NV_GPU_PCIE_INFO_V3) -> crate::NvapiResult<Self> {
        Self::check_stamp(wire.version, NV_GPU_PCIE_INFO_V3_STAMP)?;
        let raw = wire_bytes(&wire).to_vec();
        let records = wire
            .records
            .iter()
            .map(Self::decode_record)
            .collect::<crate::NvapiResult<Vec<_>>>()?;
        let trailer = PcieTrailer {
            a4: wire.trailer_a4,
            a8: wire.trailer_a8,
            flags_ac: wire.flags_ac,
            flag_ac_bit0: (wire.flags_ac & 1) != 0,
            mode_b0: None,
        };
        Ok(Self {
            stamp: wire.version,
            version: 3,
            records,
            trailer: Some(trailer),
            trailer_may_be_zero: true,
            raw,
        })
    }

    fn from_v2(wire: NV_GPU_PCIE_INFO_V2) -> crate::NvapiResult<Self> {
        Self::check_stamp(wire.version, NV_GPU_PCIE_INFO_V2_STAMP)?;
        let raw = wire_bytes(&wire).to_vec();
        let records = wire
            .records
            .iter()
            .map(Self::decode_record)
            .collect::<crate::NvapiResult<Vec<_>>>()?;
        Ok(Self {
            stamp: wire.version,
            version: 2,
            records,
            trailer: None,
            trailer_may_be_zero: false,
            raw,
        })
    }

    fn from_v1(wire: NV_GPU_PCIE_INFO_V1) -> crate::NvapiResult<Self> {
        Self::check_stamp(wire.version, NV_GPU_PCIE_INFO_V1_STAMP)?;
        let raw = wire_bytes(&wire).to_vec();
        let records = wire
            .records
            .iter()
            .map(Self::decode_record_v1)
            .collect::<crate::NvapiResult<Vec<_>>>()?;
        Ok(Self {
            stamp: wire.version,
            version: 1,
            records,
            trailer: None,
            trailer_may_be_zero: false,
            raw,
        })
    }
}

/// Decoded `NvAPI_GPU_GetPCIELtrInfo` (0xD662113A) result.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PcieLtrInfo {
    /// Raw flags byte written by the handler (bits 0..2).
    pub flags: u8,
    /// Bit view of [`Self::flags`].
    pub flag_bits: [bool; 3],
    /// Wire field at `+6` (RM response `+54`, opaque).
    pub value_a: u16,
    /// Wire field at `+8` (RM response `+56`, opaque).
    pub scale_a: u8,
    /// Wire field at `+10` (RM response `+58`, opaque).
    pub value_b: u16,
    /// Wire field at `+12` (RM response `+60`, opaque).
    pub scale_b: u8,
}

impl PcieLtrInfo {
    fn from_wire(wire: NV_GPU_PCIE_LTR_INFO_V1) -> crate::NvapiResult<Self> {
        if wire.version != NV_GPU_PCIE_LTR_INFO_V1_STAMP {
            return Err(crate::NvapiError::new(
                sys::Api::NvAPI_GPU_GetPCIELtrInfo,
                sys::Status::Error,
            ));
        }
        // The handler only writes flags bits 0..2; bits 3..7 stay from the
        // caller's zero-initialized buffer. Nonzero here means unexpected RMW.
        if wire.flags & 0xF8 != 0 {
            return Err(crate::NvapiError::new(
                sys::Api::NvAPI_GPU_GetPCIELtrInfo,
                sys::Status::Error,
            ));
        }
        Ok(Self {
            flags: wire.flags,
            flag_bits: [
                (wire.flags & 0b001) != 0,
                (wire.flags & 0b010) != 0,
                (wire.flags & 0b100) != 0,
            ],
            value_a: wire.value_a,
            scale_a: wire.scale_a,
            value_b: wire.value_b,
            scale_b: wire.scale_b,
        })
    }
}

/// Decoded `NvAPI_GPU_GetPCIELinkSwitchErrorInfo` (0xA96BDDF9) result.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PcieLinkSwitchErrorInfo {
    /// RM 0x20801823 subcmd 0x1A (opaque).
    pub value_a: u32,
    /// RM 0x20801823 subcmd 0x19 (opaque).
    pub value_b: u32,
}

impl PcieLinkSwitchErrorInfo {
    fn from_wire(wire: NV_GPU_PCIE_LINK_SWITCH_ERROR_INFO_V1) -> crate::NvapiResult<Self> {
        if wire.version != NV_GPU_PCIE_LINK_SWITCH_ERROR_INFO_V1_STAMP {
            return Err(crate::NvapiError::new(
                sys::Api::NvAPI_GPU_GetPCIELinkSwitchErrorInfo,
                sys::Status::Error,
            ));
        }
        Ok(Self {
            value_a: wire.value_a,
            value_b: wire.value_b,
        })
    }
}

impl PhysicalGpu {
    /// Read-only `NvAPI_GPU_GetPCIEInfo` (0xE3795199) helper.
    ///
    /// Tries V4 `0x400B4` (0xB4 B) → V3 `0x300B0` (0xB0 B) → V2 `0x200A4`
    /// (0xA4 B) → V1 `0x10064` (0x64 B), falling back only on
    /// `NVAPI_INCOMPATIBLE_STRUCT_VERSION (-9)`. Each tier is fully
    /// zero-initialized with the matching stamp. Widths > 0x3f, flags > 3, or
    /// a changed echoed stamp are rejected. V3/V4 set `trailer_may_be_zero=true`
    /// because a failed trailing D3DKMTEscape still returns OK.
    pub fn pcie_info(&self) -> crate::NvapiResult<PcieInfo> {
        trace!("gpu.pcie_info()");
        macro_rules! try_tier {
            ($ty:ident, $conv:ident) => {{
                let mut wire = sys::gpu::$ty::default();
                let status = unsafe {
                    sys::api::NvAPI_GPU_GetPCIEInfo(
                        *self.handle(),
                        std::ptr::from_mut(&mut wire).cast(),
                    )
                };
                match crate::status_result(sys::Api::NvAPI_GPU_GetPCIEInfo, status) {
                    Ok(()) => return PcieInfo::$conv(wire),
                    Err(err) if err.status == sys::Status::IncompatibleStructVersion => {}
                    Err(err) => return Err(err),
                }
            }};
        }
        try_tier!(NV_GPU_PCIE_INFO_V4, from_v4);
        try_tier!(NV_GPU_PCIE_INFO_V3, from_v3);
        try_tier!(NV_GPU_PCIE_INFO_V2, from_v2);
        try_tier!(NV_GPU_PCIE_INFO_V1, from_v1);
        Err(crate::NvapiError::new(
            sys::Api::NvAPI_GPU_GetPCIEInfo,
            sys::Status::IncompatibleStructVersion,
        ))
    }

    /// Read-only `NvAPI_GPU_GetPCIELtrInfo` (0xD662113A) helper.
    ///
    /// Exact stamp `0x10010` (16 B); zero-inits the full buffer and validates
    /// the echoed stamp and that flags bits 3..7 stayed zero.
    pub fn pcie_ltr_info(&self) -> crate::NvapiResult<PcieLtrInfo> {
        trace!("gpu.pcie_ltr_info()");
        let mut wire = NV_GPU_PCIE_LTR_INFO_V1::default();
        let status = unsafe {
            sys::api::NvAPI_GPU_GetPCIELtrInfo(*self.handle(), std::ptr::from_mut(&mut wire).cast())
        };
        crate::status_result(sys::Api::NvAPI_GPU_GetPCIELtrInfo, status)?;
        PcieLtrInfo::from_wire(wire)
    }

    /// Read-only `NvAPI_GPU_GetPCIELinkSwitchErrorInfo` (0xA96BDDF9) helper.
    ///
    /// Exact stamp `0x1000C` (12 B); zero-inits before the call so a failed
    /// call cannot leak a partial `value_a`.
    pub fn pcie_link_switch_error_info(&self) -> crate::NvapiResult<PcieLinkSwitchErrorInfo> {
        trace!("gpu.pcie_link_switch_error_info()");
        let mut wire = NV_GPU_PCIE_LINK_SWITCH_ERROR_INFO_V1::default();
        let status = unsafe {
            sys::api::NvAPI_GPU_GetPCIELinkSwitchErrorInfo(
                *self.handle(),
                std::ptr::from_mut(&mut wire).cast(),
            )
        };
        crate::status_result(sys::Api::NvAPI_GPU_GetPCIELinkSwitchErrorInfo, status)?;
        PcieLinkSwitchErrorInfo::from_wire(wire)
    }
}

/// Neutral VBIOS OEM strings from `NvAPI_GPU_GetVbiosOemInfo` (0xBCA92AD5).
///
/// Slot names mirror the API output offsets (`slot0` at +0x04, `slot2` at
/// +0x44, `slot3` at +0x84; slot 1 is omitted by the handler). The values are
/// opaque OEM strings, not mapped to BIT parser fields.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct VbiosOemInfo {
    pub slot0: String,
    pub slot2: String,
    pub slot3: String,
}

fn short_string_to_string(s: &sys::types::NvAPI_ShortString) -> String {
    // str_bytes stops at the first NUL or 64 bytes; lossy conversion never panics.
    s.to_string_lossy().into_owned()
}

impl PhysicalGpu {
    /// Read-only `NvAPI_GPU_GetVbiosOemInfo` (0xBCA92AD5) helper.
    ///
    /// Requires exact stamp `0x100C4` (196 B). Zero-inits the full struct so
    /// bytes after each NUL remain deterministic; strings preserve whitespace
    /// and invalid UTF-8 is replaced lossily.
    pub fn vbios_oem_info(&self) -> crate::NvapiResult<VbiosOemInfo> {
        trace!("gpu.vbios_oem_info()");
        let mut wire = NV_GPU_VBIOS_OEM_INFO_V1::default();
        let status = unsafe {
            sys::api::NvAPI_GPU_GetVbiosOemInfo(
                *self.handle(),
                std::ptr::from_mut(&mut wire).cast(),
            )
        };
        crate::status_result(sys::Api::NvAPI_GPU_GetVbiosOemInfo, status)?;
        if wire.version.data != NV_GPU_VBIOS_OEM_INFO_V1_STAMP {
            return Err(crate::NvapiError::new(
                sys::Api::NvAPI_GPU_GetVbiosOemInfo,
                sys::Status::Error,
            ));
        }
        Ok(VbiosOemInfo {
            slot0: short_string_to_string(&wire.slot0),
            slot2: short_string_to_string(&wire.slot2),
            slot3: short_string_to_string(&wire.slot3),
        })
    }

    /// Read-only `NvAPI_GPU_GetVbiosMxmVersion` (0xE1D5DABA) helper.
    ///
    /// The handler takes a raw `*mut u32` (no version stamp) and returns the
    /// private `BIOS_GET_INFO` index-6 dword. Values and units are unproven;
    /// `0` does not prove a non-MXM board.
    pub fn vbios_mxm_version(&self) -> crate::NvapiResult<u32> {
        trace!("gpu.vbios_mxm_version()");
        let mut version = 0u32;
        let status = unsafe {
            sys::api::NvAPI_GPU_GetVbiosMxmVersion(
                *self.handle(),
                std::ptr::from_mut(&mut version).cast(),
            )
        };
        crate::status_result(sys::Api::NvAPI_GPU_GetVbiosMxmVersion, status)?;
        Ok(version)
    }
}

fn wire_bytes<T>(value: &T) -> &[u8] {
    // SAFETY: all callers pass #[repr(C)] fully initialized wire structs with
    // no implicit padding; length is exactly size_of::<T>().
    unsafe {
        core::slice::from_raw_parts((value as *const T).cast::<u8>(), core::mem::size_of::<T>())
    }
}

#[cfg(test)]
mod promoted_helper_tests {
    use super::*;
    use crate::PowerConnectorStatus;

    #[test]
    fn perf_vf_tables_layout_constants_pin_sizes_and_stamps() {
        assert_eq!(NV_GPU_PERF_VF_TABLES_GET_INFO_V1_STAMP, 0x0001_0A0C);
        assert_eq!(NV_GPU_PERF_VF_TABLES_GET_INFO_V1_SIZE, 0x0A0C);
        assert_eq!(NV_GPU_PERF_VF_TABLES_GET_INFO_V2_STAMP, 0x0002_100C);
        assert_eq!(NV_GPU_PERF_VF_TABLES_GET_INFO_V2_SIZE, 0x100C);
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

    #[test]
    fn pcie_wire_layout_constants_pin_sizes_offsets_stamps() {
        use core::mem::size_of;
        assert_eq!(NV_GPU_PCIE_INFO_V1_STAMP, 0x0001_0064);
        assert_eq!(NV_GPU_PCIE_INFO_V2_STAMP, 0x0002_00A4);
        assert_eq!(NV_GPU_PCIE_INFO_V3_STAMP, 0x0003_00B0);
        assert_eq!(NV_GPU_PCIE_INFO_V4_STAMP, 0x0004_00B4);
        assert_eq!(NV_GPU_PCIE_LTR_INFO_V1_STAMP, 0x0001_0010);
        assert_eq!(NV_GPU_PCIE_LINK_SWITCH_ERROR_INFO_V1_STAMP, 0x0001_000C);
        assert_eq!(size_of::<NV_GPU_PCIE_INFO_V1>(), 0x64);
        assert_eq!(size_of::<NV_GPU_PCIE_INFO_V2>(), 0xA4);
        assert_eq!(size_of::<NV_GPU_PCIE_INFO_V3>(), 0xB0);
        assert_eq!(size_of::<NV_GPU_PCIE_INFO_V4>(), 0xB4);
        assert_eq!(size_of::<NV_GPU_PCIE_LTR_INFO_V1>(), 0x10);
        assert_eq!(size_of::<NV_GPU_PCIE_LINK_SWITCH_ERROR_INFO_V1>(), 0x0C);
    }

    #[test]
    fn pcie_v4_fixture_decodes_records_and_trailer() {
        let mut wire = NV_GPU_PCIE_INFO_V4::default();
        wire.records[0] = sys::gpu::NV_GPU_PCIE_INFO_RECORD {
            speed_max: 16000,
            gen_b: 4,
            width_max: 8,
            flags_b: 0,
            speed_a: 16000,
            gen_a: 4,
            width_a: 8,
            flags_a: 0,
        };
        wire.records[1].speed_max = 2500;
        wire.records[1].gen_b = 1;
        wire.records[1].speed_a = 64000;
        wire.records[1].gen_a = 6;
        wire.records[2].gen_b = 0xFFFF_FFFF;
        wire.trailer_a4 = 0x1111_2222;
        wire.trailer_a8 = 0x3333_4444;
        wire.flags_ac = 1;
        wire.link_state_b0 = 2;
        let decoded = PcieInfo::from_v4(wire).unwrap();
        assert_eq!(decoded.stamp, 0x0004_00B4);
        assert_eq!(decoded.version, 4);
        assert_eq!(decoded.records.len(), 5);
        assert_eq!(decoded.records[0].speed_max, 16000);
        assert_eq!(decoded.records[0].gen_b, Some(4));
        assert_eq!(decoded.records[1].gen_a, Some(6));
        assert_eq!(decoded.records[2].gen_b, Some(0xFFFF_FFFF));
        let trailer = decoded.trailer.as_ref().unwrap();
        assert_eq!(trailer.a4, 0x1111_2222);
        assert_eq!(trailer.a8, 0x3333_4444);
        assert!(trailer.flag_ac_bit0);
        assert_eq!(trailer.mode_b0, Some(2));
        assert!(decoded.trailer_may_be_zero);
        assert_eq!(decoded.raw.len(), 0xB4);

        let wrong = NV_GPU_PCIE_INFO_V4 {
            version: NV_GPU_PCIE_INFO_V3_STAMP,
            ..Default::default()
        };
        assert_eq!(
            PcieInfo::from_v4(wrong).unwrap_err().status,
            sys::Status::Error
        );
    }

    #[test]
    fn pcie_v1_v2_v3_fixture_normalization() {
        let mut v1 = NV_GPU_PCIE_INFO_V1::default();
        v1.records[0] = sys::gpu::NV_GPU_PCIE_INFO_RECORD_V1 {
            speed_max: 2500,
            width_max: 4,
            flags_b: 1,
            speed_a: 5000,
            width_a: 8,
            flags_a: 2,
        };
        let decoded_v1 = PcieInfo::from_v1(v1).unwrap();
        assert_eq!(decoded_v1.version, 1);
        assert_eq!(decoded_v1.records.len(), 4);
        assert_eq!(decoded_v1.records[0].gen_a, None);
        assert_eq!(decoded_v1.records[0].gen_b, None);
        assert_eq!(decoded_v1.records[0].width_max, 4);
        assert_eq!(decoded_v1.records[0].speed_a, 5000);
        assert_eq!(decoded_v1.records[0].width_a, 8);
        assert_eq!(decoded_v1.records[0].flags_a, 2);
        assert!(decoded_v1.trailer.is_none());
        assert!(!decoded_v1.trailer_may_be_zero);
        assert_eq!(decoded_v1.raw.len(), 0x64);

        let v2 = NV_GPU_PCIE_INFO_V2::default();
        let decoded_v2 = PcieInfo::from_v2(v2).unwrap();
        assert_eq!(decoded_v2.version, 2);
        assert_eq!(decoded_v2.records.len(), 5);
        assert!(decoded_v2.trailer.is_none());
        assert!(!decoded_v2.trailer_may_be_zero);
        assert_eq!(decoded_v2.raw.len(), 0xA4);

        let v3 = NV_GPU_PCIE_INFO_V3 {
            flags_ac: 0,
            ..Default::default()
        };
        let decoded_v3 = PcieInfo::from_v3(v3).unwrap();
        assert_eq!(decoded_v3.version, 3);
        assert_eq!(decoded_v3.records.len(), 5);
        let trailer = decoded_v3.trailer.as_ref().unwrap();
        assert_eq!(trailer.mode_b0, None);
        assert!(!trailer.flag_ac_bit0);
        assert!(decoded_v3.trailer_may_be_zero);
        assert_eq!(decoded_v3.raw.len(), 0xB0);
    }

    #[test]
    fn pcie_ltr_fixture_rmw_copy_and_padding() {
        let wire = NV_GPU_PCIE_LTR_INFO_V1 {
            version: NV_GPU_PCIE_LTR_INFO_V1_STAMP,
            flags: 0b101,
            _pad0: 0,
            value_a: 0x1234,
            scale_a: 7,
            _pad1: 0,
            value_b: 0xABCD,
            scale_b: 9,
            _pad2: [0; 3],
        };
        let decoded = PcieLtrInfo::from_wire(wire).unwrap();
        assert_eq!(decoded.flags, 0b101);
        assert_eq!(decoded.flag_bits, [true, false, true]);
        assert_eq!(decoded.value_a, 0x1234);
        assert_eq!(decoded.scale_a, 7);
        assert_eq!(decoded.value_b, 0xABCD);
        assert_eq!(decoded.scale_b, 9);
        assert_eq!(wire_bytes(&wire).len(), 0x10);

        let mut bad_flags = wire;
        bad_flags.flags = 0x80;
        assert_eq!(
            PcieLtrInfo::from_wire(bad_flags).unwrap_err().status,
            sys::Status::Error
        );
        let mut bad_stamp = wire;
        bad_stamp.version = 0;
        assert_eq!(
            PcieLtrInfo::from_wire(bad_stamp).unwrap_err().status,
            sys::Status::Error
        );
    }

    #[test]
    fn pcie_link_switch_fixture_and_stamp_mismatch() {
        let wire = NV_GPU_PCIE_LINK_SWITCH_ERROR_INFO_V1 {
            version: NV_GPU_PCIE_LINK_SWITCH_ERROR_INFO_V1_STAMP,
            value_a: 0xAABB_CCDD,
            value_b: 0x1122_3344,
        };
        let decoded = PcieLinkSwitchErrorInfo::from_wire(wire).unwrap();
        assert_eq!(decoded.value_a, 0xAABB_CCDD);
        assert_eq!(decoded.value_b, 0x1122_3344);
        assert_eq!(wire_bytes(&wire).len(), 0x0C);
        let mut bad = wire;
        bad.version = NV_GPU_PCIE_INFO_V1_STAMP;
        assert_eq!(
            PcieLinkSwitchErrorInfo::from_wire(bad).unwrap_err().status,
            sys::Status::Error
        );
    }

    #[test]
    fn vbios_oem_info_short_string_decoding() {
        let mut s = sys::types::NvAPI_ShortString::default();
        for (dst, src) in s.iter_mut().zip(b"GPU Board".iter()) {
            *dst = *src as _;
        }
        assert_eq!(short_string_to_string(&s), "GPU Board");

        // NUL terminates: trailing bytes after the first NUL do not leak.
        let mut terminated = sys::types::NvAPI_ShortString::default();
        for (dst, src) in terminated.iter_mut().zip(b"NVIDIA\0hidden".iter()) {
            *dst = *src as _;
        }
        assert_eq!(short_string_to_string(&terminated), "NVIDIA");

        // Full 64-byte non-NUL field decodes without panic (lossy).
        let mut full = sys::types::NvAPI_ShortString::default();
        for (i, dst) in full.iter_mut().enumerate() {
            *dst = if i % 2 == 0 { 0xFFu8 } else { b'A' } as _;
        }
        let decoded = short_string_to_string(&full);
        assert_eq!(decoded.chars().count(), 64);
        assert_eq!(
            sys::gpu::NV_GPU_VBIOS_OEM_INFO_V1::default().version.data,
            0x0001_00C4
        );
    }
}

#[cfg(test)]
mod audit_regression_tests {
    use super::*;

    #[test]
    fn pstate_lock_status_unsupported_mapping_is_strict() {
        assert!(pstate_lock_status_is_unsupported(Status::NotSupported));
        assert!(pstate_lock_status_is_unsupported(Status::NoImplementation));
        assert!(!pstate_lock_status_is_unsupported(Status::Error));
        assert!(!pstate_lock_status_is_unsupported(
            Status::IncompatibleStructVersion
        ));
        assert!(!pstate_lock_status_is_unsupported(Status::InvalidArgument));
        const PSTATE_SIZE: usize =
            std::mem::size_of::<clock::undocumented::NV_GPU_CLIENT_PSTATE_LIMIT_STATUS>();
        assert!(
            std::mem::align_of::<AlignedBuffer<PSTATE_SIZE>>()
                >= std::mem::align_of::<clock::undocumented::NV_GPU_CLIENT_PSTATE_LIMIT_STATUS>()
        );
    }

    #[test]
    fn vfe_var_control_small_tier_rejects_short_buffers() {
        use clock::undocumented::vfe_var_control as layout;
        for len in 0..12usize {
            let mut buf = vec![0u8; len];
            if len >= 4 {
                buf[..4].copy_from_slice(&layout::MAGIC.to_le_bytes());
            }
            let err = parse_vfe_var_control(layout::MAGIC, &buf).unwrap_err();
            let expected = if len < 4 {
                Status::IncompatibleStructVersion
            } else {
                Status::DataNotFound
            };
            assert_eq!(err.nvapi_status(), Some(expected), "len={len}");
        }
    }
}
