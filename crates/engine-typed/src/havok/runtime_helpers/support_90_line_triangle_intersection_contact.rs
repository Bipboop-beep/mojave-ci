use crate::havok::box_contacts::hkpballgun_geometry::load_vec;
use crate::havok::box_contacts::hkpboxboxagent_collection::rounded;
use crate::havok::box_contacts::hkpboxmotion_contact::sum3_sse as sum_of_three;
use crate::havok::convex_geometry::hkpconvexradiusbuilder_display_shapes::shufps;
use engine_core::prelude::*;
use engine_core::sse::{mulps, subps};
use engine_core::x87::x87_step;
const EPSILON: u32 = 0x0103_2980;

const MINUS_EPSILON: u32 = 0x010c_b430;

pub(in crate::havok) fn cross(a: Vec4, b: Vec4) -> Vec4 {
    subps(
        mulps(shufps(a, a, 0xc9), shufps(b, b, 0xd2)),
        mulps(shufps(a, a, 0xd2), shufps(b, b, 0xc9)),
    )
}

fn loaded(value: f32) -> f64 {
    x87_load32(value.to_bits())
}

type Vec4 = [f32; 4];

// Typed from 00ceb6f0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn line_triangle_intersection(
    e: &mut Engine,
    out_hit: Ptr,
    out_scaled: Ptr,
    out_u: Ptr,
    out_v: Ptr,
    point: Ptr,
    direction: Ptr,
    base: Ptr,
    first: Ptr,
    second: Ptr,
    flag: u8,
) {
    let origin = load_vec(e, base.addr());
    let direction_vec = load_vec(e, direction.addr());
    let to_second = subps(load_vec(e, second.addr()), origin);
    let normal = cross(direction_vec, to_second);
    let to_first = subps(load_vec(e, first.addr()), origin);
    let determinant_float = sum_of_three(mulps(normal, to_first));
    let determinant = loaded(determinant_float);
    let epsilon: f64 = e.global(EPSILON);
    let minus_epsilon: f64 = e.global(MINUS_EPSILON);
    let fail = if flag != 0 {
        determinant < epsilon
    } else {
        determinant > minus_epsilon && determinant < epsilon
    };
    if fail {
        e.mem.set_u8(out_hit.addr(), 0);
        return;
    }
    let inverse_stored = store_float(rounded((x87_step(1.0) / determinant).value()));
    let inverse = x87_load32(inverse_stored);
    let from_base = subps(load_vec(e, point.addr()), origin);
    let u_float = sum_of_three(mulps(from_base, normal));
    let u_bits = store_float(loaded(u_float));
    e.mem.set_u32(out_u.addr(), u_bits);
    let u = loaded(u_float);
    // FCOM of zero with u: C0 and C3 clear (0 > u) leaves the function.
    if 0.0 > u {
        e.mem.set_u8(out_hit.addr(), 0);
        return;
    }
    // FCOMP of u with the determinant: clear flags (u > det) leave it.
    if u > determinant {
        e.mem.set_u8(out_hit.addr(), 0);
        return;
    }
    let w = cross(from_base, to_first);
    let v_float = sum_of_three(mulps(direction_vec, w));
    let v_bits = store_float(loaded(v_float));
    e.mem.set_u32(out_v.addr(), v_bits);
    let v = loaded(v_float);
    // FCOM of v with zero then TEST 5, JNP: only an ordered v < 0 leaves.
    if v < 0.0 {
        e.mem.set_u8(out_hit.addr(), 0);
        return;
    }
    let sum = rounded((x87_step(v) + x87_m32(e.mem.u32(out_u.addr()))).value());
    // FCOMPP of the sum with the determinant: clear flags (sum > det) leave.
    if sum > determinant {
        e.mem.set_u8(out_hit.addr(), 0);
        return;
    }
    // `MULPS` of `w` with `second - base` still in its register.
    let scaled_float = sum_of_three(mulps(w, to_second));
    let scaled = rounded((x87_step(loaded(scaled_float)) * inverse).value());
    e.mem.set_u32(out_scaled.addr(), store_float(scaled));
    e.mem.set_u8(out_hit.addr(), 1);
    let scaled_u = rounded((x87_step(inverse) * x87_m32(e.mem.u32(out_u.addr()))).value());
    e.mem.set_u32(out_u.addr(), store_float(scaled_u));
    let scaled_v = rounded((x87_step(inverse) * x87_m32(e.mem.u32(out_v.addr()))).value());
    e.mem.set_u32(out_v.addr(), store_float(scaled_v));
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
