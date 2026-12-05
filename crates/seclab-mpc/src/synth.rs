//! The plugin core, split by thread the way the MPC host calls it.
//!
//! * [`Shared`] — identity, parameter table, sample rate, flags. Read and written from both
//!   threads, so everything mutable in it is atomic.
//! * [`AudioState`] — the running engine and the pending MIDI; touched **only** on the audio
//!   thread (`processReplacing` and the `effProcessEvents` that precedes it).
//! * [`Worker`] — a parked background thread that rebuilds the engine when a parameter
//!   changes on a node that cannot update in place, and hands the new engine to the audio
//!   thread through the lock-free [`seclab_runtime::engine_swap`].
//!
//! The engine is compiled once for a fixed [`QUANTUM`] and the host block is processed in
//! passes of at most that length, cut further at MIDI event offsets. So the host's block size
//! (32–512 frames on the MPC, and it may change at any time) never forces a rebuild and notes
//! start on the exact sample. Blocks that are whole quanta (64, 128, 256, 512) render
//! bit-identically; smaller or odd blocks (32, 96, 192) split the passes finer, so control-rate
//! modulation updates slightly more often — the same behaviour as the CLAP plugin.

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle, Thread};
use std::time::Duration;

use seclab_core::{NodeId, ProcessContext};
use seclab_engine::{engine_from_doc_with_values, BuildError};
use seclab_nodes::{io::AudioBus, BuildContext, Registry};
use seclab_project::ProjectDoc;
use seclab_runtime::{engine_swap, EngineReceiver, EngineSender, RtEngine};

use crate::denormal::FlushDenormals;
use crate::params::ParamTable;

/// Frames per engine pass. Fixed, so the engine never depends on the host block size.
pub const QUANTUM: usize = 64;

/// Most MIDI events kept per process call; later ones in the same block are dropped.
pub const MAX_EVENTS: usize = 256;

/// The output channels every SecLab MPC plugin has (one stereo pair).
pub const OUTPUTS: usize = 2;

/// Most parameters one node can have for an in-place update (more → rebuild instead).
const MAX_LIVE_PARAMS: usize = 32;

/// The kind of the node that brings host audio into a patch.
const AUDIO_IN_KIND: &str = "audio-in";

/// What the plugin tells the host about itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Info {
    /// Effect name; must equal `plugin.json`'s `name`.
    pub name: String,
    /// Vendor; must equal `plugin.json`'s `manufacturer`.
    pub vendor: String,
    /// Four-character-code id; must equal `plugin.json`'s `uid`.
    pub unique_id: i32,
    /// Plugin version (`1000` = 1.0.0).
    pub version: i32,
    /// An effect (the patch takes host audio through `audio-in`) rather than an instrument.
    pub is_effect: bool,
}

impl Info {
    /// Audio inputs: a stereo pair for an effect, none for an instrument.
    #[must_use]
    pub fn inputs(&self) -> usize {
        if self.is_effect {
            2
        } else {
            0
        }
    }
}

/// Whether `doc` processes host audio (contains an `audio-in` node).
#[must_use]
pub fn is_effect(doc: &ProjectDoc) -> bool {
    doc.nodes.iter().any(|n| n.node.kind == AUDIO_IN_KIND)
}

/// `major.minor.patch` → the VST2 version integer (`1000` = 1.0.0).
#[must_use]
pub fn vst_version(semver: &str) -> i32 {
    let core = semver.split(['-', '+']).next().unwrap_or("");
    let mut parts = core.split('.').map(|p| p.parse::<i32>().unwrap_or(0));
    let (major, minor, patch) = (
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
    );
    major * 1000 + minor.min(9) * 100 + patch.min(9) * 10
}

/// State both threads read and write.
pub struct Shared {
    info: Info,
    params: Arc<ParamTable>,
    sample_rate: AtomicU32,
    /// Set by resume / state load; the audio thread resets the engine on its next pass.
    reset_pending: AtomicBool,
}

impl Shared {
    /// The plugin's identity.
    #[must_use]
    pub fn info(&self) -> &Info {
        &self.info
    }

    /// The parameter table.
    #[must_use]
    pub fn params(&self) -> &ParamTable {
        &self.params
    }

    /// Records the host sample rate (the MPC runs at a fixed 44.1 kHz).
    pub fn set_sample_rate(&self, rate: f32) {
        if rate.is_finite() && rate > 0.0 {
            self.sample_rate.store(rate.to_bits(), Ordering::Relaxed);
        }
    }

    /// The current sample rate.
    #[must_use]
    pub fn sample_rate(&self) -> f32 {
        f32::from_bits(self.sample_rate.load(Ordering::Relaxed))
    }

    /// Resume (`effMainsChanged 1`): start from a clean engine state on the next pass.
    pub fn resume(&self) {
        self.reset_pending.store(true, Ordering::Release);
    }

    /// Restores a saved state chunk; see [`ParamTable::load_state`]. The new values reach the
    /// engine on the next pass like any parameter change.
    pub fn load_state(&self, data: &[u8]) -> bool {
        self.params.load_state(data)
    }
}

/// A MIDI note event waiting for its sample offset in the coming block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Note {
    On { key: u8, velocity: u8 },
    Off { key: u8 },
    AllOff,
}

#[derive(Clone, Copy, Debug)]
struct Event {
    offset: usize,
    note: Note,
}

/// Parses a short MIDI message into a note event (any channel). `None` for everything else.
fn parse_midi(bytes: [u8; 3]) -> Option<Note> {
    let [status, data1, data2] = bytes;
    let key = data1 & 0x7F;
    match status & 0xF0 {
        0x90 if data2 & 0x7F > 0 => Some(Note::On {
            key,
            velocity: data2 & 0x7F,
        }),
        0x80 | 0x90 => Some(Note::Off { key }),
        // All Sound Off (120) / All Notes Off (123).
        0xB0 if key == 120 || key == 123 => Some(Note::AllOff),
        _ => None,
    }
}

/// Audio-thread state: the engine and the MIDI for the coming block.
pub struct AudioState {
    engine: RtEngine,
    sink: Option<NodeId>,
    rx: EngineReceiver,
    ctx: BuildContext,
    /// The parameter values the running engine reflects, in host order.
    built: Vec<f32>,
    events: Vec<Event>,
    rebuild: RebuildHandle,
    swaps: u64,
}

impl AudioState {
    /// Queues a MIDI message for the coming [`process`](Self::process) call at `offset`
    /// frames into it. Allocation-free; events past [`MAX_EVENTS`] are dropped.
    pub fn push_midi(&mut self, offset: i32, bytes: [u8; 3]) {
        if let Some(note) = parse_midi(bytes) {
            if self.events.len() < MAX_EVENTS {
                self.events.push(Event {
                    offset: usize::try_from(offset).unwrap_or(0),
                    note,
                });
            }
        }
    }

    /// Engines received from the rebuild worker so far.
    #[must_use]
    pub fn swaps(&self) -> u64 {
        self.swaps
    }

    /// Renders one host block. `inputs` and `outputs` hold one slice per channel; every output
    /// slice is fully written (silence where the patch has no sound).
    pub fn process(&mut self, shared: &Shared, inputs: &[&[f32]], outputs: &mut [&mut [f32]]) {
        let frames = outputs.iter().map(|o| o.len()).min().unwrap_or(0);
        let mut in_ptrs = [std::ptr::null::<f32>(); OUTPUTS];
        for (slot, input) in in_ptrs.iter_mut().zip(inputs) {
            if input.len() >= frames {
                *slot = input.as_ptr();
            }
        }
        let mut out_ptrs = [std::ptr::null_mut::<f32>(); OUTPUTS];
        for (slot, output) in out_ptrs.iter_mut().zip(outputs.iter_mut()) {
            *slot = output.as_mut_ptr();
        }
        // SAFETY: every non-null pointer refers to at least `frames` samples of a slice that
        // stays borrowed for this call; inputs and outputs are distinct borrows.
        unsafe { self.process_raw(shared, &in_ptrs, &out_ptrs, frames) };
    }

    /// Renders one host block from raw channel pointers, as `processReplacing` provides them.
    ///
    /// The MPC processes **in place** (an input and an output pointer may be the same
    /// memory), so each pass reads its slice of input before writing the same slice of
    /// output and never reads input past what it has written.
    ///
    /// # Safety
    ///
    /// Each non-null pointer must address at least `frames` valid samples for the duration of
    /// the call, and nothing else may access those samples meanwhile.
    pub unsafe fn process_raw(
        &mut self,
        shared: &Shared,
        inputs: &[*const f32],
        outputs: &[*mut f32],
        frames: usize,
    ) {
        let _ftz = FlushDenormals::new();
        if self.rx.poll_swap(&mut self.engine) {
            self.swaps += 1;
        }
        if shared.reset_pending.swap(false, Ordering::AcqRel) {
            self.engine.reset();
        }
        self.apply_params(shared);

        // Stable sort by offset (events arrive nearly sorted and are few); late offsets are
        // clamped into the block.
        let last = frames.saturating_sub(1);
        for e in &mut self.events {
            e.offset = e.offset.min(last);
        }
        for i in 1..self.events.len() {
            let mut j = i;
            while j > 0 && self.events[j - 1].offset > self.events[j].offset {
                self.events.swap(j - 1, j);
                j -= 1;
            }
        }

        let sample_rate = shared.sample_rate();
        let is_effect = shared.info.is_effect;
        let mut next_event = 0;
        let mut done = 0;
        while done < frames {
            while next_event < self.events.len() && self.events[next_event].offset <= done {
                self.route(self.events[next_event].note);
                next_event += 1;
            }
            let mut end = (done + QUANTUM).min(frames);
            if let Some(e) = self.events.get(next_event) {
                end = end.min(e.offset);
            }
            let n = end - done;

            if is_effect {
                // SAFETY: the caller guarantees `frames` samples per non-null input; this pass
                // reads [done, end) before anything in that range is written.
                let left = unsafe { input_slice(inputs, 0, done, n) };
                let right = unsafe { input_slice(inputs, 1, done, n) };
                self.ctx.io.publish_input(&[left, right], n);
            }
            self.engine.process(&ProcessContext {
                sample_rate,
                frames: n,
            });
            let sink = self.sink.and_then(|s| self.engine.node_output(s));
            for (channel, &ptr) in outputs.iter().enumerate() {
                if ptr.is_null() {
                    continue;
                }
                // SAFETY: the caller guarantees `frames` samples at `ptr`; the input slices of
                // this pass are no longer used.
                let dst = unsafe { std::slice::from_raw_parts_mut(ptr.add(done), n) };
                let src = sink.and_then(|buf| match buf.channels() {
                    0 => None,
                    1 => buf.channel(0),
                    c => buf.channel(channel.min(c - 1)),
                });
                match src {
                    Some(src) if src.len() >= n => dst.copy_from_slice(&src[..n]),
                    _ => dst.fill(0.0),
                }
            }
            done = end;
        }
        self.events.clear();
    }

    /// Pushes changed parameter values into the running engine: in place where the node
    /// supports it, otherwise by asking the worker for a rebuilt engine. Allocation-free.
    fn apply_params(&mut self, shared: &Shared) {
        let params = shared.params.as_slice();
        let mut needs_rebuild = false;
        let mut i = 0;
        while i < params.len() {
            let node = params[i].node;
            let mut values = [0.0_f32; MAX_LIVE_PARAMS];
            let mut n = 0;
            let mut changed = false;
            let mut j = i;
            while j < params.len() && params[j].node == node {
                let v = params[j].plain();
                if self.built[j].to_bits() != v.to_bits() {
                    changed = true;
                }
                if n < MAX_LIVE_PARAMS {
                    values[n] = v;
                }
                n += 1;
                j += 1;
            }
            if changed {
                let live = n <= MAX_LIVE_PARAMS && self.engine.set_doc_params(node, &values[..n]);
                needs_rebuild |= !live;
                for (slot, p) in self.built[i..j].iter_mut().zip(&params[i..j]) {
                    *slot = p.plain();
                }
            }
            i = j;
        }
        if needs_rebuild {
            self.rebuild.request();
        }
    }

    fn route(&self, note: Note) {
        let (mono, poly) = (&self.ctx.notes, &self.ctx.poly);
        match note {
            Note::On { key, velocity } => {
                mono.note_on(key, velocity);
                poly.note_on(key, velocity);
            }
            Note::Off { key } => {
                mono.note_off(key);
                poly.note_off(key);
            }
            Note::AllOff => {
                for key in 0..=127 {
                    mono.note_off(key);
                    poly.note_off(key);
                }
            }
        }
    }
}

/// The input samples `[start, start + n)` of `channel`, or silence for a missing channel.
///
/// # Safety
///
/// A non-null `inputs[channel]` must address at least `start + n` valid samples.
unsafe fn input_slice<'a>(
    inputs: &[*const f32],
    channel: usize,
    start: usize,
    n: usize,
) -> &'a [f32] {
    const SILENCE: [f32; QUANTUM] = [0.0; QUANTUM];
    match inputs.get(channel) {
        // SAFETY: guaranteed by the caller.
        Some(&ptr) if !ptr.is_null() => unsafe { std::slice::from_raw_parts(ptr.add(start), n) },
        _ => &SILENCE[..n.min(QUANTUM)],
    }
}

/// Flags shared by the audio thread and the rebuild worker.
struct RebuildFlags {
    dirty: AtomicBool,
    stop: AtomicBool,
    builds: AtomicU64,
}

/// The audio thread's side of the worker: request a rebuild without allocating or locking.
struct RebuildHandle {
    flags: Arc<RebuildFlags>,
    thread: Thread,
}

impl RebuildHandle {
    fn request(&self) {
        self.flags.dirty.store(true, Ordering::Release);
        self.thread.unpark();
    }
}

/// The background thread that rebuilds the engine off the audio thread. Stops and joins on
/// drop.
pub struct Worker {
    flags: Arc<RebuildFlags>,
    handle: Option<JoinHandle<()>>,
}

impl Worker {
    /// Engines this worker has built so far.
    #[must_use]
    pub fn builds(&self) -> u64 {
        self.flags.builds.load(Ordering::Acquire)
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        self.flags.stop.store(true, Ordering::Release);
        if let Some(handle) = self.handle.take() {
            handle.thread().unpark();
            let _ = handle.join();
        }
    }
}

struct WorkerJob {
    doc: ProjectDoc,
    registry: Registry,
    ctx: BuildContext,
    params: Arc<ParamTable>,
    tx: EngineSender,
    flags: Arc<RebuildFlags>,
}

impl WorkerJob {
    fn run(self) {
        while !self.flags.stop.load(Ordering::Acquire) {
            if self.flags.dirty.swap(false, Ordering::AcqRel) {
                let values = self.params.values_by_node();
                if let Ok((engine, _)) = engine_from_doc_with_values(
                    &self.doc,
                    &self.registry,
                    &self.ctx,
                    QUANTUM,
                    &values,
                ) {
                    self.tx.install(engine);
                    self.flags.builds.fetch_add(1, Ordering::AcqRel);
                }
            }
            // Free the engine the audio thread retired (never dropped on the audio thread).
            self.tx.collect();
            thread::park_timeout(Duration::from_millis(50));
        }
    }
}

/// Compiles `doc` into a ready plugin: the shared state, the audio-thread state and the
/// rebuild worker. Runs on the host's UI thread (it allocates and spawns a thread).
///
/// # Errors
///
/// Returns [`BuildError`] if the patch does not compile, or [`BuildError::Engine`] if the
/// worker thread cannot be started.
pub fn instantiate(
    doc: ProjectDoc,
    mut info: Info,
) -> Result<(Arc<Shared>, AudioState, Worker), BuildError> {
    let registry = Registry::with_builtins();
    info.is_effect = is_effect(&doc);
    let params = Arc::new(ParamTable::for_doc(&doc, &registry));
    let ctx = BuildContext {
        io: AudioBus::new(QUANTUM),
        ..BuildContext::default()
    };
    let values = params.values_by_node();
    let (engine, sink) = engine_from_doc_with_values(&doc, &registry, &ctx, QUANTUM, &values)?;
    let built = params.as_slice().iter().map(|p| p.plain()).collect();

    let (tx, rx) = engine_swap();
    let flags = Arc::new(RebuildFlags {
        dirty: AtomicBool::new(false),
        stop: AtomicBool::new(false),
        builds: AtomicU64::new(0),
    });
    let job = WorkerJob {
        doc,
        registry,
        ctx: ctx.clone(),
        params: Arc::clone(&params),
        tx,
        flags: Arc::clone(&flags),
    };
    let handle = thread::Builder::new()
        .name("seclab-rebuild".into())
        .spawn(move || job.run())
        .map_err(|e| BuildError::Engine(format!("rebuild thread: {e}")))?;
    let rebuild = RebuildHandle {
        flags: Arc::clone(&flags),
        thread: handle.thread().clone(),
    };

    let shared = Arc::new(Shared {
        info,
        params,
        sample_rate: AtomicU32::new(44_100.0_f32.to_bits()),
        reset_pending: AtomicBool::new(false),
    });
    let audio = AudioState {
        engine,
        sink,
        rx,
        ctx,
        built,
        events: Vec::with_capacity(MAX_EVENTS),
        rebuild,
        swaps: 0,
    };
    let worker = Worker {
        flags,
        handle: Some(handle),
    };
    Ok((shared, audio, worker))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    fn info() -> Info {
        Info {
            name: "Test".into(),
            vendor: "ice1x".into(),
            unique_id: crate::abi::fourcc(b"Test"),
            version: 1000,
            is_effect: false,
        }
    }

    fn minitaur() -> ProjectDoc {
        seclab_engine::default_patch(&Registry::with_builtins())
    }

    fn render(audio: &mut AudioState, shared: &Shared, frames: usize) -> [Vec<f32>; 2] {
        let mut l = vec![f32::NAN; frames];
        let mut r = vec![f32::NAN; frames];
        audio.process(shared, &[], &mut [&mut l, &mut r]);
        [l, r]
    }

    fn peak(buf: &[f32]) -> f32 {
        buf.iter().fold(0.0_f32, |m, s| m.max(s.abs()))
    }

    #[test]
    fn midi_messages_map_to_notes_on_any_channel() {
        assert_eq!(
            parse_midi([0x93, 60, 100]),
            Some(Note::On {
                key: 60,
                velocity: 100
            })
        );
        assert_eq!(parse_midi([0x90, 60, 0]), Some(Note::Off { key: 60 }));
        assert_eq!(parse_midi([0x85, 61, 64]), Some(Note::Off { key: 61 }));
        assert_eq!(parse_midi([0xB0, 123, 0]), Some(Note::AllOff));
        assert_eq!(parse_midi([0xB0, 120, 0]), Some(Note::AllOff));
        assert_eq!(parse_midi([0xB0, 74, 10]), None);
        assert_eq!(parse_midi([0xE0, 0, 64]), None);
    }

    #[test]
    fn vst_versions_pack_like_the_sdk() {
        assert_eq!(vst_version("1.0.0"), 1000);
        assert_eq!(vst_version("0.1.0-beta.1"), 100);
        assert_eq!(vst_version("2.3.4"), 2340);
        assert_eq!(vst_version("garbage"), 0);
    }

    #[test]
    fn an_instrument_patch_has_no_inputs() {
        let (shared, _audio, _worker) = instantiate(minitaur(), info()).unwrap();
        assert!(!shared.info().is_effect);
        assert_eq!(shared.info().inputs(), 0);
        assert!(!shared.params().is_empty());
    }

    #[test]
    fn every_block_size_is_fully_written_and_silent_without_notes() {
        let (shared, mut audio, _worker) = instantiate(minitaur(), info()).unwrap();
        for frames in [1, 32, 64, 96, 128, 192, 256, 512, 1000] {
            let [l, r] = render(&mut audio, &shared, frames);
            assert!(l.iter().chain(&r).all(|&s| s == 0.0), "{frames} frames");
        }
    }

    #[test]
    fn a_note_starts_on_its_exact_sample() {
        let (shared, mut audio, _worker) = instantiate(minitaur(), info()).unwrap();
        audio.push_midi(37, [0x90, 45, 127]);
        let [l, r] = render(&mut audio, &shared, 128);
        assert!(l[..37].iter().all(|&s| s == 0.0), "silent before the note");
        let mut later = render(&mut audio, &shared, 512)[0].clone();
        later.extend_from_slice(&l[37..]);
        assert!(peak(&later) > 1e-3, "the note sounds");
        assert_eq!(l, r, "a mono patch is copied to both sides");
        assert!(l.iter().all(|s| s.is_finite()));
    }

    #[test]
    fn note_off_and_all_notes_off_return_to_silence() {
        for off in [[0x80, 45, 0], [0x90, 45, 0], [0xB0, 123, 0]] {
            let (shared, mut audio, _worker) = instantiate(minitaur(), info()).unwrap();
            audio.push_midi(0, [0x90, 45, 127]);
            render(&mut audio, &shared, 4096);
            audio.push_midi(0, off);
            let mut tail = 1.0;
            for _ in 0..200 {
                tail = peak(&render(&mut audio, &shared, 512)[0]);
            }
            assert!(tail < 1e-3, "{off:?}: release decays to silence ({tail})");
        }
    }

    fn render_note(block: usize) -> Vec<f32> {
        let (shared, mut audio, _worker) = instantiate(minitaur(), info()).unwrap();
        audio.push_midi(0, [0x90, 40, 110]);
        let mut out = Vec::new();
        while out.len() < 4096 {
            out.extend(render(&mut audio, &shared, block)[0].iter().copied());
        }
        out.truncate(4096);
        out
    }

    #[test]
    fn blocks_that_are_whole_quanta_sound_identical() {
        let reference = render_note(QUANTUM);
        assert_eq!(render_note(128), reference);
        assert_eq!(render_note(512), reference);
    }

    #[test]
    fn smaller_and_odd_blocks_still_play_the_note() {
        // Blocks that are not whole quanta (the MPC offers 32, 96, 192) split the engine passes
        // finer, so control-rate modulation updates more often: the same note, not bit-equal.
        let reference = render_note(QUANTUM);
        for block in [32, 96, 192] {
            let out = render_note(block);
            assert!(out.iter().all(|s| s.is_finite()));
            let ratio = peak(&out) / peak(&reference);
            assert!(
                (0.8..1.25).contains(&ratio),
                "block {block}: peak ratio {ratio}"
            );
        }
    }

    #[test]
    fn events_past_the_limit_are_dropped_not_reallocated() {
        let (shared, mut audio, _worker) = instantiate(minitaur(), info()).unwrap();
        let cap = audio.events.capacity();
        for i in 0..(MAX_EVENTS + 50) {
            audio.push_midi(0, [0x90, (i % 128) as u8, 1]);
        }
        assert_eq!(audio.events.len(), MAX_EVENTS);
        assert_eq!(audio.events.capacity(), cap);
        render(&mut audio, &shared, 64);
        assert!(audio.events.is_empty());
    }

    /// `audio-in` → `<kind>` → `audio-out`: a one-node effect patch.
    fn effect_through(kind: &str, values: Vec<f32>) -> ProjectDoc {
        use seclab_core::PortId;
        let registry = Registry::with_builtins();
        let mut g = seclab_core::Graph::new();
        let input = g.add_node(registry.graph_node("audio-in").unwrap());
        let fx = g.add_node(registry.graph_node(kind).unwrap());
        let output = g.add_node(registry.graph_node("audio-out").unwrap());
        g.connect(input, PortId(0), fx, PortId(0)).unwrap();
        g.connect(fx, PortId(0), output, PortId(0)).unwrap();
        let mut doc = ProjectDoc::from_graph(&g);
        let id = doc.nodes.iter().find(|n| n.node.kind == kind).unwrap().id;
        assert!(doc.set_node_values(id, values));
        doc
    }

    /// The bitcrusher has no in-place parameter update: a change needs a rebuilt engine.
    fn bitcrusher_effect() -> ProjectDoc {
        let registry = Registry::with_builtins();
        let defaults = registry.get("bitcrusher").unwrap().params();
        effect_through("bitcrusher", defaults.iter().map(|p| p.default).collect())
    }

    #[test]
    fn a_change_on_a_rebuild_only_node_arrives_through_the_worker() {
        let (shared, mut audio, worker) = instantiate(bitcrusher_effect(), info()).unwrap();
        let p = shared
            .params()
            .as_slice()
            .iter()
            .find(|p| p.max > p.min && !p.name.contains("channel"))
            .expect("a bitcrusher parameter");
        p.set_normalized(if p.normalized() > 0.5 { 0.0 } else { 1.0 });
        render(&mut audio, &shared, 64);
        let deadline = Instant::now() + Duration::from_secs(5);
        while audio.swaps() == 0 && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(5));
            render(&mut audio, &shared, 64);
        }
        assert_eq!(worker.builds(), 1);
        assert_eq!(
            audio.swaps(),
            1,
            "the rebuilt engine reached the audio thread"
        );
    }

    #[test]
    fn unchanged_parameters_never_rebuild() {
        let (shared, mut audio, worker) = instantiate(minitaur(), info()).unwrap();
        // The host's "parameter 0 nudge" on every prepare: away and straight back.
        let p0 = shared.params().get(0).unwrap();
        let v = p0.normalized();
        p0.set_normalized(if v > 0.5 { 0.0 } else { 1.0 });
        p0.set_normalized(v);
        for _ in 0..10 {
            render(&mut audio, &shared, 128);
        }
        thread::sleep(Duration::from_millis(100));
        assert_eq!(worker.builds(), 0);
        assert_eq!(audio.swaps(), 0);
    }

    #[test]
    fn resume_resets_a_sounding_engine() {
        let (shared, mut audio, _worker) = instantiate(minitaur(), info()).unwrap();
        audio.push_midi(0, [0x90, 45, 127]);
        render(&mut audio, &shared, 2048);
        audio.push_midi(0, [0x80, 45, 0]);
        shared.resume();
        // A reset engine has no release tail left to play.
        let [l, _] = render(&mut audio, &shared, 128);
        assert!(peak(&l) < 1e-6, "peak after resume: {}", peak(&l));
    }

    /// `audio-in` → `attenuvert` (×0.5) → `audio-out`: a minimal effect patch.
    fn half_gain_effect() -> ProjectDoc {
        effect_through("attenuvert", vec![0.5, 0.0])
    }

    #[test]
    fn an_effect_patch_processes_host_audio_in_place() {
        let (shared, mut audio, _worker) = instantiate(half_gain_effect(), info()).unwrap();
        assert!(shared.info().is_effect);
        assert_eq!(shared.info().inputs(), 2);
        let frames = 200;
        let mut l: Vec<f32> = (0..frames).map(|i| (i as f32 * 0.01).sin()).collect();
        let mut r = l.clone();
        let expected: Vec<f32> = l.iter().map(|s| s * 0.5).collect();
        let ptrs = [l.as_mut_ptr(), r.as_mut_ptr()];
        let ins = [ptrs[0].cast_const(), ptrs[1].cast_const()];
        // SAFETY: both buffers hold `frames` samples; input and output alias on purpose.
        unsafe { audio.process_raw(&shared, &ins, &ptrs, frames) };
        for (got, want) in l.iter().zip(&expected) {
            assert!((got - want).abs() < 1e-6, "{got} vs {want}");
        }
        assert_eq!(l, r, "the mono effect output is copied to both sides");
    }

    #[test]
    fn worker_shuts_down_on_drop() {
        let (_shared, _audio, worker) = instantiate(minitaur(), info()).unwrap();
        let started = Instant::now();
        drop(worker);
        assert!(started.elapsed() < Duration::from_secs(1));
    }
}
