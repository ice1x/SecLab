//! The VST 2.4 entry point and callbacks: translates host calls onto the plugin core.
//!
//! One heap [`Instance`] per plugin instance owns the `AEffect` the host holds plus the core.
//! The MPC calls the dispatcher's lifecycle, parameter-text and state opcodes on its UI thread
//! *concurrently* with `processReplacing` on the audio thread (SDK `host-contract.md`), so:
//! the UI side only touches [`Shared`] (atomics) and its own mutex-guarded chunk buffer, and
//! [`AudioState`] is reached only from `processReplacing` and `effProcessEvents`, which the
//! host delivers on the audio thread right before each block.
//!
//! Every callback catches panics: unwinding into the MPC process would take the device down.

use std::cell::UnsafeCell;
use std::ffi::{c_void, CStr};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::{Arc, Mutex};

use seclab_engine::BuildError;
use seclab_project::ProjectDoc;

use crate::abi::{
    self, category, copy_c_string, flags, host_op, len, op, pin, AEffect, HostCallback, VstEvents,
    VstIntPtr, VstMidiEvent, VstParameterProperties, VstPinProperties,
};
use crate::synth::{self, AudioState, Info, Shared, Worker, OUTPUTS};

/// One plugin instance. `effect` is what the host sees; `effect.object` points back here.
pub struct Instance {
    effect: AEffect,
    shared: Arc<Shared>,
    /// Audio-thread only (see the module docs).
    audio: UnsafeCell<AudioState>,
    /// The last state chunk handed to the host; it must outlive the `effGetChunk` call.
    chunk: Mutex<Vec<u8>>,
    _worker: Worker,
}

/// Builds a plugin instance for `doc` and returns the host-facing `AEffect`, or null when the
/// patch does not compile. Release it with the `effClose` opcode.
///
/// # Errors
///
/// Returns the [`BuildError`] when the patch does not compile.
pub fn create_effect(doc: ProjectDoc, info: Info) -> Result<*mut AEffect, BuildError> {
    let (shared, audio, worker) = synth::instantiate(doc, info)?;
    let info = shared.info().clone();
    let effect = AEffect {
        magic: abi::EFFECT_MAGIC,
        dispatcher: Some(dispatcher),
        process: None,
        set_parameter: Some(set_parameter),
        get_parameter: Some(get_parameter),
        num_programs: 1,
        num_params: i32::try_from(shared.params().len()).unwrap_or(i32::MAX),
        num_inputs: info.inputs() as i32,
        num_outputs: OUTPUTS as i32,
        flags: flags::CAN_REPLACING
            | flags::PROGRAM_CHUNKS
            | if info.is_effect { 0 } else { flags::IS_SYNTH },
        resvd1: 0,
        resvd2: 0,
        initial_delay: 0,
        real_qualities: 0,
        off_qualities: 0,
        io_ratio: 1.0,
        object: std::ptr::null_mut(),
        user: std::ptr::null_mut(),
        unique_id: info.unique_id,
        version: info.version,
        process_replacing: Some(process_replacing),
        process_double_replacing: None,
        future: [0; 56],
    };
    let instance = Box::into_raw(Box::new(Instance {
        effect,
        shared,
        audio: UnsafeCell::new(audio),
        chunk: Mutex::new(Vec::new()),
        _worker: worker,
    }));
    // SAFETY: `instance` was just allocated and is uniquely owned here.
    unsafe {
        (*instance).effect.object = instance.cast();
        Ok(&raw mut (*instance).effect)
    }
}

/// Whether the host speaks VST 2 (a VST 1 host answers 0 to `audioMasterVersion`).
///
/// # Safety
///
/// `host` must be a valid host callback or `None`.
pub unsafe fn host_is_vst2(host: Option<HostCallback>) -> bool {
    match host {
        // SAFETY: a valid callback; a null effect is allowed for this query.
        Some(cb) => unsafe {
            cb(
                std::ptr::null_mut(),
                host_op::VERSION,
                0,
                0,
                std::ptr::null_mut(),
                0.0,
            ) != 0
        },
        None => true,
    }
}

/// The instance behind `effect`, if any.
///
/// # Safety
///
/// `effect` must be null or an `AEffect` returned by [`create_effect`] and not yet closed.
unsafe fn instance<'a>(effect: *mut AEffect) -> Option<&'a Instance> {
    if effect.is_null() {
        return None;
    }
    // SAFETY: guaranteed by the caller; `object` is set once in `create_effect`.
    unsafe { (*effect).object.cast::<Instance>().as_ref() }
}

unsafe extern "C" fn dispatcher(
    effect: *mut AEffect,
    opcode: i32,
    index: i32,
    value: VstIntPtr,
    ptr: *mut c_void,
    opt: f32,
) -> VstIntPtr {
    if opcode == op::CLOSE {
        if !effect.is_null() {
            // SAFETY: the host hands back the AEffect we created; closing transfers ownership
            // back to us exactly once.
            unsafe {
                let object = (*effect).object.cast::<Instance>();
                if !object.is_null() {
                    (*effect).object = std::ptr::null_mut();
                    drop(Box::from_raw(object));
                }
            }
        }
        return 0;
    }
    // SAFETY: the host passes the AEffect we created.
    let Some(inst) = (unsafe { instance(effect) }) else {
        return 0;
    };
    catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: pointer arguments follow the per-opcode contract of the VST2 interface.
        unsafe { dispatch(inst, opcode, index, value, ptr, opt) }
    }))
    .unwrap_or(0)
}

/// Opcode handling. `ptr`'s meaning depends on the opcode (see [`crate::abi::op`]).
unsafe fn dispatch(
    inst: &Instance,
    opcode: i32,
    index: i32,
    value: VstIntPtr,
    ptr: *mut c_void,
    opt: f32,
) -> VstIntPtr {
    let shared = &inst.shared;
    let info = shared.info();
    let params = shared.params();
    let param = usize::try_from(index).ok().and_then(|i| params.get(i));
    // SAFETY (all `copy_c_string` calls): the host provides a buffer of at least the
    // documented size for each string opcode.
    unsafe {
        match opcode {
            op::SET_PROGRAM | op::SET_PROGRAM_NAME | op::GET_PROGRAM => 0,
            op::GET_PROGRAM_NAME => {
                copy_c_string(ptr, len::PROG_NAME + 1, &info.name);
                0
            }
            op::GET_PROGRAM_NAME_INDEXED => {
                if index == 0 {
                    copy_c_string(ptr, len::PROG_NAME + 1, &info.name);
                    1
                } else {
                    0
                }
            }
            op::GET_PARAM_LABEL => {
                if param.is_some() {
                    copy_c_string(ptr, len::PARAM_TEXT + 1, "");
                }
                0
            }
            op::GET_PARAM_DISPLAY => {
                if let Some(p) = param {
                    copy_c_string(ptr, len::PARAM_TEXT + 1, &p.display());
                }
                0
            }
            op::GET_PARAM_NAME => {
                if let Some(p) = param {
                    copy_c_string(ptr, len::PARAM_TEXT + 1, &p.name);
                }
                0
            }
            op::CAN_BE_AUTOMATED => VstIntPtr::from(param.is_some()),
            op::STRING_TO_PARAMETER => match (param, c_str(ptr)) {
                (Some(p), Some(text)) => match text.trim().parse::<f32>() {
                    Ok(v) => {
                        p.set_plain(v);
                        1
                    }
                    Err(_) => 0,
                },
                _ => 0,
            },
            op::GET_PARAMETER_PROPERTIES => match param {
                Some(p) if !ptr.is_null() => {
                    let props = ptr.cast::<VstParameterProperties>();
                    std::ptr::write_bytes(props, 0, 1);
                    copy_c_string((&raw mut (*props).label).cast(), 64, &p.name);
                    copy_c_string((&raw mut (*props).short_label).cast(), 8, &p.name);
                    1
                }
                _ => 0,
            },
            op::SET_SAMPLE_RATE => {
                shared.set_sample_rate(opt);
                0
            }
            op::MAINS_CHANGED => {
                if value != 0 {
                    shared.resume();
                }
                0
            }
            op::SET_PROCESS_PRECISION => VstIntPtr::from(value == abi::PROCESS_PRECISION_32),
            op::GET_CHUNK => {
                if ptr.is_null() {
                    return 0;
                }
                let Ok(mut chunk) = inst.chunk.lock() else {
                    return 0;
                };
                *chunk = params.save_state();
                *ptr.cast::<*mut c_void>() = chunk.as_mut_ptr().cast();
                VstIntPtr::try_from(chunk.len()).unwrap_or(0)
            }
            op::SET_CHUNK => {
                let Ok(n) = usize::try_from(value) else {
                    return 0;
                };
                if ptr.is_null() {
                    return 0;
                }
                let data = std::slice::from_raw_parts(ptr.cast::<u8>(), n);
                VstIntPtr::from(shared.load_state(data))
            }
            op::PROCESS_EVENTS => {
                // Delivered on the audio thread right before `processReplacing`.
                let audio = &mut *inst.audio.get();
                push_events(audio, ptr.cast::<VstEvents>());
                1
            }
            op::GET_INPUT_PROPERTIES | op::GET_OUTPUT_PROPERTIES => {
                let input = opcode == op::GET_INPUT_PROPERTIES;
                let count = if input { info.inputs() } else { OUTPUTS };
                match usize::try_from(index) {
                    Ok(i) if i < count && !ptr.is_null() => {
                        let props = ptr.cast::<VstPinProperties>();
                        std::ptr::write_bytes(props, 0, 1);
                        let label = format!("{} {}", if input { "In" } else { "Out" }, i + 1);
                        copy_c_string((&raw mut (*props).label).cast(), 64, &label);
                        copy_c_string((&raw mut (*props).short_label).cast(), 8, &label);
                        let stereo = i % 2 == 0 && i + 1 < count;
                        (*props).flags = pin::IS_ACTIVE | if stereo { pin::IS_STEREO } else { 0 };
                        1
                    }
                    _ => 0,
                }
            }
            op::GET_PLUG_CATEGORY => {
                if info.is_effect {
                    category::EFFECT
                } else {
                    category::SYNTH
                }
            }
            op::GET_EFFECT_NAME => {
                copy_c_string(ptr, len::EFFECT_NAME + 1, &info.name);
                1
            }
            op::GET_PRODUCT_STRING => {
                copy_c_string(ptr, len::PRODUCT + 1, &info.name);
                1
            }
            op::GET_VENDOR_STRING => {
                copy_c_string(ptr, len::VENDOR + 1, &info.vendor);
                1
            }
            op::GET_VENDOR_VERSION => info.version as VstIntPtr,
            op::CAN_DO => match c_str(ptr) {
                Some("receiveVstEvents" | "receiveVstMidiEvent") => {
                    if info.is_effect {
                        -1
                    } else {
                        1
                    }
                }
                Some("sendVstEvents" | "sendVstMidiEvent" | "bypass" | "offline") => -1,
                _ => 0,
            },
            op::GET_VST_VERSION => abi::VST_VERSION,
            op::GET_NUM_MIDI_INPUT_CHANNELS => {
                if info.is_effect {
                    0
                } else {
                    16
                }
            }
            // Open, block size, editor (none: the MPC draws the UI from JSON skins), bypass
            // (the host bypasses for us), speaker arrangement, start/stop, tail, and every
            // other opcode: nothing to do.
            _ => 0,
        }
    }
}

/// A NUL-terminated UTF-8 host string, or `None`.
///
/// # Safety
///
/// `ptr` must be null or point to a NUL-terminated string.
unsafe fn c_str<'a>(ptr: *mut c_void) -> Option<&'a str> {
    if ptr.is_null() {
        return None;
    }
    // SAFETY: guaranteed by the caller.
    unsafe { CStr::from_ptr(ptr.cast()) }.to_str().ok()
}

/// Queues the MIDI events of a host `VstEvents` list.
///
/// # Safety
///
/// `events` must be null or a valid `VstEvents` with `num_events` event pointers.
unsafe fn push_events(audio: &mut AudioState, events: *const VstEvents) {
    if events.is_null() {
        return;
    }
    // SAFETY: guaranteed by the caller; the pointer array starts at `events` and holds
    // `num_events` entries.
    unsafe {
        let count = usize::try_from((*events).num_events).unwrap_or(0);
        let list = (&raw const (*events).events).cast::<*const VstMidiEvent>();
        for i in 0..count {
            let e = *list.add(i);
            if e.is_null() || (*e).kind != abi::MIDI_TYPE {
                continue;
            }
            let [status, d1, d2, _] = (*e).midi_data;
            audio.push_midi((*e).delta_frames, [status, d1, d2]);
        }
    }
}

unsafe extern "C" fn process_replacing(
    effect: *mut AEffect,
    inputs: *mut *mut f32,
    outputs: *mut *mut f32,
    frames: i32,
) {
    // SAFETY: the host passes the AEffect we created.
    let Some(inst) = (unsafe { instance(effect) }) else {
        return;
    };
    let Ok(frames) = usize::try_from(frames) else {
        return;
    };
    if frames == 0 || outputs.is_null() {
        return;
    }
    let mut ins = [std::ptr::null::<f32>(); OUTPUTS];
    for (c, slot) in ins.iter_mut().enumerate().take(inst.shared.info().inputs()) {
        if !inputs.is_null() {
            // SAFETY: the host passes `numInputs` channel pointers.
            *slot = unsafe { *inputs.add(c) }.cast_const();
        }
    }
    let mut outs = [std::ptr::null_mut::<f32>(); OUTPUTS];
    for (c, slot) in outs.iter_mut().enumerate() {
        // SAFETY: the host passes `numOutputs` channel pointers.
        *slot = unsafe { *outputs.add(c) };
    }
    let result = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: only the audio thread reaches `audio`; the host guarantees `frames` samples
        // per channel pointer for this call.
        unsafe { (*inst.audio.get()).process_raw(&inst.shared, &ins, &outs, frames) };
    }));
    if result.is_err() {
        for &ptr in &outs {
            if !ptr.is_null() {
                // SAFETY: as above; write silence rather than leave garbage.
                unsafe { std::slice::from_raw_parts_mut(ptr, frames) }.fill(0.0);
            }
        }
    }
}

unsafe extern "C" fn set_parameter(effect: *mut AEffect, index: i32, value: f32) {
    // SAFETY: the host passes the AEffect we created.
    if let Some(inst) = unsafe { instance(effect) } {
        if let Some(p) = usize::try_from(index)
            .ok()
            .and_then(|i| inst.shared.params().get(i))
        {
            p.set_normalized(value);
        }
    }
}

unsafe extern "C" fn get_parameter(effect: *mut AEffect, index: i32) -> f32 {
    // SAFETY: the host passes the AEffect we created.
    unsafe { instance(effect) }
        .and_then(|inst| {
            usize::try_from(index)
                .ok()
                .and_then(|i| inst.shared.params().get(i))
        })
        .map_or(0.0, crate::params::Param::normalized)
}
