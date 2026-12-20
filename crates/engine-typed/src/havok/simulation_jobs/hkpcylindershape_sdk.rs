use super::hkpcylindershape_geometry::x87_sqrt;
use crate::havok::box_contacts::hkpballsocketchaindata_chain_jacobian::load_vec;
use crate::havok::box_contacts::hkpballsocketchaindata_chain_jacobian::store_vec;
use engine_core::prelude::*;
const CYLINDER_RADIUS: u32 = 0x14;

pub(super) fn vertex_from_id(e: &mut Engine, this: u32, id: u32) -> Vec4 {
    let bits = id & 0xffff;
    let half: f64 = e.global(HALF_DOUBLE);
    let scale_bits = e.mem.u32(ID_ANGLE_SCALE);
    let step_bits = x87_store32(x87_add((bits & 0xf) as f64, half));
    let first_bits = x87_mul_store32(step_bits, scale_bits);
    let first_wide = x87_load32(first_bits);
    let remainder = f32::from_bits(x87_store32(x87_sub(1.0, x87_mul(first_wide, first_wide))));
    let first = f32::from_bits(first_bits);
    let second = x87_sqrt(e, remainder);
    let (mut factor_u, mut factor_v) = if bits & 0x10 != 0 {
        (second, first)
    } else {
        (first, second)
    };
    if bits & 0x40 == 0 {
        factor_v = -factor_v;
    }
    if bits & 0x20 == 0 {
        factor_u = -factor_u;
    }
    let direction_u = load_vec(e, this + DIRECTION_U);
    let direction_v = load_vec(e, this + DIRECTION_V);
    let radius = e.mem.f32(this + CYLINDER_RADIUS);
    let end = load_vec(e, this + 0x10 * (3 - ((bits >> 7) & 1)));
    std::array::from_fn(|lane| {
        ((factor_v * direction_v[lane]) + (factor_u * direction_u[lane])) * radius + end[lane]
    })
}

const DIRECTION_U: u32 = 0x40;

const DIRECTION_V: u32 = 0x50;

const HALF_DOUBLE: u32 = 0x0101_1588;

const ID_ANGLE_SCALE: u32 = 0x011b_5be4;

type Vec4 = [f32; 4];

// Typed from 00d576d0
pub fn hkp_cylinder_shape_convert_vertex_ids_to_vertices_impl(
    e: &mut Engine,
    this: Ptr,
    ids: Ptr,
    count: i32,
    out: Ptr,
) {
    let mut id_address = ids.addr();
    let mut out_address = out.addr();
    for _ in 0..count.max(0) {
        let id = u32::from(e.mem.u16(id_address));
        let vertex = vertex_from_id(e, this.addr(), id);
        store_vec(e, out_address, vertex);
        e.mem.set_u32(out_address + 0xc, id | 0x3f00_0000);
        id_address = id_address.wrapping_add(2);
        out_address = out_address.wrapping_add(0x10);
    }
}
