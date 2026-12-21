use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

// Typed from 00512d40
/// No map name (called by `005f2b60`): walks a list of 0xC-byte entries
/// (a form at `+0`, a chance byte at `+4`, a key word at `+8`). The list
/// is the word at `+0x188` when the byte at `+0x18C` is set, otherwise the
/// word at `+0x188` of the object `+0x188` points at (none when that is
/// null). For each entry (the walk going on while the node is not empty,
/// `008256d0`, and nothing is found yet) with a form and the key `key`,
/// a number from `00487f50`, masked with 0x63, below the chance byte
/// (signed compare) picks the entry's form; `RET 4`.
pub fn fn_00512d40(e: &mut Engine, this: Ptr, key: u32) -> u32 {
    let base = this.addr();
    let mut found = 0u32;
    let mut node = if e.mem.u8(base + 0x18c) != 0 {
        e.mem.u32(base + 0x188)
    } else {
        let template = e.mem.u32(base + 0x188);
        if template != 0 {
            e.mem.u32(template + 0x188)
        } else {
            0
        }
    };
    while node != 0
        && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node))
        && found == 0
    {
        let entry_at = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let entry = e.mem.u32(entry_at);
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        if e.mem.u32(entry) != 0 && e.mem.u32(entry + 8) == key {
            let roll = (typed_call!(
                crate::forms::FAMILY,
                0x0048_7f50,
                crate::forms::leveled_list::random_number(e)
            )
            .into_ret()
            .u32()
                & 0x63) as i32;
            if roll < i32::from(e.mem.u8(entry + 4)) {
                found = e.mem.u32(entry);
            }
        }
    }
    found
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0051_2d40, fn_00512d40(Ptr, u32) -> u32)]
}
