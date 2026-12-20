use crate::havok::gsk_contacts::hkpgsk_callback::monitor_record;
use crate::havok::multi_shape::hkpmultirayconvexagent_ray_contacts::load_vec;
use crate::havok::multi_shape::hkpmultirayconvexagent_ray_contacts::store_transformed_ray;
use crate::havok::multi_shape::hkpmultirayconvexagent_request::closest_points;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

const LABEL_END: u32 = 0x010c_41f8;

type Vec4 = [f32; 4];

fn load_columns(e: &Engine, at: u32) -> [Vec4; 4] {
    [0, 0x10, 0x20, 0x30].map(|offset| load_vec(e, at + offset))
}

const LABEL_GET_PENETRATIONS: u32 = 0x010c_edb8;

// Typed from 00d37010
pub fn hkp_multi_ray_convex_agent_get_closest_points(
    e: &mut Engine,
    _this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    _unused_2: u32,
    collector: Ptr,
) {
    closest_points(e, body_a.addr(), body_b.addr(), collector.addr());
}

// Typed from 00d374f0
pub fn hkp_multi_ray_convex_agent_static_get_penetrations(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    _unused_2: u32,
    collector: Ptr,
) {
    let (a, b, c) = (body_a.addr(), body_b.addr(), collector.addr());
    monitor_record(e, LABEL_GET_PENETRATIONS);
    let shape_a = e.mem.u32(a);
    let shape_b = e.mem.u32(b);
    let transform_b = e.mem.u32(b + 8);
    let transform_a = e.mem.u32(a + 8);
    e.with_stack(0xe0, |e, frame| {
        let s = frame.addr();
        e.mem.set_u32(s + 0x1c, shape_b);
        typed_call!(
            FAMILY,
            0x00cb_22f0,
            crate::havok::maths::set_mul_inverse_mul(
                e,
                Ptr::new(s + 0x50),
                Ptr::new(transform_b),
                Ptr::new(transform_a)
            )
        );
        let mut remaining = e.mem.u32(shape_a + 0x14);
        let mut ray = e.mem.u32(shape_a + 0x10);
        e.mem.set_f32(s + 0xa0, 1.0);
        e.mem.set_u32(s + 0x40, 0);
        e.mem.set_u32(s + 0x44, 0);
        e.mem.set_u32(s + 0xa4, 0xffff_ffff);
        e.mem.set_u32(s + 0xd0, 0);
        e.mem.set_u32(s + 0xb0, 0xffff_ffff);
        while remaining != 0 {
            remaining -= 1;
            if e.mem.u8(c + 4) != 0 {
                break;
            }
            let columns = load_columns(e, s + 0x50);
            store_transformed_ray(e, ray, &columns, s + 0x20, s + 0x30);
            e.vcall(shape_b, 0x20, &args![s + 0x1b, s + 0x20, s + 0x90]);
            if e.mem.u8(s + 0x1b) != 0 {
                e.vcall(c, 4, &args![a, b]);
            }
            ray = ray.wrapping_add(0x20);
        }
    });
    monitor_record(e, LABEL_END);
}

// Typed from 00d377d0
pub fn the_registration_hands_over_two_records(e: &mut Engine, dispatcher: Ptr) {
    let records = [
        (
            [0x00d3_7780u32, 0x00d3_7860, 0x00d3_78a0, 0x00d3_ac80],
            [1u8, 1],
            (0x12u32, 0x18u32),
        ),
        (
            [0x00d3_7740, 0x00d3_74f0, 0x00d3_7280, 0x00da_f8e0],
            [0, 1],
            (0x18, 0x12),
        ),
    ];
    e.with_stack(0x14, |e, record| {
        let r = record.addr();
        for (functions, flags, (type_a, type_b)) in records {
            for (i, function) in functions.into_iter().enumerate() {
                e.mem.set_u32(
                    r + 4 * u32::try_from(i).expect("index fits in a game word"),
                    function,
                );
            }
            e.mem.set_u8(r + 0x10, flags[0]);
            e.mem.set_u8(r + 0x11, flags[1]);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cf_bbe0,
                crate::havok::collision_manifolds::register_collision_agents(
                    e,
                    crate::word_as(dispatcher),
                    crate::word_as(r),
                    crate::word_as(type_a),
                    crate::word_as(type_b)
                )
            );
        }
    });
}
