//! Completes an MPC plugin folder from its own `plugin.json` and `Content/patch.vbp`, as
//! "Export for MPC" does: writes `Plugin Skins/` and `version.xml`, and for an effect adds the
//! MPC Sample Knob FX mapping (`knobs` / `shiftKnobs`) and a `shortName` to `plugin.json`.
//! Used by the CI validation (`crates/seclab-mpc/validate.sh`) and for hand-made folders.
//!
//! Usage: `cargo run -p seclab-mpc --example write_skins -- "<Mfr> - VST - <Name>"`

use std::path::PathBuf;

use seclab_mpc::folder::{Manifest, MANIFEST, PATCH};
use seclab_mpc::knobfx::{self, KnobFx};
use seclab_mpc::params::ParamTable;
use seclab_nodes::Registry;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let folder = PathBuf::from(
        std::env::args()
            .nth(1)
            .ok_or("usage: write_skins <plugin folder>")?,
    );
    let manifest_text = std::fs::read_to_string(folder.join(MANIFEST))?;
    let manifest = Manifest::parse(&manifest_text)?;
    let doc = seclab_project::open_ron(&std::fs::read_to_string(folder.join(PATCH))?)?;
    let table = ParamTable::for_doc(&doc, &Registry::with_builtins());
    let version = manifest.version.as_deref().unwrap_or("1.0.0");
    let tabs = seclab_mpc::skins::write(&folder, &doc, &table, version)?;
    println!(
        "wrote {tabs} tab(s), {} control(s) to {}",
        table.len(),
        folder.display()
    );
    if seclab_mpc::synth::is_effect(&doc) {
        let mut json: serde_json::Value = serde_json::from_str(&manifest_text)?;
        let object = json.as_object_mut().ok_or("plugin.json is not an object")?;
        object.insert(
            "shortName".into(),
            knobfx::short_plugin_name(&manifest.name).into(),
        );
        for (key, value) in KnobFx::for_table(&table).manifest_keys() {
            object.insert(key.into(), value);
        }
        std::fs::write(folder.join(MANIFEST), serde_json::to_string_pretty(&json)?)?;
        println!("added the Knob FX mapping to {MANIFEST}");
    }
    Ok(())
}
