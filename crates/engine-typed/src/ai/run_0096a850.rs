use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

// Typed from 0096a850
/// Constructor of an object of this unit (the engine map gives it no name; Ghidra shows one
/// word, `this` in `ECX`, and the function ends in a plain `RET`). It runs the array
/// constructor `0096af30(this, 0, 1)` (capacity 0, second word 1), sizes the array to 1000
/// elements with `0096ad30`, stores a null pointer into each of the 1000 slots with `0096ae90`
/// (a null pointer kept in a stack word passed by address), then clears three tables of four
/// words at `+0x10`, `+0x20` and `+0x30`. Returns `this`. The exception-unwinding frame is not
/// translated.
pub fn fn_0096a850(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        crate::ai::FAMILY,
        0x0096_af30,
        crate::ai::operations::construct_2(
            e,
            crate::word_as(this),
            crate::word_as(0u32),
            crate::word_as(1u32)
        )
    );
    typed_call!(
        crate::ai::FAMILY,
        0x0096_ad30,
        crate::ai::run_0096ad00::fn_0096ad30(e, crate::word_as(this), crate::word_as(1000u32))
    );
    e.with_stack(4, |e, null_word| {
        for index in 0..1000u32 {
            e.mem.set_u32(null_word.addr(), 0);
            typed_call!(
                crate::process::FAMILY,
                0x0096_ae90,
                crate::process::array::set_element(
                    e,
                    crate::word_as(this),
                    crate::word_as(index),
                    crate::word_as(null_word)
                )
            );
        }
    });
    let base = this.addr();
    for index in 0..4u32 {
        e.mem.set_u32(base + 0x10 + index * 4, 0);
        e.mem.set_u32(base + 0x20 + index * 4, 0);
        e.mem.set_u32(base + 0x30 + index * 4, 0);
    }
    this
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0096_a850, fn_0096a850(Ptr) -> Ptr)]
}
