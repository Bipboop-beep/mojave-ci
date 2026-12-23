use crate::havok::box_contacts::hkpballsocketchaindata_chain_jacobian::load_vec;
use crate::havok::box_contacts::hkpballsocketchaindata_chain_jacobian::store_vec;
use crate::havok::caching_shape_phantom::profile_record;
use crate::havok::multi_shape::hkpmultispheretriangleagent_ray_contacts::closest_point;
use crate::havok::multi_shape::hkpmultispheretriangleagent_ray_contacts::rounded_difference as x87_difference;
use crate::havok::multi_shape::hkpmultispheretriangleagent_ray_contacts::rounded_sum as x87_sum;
use crate::havok::multi_shape::hkpmultispheretriangleagent_ray_contacts::transform_into;
use crate::havok::multi_shape::hkpmultispheretriangleagent_ray_contacts::write_record;
use engine_core::prelude::*;
const CACHE: u32 = 0x0c;

const CLOSEST_POINTS_LABEL: u32 = 0x010c_eed4;

const FRAME_SIZE: u32 = 0x1c0;

fn report_closest_points(
    e: &mut Engine,
    frame: u32,
    cache: u32,
    bodies: (u32, u32),
    input: u32,
    collector: u32,
    count: i32,
) {
    let multi = e.mem.u32(bodies.0);
    let triangle = e.mem.u32(bodies.1);

    let record = frame + FRAME_RECORD;
    e.mem.set_u32(record + RECORD_BODY_A, bodies.0);
    e.mem.set_u32(record + RECORD_BODY_B, bodies.1);
    for index in 0..count.max(0) as u32 {
        let sum = x87_sum(
            e.mem.f32(triangle + TRIANGLE_RADIUS),
            e.mem.f32(multi + SPHERE_RADIUS + 16 * index),
        );
        let distance = closest_point(e, frame, index, cache);
        let threshold = x87_sum(e.mem.f32(input + 8), sum);
        if distance < threshold {
            let scale = x87_difference(e.mem.f32(triangle + TRIANGLE_RADIUS), distance);
            write_record(
                e,
                frame,
                index,
                record,
                scale,
                x87_difference(distance, sum),
            );
            e.vcall(collector, COLLECTOR_SLOT, &args![record]);
        }
    }
}

const COLLECTOR_SLOT: u32 = 0x04;

const FRAME_RECORD: u32 = 0x160;

const RECORD_BODY_A: u32 = 0x20;

const RECORD_BODY_B: u32 = 0x24;

const SPHERE_RADIUS: u32 = 0x2c;

const TRIANGLE_RADIUS: u32 = 0x10;

const TRIANGLE_VERTICES: u32 = 0x20;

const PROFILE_END: u32 = 0x010c_41f8;

const FRAME_CACHE: u32 = 0x190;

fn flip_contacts(e: &mut Engine, result: u32, first_point: u32, saved: f32) {
    let mut point = first_point;
    while point < e.mem.u32(result) {
        let normal = load_vec(e, point + 0x10);
        let position = load_vec(e, point);
        let scale = normal[3];
        store_vec(
            e,
            point,
            std::array::from_fn(|lane| scale * normal[lane] + position[lane]),
        );
        for lane in 0..4 {
            let bits = e.mem.u32(point + 0x10 + 4 * lane);
            let mask = e.mem.u32(SIGN_MASK + 4 * lane);
            e.mem.set_u32(point + 0x10 + 4 * lane, bits ^ mask);
        }
        point += 0x30;
    }
    if e.mem.f32(result + 0x3030) != saved {
        for lane in 0..4 {
            let bits = e.mem.u32(result + 0x3020 + 4 * lane);
            let mask = e.mem.u32(SIGN_MASK + 4 * lane);
            e.mem.set_u32(result + 0x3020 + 4 * lane, bits ^ mask);
        }
        let third = e.mem.u8(result + 0x304a);
        let rotated = (third >> 4) | ((third & 0xf) << 4);
        let second = e.mem.u8(result + 0x3049);
        e.mem.set_u8(result + 0x304a, rotated);
        let first = e.mem.u8(result + 0x3048);
        e.mem.set_u8(result + 0x3049, first);
        e.mem.set_u8(result + 0x3048, second);
        let head = e.mem.u16(result + 0x3040);
        let other = u32::from(second)
            .wrapping_add(u32::from(first))
            .wrapping_sub(1);
        let other_at = (result + 0x3040).wrapping_add(other.wrapping_mul(2));
        let moved = e.mem.u16(other_at);
        e.mem.set_u16(result + 0x3040, moved);
        e.mem.set_u16(other_at, head);
        if e.mem.u8(result + 0x3048) & e.mem.u8(result + 0x3049) == 2 {
            let low = e.mem.u16(result + 0x3042);
            let high = e.mem.u16(result + 0x3044);
            e.mem.set_u16(result + 0x3042, high);
            e.mem.set_u16(result + 0x3044, low);
        }
    }
}

const SIGN_MASK: u32 = 0x010c_4c00;

// Typed from 00d38390
pub fn hkp_multi_sphere_triangle_agent_get_closest_points(
    e: &mut Engine,
    this: Ptr,
    body_a: u32,
    body_b: u32,
    input: u32,
    collector: u32,
) {
    profile_record(e, CLOSEST_POINTS_LABEL);
    let cache = this.addr() + CACHE;
    e.with_stack(FRAME_SIZE, |e, frame| {
        let frame = frame.addr();
        let count = transform_into(e, frame, body_a, body_b);
        report_closest_points(e, frame, cache, (body_a, body_b), input, collector, count);
    });
    profile_record(e, PROFILE_END);
}

// Typed from 00d386c0
pub fn static_get_closest_points_does_the_same_with_its_own_cache(
    e: &mut Engine,
    body_a: u32,
    body_b: u32,
    input: u32,
    collector: u32,
) {
    profile_record(e, CLOSEST_POINTS_LABEL);
    e.with_stack(FRAME_SIZE, |e, frame| {
        let frame = frame.addr();
        let count = transform_into(e, frame, body_a, body_b);
        let triangle = e.mem.u32(body_b);
        let cache = frame + FRAME_CACHE;
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_7160, crate::havok::runtime_helpers::support_90_right_angle_triangle_factors_contact::right_angle_triangle_factors(e,crate::word_as(Ptr::<()>::new(triangle + TRIANGLE_VERTICES)),crate::word_as(Ptr::<()>::new(cache))));
        report_closest_points(e, frame, cache, (body_a, body_b), input, collector, count);
    });
    profile_record(e, PROFILE_END);
}

// Typed from 00d38f10
pub fn hkp_symmetric_agent_linear_cast_multi_sphere_triangle_process_collision(
    e: &mut Engine,
    this: Ptr,
    body_a: u32,
    body_b: u32,
    input: u32,
    result: u32,
) {
    let saved = e.mem.f32(result + 0x3030);
    let first_point = e.mem.u32(result);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d3_8b00, crate::havok::multi_shape::hkpmultispheretriangleagent_ray_contacts::hkp_multi_sphere_triangle_agent_process_collision(e,crate::word_as(this),crate::word_as(body_b),crate::word_as(body_a),crate::word_as(input),crate::word_as(result)));
    flip_contacts(e, result, first_point, saved);
}
