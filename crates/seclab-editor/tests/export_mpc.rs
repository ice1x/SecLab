//! End-to-end "Export for MPC" journey (000276): a user opens a factory patch in the editor,
//! picks "Akai MPC" in the Export dialog, names it, points it at a drive and exports — and the
//! drive gets a plugin folder the MPC library reads back with exactly that name, id and patch.
//!
//! Runs the real `seclab_export::export_mpc` (through the dialog's default MPC exporter) against
//! stand-in template libraries in a temp folder, driven through the same `EditorApp` API the
//! toolbar button and dialog use.
#![cfg(feature = "export")]

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use seclab_editor::export_panel::Target;
use seclab_editor::EditorApp;
use seclab_export::mpc::{TEMPLATE_ARM32, TEMPLATE_ARM64};

struct Root(PathBuf);
impl Drop for Root {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn root(tag: &str) -> Root {
    let dir = std::env::temp_dir().join(format!("seclab-e2e-mpc-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("templates")).unwrap();
    std::fs::write(dir.join("templates").join(TEMPLATE_ARM32), b"arm32").unwrap();
    std::fs::write(dir.join("templates").join(TEMPLATE_ARM64), b"arm64").unwrap();
    Root(dir)
}

fn finish(app: &mut EditorApp) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while app.export_dialog().in_flight() && Instant::now() < deadline {
        app.export_dialog_mut().poll();
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(!app.export_dialog().in_flight(), "export did not finish");
}

fn factory_patch(name: &str) -> seclab_project::ProjectDoc {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples")
        .join(name);
    seclab_project::open_path(&path).unwrap()
}

#[test]
fn exporting_a_factory_patch_for_the_mpc_writes_a_folder_the_mpc_library_loads() {
    let r = root("inst");
    let drive = r.0.join("MPC drive");
    let mut app = EditorApp::new();
    app.load_doc(&factory_patch("juno60.ron"));

    let dialog = app.export_dialog_mut();
    dialog.open();
    dialog.set_target(Target::Mpc);
    dialog.set_name("My Juno");
    dialog.set_mpc_dest(&drive.display().to_string());
    dialog.set_mpc_templates(&r.0.join("templates").display().to_string());
    assert!(dialog.can_export());
    assert!(!dialog.replaces_existing());
    app.start_export();
    finish(&mut app);

    let out = app
        .export_dialog()
        .exported_mpc()
        .unwrap_or_else(|| panic!("export failed: {:?}", app.export_dialog().error()))
        .clone();
    assert_eq!(out.folder, drive.join("VST2 Plugins/ice1x - VST - My Juno"));
    assert!(!out.is_effect);
    // The folder carries the canvas patch exactly, and the MPC library reads its identity.
    let shipped = std::fs::read_to_string(out.folder.join("Content/patch.vbp")).unwrap();
    assert_eq!(
        seclab_project::open_ron(&shipped).unwrap(),
        app.patch().to_doc()
    );
    let loaded = seclab_mpc::folder::load(
        Some(&out.folder),
        &seclab_nodes::Registry::with_builtins(),
        seclab_mpc::default_info(),
    );
    assert!(loaded.problems.is_empty(), "{:?}", loaded.problems);
    assert_eq!(loaded.info.name, "My Juno");
    assert_eq!(
        loaded.info.unique_id,
        seclab_mpc::abi::fourcc(out.uid.as_bytes().try_into().unwrap())
    );
    assert!(out.folder.join("Plugin Skins/TUI.json").is_file());

    // The dialog now flags a re-export of the same name as a replacement.
    assert!(app.export_dialog().replaces_existing());
}

#[test]
fn without_the_templates_the_dialog_explains_and_nothing_is_written() {
    let r = root("missing");
    let drive = r.0.join("drive");
    let mut app = EditorApp::new();
    app.load_doc(&factory_patch("tb303.ron"));
    let dialog = app.export_dialog_mut();
    dialog.open();
    dialog.set_target(Target::Mpc);
    dialog.set_name("Acid");
    dialog.set_mpc_dest(&drive.display().to_string());
    dialog.set_mpc_templates(&r.0.join("not-here").display().to_string());
    app.start_export();
    finish(&mut app);
    let error = app.export_dialog().error().expect("the export failed");
    assert!(error.contains(TEMPLATE_ARM32), "{error}");
    assert!(
        !drive.join("VST2 Plugins").exists()
            || std::fs::read_dir(drive.join("VST2 Plugins"))
                .unwrap()
                .count()
                == 0
    );
}
