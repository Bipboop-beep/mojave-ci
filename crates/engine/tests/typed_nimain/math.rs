//! Differential tests for `NiFastATan2` (`00a811f0`), including 24-bit vs 53-bit precision.

use super::math_world::{with_cw, ROUNDING_BY_THREAD, WORKER_THREAD};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{math, NIMAIN};

const HALF_PI: u32 = 0x011a_b3f8;
const ZERO_RATIO_ANSWER: u32 = 0x0109_e238;
const HALF_TURN: u32 = 0x0101_ff40;
const COEFFICIENT_0: u32 = 0x0109_e260;
const COEFFICIENT_1: u32 = 0x0109_e258;
const COEFFICIENT_2: u32 = 0x0109_e250;
const COEFFICIENT_3: u32 = 0x0109_e248;
const COEFFICIENT_4: u32 = 0x0109_e240;

pub(super) fn map_atan2_constants(e: &mut Engine) {
    for page in [0x0101_f000u32, 0x0109_e000, 0x011a_b000] {
        e.map(page, 0x1000);
    }
    e.mem.set_f32(HALF_PI, f32::from_bits(0x3fc9_0fdb));
    e.mem
        .set_f32(ZERO_RATIO_ANSWER, f32::from_bits(0x4049_0fdb));
    e.mem
        .set_f64(HALF_TURN, f64::from_bits(0x4009_21fb_6000_0000));
    e.mem
        .set_f64(COEFFICIENT_0, f64::from_bits(0x3f95_55cb_e000_0000));
    e.mem
        .set_f64(COEFFICIENT_1, f64::from_bits(0x3fb5_cb46_c000_0000));
    e.mem
        .set_f64(COEFFICIENT_2, f64::from_bits(0x3fc7_0edc_4000_0000));
    e.mem
        .set_f64(COEFFICIENT_3, f64::from_bits(0x3fd5_23a0_8000_0000));
    e.mem
        .set_f64(COEFFICIENT_4, f64::from_bits(0x3fef_fee7_0000_0000));
}

#[test]
fn fast_atan2_differential() {
    const VALUES: &[u32] = &[
        0.0f32.to_bits(),
        (-0.0f32).to_bits(),
        1.0f32.to_bits(),
        (-1.0f32).to_bits(),
        0.33333334f32.to_bits(),
        (-0.7123456f32).to_bits(),
        2.1234567f32.to_bits(),
        (-3.456789f32).to_bits(),
        1.0e-20f32.to_bits(),
        f32::NAN.to_bits(),
    ];
    Diff::new(entry!(0x00a8_11f0, math::fast_atan2(f32, f32) -> f32))
        .family(&NIMAIN)
        .control_words(ROUNDING_BY_THREAD)
        .allow_nan_payloads()
        .inputs(&[Input::Of(VALUES), Input::Of(VALUES)])
        .setup(|e, c| {
            map_atan2_constants(e);
            vec![c.word(0), c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn fast_atan2_respects_x87_rounding_control() {
    let mut e = Engine::new();
    map_atan2_constants(&mut e);
    // Every intermediate in NiFastATan2 spills to f32 right after a single op on exact-f32
    // constants, so 24-bit and 53-bit nearest-even agree, while directed rounding differs.
    let down = with_cw(0x047f, || {
        math::fast_atan2(&mut e, 0.7123456, 1.2345679).to_bits()
    });
    let up = with_cw(0x087f, || {
        math::fast_atan2(&mut e, 0.7123456, 1.2345679).to_bits()
    });
    let main = with_cw(MAIN_THREAD, || {
        math::fast_atan2(&mut e, 0.7123456, 1.2345679).to_bits()
    });
    let worker = with_cw(WORKER_THREAD, || {
        math::fast_atan2(&mut e, 0.7123456, 1.2345679).to_bits()
    });
    assert_ne!(
        down, up,
        "directed rounding control must affect NiFastATan2"
    );
    assert_eq!(main, worker);
}
