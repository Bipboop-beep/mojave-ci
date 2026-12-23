use super::hkpboxshape_agent::move_mask;
use super::HkpBoxShape;
use crate::havok::box_contacts::hkpballgun_geometry::load_vec;
use crate::havok::box_contacts::hkpballgun_geometry::store_vec;
use crate::havok::caching_shape_phantom::profile_record;
use engine_core::prelude::*;
const PROFILE_BEGIN_BOX: u32 = 0x010c_70fc;

const PROFILE_END: u32 = 0x010c_41f8;

fn cast_ray_against_box(e: &mut Engine, this: Ptr<HkpBoxShape>, input: Ptr, output: Ptr) -> bool {
    let radius = e.get(this, HkpBoxShape::m_radius);
    let half = load_vec(e, this.addr() + HALF_EXTENTS);

    let reach: Vec4 = half.map(|extent| radius + extent);
    let negated: Vec4 = std::array::from_fn(|lane| {
        let mask = e
            .mem
            .u32(SIGN_MASK + 4 * u32::try_from(lane).expect("index fits in a game word"));
        f32::from_bits(reach[lane].to_bits() ^ mask)
    });
    let from = load_vec(e, input.addr() + RAY_FROM);
    let to = load_vec(e, input.addr() + RAY_TO);

    let from_high = move_mask(reach, from, |a, b| a <= b) & 7;
    let from_low = move_mask(from, negated, |a, b| a <= b) & 7;
    let to_high = move_mask(reach, to, |a, b| a <= b) & 7;
    let to_low = move_mask(to, negated, |a, b| a <= b) & 7;
    if (from_high & to_high) != 0 || (from_low & to_low) != 0 || (from_low | from_high) == 0 {
        return false;
    }

    let mut entry = 0.0f32;
    let mut exit = x87_quiet(e.mem.f32(output.addr() + OUT_HIT_FRACTION));
    let mut normal = [0.0f32; 4];
    let minus_one = x87_quiet(e.global::<f32>(MINUS_ONE));
    let mut sign = 1.0f32;

    let mut faces = to_high | from_high;
    let mut start_beyond = from_high;
    for pass in 0..2 {
        for axis in (0..3usize).rev() {
            let bit = 1u32 << axis;
            if faces & bit == 0 {
                continue;
            }

            let face = x87_load32(negated[axis].to_bits());
            let sign_ext = x87_load32(sign.to_bits());
            let from_prod = x87_mul(x87_load32(from[axis].to_bits()), sign_ext);
            let start_distance_bits = x87_store32(x87_add(from_prod, face));
            let start_distance = x87_load32(start_distance_bits);
            let to_prod = x87_mul(x87_load32(to[axis].to_bits()), sign_ext);
            let end_distance_bits = x87_store32(x87_add(face, to_prod));
            let end_distance = x87_load32(end_distance_bits);
            let fraction_bits = x87_store32(x87_div(
                start_distance,
                x87_sub(start_distance, end_distance),
            ));
            let fraction = f32::from_bits(x87_quiet_bits(fraction_bits));
            if start_beyond & bit != 0 {
                if fraction >= entry {
                    entry = fraction;
                    normal = [0.0; 4];
                    normal[axis] = sign;
                }
            } else {
                let above_exit = fraction > exit;
                if !above_exit {
                    exit = fraction;
                }
            }
            if exit < entry {
                return false;
            }
        }
        if pass == 0 {
            faces = to_low | from_low;
            start_beyond = from_low;
            sign = minus_one;
        }
    }

    let key_index = e.mem.u32(output.addr() + OUT_SHAPE_KEY_INDEX);
    e.mem.set_f32(output.addr() + OUT_HIT_FRACTION, entry);
    store_vec(e, output.addr() + OUT_NORMAL, normal);
    e.mem.set_u32(
        output
            .addr()
            .wrapping_add(key_index.wrapping_mul(4))
            .wrapping_add(OUT_SHAPE_KEYS),
        0xffff_ffff,
    );
    true
}

const HALF_EXTENTS: u32 = 0x20;

const MINUS_ONE: u32 = 0x0101_2054;

const OUT_HIT_FRACTION: u32 = 0x10;

const OUT_NORMAL: u32 = 0x00;

const OUT_SHAPE_KEYS: u32 = 0x20;

const OUT_SHAPE_KEY_INDEX: u32 = 0x40;

const RAY_FROM: u32 = 0x00;

const RAY_TO: u32 = 0x10;

const SIGN_MASK: u32 = 0x010c_44d0;

type Vec4 = [f32; 4];

// Typed from 00c9de40
pub fn hkp_box_shape_cast_ray_impl(
    e: &mut Engine,
    this: Ptr<HkpBoxShape>,
    result: Ptr,
    input: Ptr,
    output: Ptr,
) -> Ptr {
    profile_record(e, PROFILE_BEGIN_BOX);
    let hit = cast_ray_against_box(e, this, input, output);
    profile_record(e, PROFILE_END);
    e.mem.set_u8(result.addr(), u8::from(hit));
    result
}
