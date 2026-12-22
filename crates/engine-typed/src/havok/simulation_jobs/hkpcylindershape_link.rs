use super::hkpcylindershape_geometry::x87_sqrt;
use crate::havok::box_contacts::hkpballgun_geometry::load_vec;
use crate::havok::box_contacts::hkpballgun_geometry::store_vec;
use crate::havok::bv_tree_agent3::zip_with;
use crate::havok::capsule_shape::inverse_length;
use crate::havok::capsule_triangle_agent::copy_vec;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;
use engine_core::x87::x87_step;
const DIRECTION_U: u32 = 0x40;

const DIRECTION_V: u32 = 0x50;

const VERTEX_A: u32 = 0x20;

const VERTEX_B: u32 = 0x30;

fn shuffle_yzx(v: Vec4) -> Vec4 {
    [v[1], v[2], v[0], v[3]]
}

fn shuffle_zxy(v: Vec4) -> Vec4 {
    [v[2], v[0], v[1], v[3]]
}

type Vec4 = [f32; 4];

const CONVEX_RADIUS: u32 = 0x10;

const CYLINDER_RADIUS: u32 = 0x14;

const FOUR_DOUBLE: u32 = 0x0101_db80;

const LANE_MASK: u32 = 0x010c_bfc0;

const RADIUS_FACTOR: u32 = 0x18;

const ROOT_HALF_DOUBLE: u32 = 0x010d_0f10;

const CYLINDER_VTABLE: u32 = 0x010d_0f1c;

const DEFAULT_RADIUS_FACTOR: u32 = 0x0103_0ff0;

const TYPE_FINAL: u32 = 2;

pub(super) fn settle_index_offset(e: &mut Engine) {
    let current: f32 = e.global(INDEX_OFFSET);
    if 0.0 > current {
        let found = typed_call!(FAMILY,0x00d5_71d0, crate::havok::simulation_jobs::hkpcylindershape_dispatch::the_search_stops_at_the_first_step_that_rounds_to_one(e));
        e.set_global(
            INDEX_OFFSET,
            f32::from_bits(x87_store32(x87_sub(1.0, x87_load32(found.to_bits())))),
        );
    }
}

const INDEX_OFFSET: u32 = 0x011b_5be8;

const EXTENT_LIMIT_DOUBLE: u32 = 0x010d_0f68;

fn maxps(dst: f32, src: f32) -> f32 {
    if dst > src {
        dst
    } else {
        src
    }
}

fn minps(dst: f32, src: f32) -> f32 {
    if dst < src {
        dst
    } else {
        src
    }
}

// Typed from 00d57220
pub fn directions_follow_the_axis(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    let a = load_vec(e, me + VERTEX_A);
    let b = load_vec(e, me + VERTEX_B);
    let span = zip_with(b, a, |p, q| p - q);
    let squared = sum3(zip_with(span, span, |p, q| p * q));
    let scale = inverse_length(e, squared);
    let axis = span.map(|lane| scale * lane);
    let magnitude: [f32; 3] = std::array::from_fn(|lane| x87_quiet(axis[lane].abs()));
    let (smaller, larger_index, smaller_index) = if magnitude[0] > magnitude[1] {
        (magnitude[1], 0, 1)
    } else {
        (magnitude[0], 1, 0)
    };
    let other_index = if smaller > magnitude[2] {
        smaller_index
    } else {
        2
    };
    let mut perpendicular = [0.0f32; 4];
    perpendicular[larger_index] = x87_quiet(axis[other_index]);
    perpendicular[other_index] = -x87_quiet(axis[larger_index]);
    let length_squared = sum3(zip_with(perpendicular, perpendicular, |p, q| p * q));
    let unit_scale = inverse_length(e, length_squared);
    let unit = perpendicular.map(|lane| unit_scale * lane);
    store_vec(e, me + DIRECTION_U, unit);
    let forward = zip_with(shuffle_zxy(unit), shuffle_yzx(axis), |p, q| p * q);
    let backward = zip_with(shuffle_yzx(unit), shuffle_zxy(axis), |p, q| p * q);
    store_vec(
        e,
        me + DIRECTION_V,
        zip_with(forward, backward, |p, q| p - q),
    );
}

// Typed from 00d57890
pub fn hkp_cylinder_shape_get_collision_spheres_impl(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    let me = this.addr();
    let r_bits = x87_quiet_bits(e.mem.u32(me + CYLINDER_RADIUS));
    let a = load_vec(e, me + VERTEX_A);
    let b = load_vec(e, me + VERTEX_B);
    let span = zip_with(b, a, |p, q| p - q);
    let span_squared = sum3(zip_with(span, span, |p, q| p * q));
    let four: f64 = e.global(FOUR_DOUBLE);
    let factor_bits = e.mem.u32(me + RADIUS_FACTOR);
    let r_wide = x87_load32(r_bits);
    let (c_bits, end_offset_bits) =
        if x87_mul(x87_mul(r_wide, four), r_wide) <= x87_load32(span_squared.to_bits()) {
            (x87_mul_store32(r_bits, factor_bits), r_bits)
        } else {
            (r_bits, 0u32)
        };
    let c = f32::from_bits(c_bits);
    let end_offset = f32::from_bits(end_offset_bits);
    let root_half: f64 = e.global(ROOT_HALF_DOUBLE);
    let h = f32::from_bits(x87_store32(x87_mul(x87_load32(c_bits), root_half)));
    let convex_bits = x87_quiet_bits(e.mem.u32(me + CONVEX_RADIUS));
    let convex_radius = f32::from_bits(convex_bits);
    let direction_u = load_vec(e, me + DIRECTION_U);
    let direction_v = load_vec(e, me + DIRECTION_V);
    // `ANDPS` with the lane mask clears lane 3 and keeps the other three bit for bit.
    let mask: [u32; 4] = std::array::from_fn(|lane| {
        e.mem
            .u32(LANE_MASK + 4 * u32::try_from(lane).expect("index fits in a game word"))
    });
    let masked = |v: Vec4| -> Vec4 {
        std::array::from_fn(|lane| f32::from_bits(v[lane].to_bits() & mask[lane]))
    };
    let offset_1 = masked(direction_u.map(|lane| c * lane));
    let offset_2 = masked(direction_v.map(|lane| c * lane));
    let sum_vu = zip_with(direction_v, direction_u, |p, q| p + q);
    let offset_3 = masked(sum_vu.map(|lane| h * lane));
    let difference_uv = zip_with(direction_u, direction_v, |p, q| p - q);
    let offset_4 = masked(difference_uv.map(|lane| h * lane));
    for (end, base) in [(a, out.addr()), (b, out.addr() + 0x80)] {
        let mut centre = end;
        centre[3] = convex_radius;
        let add_lanes = |offset: Vec4| zip_with(centre, offset, |p, q| p + q);
        let sub = |offset: Vec4| zip_with(centre, offset, |p, q| p - q);
        store_vec(e, base, add_lanes(offset_1));
        store_vec(e, base + 0x10, add_lanes(offset_3));
        store_vec(e, base + 0x20, add_lanes(offset_2));
        store_vec(e, base + 0x30, sub(offset_4));
        store_vec(e, base + 0x40, sub(offset_1));
        store_vec(e, base + 0x50, sub(offset_3));
        store_vec(e, base + 0x60, sub(offset_2));
        store_vec(e, base + 0x70, add_lanes(offset_4));
    }
    // `U x V` for the two end spheres, `yzx(U) * zxy(V) - zxy(U) * yzx(V)`.
    let cross = zip_with(
        zip_with(
            shuffle_yzx(direction_u),
            shuffle_zxy(direction_v),
            |p, q| p * q,
        ),
        zip_with(
            shuffle_zxy(direction_u),
            shuffle_yzx(direction_v),
            |p, q| p * q,
        ),
        |p, q| p - q,
    );
    let negated = x87_quiet(-end_offset);
    let radius_sum = f32::from_bits(x87_store32(x87_add(
        x87_load32(end_offset_bits),
        x87_load32(convex_bits),
    )));
    store_vec(
        e,
        out.addr() + 0x100,
        zip_with(cross, a, |p, q| end_offset * p + q),
    );
    store_vec(
        e,
        out.addr() + 0x110,
        zip_with(cross, b, |p, q| negated * p + q),
    );
    e.mem.set_f32(out.addr() + 0x10c, radius_sum);
    e.mem.set_f32(out.addr() + 0x11c, radius_sum);
    out
}

// Typed from 00d57aa0
pub fn hkp_cylinder_shape_constructor(
    e: &mut Engine,
    this: Ptr,
    end_a: u32,
    end_b: u32,
    radius: f32,
    convex_radius: f32,
) -> Ptr {
    let me = this.addr();
    e.mem.set_f32(me + CONVEX_RADIUS, x87_quiet(convex_radius));
    e.mem.set_u16(me + 6, 1);
    e.mem.set_u32(me + 8, 0);
    e.mem.set_u32(me + 0xc, TYPE_FINAL);
    e.mem.set_u32(me, CYLINDER_VTABLE);
    settle_index_offset(e);
    copy_vec(e, end_a, me + VERTEX_A);
    copy_vec(e, end_b, me + VERTEX_B);
    let radius = x87_quiet(radius);
    typed_call!(
        FAMILY,
        0x00d5_73e0,
        crate::havok::constraint_context::hkpcylindershape_initialize_cylinder_radius(
            e, this, radius
        )
    );
    typed_call!(
        FAMILY,
        0x00d5_7220,
        crate::havok::simulation_jobs::hkpcylindershape_link::directions_follow_the_axis(e, this)
    );
    let factor = e.mem.u32(DEFAULT_RADIUS_FACTOR);
    e.mem.set_u32(me + RADIUS_FACTOR, x87_quiet_bits(factor));
    this
}

// Typed from 00d57b70
pub fn hkp_cylinder_shape_get_aabb_impl(
    e: &mut Engine,
    this: Ptr,
    transform: Ptr,
    tolerance: f32,
    out: Ptr,
) {
    let me = this.addr();
    let columns: [Vec4; 4] = std::array::from_fn(|column| {
        load_vec(
            e,
            transform.addr() + 0x10 * u32::try_from(column).expect("index fits in a game word"),
        )
    });
    let transformed = |point: Vec4| -> Vec4 {
        std::array::from_fn(|lane| {
            let x_and_y = point[1] * columns[1][lane] + point[0] * columns[0][lane];
            let z_and_translation = point[2] * columns[2][lane] + columns[3][lane];
            x_and_y + z_and_translation
        })
    };
    // The loop runs on `m_vertexB` first, then `m_vertexA`.
    let transformed_b = transformed(load_vec(e, me + VERTEX_B));
    let transformed_a = transformed(load_vec(e, me + VERTEX_A));
    let difference = zip_with(transformed_b, transformed_a, |p, q| p - q);
    let inverse = rsqrt_estimate(sum3(zip_with(difference, difference, |p, q| p * q)));
    let direction = difference.map(|lane| inverse * lane);
    let limit: f64 = e.global(EXTENT_LIMIT_DOUBLE);
    let mut extent = direction;
    for (slot, component) in extent.iter_mut().zip(direction).take(3) {
        let c = x87_load32(component.to_bits());
        let rest = f32::from_bits(x87_store32(x87_sub(limit, x87_mul(c, c))));
        *slot = x87_sqrt(e, rest);
    }
    let margin = f32::from_bits(x87_store32(x87_add(
        x87_load32(e.mem.u32(me + CONVEX_RADIUS)),
        x87_m32(tolerance.to_bits()),
    )));
    let radius = e.mem.f32(me + CYLINDER_RADIUS);
    let widen: Vec4 = extent.map(|lane| margin + radius * lane);
    let highest = zip_with(transformed_a, transformed_b, maxps);
    let lowest = zip_with(transformed_a, transformed_b, minps);
    store_vec(e, out.addr(), zip_with(lowest, widen, |p, q| p - q));
    store_vec(e, out.addr() + 0x10, zip_with(highest, widen, |p, q| p + q));
}

fn sum3(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}
