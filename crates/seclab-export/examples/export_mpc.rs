//! "Export for MPC" from the command line — what the editor's Export dialog runs:
//! a patch file + a name → `<dest>/VST2 Plugins/ice1x - VST - <Name>/`, built from the two
//! template libraries (`seclab-mpc-arm32.so`, `seclab-mpc-arm64.so`) in `<templates dir>`.
//! Used by the CI validation (`crates/seclab-mpc/validate.sh`).
//!
//! Usage: `cargo run -p seclab-export --example export_mpc -- <patch.ron> <name> <templates dir> <dest>`

use std::path::PathBuf;

use seclab_export::{export_mpc, MpcTemplates, PluginIdentity};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [patch, name, templates, dest] = args.as_slice() else {
        return Err("usage: export_mpc <patch.ron> <name> <templates dir> <dest>".into());
    };
    let identity = PluginIdentity::for_name(name)?;
    let ron = std::fs::read_to_string(patch)?;
    let out = export_mpc(
        &identity,
        &ron,
        &MpcTemplates::in_dir(&PathBuf::from(templates)),
        &PathBuf::from(dest),
    )?;
    println!(
        "{} (uid {}, {}, {} controls on {} tab(s))",
        out.folder.display(),
        out.uid,
        if out.is_effect {
            "effect"
        } else {
            "instrument"
        },
        out.params,
        out.tabs
    );
    Ok(())
}
