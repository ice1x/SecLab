//! `seclab-mpc` — SecLab patches as plugins for standalone Akai MPC hardware (Epic 17).
//!
//! The MPC (MPC OS 3.10.1+, *External Plugin Support* on) loads third-party plugins as Linux
//! shared libraries speaking the **VST 2.4 binary interface**, from a folder in `VST2 Plugins`
//! on a drive (see inMusic's MPC Plugin SDK). This crate is that library: a `cdylib` exporting
//! `VSTPluginMain` over the host-framework-free SecLab engine. It cross-compiles to both MPC CPU
//! families (32-bit ARMv7 and 64-bit AArch64) because the engine crates are pure Rust.
//!
//! * [`abi`] — the binary interface (struct layouts, opcodes), written from the SDK's
//!   clean-room description; no Steinberg code.
//! * [`params`] — patch parameters as `0..=1` host parameters, plus the saved state chunk.
//! * [`synth`] — the engine driver, split by host thread, with a background rebuild worker.
//! * [`vst`] — the entry point and callbacks.
//!
//! The MPC has no plugin windows; the touch-screen UI comes from JSON skins in the plugin
//! folder (000273).

pub mod abi;
pub mod denormal;
pub mod params;
pub mod synth;
pub mod vst;

use seclab_nodes::Registry;

use crate::abi::{AEffect, HostCallback};
use crate::synth::Info;

/// The identity the library reports until the plugin folder provides one (000269).
#[must_use]
pub fn default_info() -> Info {
    Info {
        name: "SecLab".into(),
        vendor: "ice1x".into(),
        unique_id: abi::fourcc(b"SLab"),
        version: synth::vst_version(env!("CARGO_PKG_VERSION")),
        is_effect: false,
    }
}

/// The VST2 entry point the MPC host calls after loading the library.
///
/// Returns null for a VST 1 host or when the patch does not compile.
///
/// # Safety
///
/// `host` must be a valid VST2 host callback (or `None`). The returned `AEffect` must be
/// released with `effClose`.
#[allow(non_snake_case)]
#[no_mangle]
pub unsafe extern "C" fn VSTPluginMain(host: Option<HostCallback>) -> *mut AEffect {
    std::panic::catch_unwind(|| {
        // SAFETY: forwarded from the caller.
        if !unsafe { vst::host_is_vst2(host) } {
            return std::ptr::null_mut();
        }
        let registry = Registry::with_builtins();
        let doc = seclab_engine::default_patch(&registry);
        vst::create_effect(doc, default_info()).unwrap_or(std::ptr::null_mut())
    })
    .unwrap_or(std::ptr::null_mut())
}
