use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const NODE_BODY_TYPE: u32 = 0x0126_81c0;

const NODE_CAST_TYPE: u32 = 0x011f_4428;

const NODE_OWNER_TYPE: u32 = 0x0126_7e64;

fn cast_scene_object(e: &mut Engine, object: u32, to: u32) -> u32 {
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0065_3290, crate::dispatch::scene::cast(e,crate::word_as(object),crate::word_as(to)); registers object, to).u32()
}

// Typed from 00ca1f00
pub fn the_node_walk_hands_physics_objects_to_the_gatherer_and_recurses(
    e: &mut Engine,
    this: Ptr,
    node: u32,
    list_a: u32,
    list_b: u32,
) {
    visit_the_node_walk_hands_physics_objects_to_the_gatherer_and_recurses(
        e, this, node, list_a, list_b,
    )
}

fn visit_the_node_walk_hands_physics_objects_to_the_gatherer_and_recurses(
    e: &mut Engine,
    this: Ptr,
    node: u32,
    list_a: u32,
    list_b: u32,
) {
    if node == 0 {
        return;
    }
    let owner = e.mem.u32(node + 0x1c);
    if owner != 0 {
        let casted = cast_scene_object(e, owner, NODE_OWNER_TYPE);
        if casted != 0 {
            let holder = e.mem.u32(casted + 0x10);
            if holder != 0 {
                let body = cast_scene_object(e, holder, NODE_BODY_TYPE);
                if body != 0 && e.vcall(body, 0x94, &args![]).u32() != 0 {
                    typed_call!(FAMILY,0x00ca_11e0, crate::havok::rigid_body_serialization::bhkragdollpenetrationutil_dispatch::gathering_collects_the_items_and_the_body(e, this, body, list_a, list_b));
                }
            }
        }
    }
    let as_node = cast_scene_object(e, node, NODE_CAST_TYPE);
    if as_node != 0 && e.mem.u16(as_node + 0xa6) != 0 {
        let mut index = 0;
        loop {
            let child = e.mem.u32(e.mem.u32(as_node + 0xa0) + 4 * index);
            typed_call!(
                FAMILY,
                0x00ca_1f00,
                the_node_walk_hands_physics_objects_to_the_gatherer_and_recurses(
                    e, this, child, list_a, list_b
                )
            );
            index += 1;
            if index >= u32::from(e.mem.u16(as_node + 0xa6)) {
                break;
            }
        }
    }
}
