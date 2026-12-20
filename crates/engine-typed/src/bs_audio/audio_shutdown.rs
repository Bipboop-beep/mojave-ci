//! `BSAudio/run_00aea4d0` (Xbox PDB source unit), subsystem `BSAudio`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.

use super::BSAudio;
use engine_core::prelude::*;

/// Imported `CoUninitialize` (import slot `00fdf464`, no arguments).
const IMPORT_CO_UNINITIALIZE: u32 = 0x00fd_f464;

// Typed from 00aea4d0
/// Mark audio inactive before releasing the Windows resources.
pub fn fn_00aea4d0(e: &mut Engine, this: Ptr<BSAudio>) {
    e.set(this, BSAudio::bInitialized, 0);
    engine_core::typed_call!(
        crate::audio::FAMILY,
        0x00ad_7150,
        crate::audio::bsaudio::bs_audio_shutdown(e, crate::word_as(this))
    );
    e.call(IMPORT_CO_UNINITIALIZE, &args![]);
    let listener = e.get(this, BSAudio::pListener);
    if !listener.is_null() {
        e.vcall(listener.addr(), 0, &args![1u32]);
        e.set(this, BSAudio::pListener, Ptr::new(0));
    }
    for offset in [0x3cu32, 0x38] {
        let object = e.mem.u32(this.addr() + offset);
        if object != 0 {
            e.vcall(object, 8, &args![]);
            e.mem.set_u32(this.addr() + offset, 0);
        }
    }
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x00ae_a4d0, fn_00aea4d0(Ptr<BSAudio>))]
}
