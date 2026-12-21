use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

// Typed from 00906f80
/// Unnamed in the engine map (`thiscall`, `RET 0xc`; `value`, `mask`, `shift`
/// are bytes): replaces the bits of the byte at `+0x30` selected by `mask`
/// with `value << (shift & 31)` (the shifted value is not masked: bits of it
/// outside `mask` are set in the byte, as the code ORs it in; only the low byte
/// is stored).
pub fn fn_00906f80(e: &mut Engine, this: Ptr, value: u8, mask: u8, shift: u8) {
    let old = u32::from(e.mem.u8(this.addr() + 0x30));
    let new = (old & !u32::from(mask)) | (u32::from(value) << (u32::from(shift) & 0x1f));
    e.mem.set_u8(this.addr() + 0x30, new as u8);
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0090_6f80, fn_00906f80(Ptr, u8, u8, u8))]
}
