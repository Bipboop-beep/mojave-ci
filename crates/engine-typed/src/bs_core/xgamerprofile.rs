//! `BSDevices/xgamerprofile.obj` (Xbox PDB source unit), subsystem `BSDevices`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.

use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 007d6e70
/// Resolve the shared gamer profile instance.
pub fn xgamer_profile_instance(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(
        leaf::FAMILY,
        0x0082_56d0,
        leaf::both_words_zero(e, this.addr().wrapping_add(4))
    )
    .into_ret()
    .u32()
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x007d_6e70, xgamer_profile_instance(Ptr)-> u32)]
}
