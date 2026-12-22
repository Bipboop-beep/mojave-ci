//! Collision attachment and traversal of scene nodes.
use crate::native::to_float;
use crate::{dispatch, distant_terrain, scene};
use engine_core::{prelude::*, typed::leaf};

// Typed from 0062bc90
pub fn set_collision(e: &mut Engine, node: Ptr, collision: Ptr) {
    let slot = node.byte_add(0x1c);
    typed_call!(
        scene::FAMILY,
        0x0066_b0d0,
        scene::helpers::pointer_assign(e, slot, collision)
    );
    let stored = |e: &mut Engine| typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot));
    if stored(e) != 0 {
        let object = stored(e);
        if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, object)) != node.addr() {
            let target = stored(e);
            e.vcall(target, 0x8c, &args![node]);
        }
    }
}

fn visit_children(e: &mut Engine, node: Ptr, mut visit: impl FnMut(&mut Engine, Ptr)) {
    // The virtual result is a predicate. The array belongs to the original node.
    if e.vcall(node.addr(), 12, &[]).u32() == 0 {
        return;
    }
    let mut index = 0;
    while index
        < u32::from(typed_call!(
            dispatch::FAMILY,
            0x0043_b480,
            dispatch::scene::child_count(e, node.cast())
        ))
    {
        let child = typed_call!(
            dispatch::FAMILY,
            0x0043_b4a0,
            dispatch::scene::child(e, node.cast(), index)
        );
        visit(e, child);
        index += 1;
    }
}

// Typed from 0062bc10
pub fn remove_havok(e: &mut Engine, node: Ptr) {
    if node.is_null() {
        return;
    }
    if typed_call!(
        dispatch::FAMILY,
        0x0068_38b0,
        dispatch::scene::collision_word(e, node)
    ) != 0
    {
        typed_call!(super::FAMILY,0x0062_bc90,set_collision(e,node,Ptr::NULL);inline);
    }
    visit_children(e, node, |e, child| {
        typed_call!(super::FAMILY,0x0062_bc10,remove_havok(e,child);inline);
    });
}

fn add_count(e: &mut Engine, object: u32, slot: u32, counter: Ptr) {
    let count = e.vcall(object, slot, &[]).u32();
    let total = e.mem.u32(counter.addr()).wrapping_add(count);
    e.mem.set_u32(counter.addr(), total);
}

fn count_shape(e: &mut Engine, object: u32, first: Ptr, second: Ptr) {
    let kind = |e: &mut Engine| {
        typed_call!(
            dispatch::FAMILY,
            0x0043_b230,
            dispatch::scene::first_controller(e, Ptr::new(object))
        )
        .addr()
    };
    if kind(e) == 0x17 {
        add_count(e, object + 16, 4, second);
    } else if kind(e) == 6 {
        add_count(e, object, 0x2c, first);
    } else if kind(e) == 10 {
        let inner = typed_call!(super::FAMILY,0x0062_be70,super::shape::inner_shape(e,Ptr::new(object));inline);
        if inner != 0 {
            add_count(e, inner + 16, 4, second);
        }
    }
}

// Typed from 0062bd00
pub fn inspect_havok(e: &mut Engine, node: Ptr, first: Ptr, second: Ptr) {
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
            let holder = typed_call!(
                scene::FAMILY,
                0x004a_e6a0,
                scene::containers::proxy_list_count(e, Ptr::new(body))
            );
            if holder != 0 {
                let object = typed_call!(
                    dispatch::FAMILY,
                    0x0062_0b80,
                    dispatch::scene::word_8(e, holder)
                );
                if object != 0 {
                    count_shape(e, object, first, second);
                }
            }
        }
    }
    visit_children(e, node, |e, child| {
        typed_call!(super::FAMILY,0x0062_bd00,inspect_havok(e,child,first,second);inline);
    });
}

use crate::{cell_refs, draw_f, forms, havok, pathing};

fn copy_point(e: &mut Engine, out: u32, source: u32) {
    for offset in [0, 4, 8] {
        let bits = e.mem.u32(source + offset);
        e.mem.set_u32(out + offset, bits);
    }
}

fn weighted_corner(e: &mut Engine, low: u32, high: u32, out: u32, weights: [u32; 2]) {
    let scale = |e: &mut Engine, storage: u32, weight: u32, point: u32| {
        let factor = x87_quiet(e.global::<f32>(weight));
        typed_call!(
            pathing::FAMILY,
            0x004a_3760,
            pathing::point::scaled(e, Ptr::new(storage), factor, Ptr::new(point))
        )
    };
    let a = scale(e, out + 12, weights[0], low);
    let b = scale(e, out - 12, weights[1], high);
    typed_call!(
        pathing::FAMILY,
        0x0043_9e90,
        pathing::point::add(e, b, Ptr::new(out), a)
    );
}

fn sample_box(e: &mut Engine, top: u32, body: u32, point: u32) {
    let bounds = Ptr::new(top - 0x40);
    typed_call!(
        cell_refs::FAMILY,
        0x0043_7c10,
        cell_refs::methods::extradataobjects_construct_2(e, bounds)
    );
    typed_call!(
        havok::FAMILY,
        0x00c8_d390,
        havok::ragdoll_motion::get_aabb_local(e, Ptr::new(body), bounds)
    );
    let low = top - 0x4c;
    let high = top - 0x58;
    for (dest, source) in [(low, top - 0x40), (high, top - 0x30)] {
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, dest));
        typed_call!(
            cell_refs::FAMILY,
            0x0045_8620,
            cell_refs::tes_p2::fn_00458620(e, Ptr::new(dest), Ptr::new(source))
        );
    }
    const SMALL: u32 = 0x0104_e2b8;
    const LARGE: u32 = 0x0104_e2b4;
    let upper = top - 0x70;
    let lower = top - 0x94;
    weighted_corner(e, low, high, upper, [SMALL, LARGE]);
    weighted_corner(e, low, high, lower, [LARGE, SMALL]);
    let mut axes = [0; 3];
    for axis in [2, 1, 0] {
        let from = x87_quiet(e.mem.f32(lower + 4 * axis));
        let to = x87_quiet(e.mem.f32(upper + 4 * axis));
        let value = typed_call!(
            forms::FAMILY,
            0x0047_6b70,
            forms::operations::random_float(e, from, to)
        );
        axes[axis as usize] = x87_quiet_bits(value.to_bits());
    }
    let random = typed_call!(
        leaf::FAMILY,
        0x0041_6870,
        leaf::point3_new(e, top - 0xac, axes[0], axes[1], axes[2])
    );
    copy_point(e, point, random);
}

fn into_node_space(e: &mut Engine, top: u32, body: u32, node: Ptr, point: u32) {
    let transform = Ptr::new(top - 0xf0);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_ded0,
        crate::cell_refs::refr_updates::fn_0056ded0(e, crate::word_as(transform))
    );
    typed_call!(
        havok::FAMILY,
        0x00c8_d280,
        havok::inertia_vectors::bhk_rigid_body_get_transform(e, Ptr::new(body), transform)
    );
    let local = Ptr::new(top - 0x124);
    typed_call!(
        dispatch::FAMILY,
        0x0047_6a80,
        dispatch::math::transform_new(e, local)
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x0062_4ad0,
        crate::havok::unplaced_a_006::hk_to_ni_transform_copy(
            e,
            crate::word_as(local),
            crate::word_as(transform)
        )
    );
    e.mem.set_f32(top - 0xf4, 1.0);
    let inverse = Ptr::new(top - 0x158);
    typed_call!(
        dispatch::FAMILY,
        0x0047_6a80,
        dispatch::math::transform_new(e, inverse)
    );
    let world = typed_call!(
        forms::FAMILY,
        0x0046_1130,
        forms::unplaced_members::member_68(e, node.addr())
    );
    typed_call!(
        dispatch::FAMILY,
        0x004b_4880,
        dispatch::math::invert_non_uniform(e, Ptr::new(world), inverse)
    );
    let combined = typed_call!(dispatch::FAMILY,0x0062_c250,dispatch::math::compose(e,inverse,Ptr::new(top-0x198),local);inline);
    let moved = typed_call!(
        forms::FAMILY,
        0x0052_4c40,
        forms::file_records::tesobjectweap_query_matrix_multiply_vector(
            e,
            combined.cast(),
            Ptr::new(top - 0x164),
            point
        )
    );
    copy_point(e, point, moved.addr());
}

// Typed from 0062bfb0
pub fn local_point(e: &mut Engine, out: Ptr, node: Ptr) -> Ptr {
    e.with_stack(0x1a0, |e, frame| {
        let top = frame.addr() + 0x1a0;
        let point = top - 16;
        copy_point(e, point, 0x011f_426c);
        let collision = typed_call!(
            forms::FAMILY,
            0x004b_5260,
            forms::impact_records::find_first_collision_object(e, node)
        );
        if collision != 0 {
            let body = typed_call!(
                distant_terrain::FAMILY,
                0x006f_a820,
                distant_terrain::runs::held_at_10(e, Ptr::new(collision))
            );
            if body != 0 {
                sample_box(e, top, body, point);
                if typed_call!(
                    draw_f::FAMILY,
                    0x0043_b300,
                    draw_f::helpers::is_kind_of(e, 0x0126_83c8, Ptr::new(body))
                ) || typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, collision))
                    != node.addr()
                {
                    into_node_space(e, top, body, node, point);
                }
            }
        }
        copy_point(e, out.addr(), point);
    });
    out
}

fn explosion_scale(e: &mut Engine, body: Ptr, source: Ptr, temp: Ptr) -> f32 {
    let record = typed_call!(
        dispatch::FAMILY,
        0x0043_b4f0,
        dispatch::scene::loaded_3d(e, body, temp)
    );
    let index = typed_call!(
        havok::FAMILY,
        0x0062_40b0,
        havok::collision_listener::filter_kind(e, record)
    );
    let base = x87_quiet(
        e.mem
            .f32(0x0119_acc8u32.wrapping_add(index.wrapping_mul(4))),
    );
    if !source.is_null() {
        let kind = e.mem.u32(source.addr() + 16);
        if matches!(
            (kind, index),
            (1 | 2, 1) | (3 | 4, 5..=7) | (5 | 6, 11..=13) | (7..=9, 8..=10) | (10..=12, 14..=16)
        ) {
            return x87_quiet(e.global::<f32>(0x0101_6088));
        }
    }
    base
}

fn apply_explosion(e: &mut Engine, body: Ptr, origin: Ptr, force: f32, source: Ptr) {
    e.with_stack(0x60, |e, frame| {
        let velocity = frame.byte_add(0x30);
        let impulse = frame.byte_add(0x10);
        let factor = explosion_scale(e, body, source, frame.byte_add(0x50));
        let scaled = to_float(f64::from(force) * f64::from(factor));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, velocity));
        e.vcall(body.addr(), 0xf0, &args![velocity]);
        typed_call!(
            crate::ai::FAMILY,
            0x0096_1190,
            crate::ai::process_actions::playercharacter_initialize_count(e, velocity, origin)
        );
        typed_call!(
            super::FAMILY,
            0x0062_aea0,
            super::vector::normalize(e, velocity)
        );
        let rigid = Ptr::new(typed_call!(
            dispatch::FAMILY,
            0x0062_0b80,
            dispatch::scene::word_8(e, body.addr())
        ));
        typed_call!(
            crate::scripts::FAMILY,
            0x005d_bf20,
            crate::scripts::command_queries::axis_vector(e, impulse, x87_quiet(scaled))
        );
        typed_call!(
            havok::FAMILY,
            0x0062_7920,
            havok::area_bound::scale_by(e, velocity, impulse)
        );
        let current = typed_call!(
            crate::collision::FAMILY,
            0x0056_0dc0,
            crate::collision::body::linear_velocity_of(e, rigid)
        );
        typed_call!(
            cell_refs::FAMILY,
            0x0055_3f70,
            cell_refs::cell_state::add_vectors(e, velocity, current)
        );
        typed_call!(
            havok::FAMILY,
            0x0056_16d0,
            havok::keyframe::rigid_set_linear_velocity(e, rigid, velocity)
        );
    });
}

// Typed from 0062b660
pub fn explosion(e: &mut Engine, node: Ptr, origin: Ptr, force: f32, source: Ptr) {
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
            apply_explosion(e, Ptr::new(body), origin, force, source);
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
            typed_call!(super::FAMILY,0x0062_b660,explosion(e,child,origin,x87_quiet(force),source);inline);
            index += 1;
        }
    }
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0062_b660, explosion(Ptr, Ptr, f32, Ptr)),
        entry!(0x0062_bfb0,local_point(Ptr,Ptr)->Ptr),
        entry!(0x0062_bc10, remove_havok(Ptr)),
        entry!(0x0062_bc90, set_collision(Ptr, Ptr)),
        entry!(0x0062_bd00, inspect_havok(Ptr, Ptr, Ptr)),
    ]
}
