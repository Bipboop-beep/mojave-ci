use crate::crt::low_byte;
use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

// Typed from 00906f80
/// Unnamed in the engine map.
pub fn fn_00906f80(e: &mut Engine, this: Ptr, value: u8, mask: u8, shift: u8) {
    let old = u32::from(e.mem.u8(this.addr() + 0x30));
    let new = (old & !u32::from(mask)) | (u32::from(value) << (u32::from(shift) & 0x1f));
    e.mem.set_u8(this.addr() + 0x30, low_byte(new));
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0090_6f80, fn_00906f80(Ptr, u8, u8, u8))]
}
