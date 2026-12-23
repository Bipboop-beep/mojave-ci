use crate::havok::animation_tracks::normalising_scale;
use crate::havok::box_contacts::hkpballgun_geometry::load_vec;
use crate::havok::box_contacts::hkpballgun_geometry::store_vec;
use crate::havok::capsule_triangle_agent::copy_vec;
use crate::havok::collision_builders::hkpbuildjacobianfromatoms_sweep::store_bits;
use crate::havok::mesh_pools::mul_ps as mulps;
use crate::havok::runtime_helpers::support_90_line_triangle_intersection_contact::cross;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

fn normalise_constants(e: &Engine) -> [f32; 3] {
    [
        e.mem.f32(ZERO_F32),
        e.mem.f32(THREE_F32),
        e.mem.f32(HALF_F32),
    ]
}

pub(in crate::havok) fn normalise_into(
    e: &mut Engine,
    constants: [f32; 3],
    source: u32,
    target: u32,
) {
    let [zero, three, half] = constants;
    let v = load_vec(e, source);
    let scale = normalising_scale(sum_of_three(mulps(v, v)), zero, half, three);
    store_vec(e, target, mulps(splat(scale), v));
}

pub(in crate::havok) fn set_identity_basis(e: &mut Engine, base: u32) {
    store_bits(e, base, [0; 4]);
    store_bits(e, base + 0x10, [0; 4]);
    store_bits(e, base + 0x20, [0; 4]);
    e.mem.set_u32(base, 0x3f80_0000);
    e.mem.set_u32(base + 0x14, 0x3f80_0000);
    e.mem.set_u32(base + 0x28, 0x3f80_0000);
}

pub(in crate::havok) fn write_perpendicular(e: &mut Engine, source: u32, target: u32) {
    let x = magnitude(e, source, 0);
    let y = magnitude(e, source, 1);
    let z = magnitude(e, source, 2);
    let (smallest, low, other) = if x > y { (y, 0, 1) } else { (x, 1, 0) };
    let high = if smallest > z { other } else { 2 };
    store_bits(e, target, [0; 4]);
    let moved = x87_quiet_bits(e.mem.u32(source + 4 * high));
    e.mem.set_u32(target + 4 * low, moved);
    let negated = x87_quiet_bits(e.mem.u32(source + 4 * low)) ^ 0x8000_0000;
    e.mem.set_u32(target + 4 * high, negated);
}

pub(in crate::havok) fn magnitude(e: &Engine, source: u32, lane: u32) -> f32 {
    f32::from_bits(x87_quiet_bits(e.mem.u32(source + 4 * lane)) & 0x7fff_ffff)
}

fn sum_of_three(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}

type Vec4 = [f32; 4];

const HALF_F32: u32 = 0x0101_6248;

const THREE_F32: u32 = 0x0101_7718;

const ZERO_F32: u32 = 0x0101_1d78;

const ORTHONORMAL_EPSILON: u32 = 0x0101_7d00;

const TRANSLATION_CONSTANT: u32 = 0x0126_7e30;

// Typed from 00d4e960
#[allow(clippy::too_many_arguments)]
pub fn hkp_wheel_constraint_data_set_in_body_space(
    e: &mut Engine,
    this: Ptr,
    pivot_a: u32,
    pivot_b: u32,
    first: u32,
    second: u32,
    axle: u32,
    third: u32,
) {
    let t = this.addr();
    copy_vec(e, pivot_a, t + 0x50);
    copy_vec(e, pivot_b, t + 0x90);
    set_identity_basis(e, t + 0x20);
    copy_vec(e, axle, t + 0x60);
    write_perpendicular(e, t + 0x60, t + 0x70);
    let constants = normalise_constants(e);
    normalise_into(e, constants, t + 0x70, t + 0x70);
    let perpendicular_cross = cross(load_vec(e, t + 0x60), load_vec(e, t + 0x70));
    store_vec(e, t + 0x80, perpendicular_cross);
    normalise_into(e, constants, first, t + 0xd0);
    normalise_into(e, constants, second, t + 0x100);
    copy_vec(e, t + 0x100, t + 0x140);
    write_perpendicular(e, t + 0xd0, t + 0xe0);
    normalise_into(e, constants, t + 0xe0, t + 0xe0);
    copy_vec(e, third, t + 0x110);
    normalise_into(e, constants, t + 0x110, t + 0x110);
    copy_vec(e, t + 0x110, t + 0x150);
    let upper = cross(load_vec(e, t + 0xd0), load_vec(e, t + 0xe0));
    store_vec(e, t + 0xf0, upper);
    let lower = cross(load_vec(e, t + 0x100), load_vec(e, t + 0x110));
    store_vec(e, t + 0x120, lower);
}

// Typed from 00d4eec0
pub fn hkp_wheel_constraint_data_is_valid(e: &mut Engine, this: Ptr, out: u32) -> u32 {
    let t = this.addr();
    e.with_stack(0x90, |e, frame| {
        let f = frame.addr();
        for row in 0..3u32 {
            copy_vec(e, t + 0xd0 + 0x10 * row, f + 0x08 + 0x10 * row);
            copy_vec(e, t + 0x100 + 0x10 * row, f + 0x48 + 0x10 * row);
        }
        for lane in 0..4u32 {
            let word = e.mem.u32(TRANSLATION_CONSTANT + 4 * lane);
            e.mem.set_u32(f + 0x38 + 4 * lane, word);
            e.mem.set_u32(f + 0x78 + 4 * lane, word);
        }
        let epsilon = x87_quiet_bits(e.mem.u32(ORTHONORMAL_EPSILON));
        let checks = [
            (t + 0x20, f + 7),
            (t + 0x60, f + 6),
            (f + 0x08, f + 4),
            (f + 0x48, f + 5),
        ];
        let mut valid = true;
        for (rotation, result_slot) in checks {
            let result = typed_call!(
                FAMILY,
                0x00cb_2e70,
                crate::havok::world_utilities::hkrotation_state::hk_rotation_is_orthonormal(
                    e,
                    Ptr::new(rotation),
                    result_slot,
                    f32::from_bits(epsilon)
                )
            );
            if e.mem.u8(result) == 0 {
                valid = false;
                break;
            }
        }
        if valid {
            valid = e.mem.f32(t + 0xa4) <= e.mem.f32(t + 0xa8);
        }
        e.mem.set_u8(out, u8::from(valid));
    });
    out
}

// Typed from 00d4f000
pub fn stores_the_atom_types(e: &mut Engine, this: Ptr) -> Ptr {
    let t = this.addr();
    e.mem.set_u16(t, 2);
    e.mem.set_u16(t + 0x90, 9);
    e.mem.set_u16(t + 0x9c, 8);
    e.mem.set_u16(t + 0xa8, 7);
    e.mem.set_u16(t + 0xac, 7);
    let start = t.wrapping_add(0xb0);
    let end = t.wrapping_add(0xb0);
    e.mem.set_u16(start, 4);
    e.mem.set_u16(t + 0x120, 0xc);
    if start < end {
        engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_61c0, crate::crt::mem::memset(e, crate::word_as(start), crate::word_as(0u32), crate::word_as(end.wrapping_sub(start))); words start, 0u32, end.wrapping_sub(start));
    }
    this
}

fn splat(value: f32) -> Vec4 {
    [value; 4]
}
