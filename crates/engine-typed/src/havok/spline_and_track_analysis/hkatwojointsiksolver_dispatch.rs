use engine_core::prelude::*;
use engine_core::x87::x87_step;
type Vec4 = [f32; 4];

const HALF_F64: u32 = 0x0101_1588;

const IDENTITY_ROTATION: u32 = 0x010c_71b0;

const LOWER_BOUND: u32 = 0x010c_b650;

const UPPER_BOUND: u32 = 0x0109_deb0;

const HALF_F32: u32 = 0x0101_6248;

const THREE_F32: u32 = 0x0101_7718;

const ZERO_F32: u32 = 0x0101_1d78;

use crate::havok::animation_tracks::cross;

use crate::havok::animation_tracks::normalising_scale;

// Typed from 00cdb910
pub fn opposite_directions_are_left_to_the_other_function(
    e: &mut Engine,
    this: Ptr,
    t: f32,
    vector_a: u32,
    vector_b: u32,
) {
    let this = this.addr();
    let a = load_vec(e, vector_a);
    let b = load_vec(e, vector_b);
    let d = sum3(mul(b, a));
    let t64 = f64::from(t);
    let x = ((x87_step(1.0) - t64) + x87_step(t64) * f64::from(d)).single();
    let half = e.mem.f64(HALF_F64);
    let h = ((x87_step(1.0) + f64::from(x)) * half).single();
    if h <= 0.0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_2700,
            crate::havok::vector_geometry::perpendicular_unit_vector(
                e,
                crate::word_as(this),
                crate::word_as(vector_a)
            )
        );
        return;
    }
    if f64::from(d) < e.mem.f64(LOWER_BOUND) {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_2700,
            crate::havok::vector_geometry::perpendicular_unit_vector(
                e,
                crate::word_as(this),
                crate::word_as(vector_a)
            )
        );
        return;
    }
    if f64::from(d) > e.mem.f64(UPPER_BOUND) {
        let identity = load_bits(e, IDENTITY_ROTATION);
        store_bits(e, this, identity);
        return;
    }
    let root = crate::native::to_float(engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_6040, crate::crt::math::ci_sqrt(e,f64::from(h)); registers f64::from(h)).f64());
    let factor = ((x87_step(t64) * half) / f64::from(root)).single();
    let scaled = mul(cross(a, b), splat(factor));
    let rotation = [scaled[0], scaled[1], scaled[2], root];
    let squares = mul(rotation, rotation);
    let sum = (squares[3] + squares[1]) + (squares[2] + squares[0]);
    let zero = e.mem.f32(ZERO_F32);
    let three = e.mem.f32(THREE_F32);
    let half32 = e.mem.f32(HALF_F32);
    let scale = normalising_scale(sum, zero, half32, three);
    store_vec(e, this, mul(splat(scale), rotation));
}

use crate::havok::box_contacts::hkpballgun_geometry::load_vec;

use crate::havok::box_contacts::hkpballgun_geometry::store_vec;

use crate::havok::bv_tree_agent3::zip_with;

use crate::havok::maths::sum3;

fn load_bits(e: &Engine, addr: u32) -> [u32; 4] {
    std::array::from_fn(|lane| {
        e.mem
            .u32(addr + 4 * u32::try_from(lane).expect("four lanes"))
    })
}

use crate::havok::collision_builders::hkpbuildjacobianfromatoms_link::store_bits;

fn mul(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}

fn splat(value: f32) -> Vec4 {
    [value; 4]
}
