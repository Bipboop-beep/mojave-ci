//! The `PathBuilder`'s plain segment (`006cec40`) and the current node's teleport-door and
//! door-flag setters (`006cc560`, `006cc5a0`). The navmesh segments are in
//! [`super::pathbuilder_rest`].

use super::builder_build::{node_location, solution, virtual_node, with_frame};
use super::pathbuilder::PathBuilder;
use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

const POINT: u32 = 0x011f_426c;
const SOLUTION_LAST_CURRENT_NODE: u32 = 0x006b_05a0;
const VIRTUAL_NODE_DOOR: u32 = 0x0055_b980;
// Typed from 006cc560
/// `PathingNode::SetTeleportDoor` (Xbox PDB): stores the door in `pDoorRef` (+0x38), moves
/// `Location` to the door's linked position and sets flag bits 0 and 1.
pub fn set_teleport_door(e: &mut Engine, this: u32, door: u32) {
    e.mem.set_u32(this + 0x38, door);
    let door = e.mem.u32(this + 0x38);
    let position = typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_8fa0,
        crate::cell_refs::operations::tes_object_refr_get_linked_door_teleport_position(
            e,
            crate::word_as(door)
        )
    );
    engine_core::typed_call!(
        FAMILY,
        0x006d_d460,
        super::location::set_location(e, crate::word_as(this + 4), crate::word_as(position))
    );
    let flags = e.mem.u32(this);
    e.mem.set_u32(this, flags | 3);
}

// Typed from 006cc5a0
/// Sets (`value`) or clears bit 2 (`4`) of the node's `iFlags`.
pub fn set_door_flag(e: &mut Engine, this: u32, value: bool) {
    let flags = e.mem.u32(this);
    let flags = if value {
        flags | 4
    } else {
        flags & 0xffff_fffb
    };
    e.mem.set_u32(this, flags);
}

// Typed from 006cec40
/// Appends a current node for every virtual node from `first` to `last` (a segment without
/// navmeshes): the node's location, moved to its best navmesh info's point (+0x10) unless the
/// node has bit 1. A door node at `last` passes its door to the last current node. Returns true.
pub fn build_plain_segment(e: &mut Engine, this: Ptr<PathBuilder>, first: u32, last: u32) -> bool {
    with_frame(e, 0x40, |e, f| {
        let sol = solution(e, this);
        let copy = f.at(-0x38);
        let mut index = first;
        while index <= last {
            let node = virtual_node(e, sol, index);
            let location = node_location(e, node);
            typed_call!(
                FAMILY,
                0x006d_cc40,
                super::location::copy(e, Ptr::new(copy), Ptr::new(location))
            );
            let node = virtual_node(e, sol, index);
            if !typed_call!(
                FAMILY,
                0x006c_ac70,
                super::builder_segments::node_has_flag_2(e, node)
            ) {
                let info = engine_core::typed_call!(
                    FAMILY,
                    0x006d_d540,
                    super::location::best_info(e, crate::word_as(copy))
                );
                engine_core::typed_call!(
                    FAMILY,
                    0x006d_d460,
                    super::location::set_location(
                        e,
                        crate::word_as(copy),
                        crate::word_as(info + 0x10)
                    )
                );
            }
            typed_call!(
                FAMILY,
                0x0069_f920,
                super::pov_search_misc::append_node(e, Ptr::new(sol), copy, POINT)
            );
            typed_call!(
                crate::forms::FAMILY,
                0x004f_f7e0,
                crate::forms::fields::write_save_game_vtable(e, crate::word_as(copy))
            );
            index = index.wrapping_add(1);
        }
        let node = virtual_node(e, sol, last);
        if typed_call!(
            FAMILY,
            0x006c_a0c0,
            super::builder_nodes::virtual_node_is_door(e, node)
        ) {
            let node = virtual_node(e, sol, last);
            let door = e.call(VIRTUAL_NODE_DOOR, &args![node]).u32();
            let current = e.call(SOLUTION_LAST_CURRENT_NODE, &args![sol]).u32();
            typed_call!(FAMILY, 0x006c_c560, set_teleport_door(e, current, door));
        }
        true
    })
}
