use super::quaternion_group::{
    complete_quaternion, ensure_scale, place_components, rounded, store_float,
};
use engine_core::prelude::*;
use engine_core::x87::x87_step;
const STATIC_24: (u32, u32) = (0x0126_efa4, 0x0126_efa0);
const STEPS_63_DOUBLE: u32 = 0x010e_c930;

// Typed from 00e52920
pub fn unpack_24_decodes_seven_bit_fields_around_the_largest(
    e: &mut Engine,
    packed: Ptr,
    out: Ptr,
) {
    ensure_scale(e, STATIC_24, STEPS_63_DOUBLE, true);
    let base = packed.addr();
    let (b0, b1, b2) = (e.mem.u8(base), e.mem.u8(base + 1), e.mem.u8(base + 2));
    let largest = ((u32::from(b1) & 0x80 | u32::from(b0 >> 1)) >> 6) as usize;
    for lane in 0..4 {
        e.mem.set_u32(out.addr() + 4 * lane, 0);
    }
    let scale = x87_load32(e.mem.u32(STATIC_24.1));
    let steps = [
        i32::from(b0 & 0x7f) - 0x3f,
        i32::from(b1 & 0x7f) - 0x3f,
        i32::from(b2 & 0x7f) - 0x3f,
    ];
    let values = [
        store_float(rounded((x87_step(f64::from(steps[0])) * scale).value())),
        store_float(rounded((x87_step(f64::from(steps[1])) * scale).value())),
        store_float(rounded((x87_step(scale) * f64::from(steps[2])).value())),
    ];
    place_components(e, out, largest, values);
    let negative = e.mem.u8(base + 2) & 0x80 != 0;
    complete_quaternion(e, out, largest, negative);
}
