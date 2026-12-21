use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// `2.0` (`double`, `0x01011590`).
const TWO: u32 = 0x0101_1590;

// Typed from 009a49b0
/// Unnamed in the engine map (`thiscall`, `RET 8`): `this`'s float at `+0x10` times 2.0
/// (`0x01011590`) divided by a count: with `actor`, the integer its value owner at `+0xa4`
/// gives for 0x10 (slot `+8`) as a float; without, `fallback`. Rounded to a float.
pub fn fn_009a49b0(e: &mut Engine, this: Ptr, actor: u32, fallback: f32) -> f32 {
    let divisor = if actor != 0 {
        let owner = actor + 0xa4;
        let count = e.vcall(owner, 0x8, &args![0x10u32]).i32();
        x87_store32(f64::from(count))
    } else {
        x87_quiet_bits(fallback.to_bits())
    };
    let base = x87_load32(e.mem.u32(this.addr() + 0x10));
    let two = f64::from_bits(e.mem.u64(TWO));
    let product = x87_mul(base, two);
    let result = x87_store32(x87_div(product, x87_m32(divisor)));
    f32::from_bits(x87_quiet_bits(result))
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x009a_49b0, fn_009a49b0(Ptr, u32, f32) -> f32)]
}
