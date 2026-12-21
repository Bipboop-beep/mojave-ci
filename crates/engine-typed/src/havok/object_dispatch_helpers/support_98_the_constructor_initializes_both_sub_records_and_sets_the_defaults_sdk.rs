use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const HALF: u32 = 0x0101_6248;

const SETTING_A: u32 = 0x0101_df44;

const SETTING_B: u32 = 0x0101_81bc;

const ZERO: u32 = 0x0101_1d78;

// Typed from 00dd4bf0
pub fn the_constructor_initializes_both_sub_records_and_sets_the_defaults(
    e: &mut Engine,
    this: u32,
    mode: u32,
) -> u32 {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00dd_50f0,
        crate::havok::data_containers::initialize_default_value(
            e,
            crate::word_as(this + 8),
            crate::word_as(mode)
        )
    );
    typed_call!(
        FAMILY,
        0x00dd_5150,
        crate::havok::data_containers::initialize_count_7(e, this + 0x20, mode)
    );
    let half = x87_quiet_bits(e.mem.u32(HALF));
    e.mem.set_u32(this + 0x40, half);
    let setting_a = e.mem.u32(SETTING_A);
    let setting_b = e.mem.u32(SETTING_B);
    let zero = e.mem.u32(ZERO);
    e.mem.set_u32(this + 0x44, x87_quiet_bits(setting_a));
    e.mem.set_u32(this + 0x48, 1.0f32.to_bits());
    e.mem.set_u32(this + 0x60, 5);
    for (i, bits) in [setting_a, setting_a, setting_b, zero]
        .into_iter()
        .enumerate()
    {
        e.mem.set_u32(
            this + 0x50 + 4 * u32::try_from(i).expect("index fits in a game word"),
            bits,
        );
    }
    e.mem.set_u8(this + 0x64, 1);
    e.mem.set_u32(this + 4, 0);
    this
}
