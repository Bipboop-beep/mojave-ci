//! Apply linear and angular velocity changes to rigid bodies in a scene subtree.
use crate::{cell_refs, collision, dispatch, distant_terrain, forms, havok};
use engine_core::prelude::*;
use engine_core::typed::leaf;

#[derive(Clone, Copy)]
enum Motion {
    Linear,
    Angular,
}

fn converted_vector(e: &mut Engine, out: Ptr, point: Ptr) {
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, out));
    typed_call!(
        dispatch::FAMILY,
        0x004a_3e00,
        dispatch::math::havok_vector(e, out, point.cast())
    );
}

// Typed from 0062b8d0
pub fn change_linear(e: &mut Engine, node: Ptr, point: Ptr, replace: bool) {
    e.with_stack(16, |e, vector| {
        converted_vector(e, vector, point);
        typed_call!(super::FAMILY,0x0062_b930,linear_tree(e,node,vector,replace);inline);
    });
}

// Typed from 0062ba80
pub fn change_angular(e: &mut Engine, node: Ptr, point: Ptr, replace: bool) {
    e.with_stack(16, |e, vector| {
        converted_vector(e, vector, point);
        typed_call!(super::FAMILY,0x0062_bae0,angular_tree(e,node,vector,replace);inline);
    });
}

// Typed from 0062b930
pub fn linear_tree(e: &mut Engine, node: Ptr, vector: Ptr, replace: bool) {
    visit(e, node, vector, replace, Motion::Linear);
}

// Typed from 0062bae0
pub fn angular_tree(e: &mut Engine, node: Ptr, vector: Ptr, replace: bool) {
    visit(e, node, vector, replace, Motion::Angular);
}

fn visit(e: &mut Engine, node: Ptr, vector: Ptr, replace: bool, motion: Motion) {
    if node.is_null() {
        return;
    }
    let collision = typed_call!(
        dispatch::FAMILY,
        0x0043_b610,
        dispatch::scene::collision_object(e, node.cast())
    );
    if !collision.is_null() {
        let body = typed_call!(
            distant_terrain::FAMILY,
            0x006f_a820,
            distant_terrain::runs::held_at_10(e, collision)
        );
        if body != 0 {
            let frame_size = match motion {
                Motion::Linear => 32,
                Motion::Angular => 16,
            };
            e.with_stack(frame_size, |e, out| {
                apply(e, Ptr::new(body), out, vector, replace, motion)
            });
        }
    }
    let children = e.vcall(node.addr(), 12, &[]).u32();
    if children != 0 {
        let mut index = 0;
        while index
            < u32::from(typed_call!(
                dispatch::FAMILY,
                0x0043_b480,
                dispatch::scene::child_count(e, Ptr::new(children))
            ))
        {
            let child = typed_call!(
                dispatch::FAMILY,
                0x0043_b4a0,
                dispatch::scene::child(e, Ptr::new(children), index)
            );
            match motion {
                Motion::Linear => {
                    typed_call!(super::FAMILY,0x0062_b930,linear_tree(e,child,vector,replace);inline)
                }
                Motion::Angular => {
                    typed_call!(super::FAMILY,0x0062_bae0,angular_tree(e,child,vector,replace);inline)
                }
            }
            index += 1;
        }
    }
}

fn apply(e: &mut Engine, body: Ptr, out: Ptr, vector: Ptr, replace: bool, motion: Motion) {
    if matches!(motion, Motion::Linear) {
        let kind = typed_call!(
            forms::FAMILY,
            0x0051_7630,
            forms::operations::query_object_proxy(e, body)
        );
        let handle = out.byte_add(16);
        e.mem.set_u32(handle.addr(), kind);
        if !typed_call!(
            havok::FAMILY,
            0x00c8_cce0,
            havok::methods::bhkrigidbody_get_limit(e, handle)
        ) {
            return;
        }
    }
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, out));
    let mut xyz = [0; 3];
    for axis in [2, 1, 0] {
        let lane = typed_call!(
            dispatch::FAMILY,
            0x0056_0d30,
            dispatch::math::lane(e, vector, axis)
        );
        xyz[axis as usize] = x87_quiet_bits(e.mem.u32(lane.addr()));
    }
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004b_4d50,
        crate::scene::unplaced_a_004::store_four_floats_raw(
            e,
            crate::word_as(out),
            crate::word_as(xyz[0]),
            crate::word_as(xyz[1]),
            crate::word_as(xyz[2]),
            crate::word_as(0u32)
        )
    );
    if !replace {
        let current = match motion {
            Motion::Linear => typed_call!(
                collision::FAMILY,
                0x0056_0d80,
                collision::body::linear_velocity(e, body)
            ),
            Motion::Angular => typed_call!(
                dispatch::FAMILY,
                0x0056_0e10,
                dispatch::scene::body_vector(e, body)
            ),
        };
        typed_call!(
            cell_refs::FAMILY,
            0x0055_3f70,
            cell_refs::cell_state::add_vectors(e, out, current)
        );
    }
    match motion {
        Motion::Linear => typed_call!(
            havok::FAMILY,
            0x0056_1690,
            havok::keyframe::object_set_linear_velocity(e, body, out)
        ),
        Motion::Angular => typed_call!(
            havok::FAMILY,
            0x0056_17c0,
            havok::keyframe::object_set_angular_velocity(e, body, out)
        ),
    }
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0062_b8d0, change_linear(Ptr, Ptr, bool)),
        entry!(0x0062_b930, linear_tree(Ptr, Ptr, bool)),
        entry!(0x0062_ba80, change_angular(Ptr, Ptr, bool)),
        entry!(0x0062_bae0, angular_tree(Ptr, Ptr, bool)),
    ]
}
