//! `NiMaterialLibrary`: scalar deleting destructor.

use super::helpers::ni_sized_delete;
use engine_core::ptr::Ptr;
use engine_core::{entry, typed_call, AbiFn, Engine};

/// `NiMaterialLibrary` object size (0xc bytes).
const NI_MATERIAL_LIBRARY_SIZE: u32 = 0xc;

// Typed from 00a8ff10
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        crate::geometry::FAMILY,
        0x00a8_fdb0,
        crate::geometry::nimain_lifecycle::material_library_destruct(e, this)
    );
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), NI_MATERIAL_LIBRARY_SIZE);
    }
    this
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(
        0x00a8_ff10,
        scalar_deleting_destructor(Ptr, u32) -> Ptr
    )]
}
