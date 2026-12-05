//! Node parameters: named, ranged control values with host-automation normalization.

use serde::{Deserialize, Serialize};

/// A named parameter with an inclusive `[min, max]` range and a default value.
///
/// Hosts automate parameters over the unit interval `[0, 1]`; [`Parameter::normalize`]
/// and [`Parameter::denormalize`] convert between the plain value and that interval.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Parameter {
    /// Human-readable label shown in the editor / host.
    pub name: String,
    /// Inclusive lower bound.
    pub min: f32,
    /// Inclusive upper bound.
    pub max: f32,
    /// Default value (already clamped into range by [`Parameter::new`]).
    pub default: f32,
    /// For a **discrete** parameter, the name of each position `min`, `min + 1`, … `max`
    /// (a waveform's `Sine` / `Saw` / …); empty for a continuous parameter. Made by
    /// [`Parameter::choice`]. Absent from serialized output when empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub choices: Vec<String>,
}

impl Parameter {
    /// Creates a parameter, clamping `default` into `[min, max]`.
    #[must_use]
    pub fn new(name: impl Into<String>, min: f32, max: f32, default: f32) -> Self {
        Self {
            name: name.into(),
            min,
            max,
            default: default.clamp(min, max),
            choices: Vec::new(),
        }
    }

    /// A discrete parameter over the positions `0..choices.len()`, named by `choices`, with
    /// the `default` position (clamped into range).
    ///
    /// # Panics
    ///
    /// Panics if `choices` is empty (a choice needs at least one position).
    #[must_use]
    pub fn choice(name: impl Into<String>, choices: &[&str], default: usize) -> Self {
        assert!(!choices.is_empty(), "a choice parameter needs choices");
        let max = (choices.len() - 1) as f32;
        Self {
            choices: choices.iter().map(|c| (*c).to_owned()).collect(),
            ..Self::new(name, 0.0, max, default as f32)
        }
    }

    /// Whether the parameter is discrete (has named positions).
    #[must_use]
    pub fn is_choice(&self) -> bool {
        !self.choices.is_empty()
    }

    /// The value of the position named `text` (trimmed, case-insensitive), or `None` when no
    /// position has that name (or the parameter is continuous).
    #[must_use]
    pub fn choice_value(&self, text: &str) -> Option<f32> {
        let text = text.trim();
        self.choices
            .iter()
            .position(|c| c.eq_ignore_ascii_case(text))
            .map(|i| self.min + i as f32)
    }

    /// The name of the position `value` rounds to (clamped into range), or `None` for a
    /// continuous parameter.
    #[must_use]
    pub fn choice_label(&self, value: f32) -> Option<&str> {
        let last = self.choices.len().checked_sub(1)?;
        let position = (self.clamp(value) - self.min).round().max(0.0) as usize;
        self.choices.get(position.min(last)).map(String::as_str)
    }

    /// Clamps `value` into `[min, max]`.
    #[must_use]
    pub fn clamp(&self, value: f32) -> f32 {
        value.clamp(self.min, self.max)
    }

    /// Maps a plain `value` to `[0, 1]`. A zero-width range maps to `0.0`.
    #[must_use]
    pub fn normalize(&self, value: f32) -> f32 {
        let span = self.max - self.min;
        if span <= 0.0 {
            0.0
        } else {
            ((value - self.min) / span).clamp(0.0, 1.0)
        }
    }

    /// Maps a normalized `t` in `[0, 1]` back to a plain value in `[min, max]`.
    #[must_use]
    pub fn denormalize(&self, t: f32) -> f32 {
        self.min + t.clamp(0.0, 1.0) * (self.max - self.min)
    }
}

#[cfg(test)]
mod tests {
    use super::Parameter;

    #[test]
    fn new_clamps_default_into_range() {
        assert_eq!(Parameter::new("p", 0.0, 10.0, 20.0).default, 10.0);
        assert_eq!(Parameter::new("p", 0.0, 10.0, -5.0).default, 0.0);
    }

    #[test]
    fn clamp_bounds_values() {
        let p = Parameter::new("cutoff", 20.0, 20_000.0, 1_000.0);
        assert_eq!(p.clamp(10.0), 20.0);
        assert_eq!(p.clamp(30_000.0), 20_000.0);
        assert_eq!(p.clamp(500.0), 500.0);
    }

    #[test]
    fn normalize_maps_range_to_unit_interval() {
        let p = Parameter::new("gain", 0.0, 10.0, 5.0);
        assert_eq!(p.normalize(0.0), 0.0);
        assert_eq!(p.normalize(5.0), 0.5);
        assert_eq!(p.normalize(10.0), 1.0);
        // Out-of-range inputs are clamped after mapping.
        assert_eq!(p.normalize(-1.0), 0.0);
        assert_eq!(p.normalize(11.0), 1.0);
    }

    #[test]
    fn denormalize_is_inverse_of_normalize_at_endpoints() {
        let p = Parameter::new("gain", -6.0, 6.0, 0.0);
        assert_eq!(p.denormalize(0.0), -6.0);
        assert_eq!(p.denormalize(1.0), 6.0);
        assert_eq!(p.denormalize(0.5), 0.0);
    }

    #[test]
    fn a_choice_spans_its_positions_and_names_each() {
        let p = Parameter::choice("waveform", &["Sine", "Saw", "Square"], 1);
        assert_eq!((p.min, p.max, p.default), (0.0, 2.0, 1.0));
        assert!(p.is_choice());
        assert_eq!(p.choice_label(0.0), Some("Sine"));
        assert_eq!(p.choice_label(1.4), Some("Saw"));
        assert_eq!(p.choice_label(1.6), Some("Square"));
        // Out of range clamps to the end positions.
        assert_eq!(p.choice_label(-3.0), Some("Sine"));
        assert_eq!(p.choice_label(9.0), Some("Square"));
        // Evenly spaced host values land on every position in order (how hosts probe it).
        let labels: Vec<_> = [0.0, 0.5, 1.0]
            .iter()
            .map(|&t| p.choice_label(p.denormalize(t)).unwrap())
            .collect();
        assert_eq!(labels, ["Sine", "Saw", "Square"]);
        assert_eq!(Parameter::choice("x", &["A"], 5).default, 0.0);
        assert_eq!(p.choice_value("saw"), Some(1.0));
        assert_eq!(p.choice_value(" Square "), Some(2.0));
        assert_eq!(p.choice_value("Tri"), None);
        assert_eq!(
            Parameter::new("q", 0.0, 1.0, 0.5).choice_value("Sine"),
            None
        );
    }

    #[test]
    fn a_continuous_parameter_has_no_choices_and_serializes_without_them() {
        let p = Parameter::new("gain", 0.0, 2.0, 1.0);
        assert!(!p.is_choice());
        assert_eq!(p.choice_label(1.0), None);
        let text = ron::to_string(&p).unwrap();
        assert!(!text.contains("choices"), "{text}");
        let back: Parameter = ron::from_str(&text).unwrap();
        assert_eq!(back, p);
        let c = Parameter::choice("mode", &["Low", "High"], 0);
        let back: Parameter = ron::from_str(&ron::to_string(&c).unwrap()).unwrap();
        assert_eq!(back, c);
    }

    #[test]
    fn zero_width_range_normalizes_to_zero() {
        let p = Parameter::new("fixed", 1.0, 1.0, 1.0);
        assert_eq!(p.normalize(1.0), 0.0);
    }
}
