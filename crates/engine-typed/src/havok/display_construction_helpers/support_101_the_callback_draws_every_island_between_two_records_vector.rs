use engine_core::prelude::*;

const LABEL_END: u32 = 0x010c_41f8;

const LABEL_POST_SIMULATION: u32 = 0x010d_164c;

use crate::havok::animation_and_bounds::hkainterleaveduncompressedanimation_group::profile_record;

// Typed from 00de2fa0
pub fn the_callback_draws_every_island_between_two_records(e: &mut Engine, this: Ptr, arg_1: u32) {
    profile_record(e, LABEL_POST_SIMULATION);
    let viewer = this.addr().wrapping_sub(0x28);
    let islands = e.vcall(viewer, 0xc, &args![arg_1]).u32();
    let mut index: i32 = 0;
    while index < e.mem.i32(islands.wrapping_add(4)) {
        let data = e.mem.u32(islands);
        let island = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)));
        engine_core::typed_call!(crate::havok::FAMILY, 0x00de_2da0, crate::havok::constraint_tools::hkpcontactpointviewer_link::draw_all_contact_points_in_island(e,crate::word_as(viewer),crate::word_as(island)));
        index = index.wrapping_add(1);
    }
    profile_record(e, LABEL_END);
}
