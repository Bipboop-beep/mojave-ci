use crate::havok::convex_list_shape::list_object as action_of;
use crate::havok::convex_transform_shape::copy_bytes;
use engine_core::prelude::*;
const DEFAULT_VECTOR_FLOAT: u32 = 0x0101_1d78;

// Typed from 00cc3a50
pub fn bhk_dashpot_action_copy_cinfo(e: &mut Engine, this: Ptr, cinfo: u32) {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_a800, crate::havok::triangle_and_weapon_shapes::support_21_copies_the_two_words_of_the_inner_object_object::copies_the_two_words_of_the_inner_object(e,crate::word_as(this.addr()),crate::word_as(cinfo)));
    let default = e.mem.u32(DEFAULT_VECTOR_FLOAT);
    e.with_stack(0x20, |e, local| {
        let first = local.addr();
        let second = first + 0x10;
        for lane in [0, 4, 8, 12] {
            e.mem.set_u32(first + lane, default);
            e.mem.set_u32(second + lane, default);
        }
        let action = action_of(e, this);
        if action != 0 {
            copy_bytes(e, first, action + 0x20, 16);
            copy_bytes(e, second, action + 0x30, 16);
        }
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x004b_4db0,
            crate::scene::unplaced_a_004::load_four_lane_floats(
                e,
                crate::word_as(cinfo + 0x10),
                crate::word_as(first)
            )
        );
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x004b_4db0,
            crate::scene::unplaced_a_004::load_four_lane_floats(
                e,
                crate::word_as(cinfo + 0x10),
                crate::word_as(second)
            )
        );
    });
    let action = action_of(e, this);
    let first = if action != 0 {
        x87_quiet_bits(e.mem.u32(action + 0x40))
    } else {
        0
    };
    e.mem.set_u32(cinfo + 0x30, first);
    let action = action_of(e, this);
    let second = if action != 0 {
        x87_quiet_bits(e.mem.u32(action + 0x44))
    } else {
        0
    };
    e.mem.set_u32(cinfo + 0x34, second);
}
