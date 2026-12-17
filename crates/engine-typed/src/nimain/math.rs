//! `NiFastATan2`: Gamebryo's polynomial `atan2(y, x)` approximation, generic over [`Real`]
//! for main-thread 24-bit and worker-thread 53-bit x87 precision.

use super::quaternion::{dbl, ld, magnitude, spill};
use crate::native::{float_precision, Main24, Real};
use engine_core::{entry, AbiFn, Engine};

/// `NiFastATan2`'s exe constants: `float` pi/2, `float` zero-ratio answer, `double` half-turn
/// and the five `double` polynomial coefficients.
const HALF_PI: u32 = 0x011a_b3f8;
const ZERO_RATIO_ANSWER: u32 = 0x0109_e238;
const HALF_TURN: u32 = 0x0101_ff40;
const COEFFICIENT_0: u32 = 0x0109_e260;
const COEFFICIENT_1: u32 = 0x0109_e258;
const COEFFICIENT_2: u32 = 0x0109_e250;
const COEFFICIENT_3: u32 = 0x0109_e248;
const COEFFICIENT_4: u32 = 0x0109_e240;

fn fast_atan2_in<R: Real>(e: &Engine, y_bits: u32, x_bits: u32) -> f32 {
    let x = R::load(x_bits);
    let y = R::load(y_bits);
    if x == R::ZERO && y == R::ZERO {
        return 0.0;
    }
    let absolute_y = magnitude(y);
    let absolute_x = magnitude(x);
    let half_pi = ld::<R>(e, HALF_PI);
    let (ratio, base) = if absolute_x < absolute_y {
        let ratio = spill(x / y);
        if ratio > R::ZERO {
            (ratio, half_pi)
        } else if ratio < R::ZERO {
            (ratio, -half_pi)
        } else {
            let answer = if R::ZERO < y { half_pi } else { -half_pi };
            return f32::from_bits(answer.store());
        }
    } else {
        let ratio = spill(y / x);
        if ratio == R::ZERO {
            if x > R::ZERO {
                return 0.0;
            }
            let answer = ld::<R>(e, ZERO_RATIO_ANSWER);
            return f32::from_bits(answer.store());
        }
        (ratio, R::ZERO)
    };
    let square = spill(ratio * ratio);
    let mut term = spill(dbl::<R>(e, COEFFICIENT_0) * square);
    term = spill(term - dbl::<R>(e, COEFFICIENT_1));
    term = spill(term * square);
    term = spill(term + dbl::<R>(e, COEFFICIENT_2));
    term = spill(term * square);
    let term_bits = (term - dbl::<R>(e, COEFFICIENT_3)).store();
    let term_bits = (square * R::load(term_bits)).store();
    let term_bits = (R::load(term_bits) + dbl::<R>(e, COEFFICIENT_4)).store();
    let mut result = (ratio * R::load(term_bits)).store();
    let base = spill(base);
    if base != R::ZERO {
        result = (base - R::load(result)).store();
    }
    let half_turn = dbl::<R>(e, HALF_TURN);
    if R::ZERO > y && R::ZERO > x {
        result = (R::load(result) - half_turn).store();
    }
    if y > R::ZERO && R::ZERO > x {
        result = (half_turn + R::load(result)).store();
    }
    f32::from_bits(result)
}

// Typed from 00a811f0
pub fn fast_atan2(e: &mut Engine, y: f32, x: f32) -> f32 {
    if float_precision() {
        fast_atan2_in::<Main24>(e, y.to_bits(), x.to_bits())
    } else {
        fast_atan2_in::<f64>(e, y.to_bits(), x.to_bits())
    }
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x00a8_11f0, fast_atan2(f32, f32) -> f32)]
}
