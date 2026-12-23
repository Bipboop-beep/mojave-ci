//! `BSAudio/bsxenonaudiolistener` (Xbox PDB source unit), subsystem `BSAudio`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.

use engine_core::prelude::*;

/// `BSAudioListener::iEvironmentType` (Xbox PDB spelling), +0x44.
const ENVIRONMENT_TYPE: u32 = 0x44;

// Typed from 00aeab50
/// Record the listener's environment code.
pub fn bs_audio_listener_set_environment_type(e: &mut Engine, this: Ptr, kind: u32) {
    e.mem
        .set_u32(this.addr().wrapping_add(ENVIRONMENT_TYPE), kind);
}

// Typed from 00aeab70
/// Read back the current environment code.
pub fn fn_00aeab70(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr().wrapping_add(ENVIRONMENT_TYPE))
}

/// `BSAudioListener`'s virtual table (`010a3bb4`, RTTI `.?AVBSAudioListener@@`), the heap the
/// deleting destructor frees into (`011f6238`) and its free (`00aa4060`, `thiscall`, one
/// word).
const LISTENER_VTABLE: u32 = 0x010a_3bb4;
const HEAP: u32 = 0x011f_6238;
const HEAP_FREE: u32 = 0x00aa_4060;
/// `BSAudioListener::fRolloffFactor` (+0x3c) and `fGain` (+0x40) (Xbox PDB).
const ROLLOFF_FACTOR: u32 = 0x3c;
const GAIN: u32 = 0x40;

// Typed from 00aeaad0
/// Expose the listener's position vector in place.
pub fn bs_audio_listener_get_position(_e: &mut Engine, this: Ptr) -> Ptr {
    Ptr::new(this.addr().wrapping_add(4))
}

// Typed from 00aeaaf0
/// Return the embedded forward vector.
pub fn bs_audio_listener_get_front_orientation(_e: &mut Engine, this: Ptr) -> Ptr {
    Ptr::new(this.addr().wrapping_add(0x10))
}

// Typed from 00aeab10
/// Return the orientation vector at offset 0x1c.
pub fn fn_00aeab10(_e: &mut Engine, this: Ptr) -> Ptr {
    Ptr::new(this.addr().wrapping_add(0x1c))
}

// Typed from 00aeab30
/// Store listener gain with x87 NaN handling.
pub fn bs_audio_listener_set_gain(e: &mut Engine, this: Ptr, gain: f32) {
    e.mem.set_u32(
        this.addr().wrapping_add(GAIN),
        x87_quiet_bits(gain.to_bits()),
    );
}

// Typed from 00aeab90
/// Update distance rolloff through an x87 float round trip.
pub fn bs_audio_listener_set_rolloff_factor(e: &mut Engine, this: Ptr, factor: f32) {
    e.mem.set_u32(
        this.addr().wrapping_add(ROLLOFF_FACTOR),
        x87_quiet_bits(factor.to_bits()),
    );
}

// Typed from 00aeabb0
/// Reset the listener state and honor the deallocation flag.
pub fn bs_audio_listener_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), LISTENER_VTABLE);
    e.mem.set_u32(this.addr().wrapping_add(ENVIRONMENT_TYPE), 0);
    if flags & 1 != 0 {
        e.call(HEAP_FREE, &args![HEAP, this]);
    }
    this
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ae_aad0, bs_audio_listener_get_position(Ptr)-> Ptr),
        entry!(0x00ae_aaf0, bs_audio_listener_get_front_orientation(Ptr)-> Ptr),
        entry!(0x00ae_ab10, fn_00aeab10(Ptr)-> Ptr),
        entry!(0x00ae_ab30, bs_audio_listener_set_gain(Ptr, f32)),
        entry!(0x00ae_ab90, bs_audio_listener_set_rolloff_factor(Ptr, f32)),
        entry!(0x00ae_abb0, bs_audio_listener_scalar_deleting_destructor(Ptr, u32)-> Ptr),
        entry!(
            0x00ae_ab50,
            bs_audio_listener_set_environment_type(Ptr, u32)
        ),
        entry!(0x00ae_ab70, fn_00aeab70(Ptr)-> u32),
    ]
}
