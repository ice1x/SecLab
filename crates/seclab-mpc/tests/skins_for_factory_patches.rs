//! Every factory patch exports a usable MPC touch UI: at most 32 tabs, every host parameter on
//! exactly one control and one Q-Link, every handle in range (the checks the SDK's validate.py
//! runs, here over all of `examples/`).

use std::collections::HashSet;
use std::path::Path;

use seclab_mpc::params::ParamTable;
use seclab_mpc::skins::{self, MAX_PAGES, SKINS_DIR};
use seclab_nodes::Registry;

#[test]
fn every_factory_patch_gets_a_complete_in_range_touch_ui() {
    let registry = Registry::with_builtins();
    let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    let out = std::env::temp_dir().join(format!("seclab-mpc-factory-skins-{}", std::process::id()));
    let mut checked = 0;
    for entry in std::fs::read_dir(examples).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|e| e != "ron") {
            continue;
        }
        let Ok(doc) = seclab_project::open_ron(&std::fs::read_to_string(&path).unwrap()) else {
            continue;
        };
        let table = ParamTable::for_doc(&doc, &registry);
        let folder = out.join(path.file_stem().unwrap());
        let tabs = skins::write(&folder, &doc, &table, "1.0.0").unwrap();
        assert!(tabs <= MAX_PAGES, "{}", path.display());

        let read = |f: &str| -> serde_json::Value {
            serde_json::from_str(&std::fs::read_to_string(folder.join(SKINS_DIR).join(f)).unwrap())
                .unwrap()
        };
        let tui = read("TUI.json");
        let mut on_screen = HashSet::new();
        for tab in tui["pageData"]["tabs"].as_array().unwrap() {
            for c in tab["componentDefinition"]["componentsData"]
                .as_array()
                .unwrap()
            {
                let handle = c["handle remapping"]["map"][0]["value"].as_str().unwrap();
                let index: usize = handle.strip_prefix("Parameter ").unwrap().parse().unwrap();
                assert!(index < table.len(), "{}: {handle}", path.display());
                assert!(
                    on_screen.insert(index),
                    "{}: {handle} twice",
                    path.display()
                );
            }
        }
        assert_eq!(on_screen.len(), table.len(), "{}", path.display());

        let qlinks = read("Q-Links.json");
        let mut on_knobs = HashSet::new();
        for tab in qlinks["Screen Mode Q-Links"]["map"].as_array().unwrap() {
            for v in tab["Q-Links"].as_object().unwrap().values() {
                let v = v.as_i64().unwrap();
                if v >= 0 {
                    assert!((v as usize) < table.len());
                    assert!(
                        on_knobs.insert(v),
                        "{}: Q-Link value {v} twice",
                        path.display()
                    );
                }
            }
        }
        assert_eq!(on_knobs.len(), table.len(), "{}", path.display());
        checked += 1;
    }
    let _ = std::fs::remove_dir_all(&out);
    assert!(checked > 20, "the factory patches were checked ({checked})");
}
