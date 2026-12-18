use super::hkpsphereboxagent_dispatch::profile_record;
use engine_core::prelude::*;
fn add(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x + y)
}

const LABEL_SPHERE_SPHERE: u32 = 0x010c_f1a4;

const LABEL_END: u32 = 0x010c_41f8;

const COINCIDENT_NORMAL: u32 = 0x0126_8370;

struct Spheres {
    /// The sphere radius of A and B (the `float`s at `shape + 0x10`, taken through the x87).
    radius_a: f32,
    radius_b: f32,
    /// The centre of A minus the centre of B, and the centre of B.
    difference: Vec4,
    centre_b: Vec4,
}

fn spheres(e: &Engine, body_a: u32, body_b: u32) -> Spheres {
    let radius_a = x87_quiet(e.mem.f32(e.mem.u32(body_a) + 0x10));
    let radius_b = x87_quiet(e.mem.f32(e.mem.u32(body_b) + 0x10));
    let centre_a = load_vec(e, e.mem.u32(body_a + 8) + 0x30);
    let centre_b = load_vec(e, e.mem.u32(body_b + 8) + 0x30);
    Spheres {
        radius_a,
        radius_b,
        difference: zip_with(centre_a, centre_b, |a, b| a - b),
        centre_b,
    }
}

fn inverse_distance(e: &mut Engine, distance_squared: f32) -> f32 {
    let root = crate::native::to_float(engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_6040, crate::crt::math::ci_sqrt(e,f64::from(distance_squared)); registers f64::from(distance_squared)).f64());
    crate::native::to_float(1.0 / f64::from(root))
}

struct Contact {
    position: Vec4,
    normal: Vec4,
}

fn process_contact(e: &mut Engine, s: &Spheres, distance_squared: f32) -> Contact {
    let radius_sum = f64::from(s.radius_a) + f64::from(s.radius_b);
    let (mut normal, separation) = if distance_squared > 0.0 {
        let inverse = inverse_distance(e, distance_squared);
        (
            mul([inverse; 4], s.difference),
            crate::native::to_float(f64::from(distance_squared) * f64::from(inverse) - radius_sum),
        )
    } else {
        (
            load_vec(e, COINCIDENT_NORMAL),
            crate::native::to_float(-radius_sum),
        )
    };
    let position = add(mul([s.radius_b; 4], normal), s.centre_b);
    normal[3] = separation;
    Contact { position, normal }
}

fn closest_points(e: &mut Engine, body_a: Ptr, body_b: Ptr, input: Ptr, collector: Ptr) {
    profile_record(e, LABEL_SPHERE_SPHERE);
    let s = spheres(e, body_a.addr(), body_b.addr());
    let reach = crate::native::to_float(
        f64::from(s.radius_a) + f64::from(s.radius_b) + f64::from(e.mem.f32(input.addr() + 8)),
    );
    let distance_squared = sum3(mul(s.difference, s.difference));
    let reach_squared = f64::from(reach) * f64::from(reach);
    if f64::from(distance_squared) < reach_squared {
        e.with_stack(0x28, |e, point| {
            let point = point.addr();
            let radius_sum = f64::from(s.radius_b) + f64::from(s.radius_a);
            let (mut normal, projected) = if distance_squared > 0.0 {
                let inverse = inverse_distance(e, distance_squared);
                (
                    mul([inverse; 4], s.difference),
                    crate::native::to_float(f64::from(distance_squared) * f64::from(inverse)),
                )
            } else {
                let constant = load_vec(e, COINCIDENT_NORMAL);
                let stale = f32::from_bits(e.mem.u32(point + 0x1c));
                ([constant[0], constant[1], constant[2], stale], 0.0)
            };
            let position = add(mul([s.radius_b; 4], normal), s.centre_b);
            normal[3] = crate::native::to_float(f64::from(projected) - radius_sum);
            store_vec(e, point, position);
            store_vec(e, point + 0x10, normal);
            e.mem.set_u32(point + 0x20, body_a.addr());
            e.mem.set_u32(point + 0x24, body_b.addr());
            e.vcall(collector.addr(), 4, &args![point]);
        });
    }
    profile_record(e, LABEL_END);
}

// Typed from 00d3f6a0
pub fn static_penetration(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    _unused_3: u32,
    collector: Ptr,
) {
    profile_record(e, LABEL_SPHERE_SPHERE);
    let s = spheres(e, body_a.addr(), body_b.addr());
    let radius_sum = crate::native::to_float(f64::from(s.radius_a) + f64::from(s.radius_b));
    let distance_squared = sum3(mul(s.difference, s.difference));
    let reach_squared = f64::from(radius_sum) * f64::from(radius_sum);
    if f64::from(distance_squared) < reach_squared {
        e.vcall(collector.addr(), 4, &args![body_a, body_b]);
    }
    profile_record(e, LABEL_END);
}

// Typed from 00d3f780
pub fn process_contact_pair(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: Ptr,
) {
    profile_record(e, LABEL_SPHERE_SPHERE);
    let id_at = this.addr() + 0xc;
    let s = spheres(e, body_a.addr(), body_b.addr());
    let reach = crate::native::to_float(
        f64::from(s.radius_a) + f64::from(s.radius_b) + f64::from(e.mem.f32(input.addr() + 8)),
    );
    let distance_squared = sum3(mul(s.difference, s.difference));
    let reach_squared = f64::from(reach) * f64::from(reach);
    if f64::from(distance_squared) < reach_squared {
        let record = e.mem.u32(output.addr());
        let found = process_contact(e, &s, distance_squared);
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
    } else {
        let id = e.mem.u16(id_at);
        if id != 0xffff {
            let manager = e.mem.u32(this.addr() + 8);
            let second = e.mem.u32(output.addr() + 4);
            e.vcall(manager, 0x14, &args![u32::from(id), second]);
            e.mem.set_u16(id_at, 0xffff);
        }
    }
    profile_record(e, LABEL_END);
}

// Typed from 00d3f980
pub fn closest_pair(
    e: &mut Engine,
    _this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    collector: Ptr,
) {
    closest_points(e, body_a, body_b, input, collector);
}

// Typed from 00d3fb20
pub fn static_closest_pair(e: &mut Engine, body_a: Ptr, body_b: Ptr, input: Ptr, collector: Ptr) {
    closest_points(e, body_a, body_b, input, collector);
}

type Vec4 = [f32; 4];

fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("four lanes"))
    })
}

fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem
            .set_f32(addr + 4 * u32::try_from(lane).expect("four lanes"), value);
    }
}

fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
    std::array::from_fn(|lane| f(a[lane], b[lane]))
}

fn sum3(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}

fn mul(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}
