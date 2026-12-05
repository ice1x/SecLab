//! The MPC host contract (SDK `host-contract.md`): the audio thread must never allocate, free
//! or block. This binary installs a counting global allocator that counts only on the thread
//! that armed it, then drives the plugin through its VST 2.4 interface the way the MPC's audio
//! thread does — MIDI, parameter writes from screen and knobs, in-place blocks of every size —
//! and requires zero allocations and frees inside those calls, including while a background
//! rebuild of the engine is handed over.

mod common;

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::ffi::{c_void, CStr};
use std::ptr;
use std::time::{Duration, Instant};

use seclab_mpc::abi::{self, op, AEffect, VstEvent, VstEvents, VstIntPtr, VstMidiEvent};
use seclab_mpc::VSTPluginMain;

struct Counting;

thread_local! {
    static ARMED: Cell<bool> = const { Cell::new(false) };
    static COUNT: Cell<usize> = const { Cell::new(0) };
}

fn note() {
    let _ = ARMED.try_with(|armed| {
        if armed.get() {
            COUNT.with(|c| c.set(c.get() + 1));
        }
    });
}

// SAFETY: forwards every call to the system allocator unchanged.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        note();
        // SAFETY: forwarded.
        unsafe { System.alloc(layout) }
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        note();
        // SAFETY: forwarded.
        unsafe { System.alloc_zeroed(layout) }
    }
    unsafe fn realloc(&self, p: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        note();
        // SAFETY: forwarded.
        unsafe { System.realloc(p, layout, size) }
    }
    unsafe fn dealloc(&self, p: *mut u8, layout: Layout) {
        note();
        // SAFETY: forwarded.
        unsafe { System.dealloc(p, layout) }
    }
}

#[global_allocator]
static ALLOC: Counting = Counting;

/// Runs `f` and returns how many allocations and frees it made on this thread.
fn heap_calls(f: impl FnOnce()) -> usize {
    COUNT.with(|c| c.set(0));
    ARMED.with(|a| a.set(true));
    f();
    ARMED.with(|a| a.set(false));
    COUNT.with(Cell::get)
}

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

struct Plugin(*mut AEffect);

impl Plugin {
    fn dispatch(&self, opcode: i32, index: i32, value: VstIntPtr, p: *mut c_void, opt: f32) {
        // SAFETY: a live effect; every call here follows its opcode's contract.
        unsafe { ((*self.0).dispatcher.unwrap())(self.0, opcode, index, value, p, opt) };
    }

    fn num_params(&self) -> i32 {
        // SAFETY: a live effect.
        unsafe { (*self.0).num_params }
    }

    fn param_name(&self, index: i32) -> String {
        let mut buf = [0u8; 64];
        self.dispatch(op::GET_PARAM_NAME, index, 0, buf.as_mut_ptr().cast(), 0.0);
        CStr::from_bytes_until_nul(&buf)
            .unwrap()
            .to_string_lossy()
            .into_owned()
    }

    /// The MPC's load sequence, then prepare at 44.1 kHz with up to 512-frame blocks.
    fn prepare(&self) {
        self.dispatch(op::SET_SAMPLE_RATE, 0, 0, ptr::null_mut(), 44_100.0);
        self.dispatch(op::SET_BLOCK_SIZE, 0, 512, ptr::null_mut(), 0.0);
        self.dispatch(op::OPEN, 0, 0, ptr::null_mut(), 0.0);
        self.dispatch(op::OPEN, 0, 0, ptr::null_mut(), 0.0);
        self.dispatch(op::MAINS_CHANGED, 0, 1, ptr::null_mut(), 0.0);
        self.dispatch(op::START_PROCESS, 0, 0, ptr::null_mut(), 0.0);
    }

    fn set_param(&self, index: i32, value: f32) {
        // SAFETY: a live effect.
        unsafe { ((*self.0).set_parameter.unwrap())(self.0, index, value) };
    }

    fn get_param(&self, index: i32) -> f32 {
        // SAFETY: a live effect.
        unsafe { ((*self.0).get_parameter.unwrap())(self.0, index) }
    }

    fn process(&self, left: &mut [f32], right: &mut [f32]) {
        let mut chans = [left.as_mut_ptr(), right.as_mut_ptr()];
        let frames = i32::try_from(left.len()).unwrap();
        // SAFETY: both buffers hold `frames` samples; in place, like the MPC.
        unsafe {
            ((*self.0).process_replacing.unwrap())(
                self.0,
                chans.as_mut_ptr(),
                chans.as_mut_ptr(),
                frames,
            );
        }
    }

    fn close(self) {
        self.dispatch(op::STOP_PROCESS, 0, 0, ptr::null_mut(), 0.0);
        self.dispatch(op::MAINS_CHANGED, 0, 0, ptr::null_mut(), 0.0);
        self.dispatch(op::CLOSE, 0, 0, ptr::null_mut(), 0.0);
    }
}

/// A host-owned MIDI event list, built before the counted region like the MPC's own.
struct Midi {
    events: Vec<VstMidiEvent>,
    list: Box<EventList>,
}

#[repr(C)]
struct EventList {
    num_events: i32,
    reserved: VstIntPtr,
    events: [*mut VstEvent; 4],
}

impl Midi {
    fn new(events: &[(i32, [u8; 3])]) -> Self {
        let mut events: Vec<VstMidiEvent> = events
            .iter()
            .map(|&(delta, [s, d1, d2])| VstMidiEvent {
                kind: abi::MIDI_TYPE,
                byte_size: i32::try_from(std::mem::size_of::<VstMidiEvent>()).unwrap(),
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
        let mut list = Box::new(EventList {
            num_events: i32::try_from(events.len()).unwrap(),
            reserved: 0,
            events: [ptr::null_mut(); 4],
        });
        for (slot, e) in list.events.iter_mut().zip(events.iter_mut()) {
            *slot = ptr::from_mut(e).cast();
        }
        Self { events, list }
    }

    fn send(&mut self, plugin: &Plugin) {
        let _ = &self.events;
        let list: *mut EventList = &mut *self.list;
        plugin.dispatch(
            op::PROCESS_EVENTS,
            0,
            0,
            list.cast::<VstEvents>().cast(),
            0.0,
        );
    }
}

const BLOCKS: [usize; 7] = [512, 32, 128, 17, 64, 333, 1];

#[test]
fn an_instrument_never_touches_the_heap_on_the_audio_thread() {
    // SAFETY: a valid host callback; no MPC_PLUGIN_FOLDER here, so the built-in patch.
    let plugin = Plugin(unsafe { VSTPluginMain(Some(host)) });
    assert!(!plugin.0.is_null());
    plugin.prepare();
    let n = plugin.num_params();
    assert!(n > 0);

    let mut on = Midi::new(&[(0, [0x90, 60, 100]), (5, [0x90, 67, 90])]);
    let mut off = Midi::new(&[(3, [0x80, 60, 0]), (9, [0x80, 67, 0])]);
    let mut left = vec![0.0_f32; 512];
    let mut right = vec![0.0_f32; 512];
    // Warm-up: the first blocks after prepare.
    for _ in 0..4 {
        plugin.process(&mut left, &mut right);
    }

    let mut peak = 0.0_f32;
    let calls = heap_calls(|| {
        for i in 0..400_usize {
            let frames = BLOCKS[i % BLOCKS.len()];
            match i % 50 {
                0 => on.send(&plugin),
                25 => off.send(&plugin),
                _ => {}
            }
            // Screen and knob moves arrive on the audio thread between blocks.
            let index = i32::try_from(i).unwrap() % n;
            let v = plugin.get_param(index);
            plugin.set_param(index, (v + 0.01).fract());
            plugin.set_param(index, v);
            plugin.process(&mut left[..frames], &mut right[..frames]);
            peak = left[..frames].iter().fold(peak, |m, s| m.max(s.abs()));
        }
    });
    assert_eq!(calls, 0, "heap calls on the audio thread");
    assert!(peak > 0.01, "the notes played (peak {peak})");
    plugin.close();
}

#[test]
fn an_engine_rebuilt_in_the_background_is_picked_up_without_heap_calls() {
    let doc = common::crusher_fx();
    let plugin = Plugin(seclab_mpc::vst::create_effect(doc, seclab_mpc::default_info()).unwrap());
    plugin.prepare();
    let bits = (0..plugin.num_params())
        .find(|&i| plugin.param_name(i) == "Bits")
        .expect("the bitcrusher's Bits control");

    let sine: Vec<f32> = (0..256).map(|i| (i as f32 * 0.05).sin() * 0.8).collect();
    let run = |plugin: &Plugin| {
        let mut l = sine.clone();
        let mut r = sine.clone();
        plugin.process(&mut l, &mut r);
        l
    };
    let before = run(&plugin);

    // Bits = 1: the bitcrusher has no in-place update, so this needs a rebuilt engine.
    let mut l = sine.clone();
    let mut r = sine.clone();
    let mut swapped = false;
    let deadline = Instant::now() + Duration::from_secs(5);
    let mut calls = heap_calls(|| plugin.set_param(bits, 0.0));
    while !swapped && Instant::now() < deadline {
        l.copy_from_slice(&sine);
        r.copy_from_slice(&sine);
        calls += heap_calls(|| plugin.process(&mut l, &mut r));
        swapped = l.iter().zip(&before).any(|(a, b)| (a - b).abs() > 0.05);
        std::thread::sleep(Duration::from_millis(2));
    }
    assert!(swapped, "the rebuilt engine arrived");
    assert_eq!(calls, 0, "heap calls on the audio thread");
    plugin.close();
}
