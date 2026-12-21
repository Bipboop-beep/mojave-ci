use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// The word `0043b3b0` returns when it finds nothing (`0xFFFF`).
pub(crate) const NOT_FOUND_INDEX: u32 = 0x0109_6320;

// Typed from 0043b3b0
/// `NiNode`: the index of `child` in the child array (base at +0x38, 16-bit
/// count at +0x3C), or the word at `01096320` (`0xFFFF`) when it is not there.
pub fn fn_0043b3b0(e: &mut Engine, this: Ptr, child: Ptr) -> u16 {
    let base = e.mem.u32(this.addr() + 0x38);
    let count = e.mem.u16(this.addr() + 0x3c);
    for index in 0..count {
        if e.mem.u32(base + index as u32 * 4) == child.addr() {
            return index;
        }
    }
    e.global::<u16>(NOT_FOUND_INDEX)
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0043_b3b0, fn_0043b3b0(Ptr, Ptr) -> u16),
    ]
}
