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
//! * [`folder`] — the plugin folder: identity from `plugin.json`, patch from `Content/`.
//! * [`knobfx`] — an effect's six knobs on the MPC Sample (`plugin.json` `knobs` / `shiftKnobs`).
//! * [`skins`] — the touch-screen UI (`Plugin Skins/`) laid out from the patch's Panel.
//!
//! The MPC has no plugin windows; the touch-screen UI comes from JSON skins in the plugin
//! folder ([`skins`]).

pub mod abi;
pub mod denormal;
pub mod folder;
pub mod knobfx;
pub mod params;
pub mod skins;
pub mod synth;
pub mod vst;

use seclab_nodes::Registry;

use crate::abi::{AEffect, HostCallback};
use crate::synth::Info;

/// The identity the library reports when it runs outside a plugin folder (or its
/// `plugin.json` is unreadable).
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
/// Reads the identity and patch from the plugin folder (see [`folder`]); a patch that does not
/// compile falls back to the built-in one. Returns null only for a VST 1 host.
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
        let folder = folder::locate();
        let loaded = folder::load(folder.as_deref(), &registry, default_info());
        for problem in &loaded.problems {
            report(problem);
        }
        let info = loaded.info.clone();
        vst::create_effect(loaded.doc, loaded.info)
            .or_else(|err| {
                report(&format!(
                    "the patch does not compile ({err}); using the built-in one"
                ));
                vst::create_effect(seclab_engine::default_patch(&registry), info)
            })
            .unwrap_or(std::ptr::null_mut())
    })
    .unwrap_or(std::ptr::null_mut())
}

/// Logs a load problem to stderr (UI thread only; never fails).
fn report(message: &str) {
    use std::io::Write;
    let _ = writeln!(std::io::stderr(), "SecLab: {message}");
}
