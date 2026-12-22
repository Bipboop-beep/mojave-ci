use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

// Typed from 00a30540
/// Calls slot `0xE0` of each entry's blend interpolator with the entry's blend index.
pub fn fn_00a30540(e: &mut Engine, this: Ptr) {
    let mut index = 0u32;
    let mut offset = 0u32;
    while index < e.mem.u32(this.addr() + 0x0c) {
        let entry = e.mem.u32(this.addr() + 0x14).wrapping_add(offset);
        let object = e.mem.u32(entry + 0x08);
        if object != 0 {
            let value = u32::from(e.mem.u8(entry + 0x0c));
            e.vcall(object, 0xe0, &args![value]);
        }
        index += 1;
        offset = offset.wrapping_add(0x10);
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x00a3_0540, fn_00a30540(Ptr))]
}
