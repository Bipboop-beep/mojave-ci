use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// `0.0` (`double`).
const ZERO: u32 = 0x0101_2060;

// Typed from 0040eb10
/// Whether `a` and `b` differ by less than `epsilon` (cdecl, three floats):
/// false when `epsilon` is below 0.0, otherwise `epsilon > |a - b|`, the
/// difference taken as `a - b` when `b < a` and as `b - a` otherwise
/// (also when either is NaN). Any NaN makes the result false.
pub fn fn_0040eb10(e: &mut Engine, a: f32, b: f32, epsilon: f32) -> bool {
    let zero: f64 = e.global(ZERO);
    // FCOMP: C0 alone (less) returns false; equal, greater and unordered go on.
    if (epsilon as f64) < zero {
        return false;
    }
    let difference = if (b as f64) < a as f64 {
        a as f64 - b as f64
    } else {
        b as f64 - a as f64
    };
    epsilon as f64 > difference
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0040_eb10, fn_0040eb10(f32, f32, f32) -> bool)]
}
