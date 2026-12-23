use super::hkpgsk_callback::st;
use super::hkpgsk_dispatch::ld;
use super::hkpgsk_dispatch::shufps;
use super::hkpgsk_geometry::andps;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ABS_MASK: u32 = 0x0101_7d10;

const BIG_FLOAT: u32 = 0x0104_da48;

const NEAR_ZERO: u32 = 0x010c_6090;

const TIE_FACTOR: u32 = 0x0102_90f8;

fn load_float(e: &Engine, at: u32) -> f32 {
    x87_quiet(e.mem.f32(at))
}

fn mask_at(e: &Engine, at: u32) -> [u32; 4] {
    [0, 4, 8, 12].map(|o| e.mem.u32(at + o))
}

fn movhlps(dst: Vec4, src: Vec4) -> Vec4 {
    [src[2], src[3], dst[2], dst[3]]
}

fn movlhps(dst: Vec4, src: Vec4) -> Vec4 {
    [dst[0], dst[1], src[0], src[1]]
}

fn sum3(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}

fn unpckhps(dst: Vec4, src: Vec4) -> Vec4 {
    [dst[2], src[2], dst[3], src[3]]
}

fn unpcklps(dst: Vec4, src: Vec4) -> Vec4 {
    [dst[0], src[0], dst[1], src[1]]
}

fn vadd(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] + b[i])
}

fn vmul(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] * b[i])
}

fn vsub(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] - b[i])
}

type Vec4 = [f32; 4];

// Typed from 00da8fb0
pub fn find_closest_triangle(e: &mut Engine, triangle: Ptr, point: Ptr, scale: f32) -> i32 {
    let tr = triangle.addr();
    let p1 = ld(e, tr + 0x10);
    let p0 = ld(e, tr);
    let p3 = ld(e, tr + 0x30);
    let p2 = ld(e, tr + 0x20);
    let d02 = vsub(p0, p2);
    let d30 = vsub(p3, p0);
    let d21 = vsub(p2, p1);
    let d10 = vsub(p1, p0);
    let d32 = vsub(p3, p2);
    let d31 = vsub(p3, p1);
    let d21_zxy = shufps(d21, d21, 0xd2);
    let d21_yzx = shufps(d21, d21, 0xc9);
    let d31_yzx = shufps(d31, d31, 0xc9);
    let d31_zxy = shufps(d31, d31, 0xd2);
    let a = vsub(vmul(d31_zxy, d21_yzx), vmul(d31_yzx, d21_zxy));
    let d32_yzx = shufps(d32, d32, 0xc9);
    let d32_zxy = shufps(d32, d32, 0xd2);
    let d02_zxy = shufps(d02, d02, 0xd2);
    let d02_yzx = shufps(d02, d02, 0xc9);
    let b = vsub(vmul(d32_zxy, d02_yzx), vmul(d32_yzx, d02_zxy));
    let d30_yzx = shufps(d30, d30, 0xc9);
    let d30_zxy = shufps(d30, d30, 0xd2);
    let d10_zxy = shufps(d10, d10, 0xd2);
    let d10_yzx = shufps(d10, d10, 0xc9);
    let q = ld(e, point.addr());
    let c = vsub(vmul(d30_zxy, d10_yzx), vmul(d30_yzx, d10_zxy));
    let apex = ld(e, tr + 0x30);
    let w = vmul([scale; 4], vsub(q, apex));
    let low = unpcklps(a, b);
    let high = unpckhps(a, b);
    let x5 = movlhps(low, c);
    let x4 = shufps(movhlps(x5, low), c, 0xd4);
    let part_y = vmul(shufps(w, w, 0x55), x4);
    let part_x = vmul(shufps(w, w, 0), x5);
    let part_z = vmul(shufps(high, c, 0xe4), shufps(w, w, 0xaa));
    let d = vadd(vadd(part_y, part_x), part_z);
    let d_squared = vmul(andps(d, mask_at(e, ABS_MASK)), d);
    let big = load_float(e, BIG_FLOAT);
    let mut ratios = [0f32; 3];
    for (i, v) in [a, b, c].into_iter().enumerate() {
        let squares = vmul(v, v);
        let length_squared = x87_load32(sum3(squares).to_bits());
        ratios[i] = if length_squared == 0.0 {
            big
        } else {
            f32::from_bits(x87_store32(x87_div(
                x87_m32(d_squared[i].to_bits()),
                length_squared,
            )))
        };
    }
    let ratios = ratios.map(x87_quiet);
    let (small, largest_of_two, mut index) = if ratios[1] < ratios[0] {
        (ratios[1], ratios[0], 0)
    } else {
        (ratios[0], ratios[1], 1)
    };
    let (second, largest) = if ratios[2] < largest_of_two {
        if ratios[2] < small {
            (small, largest_of_two)
        } else {
            (ratios[2], largest_of_two)
        }
    } else {
        index = 2;
        (largest_of_two, ratios[2])
    };
    if load_float(e, NEAR_ZERO) > largest {
        return -1;
    }
    if x87_mul(f64::from(second), f64::from_bits(e.mem.u64(TIE_FACTOR))) < f64::from(largest) {
        return index;
    }
    e.with_stack(0x10, |e, weights| {
        st(e, weights.addr(), d);
        typed_call!(
            FAMILY,
            0x00da_8390,
            crate::havok::gsk_contacts::hkpgsk_dispatch::find_closest_triangle_backup(
                e,
                triangle,
                point,
                Ptr::<()>::new(weights.addr())
            )
        )
    })
}
