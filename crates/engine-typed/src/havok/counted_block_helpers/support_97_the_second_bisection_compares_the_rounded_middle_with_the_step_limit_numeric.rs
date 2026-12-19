use engine_core::prelude::*;
use engine_core::x87::fistp;
const FIRST_ADDEND: u32 = 0x0126_7e30;

const HALF: u32 = 0x0101_1588;

const LOWER_START: u32 = 0x0101_7b78;

const OFFSET: u32 = 0x0103_5718;

const ONE: u32 = 0x0101_2068;

const UPPER_START: u32 = 0x0105_0cb0;

use crate::havok::counted_block_helpers::support_97_the_first_bisection_keeps_raising_the_lower_bound_while_the_low_bits_stay_below_0xb_object::middle;

fn return_value(bits: u32) -> f32 {
    f32::from_bits(x87_quiet_bits(bits))
}

use crate::havok::geometry_support::wavelet_analysis::addps;

use crate::havok::geometry_support::shared::load_vec_at as load_vec;

use crate::havok::geometry_support::shared::mulps;

// Typed from 00d974f0
pub fn the_second_bisection_compares_the_rounded_middle_with_the_step_limit(e: &mut Engine) -> f32 {
    let mut lo = x87_quiet_bits(e.mem.u32(LOWER_START));
    let mut hi = x87_quiet_bits(e.mem.u32(UPPER_START));
    let one = f32::from_bits(e.mem.u32(ONE));
    // `LEA ECX,[EAX - 0xc]` runs once, before the loop (00d9751e): the limit stays 0x17 - 0xc.
    let limit = 0x17u32.wrapping_sub(0xc);
    for _ in 0..0x17u32 {
        let first = load_vec(e, FIRST_ADDEND);
        let mid = middle(e, hi, lo);
        let lanes = [f32::from_bits(mid); 4];
        let moved = addps(lanes, first);
        let scaled = mulps(moved, [one; 4]);
        // FLD / FSTP / FLD / FISTP of each lane: the stored integers are never read again but
        // lane 0.
        let integers: Vec<u32> = scaled
            .iter()
            .map(|lane| u32::from_ne_bytes(fistp(f64::from(x87_quiet(*lane))).to_ne_bytes()))
            .collect();
        let quiet = x87_quiet_bits(mid);
        if integers[0] < limit {
            lo = quiet;
        } else {
            hi = quiet;
        }
    }
    let sum = rounded(x87_load32(hi) + x87_m32(lo));
    let product = rounded(sum * e.mem.f64(HALF));
    return_value(store_float(rounded(product - e.mem.f64(OFFSET))))
}

use crate::havok::box_contacts::hkpboxboxagent_collection::rounded;

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
