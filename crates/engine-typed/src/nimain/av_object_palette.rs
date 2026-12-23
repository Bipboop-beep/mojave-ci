//! `NiAVObjectPalette::GetViewerStrings`.

use super::helpers::append_viewer_class_name;
use super::object;
use engine_core::ptr::Ptr;
use engine_core::{entry, typed_call, AbiFn, Engine};

/// `NiAVObjectPalette::ms_RTTI` class-name pointer.
const NI_AV_OBJECT_PALETTE_RTTI: u32 = 0x011f_5b58;

// Typed from 00a88a70
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a5_d6e0,
        object::get_viewer_strings(e, this, strings.cast())
    );
    append_viewer_class_name(e, NI_AV_OBJECT_PALETTE_RTTI, strings);
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x00a8_8a70, get_viewer_strings(Ptr, Ptr))]
}
