//! PowerMonitor v4 — per-channel / per-rail power descriptor + live readings.
//!
//! `NvAPI_GPU_PowerMonitorGetInfo` (0xC12EB19E) / `GetStatus` (0xF40238EF).
//! The deployed driver's **v4 GetInfo** layout (6312 B) carries a per-channel
//! descriptor table (channel_type + PowerRail identity + Q12 scaling fields),
//! and GetStatus returns live per-channel values in **milliwatts** (units
//! confirmed by exact GPU-Z match: raw ÷ 1000 = W). Both were long thought
//! unsupported — that was a probe bug (feeding GetStatus's accepted magics to
//! GetInfo). With the correct per-IID magics both return Ok.
//!
//! Two surfaces:
//! - [`PowerRails`] — the 4 GPU-Z-confirmed named rails (Board/Chip/MVDDC/
//!   PWR_SRC) extracted from GetStatus by known offsets. Safe to display.
//! - [`PowerMonitor`] — the full decoded descriptor table (channel identity +
//!   scaling), research-grade; channel-0 carries a live status at +0x44.

use crate::sys::gpu::power::undocumented::{
    NV_GPU_POWER_MONITOR_DESCRIPTOR_BASE, NV_GPU_POWER_MONITOR_DESCRIPTOR_COUNT,
    NV_GPU_POWER_MONITOR_DESCRIPTOR_STRIDE, NV_GPU_POWER_MONITOR_GET_INFO_V1_2728,
    NV_GPU_POWER_MONITOR_GET_INFO_V3_3240, NV_GPU_POWER_MONITOR_GET_INFO_V4,
    NV_GPU_POWER_MONITOR_STATUS_V1_STAMP, power_monitor_status_v1_slot_offset,
};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// One (policyId, subtype)-keyed power-channel descriptor from the
/// PowerChannels info table (0x67F31384, xOCD v4 2672B layout — see
/// [`crate::Gpu::power_channel_policies`]). Raw units are **mA on the
/// policyId-19 OCP channels** (NVVDD=(19,13), MSVDD=(19,12), legacy
/// (13,19)/(14,19)); the TGP-mW interpretation covers the Dlevel channels.
/// `default_raw` is what xOCD's UI calls the "firmware default".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct PowerChannelPolicy {
    /// Entry index in the info table (bit position in the mask).
    pub index: u32,
    pub policy_id: u32,
    pub subtype: u32,
    pub min_raw: u32,
    pub default_raw: u32,
    pub max_raw: u32,
}

impl PowerChannelPolicy {
    /// True when this channel is one of the known OCP-current identities
    /// (raw unit mA): 50-series (19,13)/(19,12), Ampere (13,19), Turing
    /// (6,19), xOCD's (14,19) MSVDD fallback. Live-verified identities:
    /// RTX 2070 (6,19) def 215860 mA, RTX 3060 (13,19) def 135000 mA.
    pub fn is_ocp_current(&self) -> bool {
        matches!(
            (self.policy_id, self.subtype),
            (19, 13) | (19, 12) | (13, 19) | (6, 19) | (14, 19)
        )
    }

    /// True for the board-power channel (policyId 0, raw **mW**) — the one
    /// identity stable across Pascal/Turing/Ampere/50-series (subtypes
    /// (0,0)/(0,9) observed; match on policyId alone). Defaults match the
    /// card TGP spec exactly (2070 175 W, 3060 170 W, P100 250 W).
    pub fn is_board_power(&self) -> bool {
        self.policy_id == 0
    }

    /// Live-unit taxonomy (2026-10-05, P100/2070/3060/4060L table evidence):
    /// `min == 1` → current channel (the mA driver unit). Beats identity
    /// matching — it also classifies rows the OCP-identity list misses (the
    /// (3,12) 1001 A and (14,1) 5001 A rows on 4060L). Everything else
    /// (min ≥ 1000, plus the degenerate all-zero policyId-0 rows) is a power
    /// channel in mW — so every populated row renders with a unit and there
    /// is no "unbounded sentinel" case.
    pub fn is_current_channel(&self) -> bool {
        self.min_raw == 1
    }

    /// True when this row is a *current* channel for guard purposes:
    /// known OCP identities, the live `min == 1` marker, or the GB10
    /// policyId-25 family ((25,10)/(25,12) current rails). All of these are
    /// in mA and must obey the OCP hard clamp instead of the generic
    /// min/max window (which allows 1 mA / 0 / u32::MAX on GB10).
    pub fn is_current_like(&self) -> bool {
        self.is_ocp_current()
            || self.is_current_channel()
            || self.policy_id == 25
            || matches!((self.policy_id, self.subtype), (25, 10) | (25, 12))
    }

    /// True for a zeroed/uninstantiated row: the driver left the whole
    /// min/default/max window zero. Observed on RTX 2070 / driver 621.01 at
    /// index 11 `(11,0)` (min/default/max/current all 0). This is an
    /// absent/not-instantiated row — not an unbounded sentinel and not a
    /// writable target.
    pub fn is_zeroed(&self) -> bool {
        self.min_raw == 0 && self.default_raw == 0 && self.max_raw == 0
    }

    /// A row whose write window is the unbounded sentinel: `default_raw` and
    /// `max_raw` are both explicit sentinel markers (`1_001_000` or
    /// `5_001_000`; live 2070 rows (6,11)/(3,8) and GB10 sentinel rows) —
    /// never a real board/TGP limit. Such rows must not be selected as the
    /// default write target or rendered as watts.
    ///
    /// A zeroed/uninstantiated row (`min = default = max = 0`) is NOT an
    /// unbounded sentinel — see [`Self::is_zeroed`].
    pub fn is_unbounded_sentinel(&self) -> bool {
        if self.is_zeroed() {
            return false;
        }
        let is_sentinel_marker = |v: u32| matches!(v, 1_001_000 | 5_001_000);
        is_sentinel_marker(self.default_raw) && is_sentinel_marker(self.max_raw)
    }

    /// Validate a raw write value for this row.
    ///
    /// * Zeroed/uninstantiated rows ([`Self::is_zeroed`]) refuse every write:
    ///   there is no driver-instantiated window to clamp into.
    /// * Current-like rows must stay inside the OCP hard clamp
    ///   1000..=5_001_000 mA (`0`, `1 mA` and `u32::MAX` are refused — not a
    ///   "no limit" escape on a current channel).
    /// * Non-current (power) rows reject the degenerate `0` mW and
    ///   `u32::MAX` sentinel values on ordinary value writes. GB10 rows 11/12
    ///   report `min_raw == 0`, so a naive window check made raw 0 writable;
    ///   reset paths pass their driver-reported default instead of a sentinel.
    pub fn accepts_write_raw(&self, value_raw: u32) -> bool {
        if self.is_zeroed() || value_raw == 0 || value_raw == u32::MAX {
            return false;
        }
        if self.is_current_like() {
            (crate::sys::gpu::power::undocumented::power_channels_info_v4::OCP_RAW_MIN
                ..=crate::sys::gpu::power::undocumented::power_channels_info_v4::OCP_RAW_MAX)
                .contains(&value_raw)
        } else {
            true
        }
    }
}

/// Safety envelope for a power-command lease write: the requested value may
/// not exceed the board-power default (policyId 0, mW) times this multiple.
/// Sizing: the proven use case (P100 lease 250→300 W) is 1.2×; 2× leaves
/// headroom for modded cards while a unit slip (`300000` typed bare = 300 kW
/// in watts) dies at the gate instead of echoing an absurd cap. See
/// [`power_command_envelope_max_mw`].
pub const POWER_COMMAND_ENVELOPE_MULTIPLE: u32 = 2;

/// Floor for a power-command lease write: below 1 W the cell is noise.
pub const POWER_COMMAND_ENVELOPE_FLOOR_MW: u32 = 1000;

/// Envelope ceiling for one power-command lease write (see
/// [`POWER_COMMAND_ENVELOPE_MULTIPLE`]). Pure so core/cli can mirror the
/// gate's bound in their refusal messages without duplicating the constant.
#[must_use]
pub fn power_command_envelope_max_mw(board_default_mw: u32) -> u32 {
    board_default_mw.saturating_mul(POWER_COMMAND_ENVELOPE_MULTIPLE)
}

/// Documented TGP/power unbounded sentinel values (mW): 0, the (x,11)/(3,7)
/// 1_001_000 value, and the 5_001_000 "no limit" sentinel. Never render
/// these as real watt limits.
pub fn power_limit_raw_is_sentinel(raw: u32) -> bool {
    matches!(raw, 0 | 1_001_000 | 5_001_000)
}

/// True when a live/requested power reading is a sentinel rather than a
/// measured wattage (includes the 5_000_000 current sentinel observed on
/// GB10 rows 11/12 and any value >= 5_000_000 mA/mW).
pub fn power_live_raw_is_sentinel(raw: u32) -> bool {
    power_limit_raw_is_sentinel(raw) || raw >= 5_000_000
}

/// Header decode shared by the PowerMonitor GetStatus stamp ladder. All five
/// accepted stamps share `version@0` and `out_mask@4`; only non-version-1
/// stamps (0x52370; GB10 audit reported 18623..18754 mW) expose the full-GPU total mW at
/// `+8`. Version-1 stamps (0x10188, 0x1059C, 0x10F20, 0x124D8) lack positive
/// evidence of a header total and are treated as per-channel bodies, so
/// `total_mw` stays `None` for them. The per-channel body layout is only
/// modeled for V1 0x10188 (per-bit isolation) — newer bodies stay raw.
#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct PowerMonitorStatusSnapshot {
    /// Stamp the driver echoed at +0.
    pub stamp: u32,
    /// Output channel bitmap at +4. On newer stamps a full-mask request
    /// echoes the requested mask; on V1/partial requests this is the grouped
    /// bitmap of channels the driver actually returned (e.g. request `0x2` →
    /// `0x2FF` on Turing), not a strict echo of the request.
    pub channel_mask: u32,
    /// Full-GPU total in mW (+8), when the stamp carries it. Non-version-1
    /// stamps report the live total; version-1 stamps (0x10188, 0x1059C,
    /// 0x10F20, 0x124D8) do not carry a verified header total (on 0x10188 /
    /// 0x1059C / 0x10F20, `+8` is channel 0's slot), so this is always `None`
    /// for them. Raw status bytes stay available in [`Self::raw`].
    pub total_mw: Option<u32>,
    /// Raw status buffer (length = requested stamp's size).
    pub raw: Vec<u8>,
}

/// Outcome of [`crate::Gpu::set_power_command_checked`]: the applied value
/// plus the facts a caller needs to render recovery (the pre-write cell) and
/// the anchor the envelope used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct PowerCommandWrite {
    /// The cell before the write. `None` when the GET refused (the write
    /// itself still verified by re-read).
    pub baseline: Option<u32>,
    /// The value the driver accepted and read back.
    pub applied: u32,
    /// The policyId-0 board default (mW) the envelope was anchored on.
    pub board_default_mw: Option<u32>,
}

/// Version-independent view of a PowerMonitor GetInfo result: the channel
/// mask + the raw descriptor bytes (owned, so it outlives the source struct).
/// The v1|2728 / v3|3240 / v4|6312 layouts share an identical header +
/// descriptor-offset format, so a descriptor reader only needs these two
/// fields regardless of which version the driver accepted.
pub struct PowerMonitorInfo {
    pub channel_mask: u32,
    /// Mask of the channel carrying total GPU power (`0x200` on Turing).
    pub total_gpu_power_channel_mask: u32,
    /// Declared total-GPU channel index (`9` on Turing). `None` for the
    /// header-only V1_404 fallback.
    pub total_gpu_channel_idx: Option<u8>,
    /// Raw descriptor region starting at byte offset 0x28: 32 fixed
    /// 0x3C-byte records (`channel_type`/`pwr_rail` at +0x0C/+0x10).
    pub descriptors: Vec<u8>,
}

macro_rules! impl_powermonitorinfo {
    ($ty:ty) => {
        impl From<&$ty> for PowerMonitorInfo {
            fn from(info: &$ty) -> Self {
                PowerMonitorInfo {
                    channel_mask: info.channel_mask,
                    total_gpu_power_channel_mask: info.total_gpu_power_channel_mask,
                    total_gpu_channel_idx: Some(info.total_gpu_channel_idx),
                    descriptors: info.descriptors_bytes().to_vec(),
                }
            }
        }
    };
}
impl_powermonitorinfo!(NV_GPU_POWER_MONITOR_GET_INFO_V1_2728);
impl_powermonitorinfo!(NV_GPU_POWER_MONITOR_GET_INFO_V3_3240);
impl_powermonitorinfo!(NV_GPU_POWER_MONITOR_GET_INFO_V4);
// V5 (0x5C428) deliberately has no decoder/From impl: the driver accepts it,
// but its header layout is unverified (mask at +0x2C, not +0x10), so decoding
// it through this 0x28-header view would misread the descriptor base. The
// V5 struct stays in `sys` only as ABI-size evidence.

impl From<&crate::sys::gpu::power::undocumented::NV_GPU_POWER_MONITOR_GET_INFO_V1_404>
    for PowerMonitorInfo
{
    fn from(
        info: &crate::sys::gpu::power::undocumented::NV_GPU_POWER_MONITOR_GET_INFO_V1_404,
    ) -> Self {
        PowerMonitorInfo {
            channel_mask: info.channel_mask,
            total_gpu_power_channel_mask: 0,
            total_gpu_channel_idx: None,
            descriptors: info.descriptors_bytes().to_vec(),
        }
    }
}

/// A per-channel live reading from PowerMonitor GetStatus. **Raw values,
/// units unconfirmed** — fields are the observed slots (avg/min/max power,
/// current, voltage, energy) but their physical units are not yet validated.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PowerMonitorStatus {
    pub pwr_avg: u32,
    pub pwr_min: u32,
    pub pwr_max: u32,
    pub curr: u32,
    pub volt: u32,
    pub energy: u64,
}

/// One decoded PowerMonitor channel: its descriptor identity (type, rail,
/// scaling) from GetInfo v4, plus a best-effort matched live status from
/// GetStatus. `byte_offset` is the descriptor's position in the raw v4 buffer,
/// retained so the typed view correlates with the byte-dump probe.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PowerMonitorChannel {
    /// Byte offset of this channel's descriptor in the v4 GetInfo buffer
    /// (0x28 + channel_bit × 0x3C).
    pub byte_offset: usize,
    /// `pwr_device_mask` descriptor field (+0x00).
    pub pwr_device_mask: u32,
    /// `pwr_offset_mw` descriptor field (+0x04, signed mW).
    pub pwr_offset_mw: i32,
    /// `pwr_limit_mw` descriptor field (+0x08).
    pub pwr_limit_mw: u32,
    /// `channel_type` (RTSS `NV_GPU_POWER_MONITOR_POWER_CHANNEL_TYPE`):
    /// 1=Summation, 2=Estimation, 3=Slow, 4=GeminiCorrection, 5=OneX,
    /// 6=Sensor, 7=PstateEstimationLut, 8=SensorClientAligned.
    pub channel_type: u32,
    /// `pwr_rail` (RTSS `NV_GPU_POWER_CHANNEL_POWER_RAIL`). May exceed the
    /// named enum range — see `PowerRail` gaps.
    pub pwr_rail: u32,
    /// Fixed voltage for the rail in µV (e.g. 3_300_000 for PEX 3.3 V), when
    /// the descriptor carries it.
    pub volt_fixed_uv: u32,
    /// Power-correction slope (Q12 fixed-point; observed 4096 = 1.0).
    pub pwr_corr_slope: u32,
    /// Current-correction slope (+0x1C).
    pub curr_corr_slope: u32,
    /// Current-correction offset in mA (+0x20, signed).
    pub curr_corr_offset_ma: i32,
    /// Best-effort matched live reading from the channel's fixed 12-byte
    /// V1 GetStatus slot (0x08 + 12 × channel_bit).
    pub raw_status: Option<PowerMonitorStatus>,
}

impl PowerMonitorChannel {
    /// Human-friendly name for this channel's rail via the three-layer
    /// merged resolver ([`rail_display_name`]): AmpereOC precise NVIDIA
    /// naming → RTSS full enum naming → GPU-Z market naming. Zero
    /// contradictions across sources (verified rail-by-rail).
    pub fn friendly_name(&self) -> Option<&'static str> {
        rail_display_name(self.pwr_rail)
    }
}

/// All decoded PowerMonitor channels from a GetInfo v4 + GetStatus pair.
/// A `Vec` (not a map) because the v4 descriptor body is variable-stride and
/// sparsely packed — channel index is a decoded field, not the position.
pub type PowerMonitor = Vec<PowerMonitorChannel>;

/// Plausible PowerRail value: the named outputs (0..=11), the named inputs
/// (218..=255), or 0. Used by the descriptor signature scan to avoid matching
/// unrelated adjacent words.
fn plausible_rail(r: u32) -> bool {
    r == 0 || r <= 11 || (218..=255).contains(&r)
}

/// Decoded per-channel descriptor record from a versioned GetInfo buffer.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PowerMonitorDescriptor {
    pub bit: u32,
    /// Absolute byte offset in the GetInfo buffer (0x28 + bit × 0x3C).
    pub byte_offset: usize,
    pub pwr_device_mask: u32,
    pub pwr_offset_mw: i32,
    pub pwr_limit_mw: u32,
    pub channel_type: u32,
    pub pwr_rail: u32,
    pub volt_fixed_uv: u32,
    pub pwr_corr_slope: u32,
    pub curr_corr_slope: u32,
    pub curr_corr_offset_ma: i32,
}

fn le_u32(bytes: &[u8], off: usize) -> u32 {
    bytes
        .get(off..off + 4)
        .and_then(|b| b.try_into().ok())
        .map(u32::from_le_bytes)
        .unwrap_or(0)
}

/// Decode the header-level total mW at +8 for non-version-1 GetStatus stamps.
/// Every version-1 stamp yields `None`: 0x10188, 0x1059C (8 + 12*119), and
/// 0x10F20 (8 + 12*322) all have `+8` as channel 0's 12-byte slot rather than
/// a board total; 0x124D8 is also version-1 and has no positive live evidence
/// of a header total, so fail closed (only the non-version-1 0x52370 path has
/// the GB10 full-mask total evidence).
/// Pure so the stamp-family exclusion is unit-testable without a GPU.
pub(crate) fn power_monitor_status_total_mw(stamp: u32, buf: &[u8]) -> Option<u32> {
    if stamp >> 16 == NV_GPU_POWER_MONITOR_STATUS_V1_STAMP >> 16 {
        return None;
    }
    let total = le_u32(buf, 8);
    (total != 0 && !power_limit_raw_is_sentinel(total)).then_some(total)
}

/// Decode the fixed-stride descriptor for `bit` (0..32) when its channel-mask
/// bit is set and the record's channel_type/pwr_rail look valid.
pub fn descriptor_for_bit(info: &PowerMonitorInfo, bit: u32) -> Option<PowerMonitorDescriptor> {
    if bit >= NV_GPU_POWER_MONITOR_DESCRIPTOR_COUNT as u32 || info.channel_mask & (1u32 << bit) == 0
    {
        return None;
    }
    let rel = bit as usize * NV_GPU_POWER_MONITOR_DESCRIPTOR_STRIDE;
    let d = info
        .descriptors
        .get(rel..rel + NV_GPU_POWER_MONITOR_DESCRIPTOR_STRIDE)?;
    let channel_type = le_u32(d, 0x0C);
    let pwr_rail = le_u32(d, 0x10);
    if !(1..=8).contains(&channel_type) || !plausible_rail(pwr_rail) {
        return None;
    }
    Some(PowerMonitorDescriptor {
        bit,
        byte_offset: NV_GPU_POWER_MONITOR_DESCRIPTOR_BASE + rel,
        pwr_device_mask: le_u32(d, 0x00),
        pwr_offset_mw: le_u32(d, 0x04) as i32,
        pwr_limit_mw: le_u32(d, 0x08),
        channel_type,
        pwr_rail,
        volt_fixed_uv: le_u32(d, 0x14),
        pwr_corr_slope: le_u32(d, 0x18),
        curr_corr_slope: le_u32(d, 0x1C),
        curr_corr_offset_ma: le_u32(d, 0x20) as i32,
    })
}

/// All valid descriptors in ascending channel-bit order.
pub fn power_monitor_descriptors(info: &PowerMonitorInfo) -> Vec<PowerMonitorDescriptor> {
    (0..NV_GPU_POWER_MONITOR_DESCRIPTOR_COUNT as u32)
        .filter_map(|bit| descriptor_for_bit(info, bit))
        .collect()
}

/// Decode the per-channel descriptor table and attach each channel's V1
/// GetStatus live reading from its fixed 12-byte slot (0x08 + 12 × bit).
/// The GetInfo descriptor table starts at byte offset 0x28 with fixed
/// 0x3C-byte records; the old signature scan and +0x44 "channel 0" read were
/// off by 12 bytes and misattributed bit5's slot.
///
/// `status_bytes` is `None` when the GetStatus call failed: channels keep
/// their descriptors but carry no `raw_status`, so callers see "no live
/// reading" instead of a fabricated all-zero measurement.
pub fn power_monitor_from_raw(
    info: &PowerMonitorInfo,
    status_bytes: Option<&[u8]>,
) -> PowerMonitor {
    let status_bytes = status_bytes.unwrap_or(&[]);
    let s = |off: usize| -> u32 { le_u32(status_bytes, off) };
    power_monitor_descriptors(info)
        .into_iter()
        .map(|d| {
            let raw_status = if status_bytes.is_empty() {
                None
            } else {
                power_monitor_status_v1_slot_offset(d.bit)
                    .filter(|&off| off + 4 <= status_bytes.len())
                    .map(|off| PowerMonitorStatus {
                        pwr_avg: s(off),
                        ..Default::default()
                    })
            };
            PowerMonitorChannel {
                byte_offset: d.byte_offset,
                pwr_device_mask: d.pwr_device_mask,
                pwr_offset_mw: d.pwr_offset_mw,
                pwr_limit_mw: d.pwr_limit_mw,
                channel_type: d.channel_type,
                pwr_rail: d.pwr_rail,
                volt_fixed_uv: d.volt_fixed_uv,
                pwr_corr_slope: d.pwr_corr_slope,
                curr_corr_slope: d.curr_corr_slope,
                curr_corr_offset_ma: d.curr_corr_offset_ma,
                raw_status,
            }
        })
        .collect()
}

/// One rail's live power reading, labeled by its **descriptor identity**
/// (not by a hardcoded GetStatus offset). The rail identity comes from the
/// GetInfo descriptor table; the power value comes from a per-channel GetStatus
/// call. Units: milliwatts (confirmed by exact GPU-Z match: raw ÷ 1000 = W).
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PowerRailReading {
    /// Bit index of this channel in GetInfo's `channel_mask` (0..32).
    pub channel_bit: u32,
    /// `pwr_rail` from the GetInfo descriptor
    /// (RTSS `NV_GPU_POWER_CHANNEL_POWER_RAIL`). May be an unnamed value
    /// (e.g. 218 on some Ada SKUs).
    pub pwr_rail: u32,
    /// Human-readable rail name from [`power_rail_name_owned`] (e.g.
    /// "InputTotalBoard", "InputPex12v1", "UNNAMED_218"). Pre-rendered so
    /// downstream consumers (CLI/pynvoc/TUI) need no nvapi-rs import to label.
    pub rail_name: String,
    /// `channel_type` from the GetInfo descriptor
    /// (1=Summation, 2=Estimation, 3=Slow, 4=GeminiCorrection, 5=OneX,
    /// 6=Sensor, 7=PstateEstimationLut, 8=SensorClientAligned).
    pub channel_type: u32,
    /// Live power draw on this rail, in milliwatts. 0 when GetStatus didn't
    /// populate the channel (rail present but currently unreadable).
    pub pwr_mw: u32,
    /// How `pwr_mw` was obtained — see [`Confidence`]. Drives downstream
    /// rendering (Measured=plain, Inferred=`~`, Ambiguous=`?`, Unavailable
    /// =omitted). Replaces the earlier `isolated: bool`; callers that only
    /// need the trusted/untrusted split can use `confidence.is_trusted()`.
    pub confidence: Confidence,
    /// Secondary private GetStatus readings for this channel (offset, value),
    /// when the channel had >1 private offset (e.g. type=8 channels exposing
    /// both an instantaneous and an averaged/peak slot). The primary reading
    /// is in `pwr_mw` (lowest-offset private slot); these are the rest, kept
    /// so downstream can surface them rather than silently `max()`-ing them
    /// away. Empty for Inferred/Ambiguous channels (single attributed offset).
    pub aux_readings: Vec<(usize, u32)>,
    /// GPU-Z-equivalent friendly name for this rail (e.g. "Board", "Chip",
    /// "MVDDC", "PWR_SRC", "16-Pin"), from the semantic map
    /// [`gpu_z_rail_name`]. `None` when no GPU-Z equivalent is known (the
    /// rail is NVAPI-specific; use `rail_name` to label it). Owned `String`
    /// so the struct remains `Deserialize`-able (a `&'static str` would not
    /// survive deserialization from JSON).
    pub gpuz_name: Option<String>,
    /// Byte offset in the per-bit GetStatus buffer that supplied `pwr_mw`
    /// (`None` when Ambiguous/Unavailable — structured provenance for
    /// callers that need raw offsets).
    pub primary_offset: Option<usize>,
    /// Every nonzero `(offset, value)` slot in this channel's per-bit
    /// GetStatus buffer (raw evidence; included for ambiguous channels too).
    pub raw_offsets: Vec<(usize, u32)>,
    /// True for the driver-declared full-GPU total channel
    /// (`total_gpu_channel_idx`, or InputTotalBoard / InputTotalBoard2
    /// fallback). Only this channel should enter `power_rails_sum_w`; parent
    /// aggregates, input rails and output rails are reported individually but
    /// would double-count if summed. Legacy heuristic outputs set this on the
    /// channels the old confidence rule marked as contributing.
    #[cfg_attr(feature = "serde", serde(default))]
    pub is_total_channel: bool,
}

impl PowerRailReading {
    /// Power in watts, or `None` if the rail reported 0.
    pub fn watts(&self) -> Option<f32> {
        (self.pwr_mw != 0).then_some(self.pwr_mw as f32 / 1000.0)
    }

    /// Whether this reading contributes to the board total. With the fixed
    /// slot decoder only the declared total channel does; ambiguous,
    /// unavailable, and component/aggregate rails are excluded.
    pub fn contributes_to_total(&self) -> bool {
        self.is_total_channel
            && matches!(self.confidence, Confidence::Measured | Confidence::Inferred)
            && self.pwr_mw != 0
    }
}

/// All rail readings from a PowerMonitor GetInfo + per-bit GetStatus pass.
/// Keyed/identified by the descriptor's `pwr_rail` (via [`power_rail_name`]),
/// NOT by a fixed offset — so it's correct on every GPU regardless of how the
/// driver orders channels (the RTX 4060 Laptop and a desktop Turing expose
/// different rail sets and orderings; both decode correctly here). Each
/// reading carries a [`Confidence`] tier so callers can render trustworthy
/// (Measured) vs inferred (`~`) vs ambiguous (`?`) values distinctly.
pub type PowerRails = Vec<PowerRailReading>;

/// Build the `channel_bit -> (pwr_rail, channel_type)` map from a GetInfo
/// fixed-stride descriptor table. Channel bit N maps to descriptor slot N at
/// byte offset 0x28 + N × 0x3C.
pub fn descriptor_rail_map(info: &PowerMonitorInfo) -> Vec<(u32, u32, u32)> {
    power_monitor_descriptors(info)
        .into_iter()
        .map(|d| (d.bit, d.pwr_rail, d.channel_type))
        .collect()
}

/// Nonzero `(byte_offset, value)` u32 pairs in a GetStatus buffer.
pub fn nonzero_offsets(status_bytes: &[u8]) -> Vec<(usize, u32)> {
    let n = status_bytes.len() / 4;
    let mut out = Vec::new();
    for w in 0..n {
        let off = w * 4;
        if off + 4 > status_bytes.len() {
            break;
        }
        let v = u32::from_le_bytes(status_bytes[off..off + 4].try_into().unwrap_or([0; 4]));
        if v != 0 {
            out.push((off, v));
        }
    }
    out
}

/// Extract a single channel's power value (mW) from its per-bit GetStatus
/// nonzero-offset list, given the shared `baseline` offsets (those present in
/// every channel's buffer — header, accumulator, calibration offset, and
/// channel-0's slot).
///
/// The channel's OWN value is at an offset OUTSIDE the baseline. Take the
/// largest plausible such value (the rail power is the dominant reading; small
/// sub-fields and sentinels ≥ 10_000_000 like accumulators/version magics are
/// excluded). Channel 0 (total) has no non-baseline offset — its value IS the
/// +0x44 baseline slot — so fall back to the +0x44 value when present.
pub fn extract_channel_mw(nz: &[(usize, u32)], baseline: &std::collections::HashSet<usize>) -> u32 {
    let mut best: u32 = 0;
    for &(off, v) in nz {
        if baseline.contains(&off) {
            continue;
        }
        if v != 0 && v < 10_000_000 && v > best {
            best = v;
        }
    }
    if best == 0 {
        // Channel 0 (total): its value is the shared +0x44 slot.
        for &(off, v) in nz {
            if off == 0x44 {
                return v;
            }
        }
    }
    best
}

/// Per-channel intermediate state used by [`disambiguate_power_rails`].
struct DisChan {
    bit: u32,
    pwr_rail: u32,
    channel_type: u32,
    /// This bit's GetStatus nonzero `(offset, value)` slots.
    nz: Vec<(usize, u32)>,
    /// Private offsets (nonzero here, absent from every other bit).
    private: Vec<(usize, u32)>,
    confidence: Confidence,
    pwr_mw: u32,
    /// Offset selected for Inferred/Measured readings (raw provenance).
    primary_offset: Option<usize>,
    /// Secondary private readings beyond the primary (lowest-offset) one.
    aux_readings: Vec<(usize, u32)>,
}

/// Resolve per-rail power readings from a GetInfo descriptor map + per-bit
/// GetStatus samples, assigning each channel a [`Confidence`] tier.
///
/// Algorithm (adversarially reviewed — see commit history for the bug list it
/// closes): ownership is monotonic via `resolved_owner`; values are computed
/// only after ownership settles. For each still-ambiguous channel we look for a
/// candidate offset that (a) isn't baseline, (b) isn't already owned, (c) has
/// every other claimant already resolved, (d) agrees with all claimants on the
/// value within 25% (else it's sensor cross-talk, not clean ownership), and
/// (e) whose GPU-Z label (if known) matches the descriptor rail. The first
/// channel to satisfy these for an offset claims it; the worklist iterates to a
/// fixed point. This never synthesizes a reading from no signal (Turing, where
/// the baseline swallows everything, stays all-Ambiguous — the safe outcome).
pub fn disambiguate_power_rails(
    rail_map: &[(u32, u32, u32)],
    per_bit: &[(u32, Vec<(usize, u32)>)],
) -> PowerRails {
    use std::collections::{HashMap, HashSet};
    let n = rail_map.len();
    let all_sets: Vec<HashSet<usize>> = per_bit
        .iter()
        .map(|(_, nz)| nz.iter().map(|(o, _)| *o).collect())
        .collect();

    // Baseline = offsets present in EVERY non-empty buffer (an empty buffer is
    // an unreadable channel, not evidence for the shared baseline).
    let baseline: HashSet<usize> = {
        let nonempty: Vec<&HashSet<usize>> = all_sets.iter().filter(|s| !s.is_empty()).collect();
        if nonempty.is_empty() {
            HashSet::new()
        } else {
            let mut iter = nonempty.iter();
            let first = (*iter.next().unwrap()).clone();
            iter.fold(first, |acc, s| acc.intersection(s).copied().collect())
        }
    };

    // Per-channel private offsets + initial confidence.
    let mut chans: Vec<DisChan> = (0..n)
        .map(|i| {
            let my = all_sets.get(i).cloned().unwrap_or_default();
            let other_union: HashSet<usize> = (0..n)
                .filter(|&j| j != i)
                .flat_map(|j| all_sets.get(j).into_iter().flat_map(|s| s.iter().copied()))
                .collect();
            let private: Vec<(usize, u32)> = per_bit
                .get(i)
                .map(|(_, nz)| {
                    nz.iter()
                        .filter(|(o, _)| my.contains(o) && !other_union.contains(o))
                        .copied()
                        .collect()
                })
                .unwrap_or_default();
            let confidence = if my.is_empty() {
                Confidence::Unavailable
            } else if !private.is_empty() {
                Confidence::Measured
            } else {
                Confidence::Ambiguous
            };
            DisChan {
                bit: rail_map[i].0,
                pwr_rail: rail_map[i].1,
                channel_type: rail_map[i].2,
                nz: per_bit.get(i).map(|(_, v)| v.clone()).unwrap_or_default(),
                private: private.clone(),
                confidence,
                pwr_mw: 0,
                primary_offset: None,
                aux_readings: Vec::new(),
            }
        })
        .collect();

    // Phase 1: seed ownership from Measured channels' private offsets. First
    // claimant wins (private offsets are exclusive by definition, so there is
    // no real contention — but two Measured channels could in principle both
    // list an offset if the per-bit buffers were noisy; first-wins is safe).
    let mut resolved_owner: HashMap<usize, usize> = HashMap::new();
    for (i, c) in chans.iter().enumerate() {
        if c.confidence == Confidence::Measured {
            for &(o, _) in &c.private {
                resolved_owner.entry(o).or_insert(i);
            }
        }
    }

    // Phase 2: iterate disambiguation to a fixed point. Order doesn't affect
    // the final ownership map (monotonic), only how many passes it takes.
    let mut changed = true;
    while changed {
        changed = false;
        // Process channels with FEWER candidate offsets first (more private
        // offsets ≈ more constrained) — stable by original index.
        let mut order: Vec<usize> = (0..n)
            .filter(|&i| chans[i].confidence == Confidence::Ambiguous)
            .collect();
        order.sort_by_key(|&i| {
            let nonbase = chans[i]
                .nz
                .iter()
                .filter(|(o, _)| !baseline.contains(o))
                .count();
            (std::cmp::Reverse(nonbase), i)
        });

        for i in order {
            // Collect candidate offsets for channel i.
            let mut candidates: Vec<(usize, u32)> = Vec::new();
            for &(o, v) in &chans[i].nz {
                if baseline.contains(&o) {
                    continue;
                }
                if resolved_owner.contains_key(&o) {
                    continue; // already owned — never leak a resolved offset
                }
                // claimants = OTHER bits whose buffer also contains o.
                let claimants: Vec<usize> = (0..n)
                    .filter(|&j| j != i && all_sets.get(j).map(|s| s.contains(&o)).unwrap_or(false))
                    .collect();
                // Need every other claimant to already be resolved (have a
                // value), so o is uniquely attributable to i.
                let all_resolved = claimants.iter().all(|&j| {
                    matches!(
                        chans[j].confidence,
                        Confidence::Measured | Confidence::Inferred
                    )
                });
                if !all_resolved {
                    continue;
                }
                // Value consistency: if claimants disagree on o by >25%, this
                // is sensor cross-talk (one read the rail, another the board
                // sum), not clean ownership — reject.
                let mut vals: Vec<u32> = vec![v];
                for &j in &claimants {
                    if let Some(vj) = chans[j]
                        .nz
                        .iter()
                        .find(|(oo, _)| *oo == o)
                        .map(|(_, vv)| *vv)
                    {
                        vals.push(vj);
                    }
                }
                let mx = *vals.iter().max().unwrap_or(&0);
                let mn = *vals.iter().min().unwrap_or(&0);
                if mn > 0 && (mx as f64) / (mn as f64) > 1.25 {
                    continue;
                }
                // Semantic gate: if o has a known GPU-Z label, i's descriptor
                // rail must match it (else we'd mislabel the rail). Unlabeled
                // offsets pass through unchecked.
                if let Some(label) = gpuz_offset_label(o) {
                    if !rail_matches_label(chans[i].pwr_rail, label) {
                        continue;
                    }
                }
                candidates.push((o, v));
            }

            if !candidates.is_empty() {
                // Prefer the largest-value candidate (the dominant reading);
                // tie-break by lowest offset (the record's primary slot).
                candidates.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
                let (o, v) = candidates[0];
                resolved_owner.insert(o, i);
                chans[i].pwr_mw = v;
                chans[i].primary_offset = Some(o);
                chans[i].confidence = Confidence::Inferred;
                changed = true;
            }
        }
    }

    // Phase 3: compute values for channels not set during the loop.
    for c in chans.iter_mut() {
        match c.confidence {
            Confidence::Measured => {
                // Primary = lowest-offset private slot; rest are aux readings
                // (don't `max()` them away — e.g. type=8 instant + avg slots).
                let mut private_sorted = c.private.clone();
                private_sorted.sort_by_key(|(o, _)| *o);
                c.primary_offset = private_sorted.first().map(|(o, _)| *o);
                c.pwr_mw = private_sorted.first().map(|(_, v)| *v).unwrap_or(0);
                c.aux_readings = private_sorted[1..].to_vec();
            }
            Confidence::Inferred => {
                // pwr_mw already set during disambiguation.
            }
            Confidence::Ambiguous => {
                // F12: a channel with no private offset only sees shared
                // full-board slots. Attributing that shared reading to every
                // such rail duplicated the same ~7.49 W value four times and
                // made the sum ~2x the real board power. Keep the raw
                // offsets as evidence, but do NOT synthesize a value —
                // ambiguous rails are omitted from sums until ownership is
                // resolved.
                c.pwr_mw = 0;
            }
            Confidence::Unavailable => {
                c.pwr_mw = 0;
            }
        }
    }

    // Phase 4: build PowerRailReading (gpuz_name populated here — the earlier
    // build site omitted it, which silently no-op'd the semantic gate).
    chans
        .into_iter()
        .map(|c| PowerRailReading {
            channel_bit: c.bit,
            pwr_rail: c.pwr_rail,
            rail_name: power_rail_name_owned(c.pwr_rail),
            channel_type: c.channel_type,
            pwr_mw: c.pwr_mw,
            confidence: c.confidence,
            aux_readings: c.aux_readings,
            gpuz_name: gpu_z_rail_name(c.pwr_rail).map(|s| s.to_string()),
            primary_offset: c.primary_offset,
            raw_offsets: c.nz,
            is_total_channel: matches!(c.confidence, Confidence::Measured | Confidence::Inferred)
                && c.pwr_mw != 0,
        })
        .collect()
}

/// Decode per-rail power from the versioned GetInfo descriptor table and V1
/// GetStatus 392-byte buffers using the driver's fixed 12-byte per-channel
/// slot layout (`0x08 + 12 × channel_bit`).
///
/// `per_bit_status` holds `(channel_bit, raw_status_buffer)`; an empty buffer
/// means the GetStatus call failed and yields `Confidence::Unavailable`.
/// Only the driver-declared total channel (`total_gpu_channel_idx`, falling
/// back to InputTotalBoard `245` then InputTotalBoard2 `223`) has
/// `is_total_channel == true`, so the CLI sum reports board power instead of
/// double-counting aggregate/child/input/output rails.
pub fn decode_power_rails_fixed(
    info: &PowerMonitorInfo,
    per_bit_status: &[(u32, Vec<u8>)],
) -> PowerRails {
    let descriptors = power_monitor_descriptors(info);
    let total_bit = info
        .total_gpu_channel_idx
        .map(u32::from)
        .filter(|bit| descriptors.iter().any(|d| d.bit == *bit))
        .or_else(|| {
            descriptors
                .iter()
                .find(|d| d.pwr_rail == 245)
                .map(|d| d.bit)
        })
        .or_else(|| {
            descriptors
                .iter()
                .find(|d| d.pwr_rail == 223)
                .map(|d| d.bit)
        });
    let mut out = Vec::with_capacity(descriptors.len());
    for d in descriptors {
        let status = per_bit_status
            .iter()
            .find(|(bit, _)| *bit == d.bit)
            .map(|(_, buf)| buf.as_slice())
            .unwrap_or(&[]);
        let raw_offsets = nonzero_offsets(status);
        let (confidence, pwr_mw, primary_offset) = if status.is_empty() {
            (Confidence::Unavailable, 0, None)
        } else if let Some(off) = power_monitor_status_v1_slot_offset(d.bit) {
            if off + 4 <= status.len() {
                (Confidence::Measured, le_u32(status, off), Some(off))
            } else {
                (Confidence::Unavailable, 0, None)
            }
        } else {
            (Confidence::Unavailable, 0, None)
        };
        out.push(PowerRailReading {
            channel_bit: d.bit,
            pwr_rail: d.pwr_rail,
            rail_name: power_rail_name_owned(d.pwr_rail),
            channel_type: d.channel_type,
            pwr_mw,
            confidence,
            aux_readings: Vec::new(),
            gpuz_name: gpu_z_rail_name(d.pwr_rail).map(|s| s.to_string()),
            primary_offset,
            raw_offsets,
            is_total_channel: Some(d.bit) == total_bit,
        });
    }
    out
}

/// GPU-Z-equivalent friendly name for an NVAPI `pwr_rail` value, or `None`
/// when no GPU-Z equivalent is known. This is a SEMANTIC map (NVAPI rail →
/// GPU-Z sensor label), validated by cross-referencing load/idle readings
/// against GPU-Z on RTX 4060 Laptop + desktop Turing:
///   - `InputTotalBoard` (245) ≈ GPU-Z "Board Power" / the 16-pin input on
///     laptops. (GPU-Z "Board Power" includes PCIe-slot overhead, so this is
///     close but not identical at idle.)
///   - `InputNvvdd` (246) / `InputNvvdd1` (226) ≈ GPU-Z "GPU Chip Power"
///     (the core input rail).
///   - `InputFbvdd` (247) ≈ GPU-Z "MVDDC" (memory input rail).
///   - `InputPwrSrcPp` (241) ≈ GPU-Z "PWR_SRC".
///   - `InputPex12v1` (222) / `InputPex12v` (255) ≈ GPU-Z "PCIe slot" power.
///   - `InputTotalBoard2` (223) ≈ GPU-Z "Board Power" (a second board-total
///     channel, same semantic as 245; present on some SKUs alongside 245).
///   - `OutputNvvdd` (1) ≈ GPU-Z "Chip" output regulator.
///
/// Other rails (PEX3V3, Misc, Ext12v connectors, …) have no clean GPU-Z
/// single-rail equivalent → `None` (label by `rail_name` instead).
pub fn gpu_z_rail_name(rail: u32) -> Option<&'static str> {
    match rail {
        245 | 223 => Some("Board"), // InputTotalBoard / InputTotalBoard2
        246 | 226 => Some("Chip"),  // InputNvvdd / InputNvvdd1 (core in)
        247 => Some("MVDDC"),       // InputFbvdd (memory in)
        241 => Some("PWR_SRC"),     // InputPwrSrcPp
        222 | 255 => Some("PCIe"),  // InputPex12v1 / InputPex12v (slot)
        1 => Some("Chip-out"),      // OutputNvvdd
        _ => None,
    }
}

/// Human channel names for the PowerMonitor rail space, cross-referenced
/// from AmpereOC's "Power Statistics" panel (sub_140068074): it renders 12
/// fixed slots — Total Board Power Draw, Framebuffer VDD, NVIDIA GPU VDD,
/// 12v PCIE 8-pin #1/#2/#3, 12v PEX Rail, PWR_SRC (AmpereOC's "PWR PP SRC",
/// renamed to GPU-Z's label per the 2.71 audit adjudication), SRAM, MISC #0..#3 —
/// each fed by one PowerMonitor channel (its GPU-object slots sit at a
/// uniform 168-byte pitch, matching the GetInfo descriptor size). AmpereOC
/// confirms these rails are reported in **milliwatts**. Use alongside
/// [`gpu_z_rail_name`]: this table names the AmpereOC view of the rail
/// space (incl. the unnamed-gap rails 218..=240), that names the GPU-Z
/// view of the confirmed subset.
pub fn ampereoc_rail_name(rail: u32) -> Option<&'static str> {
    match rail {
        245 | 223 => Some("Total Board Power Draw"), // TBPD  = InputTotalBoard(2)
        246 | 226 => Some("NVIDIA GPU VDD"),         // NVVDD = InputNvvdd(1)
        247 => Some("Framebuffer VDD"),              // FBVDD = InputFbvdd
        241 => Some("PWR_SRC"), // PWRPPCSRC = InputPwrSrcPp (GPU-Z name per audit §10 ⑤)
        222 | 255 => Some("12v PEX Rail"), // PEX   = InputPex12v1 / InputPex12v
        228 => Some("12v PCIE 8-pin #1"), // InputExt12v8pin2
        229 => Some("12v PCIE 8-pin #2"), // InputExt12v8pin3
        230 => Some("12v PCIE 8-pin #3"), // InputExt12v8pin4
        11 => Some("SRAM"),     // OutputSram
        232 => Some("MISC #0"), // InputMisc0
        233 => Some("MISC #1"), // InputMisc1
        234 => Some("MISC #2"), // InputMisc2
        235 => Some("MISC #3"), // InputMisc3
        _ => None,
    }
}

/// Milliwatt display unit for PowerMonitor values, per AmpereOC's Power
/// Statistics panel (all 12 slots rendered in mW). Applies to both the
/// GetStatus live values and any averaged/min/max fields.
pub const POWER_MONITOR_UNIT_MW: &str = "mW";

/// Full RTSS `NV_GPU_POWER_CHANNEL_POWER_RAIL` enum naming — the complete
/// coverage layer (0-11 outputs, 218..=255 inputs), promoted from the
/// gpu_readonly test helper. Programming-style names; used as the
/// fallback layer of [`rail_display_name`] so every known rail value
/// resolves to *something*.
pub fn rtss_rail_name(rail: u32) -> Option<&'static str> {
    Some(match rail {
        0 => "Unknown",
        1 => "OutputNvvdd",
        2 => "OutputFbvdd",
        3 => "OutputFbvddq",
        4 => "OutputFbvddQ",
        5 => "OutputPexvdd",
        6 => "OutputA3v3",
        7 => "Output3v3nv",
        8 => "OutputTotalGpu",
        9 => "OutputFbvddqGpu",
        10 => "OutputFbvddqMem",
        11 => "OutputSram",
        222 => "InputPex12v1",
        223 => "InputTotalBoard2",
        224 => "InputHighVolt0",
        225 => "InputHighVolt1",
        226 => "InputNvvdd1",
        227 => "InputNvvdd2",
        228 => "InputExt12v8pin2",
        229 => "InputExt12v8pin3",
        230 => "InputExt12v8pin4",
        231 => "InputExt12v8pin5",
        232 => "InputMisc0",
        233 => "InputMisc1",
        234 => "InputMisc2",
        235 => "InputMisc3",
        236 => "InputUsbc0",
        237 => "InputUsbc1",
        238 => "InputFan0",
        239 => "InputFan1",
        240 => "InputSram",
        241 => "InputPwrSrcPp",
        242 => "Input3v3Pp",
        243 => "Input3v3Main",
        244 => "Input3v3Aon",
        245 => "InputTotalBoard",
        246 => "InputNvvdd",
        247 => "InputFbvdd",
        248 => "InputFbvddq",
        249 => "InputFbvddQ",
        250 => "InputExt12v8pin0",
        251 => "InputExt12v8pin1",
        252 => "InputExt12v6pin0",
        253 => "InputExt12v6pin1",
        254 => "InputPex3v3",
        255 => "InputPex12v",
        _ => return None,
    })
}

/// Three-layer merged rail naming — the definitive resolver. The three
/// sources cover disjoint gaps with ZERO contradictions on overlap
/// (verified rail-by-rail: GPU-Z market names vs AmpereOC NVIDIA names
/// are synonyms, e.g. MVDDC≡Framebuffer VDD, Chip≡NVIDIA GPU VDD):
///
/// 1. [`ampereoc_rail_name`] — AmpereOC "Power Statistics" panel names:
///    most precise NVIDIA semantics (TBPD/FBVDD/NVVDD/8pin/PEX/…), but
///    only the 14 rails its panel renders. Values confirmed mW.
/// 2. [`rtss_rail_name`] — full RTSS enum naming, complete coverage of
///    every defined rail value (programming-style, no prose).
/// 3. [`gpu_z_rail_name`] — GPU-Z market names; only adds "Chip-out"
///    beyond layer 1's coverage (kept for stable GPU-Z-facing output).
///
/// Returns `None` only for genuinely undefined rail values (e.g. the
/// unnamed gap 218..=221 observed on some SKUs).
pub fn rail_display_name(rail: u32) -> Option<&'static str> {
    ampereoc_rail_name(rail)
        .or_else(|| rtss_rail_name(rail))
        .or_else(|| gpu_z_rail_name(rail))
}

/// Confidence tier for a per-rail power reading, expressing how the value
/// was obtained. Drives downstream rendering (CLI/pynvoc/TUI suffix the rail
/// name: Measured=plain, Inferred=`~`, Ambiguous=`?`, Unavailable=omitted).
///
/// - [`Confidence::Measured`]: the channel had ≥1 genuinely PRIVATE GetStatus
///   offset (nonzero in this channel's per-bit buffer only). Trustworthy.
/// - [`Confidence::Inferred`]: no private offset, but topology disambiguation
///   (the channel is the unique un-owned claimant of a shared offset) plus a
///   semantic + value-consistency check attributed a shared offset to it.
///   Display with a `~` marker — best-effort, usually right.
/// - [`Confidence::Ambiguous`]: disambiguation found no clean candidate; the
///   channel only exposes shared full-board offsets. F12: `pwr_mw` is kept
///   at 0 (omitted from sums) and the raw offsets stay in `raw_offsets` so
///   duplicate rails cannot double-count the board total. Display with a
///   `?` marker if the raw evidence is surfaced.
/// - [`Confidence::Unavailable`]: the channel exists in GetInfo but GetStatus
///   did not populate it (empty buffer). Omit from display.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Confidence {
    /// GetStatus did not populate this channel (empty per-bit buffer).
    #[default]
    Unavailable,
    /// No clean disambiguation; value is a full-board-view fallback.
    Ambiguous,
    /// Unique-claimant topology + semantic + value-consistency attribution.
    Inferred,
    /// ≥1 genuinely private GetStatus offset — trustworthy per-channel read.
    Measured,
}

impl Confidence {
    /// `true` for tiers a caller may display as a per-channel value without a
    /// caveat marker (Measured; Inferred is shown but flagged `~`).
    pub fn is_trusted(self) -> bool {
        matches!(self, Confidence::Measured)
    }
}

/// GPU-Z-confirmed GetStatus byte-offset → rail-label map, for the semantic
/// cross-check during disambiguation. This is the ONLY place a hardcoded
/// offset appears, and it is used solely as a soft gate (reject a candidate
/// whose descriptor rail contradicts the offset's known GPU-Z label), never
/// as the extraction mechanism. Offsets not in this table return `None` and
/// are allowed through the gate unchecked. Per-GPU validated on RTX 4060
/// Laptop; unknown on other SKUs (the soft gate is a no-op there).
const GPUZ_OFFSET_LABELS: &[(usize, &str)] = &[
    (0x14, "Chip"),     // GPU Chip Power Draw
    (0x2C, "MVDDC"),    // MVDDC Power Draw
    (0xE0, "Chip-out"), // core sub-channel (≈ GPU Chip output)
    (0xEC, "Chip-out"), // core sub-channel (≈ GPU Chip output)
    (0x98, "PWR_SRC"),  // PWR_SRC Power Draw
                        // +0x08 (Board), +0x44 (16-pin) are baseline/ch0 slots handled elsewhere;
                        // +0x14C ≈ +0x2C duplicate, left ungated (no unique label).
];

/// Look up the GPU-Z rail label for a GetStatus byte offset, or `None` when
/// the offset has no confirmed GPU-Z equivalent. Used only by the
/// disambiguation semantic gate — see [`GPUZ_OFFSET_LABELS`].
pub fn gpuz_offset_label(offset: usize) -> Option<&'static str> {
    GPUZ_OFFSET_LABELS
        .binary_search_by_key(&offset, |e| e.0)
        .ok()
        .map(|i| GPUZ_OFFSET_LABELS[i].1)
}

/// `true` when a descriptor `pwr_rail` is semantically compatible with a GPU-Z
/// offset label (via [`gpu_z_rail_name`]). Rails with no known GPU-Z name
/// (`None`) are accepted unchecked so the gate doesn't starve unnamed SKUs.
pub fn rail_matches_label(rail: u32, label: &str) -> bool {
    gpu_z_rail_name(rail).map(|r| r == label).unwrap_or(true)
}

/// Name a `NV_GPU_POWER_CHANNEL_POWER_RAIL` value. Delegates to the
/// `PowerRail` enum (single source of truth for the RTSS rail names); unknown
/// values (not in the enum, e.g. Ada-private 218) return a rendered
/// `"UNNAMED_<n>"` string via the owned-return variant below.
pub fn power_rail_name(rail: u32) -> &'static str {
    use crate::sys::gpu::power::undocumented::PowerRail;
    // Owned variants of the known enum values map to their Display name. We
    // can't return a borrow of PowerRail's Display (it's formatted, not
    // &'static), so use a static match derived from the enum's known values.
    // For values outside the enum, callers should use power_rail_name_owned.
    match PowerRail::try_from(rail as i32) {
        Ok(r) => match r {
            // The descriptor really carried rail id 0 — the driver did not
            // label this channel (live on RTX PRO 6000 Blackwell Server:
            // ch3 Summation + ch26 SensorClientAligned). "Unlabeled" keeps
            // that fact distinct from "we don't know what it is".
            PowerRail::Unknown => "Unlabeled",
            PowerRail::OutputNvvdd => "OutputNvvdd",
            PowerRail::OutputFbvdd => "OutputFbvdd",
            PowerRail::OutputFbvddq => "OutputFbvddq",
            PowerRail::OutputFbvddQ => "OutputFbvddQ",
            PowerRail::OutputPexvdd => "OutputPexvdd",
            PowerRail::OutputA3v3 => "OutputA3v3",
            PowerRail::Output3v3nv => "Output3v3nv",
            PowerRail::OutputTotalGpu => "OutputTotalGpu",
            PowerRail::OutputFbvddqGpu => "OutputFbvddqGpu",
            PowerRail::OutputFbvddqMem => "OutputFbvddqMem",
            PowerRail::OutputSram => "OutputSram",
            PowerRail::InputPex12v1 => "InputPex12v1",
            PowerRail::InputTotalBoard2 => "InputTotalBoard2",
            PowerRail::InputHighVolt0 => "InputHighVolt0",
            PowerRail::InputHighVolt1 => "InputHighVolt1",
            PowerRail::InputNvvdd1 => "InputNvvdd1",
            PowerRail::InputNvvdd2 => "InputNvvdd2",
            PowerRail::InputExt12v8pin2 => "InputExt12v8pin2",
            PowerRail::InputExt12v8pin3 => "InputExt12v8pin3",
            PowerRail::InputExt12v8pin4 => "InputExt12v8pin4",
            PowerRail::InputExt12v8pin5 => "InputExt12v8pin5",
            PowerRail::InputMisc0 => "InputMisc0",
            PowerRail::InputMisc1 => "InputMisc1",
            PowerRail::InputMisc2 => "InputMisc2",
            PowerRail::InputMisc3 => "InputMisc3",
            PowerRail::InputUsbc0 => "InputUsbc0",
            PowerRail::InputUsbc1 => "InputUsbc1",
            PowerRail::InputFan0 => "InputFan0",
            PowerRail::InputFan1 => "InputFan1",
            PowerRail::InputSram => "InputSram",
            PowerRail::InputPwrSrcPp => "InputPwrSrcPp",
            PowerRail::Input3v3Pp => "Input3v3Pp",
            PowerRail::Input3v3Main => "Input3v3Main",
            PowerRail::Input3v3Aon => "Input3v3Aon",
            PowerRail::InputTotalBoard => "InputTotalBoard",
            PowerRail::InputNvvdd => "InputNvvdd",
            PowerRail::InputFbvdd => "InputFbvdd",
            PowerRail::InputFbvddq => "InputFbvddq",
            PowerRail::InputFbvddQ => "InputFbvddQ",
            PowerRail::InputExt12v8pin0 => "InputExt12v8pin0",
            PowerRail::InputExt12v8pin1 => "InputExt12v8pin1",
            PowerRail::InputExt12v6pin0 => "InputExt12v6pin0",
            PowerRail::InputExt12v6pin1 => "InputExt12v6pin1",
            PowerRail::InputPex3v3 => "InputPex3v3",
            PowerRail::InputPex12v => "InputPex12v",
            // non_exhaustive / future variants — fall through to UNNAMED.
            _ => "UNNAMED",
        },
        Err(_) => "UNNAMED",
    }
}

/// Owned rail label for unknown values: `"UNNAMED_<n>"` when not in the enum.
pub fn power_rail_name_owned(rail: u32) -> String {
    use crate::sys::gpu::power::undocumented::PowerRail;
    if PowerRail::try_from(rail as i32).is_ok() {
        power_rail_name(rail).to_string()
    } else {
        format!("UNNAMED_{}", rail)
    }
}

/// Power-graph policy roles decoded from the 0x67F31384 graph (xOCD 2.0
/// `PolicyGraph.Roles`): the board/shared/root policy indexes the kernel
/// power objects hang off, plus the clock roles. Read-only research surface —
/// see [`crate::PhysicalGpu::power_graph_roles`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct PowerGraphRoles {
    /// Which family's role topology the graph carries (xOCD classifies by
    /// the root policy entry's type).
    pub family: PowerGraphFamily,
    /// Board policy index (type 0).
    pub board: usize,
    /// Shared policy index (type 23); absent on Ada graphs.
    pub shared: Option<usize>,
    /// Root policy index (type 24 on Blackwell, type 0 on Ada, where board
    /// and root are the same object).
    pub root: usize,
    /// Core clock-role policy index (type 25 on Blackwell, type 4 on Ada).
    pub core: usize,
    /// Memory clock-role policy index — Ada only.
    pub memory: Option<usize>,
}

/// Graph family as classified by xOCD `PolicyGraph.Roles`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum PowerGraphFamily {
    Ada,
    Blackwell,
}

/// Input-policy CONTROL request state (xOCD `PowerControlSnapshot`): the
/// board/shared/root role entry values of whichever control geometry the
/// driver accepted. Request state only — xOCD's own disclaimer: NOT an
/// enforced maximum and not a physical power measurement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct PowerControlInput {
    /// Geometry stamp the driver accepted: 0x2786E0 (Modern) or 0x5B0B0
    /// (Legacy).
    pub stamp: u32,
    /// Echoed role mask (bits = the seeded policy indexes).
    pub mask: u32,
    /// Board-role entry value.
    pub board: u32,
    /// Shared-role entry value.
    pub shared: u32,
    /// Root-role entry value.
    pub root: u32,
}

#[cfg(test)]
mod power_command_envelope_tests {
    use super::*;

    #[test]
    fn envelope_matches_live_cases() {
        // Proven lease use: P100 250 W board default, 300 W write accepted
        // (1.2×) — inside the envelope.
        assert_eq!(power_command_envelope_max_mw(250_000), 500_000);
        assert!(300_000 <= power_command_envelope_max_mw(250_000));
        // The user's live typo ("300000" bare = 300 kW in W) dies here.
        assert!(300_000_000 > power_command_envelope_max_mw(250_000));
        // 4060L board default 100 W.
        assert_eq!(power_command_envelope_max_mw(100_000), 200_000);
        // Saturating, not wrapping.
        assert_eq!(power_command_envelope_max_mw(u32::MAX), u32::MAX);
        assert_eq!(POWER_COMMAND_ENVELOPE_FLOOR_MW, 1000);
    }
}

#[cfg(test)]
mod rail_name_tests {
    use super::*;

    #[test]
    fn merged_resolver_zero_blind_spots() {
        // Every rail the scan-gate accepts must resolve through the merged
        // resolver: outputs 1..=11, inputs 222..=255 (plus 0 = Unknown).
        for rail in 0u32..=11 {
            assert!(
                rail_display_name(rail).is_some(),
                "output rail {rail} unnamed"
            );
        }
        for rail in 222u32..=255 {
            assert!(
                rail_display_name(rail).is_some(),
                "input rail {rail} unnamed"
            );
        }
    }

    #[test]
    fn merged_resolver_layer_priority() {
        // Layer 1 (AmpereOC precise) wins on its 14 rails.
        assert_eq!(rail_display_name(245), Some("Total Board Power Draw"));
        assert_eq!(rail_display_name(247), Some("Framebuffer VDD"));
        assert_eq!(rail_display_name(11), Some("SRAM"));
        assert_eq!(rail_display_name(228), Some("12v PCIE 8-pin #1"));
        // Layer 2 (RTSS full enum) covers what layer 1 misses.
        assert_eq!(rail_display_name(243), Some("Input3v3Main"));
        assert_eq!(rail_display_name(238), Some("InputFan0"));
        // Layer 3 (GPU-Z) adds Chip-out on top of layers 1-2 gaps... note
        // rail 1 is covered by RTSS as OutputNvvdd before GPU-Z is reached.
        assert_eq!(rail_display_name(1), Some("OutputNvvdd"));
        assert_eq!(gpu_z_rail_name(1), Some("Chip-out")); // still available directly
        // Undefined gap rails return None.
        assert_eq!(rail_display_name(218), None);
    }

    #[test]
    fn no_contradictions_between_sources() {
        // Wherever two sources both name a rail they must agree in meaning.
        // Verified pairs (synonyms, not conflicts):
        //   GPU-Z "Board"        == AmpereOC "Total Board Power Draw"  (245|223)
        //   GPU-Z "Chip"         == AmpereOC "NVIDIA GPU VDD"         (246|226)
        //   GPU-Z "MVDDC"        == AmpereOC "Framebuffer VDD"        (247)
        //   GPU-Z "PWR_SRC"      == AmpereOC "PWR PP SRC"             (241)
        //   GPU-Z "PCIe"         == AmpereOC "12v PEX Rail"           (222|255)
        // The RTSS layer always names the same rail value, so a None/Some
        // divergence between ampereoc and gpu_z tables would be a bug:
        for rail in [245u32, 223, 246, 226, 247, 241, 222, 255] {
            let a = ampereoc_rail_name(rail);
            let g = gpu_z_rail_name(rail);
            assert!(
                a.is_some() && g.is_some(),
                "rail {rail} lost a source name: ampereoc={a:?} gpuz={g:?}"
            );
        }
    }
}

#[cfg(test)]
mod remediation_group2_power_tests {
    use super::*;

    fn policy(policy_id: u32, subtype: u32, min: u32, def: u32, max: u32) -> PowerChannelPolicy {
        PowerChannelPolicy {
            index: 0,
            policy_id,
            subtype,
            min_raw: min,
            default_raw: def,
            max_raw: max,
        }
    }

    #[test]
    fn current_like_rows_enforce_ocp_clamp() {
        // GB10 current rails: min==1 and policy_id 25, previously unguarded.
        let gb10_a = policy(25, 10, 1, 156000, 156000);
        let gb10_b = policy(25, 12, 1, 265000, 265000);
        for p in [gb10_a, gb10_b] {
            assert!(p.is_current_like());
            assert!(!p.accepts_write_raw(0));
            assert!(!p.accepts_write_raw(1));
            assert!(!p.accepts_write_raw(u32::MAX));
            assert!(p.accepts_write_raw(1000));
            assert!(p.accepts_write_raw(156000));
        }
        // Known OCP identities keep the same 1000..=5001000 clamp.
        let ocp = policy(19, 13, 0, 200000, 5001000);
        assert!(ocp.is_current_like());
        assert!(!ocp.accepts_write_raw(999));
        assert!(ocp.accepts_write_raw(1000));
        assert!(!ocp.accepts_write_raw(5_001_001));
        // Non-current board-power row: 0 and the u32::MAX "no limit"
        // sentinel are refused on ordinary value writes, while real window
        // values pass. A GB10-style min_raw==0 row must not accept 0 mW.
        let board = policy(0, 0, 100000, 175000, 219000);
        assert!(!board.is_current_like());
        assert!(!board.accepts_write_raw(u32::MAX));
        assert!(!board.accepts_write_raw(0));
        assert!(board.accepts_write_raw(1000));
        assert!(board.accepts_write_raw(175000));
        let gb10_tgp = policy(19, 8, 0, 140000, 5001000);
        assert!(!gb10_tgp.is_current_like());
        assert!(!gb10_tgp.accepts_write_raw(0));
        assert!(!gb10_tgp.accepts_write_raw(u32::MAX));
        assert!(gb10_tgp.accepts_write_raw(140000));
    }

    #[test]
    fn tgp_sentinel_classification() {
        let sentinel_row = policy(21, 10, 0, 5001000, 5001000);
        assert!(sentinel_row.is_unbounded_sentinel());
        let gb10_candidate = policy(19, 8, 0, 140000, 5001000);
        assert!(!gb10_candidate.is_unbounded_sentinel());
        assert!(power_limit_raw_is_sentinel(0));
        assert!(power_limit_raw_is_sentinel(1001000));
        assert!(power_limit_raw_is_sentinel(5001000));
        assert!(!power_limit_raw_is_sentinel(140000));
        assert!(power_live_raw_is_sentinel(5000000));
        assert!(power_live_raw_is_sentinel(u32::MAX));
    }

    #[test]
    fn zeroed_row_is_not_unbounded_sentinel_or_writable() {
        // RTX 2070 / driver 621.01 index 11: policyId 11, subtype 0,
        // min/default/max all zero (control value also 0).
        let zeroed = policy(11, 0, 0, 0, 0);
        assert!(zeroed.is_zeroed());
        assert!(!zeroed.is_unbounded_sentinel());
        assert!(!zeroed.is_current_like());
        assert!(!zeroed.is_board_power());
        for value in [0, 1, 999, 1000, 175_000, 5_001_000, u32::MAX] {
            assert!(
                !zeroed.accepts_write_raw(value),
                "zeroed row must not accept write {value}"
            );
        }
        // Even a zeroed row carrying the board-power policyId or a claimed
        // current identity is uninstantiated (no range), never unbounded and
        // never writable.
        let zeroed_board = policy(0, 0, 0, 0, 0);
        assert!(zeroed_board.is_zeroed());
        assert!(!zeroed_board.is_unbounded_sentinel());
        assert!(!zeroed_board.accepts_write_raw(1000));
        let zeroed_ocp = policy(6, 19, 0, 0, 0);
        assert!(zeroed_ocp.is_zeroed());
        assert!(!zeroed_ocp.is_unbounded_sentinel());
        assert!(!zeroed_ocp.accepts_write_raw(1000));
    }

    #[test]
    fn instantiated_bounded_rows_remain_writable_and_not_sentinel() {
        // RTX 2070 board-power row (0,9): 105..175..219 W.
        let board = policy(0, 9, 105_000, 175_000, 219_000);
        assert!(!board.is_zeroed());
        assert!(!board.is_unbounded_sentinel());
        assert!(!board.is_current_like());
        assert!(board.is_board_power());
        assert!(board.accepts_write_raw(175_000));
        assert!(board.accepts_write_raw(1000));
        assert!(!board.accepts_write_raw(0));
        assert!(!board.accepts_write_raw(u32::MAX));

        // Rail power row (3,3): 1..63..74 W.
        let rail = policy(3, 3, 1000, 63_000, 74_000);
        assert!(!rail.is_zeroed());
        assert!(!rail.is_unbounded_sentinel());
        assert!(rail.accepts_write_raw(63_000));

        // GB10 candidate TGP row (19,8) with sentinel max but real default.
        let tgp_candidate = policy(19, 8, 0, 140_000, 5_001_000);
        assert!(!tgp_candidate.is_zeroed());
        assert!(!tgp_candidate.is_unbounded_sentinel());
        assert!(tgp_candidate.accepts_write_raw(140_000));
    }

    #[test]
    fn production_sentinel_rows_are_still_unbounded() {
        // RTX 2070 row 0: (6,11) min=20000, default=max=5001000.
        let row0 = policy(6, 11, 20_000, 5_001_000, 5_001_000);
        assert!(!row0.is_zeroed());
        assert!(row0.is_unbounded_sentinel());
        // RTX 2070 row 1: (3,8) min=1, default=max=1001000.
        let row1 = policy(3, 8, 1, 1_001_000, 1_001_000);
        assert!(!row1.is_zeroed());
        assert!(row1.is_unbounded_sentinel());
        assert!(row1.is_current_like());
        // GB10 sentinel row (21,10): min=0, default=max=5001000.
        let gb10_sentinel = policy(21, 10, 0, 5_001_000, 5_001_000);
        assert!(!gb10_sentinel.is_zeroed());
        assert!(gb10_sentinel.is_unbounded_sentinel());
        // A zeroed row is distinct from all of the above.
        assert!(!policy(11, 0, 0, 0, 0).is_unbounded_sentinel());
    }

    #[test]
    fn ambiguous_shared_offsets_are_zeroed_not_duplicated() {
        // Simulate GB10's symptom: three channels all see the same shared
        // full-board offset 0x44 (plus baseline header), no private offsets.
        let rails = vec![(3u32, 8u32, 1u32), (4, 5, 1), (5, 2, 1)];
        let per_bit = vec![
            (3u32, vec![(0x08, 3), (0x44, 7490), (0x4c, 22)]),
            (4, vec![(0x08, 3), (0x44, 7490), (0x4c, 22)]),
            (5, vec![(0x08, 3), (0x44, 7490), (0x4c, 22)]),
        ];
        let out = disambiguate_power_rails(&rails, &per_bit);
        assert_eq!(out.len(), 3);
        for r in &out {
            assert_eq!(r.confidence, Confidence::Ambiguous);
            assert_eq!(r.pwr_mw, 0, "ambiguous shared value must not be duplicated");
            assert!(!r.contributes_to_total());
            assert_eq!(r.primary_offset, None);
            assert!(r.raw_offsets.iter().any(|(off, _)| *off == 0x44));
        }
        let sum: u32 = out
            .iter()
            .filter(|r| r.contributes_to_total())
            .map(|r| r.pwr_mw)
            .sum();
        assert_eq!(sum, 0);

        // A genuinely private offset stays Measured and contributes; a
        // shared-only channel is Ambiguous (value omitted); an unreadable
        // channel is Unavailable.
        let rails2 = vec![(3u32, 1u32, 8u32), (4, 2, 8), (5, 3, 8)];
        let per_bit2 = vec![
            (3u32, vec![(0x08, 3), (0x44, 3), (0xE0, 8123)]),
            (4, vec![(0x08, 3), (0x44, 3)]),
            (5, Vec::new()),
        ];
        let out2 = disambiguate_power_rails(&rails2, &per_bit2);
        assert_eq!(out2[0].confidence, Confidence::Measured);
        assert_eq!(out2[0].pwr_mw, 8123);
        assert_eq!(out2[0].primary_offset, Some(0xE0));
        assert!(out2[0].contributes_to_total());
        assert_eq!(out2[1].confidence, Confidence::Ambiguous);
        assert_eq!(out2[1].pwr_mw, 0);
        assert!(!out2[1].contributes_to_total());
        assert_eq!(out2[2].confidence, Confidence::Unavailable);
        assert!(!out2[2].contributes_to_total());
    }
}

// ---------------------------------------------------------------------------
// Promoted safe read-only helpers (canonical power family home).
// ---------------------------------------------------------------------------

use crate::sys::gpu::power::{
    NV_GPU_VOLT_POLICIES_INFO_V1, NV_GPU_VOLT_POLICIES_INFO_V1_STAMP,
    NV_GPU_VOLT_POLICIES_STATUS_V1, NV_GPU_VOLT_POLICIES_STATUS_V1_STAMP,
    NV_GPU_VOLT_POLICIES_STATUS_V2, NV_GPU_VOLT_POLICIES_STATUS_V2_STAMP,
    NV_GPU_VOLT_POLICIES_STATUS_V3, NV_GPU_VOLT_POLICIES_STATUS_V3_STAMP,
};
use crate::{PhysicalGpu, sys};
/// Three raw output dwords from `NvAPI_GPU_GetPowerConnectorStatus`
/// (0xBF739FFF).
///
/// The handler (620.73.04 `0x54a60`) takes `(hGpu, out0*, out1*, out2*)` with
/// each output pointer optional and no version stamp, issuing RM control
/// `0x2080a020` variant `0x72` (20-byte internal request). Field semantics are
/// undecoded; live GB10 status 0 returned zeros for every output.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PowerConnectorStatus {
    /// First output dword (live GB10: `0`).
    pub out0: u32,
    /// Second output dword (live GB10: `0`).
    pub out1: u32,
    /// Third output dword (live GB10: `0`).
    pub out2: u32,
}

impl PowerConnectorStatus {
    /// Raw output tuple as returned by the handler.
    pub const fn as_array(&self) -> [u32; 3] {
        [self.out0, self.out1, self.out2]
    }
}

impl PhysicalGpu {
    /// Read-only helper for `NvAPI_GPU_GetPowerConnectorStatus` (0xBF739FFF).
    ///
    /// Safe wrapper around the handler-evidenced `(hGpu, out0*, out1*, out2*)`
    /// GET shape (620.73.04 handler `0x54a60`; all outputs optional; no version
    /// stamp gate; RM control variant `0x72`). Returns the three raw dwords;
    /// semantics are undecoded (live GB10 status 0: all zeros).
    pub fn power_connector_status(&self) -> crate::NvapiResult<PowerConnectorStatus> {
        trace!("gpu.power_connector_status()");
        let mut out0 = 0u32;
        let mut out1 = 0u32;
        let mut out2 = 0u32;
        let status = unsafe {
            sys::api::NvAPI_GPU_GetPowerConnectorStatus(
                *self.handle(),
                &mut out0,
                &mut out1,
                &mut out2,
            )
        };
        crate::status_result(sys::Api::NvAPI_GPU_GetPowerConnectorStatus, status)?;
        Ok(PowerConnectorStatus { out0, out1, out2 })
    }
}

/// One present policy descriptor from `NvAPI_GPU_VoltVoltPoliciesGetInfo`.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct VoltPoliciesInfoEntry {
    /// Policy slot index (0..32) from the returned mask.
    pub slot: usize,
    /// Encoded policy type 0..6 (raw {1,2,3,4,5,7,8} -> {0..6}).
    pub type_code: u32,
    /// Opaque 132-byte payload after `type_code` (wire entry stride 136 B).
    pub payload: Vec<u8>,
}

impl VoltPoliciesInfoEntry {
    /// Raw payload viewed as 33 little/native-endian dwords; no semantic labels.
    pub fn payload_dwords(&self) -> Vec<u32> {
        self.payload
            .as_chunks::<4>()
            .0
            .iter()
            .map(|c| u32::from_ne_bytes(*c))
            .collect()
    }
}

/// Decoded `NvAPI_GPU_VoltVoltPoliciesGetInfo` (0xD57B3B) result.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct VoltPoliciesInfo {
    /// Echoed stamp (`0x1114C`).
    pub stamp: u32,
    /// Layout label, `"v1|4428"`.
    pub layout: String,
    /// OR-accumulated present-policy mask.
    pub mask: u32,
    /// Driver-selected policy index (0..32 expected; unvalidated wire byte).
    pub selected_index: u8,
    /// Entries for set mask bits only.
    pub entries: Vec<VoltPoliciesInfoEntry>,
}

impl VoltPoliciesInfo {
    fn from_wire(wire: &NV_GPU_VOLT_POLICIES_INFO_V1) -> crate::NvapiResult<Self> {
        if wire.version != NV_GPU_VOLT_POLICIES_INFO_V1_STAMP {
            return Err(crate::NvapiError::new(
                sys::Api::NvAPI_GPU_VoltVoltPoliciesGetInfo,
                sys::Status::Error,
            ));
        }
        let mut entries = Vec::new();
        for slot in 0..32 {
            if wire.mask & (1u32 << slot) == 0 {
                continue;
            }
            let raw = &wire.entries[slot];
            if raw.type_code > 6 {
                return Err(crate::NvapiError::new(
                    sys::Api::NvAPI_GPU_VoltVoltPoliciesGetInfo,
                    sys::Status::InvalidArgument,
                ));
            }
            entries.push(VoltPoliciesInfoEntry {
                slot,
                type_code: raw.type_code,
                payload: raw.payload.to_vec(),
            });
        }
        Ok(Self {
            stamp: wire.version,
            layout: "v1|4428".to_string(),
            mask: wire.mask,
            selected_index: wire.selected_index,
            entries,
        })
    }
}

/// One tag/value array item exposed by policy status type 4 (raw 5) or V3
/// types 5/6 (raw 7/8).
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct VoltPolicyItem {
    pub tag: u8,
    pub value_u32: u32,
}

/// One policy status entry from `NvAPI_GPU_VoltVoltPoliciesGetStatus`.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct VoltPoliciesStatusEntry {
    /// Policy slot index (0..32) from the requested mask.
    pub slot: usize,
    /// Encoded policy type 0..6.
    pub type_code: u32,
    /// V3 entry `+4` / V2 extra `+0x90` (raw `rec+4`); `None` for V1.
    pub a: Option<u32>,
    /// V3 entry `+8` / V2 extra `+0x94` (raw `rec+8`); `None` for V1.
    pub b: Option<u32>,
    /// Raw bytes after `type_code` (140 B V1 / 212 B V2 / 652 B V3).
    pub payload: Vec<u8>,
    /// Array count for type_code 4 (V1/V2/V3) or 5/6 (V3 only).
    pub count: Option<u8>,
    /// Decoded array items; fields stay raw and unlabeled.
    pub items: Vec<VoltPolicyItem>,
}

/// Decoded `NvAPI_GPU_VoltVoltPoliciesGetStatus` (0x8D877B8F) result.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct VoltPoliciesStatus {
    /// Echoed stamp (`0x11248`/`0x21B48`/`0x35248`).
    pub stamp: u32,
    /// Layout label: `"v1|4680"`, `"v2|6984"`, or `"v3|21064"`.
    pub layout: String,
    /// Caller-supplied filter mask seed (kept in the output header).
    pub mask_seed: u32,
    /// Entries for requested mask bits only.
    pub entries: Vec<VoltPoliciesStatusEntry>,
}

/// Scalar selected by the `ClientVoltRailsGetStatus` V1 fallback rule.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct VoltPoliciesSelected {
    pub slot: u8,
    pub type_code: u32,
    pub value_u32: u32,
    /// Short description of which field supplied `value_u32`.
    pub source: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum VoltStatusLayout {
    V1,
    V2,
    V3,
}

impl VoltStatusLayout {
    const fn label(self) -> &'static str {
        match self {
            Self::V1 => "v1|4680",
            Self::V2 => "v2|6984",
            Self::V3 => "v3|21064",
        }
    }

    const fn payload_len(self) -> usize {
        match self {
            Self::V1 => 0x8C,
            Self::V2 => 0xD4,
            Self::V3 => 0x28C,
        }
    }
}

fn volt_status_error(status: sys::Status) -> crate::NvapiError {
    crate::NvapiError::new(sys::Api::NvAPI_GPU_VoltVoltPoliciesGetStatus, status)
}

fn payload_u8(payload: &[u8], offset: usize) -> crate::NvapiResult<u8> {
    payload
        .get(offset)
        .copied()
        .ok_or_else(|| volt_status_error(sys::Status::Error))
}

fn payload_u32(payload: &[u8], offset: usize) -> crate::NvapiResult<u32> {
    let bytes = payload
        .get(offset..offset.saturating_add(4))
        .ok_or_else(|| volt_status_error(sys::Status::Error))?;
    Ok(u32::from_ne_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
}

fn decode_status_entry(
    layout: VoltStatusLayout,
    slot: usize,
    type_code: u32,
    payload: Vec<u8>,
) -> crate::NvapiResult<VoltPoliciesStatusEntry> {
    if type_code > 6 || payload.len() != layout.payload_len() {
        return Err(volt_status_error(sys::Status::Error));
    }
    let a = match layout {
        VoltStatusLayout::V3 => Some(payload_u32(&payload, 0)?),
        VoltStatusLayout::V2 => Some(payload_u32(&payload, 0x8C)?),
        VoltStatusLayout::V1 => None,
    };
    let b = match layout {
        VoltStatusLayout::V3 => Some(payload_u32(&payload, 4)?),
        VoltStatusLayout::V2 => Some(payload_u32(&payload, 0x90)?),
        VoltStatusLayout::V1 => None,
    };
    let mut count = None;
    let mut items = Vec::new();
    match (layout, type_code) {
        (VoltStatusLayout::V3, 4..=6) => {
            let raw_count = payload_u8(&payload, 8)?;
            let cap = if type_code == 4 { 4 } else { 8 };
            if usize::from(raw_count) > cap {
                return Err(volt_status_error(sys::Status::InsufficientBuffer));
            }
            let stride = if type_code == 4 { 8 } else { 72 };
            count = Some(raw_count);
            for j in 0..usize::from(raw_count) {
                let base = 12 + stride * j;
                items.push(VoltPolicyItem {
                    tag: payload_u8(&payload, base)?,
                    value_u32: payload_u32(&payload, base + 4)?,
                });
            }
        }
        (VoltStatusLayout::V1 | VoltStatusLayout::V2, 4) => {
            let raw_count = payload_u8(&payload, 0)?;
            if usize::from(raw_count) > 4 {
                return Err(volt_status_error(sys::Status::InsufficientBuffer));
            }
            count = Some(raw_count);
            for j in 0..usize::from(raw_count) {
                let base = 4 + 8 * j;
                items.push(VoltPolicyItem {
                    tag: payload_u8(&payload, base)?,
                    value_u32: payload_u32(&payload, base + 4)?,
                });
            }
        }
        _ => {}
    }
    Ok(VoltPoliciesStatusEntry {
        slot,
        type_code,
        a,
        b,
        payload,
        count,
        items,
    })
}

impl VoltPoliciesStatus {
    fn from_wire_v1(wire: &NV_GPU_VOLT_POLICIES_STATUS_V1) -> crate::NvapiResult<Self> {
        if wire.header.version != NV_GPU_VOLT_POLICIES_STATUS_V1_STAMP {
            return Err(volt_status_error(sys::Status::Error));
        }
        let mask = wire.header.mask;
        let mut entries = Vec::new();
        for (slot, raw) in wire.entries.iter().enumerate() {
            if mask & (1u32 << slot) == 0 {
                continue;
            }
            entries.push(decode_status_entry(
                VoltStatusLayout::V1,
                slot,
                raw.type_code,
                raw.payload.to_vec(),
            )?);
        }
        Ok(Self {
            stamp: wire.header.version,
            layout: VoltStatusLayout::V1.label().to_string(),
            mask_seed: mask,
            entries,
        })
    }

    fn from_wire_v2(wire: &NV_GPU_VOLT_POLICIES_STATUS_V2) -> crate::NvapiResult<Self> {
        if wire.header.version != NV_GPU_VOLT_POLICIES_STATUS_V2_STAMP {
            return Err(volt_status_error(sys::Status::Error));
        }
        let mask = wire.header.mask;
        let mut entries = Vec::new();
        for (slot, raw) in wire.entries.iter().enumerate() {
            if mask & (1u32 << slot) == 0 {
                continue;
            }
            entries.push(decode_status_entry(
                VoltStatusLayout::V2,
                slot,
                raw.type_code,
                raw.payload.to_vec(),
            )?);
        }
        Ok(Self {
            stamp: wire.header.version,
            layout: VoltStatusLayout::V2.label().to_string(),
            mask_seed: mask,
            entries,
        })
    }

    fn from_wire_v3(wire: &NV_GPU_VOLT_POLICIES_STATUS_V3) -> crate::NvapiResult<Self> {
        if wire.header.version != NV_GPU_VOLT_POLICIES_STATUS_V3_STAMP {
            return Err(volt_status_error(sys::Status::Error));
        }
        let mask = wire.header.mask;
        let mut entries = Vec::new();
        for (slot, raw) in wire.entries.iter().enumerate() {
            if mask & (1u32 << slot) == 0 {
                continue;
            }
            let mut payload = Vec::with_capacity(VoltStatusLayout::V3.payload_len());
            payload.extend_from_slice(&raw.a.to_ne_bytes());
            payload.extend_from_slice(&raw.b.to_ne_bytes());
            payload.extend_from_slice(&raw.payload);
            entries.push(decode_status_entry(
                VoltStatusLayout::V3,
                slot,
                raw.type_code,
                payload,
            )?);
        }
        Ok(Self {
            stamp: wire.header.version,
            layout: VoltStatusLayout::V3.label().to_string(),
            mask_seed: mask,
            entries,
        })
    }

    /// Reproduce the `ClientVoltRailsGetStatus` fallback scalar selection.
    ///
    /// Uses the policy slot at `selected_index` and its encoded type:
    /// type 0/3 -> primary dword (`entry+4` in V1/V2, `entry+12` in V3);
    /// type 1/2 -> the dword corresponding to V1 `entry+24` (V1/V2 `payload
    /// +20`, V3 `entry+32`); type 4 -> count byte then scan tag/value items
    /// for the first zero tag and return its value dword. Type 5/6 (or missing
    /// slot/invalid type) returns `-104`; `selected_index >= 32` returns `-116`.
    pub fn selected_fallback(
        &self,
        selected_index: u8,
    ) -> crate::NvapiResult<VoltPoliciesSelected> {
        if selected_index >= 32 {
            return Err(volt_status_error(sys::Status::ArgumentExceedMaxSize));
        }
        let is_v3 = self.stamp == NV_GPU_VOLT_POLICIES_STATUS_V3_STAMP;
        let entry = self
            .entries
            .iter()
            .find(|entry| entry.slot == usize::from(selected_index))
            .ok_or_else(|| volt_status_error(sys::Status::NotSupported))?;
        let (value, source) = match entry.type_code {
            0 | 3 => (
                payload_u32(&entry.payload, if is_v3 { 8 } else { 0 })?,
                "primary dword",
            ),
            1 | 2 => (
                payload_u32(&entry.payload, if is_v3 { 28 } else { 20 })?,
                "type 1/2 field",
            ),
            4 => {
                let count = entry
                    .count
                    .ok_or_else(|| volt_status_error(sys::Status::NotSupported))?;
                let tag_base = if is_v3 { 12 } else { 4 };
                let mut selected = None;
                for j in 0..usize::from(count) {
                    let offset = tag_base + 8 * j;
                    if payload_u8(&entry.payload, offset)? == 0 {
                        selected = Some(payload_u32(&entry.payload, offset + 4)?);
                        break;
                    }
                }
                (
                    selected.ok_or_else(|| volt_status_error(sys::Status::NotSupported))?,
                    "first zero-tag item",
                )
            }
            _ => return Err(volt_status_error(sys::Status::NotSupported)),
        };
        Ok(VoltPoliciesSelected {
            slot: selected_index,
            type_code: entry.type_code,
            value_u32: value,
            source: source.to_string(),
        })
    }
}

impl PhysicalGpu {
    /// Read-only `NvAPI_GPU_VoltVoltPoliciesGetInfo` (0xD57B3B) helper.
    ///
    /// Exact stamp `0x1114C` (4428 B). The whole buffer is zero-initialized
    /// before the call (the handler OR-accumulates `mask`), then entries for
    /// set mask bits are decoded with their raw opaque payload bytes.
    pub fn volt_policies_info(&self) -> crate::NvapiResult<VoltPoliciesInfo> {
        trace!("gpu.volt_policies_info()");
        let mut wire = NV_GPU_VOLT_POLICIES_INFO_V1::default();
        let status = unsafe {
            sys::api::NvAPI_GPU_VoltVoltPoliciesGetInfo(
                *self.handle(),
                std::ptr::from_mut(&mut wire).cast(),
            )
        };
        crate::status_result(sys::Api::NvAPI_GPU_VoltVoltPoliciesGetInfo, status)?;
        VoltPoliciesInfo::from_wire(&wire)
    }

    /// Read-only `NvAPI_GPU_VoltVoltPoliciesGetStatus` (0x8D877B8F) helper.
    ///
    /// Tries V3 `0x35248` (21064 B) → V2 `0x21B48` (6984 B) → V1 `0x11248`
    /// (4680 B), falling back only on `NVAPI_INCOMPATIBLE_STRUCT_VERSION (-9)`.
    /// Every tier is fully zero-initialized with `header.mask = mask_seed`
    /// (typically `volt_policies_info().mask`; do not blindly pass all-ones).
    /// V1/V2 drop raw 7/8 arrays and materialize requested-but-absent bits as
    /// zero/type-0 entries; V3 keeps all arrays.
    pub fn volt_policies_status(&self, mask_seed: u32) -> crate::NvapiResult<VoltPoliciesStatus> {
        trace!("gpu.volt_policies_status({mask_seed:#x})");
        macro_rules! try_tier {
            ($ty:ident, $conv:ident) => {{
                let mut wire = sys::gpu::power::$ty::default();
                wire.header.mask = mask_seed;
                let status = unsafe {
                    sys::api::NvAPI_GPU_VoltVoltPoliciesGetStatus(
                        *self.handle(),
                        std::ptr::from_mut(&mut wire).cast(),
                    )
                };
                match crate::status_result(sys::Api::NvAPI_GPU_VoltVoltPoliciesGetStatus, status) {
                    Ok(()) => {
                        if wire.header.mask != mask_seed {
                            return Err(volt_status_error(sys::Status::Error));
                        }
                        return VoltPoliciesStatus::$conv(&wire);
                    }
                    Err(err) if err.status == sys::Status::IncompatibleStructVersion => {}
                    Err(err) => return Err(err),
                }
            }};
        }
        try_tier!(NV_GPU_VOLT_POLICIES_STATUS_V3, from_wire_v3);
        try_tier!(NV_GPU_VOLT_POLICIES_STATUS_V2, from_wire_v2);
        try_tier!(NV_GPU_VOLT_POLICIES_STATUS_V1, from_wire_v1);
        Err(volt_status_error(sys::Status::IncompatibleStructVersion))
    }
}

#[cfg(test)]
mod promoted_helper_tests {
    use super::*;

    #[test]
    fn volt_policies_info_fixture_mask_entries_and_payload() {
        use sys::gpu::power::{NV_GPU_VOLT_POLICIES_INFO_V1, NV_GPU_VOLT_POLICIES_INFO_V1_STAMP};
        let mut wire = NV_GPU_VOLT_POLICIES_INFO_V1 {
            mask: 0b101,
            selected_index: 2,
            ..Default::default()
        };
        wire.entries[0].type_code = 0;
        wire.entries[0].payload[0..4].copy_from_slice(&0x1122_3344u32.to_ne_bytes());
        wire.entries[2].type_code = 4;
        wire.entries[2].payload[0x48..0x4C].copy_from_slice(&0xAABB_CCDDu32.to_ne_bytes());
        wire.entries[2].payload[0x4C..0x50].copy_from_slice(&0x5566_7788u32.to_ne_bytes());
        let decoded = VoltPoliciesInfo::from_wire(&wire).unwrap();
        assert_eq!(decoded.stamp, NV_GPU_VOLT_POLICIES_INFO_V1_STAMP);
        assert_eq!(decoded.layout, "v1|4428");
        assert_eq!(decoded.mask, 0b101);
        assert_eq!(decoded.selected_index, 2);
        assert_eq!(decoded.entries.len(), 2);
        assert_eq!(decoded.entries[0].slot, 0);
        assert_eq!(decoded.entries[0].type_code, 0);
        assert_eq!(decoded.entries[0].payload_dwords()[0], 0x1122_3344);
        assert_eq!(decoded.entries[0].payload_dwords().len(), 33);
        assert_eq!(decoded.entries[1].slot, 2);
        assert_eq!(decoded.entries[1].type_code, 4);
        assert_eq!(decoded.entries[1].payload_dwords()[0x48 / 4], 0xAABB_CCDD);

        let mut bad = wire;
        bad.entries[0].type_code = 7;
        assert_eq!(
            VoltPoliciesInfo::from_wire(&bad).unwrap_err().status,
            sys::Status::InvalidArgument
        );
    }

    #[test]
    fn volt_policies_status_v1_fixture_items_and_selected() {
        use sys::gpu::power::{
            NV_GPU_VOLT_POLICIES_STATUS_V1, NV_GPU_VOLT_POLICIES_STATUS_V1_STAMP,
        };
        let mut wire = NV_GPU_VOLT_POLICIES_STATUS_V1::default();
        wire.header.version = NV_GPU_VOLT_POLICIES_STATUS_V1_STAMP;
        wire.header.mask = 0b101;
        // slot 0: type 0, value at entry+4 (payload offset 0).
        wire.entries[0].type_code = 0;
        wire.entries[0].payload[0..4].copy_from_slice(&0xDEAD_BEEFu32.to_ne_bytes());
        // slot 2: type 4 (raw 5), count=3 at payload 0, items at payload 4+8j / 8+8j.
        wire.entries[2].type_code = 4;
        wire.entries[2].payload[0] = 3;
        wire.entries[2].payload[4] = 5;
        wire.entries[2].payload[8..12].copy_from_slice(&10u32.to_ne_bytes());
        wire.entries[2].payload[12] = 0;
        wire.entries[2].payload[16..20].copy_from_slice(&42u32.to_ne_bytes());
        wire.entries[2].payload[20] = 7;
        wire.entries[2].payload[24..28].copy_from_slice(&99u32.to_ne_bytes());
        let decoded = VoltPoliciesStatus::from_wire_v1(&wire).unwrap();
        assert_eq!(decoded.stamp, 0x0001_1248);
        assert_eq!(decoded.layout, "v1|4680");
        assert_eq!(decoded.mask_seed, 0b101);
        assert_eq!(decoded.entries.len(), 2);
        assert_eq!(decoded.entries[1].count, Some(3));
        assert_eq!(decoded.entries[1].items.len(), 3);
        assert_eq!(decoded.entries[1].items[0].tag, 5);
        assert_eq!(decoded.entries[1].items[1].value_u32, 42);
        let selected0 = decoded.selected_fallback(0).unwrap();
        assert_eq!(selected0.type_code, 0);
        assert_eq!(selected0.value_u32, 0xDEAD_BEEF);
        let selected2 = decoded.selected_fallback(2).unwrap();
        assert_eq!(selected2.type_code, 4);
        assert_eq!(selected2.value_u32, 42);
        assert_eq!(
            decoded.selected_fallback(1).unwrap_err().status,
            sys::Status::NotSupported
        );
        assert_eq!(
            decoded.selected_fallback(32).unwrap_err().status,
            sys::Status::ArgumentExceedMaxSize
        );

        let mut bad_count = wire;
        bad_count.entries[2].payload[0] = 5;
        assert_eq!(
            VoltPoliciesStatus::from_wire_v1(&bad_count)
                .unwrap_err()
                .status,
            sys::Status::InsufficientBuffer
        );
    }

    #[test]
    fn volt_policies_status_v2_fixture_extra_headers_and_type12_selected() {
        use sys::gpu::power::{
            NV_GPU_VOLT_POLICIES_STATUS_V2, NV_GPU_VOLT_POLICIES_STATUS_V2_STAMP,
        };
        let mut wire = NV_GPU_VOLT_POLICIES_STATUS_V2::default();
        wire.header.version = NV_GPU_VOLT_POLICIES_STATUS_V2_STAMP;
        wire.header.mask = 1;
        wire.entries[0].type_code = 2;
        wire.entries[0].payload[0x8C..0x90].copy_from_slice(&0x1111_2222u32.to_ne_bytes());
        wire.entries[0].payload[0x90..0x94].copy_from_slice(&0x3333_4444u32.to_ne_bytes());
        // V1 entry+24 corresponds to payload offset 20 for down-converted V1/V2.
        wire.entries[0].payload[20..24].copy_from_slice(&0x0102_0304u32.to_ne_bytes());
        let decoded = VoltPoliciesStatus::from_wire_v2(&wire).unwrap();
        assert_eq!(decoded.layout, "v2|6984");
        assert_eq!(decoded.entries[0].a, Some(0x1111_2222));
        assert_eq!(decoded.entries[0].b, Some(0x3333_4444));
        let selected = decoded.selected_fallback(0).unwrap();
        assert_eq!(selected.type_code, 2);
        assert_eq!(selected.value_u32, 0x0102_0304);
    }

    #[test]
    fn volt_policies_status_v3_fixture_arrays_and_bounds() {
        use sys::gpu::power::{
            NV_GPU_VOLT_POLICIES_STATUS_V3, NV_GPU_VOLT_POLICIES_STATUS_V3_STAMP,
        };
        let mut wire = NV_GPU_VOLT_POLICIES_STATUS_V3::default();
        wire.header.version = NV_GPU_VOLT_POLICIES_STATUS_V3_STAMP;
        wire.header.mask = 0b11;
        // slot 0: type 5 (raw 7), count 2 at wire payload[0] (entry+12).
        wire.entries[0].type_code = 5;
        wire.entries[0].a = 0xAAAA_0001;
        wire.entries[0].b = 0xBBBB_0002;
        wire.entries[0].payload[0] = 2;
        // item 0: tag at wire payload[4] (entry+16), value at wire payload[8].
        wire.entries[0].payload[4] = 9;
        wire.entries[0].payload[8..12].copy_from_slice(&77u32.to_ne_bytes());
        // item 1 stride 72: tag at wire payload[76] (entry+88), value at [80].
        wire.entries[0].payload[76] = 10;
        wire.entries[0].payload[80..84].copy_from_slice(&88u32.to_ne_bytes());
        // slot 1: type 2; safe payload offset 28 = wire payload offset 20.
        wire.entries[1].type_code = 2;
        wire.entries[1].payload[20..24].copy_from_slice(&0xCAFE_BABEu32.to_ne_bytes());
        let decoded = VoltPoliciesStatus::from_wire_v3(&wire).unwrap();
        assert_eq!(decoded.layout, "v3|21064");
        assert_eq!(decoded.entries.len(), 2);
        assert_eq!(decoded.entries[0].a, Some(0xAAAA_0001));
        assert_eq!(decoded.entries[0].b, Some(0xBBBB_0002));
        assert_eq!(decoded.entries[0].count, Some(2));
        assert_eq!(decoded.entries[0].items.len(), 2);
        assert_eq!(decoded.entries[0].items[1].tag, 10);
        assert_eq!(decoded.entries[0].items[1].value_u32, 88);
        assert_eq!(
            decoded.selected_fallback(0).unwrap_err().status,
            sys::Status::NotSupported
        );
        let selected = decoded.selected_fallback(1).unwrap();
        assert_eq!(selected.value_u32, 0xCAFE_BABE);

        let mut bad5 = wire;
        bad5.entries[0].payload[0] = 9;
        assert_eq!(
            VoltPoliciesStatus::from_wire_v3(&bad5).unwrap_err().status,
            sys::Status::InsufficientBuffer
        );
        let mut bad4 = NV_GPU_VOLT_POLICIES_STATUS_V3::default();
        bad4.header.mask = 1;
        bad4.entries[0].type_code = 4;
        bad4.entries[0].payload[0] = 5;
        assert_eq!(
            VoltPoliciesStatus::from_wire_v3(&bad4).unwrap_err().status,
            sys::Status::InsufficientBuffer
        );
    }
}

#[cfg(test)]
mod power_monitor_fixed_layout_tests {
    use super::*;

    fn put_u32(buf: &mut [u8], off: usize, v: u32) {
        buf[off..off + 4].copy_from_slice(&v.to_le_bytes());
    }

    fn descriptor(table: &mut [u8], bit: usize, ctype: u32, rail: u32) {
        let base = bit * NV_GPU_POWER_MONITOR_DESCRIPTOR_STRIDE;
        put_u32(table, base, 0x1);
        put_u32(table, base + 0x04, 0xffff_fff0);
        put_u32(table, base + 0x08, 0x1234);
        put_u32(table, base + 0x0C, ctype);
        put_u32(table, base + 0x10, rail);
        put_u32(table, base + 0x14, 3_300_000);
        put_u32(table, base + 0x18, 4096);
        put_u32(table, base + 0x1C, 0x1800);
        put_u32(table, base + 0x20, 0xffff_ff06);
    }

    fn info_with_channels() -> PowerMonitorInfo {
        let mut descriptors = vec![
            0u8;
            NV_GPU_POWER_MONITOR_DESCRIPTOR_COUNT
                * NV_GPU_POWER_MONITOR_DESCRIPTOR_STRIDE
        ];
        descriptor(&mut descriptors, 0, 1, 223); // InputTotalBoard2
        descriptor(&mut descriptors, 2, 8, 247); // InputFbvdd
        descriptor(&mut descriptors, 9, 1, 245); // InputTotalBoard (declared total)
        descriptor(&mut descriptors, 19, 6, 1); // OutputNvvdd
        PowerMonitorInfo {
            channel_mask: (1 << 0) | (1 << 2) | (1 << 9) | (1 << 19),
            total_gpu_power_channel_mask: 1 << 9,
            total_gpu_channel_idx: Some(9),
            descriptors,
        }
    }

    fn status_for_bit(bit: u32, value_mw: u32) -> Vec<u8> {
        let mut buf = vec![0u8; 392];
        put_u32(&mut buf, 0, 0x0001_0188);
        put_u32(&mut buf, 4, (1u32 << bit) | 0x2b9);
        let off = power_monitor_status_v1_slot_offset(bit).unwrap();
        put_u32(&mut buf, off, value_mw);
        buf
    }

    #[test]
    fn fixed_descriptor_base_is_0x28_and_stride_0x3c() {
        let info = info_with_channels();
        let d0 = descriptor_for_bit(&info, 0).unwrap();
        assert_eq!(d0.byte_offset, 0x28);
        assert_eq!((d0.channel_type, d0.pwr_rail), (1, 223));
        assert_eq!(d0.pwr_device_mask, 1);
        assert_eq!(d0.pwr_offset_mw, -16);
        assert_eq!(d0.pwr_limit_mw, 0x1234);
        assert_eq!(d0.volt_fixed_uv, 3_300_000);
        assert_eq!(d0.pwr_corr_slope, 4096);
        assert_eq!(d0.curr_corr_slope, 0x1800);
        assert_eq!(d0.curr_corr_offset_ma, -250);
        let d9 = descriptor_for_bit(&info, 9).unwrap();
        assert_eq!(d9.byte_offset, 0x28 + 9 * 0x3C);
        assert_eq!((d9.channel_type, d9.pwr_rail), (1, 245));
        assert!(descriptor_for_bit(&info, 1).is_none());
    }

    #[test]
    fn per_bit_getstatus_slot_is_0x08_plus_12_bit() {
        assert_eq!(power_monitor_status_v1_slot_offset(0), Some(0x08));
        assert_eq!(power_monitor_status_v1_slot_offset(5), Some(0x44));
        assert_eq!(power_monitor_status_v1_slot_offset(9), Some(0x74));
        assert_eq!(power_monitor_status_v1_slot_offset(19), Some(0xEC));
        assert_eq!(power_monitor_status_v1_slot_offset(32), None);
    }

    #[test]
    fn fixed_decoder_reads_each_slot_and_only_total_contributes() {
        let info = info_with_channels();
        let per_bit = vec![
            (0u32, status_for_bit(0, 22_000)),
            (2, status_for_bit(2, 6_000)),
            (9, status_for_bit(9, 21_000)),
            (19, status_for_bit(19, 5_000)),
        ];
        let rails = decode_power_rails_fixed(&info, &per_bit);
        assert_eq!(rails.len(), 4);
        let by_bit = |bit: u32| rails.iter().find(|r| r.channel_bit == bit).unwrap();
        assert_eq!(by_bit(0).pwr_mw, 22_000);
        assert_eq!(by_bit(2).pwr_mw, 6_000);
        assert_eq!(by_bit(9).pwr_mw, 21_000);
        assert_eq!(by_bit(19).pwr_mw, 5_000);
        assert_eq!(by_bit(9).primary_offset, Some(0x74));
        assert!(by_bit(9).is_total_channel);
        assert!(by_bit(9).contributes_to_total());
        for bit in [0, 2, 19] {
            assert!(!by_bit(bit).is_total_channel);
            assert!(!by_bit(bit).contributes_to_total());
        }
        let sum: u32 = rails
            .iter()
            .filter(|r| r.contributes_to_total())
            .map(|r| r.pwr_mw)
            .sum();
        assert_eq!(sum, 21_000);
        assert_eq!(by_bit(0).confidence, Confidence::Measured);
    }

    #[test]
    fn fixed_decoder_marks_failed_getstatus_unavailable() {
        let info = info_with_channels();
        let per_bit = vec![(0u32, Vec::new()), (9, status_for_bit(9, 21_000))];
        let rails = decode_power_rails_fixed(&info, &per_bit);
        let b0 = rails.iter().find(|r| r.channel_bit == 0).unwrap();
        assert_eq!(b0.confidence, Confidence::Unavailable);
        assert_eq!(b0.pwr_mw, 0);
        assert!(b0.raw_offsets.is_empty());
        assert!(!b0.contributes_to_total());
    }

    #[test]
    fn power_monitor_from_raw_uses_fixed_descriptor_and_slot() {
        let info = info_with_channels();
        let mut status = vec![0u8; 392];
        put_u32(&mut status, 0x08, 22_000);
        put_u32(&mut status, 0x20, 6_000);
        put_u32(&mut status, 0x74, 21_000);
        put_u32(&mut status, 0xEC, 5_000);
        let channels = power_monitor_from_raw(&info, Some(&status));
        assert_eq!(channels.len(), 4);
        let total = channels.iter().find(|c| c.pwr_rail == 245).unwrap();
        assert_eq!(total.byte_offset, 0x28 + 9 * 0x3C);
        assert_eq!(total.raw_status.unwrap().pwr_avg, 21_000);
        assert_eq!(total.curr_corr_slope, 0x1800);
        assert_eq!(total.curr_corr_offset_ma, -250);
        let fbvdd = channels.iter().find(|c| c.pwr_rail == 247).unwrap();
        assert_eq!(fbvdd.raw_status.unwrap().pwr_avg, 6_000);
    }

    #[test]
    fn v1_status_never_reports_header_total_and_sentinels_are_refused() {
        let mut status = vec![0u8; 392];
        put_u32(&mut status, 0x08, 22_000);
        for stamp in [
            NV_GPU_POWER_MONITOR_STATUS_V1_STAMP,
            0x1059C,
            0x10F20,
            0x124D8,
        ] {
            assert_eq!(
                power_monitor_status_total_mw(stamp, &status),
                None,
                "version-1 stamp {stamp:#x} must not report +8 as a full-GPU total"
            );
        }
        assert_eq!(
            power_monitor_status_total_mw(0x418A8, &status),
            Some(22_000)
        );
        assert_eq!(
            power_monitor_status_total_mw(0x52370, &status),
            Some(22_000)
        );
        put_u32(&mut status, 0x08, 5_001_000);
        assert_eq!(power_monitor_status_total_mw(0x418A8, &status), None);
        put_u32(&mut status, 0x08, 0);
        assert_eq!(power_monitor_status_total_mw(0x418A8, &status), None);
    }

    #[test]
    fn power_monitor_from_raw_none_keeps_descriptors_without_live_status() {
        let info = info_with_channels();
        let channels = power_monitor_from_raw(&info, None);
        assert_eq!(channels.len(), 4);
        assert!(channels.iter().all(|c| c.raw_status.is_none()));
        assert!(channels.iter().any(|c| c.pwr_rail == 245));
    }
}
