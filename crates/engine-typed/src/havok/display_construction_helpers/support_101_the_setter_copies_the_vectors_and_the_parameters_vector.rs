use engine_core::prelude::*;
fn load_vector(e: &Engine, from: u32) -> [u32; 4] {
    std::array::from_fn(|lane| {
        e.mem
            .u32(from.wrapping_add(4 * u32::try_from(lane).expect("index fits in a game word")))
    })
}

use crate::havok::display_construction_helpers::support_101_the_default_constructor_zeroes_the_parameters_group_244_sdk::store_vector;

const VTABLE: u32 = 0x010d_8274;

use crate::havok::display_construction_helpers::support_101_the_default_constructor_zeroes_the_parameters_sdk::start_block;

// Typed from 00de49b0
#[allow(clippy::too_many_arguments)] // Preserve the upstream calling convention.
pub fn the_parameter_constructor_builds_the_block_and_copies_the_vectors(
    e: &mut Engine,
    this: Ptr,
    centre: Ptr,
    axis: Ptr,
    start_direction: Ptr,
    start_angle: f32,
    end_angle: f32,
    radius: f32,
    segments: u32,
) -> Ptr {
    let me = this.addr();
    start_block(e, me);
    e.mem.set_u32(me, VTABLE);
    let axis_vector = load_vector(e, axis.addr());
    store_vector(e, me.wrapping_add(0x60), axis_vector);
    let direction_vector = load_vector(e, start_direction.addr());
    store_vector(e, me.wrapping_add(0x70), direction_vector);
    for word in 0..3 {
        let value = e.mem.u32(centre.addr().wrapping_add(4 * word));
        e.mem.set_u32(me.wrapping_add(0x80 + 4 * word), value);
    }
    let centre_last = e.mem.u32(centre.addr().wrapping_add(0xc));
    e.mem
        .set_u32(me.wrapping_add(0x90), x87_quiet_bits(start_angle.to_bits()));
    e.mem
        .set_u32(me.wrapping_add(0x94), x87_quiet_bits(end_angle.to_bits()));
    e.mem.set_u32(me.wrapping_add(0x8c), centre_last);
    e.mem.set_u32(me.wrapping_add(0x9c), segments);
    e.mem
        .set_u32(me.wrapping_add(0x98), x87_quiet_bits(radius.to_bits()));
    this
}
