//! Writes `Plugin Skins/` and `version.xml` into an MPC plugin folder from its own
//! `plugin.json` and `Content/patch.vbp` — what "Export for MPC" does, for the CI validation
//! (`crates/seclab-mpc/validate.sh`) and for hand-made folders.
//!
//! Usage: `cargo run -p seclab-mpc --example write_skins -- "<Mfr> - VST - <Name>"`

use std::path::PathBuf;

use seclab_mpc::folder::{Manifest, MANIFEST, PATCH};
use seclab_mpc::params::ParamTable;
use seclab_nodes::Registry;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let folder = PathBuf::from(
        std::env::args()
            .nth(1)
            .ok_or("usage: write_skins <plugin folder>")?,
    );
    let manifest = Manifest::parse(&std::fs::read_to_string(folder.join(MANIFEST))?)?;
    let doc = seclab_project::open_ron(&std::fs::read_to_string(folder.join(PATCH))?)?;
    let table = ParamTable::for_doc(&doc, &Registry::with_builtins());
    let version = manifest.version.as_deref().unwrap_or("1.0.0");
    let tabs = seclab_mpc::skins::write(&folder, &doc, &table, version)?;
    println!(
        "wrote {tabs} tab(s), {} control(s) to {}",
        table.len(),
        folder.display()
    );
    Ok(())
}
