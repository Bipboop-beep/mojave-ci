use engine_core::prelude::*;

const FIRST_ADDEND: u32 = 0x0126_7e30;

const LOWER_START: u32 = 0x0101_7b78;

const ONE: u32 = 0x0101_2068;

const SECOND_ADDEND: u32 = 0x011b_1bd0;

const UPPER_START: u32 = 0x0105_0cb0;

fn bisection_result(e: &Engine, hi: u32, lo: u32) -> f32 {
    let sum = rounded(x87_load32(hi) + x87_m32(lo));
    let product = rounded(e.mem.f64(HALF) * sum);
    return_value(store_float(rounded(product - e.mem.f64(OFFSET))))
}

pub(in crate::havok) fn middle(e: &Engine, hi: u32, lo: u32) -> u32 {
    let sum = rounded(x87_load32(hi) + x87_m32(lo));
    store_float(rounded(sum * e.mem.f64(HALF)))
}

const HALF: u32 = 0x0101_1588;

const OFFSET: u32 = 0x0103_5718;

fn return_value(bits: u32) -> f32 {
    f32::from_bits(x87_quiet_bits(bits))
}

use crate::havok::geometry_support::wavelet_analysis::addps;

use crate::havok::geometry_support::shared::load_vec_at as load_vec;

use crate::havok::geometry_support::shared::mulps;

// Typed from 00d97440
pub fn the_first_bisection_keeps_raising_the_lower_bound_while_the_low_bits_stay_below_0xb(
    e: &mut Engine,
) -> f32 {
    let mut lo = x87_quiet_bits(e.mem.u32(LOWER_START));
    let mut hi = x87_quiet_bits(e.mem.u32(UPPER_START));
    let one = f32::from_bits(e.mem.u32(ONE));
    let first = load_vec(e, FIRST_ADDEND);
    let second = load_vec(e, SECOND_ADDEND);
    for _ in 0..0x17 {
        let mid = middle(e, hi, lo);
        let lanes = [f32::from_bits(mid); 4];
        let moved = addps(lanes, first);
        let scaled = mulps(moved, [one; 4]);
        let shifted = addps(scaled, second);
        let selector = u16::from_le_bytes(
            (shifted[0].to_bits() >> 6).to_le_bytes()[..2]
                .try_into()
                .unwrap(),
        );
        let quiet = x87_quiet_bits(mid);
        if selector < 0xb {
            lo = quiet;
        } else {
            hi = quiet;
        }
    }
    bisection_result(e, hi, lo)
}

use crate::havok::box_contacts::hkpboxboxagent_collection::rounded;

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
