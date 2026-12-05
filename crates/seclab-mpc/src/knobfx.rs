//! MPC Sample **Knob FX**: the six parameters of an effect patch on the device's three knobs
//! (and the same three with SHIFT held), written into `plugin.json` as `knobs` / `shiftKnobs`
//! plus a `shortName` (SDK `docs/knob-fx.md`). On the MPC Sample these six are the effect's
//! whole UI — it has no plugin screen and ignores `Plugin Skins/`.
//!
//! Choice: the Panel's controls in Panel order, with mode-like controls (a filter's `kind`, a
//! `mode`, a `waveform`, a `sync` switch) moved after the continuous ones, so the knobs get
//! the effect's character and amount first. The first three go on the knobs, the next three
//! on SHIFT; routing settings (the input `channel`) never get a knob. To choose differently, hide controls from the Panel or reorder its modules.
//! Labels are the control's own short name (no module tag), at most [`LABEL_LEN`] characters;
//! where two would read the same, the host name (with its module tag) is used instead.

use serde_json::{json, Value};

use crate::params::{short_name, ParamTable};

/// Knobs per state on the MPC Sample.
pub const KNOBS: usize = 3;
/// Knob label budget: three knobs share a 320-pixel screen (SDK `knob-fx.md`).
pub const LABEL_LEN: usize = 8;
/// `shortName` budget: shown uncut where there is little room.
pub const SHORT_NAME_LEN: usize = 12;

/// Routing settings, never put on a knob (the host-audio input's channel selection).
const NEVER: [&str; 1] = ["channel"];

/// Registry parameter names that select a mode rather than set an amount.
const MODE_LIKE: [&str; 7] = ["kind", "mode", "waveform", "type", "sync", "voice", "shape"];

/// One knob: a host parameter index and the label shown under it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Knob {
    pub parameter: usize,
    pub label: String,
}

/// The `knobs` / `shiftKnobs` mapping for an effect.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct KnobFx {
    pub knobs: Vec<Knob>,
    pub shift_knobs: Vec<Knob>,
}

impl KnobFx {
    /// The mapping for a patch's host parameters (see the module docs).
    #[must_use]
    pub fn for_table(table: &ParamTable) -> Self {
        // (host index, mode-like, own short label, host-name label)
        let mut order: Vec<(usize, bool, String, String)> = table
            .host_params()
            .enumerate()
            .filter(|(_, p)| !NEVER.contains(&p.key.as_str()))
            .map(|(i, p)| {
                let mode = MODE_LIKE.contains(&p.key.as_str());
                (
                    i,
                    mode,
                    clip(&short_name(&p.key), LABEL_LEN),
                    clip(&p.name, LABEL_LEN),
                )
            })
            .collect();
        order.sort_by_key(|&(i, mode, ..)| (mode, i));
        order.truncate(2 * KNOBS);
        let mut knobs: Vec<Knob> = order
            .iter()
            .map(|(parameter, _, own, host)| {
                let clashes = order.iter().filter(|o| &o.2 == own).count() > 1;
                Knob {
                    parameter: *parameter,
                    label: if clashes { host.clone() } else { own.clone() },
                }
            })
            .collect();
        let shift_knobs = if knobs.len() > KNOBS {
            knobs.split_off(KNOBS)
        } else {
            Vec::new()
        };
        Self { knobs, shift_knobs }
    }

    /// The `plugin.json` keys: `knobs`, and `shiftKnobs` only when any is assigned (an absent
    /// key hides the SHIFT indicator).
    #[must_use]
    pub fn manifest_keys(&self) -> Vec<(&'static str, Value)> {
        let entries = |knobs: &[Knob]| -> Value {
            knobs
                .iter()
                .map(|k| json!({ "parameter": k.parameter, "label": k.label }))
                .collect()
        };
        let mut keys = vec![("knobs", entries(&self.knobs))];
        if !self.shift_knobs.is_empty() {
            keys.push(("shiftKnobs", entries(&self.shift_knobs)));
        }
        keys
    }
}

/// The plugin's `shortName`: its name cut at a word boundary to fit [`SHORT_NAME_LEN`] (or
/// hard-cut when the first word alone is longer).
#[must_use]
pub fn short_plugin_name(name: &str) -> String {
    let name = name.trim();
    let mut out = String::new();
    for word in name.split_whitespace() {
        let next = if out.is_empty() {
            word.to_owned()
        } else {
            format!("{out} {word}")
        };
        if next.chars().count() > SHORT_NAME_LEN {
            break;
        }
        out = next;
    }
    if out.is_empty() {
        clip(name, SHORT_NAME_LEN)
    } else {
        out
    }
}

/// The first `n` characters of `text`, trailing spaces removed.
fn clip(text: &str, n: usize) -> String {
    text.chars()
        .take(n)
        .collect::<String>()
        .trim_end()
        .to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use seclab_nodes::Registry;
    use seclab_project::ProjectDoc;

    fn table_of(doc: &ProjectDoc) -> ParamTable {
        ParamTable::for_doc(doc, &Registry::with_builtins())
    }

    /// host audio → `kinds`… → output.
    fn chain(kinds: &[&str]) -> ProjectDoc {
        use seclab_core::PortId;
        let registry = Registry::with_builtins();
        let mut g = seclab_core::Graph::new();
        let mut prev = g.add_node(registry.graph_node("audio-in").unwrap());
        for kind in kinds {
            let n = g.add_node(registry.graph_node(kind).unwrap());
            g.connect(prev, PortId(0), n, PortId(0)).unwrap();
            prev = n;
        }
        let out = g.add_node(registry.graph_node("audio-out").unwrap());
        g.connect(prev, PortId(0), out, PortId(0)).unwrap();
        ProjectDoc::from_graph(&g)
    }

    #[test]
    fn amounts_come_first_and_modes_last_in_panel_order() {
        // biquad: kind, cutoff_hz, q; bitcrusher: bits, downsample, mix.
        let t = table_of(&chain(&["biquad", "bitcrusher"]));
        let fx = KnobFx::for_table(&t);
        let labels = |k: &[Knob]| k.iter().map(|k| k.label.clone()).collect::<Vec<_>>();
        assert_eq!(labels(&fx.knobs), ["Cutoff", "Q", "Bits"]);
        assert_eq!(labels(&fx.shift_knobs), ["Downsamp", "Mix", "Kind"]);
        for k in fx.knobs.iter().chain(&fx.shift_knobs) {
            assert!(k.parameter < t.len());
            assert_eq!(
                t.get(k.parameter).unwrap().key.as_str(),
                match k.label.as_str() {
                    "Cutoff" => "cutoff_hz",
                    "Q" => "q",
                    "Bits" => "bits",
                    "Downsamp" => "downsample",
                    "Mix" => "mix",
                    _ => "kind",
                },
                "{k:?} points at the right parameter"
            );
        }
    }

    #[test]
    fn a_small_effect_leaves_shift_unassigned_and_omits_the_key() {
        let t = table_of(&chain(&["bitcrusher"]));
        let fx = KnobFx::for_table(&t);
        assert_eq!(fx.knobs.len(), 3);
        assert!(fx.shift_knobs.is_empty());
        let keys: Vec<&str> = fx.manifest_keys().iter().map(|(k, _)| *k).collect();
        assert_eq!(keys, ["knobs"]);
    }

    #[test]
    fn the_same_control_on_two_modules_keeps_its_module_tag() {
        let t = table_of(&chain(&["bitcrusher", "bitcrusher"]));
        let fx = KnobFx::for_table(&t);
        let all: Vec<&str> = fx
            .knobs
            .iter()
            .chain(&fx.shift_knobs)
            .map(|k| k.label.as_str())
            .collect();
        let unique: std::collections::HashSet<_> = all.iter().collect();
        assert_eq!(unique.len(), all.len(), "{all:?}");
        assert!(
            all.iter().all(|l| l.chars().count() <= LABEL_LEN),
            "{all:?}"
        );
    }

    #[test]
    fn short_names_cut_at_a_word_boundary() {
        assert_eq!(short_plugin_name("Crusher"), "Crusher");
        assert_eq!(short_plugin_name("Stereo Tape Delay"), "Stereo Tape");
        assert_eq!(short_plugin_name("Supercalifragilistic"), "Supercalifra");
        assert!(short_plugin_name("A Very Long Effect Name").chars().count() <= SHORT_NAME_LEN);
    }
}
