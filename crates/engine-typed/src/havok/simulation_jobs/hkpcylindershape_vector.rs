use super::hkpcylindershape_geometry::x87_sqrt;
use super::hkpcylindershape_sdk::vertex_from_id;
use crate::havok::box_contacts::hkpballgun_geometry::load_vec;
use crate::havok::box_contacts::hkpballgun_geometry::store_vec;
use crate::havok::bv_tree_agent3::zip_with;
use engine_core::prelude::*;
fn supporting_vertex_id(e: &mut Engine, this: u32, direction: Vec4) -> u32 {
    let a = load_vec(e, this + VERTEX_A);
    let b = load_vec(e, this + VERTEX_B);
    let direction_u = load_vec(e, this + DIRECTION_U);
    let direction_v = load_vec(e, this + DIRECTION_V);
    let span = zip_with(b, a, |p, q| p - q);
    let along_u = dot3(direction, direction_u);
    let along_v = dot3(direction, direction_v);

    let u_wide = x87_load32(along_u.to_bits());
    let v_wide = x87_load32(along_v.to_bits());
    let squared = f32::from_bits(x87_store32(x87_add(
        x87_mul(u_wide, u_wide),
        x87_mul(v_wide, v_wide),
    )));
    let tiny: f32 = e.global(TINY_LENGTH_SQUARED);

    let (along_v, along_u, v_not_negative) = if squared < tiny || squared.is_nan() {
        (0.0f32, 1.0f32, 1u32)
    } else {
        let length = x87_sqrt(e, squared);
        let inverse_bits = x87_store32(x87_div(1.0, x87_load32(length.to_bits())));
        let inverse_wide = x87_load32(inverse_bits);
        let along_v = f32::from_bits(x87_store32(x87_mul(
            x87_load32(along_v.to_bits()),
            inverse_wide,
        )));
        let along_u = f32::from_bits(x87_store32(x87_mul(
            inverse_wide,
            x87_m32(along_u.to_bits()),
        )));
        (along_v, along_u, (0.0 <= along_v) as u32)
    };
    let u_not_negative = (along_u >= 0.0) as u32;
    let abs_u = along_u.abs();
    let abs_v = along_v.abs();
    let (u_is_larger, smaller) = if abs_u >= abs_v {
        (1u32, abs_v)
    } else {
        (0u32, abs_u)
    };
    let along_axis = dot3(direction, span);
    let backwards = (along_axis <= 0.0) as u32;
    let slope_bits = e.mem.u32(INDEX_SLOPE);
    let offset_bits = e.mem.u32(INDEX_OFFSET);
    let bias: f64 = e.global(INDEX_BIAS);
    let scaled = x87_add(
        x87_sub(
            x87_mul(x87_load32(slope_bits), x87_m32(smaller.to_bits())),
            x87_m32(offset_bits),
        ),
        bias,
    );
    let step = fistp(f32::from_bits(x87_store32(scaled)));
    let high = u_is_larger + 2 * (u_not_negative + 2 * (v_not_negative + 2 * backwards));
    (high << 4).wrapping_add(u32::from_ne_bytes(step.to_ne_bytes()))
}

const DIRECTION_U: u32 = 0x40;

const DIRECTION_V: u32 = 0x50;

const INDEX_BIAS: u32 = 0x0103_c7c8;

const INDEX_OFFSET: u32 = 0x011b_5be8;

const INDEX_SLOPE: u32 = 0x011b_5be0;

const TINY_LENGTH_SQUARED: u32 = 0x010c_b428;

const VERTEX_A: u32 = 0x20;

const VERTEX_B: u32 = 0x30;

type Vec4 = [f32; 4];

fn dot3(a: Vec4, b: Vec4) -> f32 {
    sum3(zip_with(a, b, |x, y| x * y))
}

fn fistp(value: f32) -> i32 {
    engine_core::x87::fistp(f64::from(value))
}

// Typed from 00d57400
pub fn hkp_cylinder_shape_get_supporting_vertex_impl(
    e: &mut Engine,
    this: Ptr,
    direction: Ptr,
    out: Ptr,
) {
    let direction = load_vec(e, direction.addr());
    let id = supporting_vertex_id(e, this.addr(), direction);
    let vertex = vertex_from_id(e, this.addr(), id);
    store_vec(e, out.addr(), vertex);
    e.mem.set_u32(out.addr() + 0xc, id | 0x3f00_0000);
}

fn sum3(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}
