//! Factory patches stay under full scale on the MPC (000279): the MPC mixes a plugin into its
//! own bus, where hot plugin output clips first, and the SDK's `host_sim` flags any sample
//! above 1.0. Every patch under `examples/` (and the built-in default) is played the way
//! `host_sim` plays an instrument — velocity 100, note-on at 0.1 s, note-off at 60 % of 2 s,
//! at 44.1 kHz — with each of [`PLAYS`], and its peak must stay at or below [`CEILING`]. Loud
//! patches were trimmed at their existing output stage (a `gain`, or a VCA's level) to about
//! −3 dBFS at their worst; `auto_pan` and `auto_wah` had none and got an output `gain`.

use std::path::Path;

use seclab_mpc::default_info;
use seclab_mpc::synth::instantiate;
use seclab_project::ProjectDoc;

/// The peak every factory patch must stay under: −1 dBFS. Loud patches are trimmed to about
/// −3 dBFS at their worst (note or chord), so this leaves room for block-size, sample-rate and
/// played-note differences without letting a patch drift back to full scale.
const CEILING: f32 = 0.891;

const RATE: f32 = 44_100.0;
const SECONDS: f32 = 2.0;
const BLOCK: usize = 128;

/// Peak |sample| over both outputs when `doc` plays `notes` like `host_sim`.
fn peak(doc: &ProjectDoc, notes: &[u8]) -> f32 {
    let (shared, mut audio, _worker) =
        instantiate(doc.clone(), default_info()).expect("factory patch compiles");
    shared.set_sample_rate(RATE);
    shared.resume();
    let total = (SECONDS * RATE) as usize;
    let on_at = (0.1 * RATE) as usize;
    let off_at = (0.6 * SECONDS * RATE) as usize;
    let silence = vec![0.0_f32; BLOCK];
    let (mut left, mut right) = (vec![0.0_f32; BLOCK], vec![0.0_f32; BLOCK]);
    let mut peak = 0.0_f32;
    let mut pos = 0;
    while pos < total {
        for (at, status) in [(on_at, 0x90_u8), (off_at, 0x80)] {
            if (pos..pos + BLOCK).contains(&at) {
                let offset = i32::try_from(at - pos).unwrap();
                for &n in notes {
                    audio.push_midi(offset, [status, n, if status == 0x90 { 100 } else { 0 }]);
                }
            }
        }
        audio.process(
            &shared,
            &[&silence, &silence],
            &mut [&mut left[..], &mut right[..]],
        );
        peak = left.iter().chain(&right).fold(peak, |m, s| m.max(s.abs()));
        pos += BLOCK;
    }
    peak
}

fn db(x: f32) -> f32 {
    20.0 * x.max(1e-9).log10()
}

/// (name, patch) for every factory patch: `examples/*.ron` plus the built-in default.
fn factory_patches() -> Vec<(String, ProjectDoc)> {
    let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    let mut out: Vec<(String, ProjectDoc)> = std::fs::read_dir(examples)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "ron"))
        .map(|p| {
            let doc = seclab_project::open_ron(&std::fs::read_to_string(&p).unwrap())
                .unwrap_or_else(|e| panic!("{}: {e}", p.display()));
            (p.file_stem().unwrap().to_string_lossy().into_owned(), doc)
        })
        .collect();
    out.sort_by(|a, b| a.0.cmp(&b.0));
    let registry = seclab_nodes::Registry::with_builtins();
    out.push(("(default)".into(), seclab_engine::default_patch(&registry)));
    out
}

/// What each patch is played with: a single note, the CI chord, and a kick + snare + hat hit
/// (the drum kit's notes, 36 / 38 / 42).
const PLAYS: [(&str, &[u8]); 3] = [
    ("note", &[60]),
    ("chord", &[48, 55, 60, 64]),
    ("drums", &[36, 38, 42]),
];

#[test]
fn every_factory_patch_stays_under_full_scale_on_a_note_a_chord_and_a_drum_hit() {
    let mut report = Vec::new();
    let mut over = Vec::new();
    let mut silent = Vec::new();
    for (name, doc) in factory_patches() {
        // No factory patch is an effect today; an effect would need host_sim's input signal.
        assert!(!seclab_mpc::synth::is_effect(&doc), "{name} is an effect");
        let peaks: Vec<f32> = PLAYS.iter().map(|(_, notes)| peak(&doc, notes)).collect();
        report.push(format!(
            "{name:16} {}",
            PLAYS
                .iter()
                .zip(&peaks)
                .map(|((play, _), p)| format!("{play} {:+6.1}", db(*p)))
                .collect::<Vec<_>>()
                .join("  ")
        ));
        let worst = peaks.iter().copied().fold(0.0, f32::max);
        if worst > CEILING {
            over.push(name);
        } else if worst < 1e-3 {
            silent.push(name);
        }
    }
    println!("{}", report.join("\n"));
    assert!(over.is_empty(), "over {:.1} dBFS: {over:?}", db(CEILING));
    assert!(silent.is_empty(), "silent on every play: {silent:?}");
}
