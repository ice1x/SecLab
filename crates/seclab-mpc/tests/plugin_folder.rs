//! The entry point reads its identity and patch from the plugin folder (000269), here pointed
//! at with `MPC_PLUGIN_FOLDER` (its own test binary, so the variable cannot leak into the
//! other ABI tests that expect the built-in identity).

use std::ffi::{c_void, CStr};
use std::path::{Path, PathBuf};
use std::ptr;

use seclab_mpc::abi::{self, category, op, AEffect, VstIntPtr};
use seclab_mpc::folder::{FOLDER_ENV, MANIFEST, PATCH};
use seclab_mpc::VSTPluginMain;

unsafe extern "C" fn host(
    _e: *mut AEffect,
    opcode: i32,
    _i: i32,
    _v: VstIntPtr,
    _p: *mut c_void,
    _o: f32,
) -> VstIntPtr {
    if opcode == abi::host_op::VERSION {
        2400
    } else {
        0
    }
}

fn text(effect: *mut AEffect, opcode: i32) -> String {
    let mut buf = [0u8; 128];
    // SAFETY: a live effect and a 128-byte buffer (more than any name opcode needs).
    unsafe { ((*effect).dispatcher.unwrap())(effect, opcode, 0, 0, buf.as_mut_ptr().cast(), 0.0) };
    CStr::from_bytes_until_nul(&buf)
        .unwrap()
        .to_str()
        .unwrap()
        .to_owned()
}

fn close(effect: *mut AEffect) {
    // SAFETY: a live effect, closed once.
    unsafe { ((*effect).dispatcher.unwrap())(effect, op::CLOSE, 0, 0, ptr::null_mut(), 0.0) };
}

#[test]
fn the_entry_point_reports_the_folder_identity_and_plays_its_patch() {
    let dir: PathBuf = std::env::temp_dir().join(format!(
        "seclab-mpc-folder-{}/Acme - VST - Bass One",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("Content")).unwrap();
    std::fs::write(
        dir.join(MANIFEST),
        r#"{"name":"Bass One","manufacturer":"Acme","version":"1.2.0","format":"vst2",
            "kind":"instrument","uid":"AcB1","numInputs":0,"numOutputs":2,
            "file32":"VST/bass-one-arm32.so","file64":"VST/bass-one-arm64.so"}"#,
    )
    .unwrap();
    let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    let ron = std::fs::read_to_string(examples.join("first_synth.ron")).unwrap();
    std::fs::write(dir.join(PATCH), &ron).unwrap();
    // SAFETY: set before any other thread of this test binary reads the environment.
    unsafe { std::env::set_var(FOLDER_ENV, &dir) };

    // SAFETY: a valid host callback.
    let effect = unsafe { VSTPluginMain(Some(host)) };
    assert!(!effect.is_null());
    // SAFETY: live until `close`.
    let e = unsafe { &*effect };
    assert_eq!(text(effect, op::GET_EFFECT_NAME), "Bass One");
    assert_eq!(text(effect, op::GET_VENDOR_STRING), "Acme");
    assert_eq!(e.unique_id, abi::fourcc(b"AcB1"));
    assert_eq!(e.version, 1200);
    // The parameters are the folder patch's, not the built-in Minitaur's.
    let registry = seclab_nodes::Registry::with_builtins();
    let doc = seclab_project::open_ron(&ron).unwrap();
    let expected = seclab_project::build_mappings(&doc, |k| {
        registry.get(k).map(|d| d.params()).unwrap_or_default()
    })
    .len();
    assert_eq!(e.num_params as usize, expected);
    // SAFETY: a live effect.
    let cat = unsafe {
        (e.dispatcher.unwrap())(effect, op::GET_PLUG_CATEGORY, 0, 0, ptr::null_mut(), 0.0)
    };
    assert_eq!(cat, category::SYNTH);
    close(effect);
    let _ = std::fs::remove_dir_all(dir.parent().unwrap());
}
