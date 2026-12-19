use super::HkgpConvexHull;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ABS_MASK: u32 = 0x0101_7d10;

const ONES_VECTOR: u32 = 0x010c_7170;

const ZERO_VECTOR: u32 = 0x010c_7160;

fn add_lanes(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x + y)
}

fn fld(value: f32) -> f64 {
    f64::from(x87_quiet(value))
}

use crate::havok::convex_hulls::guard_mass_properties;

fn mul(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}

fn sub(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x - y)
}

type Vec4 = [f32; 4];

fn rcp_estimate(x: f32) -> f32 {
    engine_core::estimate::rcp(x)
}

use crate::havok::contacts::shufps;

fn unpckhps(a: Vec4, b: Vec4) -> Vec4 {
    [a[2], b[2], a[3], b[3]]
}

// Typed from 00d756a0
pub fn picks_the_row_of_the_largest_reciprocal(
    e: &mut Engine,
    this: Ptr<HkgpConvexHull>,
    out: Ptr,
) {
    guard_mass_properties(e, this, 0x00d7_571e);
    e.with_stack(0x40, |e, matrix| {
        e.with_stack(0x10, |e, vector| {
            typed_call!(
                FAMILY,
                0x00d7_5490,
                crate::havok::convex_hulls::copy_mass_properties(e, this.cast(), matrix, vector)
            );
            let v = load_vec(e, vector.addr());
            let ones = load_vec(e, ONES_VECTOR);
            let mixed = shufps(v, unpckhps(v, ones), 0xc4);
            let estimate: Vec4 = std::array::from_fn(|lane| rcp_estimate(mixed[lane]));
            let refined = sub(
                add_lanes(estimate, estimate),
                mul(mul(estimate, mixed), estimate),
            );
            let mask = load_bits(e, ABS_MASK);
            let absolute: Vec4 =
                std::array::from_fn(|lane| f32::from_bits(refined[lane].to_bits() & mask[lane]));
            store_vec(e, vector.addr(), absolute);
            let a = [fld(absolute[0]), fld(absolute[1]), fld(absolute[2])];
            let index = if a[1] > a[0] {
                if a[2] > a[1] {
                    2
                } else {
                    1
                }
            } else if a[2] > a[0] {
                2
            } else {
                0
            };
            let row3 = load_vec(e, matrix.addr() + 0x30);
            for word in 0..4 {
                let value = e.mem.u32(matrix.addr() + 0x10 * index + 4 * word);
                e.mem.set_u32(out.addr() + 4 * word, value);
            }
            let products = mul(load_vec(e, out.addr()), row3);
            let zero = e.mem.f32(ZERO_VECTOR);
            let offset = zero - sum3(products);
            e.mem
                .set_u32(out.addr() + 0xc, x87_quiet_bits(offset.to_bits()));
        });
    });
}

use crate::havok::box_contacts::hkpballgun_geometry::load_vec;

use crate::havok::box_contacts::hkpballgun_geometry::store_vec;

use crate::havok::bv_tree_agent3::zip_with;

fn load_bits(e: &Engine, addr: u32) -> [u32; 4] {
    std::array::from_fn(|lane| {
        e.mem
            .u32(addr + 4 * u32::try_from(lane).expect("four lanes"))
    })
}

fn sum3(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}
