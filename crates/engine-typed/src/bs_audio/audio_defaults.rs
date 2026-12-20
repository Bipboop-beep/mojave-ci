//! `BSAudio/run_00ad8790` (Xbox PDB source unit), subsystem `BSAudio`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.

use engine_core::prelude::*;

// Typed from 00ad87c0
/// A method that answers 0 (no PDB name; `this` is not read, no stack
/// words).
pub fn fn_00ad87c0(_e: &mut Engine, _this: Ptr) -> u32 {
    0
}

const HEAP: u32 = 0x011f_6238;
const HEAP_FREE: u32 = 0x00aa_4060;

// Typed from 00ad8790
/// Destroy the base audio object and optionally release its storage.
pub fn fn_00ad8790(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00ad_7000,
        crate::dispatch::lifecycle::bs_audio_destruct(e, crate::word_as(this))
    );
    if flags & 1 != 0 {
        e.call(HEAP_FREE, &args![HEAP, this]);
    }
    this
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ad_8790, fn_00ad8790(Ptr, u32)-> Ptr),
        entry!(0x00ad_87c0, fn_00ad87c0(Ptr)-> u32),
    ]
}
