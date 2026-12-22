use crate::havok::box_contacts::hkpballgun_geometry::load_vec;
use crate::havok::bv_tree_agent3::zip_with;
pub(super) use crate::havok::caching_shape_phantom::profile_record;
use crate::havok::ragdoll::inverse_length;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::x87_step;
type Vec4 = [f32; 4];

const ABS_MASK: u32 = 0x0101_7d10;

const PROFILE_SPHERE_BOX: u32 = 0x010c_f050;

const PROFILE_END: u32 = 0x010c_41f8;

const SIGN_MASK: u32 = 0x010c_44d0;

fn minps(dst: f32, src: f32) -> f32 {
    if dst < src {
        dst
    } else {
        src
    }
}

fn contact_position(e: &mut Engine, a: u32, hit: &BoxHit) -> [f32; 3] {
    let shape_a = e.mem.u32(a);
    let transform_a = e.mem.u32(a + 8);
    let radius_a = e.mem.f32(shape_a + 0x10);
    let scale = crate::native::to_float((-f64::from(hit.distance)) - f64::from(radius_a));
    let centre = load_vec(e, transform_a + 0x30);
    std::array::from_fn(|lane| scale * hit.normal[lane] + centre[lane])
}

fn sphere_box_test(e: &mut Engine, a: u32, b: u32, input: u32) -> Option<BoxHit> {
    let shape_a = e.mem.u32(a);
    let transform_a = e.mem.u32(a + 8);
    let shape_b = e.mem.u32(b);
    let transform_b = e.mem.u32(b + 8);
    let centre = e.with_stack(0x10, |e, out| {
        typed_call!(
            FAMILY,
            0x00c7_f690,
            crate::havok::vector_geometry::set_transformed_inverse_pos(
                e,
                out,
                Ptr::new(transform_b),
                Ptr::new(transform_a + 0x30)
            )
        );
        load_vec(e, out.addr())
    });
    let mask = load_bits(e, ABS_MASK);
    let absolute: Vec4 =
        std::array::from_fn(|lane| f32::from_bits(centre[lane].to_bits() & mask[lane]));
    let extents = load_vec(e, shape_b + 0x20);
    let nearest = zip_with(absolute, extents, minps);
    let offset = zip_with(nearest, absolute, |x, y| x - y);
    let outside = (0..3).any(|lane| offset[lane] < 0.0);
    let hit = if outside {
        let squares = zip_with(offset, offset, |x, y| x * y);
        let sum = sum3(squares);
        let inverse = inverse_length(e, sum);
        let length = sum * inverse;
        let radius_b = x87_quiet(e.mem.f32(shape_b + 0x10));
        let radius_a = e.mem.f32(shape_a + 0x10);
        let distance = (x87_step(f64::from(length))
            - (x87_step(f64::from(radius_b)) + f64::from(radius_a)))
        .single();
        let max_distance = x87_quiet(e.mem.f32(input + 8));
        if max_distance < distance {
            return None;
        }
        let signs = load_bits(e, SIGN_MASK);
        let direction: [f32; 3] = std::array::from_fn(|lane| {
            let scaled = (inverse * offset[lane]).to_bits();
            f32::from_bits((scaled ^ (centre[lane].to_bits() & signs[lane])) ^ signs[lane])
        });
        let axis_x = load_vec(e, transform_b);
        let axis_y = load_vec(e, transform_b + 0x10);
        let axis_z = load_vec(e, transform_b + 0x20);
        let normal = std::array::from_fn(|lane| {
            (direction[1] * axis_y[lane] + direction[0] * axis_x[lane])
                + direction[2] * axis_z[lane]
        });
        BoxHit { normal, distance }
    } else {
        let radius_b = e.mem.f32(shape_b + 0x10);
        let radius_a = e.mem.f32(shape_a + 0x10);
        let difference: [f32; 3] = std::array::from_fn(|lane| absolute[lane] - extents[lane]);

        let (index, value) = if difference[1] < difference[0] {
            if difference[2] < difference[0] {
                (0, difference[0])
            } else {
                (2, difference[2])
            }
        } else if difference[2] < difference[1] {
            (1, difference[1])
        } else {
            (2, difference[2])
        };
        let axis = load_vec(
            e,
            transform_b + 0x10 * u32::try_from(index).expect("index fits in a game word"),
        );
        let flip = centre[index] < 0.0;
        let normal = std::array::from_fn(|lane| if flip { -axis[lane] } else { axis[lane] });
        let distance =
            ((x87_step(f64::from(value)) - f64::from(radius_b)) - f64::from(radius_a)).single();
        BoxHit { normal, distance }
    };
    Some(hit)
}

fn write_contact(e: &mut Engine, address: u32, position: [f32; 3], hit: &BoxHit) {
    for lane in 0..3u32 {
        e.mem.set_f32(address + 4 * lane, position[lane as usize]);
        e.mem
            .set_f32(address + 0x10 + 4 * lane, hit.normal[lane as usize]);
    }
    e.mem.set_f32(address + 0x1c, hit.distance);
    e.mem.set_f32(address + 0xc, 1.0);
}

struct BoxHit {
    normal: [f32; 3],
    distance: f32,
}

// Typed from 00d3c440
pub fn hkp_sphere_box_agent_static_get_penetrations(
    e: &mut Engine,
    a: u32,
    b: u32,
    _unused_2: u32,
    collector: u32,
) {
    profile_record(e, PROFILE_SPHERE_BOX);
    let shape_a = e.mem.u32(a);
    let transform_a = e.mem.u32(a + 8);
    let shape_b = e.mem.u32(b);
    let transform_b = e.mem.u32(b + 8);
    let position_a = transform_a + 0x30;
    let centre = e.with_stack(0x10, |e, out| {
        typed_call!(
            FAMILY,
            0x00c7_f690,
            crate::havok::vector_geometry::set_transformed_inverse_pos(
                e,
                out,
                Ptr::new(transform_b),
                Ptr::new(position_a)
            )
        );
        load_vec(e, out.addr())
    });
    let radius_b = x87_quiet(e.mem.f32(shape_b + 0x10));
    let mask = load_bits(e, ABS_MASK);
    let extents = load_vec(e, shape_b + 0x20);
    let axis_x = load_vec(e, transform_b);
    let signs = load_bits(e, SIGN_MASK);
    let clamped: Vec4 = std::array::from_fn(|lane| {
        let absolute = f32::from_bits(centre[lane].to_bits() & mask[lane]);
        let nearest = minps(absolute, extents[lane]);
        f32::from_bits(nearest.to_bits() ^ (signs[lane] & centre[lane].to_bits()))
    });
    let axis_y = load_vec(e, transform_b + 0x10);
    let axis_z = load_vec(e, transform_b + 0x20);
    let translation = load_vec(e, transform_b + 0x30);
    let radius_a = e.mem.f32(shape_a + 0x10);
    let radius_sum = crate::native::to_float(f64::from(radius_b) + f64::from(radius_a));
    let centre_a = load_vec(e, position_a);
    let world: Vec4 = std::array::from_fn(|lane| {
        let by_y = clamped[1] * axis_y[lane];
        let by_x = clamped[0] * axis_x[lane];
        let by_z = clamped[2] * axis_z[lane] + translation[lane];
        (by_y + by_x) + by_z - centre_a[lane]
    });
    let squares = zip_with(world, world, |x, y| x * y);
    let squared_distance = sum3(squares);
    let radius = f64::from(x87_quiet(radius_sum));
    if f64::from(squared_distance) < (x87_step(radius) * radius).value() {
        e.vcall(collector, 4, &args![a, b]);
    }
    profile_record(e, PROFILE_END);
}

// Typed from 00d3c5b0
pub fn hkp_sphere_box_agent_process_collision(
    e: &mut Engine,
    this: u32,
    a: u32,
    b: u32,
    input: u32,
    out: u32,
) {
    profile_record(e, PROFILE_SPHERE_BOX);
    let cursor = e.mem.u32(out);
    match sphere_box_test(e, a, b, input) {
        None => {
            let id = e.mem.u16(this + 0xc);
            if id != 0xffff {
                let list = e.mem.u32(out + 4);
                let owner = e.mem.u32(this + 8);
                e.vcall(owner, 0x14, &args![u32::from(id), list]);
                e.mem.set_u16(this + 0xc, 0xffff);
            }
        }
        Some(hit) => {
            let position = contact_position(e, a, &hit);
            write_contact(e, cursor, position, &hit);
            if e.mem.u16(this + 0xc) == 0xffff {
                let owner = e.mem.u32(this + 8);
                let id = e
                    .vcall(owner, 0xc, &args![a, b, input, out, 0u32, cursor])
                    .u16();
                e.mem.set_u16(this + 0xc, id);
            }
            let id = e.mem.u16(this + 0xc);
            if id != 0xffff {
                e.mem.set_u32(cursor + 0x20, u32::from(id));
                let next = e.mem.u32(out).wrapping_add(0x30);
                e.mem.set_u32(out, next);
            }
        }
    }
    profile_record(e, PROFILE_END);
}

fn collect_closest(e: &mut Engine, a: u32, b: u32, input: u32, collector: u32) {
    profile_record(e, PROFILE_SPHERE_BOX);
    if let Some(hit) = sphere_box_test(e, a, b, input) {
        let position = contact_position(e, a, &hit);
        e.with_stack(0x30, |e, point| {
            write_contact(e, point.addr(), position, &hit);
            e.mem.set_u32(point.addr() + 32, a);
            e.mem.set_u32(point.addr() + 36, b);
            e.vcall(collector, 4, &args![point]);
        });
    }
    profile_record(e, PROFILE_END);
}

// Typed from 00d3c910
pub fn sphere_box_closest(e: &mut Engine, _this: u32, a: u32, b: u32, input: u32, collector: u32) {
    collect_closest(e, a, b, input, collector);
}

// Typed from 00d3cc00
pub fn static_sphere_box_closest(e: &mut Engine, a: u32, b: u32, input: u32, collector: u32) {
    collect_closest(e, a, b, input, collector);
}

fn sum3(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}

fn load_bits(e: &Engine, addr: u32) -> [u32; 4] {
    std::array::from_fn(|lane| {
        e.mem
            .u32(addr + 4 * u32::try_from(lane).expect("four lanes"))
    })
}
