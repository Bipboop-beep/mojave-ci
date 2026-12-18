use crate::havok::multi_shape::hkpmultispheretriangleagent_ray_contacts::closest_point;
use crate::havok::multi_shape::hkpmultispheretriangleagent_ray_contacts::rounded_sum as x87_sum;
use crate::havok::multi_shape::hkpmultispheretriangleagent_ray_contacts::transform_into;
use engine_core::prelude::*;
const IDS: u32 = 0x1c;

const IDS_COUNT: u32 = 8;

const MANAGER: u32 = 0x08;

const MANAGER_REMOVE_POINT: u32 = 0x14;

const NO_ID: u16 = 0xffff;

const CACHE: u32 = 0x0c;

const FRAME_SIZE: u32 = 0x1c0;

fn find_penetration(
    e: &mut Engine,
    frame: u32,
    cache: u32,
    bodies: (u32, u32),
    collector: u32,
    count: i32,
) {
    let multi = e.mem.u32(bodies.0);
    let triangle = e.mem.u32(bodies.1);
    for index in 0..count.max(0) as u32 {
        let sum = x87_sum(
            e.mem.f32(triangle + TRIANGLE_RADIUS),
            e.mem.f32(multi + SPHERE_RADIUS + 16 * index),
        );
        let distance = closest_point(e, frame, index, cache);
        if distance < sum {
            e.vcall(collector, COLLECTOR_SLOT, &args![bodies.0, bodies.1]);
            return;
        }
    }
}

const COLLECTOR_SLOT: u32 = 0x04;

const SPHERE_RADIUS: u32 = 0x2c;

const TRIANGLE_RADIUS: u32 = 0x10;

const TRIANGLE_VERTICES: u32 = 0x20;

const FRAME_CACHE: u32 = 0x190;

// Typed from 00d37e10
pub fn hkp_multi_sphere_triangle_agent_cleanup(e: &mut Engine, this: Ptr, owner: u32) {
    let me = this.addr();
    for slot in 0..IDS_COUNT {
        let id = e.mem.u16(me + IDS + 2 * slot);
        if id != NO_ID {
            let manager = e.mem.u32(me + MANAGER);
            e.vcall(manager, MANAGER_REMOVE_POINT, &args![u32::from(id), owner]);
        }
    }
    if me != 0 {
        e.vcall(me, 0, &args![1u32]);
    }
}

// Typed from 00d37ed0
pub fn hkp_multi_sphere_triangle_agent_get_penetrations(
    e: &mut Engine,
    this: Ptr,
    body_a: u32,
    body_b: u32,
    _input: u32,
    collector: u32,
) {
    let cache = this.addr() + CACHE;
    e.with_stack(FRAME_SIZE, |e, frame| {
        let frame = frame.addr();
        let count = transform_into(e, frame, body_a, body_b);
        find_penetration(e, frame, cache, (body_a, body_b), collector, count);
    });
}

// Typed from 00d38130
pub fn static_get_penetrations_builds_its_own_cache(
    e: &mut Engine,
    body_a: u32,
    body_b: u32,
    _input: u32,
    collector: u32,
) {
    e.with_stack(FRAME_SIZE, |e, frame| {
        let frame = frame.addr();
        let count = transform_into(e, frame, body_a, body_b);
        let triangle = e.mem.u32(body_b);
        let cache = frame + FRAME_CACHE;
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_7160, crate::havok::runtime_helpers::support_90_right_angle_triangle_factors_contact::right_angle_triangle_factors(e,crate::word_as(triangle + TRIANGLE_VERTICES),crate::word_as(cache)));
        find_penetration(e, frame, cache, (body_a, body_b), collector, count);
    });
}
