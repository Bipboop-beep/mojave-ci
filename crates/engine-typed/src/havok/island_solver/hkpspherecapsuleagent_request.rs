use crate::havok::box_contacts::hkpballsocketchaindata_chain_jacobian::load_vec;
use crate::havok::box_contacts::hkpballsocketchaindata_chain_jacobian::store_vec;
use crate::havok::bv_tree_agent3::zip_with;
use crate::havok::caching_shape_phantom::profile_record;
use crate::havok::capsule_capsule_agent::transform_point;
use crate::havok::ragdoll::inverse_length;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const LABEL_END: u32 = 0x010c_41f8;

const LABEL_SPHERE_CAPSULE: u32 = 0x010c_f158;

fn mul(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}

pub(in crate::havok) fn store_ends(e: &mut Engine, at: u32, ends: [Vec4; 2]) {
    store_vec(e, at, ends[0]);
    store_vec(e, at + 0x10, ends[1]);
}

fn world_ends(e: &Engine, body: u32) -> [Vec4; 2] {
    let shape = e.mem.u32(body);
    let motion = e.mem.u32(body + 8);
    let rows = load_matrix(e, motion);
    [0x20, 0x30].map(|offset| transform_point(&rows, load_vec(e, shape + offset)))
}

fn load_matrix(e: &Engine, motion: u32) -> [Vec4; 4] {
    [0, 0x10, 0x20, 0x30].map(|offset| load_vec(e, motion + offset))
}

type Vec4 = [f32; 4];

fn sum3(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}

fn closest_points(e: &mut Engine, body_a: Ptr, body_b: Ptr, input: Ptr, collector: Ptr) {
    profile_record(e, LABEL_SPHERE_CAPSULE);
    if let Some(found) = contact(e, body_a.addr(), body_b.addr(), input.addr()) {
        e.with_stack(0x28, |e, point| {
            let point = point.addr();
            store_vec(e, point, found.position);
            store_vec(e, point + 0x10, found.normal);
            e.mem.set_u32(point + 0x20, body_a.addr());
            e.mem.set_u32(point + 0x24, body_b.addr());
            e.vcall(collector.addr(), 4, &args![point]);
        });
    }
    profile_record(e, LABEL_END);
}

pub(in crate::havok) fn contact(
    e: &mut Engine,
    body_a: u32,
    body_b: u32,
    input: u32,
) -> Option<Contact> {
    let shape_a = e.mem.u32(body_a);
    let centre_at = e.mem.u32(body_a + 8) + 0x30;
    let shape_b = e.mem.u32(body_b);
    let ends = world_ends(e, body_b);
    let closest = e.with_stack(0x30, |e, frame| {
        let frame = frame.addr();
        store_ends(e, frame, ends);
        typed_call!(
            FAMILY,
            0x00d2_30e0,
            crate::havok::vector_geometry::line_segment_closest_point(
                e,
                Ptr::new(centre_at),
                Ptr::new(frame),
                Ptr::new(frame + 0x10),
                Ptr::new(frame + 0x20)
            )
        );
        load_vec(e, frame + 0x20)
    });
    let radius_a = f64::from(e.mem.f32(shape_a + 0x10));
    let radius_b = e.mem.f32(shape_b + 0x10);
    let radius_sum = crate::native::to_float(radius_a + f64::from(radius_b));
    let centre = load_vec(e, centre_at);
    let difference = zip_with(centre, closest, |centre, closest| centre - closest);
    let reach = crate::native::to_float(f64::from(e.mem.f32(input + 8)) + f64::from(radius_sum));
    let distance_squared = sum3(mul(difference, difference));
    let reach_squared = crate::native::to_float(f64::from(reach) * f64::from(reach));
    if reach_squared <= distance_squared {
        return None;
    }
    let (normal, distance) = if distance_squared > 0.0 {
        let root =
            crate::native::to_float(engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_6040, crate::crt::math::ci_sqrt(e,f64::from(distance_squared)); registers f64::from(distance_squared)).f64());
        (difference, root)
    } else {
        (perpendicular(ends), 0.0)
    };
    let scale = inverse_length(e, sum3(mul(normal, normal)));
    let mut normal = mul([scale; 4], normal);
    let gap = crate::native::to_float(f64::from(radius_b) - f64::from(distance));
    let position = add_lanes(mul([gap; 4], normal), centre);
    normal[3] = crate::native::to_float(f64::from(distance) - f64::from(radius_sum));
    Some(Contact { position, normal })
}

pub(in crate::havok) struct Contact {
    pub(super) position: Vec4,
    pub(super) normal: Vec4,
}

pub(in crate::havok) fn perpendicular(ends: [Vec4; 2]) -> Vec4 {
    let direction = zip_with(ends[1], ends[0], |end, start| end - start);
    let magnitude = |lane: usize| x87_quiet(direction[lane]).abs();
    let (x, y, z) = (magnitude(0), magnitude(1), magnitude(2));
    let (other, kept, least) = if x > y { (0, 1, y) } else { (1, 0, x) };
    let smallest = if least > z { kept } else { 2 };
    let mut normal = [0.0f32; 4];
    normal[other] = x87_quiet(direction[smallest]);
    normal[smallest] = f32::from_bits(x87_quiet_bits(direction[other].to_bits()) ^ 0x8000_0000);
    normal
}

fn add_lanes(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x + y)
}

// Typed from 00d3e330
pub fn hkp_sphere_capsule_agent_static_get_penetrations(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    _unused_3: u32,
    collector: Ptr,
) {
    profile_record(e, LABEL_SPHERE_CAPSULE);
    let shape_a = e.mem.u32(body_a.addr());
    let centre_at = e.mem.u32(body_a.addr() + 8) + 0x30;
    let shape_b = e.mem.u32(body_b.addr());
    let ends = world_ends(e, body_b.addr());
    let closest = e.with_stack(0x30, |e, frame| {
        let frame = frame.addr();
        store_ends(e, frame, ends);
        typed_call!(
            FAMILY,
            0x00d2_30e0,
            crate::havok::vector_geometry::line_segment_closest_point(
                e,
                Ptr::new(centre_at),
                Ptr::new(frame),
                Ptr::new(frame + 0x10),
                Ptr::new(frame + 0x20)
            )
        );
        load_vec(e, frame + 0x20)
    });
    let radius_sum = crate::native::to_float(
        f64::from(e.mem.f32(shape_b + 0x10)) + f64::from(e.mem.f32(shape_a + 0x10)),
    );
    let centre = load_vec(e, centre_at);
    let difference = zip_with(centre, closest, |centre, closest| centre - closest);
    let distance_squared = sum3(mul(difference, difference));
    let reach_squared = crate::native::to_float(f64::from(radius_sum) * f64::from(radius_sum));
    if reach_squared > distance_squared {
        e.vcall(collector.addr(), 4, &args![body_a, body_b]);
    }
    profile_record(e, LABEL_END);
}

// Typed from 00d3e850
pub fn hkp_sphere_capsule_agent_get_closest_points(
    e: &mut Engine,
    _this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    collector: Ptr,
) {
    closest_points(e, body_a, body_b, input, collector);
}

// Typed from 00d3ebe0
pub fn check_closest_points(e: &mut Engine, body_a: Ptr, body_b: Ptr, input: Ptr, collector: Ptr) {
    closest_points(e, body_a, body_b, input, collector);
}

// Typed from 00d3f080
pub fn hkp_sphere_capsule_agent_process_collision(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: Ptr,
) {
    profile_record(e, LABEL_SPHERE_CAPSULE);
    let id_at = this.addr() + 0xc;
    let record = e.mem.u32(output.addr());
    match contact(e, body_a.addr(), body_b.addr(), input.addr()) {
        Some(found) => {
            store_vec(e, record, found.position);
            store_vec(e, record + 0x10, found.normal);
            if e.mem.u16(id_at) == 0xffff {
                let manager = e.mem.u32(this.addr() + 8);
                let id = e
                    .vcall(
                        manager,
                        0xc,
                        &args![body_a, body_b, input, output, 0u32, record],
                    )
                    .u16();
                e.mem.set_u16(id_at, id);
            }
            let id = e.mem.u16(id_at);
            if id != 0xffff {
                e.mem.set_u32(record + 0x20, u32::from(id));
                let free = e.mem.u32(output.addr());
                e.mem.set_u32(output.addr(), free.wrapping_add(0x30));
            }
        }
        None => {
            let id = e.mem.u16(id_at);
            if id != 0xffff {
                let manager = e.mem.u32(this.addr() + 8);
                let second = e.mem.u32(output.addr() + 4);
                e.vcall(manager, 0x14, &args![u32::from(id), second]);
                e.mem.set_u16(id_at, 0xffff);
            }
        }
    }
    profile_record(e, LABEL_END);
}
