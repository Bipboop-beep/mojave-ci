//! `BSCore/bscoremessage` (Xbox PDB source unit), subsystem `BSCore`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.

use engine_core::prelude::*;

const HEAP: u32 = 0x011f_6238;
const HEAP_FREE: u32 = 0x00aa_4060;

// Typed from 00aa4d00
/// Run heap cleanup before the optional storage release.
pub fn bs_core_message_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_4c80,
        crate::bs_core::pool_map::bs_core_message_destruct(e, crate::word_as(this))
    );
    if flags & 1 != 0 {
        e.call(HEAP_FREE, &args![HEAP, this]);
    }
    this
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x00aa_4d00, bs_core_message_scalar_deleting_destructor(Ptr, u32)-> Ptr)]
}
