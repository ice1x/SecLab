//! The plugin's parameter table: the patch's **panel controls** as host parameters.
//!
//! Every registry parameter of every node is in the table (the engine needs all of them), but
//! only the ones shown on the patch's Panel are host parameters: a control the user unchecked
//! in the inspector's "show on panel" keeps the patch's value and is neither shown, automated
//! nor saved by the MPC. Host names are short (≤ [`NAME_LEN`] characters, the MPC screen's
//! budget), readable, and unique, so `Parameter/Named/<name>` skin bindings are unambiguous.
//!
//! The VST2 host sees every parameter as a float in `0..=1`; the table maps that to the
//! node's real range. Values live in atomics because the MPC delivers parameter writes on
//! two threads (the audio thread for screen and knob moves, the UI thread for project, preset
//! and automation loads) while `process` runs. Ids are the stable `n<node>_<index>` ids of
//! `seclab_project::build_mappings`, so a saved MPC project finds its values again after the
//! patch gains or reorders parameters.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, Ordering};

use seclab_core::NodeId;
use seclab_nodes::Registry;
use seclab_project::ProjectDoc;

/// Longest host parameter name: what the MPC screen shows (SDK `host-contract.md`).
pub const NAME_LEN: usize = 12;

/// First line of a saved state chunk; bump the number on an incompatible change.
const STATE_HEADER: &str = "seclab-mpc-state 1";

/// One host parameter.
pub struct Param {
    /// Stable id (`n<node>_<index>`), the key in saved state.
    pub id: String,
    /// Name shown on the MPC screen (≤ [`NAME_LEN`] characters, unique among host parameters).
    pub name: String,
    /// The node kind's own parameter name (`cutoff_hz`), as the registry declares it.
    pub key: String,
    /// Document node the parameter belongs to.
    pub node: NodeId,
    /// The parameter's index in its node kind's registry list (the node's `values` slot).
    pub index: usize,
    pub min: f32,
    pub max: f32,
    pub default: f32,
    /// A discrete parameter's position names (`min`, `min + 1`, …); empty when continuous.
    pub choices: Vec<String>,
    value: AtomicU32,
}

impl Param {
    /// The current value in the parameter's own range.
    #[must_use]
    pub fn plain(&self) -> f32 {
        f32::from_bits(self.value.load(Ordering::Relaxed))
    }

    /// Sets the value in the parameter's own range, clamped; non-finite values are ignored.
    pub fn set_plain(&self, value: f32) {
        if value.is_finite() {
            let v = value.clamp(self.min, self.max);
            self.value.store(v.to_bits(), Ordering::Relaxed);
        }
    }

    /// The current value as the host's `0..=1`.
    #[must_use]
    pub fn normalized(&self) -> f32 {
        let span = self.max - self.min;
        if span > 0.0 {
            ((self.plain() - self.min) / span).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    /// Sets the value from the host's `0..=1`. Writing back the value [`normalized`]
    /// reported (the MPC's "parameter 0 nudge" on every prepare) changes nothing, even where
    /// the float round trip would move the value by an ulp.
    ///
    /// [`normalized`]: Self::normalized
    pub fn set_normalized(&self, value: f32) {
        if value.is_finite() && value.to_bits() != self.normalized().to_bits() {
            self.set_plain(self.min + value.clamp(0.0, 1.0) * (self.max - self.min));
        }
    }

    /// Whether the parameter is discrete (has named positions).
    #[must_use]
    pub fn is_choice(&self) -> bool {
        !self.choices.is_empty()
    }

    /// The value as screen text: a discrete parameter's position name (`Saw`), else the number
    /// — at most 8 characters, as precise as fits. Hosts (and the SDK's `host_sim` / `gen_ui.py`)
    /// read a parameter whose evenly spaced values show distinct names as a choice.
    #[must_use]
    pub fn display(&self) -> String {
        let value = self.plain();
        if let Some(last) = self.choices.len().checked_sub(1) {
            let position = (value - self.min).round().max(0.0) as usize;
            return self.choices[position.min(last)].clone();
        }
        format_value(value, self.max)
    }
}

/// Formats `value` for an 8-character display, with fewer decimals for wider ranges.
fn format_value(value: f32, max: f32) -> String {
    let preferred: usize = if max.abs() >= 1_000.0 {
        1
    } else if max.abs() >= 10.0 {
        2
    } else {
        3
    };
    (0..=preferred)
        .rev()
        .map(|decimals| format!("{value:.decimals$}"))
        .find(|s| s.len() <= 8)
        .unwrap_or_else(|| format!("{value:.0}"))
}

/// A patch parameter name as screen text: the unit suffix dropped, words capitalized
/// (`cutoff_hz` → `Cutoff`, `room_size` → `Room Size`).
#[must_use]
pub fn short_name(param: &str) -> String {
    const UNITS: [&str; 6] = ["_semitones", "_hz", "_ms", "_s", "_db", "_oct"];
    let base = UNITS
        .iter()
        .find_map(|u| param.strip_suffix(u).filter(|b| !b.is_empty()))
        .unwrap_or(param);
    base.split(['_', '-', ' '])
        .filter(|w| !w.is_empty())
        .map(capitalize)
        .collect::<Vec<_>>()
        .join(" ")
}

fn capitalize(word: &str) -> String {
    let mut chars = word.chars();
    chars.next().map_or_else(String::new, |c| {
        c.to_uppercase().chain(chars).collect::<String>()
    })
}

/// Shorter forms for long words, used only when a tagged name would not fit [`NAME_LEN`].
const ABBREVIATIONS: [(&str, &str); 7] = [
    ("Waveform", "Wave"),
    ("Resonance", "Reso"),
    ("Threshold", "Thresh"),
    ("Division", "Div"),
    ("Feedback", "Fdbk"),
    ("Frequency", "Freq"),
    ("Position", "Pos"),
];

/// `name` shortened word by word with [`ABBREVIATIONS`] if it is longer than [`NAME_LEN`].
fn abbreviate(name: String) -> String {
    if name.chars().count() <= NAME_LEN {
        return name;
    }
    name.split(' ')
        .map(|w| {
            ABBREVIATIONS
                .iter()
                .find(|(long, _)| *long == w)
                .map_or(w, |(_, short)| short)
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// The first `n` characters of `s`, trailing spaces removed.
fn clip(s: &str, n: usize) -> String {
    s.chars().take(n).collect::<String>().trim_end().to_owned()
}

/// Host names for parameters given as `(node kind, node ordinal within its kind, kind count,
/// parameter name)`: [`short_name`], prefixed with a module tag (`Biq1 Cutoff`) where two
/// parameters would otherwise share a name, then clipped to [`NAME_LEN`] and numbered if
/// clipping made two equal.
fn host_names(params: &[(&str, usize, usize, &str)]) -> Vec<String> {
    let short: Vec<String> = params.iter().map(|p| short_name(p.3)).collect();
    let mut names: Vec<String> = short
        .iter()
        .zip(params)
        .map(|(name, &(kind, ordinal, count, _))| {
            if short.iter().filter(|n| *n == name).count() > 1 {
                let mut tag = capitalize(&clip(&kind.replace(['-', '_'], ""), 3));
                if count > 1 {
                    tag.push_str(&ordinal.to_string());
                }
                format!("{tag} {name}")
            } else {
                name.clone()
            }
        })
        .map(|n| clip(&abbreviate(n), NAME_LEN))
        .collect();
    for i in 0..names.len() {
        let mut k = 2;
        while names[..i].contains(&names[i]) {
            let suffix = format!(" {k}");
            let stem = clip(&names[i], NAME_LEN - suffix.len());
            let candidate = format!("{stem}{suffix}");
            if !names.contains(&candidate) {
                names[i] = candidate;
            }
            k += 1;
        }
    }
    names
}

/// Every parameter of a patch (document node order, then registry order), and which of them
/// are host parameters.
pub struct ParamTable {
    params: Vec<Param>,
    /// Indices into `params` of the host parameters, in host order.
    host: Vec<usize>,
}

impl ParamTable {
    /// Builds the table for `doc`. A node's stored values are its parameters' defaults, so
    /// the plugin starts exactly where the patch was saved.
    #[must_use]
    pub fn for_doc(doc: &ProjectDoc, registry: &Registry) -> Self {
        let mappings = seclab_project::build_mappings(doc, |kind| {
            registry.get(kind).map(|d| d.params()).unwrap_or_default()
        });
        let host: Vec<usize> = mappings
            .iter()
            .enumerate()
            .filter(|(_, m)| !doc.node_panel_hidden(m.node).contains(&m.index))
            .map(|(i, _)| i)
            .collect();
        let kind_of = |node| doc.node(node).map_or("", |n| n.kind.as_str());
        let tags: Vec<(&str, usize, usize, &str)> = host
            .iter()
            .map(|&i| {
                let m = &mappings[i];
                let kind = kind_of(m.node);
                let same_kind: Vec<NodeId> = doc
                    .nodes
                    .iter()
                    .filter(|e| e.node.kind == kind)
                    .map(|e| e.id)
                    .collect();
                let ordinal = same_kind.iter().position(|&n| n == m.node).unwrap_or(0) + 1;
                (kind, ordinal, same_kind.len(), m.param.name.as_str())
            })
            .collect();
        let mut names = host_names(&tags).into_iter();
        let params = mappings
            .iter()
            .enumerate()
            .map(|(i, m)| Param {
                id: m.id.0.clone(),
                key: m.param.name.clone(),
                name: if host.contains(&i) {
                    names.next().unwrap_or_default()
                } else {
                    short_name(&m.param.name)
                },
                node: m.node,
                index: m.index,
                min: m.param.min,
                max: m.param.max,
                default: m.param.default,
                choices: m.param.choices.clone(),
                value: AtomicU32::new(m.param.default.to_bits()),
            })
            .collect();
        Self { params, host }
    }

    /// Number of host parameters.
    #[must_use]
    pub fn len(&self) -> usize {
        self.host.len()
    }

    /// Whether the patch has no host parameters.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.host.is_empty()
    }

    /// The host parameter at host index `index`.
    #[must_use]
    pub fn get(&self, index: usize) -> Option<&Param> {
        self.host.get(index).map(|&i| &self.params[i])
    }

    /// The host parameters, in host order.
    pub fn host_params(&self) -> impl Iterator<Item = &Param> {
        self.host.iter().map(|&i| &self.params[i])
    }

    /// Every parameter of the patch, host or not, in document order.
    #[must_use]
    pub fn as_slice(&self) -> &[Param] {
        &self.params
    }

    /// Current values grouped per node, in registry order: the shape
    /// `seclab_engine::engine_from_doc_with_values` takes. Allocates; not for the audio thread.
    #[must_use]
    pub fn values_by_node(&self) -> HashMap<NodeId, Vec<f32>> {
        let mut map: HashMap<NodeId, Vec<f32>> = HashMap::new();
        for p in &self.params {
            map.entry(p.node).or_default().push(p.plain());
        }
        map
    }

    /// The state chunk the host stores in an MPC project: every host parameter's value by its
    /// stable id.
    #[must_use]
    pub fn save_state(&self) -> Vec<u8> {
        let mut out = String::from(STATE_HEADER);
        out.push('\n');
        for p in self.host_params() {
            // `{}` on f32 prints the shortest text that parses back to the same bits.
            out.push_str(&format!("{}\t{}\n", p.id, p.plain()));
        }
        out.into_bytes()
    }

    /// Restores values from a chunk written by [`save_state`](Self::save_state). Ids the
    /// patch no longer has, and malformed lines, are skipped; parameters missing from the
    /// chunk keep their current value. Returns `false` (and changes nothing) for data that
    /// is not a SecLab state chunk.
    pub fn load_state(&self, data: &[u8]) -> bool {
        let Ok(text) = std::str::from_utf8(data) else {
            return false;
        };
        let mut lines = text.lines();
        if lines.next() != Some(STATE_HEADER) {
            return false;
        }
        let by_id: HashMap<&str, &Param> = self.host_params().map(|p| (p.id.as_str(), p)).collect();
        for line in lines {
            let Some((id, value)) = line.split_once('\t') else {
                continue;
            };
            if let (Some(p), Ok(v)) = (by_id.get(id), value.parse::<f32>()) {
                p.set_plain(v);
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table() -> ParamTable {
        let registry = Registry::with_builtins();
        let doc = seclab_engine::default_patch(&registry);
        ParamTable::for_doc(&doc, &registry)
    }

    #[test]
    fn the_table_mirrors_the_patch_mappings_with_unique_ids() {
        let registry = Registry::with_builtins();
        let doc = seclab_engine::default_patch(&registry);
        let t = ParamTable::for_doc(&doc, &registry);
        let mappings = seclab_project::build_mappings(&doc, |k| {
            registry.get(k).map(|d| d.params()).unwrap_or_default()
        });
        assert_eq!(t.as_slice().len(), mappings.len());
        assert!(!t.is_empty());
        let ids: std::collections::HashSet<_> = t.as_slice().iter().map(|p| &p.id).collect();
        assert_eq!(ids.len(), mappings.len(), "ids are unique");
        for (p, m) in t.as_slice().iter().zip(&mappings) {
            assert_eq!(p.id, m.id.0);
            assert_eq!(
                p.plain(),
                m.param.default,
                "starts at the patch's stored value"
            );
        }
    }

    #[test]
    fn normalized_values_map_onto_the_real_range_and_clamp() {
        let t = table();
        let p = t
            .as_slice()
            .iter()
            .find(|p| p.max - p.min > 1.0)
            .expect("a ranged param");
        p.set_normalized(0.0);
        assert_eq!(p.plain(), p.min);
        p.set_normalized(1.0);
        assert_eq!(p.plain(), p.max);
        p.set_normalized(0.25);
        assert!((p.normalized() - 0.25).abs() < 1e-5);
        p.set_normalized(7.0);
        assert_eq!(p.plain(), p.max, "out-of-range host values clamp");
        p.set_normalized(f32::NAN);
        assert_eq!(p.plain(), p.max, "NaN is ignored");
        p.set_plain(p.min - 1e6);
        assert_eq!(p.plain(), p.min);
    }

    #[test]
    fn display_text_fits_eight_characters() {
        for (value, max) in [
            (0.123_456, 1.0),
            (19_999.5, 20_000.0),
            (-19_999.5, 20_000.0),
            (12.3456, 100.0),
            (-1.0, 1.0),
            (1.0e9, 1.0e9),
        ] {
            let s = format_value(value, max);
            assert!(s.len() <= 8 || !s.contains('.'), "{s:?} for {value}");
        }
        assert_eq!(format_value(0.5, 1.0), "0.500");
        assert_eq!(format_value(440.0, 20_000.0), "440.0");
        assert_eq!(format_value(-19_999.5, 20_000.0), "-19999.5");
    }

    #[test]
    fn a_discrete_parameter_shows_its_position_name() {
        let t = table();
        let wave = t
            .host_params()
            .find(|p| p.key == "waveform")
            .expect("the Minitaur VCOs have a waveform");
        assert!(wave.is_choice());
        // Evenly spaced host values show each name once, in order — a host reads a choice.
        let n = wave.choices.len();
        let shown: Vec<String> = (0..n)
            .map(|k| {
                wave.set_normalized(k as f32 / (n - 1) as f32);
                wave.display()
            })
            .collect();
        assert_eq!(shown, ["Sine", "Saw", "Sqr", "Tri"]);
        wave.set_normalized(0.4); // 1.2 → Saw
        assert_eq!(wave.display(), "Saw");
        let cutoff = t.host_params().find(|p| p.key == "base_hz").unwrap();
        assert!(!cutoff.is_choice());
        assert!(cutoff.display().parse::<f32>().is_ok());
    }

    #[test]
    fn state_round_trips_every_value_exactly() {
        let t = table();
        for (i, p) in t.host_params().enumerate() {
            p.set_normalized((i as f32 * 0.137).fract());
        }
        let saved = t.save_state();
        let expected: Vec<u32> = t.host_params().map(|p| p.plain().to_bits()).collect();
        let fresh = table();
        assert!(fresh.load_state(&saved));
        let restored: Vec<u32> = fresh.host_params().map(|p| p.plain().to_bits()).collect();
        assert_eq!(restored, expected);
    }

    #[test]
    fn state_from_an_older_patch_skips_unknown_ids_and_keeps_the_rest() {
        let t = table();
        let first = t.get(0).unwrap();
        let target = first.min + (first.max - first.min) * 0.5;
        let chunk = format!(
            "{STATE_HEADER}\nn9999_0\t1.0\nnot a line\n{}\tnot-a-number\n{}\t{target}\n",
            first.id, first.id
        );
        let before: Vec<f32> = t.host_params().skip(1).map(Param::plain).collect();
        assert!(t.load_state(chunk.as_bytes()));
        assert_eq!(first.plain(), target);
        let after: Vec<f32> = t.host_params().skip(1).map(Param::plain).collect();
        assert_eq!(
            before, after,
            "parameters absent from the chunk keep their value"
        );
    }

    #[test]
    fn foreign_state_is_rejected_without_changes() {
        let t = table();
        let before = t.save_state();
        assert!(!t.load_state(b"MPCP\x02\x00\x00\x00"));
        assert!(!t.load_state(&[0xFF, 0xFE, 0x00]));
        assert!(!t.load_state(b""));
        assert_eq!(t.save_state(), before);
    }

    fn mappings_of(doc: &ProjectDoc, registry: &Registry) -> Vec<seclab_project::ParamMapping> {
        seclab_project::build_mappings(doc, |k| {
            registry.get(k).map(|d| d.params()).unwrap_or_default()
        })
    }

    fn host_params(t: &ParamTable) -> Vec<&Param> {
        let by_index: Vec<&Param> = (0..t.len()).map(|i| t.get(i).unwrap()).collect();
        let by_iter: Vec<&Param> = t.host_params().collect();
        assert_eq!(by_index.len(), by_iter.len());
        by_index
    }

    fn examples() -> Vec<(String, ProjectDoc)> {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
        let mut out = Vec::new();
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_some_and(|e| e == "ron") {
                let ron = std::fs::read_to_string(&path).unwrap();
                if let Ok(doc) = seclab_project::open_ron(&ron) {
                    out.push((path.display().to_string(), doc));
                }
            }
        }
        assert!(out.len() > 20, "the factory patches parse");
        out
    }

    #[test]
    fn controls_hidden_from_the_panel_are_not_host_parameters() {
        let registry = Registry::with_builtins();
        let mut doc = seclab_engine::default_patch(&registry);
        let all = mappings_of(&doc, &registry);
        let node = all[0].node;
        let before = ParamTable::for_doc(&doc, &registry).len();
        let mut hidden = doc.node_panel_hidden(node).to_vec();
        assert!(
            !hidden.contains(&0),
            "the default patch shows its first control"
        );
        hidden.push(0);
        assert!(doc.set_node_panel_hidden(node, hidden));
        let hidden_id = seclab_project::ParamId::of(node, 0).0;

        let t = ParamTable::for_doc(&doc, &registry);
        assert_eq!(t.len(), before - 1);
        let shown = all
            .iter()
            .filter(|m| !doc.node_panel_hidden(m.node).contains(&m.index))
            .count();
        assert_eq!(t.len(), shown);
        assert!(host_params(&t).iter().all(|p| p.id != hidden_id));
        assert!(t.get(t.len()).is_none());
        // The engine still gets every value, the hidden one at the patch's setting.
        assert_eq!(t.as_slice().len(), all.len());
        let total: usize = t.values_by_node().values().map(Vec::len).sum();
        assert_eq!(total, all.len());
        // A hidden control is not saved or restored by the host either.
        let chunk = String::from_utf8(t.save_state()).unwrap();
        assert!(!chunk.contains(&format!("{hidden_id}\t")));
    }

    #[test]
    fn host_names_are_short_unique_and_readable_for_every_factory_patch() {
        let registry = Registry::with_builtins();
        for (path, doc) in examples() {
            let t = ParamTable::for_doc(&doc, &registry);
            let names: Vec<&str> = host_params(&t).iter().map(|p| p.name.as_str()).collect();
            for name in &names {
                assert!(
                    !name.is_empty() && name.chars().count() <= NAME_LEN,
                    "{path}: {name:?}"
                );
                assert!(!name.contains('_'), "{path}: {name:?} is a raw id");
            }
            let unique: std::collections::HashSet<_> = names.iter().collect();
            assert_eq!(
                unique.len(),
                names.len(),
                "{path}: duplicate names {names:?}"
            );
        }
    }

    #[test]
    fn a_parameter_name_drops_its_unit_and_reads_as_words() {
        assert_eq!(short_name("cutoff_hz"), "Cutoff");
        assert_eq!(short_name("attack_s"), "Attack");
        assert_eq!(short_name("release_ms"), "Release");
        assert_eq!(short_name("threshold_db"), "Threshold");
        assert_eq!(short_name("detune_semitones"), "Detune");
        assert_eq!(short_name("amount_oct"), "Amount");
        assert_eq!(short_name("room_size"), "Room Size");
        assert_eq!(short_name("q"), "Q");
        assert_eq!(short_name("mix"), "Mix");
        assert_eq!(abbreviate("Pit1 Waveform".into()), "Pit1 Wave");
        assert_eq!(
            abbreviate("Waveform".into()),
            "Waveform",
            "abbreviated only when too long"
        );
    }

    #[test]
    fn the_same_control_on_two_modules_gets_a_module_tag() {
        let registry = Registry::with_builtins();
        let mut g = seclab_core::Graph::new();
        g.add_node(registry.graph_node("biquad").unwrap());
        g.add_node(registry.graph_node("biquad").unwrap());
        let doc = ProjectDoc::from_graph(&g);
        let t = ParamTable::for_doc(&doc, &registry);
        let names: Vec<&str> = host_params(&t).iter().map(|p| p.name.as_str()).collect();
        let half = names.len() / 2;
        for (a, b) in names[..half].iter().zip(&names[half..]) {
            assert_ne!(a, b);
            assert!(a.chars().count() <= NAME_LEN && b.chars().count() <= NAME_LEN);
        }
        assert!(names[0].starts_with("Biq1 "), "{names:?}");
        assert!(names[half].starts_with("Biq2 "), "{names:?}");
    }

    #[test]
    fn the_hosts_parameter_nudge_changes_no_value() {
        // On every prepare the MPC writes parameter 0 back with the value it just read. That
        // must leave the stored value bit-identical, or a rebuild-only node rebuilds each time.
        let registry = Registry::with_builtins();
        for (path, doc) in examples() {
            let t = ParamTable::for_doc(&doc, &registry);
            for p in host_params(&t) {
                for step in 0..=40 {
                    p.set_plain(p.min + (p.max - p.min) * step as f32 / 40.0);
                    let before = p.plain().to_bits();
                    p.set_normalized(p.normalized());
                    assert_eq!(
                        p.plain().to_bits(),
                        before,
                        "{path}: {} at step {step}",
                        p.id
                    );
                }
            }
        }
    }

    #[test]
    fn values_by_node_groups_in_registry_order() {
        let t = table();
        let grouped = t.values_by_node();
        let total: usize = grouped.values().map(Vec::len).sum();
        assert_eq!(total, t.as_slice().len());
        for p in t.as_slice() {
            assert!(grouped[&p.node].contains(&p.plain()));
        }
    }
}
