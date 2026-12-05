//! Patches shared by the integration tests.

use seclab_core::PortId;
use seclab_nodes::Registry;
use seclab_project::ProjectDoc;

/// An effect patch: host audio → biquad (live parameter updates) → bitcrusher (rebuilt on a
/// change) → output. Also the effect the CI host-simulator run loads
/// (`tests/fixtures/crusher-fx.vbp`).
#[must_use]
pub fn crusher_fx() -> ProjectDoc {
    let registry = Registry::with_builtins();
    let mut g = seclab_core::Graph::new();
    let input = g.add_node(registry.graph_node("audio-in").unwrap());
    let filter = g.add_node(registry.graph_node("biquad").unwrap());
    let crush = g.add_node(registry.graph_node("bitcrusher").unwrap());
    let output = g.add_node(registry.graph_node("audio-out").unwrap());
    g.connect(input, PortId(0), filter, PortId(0)).unwrap();
    g.connect(filter, PortId(0), crush, PortId(0)).unwrap();
    g.connect(crush, PortId(0), output, PortId(0)).unwrap();
    let mut doc = ProjectDoc::from_graph(&g);
    let filter_id = doc
        .nodes
        .iter()
        .find(|n| n.node.kind == "biquad")
        .unwrap()
        .id;
    // Low-pass at 8 kHz so the effect is audible but keeps the signal.
    assert!(doc.set_node_values(filter_id, vec![0.0, 8_000.0, 0.707]));
    doc
}
