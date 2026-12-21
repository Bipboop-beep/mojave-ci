use engine_core::prelude::*;
fn load_vector(e: &Engine, from: u32) -> [u32; 4] {
    std::array::from_fn(|lane| {
        e.mem
            .u32(from.wrapping_add(4 * u32::try_from(lane).expect("index fits in a game word")))
    })
}

use crate::havok::display_construction_helpers::support_101_the_default_constructor_zeroes_the_parameters_group_244_sdk::store_vector;

const VTABLE: u32 = 0x010d_82a4;

use crate::havok::display_construction_helpers::support_101_the_default_constructor_zeroes_the_parameters_group_244_sdk::start_block;

// Typed from 00de53b0
pub fn the_parameter_constructor_builds_the_block_and_copies_the_vectors(
    e: &mut Engine,
    this: Ptr,
    angle: f32,
    scale: f32,
    sides: u32,
    direction: Ptr,
    point: Ptr,
) -> Ptr {
    let me = this.addr();
    start_block(e, me);
    e.mem.set_u32(me, VTABLE);
    let point_vector = load_vector(e, point.addr());
    store_vector(e, me.wrapping_add(0x60), point_vector);
    for word in 0..3 {
        let value = e.mem.u32(direction.addr().wrapping_add(4 * word));
        e.mem.set_u32(me.wrapping_add(0x70 + 4 * word), value);
    }
    let direction_last = e.mem.u32(direction.addr().wrapping_add(0xc));
    e.mem
        .set_u32(me.wrapping_add(0x84), x87_quiet_bits(angle.to_bits()));
    e.mem
        .set_u32(me.wrapping_add(0x88), x87_quiet_bits(scale.to_bits()));
    e.mem.set_u32(me.wrapping_add(0x7c), direction_last);
    e.mem.set_u32(me.wrapping_add(0x80), sides);
    this
}
