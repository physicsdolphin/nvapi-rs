//! Live read-only Hopper (H100/H200) identity probe — SAFE read-only calls
//! only; never touches the counter MEASURE path (`0xFB8F61EC` / RM
//! `0x20809018`) or any write API.
//!
//! Run only with explicit user approval:
//!   cargo test -p nvapi --test hopper_h100_identity_live -- --nocapture --ignored
//!
//! The public-getter identity portion was already confirmed live on H200 SXM
//! (10de:2335, driver 580.173.02) by `nvoc/core/tests/hopper_h200_identity_live.rs`:
//! raw GetArchInfo id 0x180 / implementation 0 / revision 0xA1 (161), short
//! name GH100GL-A, VBIOS 96.00.cf.00.02, RamBusWidth 6016. This richer probe
//! still adds the direct one-call frequencies (`0x527FC458`, RM `0x20809006`)
//! for GPC/MEM plus NVML architecture/memory-clock cross-check, and remains
//! gated on explicit approval.

use nvapi::hi::Gpu;
use nvapi::sys::gpu::{NV_GPU_ARCH_INFO_V1, NvAPI_GPU_GetArchInfo};
use nvml_wrapper::Nvml;
use nvml_wrapper::enum_wrappers::device::Clock;

#[test]
#[ignore = "live read-only H100 identity probe; run only with explicit approval (no counter MEASURE)"]
fn hopper_h100_identity_live() {
    nvapi::initialize().expect("NVAPI init");
    let gpus = Gpu::enumerate().expect("enumerate NVAPI GPUs");
    let nvml = Nvml::init().ok();
    for (idx, hi) in gpus.iter().enumerate() {
        let gpu = hi.inner();
        let h = *gpu.handle();
        println!("== GPU {idx} ==");
        println!("  short_name = {:?}", gpu.short_name());
        println!("  full_name  = {:?}", gpu.full_name());
        println!("  uuid       = {:?}", gpu.uuid());
        println!("  bus_info   = {:?}", gpu.bus_info());
        println!("  ram_type   = {:?}", gpu.ram_type());
        println!("  ram_maker  = {:?}", gpu.ram_maker());
        println!("  bus_width  = {:?}", gpu.ram_bus_width());
        println!("  foundry    = {:?}", gpu.foundry());
        println!(
            "  arch       = {:?}",
            gpu.architecture().map(|a| a.to_string())
        );
        let mut arch = NV_GPU_ARCH_INFO_V1::default();
        // SAFETY: `h` is a live physical-GPU handle from enumeration and
        // `arch` is a properly initialized versioned V1 struct matching the
        // API contract; the call is a read-only Getter.
        let rc = unsafe { NvAPI_GPU_GetArchInfo(h, std::ptr::from_mut(&mut arch).cast()) };
        println!(
            "  GetArchInfo rc={rc} version={:#x} raw={arch:?}",
            arch.version.data
        );
        // Direct one-call measure (0x527FC458 / RM 0x20809006): SAFE path;
        // never call the counter-based clk_domain_freq/_detail/batch here.
        for (label, bit) in [("GPC(0)", 0u32), ("XBAR(1)", 1), ("MEM(4)", 4)] {
            match hi.clk_domain_freq_direct(bit) {
                Ok(Some(v)) => println!(
                    "  direct {label}: freq_khz={} divisor={} (decoded {:.3} MHz)",
                    v.freq_khz,
                    v.mem_scale_divisor,
                    f64::from(v.freq_khz) / 1000.0
                ),
                Ok(None) => println!("  direct {label}: None (refused/unmeasurable)"),
                Err(err) => println!("  direct {label}: ERR {err}"),
            }
        }
        if let Some(nvml) = nvml.as_ref() {
            // Never assume NVAPI and NVML enumerate in the same order on a
            // multi-GPU host: pair by PCI bus/device first, then UUID. Print
            // every NVML row so the pairing is auditable in the live log.
            let nvapi_uuid = gpu.uuid().ok();
            let nvapi_bus = gpu.bus_info().ok().map(|bus| (bus.id, bus.slot_id));
            let count = nvml.device_count().unwrap_or(0);
            let mut rows: Vec<(u32, Option<String>, Option<(u32, u32, u32)>)> = Vec::new();
            for index in 0..count {
                match nvml.device_by_index(index) {
                    Ok(dev) => {
                        let pci = dev
                            .pci_info()
                            .ok()
                            .map(|pci| (pci.domain, pci.bus, pci.device));
                        let uuid = dev.uuid().ok();
                        println!(
                            "  NVML[{index}] pci={:?} uuid={:?}",
                            pci.map(|(d, b, dev)| format!("{d:04x}:{b:02x}:{dev:02x}.0")),
                            uuid
                        );
                        rows.push((index, uuid, pci));
                    }
                    Err(err) => println!("  NVML[{index}] ERR {err}"),
                }
            }

            let mut matched: Option<u32> = None;
            if let Some((bus, device)) = nvapi_bus {
                let hits: Vec<u32> = rows
                    .iter()
                    .filter(|(_, _, pci)| pci.is_some_and(|(_, b, d)| b == bus && d == device))
                    .map(|(index, _, _)| *index)
                    .collect();
                if let [index] = hits.as_slice() {
                    matched = Some(*index);
                    if *index != idx as u32 {
                        println!(
                            "  NVAPI/NVML index order differs: NVAPI {idx} paired with NVML {index} via PCI bus={bus} device={device}"
                        );
                    }
                } else if hits.len() > 1 {
                    println!(
                        "  NVML PCI match ambiguous for bus={bus} device={device}: indices {hits:?}"
                    );
                }
            }
            if matched.is_none() {
                if let Some(uuid) = nvapi_uuid.as_deref() {
                    let hits: Vec<u32> = rows
                        .iter()
                        .filter(|(_, nvml_uuid, _)| {
                            nvml_uuid
                                .as_deref()
                                .is_some_and(|candidate| candidate.eq_ignore_ascii_case(uuid))
                        })
                        .map(|(index, _, _)| *index)
                        .collect();
                    if let [index] = hits.as_slice() {
                        matched = Some(*index);
                        println!("  NVAPI {idx} paired with NVML {index} via UUID {uuid}");
                    } else if hits.len() > 1 {
                        println!("  NVML UUID match ambiguous for {uuid}: indices {hits:?}");
                    }
                }
            }

            match matched {
                Some(index) => match nvml.device_by_index(index) {
                    Ok(dev) => {
                        println!("  NVML paired index = {index}");
                        println!("  NVML architecture = {:?}", dev.architecture());
                        println!("  NVML clocks.mem    = {:?}", dev.clock_info(Clock::Memory));
                        println!(
                            "  NVML clocks.graphics = {:?}",
                            dev.clock_info(Clock::Graphics)
                        );
                    }
                    Err(err) => println!("  NVML device_by_index({index}) ERR {err}"),
                },
                None => println!(
                    "  NVML pairing FAILED for NVAPI {idx} (bus={nvapi_bus:?}, uuid={nvapi_uuid:?}); refusing index-order guess"
                ),
            }
        }
    }
}
