//! The effect patch the CI host-simulator run loads is generated from [`common::crusher_fx`];
//! this guard keeps the committed file in step. Regenerate with
//! `UPDATE_FIXTURES=1 cargo test -p seclab-mpc --test fixtures`.

mod common;

use std::path::Path;

#[test]
fn the_host_sim_effect_fixture_matches_its_builder() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/crusher-fx.vbp");
    let ron = seclab_project::to_ron(&common::crusher_fx()).unwrap();
    if std::env::var_os("UPDATE_FIXTURES").is_some() {
        std::fs::write(&path, &ron).unwrap();
    }
    let committed = std::fs::read_to_string(&path).expect("the fixture exists");
    assert_eq!(committed, ron, "regenerate with UPDATE_FIXTURES=1");
    let doc = seclab_project::open_ron(&committed).unwrap();
    assert!(seclab_mpc::synth::is_effect(&doc), "it is an effect patch");
}
