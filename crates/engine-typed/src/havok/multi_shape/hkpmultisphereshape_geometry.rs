use crate::havok::box_contacts::hkpballgun_geometry::load_vec;
use crate::havok::caching_shape_phantom::profile_record;
use engine_core::prelude::*;
use engine_core::x87::x87_step;
const FOUR: u32 = 0x0101_db80;

const HALF: u32 = 0x0101_1588;

const PROFILE_BEGIN: u32 = 0x010c_e4f0;

const PROFILE_END: u32 = 0x010c_41f8;

const RAY_FROM: u32 = 0x00;

const RAY_TO: u32 = 0x10;

type Vec4 = [f32; 4];

fn sum_lanes(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}

// Typed from 00d2a960
pub fn internal_records_the_hit_spheres_with_their_fractions(
    e: &mut Engine,
    indices_out: Ptr,
    input: Ptr,
    spheres: Ptr,
    count: i32,
    fractions_out: Ptr,
) -> i32 {
    profile_record(e, PROFILE_BEGIN);
    let from = load_vec(e, input.addr() + RAY_FROM);
    let to = load_vec(e, input.addr() + RAY_TO);
    let mut hits = 0i32;
    for index in 0..count {
        let sphere_address = spheres
            .addr()
            .wrapping_add(0x10u32.wrapping_mul(index as u32));
        let centre = load_vec(e, sphere_address);
        let start: Vec4 = std::array::from_fn(|lane| from[lane] - centre[lane]);
        let end: Vec4 = std::array::from_fn(|lane| to[lane] - centre[lane]);
        let direction: Vec4 = std::array::from_fn(|lane| end[lane] - start[lane]);
        let start_squared: Vec4 = start.map(|lane| lane * lane);
        let a = sum_lanes(start_squared);
        let along: Vec4 = std::array::from_fn(|lane| direction[lane] * start[lane]);
        let b = sum_lanes(along);
        let doubled = crate::native::to_float(b as f64 + b as f64);
        // `FCOM` against 0 and `TEST AH,1`: taken for a negative or NaN value.
        let not_negative = doubled >= 0.0;
        if not_negative {
            continue;
        }
        let radius = x87_quiet(e.mem.f32(sphere_address + 0xc));
        let radius_squared = crate::native::to_float(radius as f64 * radius as f64);
        let b_squared = (x87_step(doubled as f64) * doubled as f64).value();
        let direction_squared: Vec4 = direction.map(|lane| lane * lane);
        let c = sum_lanes(direction_squared);
        let gap = crate::native::to_float(a as f64 - radius_squared as f64);
        let four: f64 = e.global(FOUR);
        let discriminant =
            (x87_step(b_squared) - x87_step(gap as f64) * (x87_step(c as f64) * four)).single();
        // `FCOM` against 0, `TEST AH,0x41`: skipped when not above 0 (NaN passes).
        let not_above = discriminant <= 0.0;
        if not_above {
            continue;
        }
        let negated = crate::native::to_float(-(doubled as f64));
        let root = crate::native::to_float(engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_6040, crate::crt::math::ci_sqrt(e,discriminant as f64); registers discriminant as f64).f64());
        let near = crate::native::to_float(negated as f64 - root as f64);
        let half: f64 = e.global(HALF);
        let parameter = (x87_step(near as f64) * half).single();
        // `FCOM C, t`: skipped when `C <= t`.
        if c <= parameter {
            continue;
        }
        // `FCOM 0, t`: skipped when `t` is below 0.
        if parameter < 0.0 {
            continue;
        }
        let fraction = crate::native::to_float(parameter as f64 / c as f64);
        e.mem
            .set_f32(fractions_out.addr() + 4 * hits as u32, fraction);
        e.mem
            .set_u32(indices_out.addr() + 4 * hits as u32, index as u32);
        hits += 1;
    }
    profile_record(e, PROFILE_END);
    hits
}
