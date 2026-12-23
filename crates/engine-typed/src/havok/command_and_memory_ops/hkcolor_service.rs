use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::x87_step;
const COLOR_SCALE: u32 = 0x0101_e568;

// Typed from 00cabb30
pub fn hk_color_rgb_from_floats(
    e: &mut Engine,
    first: f32,
    second: f32,
    third: f32,
    fourth: f32,
) -> u32 {
    let mut converted = [0u32; 4];
    for (slot, value) in [(3, fourth), (0, first), (1, second), (2, third)] {
        let scale: f64 = e.global(COLOR_SCALE);
        let scaled = (x87_step(f64::from(x87_quiet(value))) * scale).single();
        converted[slot] = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_fef0, crate::havok::matrix_and_memory_ops::hkmathtypes_computation::hk_math_hk_float_to_int(e,crate::word_as(scaled)); registers scaled).u32();
    }
    typed_call!(
        FAMILY,
        0x00ca_bb00,
        crate::havok::components::hk_color_rgb_from_chars(
            e,
            converted[0],
            converted[1],
            converted[2],
            converted[3]
        )
    )
}
