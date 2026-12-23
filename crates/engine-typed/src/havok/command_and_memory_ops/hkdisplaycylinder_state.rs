use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::x87_step;
type Vec4 = [f32; 4];

const AXIS: u32 = 0x00;

const FRAME_SIZE: u32 = 0x40;

const FULL_TURN: u32 = 0x0101_ff48;

const RING_ROTATION: u32 = 0x20;

const STEP_ROTATION: u32 = 0x10;

fn build_indices(e: &mut Engine, me: u32) {
    let segments = e.mem.i32(me + 0x88);
    let sides = e.mem.i32(me + 0x84);
    let stride = segments.wrapping_add(1);
    let total = stride.wrapping_mul(sides).wrapping_add(2);
    let mut first = 2i32;
    let mut third = 3i32;
    let mut fourth = segments.wrapping_add(4);
    let mut shared = segments.wrapping_add(3);
    if sides > 0 {
        let mut side = 0i32;
        loop {
            if segments > 0 {
                let mut along = 0i32;
                loop {
                    let index_array = e.mem.u32(me + 8).wrapping_add(0xc);
                    push_record(e, index_array, first, shared, third);
                    let index_array = e.mem.u32(me + 8).wrapping_add(0xc);
                    push_record(e, index_array, third, shared, fourth);
                    first = first.wrapping_add(1);
                    third = third.wrapping_add(1);
                    fourth = fourth.wrapping_add(1);
                    shared = shared.wrapping_add(1);
                    along = along.wrapping_add(1);
                    if along >= e.mem.i32(me + 0x88) {
                        break;
                    }
                }
            }
            first = first.wrapping_add(1);
            third = third.wrapping_add(1);
            fourth = fourth.wrapping_add(1);
            shared = shared.wrapping_add(1);
            if fourth >= total {
                shared = shared.wrapping_add(2i32.wrapping_sub(total));
                fourth = fourth.wrapping_add(2i32.wrapping_sub(total));
            }
            side = side.wrapping_add(1);
            if side >= e.mem.i32(me + 0x84) {
                break;
            }
        }
    }
    for cap in 0..2i32 {
        let mut base = if cap != 0 { e.mem.i32(me + 0x88) } else { 0 }.wrapping_add(2);
        if e.mem.i32(me + 0x84) > 0 {
            let mut side = 0i32;
            loop {
                let mut next = base.wrapping_add(stride);
                if next >= total {
                    next = next.wrapping_add(2i32.wrapping_sub(total));
                }
                let index_array = e.mem.u32(me + 8).wrapping_add(0xc);
                if cap != 0 {
                    push_record(e, index_array, cap, base, next);
                } else {
                    push_record(e, index_array, 0, next, base);
                }
                base = next;
                side = side.wrapping_add(1);
                if side >= e.mem.i32(me + 0x84) {
                    break;
                }
            }
        }
    }
}

fn build_vertices(e: &mut Engine, me: u32, frame: u32, step: Vec4, spoke: Vec4) {
    let block = allocate_geometry_block(e);
    e.mem.set_u32(me + 8, block);
    let slot = push_back_slot(e, block);
    copy_vec(e, me + 0x70, slot);
    let segments = e.mem.i32(me + 0x88);
    let end_b = load_vec(e, me + 0x70);
    let far_end = zip_with(step.map(|lane| (segments as f32) * lane), end_b, |a, b| {
        a + b
    });
    let block = e.mem.u32(me + 8);
    let slot = push_back_slot(e, block);
    store_vec(e, slot, far_end);
    if e.mem.i32(me + 0x84) > 0 {
        let mut ring = 0i32;
        loop {
            let rotation = load_vec(e, frame + RING_ROTATION);
            let rotated = rotate_by_quaternion(e, rotation, spoke);
            let end_b = load_vec(e, me + 0x70);
            let mut point = zip_with(rotated, end_b, |a, b| a + b);
            if e.mem.i32(me + 0x88) > 0 {
                let mut along = 0i32;
                loop {
                    let block = e.mem.u32(me + 8);
                    let slot = push_back_slot(e, block);
                    store_vec(e, slot, point);
                    along = along.wrapping_add(1);
                    let more = along < e.mem.i32(me + 0x88);
                    point = zip_with(point, step, |a, b| a + b);
                    if !more {
                        break;
                    }
                }
            }
            let block = e.mem.u32(me + 8);
            let slot = push_back_slot(e, block);
            store_vec(e, slot, point);
            copy_vec(e, frame + RING_ROTATION, frame + ROTATION_COPY);
            typed_call!(
                FAMILY,
                0x00c6_6320,
                crate::havok::maths::quaternion_set_mul(
                    e,
                    Ptr::new(frame + RING_ROTATION),
                    Ptr::new(frame + ROTATION_COPY),
                    Ptr::new(frame + STEP_ROTATION)
                )
            );
            ring = ring.wrapping_add(1);
            if ring >= e.mem.i32(me + 0x84) {
                break;
            }
        }
    }
}

fn reference_axis(e: &Engine, direction: Vec4) -> Vec4 {
    let half: f32 = e.global(HALF_F32);
    let address = if half.partial_cmp(&direction[0].abs()) != Some(std::cmp::Ordering::Less) {
        if half.partial_cmp(&direction[1].abs()) != Some(std::cmp::Ordering::Less) {
            UNIT_X
        } else {
            UNIT_Z
        }
    } else {
        UNIT_Y
    };
    load_vec(e, address)
}

const ROTATION_COPY: u32 = 0x30;

const UNIT_X: u32 = 0x010c_7180;

const UNIT_Y: u32 = 0x010c_7190;

const UNIT_Z: u32 = 0x010c_71a0;

fn push_record(e: &mut Engine, array: u32, a: i32, b: i32, c: i32) {
    let record = push_back_slot(e, array);
    e.mem.set_i32(record, a);
    e.mem.set_i32(record + 4, b);
    e.mem.set_i32(record + 8, c);
    e.mem.set_i32(record + 0xc, -1);
}

const HALF_F32: u32 = 0x0101_6248;

use crate::havok::command_and_memory_ops::hkdisplaycone_service::allocate_geometry_block;

use crate::havok::capsule_triangle_agent::copy_vec;

use crate::havok::ragdoll::inverse_length;

use crate::havok::command_and_memory_ops::hkdisplaycone_dispatch::normalised;

use crate::havok::maths::sum3;

pub(in crate::havok) fn push_back_slot(e: &mut Engine, array: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let size = e.mem.u32(array + 4);
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    let wanted = size.wrapping_add(1);
    if (capacity as i32) < (wanted as i32) {
        let doubled = capacity.wrapping_add(capacity);
        let new_capacity = (wanted as i32).max(doubled as i32) as u32;
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                new_capacity as i32,
                0x10u32 as i32
            )
        );
    }
    let counted = e.mem.u32(array + 4).wrapping_add(1);
    e.mem.set_u32(array + 4, counted);
    size.wrapping_mul(16).wrapping_add(e.mem.u32(array))
}

use crate::havok::command_and_memory_ops::hkdisplaycone_dispatch::rotate_by_quaternion;

use crate::havok::contacts::shufps;

// Typed from 00d58590
pub fn hk_display_cylinder_build_geometry(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    let end_a = load_vec(e, me + 0x60);
    let end_b = load_vec(e, me + 0x70);
    let segments = e.mem.i32(me + 0x88);
    let reciprocal = crate::native::to_float(1.0f64 / f64::from(segments));
    let step: Vec4 = zip_with(end_a, end_b, |a, b| a - b).map(|lane| reciprocal * lane);
    let direction = normalised(e, step);
    let seed = reference_axis(e, direction);
    let turned = zip_with(
        shufps(seed, seed, 0xd2),
        shufps(direction, direction, 0xc9),
        |a, b| a * b,
    );
    let crossed = zip_with(
        shufps(seed, seed, 0xc9),
        shufps(direction, direction, 0xd2),
        |a, b| a * b,
    );
    let perpendicular = zip_with(turned, crossed, |a, b| a - b);
    let factor = inverse_length(
        e,
        sum3(zip_with(perpendicular, perpendicular, |a, b| a * b)),
    );
    let radius = e.mem.f32(me + 0x80);
    let spoke: Vec4 = perpendicular.map(|lane| factor * lane * radius);
    let sides = e.mem.i32(me + 0x84);
    let full_turn: f64 = e.global(FULL_TURN);
    let step_angle = (x87_step(full_turn) / f64::from(sides)).single();
    e.with_stack(FRAME_SIZE, |e, frame| {
        let frame = frame.addr();
        store_vec(e, frame + AXIS, direction);
        typed_call!(
            FAMILY,
            0x00cb_2450,
            crate::havok::world::set_axis_angle(
                e,
                Ptr::new(frame + STEP_ROTATION),
                Ptr::new(frame + AXIS),
                step_angle
            )
        );
        typed_call!(
            FAMILY,
            0x00cb_2450,
            crate::havok::world::set_axis_angle(
                e,
                Ptr::new(frame + RING_ROTATION),
                Ptr::new(frame + AXIS),
                0.0f32
            )
        );
        build_vertices(e, me, frame, step, spoke);
        build_indices(e, me);
    });
}

use crate::havok::box_contacts::hkpballgun_geometry::store_vec;

use crate::havok::bv_tree_agent3::zip_with;

use crate::havok::box_contacts::hkpballgun_geometry::load_vec;
