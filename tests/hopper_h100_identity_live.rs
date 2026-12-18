//! Live read-only Hopper (H100/H200) identity probe — SAFE read-only calls
//! only; never touches the counter MEASURE path (`0xFB8F61EC` / RM
//! `0x20809018`) or any write API.
//!
//! Run only with explicit user approval:
//!   cargo test -p nvapi --test hopper_h100_identity_live -- --nocapture --ignored
//!
//! Captures the first-live facts needed to validate the static GH100 model:
//! raw `NvAPI_GPU_GetArchInfo` (versioned V1 struct), high-level architecture
//! display, Short/Full name, RAM bus width/type, foundry, bus info, direct
//! one-call safe frequencies (`0x527FC458`, RM `0x20809006`) for GPC/MEM, and
//! NVML architecture/memory-clock cross-check.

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
            match nvml.device_by_index(idx as u32) {
                Ok(dev) => {
                    println!("  NVML architecture = {:?}", dev.architecture());
                    println!("  NVML clocks.mem    = {:?}", dev.clock_info(Clock::Memory));
                    println!(
                        "  NVML clocks.graphics = {:?}",
                        dev.clock_info(Clock::Graphics)
                    );
                }
                Err(err) => println!("  NVML device_by_index({idx}) ERR {err}"),
            }
        }
    }
}
