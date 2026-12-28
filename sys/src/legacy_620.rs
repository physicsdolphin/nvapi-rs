//! Four legacy `NvAPI_Unnamed_*` QI exports present on the x86_64 Linux
//! `620.70.10` shim but absent from the `620.73.04` 592-row audit matrix.
//!
//! The local `620.70.10` QI table resolves 596 IDs = 592 matrix rows + these
//! four legacy entries (`0x49D79D13`, `0x5F46AFE7`, `0x6D15CC29`,
//! `0x9D95ACBF`). They are kept separate from the `620.73.04` matrix and from
//! [`crate::unwrapped::UNWRAPPED_APIS`] (400 entries); only the
//! `linux-620.70.10` / `linux-580.173.02` doctor baselines expect them.
//!
//! The handlers all use the standard two-argument device convention
//! `(hPhysicalGpu, pParams)`; local x86_64 handler addresses and stamps were
//! verified with disassembly of `/usr/lib/x86_64-linux-gnu/libnvidia-api.so.1`
//! on `620.70.10`. Payload layouts are not modeled here: the wrappers take an
//! opaque pointer and are raw ABI entry points only.
//!
//! Safety notes:
//! * `0x49D79D13` looks like an action/write call even though it only writes
//!   `out+0x90 = 0` before issuing RM command `0x2080E0AB`. Do not probe it
//!   blindly.
//! * `0x5F46AFE7` is read-shaped (output mask at `+0x90`, type at `+0x8C`,
//!   32 slots × stride `0x1154`, slot fields `+0x5DC/+0x5E0/+0x5E2/+0x5E4/
//!   +0x6E8/+0x6EC/+0x6F0`), but the buffer extent vs stamp size is not
//!   validated and it has not been live-probed.
//! * `0x6D15CC29` / `0x9D95ACBF` write a zero mask at `+0x90` and statically
//!   scan zero slots (strides `0x114C` / `0x474C`, fields up to `+0x634` in
//!   the latter); their zero-mask semantics are unresolved. Do not probe them
//!   blindly.

use crate::handles::NvPhysicalGpuHandle;
use crate::status::NvAPI_Status;
use std::os::raw::c_void;

/// QI ID `0x49D79D13` (legacy `NvAPI_Unnamed_49D79D13`).
pub const NVAPI_LEGACY_49D79D13_ID: u32 = 0x49d79d13;
/// Stamp accepted by `0x49D79D13` on Linux 620.70.10.
pub const NV_LEGACY_49D79D13_STAMP: u32 = 0x32e54;
/// RM command issued by `0x49D79D13` (`NV_ESC_RM_CONTROL` id).
pub const NV_LEGACY_49D79D13_RM_CMD: u32 = 0x2080e0ab;

/// QI ID `0x5F46AFE7` (legacy `NvAPI_Unnamed_5F46AFE7`).
pub const NVAPI_LEGACY_5F46AFE7_ID: u32 = 0x5f46afe7;
/// Stamp accepted by `0x5F46AFE7` on Linux 620.70.10.
pub const NV_LEGACY_5F46AFE7_STAMP: u32 = 0x33014;
/// RM command issued by `0x5F46AFE7` (`NV_ESC_RM_CONTROL` id).
pub const NV_LEGACY_5F46AFE7_RM_CMD: u32 = 0x2080a03d;

/// QI ID `0x6D15CC29` (legacy `NvAPI_Unnamed_6D15CC29`).
pub const NVAPI_LEGACY_6D15CC29_ID: u32 = 0x6d15cc29;
/// Stamp accepted by `0x6D15CC29` on Linux 620.70.10.
pub const NV_LEGACY_6D15CC29_STAMP: u32 = 0x32e54;
/// RM command issued by `0x6D15CC29` (`NV_ESC_RM_CONTROL` id).
pub const NV_LEGACY_6D15CC29_RM_CMD: u32 = 0x2080a03f;

/// QI ID `0x9D95ACBF` (legacy `NvAPI_Unnamed_9D95ACBF`).
pub const NVAPI_LEGACY_9D95ACBF_ID: u32 = 0x9d95acbf;
/// Stamp accepted by `0x9D95ACBF` on Linux 620.70.10.
pub const NV_LEGACY_9D95ACBF_STAMP: u32 = 0x9ee54;
/// RM command issued by `0x9D95ACBF` (`NV_ESC_RM_CONTROL` id).
pub const NV_LEGACY_9D95ACBF_RM_CMD: u32 = 0x2080a03e;

/// Metadata for one legacy 620.70.10-only QI export.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct Legacy620Api {
    /// Stable registry name (matches [`crate::nvid::Api`]).
    pub name: &'static str,
    /// QI ID.
    pub id: u32,
    /// Matching [`crate::nvid::Api`] variant.
    pub api: crate::nvid::Api,
    /// Handler virtual address in the local x86_64 Linux 620.70.10 shim.
    pub handler_va: u32,
    /// Caller struct version/size stamp accepted by the handler.
    pub stamp: u32,
    /// RM control command issued by the handler.
    pub rm_cmd: u32,
    /// Safety/probe guidance.
    pub note: &'static str,
}

/// Complete inventory of the four legacy 620.70.10-only exports.
pub const LEGACY_620_APIS: [Legacy620Api; 4] = [
    Legacy620Api {
        name: "NvAPI_Unnamed_49D79D13",
        id: NVAPI_LEGACY_49D79D13_ID,
        api: crate::nvid::Api::NvAPI_Unnamed_49D79D13,
        handler_va: 0x84420,
        stamp: NV_LEGACY_49D79D13_STAMP,
        rm_cmd: NV_LEGACY_49D79D13_RM_CMD,
        note: "action/write-shaped (writes out+0x90=0 then issues RM command); do not probe blindly",
    },
    Legacy620Api {
        name: "NvAPI_Unnamed_5F46AFE7",
        id: NVAPI_LEGACY_5F46AFE7_ID,
        api: crate::nvid::Api::NvAPI_Unnamed_5F46AFE7,
        handler_va: 0x83d60,
        stamp: NV_LEGACY_5F46AFE7_STAMP,
        rm_cmd: NV_LEGACY_5F46AFE7_RM_CMD,
        note: "read-shaped output (type +0x8C, mask +0x90, 32 slots stride 0x1154); buffer extent/probe unverified",
    },
    Legacy620Api {
        name: "NvAPI_Unnamed_6D15CC29",
        id: NVAPI_LEGACY_6D15CC29_ID,
        api: crate::nvid::Api::NvAPI_Unnamed_6D15CC29,
        handler_va: 0x84240,
        stamp: NV_LEGACY_6D15CC29_STAMP,
        rm_cmd: NV_LEGACY_6D15CC29_RM_CMD,
        note: "zero-mask output scan (stride 0x114C); zero-mask semantics unresolved, probe not verified",
    },
    Legacy620Api {
        name: "NvAPI_Unnamed_9D95ACBF",
        id: NVAPI_LEGACY_9D95ACBF_ID,
        api: crate::nvid::Api::NvAPI_Unnamed_9D95ACBF,
        handler_va: 0x84020,
        stamp: NV_LEGACY_9D95ACBF_STAMP,
        rm_cmd: NV_LEGACY_9D95ACBF_RM_CMD,
        note: "zero-mask output scan (stride 0x474C, fields through +0x634); zero-mask semantics unresolved, probe not verified",
    },
];

/// Resolve a raw QI function pointer for one of [`LEGACY_620_APIS`].
///
/// Performs only `nvapi_QueryInterface` resolution; callers must validate the
/// versioned out-struct and safety of the entry before calling the pointer.
/// The `api` is not checked against [`LEGACY_620_APIS`] (QI works for any
/// registered ID) — debug builds assert membership so a stray ID fails fast
/// instead of silently probing an unrelated handler.
pub fn query_legacy_620_api(api: crate::nvid::Api) -> crate::Result<*mut c_void> {
    debug_assert!(
        LEGACY_620_APIS.iter().any(|e| e.api == api),
        "query_legacy_620_api called with a non-legacy API"
    );
    crate::nvapi::nvapi_QueryInterface(api.id())
}

nvapi! {
    pub type GPU_Unnamed_49D79D13Fn = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, pParams: *mut c_void) -> NvAPI_Status;

    /// Legacy 620.70.10-only raw wrapper for `NvAPI_Unnamed_49D79D13`
    /// (ID `0x49D79D13`). Handler VA `0x84420`, stamp `0x32E54`, RM command
    /// `0x2080E0AB`. Action/write-shaped: do not call for discovery.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGPU` is valid, `pParams` points to a correctly sized/versioned
    /// buffer, and invoking this action is intended and authorized.
    pub unsafe fn NvAPI_Unnamed_49D79D13;
}

nvapi! {
    pub type GPU_Unnamed_5F46AFE7Fn = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, pParams: *mut c_void) -> NvAPI_Status;

    /// Legacy 620.70.10-only raw wrapper for `NvAPI_Unnamed_5F46AFE7`
    /// (ID `0x5F46AFE7`). Handler VA `0x83D60`, stamp `0x33014`, RM command
    /// `0x2080A03D`. Read-shaped output: type at `+0x8C`, mask at `+0x90`,
    /// 32 slots × stride `0x1154` with fields `+0x5DC/+0x5E0/+0x5E2/+0x5E4/
    /// +0x6E8/+0x6EC/+0x6F0`; buffer extent vs stamp size unverified.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGPU` is valid, `pParams` points to a correctly sized/versioned
    /// zero-initialized buffer, and the handler accepts the supplied stamp.
    pub unsafe fn NvAPI_Unnamed_5F46AFE7;
}

nvapi! {
    pub type GPU_Unnamed_6D15CC29Fn = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, pParams: *mut c_void) -> NvAPI_Status;

    /// Legacy 620.70.10-only raw wrapper for `NvAPI_Unnamed_6D15CC29`
    /// (ID `0x6D15CC29`). Handler VA `0x84240`, stamp `0x32E54`, RM command
    /// `0x2080A03F`. Writes a zero mask at `+0x90`, then scans 32 slots ×
    /// stride `0x114C`; zero-mask semantics unresolved.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGPU` is valid, `pParams` points to a correctly sized/versioned
    /// zero-initialized buffer, and the handler accepts the supplied stamp.
    pub unsafe fn NvAPI_Unnamed_6D15CC29;
}

nvapi! {
    pub type GPU_Unnamed_9D95ACBFFn = extern "C" fn(hPhysicalGPU: NvPhysicalGpuHandle, pParams: *mut c_void) -> NvAPI_Status;

    /// Legacy 620.70.10-only raw wrapper for `NvAPI_Unnamed_9D95ACBF`
    /// (ID `0x9D95ACBF`). Handler VA `0x84020`, stamp `0x9EE54`, RM command
    /// `0x2080A03E`. Writes a zero mask at `+0x90`, then scans 32 slots ×
    /// stride `0x474C` (fields through `+0x634`); zero-mask semantics
    /// unresolved.
    ///
    /// Raw NVAPI ABI entry point: caller must ensure NVAPI is initialized,
    /// `hPhysicalGPU` is valid, `pParams` points to a correctly sized/versioned
    /// zero-initialized buffer, and the handler accepts the supplied stamp.
    pub unsafe fn NvAPI_Unnamed_9D95ACBF;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_620_inventory_matches_registered_ids_and_sorted_order() {
        assert_eq!(LEGACY_620_APIS.len(), 4);
        let mut ids: Vec<u32> = LEGACY_620_APIS.iter().map(|e| e.id).collect();
        ids.sort_unstable();
        let expected = [
            NVAPI_LEGACY_49D79D13_ID,
            NVAPI_LEGACY_5F46AFE7_ID,
            NVAPI_LEGACY_6D15CC29_ID,
            NVAPI_LEGACY_9D95ACBF_ID,
        ];
        assert_eq!(ids, expected);
        for entry in &LEGACY_620_APIS {
            assert_eq!(entry.api.id(), entry.id, "{}", entry.name);
            assert_eq!(
                crate::nvid::Api::from_id(entry.id).unwrap(),
                entry.api,
                "{}",
                entry.name
            );
            assert_eq!(format!("NvAPI_Unnamed_{:08X}", entry.id), entry.name);
            assert_ne!(entry.stamp, 0);
            assert_ne!(entry.rm_cmd, 0);
            assert!(!entry.note.is_empty());
        }
    }

    #[cfg(debug_assertions)]
    #[test]
    #[should_panic(expected = "non-legacy API")]
    fn query_legacy_620_api_rejects_non_legacy_member_in_debug_builds() {
        let non_legacy = crate::nvid::Api::from_id(0x0150_E828).expect("NvAPI_Initialize");
        assert!(!LEGACY_620_APIS.iter().any(|e| e.api == non_legacy));
        let _ = query_legacy_620_api(non_legacy);
    }
}
