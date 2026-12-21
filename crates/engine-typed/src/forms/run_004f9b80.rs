use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

// Typed from 004f9e30
/// Empties the debris entry list at `this + 0x1C`: while the head is not
/// empty (`008256d0`), the head's entry (`006815c0`) has its model name
/// (+0x4) freed (`00401030`) and is deleted ([`fn_004f9ec0`] with 1), and
/// the head is removed (`0063f7b0`).
pub fn fn_004f9e30(e: &mut Engine, this: Ptr) {
    let head = this.addr() + 0x1c;
    while !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, head)) {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, head));
        let entry = e.mem.u32(slot);
        if entry != 0 {
            let name = e.mem.u32(entry + 4);
            typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(name))
            );
            typed_call!(
                crate::forms::FAMILY,
                0x004f_9ec0,
                crate::forms::destroy::scalar_deleting_destructor_22(
                    e,
                    crate::word_as(Ptr::<()>::new(entry)),
                    crate::word_as(1u32)
                )
            );
        }
        typed_call!(
            crate::sky::FAMILY,
            0x0063_f7b0,
            crate::sky::runs::pop_first_node(e, crate::word_as(head))
        );
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x004f_9e30, fn_004f9e30(Ptr))]
}
