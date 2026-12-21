use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};


/// `1280.0` (`double`, `0106e960`).
const SCALE_0106E960: u32 = 0x0106_e960;
/// `004dc1f0` (`renderer.cpp`, no words): the integer at `0118947c` (the screen width
/// the scale is divided by, by its use here; not confirmed).
const SCREEN_SIZE_004DC1F0: u32 = 0x004d_c1f0;

// Typed from 007697f0
/// Unnamed in the engine map (hacking menu; `thiscall`, plain `RET`, the result in ST0):
/// the float +0x4ac times 1280.0 (`0106e960`), divided by the integer `004dc1f0`
/// returns, times the float +0x4d0, rounded to a `float`.
pub fn fn_007697f0(e: &mut Engine, this: Ptr) -> f64 {
    let base = this.addr();
    let scale = f64::from_bits(e.mem.u64(SCALE_0106E960));
    let scaled = x87_mul(x87_load32(e.mem.u32(base + 0x4ac)), scale);
    let size = typed_call!(crate::cell_refs::FAMILY, 0x004d_c1f0, crate::cell_refs::fields::renderer_read_render_width(e)).into_ret().i32();
    // FDIVR double: the stored product over the integer.
    let ratio = x87_div(scaled, f64::from(size));
    let result = x87_store32(x87_mul(ratio, x87_m32(e.mem.u32(base + 0x4d0))));
    x87_load32(result)
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0076_97f0, fn_007697f0(Ptr) -> f64),
    ]
}
