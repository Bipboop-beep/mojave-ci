use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

// Typed from 004d6100
/// `NiFormArray::GetIndexForForm` (Xbox PDB): the index of the first
/// element equal to `form`, or -1 (also for a null `form`).
pub fn ni_form_array_get_index_for_form(e: &mut Engine, this: Ptr, form: u32) -> i32 {
    let mut index = -1i32;
    if form != 0 {
        let count = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
        if count != 0 {
            let mut i = 0u32;
            while i < count {
                let slot = typed_call!(leaf::FAMILY, 0x0087_7a30, leaf::array_element(e, this, i));
                if e.mem.u32(slot) == form {
                    index = i as i32;
                    break;
                }
                i = i.wrapping_add(1);
            }
        }
    }
    index
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x004d_6100, ni_form_array_get_index_for_form(Ptr, u32) -> i32)]
}
