use super::hkpheightfieldagent_agent::rotate;
use super::hkpheightfieldagent_agent::sphere_buffer_size;
use super::hkpheightfieldagent_agent::transform_spheres;
use crate::havok::box_contacts::hkpballsocketchaindata_chain_jacobian::load_vec;
use crate::havok::box_contacts::hkpballsocketchaindata_chain_jacobian::store_vec;
use crate::havok::bv_tree_agent3::zip_with;
use crate::havok::caching_shape_phantom::profile_record;
use crate::havok::capsule_capsule_agent::transform_point;
use crate::havok::collision_builders::hkpbvagent_agent::profile_start_record;
use crate::havok::collision_utilities::hkpcollectioncollectionagent3_collection_pairs::reset_stack_top as stack_reset;
use crate::havok::collision_utilities::hkpcollectioncollectionagent3_collection_pairs::take_from_stack as stack_take;
use crate::havok::contacts::shufps;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const LABEL_COLLIDE: u32 = 0x010c_d514;

const LABEL_EXAMINE: u32 = 0x010c_ea1c;

const LABEL_GET_SPHERES: u32 = 0x010c_ea28;

const LABEL_HEIGHT_FIELD: u32 = 0x010c_ea38;

const LABEL_END: u32 = 0x0107_6f38;

fn load_matrix(e: &Engine, motion: u32) -> [Vec4; 4] {
    [0, 0x10, 0x20, 0x30].map(|offset| load_vec(e, motion + offset))
}

type Vec4 = [f32; 4];

const LABEL_CLOSEST_COLLIDE: u32 = 0x010c_ea54;

const LABEL_CLOSEST_EXAMINE: u32 = 0x010c_ea48;

const LABEL_CLOSEST_GET_SPHERES: u32 = 0x010c_ea6c;

const LABEL_CLOSEST_START: u32 = 0x010c_ea7c;

const LABEL_CLOSEST_TRANSFORM: u32 = 0x010c_ea60;

fn add_lanes(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x + y)
}

fn mul(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}

fn splat(v: Vec4, lane: u8) -> Vec4 {
    shufps(v, v, 0x55 * lane)
}

const LABEL_CAST_CLOSEST_POINTS: u32 = 0x010c_ea94;

const LABEL_CAST_SPHERES: u32 = 0x010c_ea84;

const RAY_COLLECTOR_VTABLE: u32 = 0x010c_ea14;

pub(in crate::havok) fn rows_times(v: Vec4, r0: Vec4, r1: Vec4, r2: Vec4) -> Vec4 {
    let low = unpcklps(r0, r1);
    let high = unpckhps(r0, r1);
    let column_x = movlhps(low, r2);
    let column_y = shufps(movhlps(column_x, low), r2, 0xd4);
    let column_z = shufps(high, r2, 0xe4);
    let part_y = mul(splat(v, 1), column_y);
    let part_x = mul(splat(v, 0), column_x);
    let part_z = mul(column_z, splat(v, 2));
    add_lanes(add_lanes(part_y, part_x), part_z)
}

fn movhlps(a: Vec4, b: Vec4) -> Vec4 {
    [b[2], b[3], a[2], a[3]]
}

fn movlhps(a: Vec4, b: Vec4) -> Vec4 {
    [a[0], a[1], b[0], b[1]]
}

fn unpckhps(a: Vec4, b: Vec4) -> Vec4 {
    [a[2], b[2], a[3], b[3]]
}

fn unpcklps(a: Vec4, b: Vec4) -> Vec4 {
    [a[0], b[0], a[1], b[1]]
}

const AGENT_VTABLE: u32 = 0x010c_eaa8;

// Typed from 00d317d0
pub fn hkp_height_field_agent_static_get_penetrations(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    collector: Ptr,
) {
    profile_start_record(e, LABEL_HEIGHT_FIELD, LABEL_GET_SPHERES);
    let shape_a = e.mem.u32(body_a.addr());
    let shape_b = e.mem.u32(body_b.addr());
    let motion_a = e.mem.u32(body_a.addr() + 8);
    let motion_b = e.mem.u32(body_b.addr() + 8);
    let (count, size, top) = e.with_stack(0x40, |e, matrix| {
        let matrix = matrix.addr();
        typed_call!(
            FAMILY,
            0x00cb_22f0,
            crate::havok::maths::set_mul_inverse_mul(
                e,
                Ptr::new(matrix),
                Ptr::new(motion_b),
                Ptr::new(motion_a)
            )
        );
        let count = e.vcall(shape_a, 0x2c, &args![]).u32() as i32;
        let size = sphere_buffer_size(count);
        let top = stack_take(e, size);
        let spheres = e.vcall(shape_a, 0x30, &args![top]).u32();
        let rows = load_matrix(e, matrix);
        transform_spheres(e, &rows, spheres, top, count);
        (count, size, top)
    });
    profile_record(e, LABEL_COLLIDE);
    let results = stack_take(e, size);
    let tolerance = x87_quiet_bits(e.mem.u32(input.addr() + 8));
    e.with_stack(0xc, |e, request| {
        let request = request.addr();
        e.mem.set_u32(request, top);
        e.mem.set_u32(request + 4, count as u32);
        e.mem.set_u32(request + 8, tolerance);
        e.vcall(shape_b, 0x2c, &args![request, results]);
    });
    profile_record(e, LABEL_EXAMINE);
    let mut remaining = count.wrapping_sub(1);
    if remaining >= 0 {
        let mut distance_at = results.wrapping_add(0xc);
        loop {
            // `FLDZ; FCOM`: below zero only when ordered.
            if e.mem.f32(distance_at) < 0.0 {
                e.vcall(collector.addr(), 4, &args![body_a, body_b]);
                break;
            }
            distance_at = distance_at.wrapping_add(0x10);
            remaining = remaining.wrapping_sub(1);
            if remaining < 0 {
                break;
            }
        }
    }
    stack_reset(e, results);
    stack_reset(e, top);
    profile_record(e, LABEL_END);
}

// Typed from 00d319e0
pub fn hkp_height_field_agent_static_get_closest_points(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    collector: Ptr,
) {
    profile_start_record(e, LABEL_HEIGHT_FIELD, LABEL_CLOSEST_START);
    let shape_a = e.mem.u32(body_a.addr());
    let shape_b = e.mem.u32(body_b.addr());
    let motion_a = e.mem.u32(body_a.addr() + 8);
    let motion_b = e.mem.u32(body_b.addr() + 8);
    let (count, size, top) = e.with_stack(0x40, |e, matrix| {
        let matrix = matrix.addr();
        typed_call!(
            FAMILY,
            0x00cb_22f0,
            crate::havok::maths::set_mul_inverse_mul(
                e,
                Ptr::new(matrix),
                Ptr::new(motion_b),
                Ptr::new(motion_a)
            )
        );
        let count = e.vcall(shape_a, 0x2c, &args![]).u32() as i32;
        let size = sphere_buffer_size(count);
        let top = stack_take(e, size);
        profile_record(e, LABEL_CLOSEST_GET_SPHERES);
        let spheres = e.vcall(shape_a, 0x30, &args![top]).u32();
        profile_record(e, LABEL_CLOSEST_TRANSFORM);
        let rows = load_matrix(e, matrix);
        transform_spheres(e, &rows, spheres, top, count);
        (count, size, top)
    });
    profile_record(e, LABEL_CLOSEST_COLLIDE);
    let results = stack_take(e, size);
    let tolerance_bits = x87_quiet_bits(e.mem.u32(input.addr() + 8));
    e.with_stack(0xc, |e, request| {
        let request = request.addr();
        e.mem.set_u32(request, top);
        e.mem.set_u32(request + 4, count as u32);
        e.mem.set_u32(request + 8, tolerance_bits);
        e.vcall(shape_b, 0x2c, &args![request, results]);
    });
    profile_record(e, LABEL_CLOSEST_EXAMINE);
    let tolerance = f32::from_bits(x87_quiet_bits(e.mem.u32(input.addr() + 8)));
    let mut remaining = count.wrapping_sub(1);
    if remaining >= 0 {
        e.with_stack(0x28, |e, contact| {
            let contact = contact.addr();
            let mut at = results;
            let offset = top.wrapping_sub(results);
            loop {
                let distance_bits = e.mem.u32(at.wrapping_add(0xc));
                let distance = f32::from_bits(distance_bits);
                // `FCOMPP; TEST AH,1`: skipped when the tolerance is below the distance or
                // either is a NaN.
                if distance <= tolerance {
                    let direction = load_vec(e, at);
                    let centre = load_vec(e, at.wrapping_add(offset));
                    let radius_bits = e.mem.u32(at.wrapping_add(offset).wrapping_add(0xc));
                    let reach = f32::from_bits(x87_store32(x87_sub(
                        -x87_load32(radius_bits),
                        x87_m32(distance_bits),
                    )));
                    let rows = load_matrix(e, motion_b);
                    let moved = add_lanes(mul([reach; 4], direction), centre);
                    e.mem.set_u32(contact + 0x24, body_b.addr());
                    e.mem.set_u32(contact + 0x20, body_a.addr());
                    store_vec(e, contact, transform_point(&rows, moved));
                    store_vec(e, contact + 0x10, rotate(&rows, direction));
                    let lane = x87_quiet_bits(distance_bits);
                    e.mem.set_u32(contact + 0x1c, lane);
                    e.vcall(collector.addr(), 4, &args![contact]);
                }
                at = at.wrapping_add(0x10);
                remaining = remaining.wrapping_sub(1);
                if remaining < 0 {
                    break;
                }
            }
        });
    }
    stack_reset(e, results);
    stack_reset(e, top);
    profile_record(e, LABEL_END);
}

// Typed from 00d31d30
pub fn hkp_height_field_agent_static_linear_cast(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    cast_collector: u32,
    start_collector: u32,
) {
    profile_start_record(e, LABEL_HEIGHT_FIELD, LABEL_CAST_CLOSEST_POINTS);
    if start_collector != 0 {
        typed_call!(FAMILY,0x00d3_19e0, crate::havok::gsk_contacts::hkpheightfieldagent_conversion::hkp_height_field_agent_static_get_closest_points(e, body_a, body_b, input, Ptr::new(start_collector)));
    }
    profile_record(e, LABEL_GET_SPHERES);
    let motion_a = e.mem.u32(body_a.addr() + 8);
    let motion_b = e.mem.u32(body_b.addr() + 8);
    let shape_b = e.mem.u32(body_b.addr());
    let shape_a = e.mem.u32(body_a.addr());
    // The frame: the transform (0x40 bytes), the path vector moved into B's space, the
    // ray-forwarding collector (0x48) and the ray input (0x38).
    e.with_stack(0xe0, |e, frame| {
        let frame = frame.addr();
        let (path_at, collector, ray) = (frame + 0x40, frame + 0x50, frame + 0xa0);
        typed_call!(
            FAMILY,
            0x00cb_22f0,
            crate::havok::maths::set_mul_inverse_mul(
                e,
                Ptr::new(frame),
                Ptr::new(motion_b),
                Ptr::new(motion_a)
            )
        );
        let count = e.vcall(shape_a, 0x2c, &args![]).u32() as i32;
        let size = sphere_buffer_size(count);
        let top = stack_take(e, size);
        let rows_b = [0, 0x10, 0x20].map(|offset| load_vec(e, motion_b + offset));
        let path = load_vec(e, input.addr() + 0x50);
        let moved_path = rows_times(path, rows_b[0], rows_b[1], rows_b[2]);
        store_vec(e, path_at, moved_path);
        let spheres = e.vcall(shape_a, 0x30, &args![top]).u32();
        profile_record(e, LABEL_CAST_SPHERES);
        let float_at_60 = x87_quiet_bits(e.mem.u32(input.addr() + 0x60));
        e.mem.set_u32(ray + 0x34, float_at_60);
        e.mem.set_u32(collector + 4, 1.0f32.to_bits());
        for lane in 0..4 {
            let word = e.mem.u32(input.addr() + 0x50 + 4 * lane);
            e.mem.set_u32(collector + 0x30 + 4 * lane, word);
        }
        e.mem.set_u32(ray + 0x20, 0);
        e.mem.set_u32(ray + 0x24, 0);
        e.mem.set_u32(collector, RAY_COLLECTOR_VTABLE);
        e.mem.set_u32(collector + 0x40, body_a.addr());
        e.mem.set_u32(collector + 0x44, cast_collector);
        if count > 0 {
            let mut sphere_at = spheres;
            let mut remaining = count;
            loop {
                let sphere = load_vec(e, sphere_at);
                let rows = load_matrix(e, frame);
                let radius = x87_quiet_bits(sphere[3].to_bits());
                e.mem.set_u32(ray + 0x30, radius);
                let by_x = mul(splat(sphere, 0), rows[0]);
                let by_y = mul(splat(sphere, 1), rows[1]);
                let by_z = mul(splat(sphere, 2), rows[2]);
                let moved = add_lanes(add_lanes(by_x, by_y), add_lanes(by_z, rows[3]));
                store_vec(e, ray, moved);
                store_vec(e, ray + 0x10, add_lanes(moved, load_vec(e, path_at)));
                let rows_a = load_matrix(e, motion_a);
                e.mem.set_u32(collector + 0x20, radius);
                store_vec(e, collector + 0x10, transform_point(&rows_a, sphere));
                e.vcall(shape_b, 0x30, &args![ray, body_b, collector]);
                sphere_at = sphere_at.wrapping_add(0x10);
                remaining = remaining.wrapping_sub(1);
                if remaining == 0 {
                    break;
                }
            }
        }
        stack_reset(e, top);
    });
    profile_record(e, LABEL_END);
}

// Typed from 00d32060
pub fn constructor_sizes_the_id_array_for_the_spheres(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    contact_manager: u32,
) -> Ptr {
    let this_at = this.addr();
    let ids = this_at + 0xc;
    e.mem.set_u16(this_at + 6, 1);
    e.mem.set_u32(this_at + 8, contact_manager);
    e.mem.set_u32(this_at, AGENT_VTABLE);
    e.mem.set_u32(ids, 0);
    e.mem.set_u32(ids + 4, 0);
    e.mem.set_u32(ids + 8, 0x8000_0000);
    if contact_manager != 0 {
        let shape = e.mem.u32(body_a.addr());
        let count = e.vcall(shape, 0x2c, &args![]).u32() as i32;
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let capacity = (e.mem.u32(ids + 8) & 0x3fff_ffff) as i32;
        if capacity < count {
            let doubled = capacity.wrapping_add(capacity);
            let wanted = if count < doubled { doubled } else { count };
            typed_call!(
                FAMILY,
                0x00c9_08c0,
                crate::havok::world::reserve(
                    e,
                    Ptr::new(allocator),
                    Ptr::new(ids),
                    wanted,
                    2u32 as i32
                )
            );
        }
        let size = e.mem.i32(ids + 4);
        let data = e.mem.u32(ids);
        let missing = count.wrapping_sub(size);
        if missing > 0 {
            let first = data.wrapping_add((size as u32).wrapping_mul(2));
            for index in 0..missing as u32 {
                e.mem.set_u16(first.wrapping_add(index * 2), 0xffff);
            }
        }
        e.mem.set_u32(ids + 4, count as u32);
    }
    this
}
