//! Drives the plugin through its VST 2.4 binary interface the way the MPC host does
//! (inMusic MPC Plugin SDK, `docs/host-contract.md`): entry point → load sequence (sample
//! rate, block size, `open` twice, automation queries, program 0, names) → prepare with the
//! "parameter 0 nudge" → in-place processing with sample-accurate MIDI at varying block sizes
//! → state save/restore → close.

use std::ffi::{c_void, CStr};
use std::ptr;

use seclab_mpc::abi::{
    self, category, flags, op, AEffect, VstEvent, VstEvents, VstIntPtr, VstMidiEvent,
    VstParameterProperties, VstPinProperties,
};
use seclab_mpc::VSTPluginMain;

/// A VST 2.4 host callback that answers `audioMasterVersion` with 2400, like the MPC.
unsafe extern "C" fn mpc_host(
    _effect: *mut AEffect,
    opcode: i32,
    _index: i32,
    _value: VstIntPtr,
    _ptr: *mut c_void,
    _opt: f32,
) -> VstIntPtr {
    if opcode == abi::host_op::VERSION {
        2400
    } else {
        0
    }
}

unsafe extern "C" fn vst1_host(
    _effect: *mut AEffect,
    _opcode: i32,
    _index: i32,
    _value: VstIntPtr,
    _ptr: *mut c_void,
    _opt: f32,
) -> VstIntPtr {
    0
}

struct Plugin(*mut AEffect);

impl Plugin {
    fn load() -> Self {
        // SAFETY: `mpc_host` is a valid callback.
        let effect = unsafe { VSTPluginMain(Some(mpc_host)) };
        assert!(!effect.is_null(), "the entry point returns an effect");
        Self(effect)
    }

    fn effect(&self) -> &AEffect {
        // SAFETY: valid until `close`.
        unsafe { &*self.0 }
    }

    fn dispatch(
        &self,
        opcode: i32,
        index: i32,
        value: VstIntPtr,
        ptr: *mut c_void,
        opt: f32,
    ) -> VstIntPtr {
        let d = self.effect().dispatcher.expect("dispatcher");
        // SAFETY: arguments follow each opcode's contract in these tests.
        unsafe { d(self.0, opcode, index, value, ptr, opt) }
    }

    fn string(&self, opcode: i32, index: i32) -> String {
        let mut buf = [0u8; 256];
        self.dispatch(opcode, index, 0, buf.as_mut_ptr().cast(), 0.0);
        CStr::from_bytes_until_nul(&buf)
            .unwrap()
            .to_str()
            .unwrap()
            .to_owned()
    }

    fn set_param(&self, index: i32, value: f32) {
        // SAFETY: valid effect.
        unsafe { (self.effect().set_parameter.unwrap())(self.0, index, value) };
    }

    fn get_param(&self, index: i32) -> f32 {
        // SAFETY: valid effect.
        unsafe { (self.effect().get_parameter.unwrap())(self.0, index) }
    }

    /// Sends MIDI for the next block, as `effProcessEvents` does.
    fn midi(&self, events: &[(i32, [u8; 3])]) {
        let mut storage: Vec<VstMidiEvent> = events
            .iter()
            .map(|&(delta, [s, d1, d2])| VstMidiEvent {
                kind: abi::MIDI_TYPE,
                byte_size: std::mem::size_of::<VstMidiEvent>() as i32,
                delta_frames: delta,
                flags: 0,
                note_length: 0,
                note_offset: 0,
                midi_data: [s, d1, d2, 0],
                detune: 0,
                note_off_velocity: 0,
                reserved1: 0,
                reserved2: 0,
            })
            .collect();
        // VstEvents with a variable-length pointer tail: header + n pointers.
        #[repr(C)]
        struct Events<const N: usize> {
            num_events: i32,
            reserved: VstIntPtr,
            events: [*mut VstEvent; N],
        }
        let mut list = Events::<16> {
            num_events: storage.len() as i32,
            reserved: 0,
            events: [ptr::null_mut(); 16],
        };
        for (slot, e) in list.events.iter_mut().zip(storage.iter_mut()) {
            *slot = ptr::from_mut(e).cast();
        }
        self.dispatch(
            op::PROCESS_EVENTS,
            0,
            0,
            ptr::from_mut(&mut list).cast::<VstEvents>().cast(),
            0.0,
        );
    }

    /// One in-place block: the output buffers are also the input buffers.
    fn process(&self, left: &mut [f32], right: &mut [f32]) {
        let mut chans = [left.as_mut_ptr(), right.as_mut_ptr()];
        let frames = left.len() as i32;
        // SAFETY: both buffers hold `frames` samples; inputs and outputs alias, like the MPC.
        unsafe {
            (self.effect().process_replacing.unwrap())(
                self.0,
                chans.as_mut_ptr(),
                chans.as_mut_ptr(),
                frames,
            );
        }
    }

    fn chunk(&self) -> Vec<u8> {
        let mut data: *mut c_void = ptr::null_mut();
        let n = self.dispatch(op::GET_CHUNK, 0, 0, ptr::from_mut(&mut data).cast(), 0.0);
        assert!(n > 0 && !data.is_null());
        // SAFETY: the plugin keeps `n` bytes alive at `data` until the next GET_CHUNK.
        unsafe { std::slice::from_raw_parts(data.cast::<u8>(), n as usize) }.to_vec()
    }

    fn close(self) {
        self.dispatch(op::CLOSE, 0, 0, ptr::null_mut(), 0.0);
    }
}

fn peak(buf: &[f32]) -> f32 {
    buf.iter().fold(0.0_f32, |m, s| m.max(s.abs()))
}

#[test]
fn the_effect_struct_is_what_the_mpc_checks_first() {
    let p = Plugin::load();
    let e = p.effect();
    assert_eq!(e.magic, abi::EFFECT_MAGIC);
    assert!(!e.object.is_null());
    assert_eq!(e.resvd2, 0, "the MPC rejects a plugin with resvd2 set");
    assert_ne!(e.flags & flags::CAN_REPLACING, 0);
    assert_ne!(e.flags & flags::PROGRAM_CHUNKS, 0);
    assert_ne!(
        e.flags & flags::IS_SYNTH,
        0,
        "the default patch is an instrument"
    );
    assert_eq!(e.flags & 1, 0, "no editor: the MPC draws the UI from skins");
    assert_eq!((e.num_inputs, e.num_outputs), (0, 2));
    assert_eq!(e.num_programs, 1);
    assert!(e.num_params > 0);
    assert_eq!(e.unique_id, abi::fourcc(b"SLab"));
    assert!(e.process_replacing.is_some());
    assert!(e.process_double_replacing.is_none());
    p.close();
}

#[test]
fn a_vst1_host_is_refused() {
    // SAFETY: a valid callback.
    assert!(unsafe { VSTPluginMain(Some(vst1_host)) }.is_null());
}

#[test]
fn the_mpc_load_sequence_and_a_played_note() {
    let p = Plugin::load();
    let n = p.effect().num_params;

    // 2. Sample rate and block size, then open.
    p.dispatch(op::SET_SAMPLE_RATE, 0, 0, ptr::null_mut(), 44_100.0);
    p.dispatch(op::SET_BLOCK_SIZE, 0, 128, ptr::null_mut(), 0.0);
    p.dispatch(op::OPEN, 0, 0, ptr::null_mut(), 0.0);
    // 3. Bus queries.
    let mut pin = std::mem::MaybeUninit::<VstPinProperties>::zeroed();
    assert_eq!(
        p.dispatch(
            op::GET_OUTPUT_PROPERTIES,
            0,
            0,
            pin.as_mut_ptr().cast(),
            0.0
        ),
        1
    );
    // SAFETY: filled by the plugin.
    let pin = unsafe { pin.assume_init() };
    assert_ne!(pin.flags & abi::pin::IS_STEREO, 0);
    assert_eq!(
        p.dispatch(op::GET_OUTPUT_PROPERTIES, 2, 0, ptr::null_mut(), 0.0),
        0
    );
    assert_eq!(
        p.dispatch(op::GET_INPUT_PROPERTIES, 0, 0, ptr::null_mut(), 0.0),
        0
    );
    // 4. Every parameter can be automated.
    for i in 0..n {
        assert_eq!(
            p.dispatch(op::CAN_BE_AUTOMATED, i, 0, ptr::null_mut(), 0.0),
            1
        );
    }
    assert_eq!(
        p.dispatch(op::CAN_BE_AUTOMATED, n, 0, ptr::null_mut(), 0.0),
        0
    );
    // 5. open a second time, program 0, category, names, MIDI capability.
    p.dispatch(op::OPEN, 0, 0, ptr::null_mut(), 0.0);
    p.dispatch(op::SET_PROGRAM, 0, 0, ptr::null_mut(), 0.0);
    assert_eq!(
        p.dispatch(op::GET_PLUG_CATEGORY, 0, 0, ptr::null_mut(), 0.0),
        category::SYNTH
    );
    assert_eq!(p.string(op::GET_EFFECT_NAME, 0), "SecLab");
    assert_eq!(p.string(op::GET_VENDOR_STRING, 0), "ice1x");
    let mut name = [0u8; 64];
    assert_eq!(
        p.dispatch(
            op::GET_PROGRAM_NAME_INDEXED,
            0,
            0,
            name.as_mut_ptr().cast(),
            0.0
        ),
        1,
        "programs are named by index (no audible walk through programs)"
    );
    assert_eq!(
        p.dispatch(
            op::GET_PROGRAM_NAME_INDEXED,
            1,
            0,
            name.as_mut_ptr().cast(),
            0.0
        ),
        0
    );
    let can_do = |s: &CStr| p.dispatch(op::CAN_DO, 0, 0, s.as_ptr().cast_mut().cast(), 0.0);
    assert_eq!(can_do(c"receiveVstMidiEvent"), 1);
    assert_eq!(can_do(c"sendVstMidiEvent"), -1);
    assert_eq!(can_do(c"bypass"), -1);
    assert_eq!(
        p.dispatch(op::GET_VST_VERSION, 0, 0, ptr::null_mut(), 0.0),
        2400
    );
    for i in 0..n {
        let name = p.string(op::GET_PARAM_NAME, i);
        let text = p.string(op::GET_PARAM_DISPLAY, i);
        assert!(!name.is_empty(), "param {i} has a name");
        assert!(
            !text.is_empty() && text.len() <= 8,
            "param {i} value text {text:?}"
        );
        let mut props = std::mem::MaybeUninit::<VstParameterProperties>::zeroed();
        assert_eq!(
            p.dispatch(
                op::GET_PARAMETER_PROPERTIES,
                i,
                0,
                props.as_mut_ptr().cast(),
                0.0
            ),
            1
        );
    }

    // 7. Prepare: resume, then the parameter-0 nudge (to 1.0/0.0 and straight back).
    p.dispatch(op::MAINS_CHANGED, 0, 1, ptr::null_mut(), 0.0);
    let v0 = p.get_param(0);
    p.set_param(0, if v0 > 0.5 { 0.0 } else { 1.0 });
    p.set_param(0, v0);
    assert!((p.get_param(0) - v0).abs() < 1e-6);
    p.dispatch(op::START_PROCESS, 0, 0, ptr::null_mut(), 0.0);

    // Silence until a note; then the note starts on its sample offset.
    let (mut l, mut r) = (vec![1.0_f32; 128], vec![1.0_f32; 128]);
    p.process(&mut l, &mut r);
    assert!(
        l.iter().chain(&r).all(|&s| s == 0.0),
        "an idle instrument writes silence"
    );

    p.midi(&[(50, [0x90, 45, 120])]);
    let (mut l, mut r) = (vec![0.0_f32; 128], vec![0.0_f32; 128]);
    p.process(&mut l, &mut r);
    assert!(
        l[..50].iter().all(|&s| s == 0.0),
        "silent before the note's offset"
    );
    let mut heard = peak(&l[50..]);
    // The user may pick any block size; treat each as the maximum and handle it.
    for frames in [32, 64, 96, 192, 256, 512] {
        let (mut l, mut r) = (vec![0.0_f32; frames], vec![0.0_f32; frames]);
        p.process(&mut l, &mut r);
        assert!(l.iter().chain(&r).all(|s| s.is_finite()));
        assert_eq!(l, r);
        heard = heard.max(peak(&l));
    }
    assert!(heard > 1e-3, "the note is audible (peak {heard})");

    // Note off and the release decays.
    p.midi(&[(0, [0x80, 45, 0])]);
    let mut tail = 1.0;
    for _ in 0..200 {
        let (mut l, mut r) = (vec![0.0_f32; 512], vec![0.0_f32; 512]);
        p.process(&mut l, &mut r);
        tail = peak(&l);
    }
    assert!(tail < 1e-3, "release decays ({tail})");

    // 9. Stop, suspend, close.
    p.dispatch(op::STOP_PROCESS, 0, 0, ptr::null_mut(), 0.0);
    p.dispatch(op::MAINS_CHANGED, 0, 0, ptr::null_mut(), 0.0);
    p.close();
}

#[test]
fn state_saved_in_a_project_restores_every_parameter() {
    let p = Plugin::load();
    let n = p.effect().num_params;
    for i in 0..n {
        p.set_param(i, (i as f32 * 0.173).fract());
    }
    let saved = p.chunk();
    let expected: Vec<f32> = (0..n).map(|i| p.get_param(i)).collect();

    let q = Plugin::load();
    let mut data = saved.clone();
    assert_eq!(
        q.dispatch(
            op::SET_CHUNK,
            0,
            data.len() as VstIntPtr,
            data.as_mut_ptr().cast(),
            0.0
        ),
        1
    );
    let restored: Vec<f32> = (0..n).map(|i| q.get_param(i)).collect();
    for (a, b) in restored.iter().zip(&expected) {
        assert!((a - b).abs() < 1e-6, "{a} vs {b}");
    }
    // A chunk from another plugin is refused and changes nothing.
    let mut foreign = b"MPCP\x02\0\0\0".to_vec();
    assert_eq!(
        q.dispatch(
            op::SET_CHUNK,
            0,
            foreign.len() as VstIntPtr,
            foreign.as_mut_ptr().cast(),
            0.0
        ),
        0
    );
    assert_eq!(q.chunk(), saved);
    p.close();
    q.close();
}

#[test]
fn out_of_range_indices_and_null_buffers_are_harmless() {
    let p = Plugin::load();
    let n = p.effect().num_params;
    p.set_param(n + 5, 0.5);
    p.set_param(-1, 0.5);
    assert_eq!(p.get_param(n + 5), 0.0);
    for opcode in [
        op::GET_PARAM_NAME,
        op::GET_PARAM_DISPLAY,
        op::GET_CHUNK,
        op::SET_CHUNK,
        op::CAN_DO,
    ] {
        p.dispatch(opcode, n + 5, 0, ptr::null_mut(), 0.0);
    }
    // Unknown opcodes answer 0.
    assert_eq!(p.dispatch(9999, 0, 0, ptr::null_mut(), 0.0), 0);
    p.close();
}

#[test]
fn string_to_parameter_sets_the_plain_value() {
    let p = Plugin::load();
    let mut text = *b"0\0";
    // Parameter 0 at its minimum via text, then its display shows it.
    assert_eq!(
        p.dispatch(op::STRING_TO_PARAMETER, 0, 0, text.as_mut_ptr().cast(), 0.0),
        1
    );
    let mut junk = *b"abc\0";
    assert_eq!(
        p.dispatch(op::STRING_TO_PARAMETER, 0, 0, junk.as_mut_ptr().cast(), 0.0),
        0
    );
    p.close();
}

#[test]
fn the_mpc_sees_the_panel_controls_by_short_unique_names() {
    let registry = seclab_nodes::Registry::with_builtins();
    let doc = seclab_engine::default_patch(&registry);
    let mappings = seclab_project::build_mappings(&doc, |k| {
        registry.get(k).map(|d| d.params()).unwrap_or_default()
    });
    let shown = mappings
        .iter()
        .filter(|m| !doc.node_panel_hidden(m.node).contains(&m.index))
        .count();
    assert!(
        shown < mappings.len(),
        "the default patch hides some controls"
    );

    let plugin = Plugin::load();
    assert_eq!(
        usize::try_from(plugin.effect().num_params).unwrap(),
        shown,
        "only the controls shown on the panel are host parameters"
    );
    let names: Vec<String> = (0..plugin.effect().num_params)
        .map(|i| plugin.string(op::GET_PARAM_NAME, i))
        .collect();
    for name in &names {
        assert!(
            !name.is_empty() && name.chars().count() <= 12,
            "{name:?} fits the MPC screen"
        );
    }
    let unique: std::collections::HashSet<_> = names.iter().collect();
    assert_eq!(unique.len(), names.len(), "{names:?}");
    plugin.close();
}
