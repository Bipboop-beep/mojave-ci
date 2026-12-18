use engine_core::prelude::*;

const CRT_SQRT: u32 = 0x00ec_6040;
const CRT_SIN: u32 = 0x00ec_a0a0;
const CRT_COS: u32 = 0x00ec_9f70;
const CRT_ASIN: u32 = 0x00ec_9650;
const CRT_ACOS: u32 = 0x00ec_a1d0;
const HALF_DOUBLE: u32 = 0x0101_1588;
const MINUS_ONE_DOUBLE: u32 = 0x0101_a6b0;
const MINUS_QUARTER_DOUBLE: u32 = 0x0109_c9e0;
const PI_FLOAT: u32 = 0x0109_c9c4;
const SINE_EPSILON: u32 = 0x0109_c9c0;
pub(super) const SNAP_EPSILON: u32 = 0x0109_afc4;

/// The exe's constants this file's functions read, mapped and set.
pub(super) fn constants(e: &mut Engine) {
    for page in [0x0101_1000u32, 0x0101_a000, 0x0109_a000, 0x0109_c000] {
        e.map(page, 0x1000);
    }
    e.mem.set_f64(HALF_DOUBLE, 0.5);
    e.mem.set_f64(MINUS_ONE_DOUBLE, -1.0);
    e.mem.set_f64(MINUS_QUARTER_DOUBLE, -0.25);
    e.mem.set_u32(PI_FLOAT, 0x4049_0fdb);
    e.mem.set_u32(SINE_EPSILON, 0x3a83_126f);
    e.mem.set_u32(SNAP_EPSILON, 0x322b_cc77);
}

/// The CRT maths helpers, as the engine's ST0-passing doubles.
pub(super) fn crt(e: &mut Engine) {
    e.register(CRT_SQRT, |_, a| f64::take(a, &mut 0).sqrt().into_ret());
    e.register(CRT_SIN, |_, a| f64::take(a, &mut 0).sin().into_ret());
    e.register(CRT_COS, |_, a| f64::take(a, &mut 0).cos().into_ret());
    e.register(CRT_ASIN, |_, a| f64::take(a, &mut 0).asin().into_ret());
    e.register(CRT_ACOS, |_, a| f64::take(a, &mut 0).acos().into_ret());
}
