use super::hkpmeshweldingutility_convex_pairs::load;
use super::hkpmeshweldingutility_convex_pairs::sum3;
use engine_core::prelude::*;
const ONES: u32 = 0x010e_c7f0;

fn add_lanes(a: Lanes, b: Lanes) -> Lanes {
    engine_core::sse::addps(a, b)
}

fn dot3(a: Lanes, b: Lanes) -> f32 {
    sum3(mul(a, b))
}

fn mul(a: Lanes, b: Lanes) -> Lanes {
    engine_core::sse::mulps(a, b)
}

fn splat(value: f32) -> Lanes {
    [value; 4]
}

fn sub(a: Lanes, b: Lanes) -> Lanes {
    engine_core::sse::subps(a, b)
}

type Lanes = [f32; 4];

// Typed from 00ddd0b0
#[allow(clippy::too_many_arguments)] // Preserve the original call signature.
pub fn run_clip(
    e: &mut Engine,
    result: Ptr,
    a: Ptr,
    b: Ptr,
    count: i32,
    planes: Ptr,
    out_a: Ptr,
    out_b: Ptr,
) -> Ptr {
    let mut start = load(e, a.addr());
    let mut end = load(e, b.addr());
    if count > 0 {
        let ones = load(e, ONES);
        for index in 0..count {
            let plane = load(e, planes.addr().wrapping_add(16 * index as u32));
            let w = x87_quiet(plane[3]);
            let start_distance = f32::from_bits(x87_store32(x87_add(
                f64::from(w),
                x87_m32(dot3(plane, start).to_bits()),
            )));
            let end_distance = f32::from_bits(x87_store32(x87_add(
                f64::from(w),
                x87_m32(dot3(end, plane).to_bits()),
            )));
            // C0 of FCOM: below zero or unordered.
            let start_below = !(start_distance)
                .partial_cmp(&(0.0))
                .is_some_and(|order| order.is_ge());
            if !start_below {
                let end_below = !(end_distance)
                    .partial_cmp(&(0.0))
                    .is_some_and(|order| order.is_ge());
                if !end_below {
                    e.mem.set_u8(result.addr(), 0);
                    return result;
                }
            }
            let product = x87_mul(end_distance as f64, start_distance as f64);
            if !(product)
                .partial_cmp(&(0.0))
                .is_some_and(|order| order.is_lt())
            {
                continue;
            }
            let t = f32::from_bits(x87_store32(x87_div(
                start_distance as f64,
                x87_sub(start_distance as f64, end_distance as f64),
            )));
            let t = splat(t);
            let point = add_lanes(mul(sub(ones, t), start), mul(t, end));
            if !(start_distance)
                .partial_cmp(&(0.0))
                .is_some_and(|order| order.is_gt())
            {
                end = point;
            } else {
                start = point;
            }
        }
    }
    let original = load(e, a.addr());
    let direction = sub(load(e, b.addr()), original);
    let length_squared = sum3(mul(direction, direction));
    let start_numerator = sum3(mul(sub(start, original), direction));
    let end_numerator = sum3(mul(sub(end, original), direction));
    e.mem.set_u8(result.addr(), 1);
    let start_parameter = f32::from_bits(x87_store32(x87_div(
        x87_load32(start_numerator.to_bits()),
        x87_load32(length_squared.to_bits()),
    )));
    e.mem.set_f32(out_a.addr(), start_parameter);
    let end_parameter = f32::from_bits(x87_store32(x87_div(
        x87_m32(end_numerator.to_bits()),
        x87_load32(length_squared.to_bits()),
    )));
    e.mem.set_f32(out_b.addr(), end_parameter);
    result
}
