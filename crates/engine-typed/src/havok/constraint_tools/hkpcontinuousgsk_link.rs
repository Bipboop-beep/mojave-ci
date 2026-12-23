use super::continuous_impact_havok::copy_vector;
use crate::havok::data_objects::lanes_op;
use crate::havok::data_objects::load_lanes;
use crate::havok::data_objects::sse;
use engine_core::prelude::*;
const LOWER_FRACTION: u32 = 0x0101_ffa0;

const LOWER_FRACTION_FLOAT: u32 = 0x0101_e2bc;

const QUARTER: u32 = 0x0102_90b0;

const UPPER_FRACTION: u32 = 0x0106_b9e8;

const UPPER_FRACTION_FLOAT: u32 = 0x0101_77e8;

fn add_lanes(a: f32, b: f32) -> f32 {
    a + b
}

fn mul(a: f32, b: f32) -> f32 {
    a * b
}

fn sub(a: f32, b: f32) -> f32 {
    a - b
}

// Typed from 00db4ca0
#[allow(clippy::too_many_arguments)]
pub fn collide_point_with_plane_final(
    e: &mut Engine,
    state: Ptr,
    plane: Ptr,
    point: Ptr,
    a: u32,
    b: u32,
    c: u32,
    d: u32,
    _unused_1: u32,
    best: Ptr,
) -> f32 {
    let plane = plane.addr();
    let best = best.addr();
    let (mut a, mut b, mut c, mut d) = (a, b, c, d);
    let mut fraction = x87_quiet_bits(a);
    let tolerance = x87_store32(x87_mul(
        x87_load32(e.mem.u32(plane + 0x10)),
        f64::from_bits(e.mem.u64(QUARTER)),
    ));
    for step in 0..10u32 {
        let target_bits = e.mem.u32(plane);
        let target = x87_load32(target_bits);
        let near = x87_load32(c);
        if target >= near {
            break;
        }
        let span = x87_store32(x87_sub(x87_load32(d), near));
        if -x87_load32(tolerance) < x87_load32(span) {
            break;
        }
        fraction = x87_store32(x87_div(
            x87_sub(x87_m32(target_bits), near),
            x87_load32(span),
        ));
        if step % 2 == 0 {
            let above_lower = x87_load32(fraction) > f64::from_bits(e.mem.u64(LOWER_FRACTION));
            if !above_lower {
                fraction = x87_quiet_bits(e.mem.u32(LOWER_FRACTION_FLOAT));
            }
            let below_upper = x87_load32(fraction) < f64::from_bits(e.mem.u64(UPPER_FRACTION));
            if !below_upper {
                fraction = x87_quiet_bits(e.mem.u32(UPPER_FRACTION_FLOAT));
            }
        }
        let weight = x87_load32(fraction);
        let from_start = x87_mul(x87_sub(1.0, weight), x87_m32(a));
        let from_end = x87_mul(weight, x87_load32(b));
        fraction = x87_store32(x87_add(from_start, from_end));

        let distance = e.with_stack(0x130, |e, work| {
            let work = work.addr();
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00db_4b50,
                crate::havok::constraint_tools::hkpcontinuousgsk_traversal::collide_init_matrices(
                    e,
                    crate::word_as(state),
                    crate::word_as(x87_quiet_bits(fraction)),
                    crate::word_as(work)
                )
            );
            let position = load_lanes(e, work + 0xd0);
            let normal = load_lanes(e, work + 0xc0);
            let difference = lanes_op(load_lanes(e, point.addr()), position, sub);
            let product = lanes_op(difference, normal, mul);
            let high = sse(product[2], normal[3], add_lanes);
            let low = sse(product[1], product[0], add_lanes);
            sse(high, low, add_lanes)
        });
        let error = x87_store32(x87_sub(x87_load32(distance), x87_m32(e.mem.u32(plane))));
        if x87_load32(tolerance) > x87_load32(error).abs() {
            break;
        }
        let reached = x87_load32(e.mem.u32(plane));
        let below = reached > x87_load32(distance);
        if below {
            b = x87_quiet_bits(fraction);
            d = x87_quiet_bits(distance);
        } else {
            a = x87_quiet_bits(fraction);
            c = x87_quiet_bits(distance);
        }
    }
    let current = x87_load32(e.mem.u32(best));
    if current > x87_load32(fraction) {
        let replaced = x87_quiet_bits(fraction);
        e.mem.set_u32(best, replaced);
        copy_vector(e, point.addr(), best + 0x10);
        f32::from_bits(replaced)
    } else {
        f32::from_bits(x87_store32(current))
    }
}
