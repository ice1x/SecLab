//! The VST 2.4 plugin binary interface, as far as the MPC host uses it.
//!
//! Written from the public description of the interface in inMusic's MPC Plugin SDK
//! (`framework/mpc_vst2_abi.h`, MIT) — struct layouts, opcode numbers and flag values that
//! every VST2 host and plugin agree on. It contains no code from Steinberg's VST SDK.
//! "VST" is a trademark of Steinberg Media Technologies GmbH.
//!
//! Field order and sizes are the ABI: every struct here is `#[repr(C)]`, and the tests pin
//! the offsets for both pointer widths the MPCs use (32-bit ARMv7, 64-bit AArch64).

use std::ffi::c_void;

/// `intptr_t` in the C description.
pub type VstIntPtr = isize;

/// Host → plugin dispatcher, and plugin → host callback, share this signature.
pub type DispatcherProc = unsafe extern "C" fn(
    effect: *mut AEffect,
    opcode: i32,
    index: i32,
    value: VstIntPtr,
    ptr: *mut c_void,
    opt: f32,
) -> VstIntPtr;

/// The host callback handed to `VSTPluginMain`.
pub type HostCallback = DispatcherProc;

/// `processReplacing`: non-interleaved float buffers, one pointer per channel.
pub type ProcessProc = unsafe extern "C" fn(
    effect: *mut AEffect,
    inputs: *mut *mut f32,
    outputs: *mut *mut f32,
    frames: i32,
);

/// The double-precision process path (not used by the MPC; always null).
pub type ProcessDoubleProc = unsafe extern "C" fn(
    effect: *mut AEffect,
    inputs: *mut *mut f64,
    outputs: *mut *mut f64,
    frames: i32,
);

/// `setParameter(index, 0..1)`.
pub type SetParameterProc = unsafe extern "C" fn(effect: *mut AEffect, index: i32, value: f32);

/// `getParameter(index) -> 0..1`.
pub type GetParameterProc = unsafe extern "C" fn(effect: *mut AEffect, index: i32) -> f32;

/// `'VstP'` — the value the host checks first.
pub const EFFECT_MAGIC: i32 = 0x5673_7450;

/// The one struct the host and plugin share.
#[repr(C)]
pub struct AEffect {
    pub magic: i32,
    pub dispatcher: Option<DispatcherProc>,
    /// Deprecated accumulating process; null.
    pub process: Option<ProcessProc>,
    pub set_parameter: Option<SetParameterProc>,
    pub get_parameter: Option<GetParameterProc>,
    pub num_programs: i32,
    pub num_params: i32,
    pub num_inputs: i32,
    pub num_outputs: i32,
    pub flags: i32,
    pub resvd1: VstIntPtr,
    /// Must be zero: the MPC host refuses a plugin that sets it.
    pub resvd2: VstIntPtr,
    pub initial_delay: i32,
    pub real_qualities: i32,
    pub off_qualities: i32,
    pub io_ratio: f32,
    /// Plugin-private pointer (our instance).
    pub object: *mut c_void,
    /// Host-private pointer; never touched.
    pub user: *mut c_void,
    pub unique_id: i32,
    pub version: i32,
    pub process_replacing: Option<ProcessProc>,
    pub process_double_replacing: Option<ProcessDoubleProc>,
    pub future: [u8; 56],
}

/// `AEffect::flags`.
pub mod flags {
    pub const CAN_REPLACING: i32 = 1 << 4;
    pub const PROGRAM_CHUNKS: i32 = 1 << 5;
    pub const IS_SYNTH: i32 = 1 << 8;
}

/// Host → plugin opcodes (`AEffect::dispatcher`) that the MPC host sends.
pub mod op {
    pub const OPEN: i32 = 0;
    pub const CLOSE: i32 = 1;
    pub const SET_PROGRAM: i32 = 2;
    pub const GET_PROGRAM: i32 = 3;
    pub const SET_PROGRAM_NAME: i32 = 4;
    pub const GET_PROGRAM_NAME: i32 = 5;
    pub const GET_PARAM_LABEL: i32 = 6;
    pub const GET_PARAM_DISPLAY: i32 = 7;
    pub const GET_PARAM_NAME: i32 = 8;
    pub const SET_SAMPLE_RATE: i32 = 10;
    pub const SET_BLOCK_SIZE: i32 = 11;
    pub const MAINS_CHANGED: i32 = 12;
    pub const EDIT_GET_RECT: i32 = 13;
    pub const EDIT_OPEN: i32 = 14;
    pub const EDIT_CLOSE: i32 = 15;
    pub const EDIT_IDLE: i32 = 19;
    pub const GET_CHUNK: i32 = 23;
    pub const SET_CHUNK: i32 = 24;
    pub const PROCESS_EVENTS: i32 = 25;
    pub const CAN_BE_AUTOMATED: i32 = 26;
    pub const STRING_TO_PARAMETER: i32 = 27;
    pub const GET_PROGRAM_NAME_INDEXED: i32 = 29;
    pub const GET_INPUT_PROPERTIES: i32 = 33;
    pub const GET_OUTPUT_PROPERTIES: i32 = 34;
    pub const GET_PLUG_CATEGORY: i32 = 35;
    pub const SET_SPEAKER_ARRANGEMENT: i32 = 42;
    pub const SET_BYPASS: i32 = 44;
    pub const GET_EFFECT_NAME: i32 = 45;
    pub const GET_VENDOR_STRING: i32 = 47;
    pub const GET_PRODUCT_STRING: i32 = 48;
    pub const GET_VENDOR_VERSION: i32 = 49;
    pub const CAN_DO: i32 = 51;
    pub const GET_TAIL_SIZE: i32 = 52;
    pub const GET_PARAMETER_PROPERTIES: i32 = 56;
    pub const GET_VST_VERSION: i32 = 58;
    pub const START_PROCESS: i32 = 71;
    pub const STOP_PROCESS: i32 = 72;
    pub const SET_PROCESS_PRECISION: i32 = 77;
    pub const GET_NUM_MIDI_INPUT_CHANNELS: i32 = 78;
    pub const GET_NUM_MIDI_OUTPUT_CHANNELS: i32 = 79;
}

/// Plugin → host opcodes (`HostCallback`) the plugin uses.
pub mod host_op {
    /// Returns the host's VST version; 0 means a VST 1 host (refused).
    pub const VERSION: i32 = 1;
}

/// String buffer sizes the host guarantees (excluding the NUL).
pub mod len {
    pub const PROG_NAME: usize = 24;
    pub const VENDOR: usize = 64;
    pub const PRODUCT: usize = 64;
    pub const EFFECT_NAME: usize = 32;
    /// What we write at most into parameter name / label / display buffers (+ NUL), the
    /// same budget the SDK's framework uses.
    pub const PARAM_TEXT: usize = 31;
}

/// `effGetVstVersion`.
pub const VST_VERSION: VstIntPtr = 2400;

/// `effGetPlugCategory` answers.
pub mod category {
    pub const EFFECT: super::VstIntPtr = 1;
    pub const SYNTH: super::VstIntPtr = 2;
}

/// `effSetProcessPrecision` value for 32-bit floats.
pub const PROCESS_PRECISION_32: VstIntPtr = 0;

/// `VstEvent::type` of a MIDI event.
pub const MIDI_TYPE: i32 = 1;

/// Generic event header; MIDI events are [`VstMidiEvent`] with the same prefix.
#[repr(C)]
pub struct VstEvent {
    pub kind: i32,
    pub byte_size: i32,
    /// Sample offset inside the next process call.
    pub delta_frames: i32,
    pub flags: i32,
    pub data: [u8; 16],
}

/// A short MIDI message.
#[repr(C)]
pub struct VstMidiEvent {
    pub kind: i32,
    pub byte_size: i32,
    pub delta_frames: i32,
    pub flags: i32,
    pub note_length: i32,
    pub note_offset: i32,
    /// Status, data 1, data 2, 0.
    pub midi_data: [u8; 4],
    pub detune: i8,
    pub note_off_velocity: u8,
    pub reserved1: u8,
    pub reserved2: u8,
}

/// The event list the host passes with `effProcessEvents`. `events` is variable-length in
/// practice: `num_events` pointers follow `reserved`.
#[repr(C)]
pub struct VstEvents {
    pub num_events: i32,
    pub reserved: VstIntPtr,
    pub events: [*mut VstEvent; 2],
}

/// Pin (bus channel) properties for `effGetInputProperties` / `effGetOutputProperties`.
#[repr(C)]
pub struct VstPinProperties {
    pub label: [u8; 64],
    pub flags: i32,
    pub arrangement_type: i32,
    pub short_label: [u8; 8],
    pub future: [u8; 48],
}

/// `VstPinProperties::flags`.
pub mod pin {
    pub const IS_ACTIVE: i32 = 1 << 0;
    pub const IS_STEREO: i32 = 1 << 1;
}

/// Parameter properties for `effGetParameterProperties`.
#[repr(C)]
pub struct VstParameterProperties {
    pub step_float: f32,
    pub small_step_float: f32,
    pub large_step_float: f32,
    pub label: [u8; 64],
    pub flags: i32,
    pub min_integer: i32,
    pub max_integer: i32,
    pub step_integer: i32,
    pub large_step_integer: i32,
    pub short_label: [u8; 8],
    pub display_index: i16,
    pub category: i16,
    pub num_parameters_in_category: i16,
    pub reserved: i16,
    pub category_label: [u8; 24],
    pub future: [u8; 16],
}

/// Builds a four-character-code unique id the way hosts expect (`b"SLab"` → `0x534C6162`).
#[must_use]
pub const fn fourcc(code: &[u8; 4]) -> i32 {
    i32::from_be_bytes(*code)
}

/// Copies `src` into the host's C string buffer of `capacity` bytes (NUL included),
/// truncating on a UTF-8 character boundary and always NUL-terminating.
///
/// # Safety
///
/// `dst` must be null or point to at least `capacity` writable bytes.
pub unsafe fn copy_c_string(dst: *mut c_void, capacity: usize, src: &str) {
    if dst.is_null() || capacity == 0 {
        return;
    }
    let mut n = src.len().min(capacity - 1);
    while !src.is_char_boundary(n) {
        n -= 1;
    }
    let dst = dst.cast::<u8>();
    // SAFETY: the caller guarantees `capacity` bytes at `dst`; `n + 1 <= capacity`.
    unsafe {
        std::ptr::copy_nonoverlapping(src.as_ptr(), dst, n);
        *dst.add(n) = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::{offset_of, size_of};

    // The offsets below were checked against the SDK's C header with clang
    // (`offsetof` on `arm64-apple-macos` and `armv7-linux-gnueabihf`).

    #[cfg(target_pointer_width = "64")]
    #[test]
    fn aeffect_layout_matches_the_c_abi_on_64_bit() {
        assert_eq!(offset_of!(AEffect, dispatcher), 8);
        assert_eq!(offset_of!(AEffect, num_programs), 40);
        assert_eq!(offset_of!(AEffect, flags), 56);
        assert_eq!(offset_of!(AEffect, resvd1), 64);
        assert_eq!(offset_of!(AEffect, resvd2), 72);
        assert_eq!(offset_of!(AEffect, io_ratio), 92);
        assert_eq!(offset_of!(AEffect, object), 96);
        assert_eq!(offset_of!(AEffect, unique_id), 112);
        assert_eq!(offset_of!(AEffect, process_replacing), 120);
        assert_eq!(offset_of!(AEffect, future), 136);
        assert_eq!(size_of::<AEffect>(), 192);
        assert_eq!(offset_of!(VstEvents, events), 16);
    }

    #[cfg(target_pointer_width = "32")]
    #[test]
    fn aeffect_layout_matches_the_c_abi_on_32_bit() {
        assert_eq!(offset_of!(AEffect, dispatcher), 4);
        assert_eq!(offset_of!(AEffect, num_programs), 20);
        assert_eq!(offset_of!(AEffect, flags), 36);
        assert_eq!(offset_of!(AEffect, resvd1), 40);
        assert_eq!(offset_of!(AEffect, resvd2), 44);
        assert_eq!(offset_of!(AEffect, io_ratio), 60);
        assert_eq!(offset_of!(AEffect, object), 64);
        assert_eq!(offset_of!(AEffect, unique_id), 72);
        assert_eq!(offset_of!(AEffect, process_replacing), 80);
        assert_eq!(offset_of!(AEffect, future), 88);
        assert_eq!(size_of::<AEffect>(), 144);
        assert_eq!(offset_of!(VstEvents, events), 8);
    }

    #[test]
    fn fixed_size_structs_match_the_c_abi() {
        assert_eq!(size_of::<VstEvent>(), 32);
        assert_eq!(size_of::<VstMidiEvent>(), 32);
        assert_eq!(offset_of!(VstMidiEvent, midi_data), 24);
        assert_eq!(size_of::<VstPinProperties>(), 128);
        assert_eq!(size_of::<VstParameterProperties>(), 152);
        assert_eq!(offset_of!(VstParameterProperties, short_label), 96);
    }

    #[test]
    fn fourcc_packs_big_endian_like_the_c_macro() {
        assert_eq!(fourcc(b"SLab"), 0x534C_6162);
        assert_eq!(EFFECT_MAGIC, fourcc(b"VstP"));
    }

    #[test]
    fn copy_c_string_truncates_on_a_char_boundary_and_terminates() {
        let mut buf = [0xAAu8; 6];
        // SAFETY: `buf` has 6 writable bytes.
        unsafe { copy_c_string(buf.as_mut_ptr().cast(), buf.len(), "ab€cd") };
        // "ab€" is 5 bytes; only 5 fit with the NUL, and "€" (3 bytes) ends exactly there.
        assert_eq!(&buf, b"ab\xE2\x82\xAC\0");
        let mut small = [0xAAu8; 4];
        // SAFETY: `small` has 4 writable bytes.
        unsafe { copy_c_string(small.as_mut_ptr().cast(), small.len(), "ab€") };
        assert_eq!(
            &small, b"ab\0\xAA",
            "a split multibyte char is dropped, not cut"
        );
    }

    #[test]
    fn copy_c_string_ignores_a_null_buffer() {
        // SAFETY: a null destination is explicitly allowed and must be a no-op.
        unsafe { copy_c_string(std::ptr::null_mut(), 8, "x") };
    }
}
