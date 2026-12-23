use engine_core::prelude::*;
const EDGE_VERTICES: u32 = 0x010c_b440;

const HALF: u32 = 0x0101_6248;

const LARGE_GAP: u32 = 0x0104_da48;

const LARGE_NEGATIVE_GAP: u32 = 0x0104_e148;

const ONES: u32 = 0x010e_c7f0;

const PARAMETER_ABOVE: u32 = 0x010c_b42c;

const PARAMETER_BELOW: u32 = 0x010c_b430;

const SIGN_MASK: u32 = 0x010c_44d0;

const THREE: u32 = 0x0101_7718;

const TOUCH_EPSILON: u32 = 0x010c_b428;

const ZERO: u32 = 0x0101_1d78;

const ZERO_VECTOR: u32 = 0x0126_7e30;

pub(crate) fn install(e: &mut Engine) {
    for (at, length) in [
        (LARGE_GAP, 4),
        (LARGE_NEGATIVE_GAP, 4),
        (ONES, 16),
        (ZERO_VECTOR, 16),
        (SIGN_MASK, 16),
        (ZERO, 4),
        (THREE, 4),
        (HALF, 4),
        (TOUCH_EPSILON, 4),
        (PARAMETER_ABOVE, 4),
        (PARAMETER_BELOW, 8),
        (EDGE_VERTICES, 8),
    ] {
        e.map(at, length);
    }
    e.mem.set_u32(LARGE_GAP, 0x7f7f_ffee);
    e.mem.set_u32(LARGE_NEGATIVE_GAP, 0xff7f_ffee);
    for lane in 0..4 {
        e.mem.set_f32(ONES + 4 * lane, 1.0);
        e.mem.set_f32(ZERO_VECTOR + 4 * lane, 0.0);
        e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
    }
    e.mem.set_f32(ZERO, 0.0);
    e.mem.set_f32(THREE, 3.0);
    e.mem.set_f32(HALF, 0.5);
    e.mem.set_u32(TOUCH_EPSILON, 0x2880_0000);
    e.mem.set_u32(PARAMETER_ABOVE, 0x3f80_0347);
    e.mem.set_u64(PARAMETER_BELOW, 0xbf1a_36e2_e000_0000);
    for (i, index) in [2u8, 0, 1, 2, 0].into_iter().enumerate() {
        e.mem.set_u8(EDGE_VERTICES + i as u32, index);
    }
}
