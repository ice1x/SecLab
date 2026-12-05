//! The plugin's parameter table: one host parameter per registry parameter of every node.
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

/// First line of a saved state chunk; bump the number on an incompatible change.
const STATE_HEADER: &str = "seclab-mpc-state 1";

/// One host parameter.
pub struct Param {
    /// Stable id (`n<node>_<index>`), the key in saved state.
    pub id: String,
    /// Name shown on the MPC screen.
    pub name: String,
    /// Document node the parameter belongs to.
    pub node: NodeId,
    pub min: f32,
    pub max: f32,
    pub default: f32,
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

    /// Sets the value from the host's `0..=1`.
    pub fn set_normalized(&self, value: f32) {
        if value.is_finite() {
            self.set_plain(self.min + value.clamp(0.0, 1.0) * (self.max - self.min));
        }
    }

    /// The value as screen text: at most 8 characters, as precise as fits.
    #[must_use]
    pub fn display(&self) -> String {
        format_value(self.plain(), self.max)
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

/// Every parameter of a patch, in host order (document node order, then registry order).
pub struct ParamTable {
    params: Vec<Param>,
}

impl ParamTable {
    /// Builds the table for `doc`. A node's stored values are its parameters' defaults, so
    /// the plugin starts exactly where the patch was saved.
    #[must_use]
    pub fn for_doc(doc: &ProjectDoc, registry: &Registry) -> Self {
        let mappings = seclab_project::build_mappings(doc, |kind| {
            registry.get(kind).map(|d| d.params()).unwrap_or_default()
        });
        let params = mappings
            .into_iter()
            .map(|m| Param {
                id: m.id.0,
                name: m.param.name.clone(),
                node: m.node,
                min: m.param.min,
                max: m.param.max,
                default: m.param.default,
                value: AtomicU32::new(m.param.default.to_bits()),
            })
            .collect();
        Self { params }
    }

    /// Number of parameters.
    #[must_use]
    pub fn len(&self) -> usize {
        self.params.len()
    }

    /// Whether the patch has no parameters.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.params.is_empty()
    }

    /// The parameter at host index `index`.
    #[must_use]
    pub fn get(&self, index: usize) -> Option<&Param> {
        self.params.get(index)
    }

    /// All parameters in host order.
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

    /// The state chunk the host stores in an MPC project: every value by its stable id.
    #[must_use]
    pub fn save_state(&self) -> Vec<u8> {
        let mut out = String::from(STATE_HEADER);
        out.push('\n');
        for p in &self.params {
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
        let by_id: HashMap<&str, &Param> = self.params.iter().map(|p| (p.id.as_str(), p)).collect();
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
        assert_eq!(t.len(), mappings.len());
        assert!(!t.is_empty());
        let ids: std::collections::HashSet<_> = t.as_slice().iter().map(|p| &p.id).collect();
        assert_eq!(ids.len(), t.len(), "ids are unique");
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
    fn state_round_trips_every_value_exactly() {
        let t = table();
        for (i, p) in t.as_slice().iter().enumerate() {
            p.set_normalized((i as f32 * 0.137).fract());
        }
        let saved = t.save_state();
        let expected: Vec<u32> = t.as_slice().iter().map(|p| p.plain().to_bits()).collect();
        let fresh = table();
        assert!(fresh.load_state(&saved));
        let restored: Vec<u32> = fresh
            .as_slice()
            .iter()
            .map(|p| p.plain().to_bits())
            .collect();
        assert_eq!(restored, expected);
    }

    #[test]
    fn state_from_an_older_patch_skips_unknown_ids_and_keeps_the_rest() {
        let t = table();
        let first = &t.as_slice()[0];
        let target = first.min + (first.max - first.min) * 0.5;
        let chunk = format!(
            "{STATE_HEADER}\nn9999_0\t1.0\nnot a line\n{}\tnot-a-number\n{}\t{target}\n",
            first.id, first.id
        );
        let before: Vec<f32> = t.as_slice()[1..].iter().map(Param::plain).collect();
        assert!(t.load_state(chunk.as_bytes()));
        assert_eq!(first.plain(), target);
        let after: Vec<f32> = t.as_slice()[1..].iter().map(Param::plain).collect();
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

    #[test]
    fn values_by_node_groups_in_registry_order() {
        let t = table();
        let grouped = t.values_by_node();
        let total: usize = grouped.values().map(Vec::len).sum();
        assert_eq!(total, t.len());
        for p in t.as_slice() {
            assert!(grouped[&p.node].contains(&p.plain()));
        }
    }
}
