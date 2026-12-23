use super::hkpcollidecapsuleutil_callback::dot3;
use crate::havok::box_contacts::hkpballsocketchaindata_chain_jacobian::load_vec;
use crate::havok::box_contacts::hkpballsocketchaindata_chain_jacobian::store_vec;
use crate::havok::bv_tree_agent3::zip_with;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::{
    rsqrt_estimate, x87_add, x87_div, x87_load32, x87_load64, x87_mul, x87_mul_store32,
    x87_store32, x87_sub,
};
const BIAS_LOW: u32 = 0x0101_6978;

const BIAS_ONE: u32 = 0x010c_b448;

const FIRST_POINT: u32 = 0x20;

const FOURTH_LANE: u32 = 0x0101_7d00;

const FRAME_SIZE: u32 = 0x40;

const REGIONS: u32 = 0x010c_b438;

const SECOND_POINT: u32 = 0x30;

const SEGMENT_VERTICES: u32 = 0x010c_b440;

const SIGN_MASK: u32 = 0x010c_44d0;

const ZERO_VECTOR: u32 = 0x0126_7e30;

fn cross(a: Vec4, b: Vec4) -> Vec4 {
    let by_a = [b[2] * a[1], b[0] * a[2], b[1] * a[0], b[3] * a[3]];
    let by_b = [b[1] * a[2], b[2] * a[0], b[0] * a[1], b[3] * a[3]];
    zip_with(by_a, by_b, |x, y| x - y)
}

fn inverse_length(e: &Engine, sum: f32) -> f32 {
    let estimate = rsqrt_estimate(sum);
    if sum == e.mem.f32(ZERO) {
        0.0
    } else {
        (e.mem.f32(HALF) * estimate) * (e.mem.f32(THREE) - (sum * estimate) * estimate)
    }
}

fn segment_feature(e: &mut Engine, feature: u32, code: u32, own: u16, other: u16) {
    match code {
        4 => set_feature(e, feature, 1, [own, 0]),
        8 => set_feature(e, feature, 1, [other, 0]),
        _ => set_feature(e, feature, 2, [own, other]),
    }
}

fn sub(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x - y)
}

fn vertex(e: &Engine, triangle: u32, at: u32) -> u32 {
    triangle.wrapping_add_signed(i32::from(i8::from_ne_bytes([e.mem.u8(at)])) << 4)
}

fn word_of(e: &Engine, at: u32) -> u16 {
    u16::from_ne_bytes(i16::from(i8::from_ne_bytes([e.mem.u8(at)])).to_ne_bytes())
}

const HALF: u32 = 0x0101_6248;

const THREE: u32 = 0x0101_7718;

const ZERO: u32 = 0x0101_1d78;

fn set_feature(e: &mut Engine, feature: u32, count: u8, indices: [u16; 2]) {
    if feature == 0 {
        return;
    }
    e.mem.set_u8(feature, count);
    e.mem.set_u16(feature + 2, indices[0]);
    if count == 2 {
        e.mem.set_u16(feature + 4, indices[1]);
    }
}

type Vec4 = [f32; 4];

// Typed from 00cd7850
pub fn hkp_collide_triangle_util_closest_point_triangle(
    e: &mut Engine,
    point: Ptr,
    triangle: Ptr,
    cache: Ptr,
    out: Ptr,
    feature: Ptr,
) -> u32 {
    let (point, triangle, cache, out, feature) = (
        point.addr(),
        triangle.addr(),
        cache.addr(),
        out.addr(),
        feature.addr(),
    );
    if feature != 0 {
        e.mem.set_u8(feature, 0);
    }
    let to_first = sub(load_vec(e, triangle + 0x10), load_vec(e, point));
    let first_edge = sub(load_vec(e, triangle), load_vec(e, triangle + 0x10));
    let along_first = dot3(first_edge, to_first);
    let second_edge = sub(load_vec(e, triangle + 0x20), load_vec(e, triangle + 0x10));
    let along_second = dot3(second_edge, to_first);
    let cached = |e: &Engine, offset: u32| x87_load32(e.mem.u32(cache + offset));
    let (first, second) = (
        x87_load32(along_first.to_bits()),
        x87_load32(along_second.to_bits()),
    );
    let x_bits = x87_store32(x87_sub(
        x87_mul(cached(e, 8), second),
        x87_mul(cached(e, 4), first),
    ));
    let y_bits = x87_store32(x87_sub(
        x87_mul(first, cached(e, 8)),
        x87_mul(second, cached(e, 0)),
    ));
    let (x, y) = (x87_load32(x_bits), x87_load32(y_bits));
    let bias = x87_load64(e.mem.f64(BIAS_LOW).to_bits());
    let one = x87_load64(e.mem.f64(BIAS_ONE).to_bits());
    let lanes: Vec4 = [
        f32::from_bits(x87_store32(x87_add(x, bias))),
        f32::from_bits(x87_store32(x87_sub(x87_sub(one, x), y))),
        f32::from_bits(x87_store32(x87_add(y, bias))),
        engine_core::x87::x87_quiet(e.mem.f32(FOURTH_LANE)),
    ];
    let mask: u32 = (0..4)
        .filter(|&lane| {
            e.mem
                .f32(ZERO_VECTOR + 4 * u32::try_from(lane).expect("index fits in a game word"))
                < lanes[lane]
        })
        .map(|lane| 1u32 << lane)
        .sum::<u32>()
        & 7;
    if mask == 7 {
        let normal = cross(first_edge, second_edge);
        store_vec(e, out, normal);
        let scale = e.mem.f32(cache + 0xc);
        let scaled = normal.map(|lane| scale * lane);
        let side = engine_core::x87::x87_quiet(dot3(to_first, scaled));
        e.mem.set_f32(out + 0x10, side);
        store_vec(e, out, scaled);
        if 0.0 < side {
            let mask = load_vec(e, SIGN_MASK);
            let turned = zip_with(scaled, mask, |lane, bits| {
                f32::from_bits(lane.to_bits() ^ bits.to_bits())
            });
            store_vec(e, out, turned);
        } else {
            e.mem.set_f32(out + 0x10, -side);
        }
        if feature != 0 {
            e.mem.set_u8(feature, 3);
            for (n, index) in [0u16, 1, 2].into_iter().enumerate() {
                e.mem.set_u16(
                    feature + 2 + 2 * u32::try_from(n).expect("index fits in a game word"),
                    index,
                );
            }
        }
        return 0;
    }
    let region = e.mem.u8(REGIONS + mask) as i8 as i32;
    if region < 0 {
        let edge = (region + 8) as u32;
        let end_vertex = vertex(e, triangle, SEGMENT_VERTICES + edge);
        let start_vertex = vertex(e, triangle, SEGMENT_VERTICES + 2 + edge);
        let near = word_of(e, SEGMENT_VERTICES + edge);
        let far = word_of(e, SEGMENT_VERTICES + 2 + edge);
        return e.with_stack(FRAME_SIZE, |e, frame| {
            let closest_at = frame.addr() + FIRST_POINT;
            let code = typed_call!(
                FAMILY,
                0x00d2_30e0,
                crate::havok::vector_geometry::line_segment_closest_point(
                    e,
                    Ptr::new(point),
                    Ptr::new(start_vertex),
                    Ptr::new(end_vertex),
                    Ptr::new(closest_at)
                )
            );
            segment_feature(e, feature, code, near, far);
            let difference = sub(load_vec(e, point), load_vec(e, closest_at));
            let squared = dot3(difference, difference);
            let factor = inverse_length(e, squared);
            store_vec(e, out, difference.map(|lane| lane * factor));
            e.mem
                .set_f32(out + 0x10, engine_core::x87::x87_quiet(squared * factor));
            1
        });
    }
    let own = region as u32;
    let start = triangle + (own << 4);
    let first_end = vertex(e, triangle, SEGMENT_VERTICES + 2 + own);
    let second_end = vertex(e, triangle, SEGMENT_VERTICES + own);
    e.with_stack(FRAME_SIZE, |e, frame| {
        let frame = frame.addr();
        let first_code = typed_call!(
            FAMILY,
            0x00d2_30e0,
            crate::havok::vector_geometry::line_segment_closest_point(
                e,
                Ptr::new(point),
                Ptr::new(start),
                Ptr::new(first_end),
                Ptr::new(frame + FIRST_POINT)
            )
        );
        let second_code = typed_call!(
            FAMILY,
            0x00d2_30e0,
            crate::havok::vector_geometry::line_segment_closest_point(
                e,
                Ptr::new(point),
                Ptr::new(second_end),
                Ptr::new(start),
                Ptr::new(frame + SECOND_POINT)
            )
        );
        let from_first = sub(load_vec(e, point), load_vec(e, frame + FIRST_POINT));
        let from_second = sub(load_vec(e, point), load_vec(e, frame + SECOND_POINT));
        let first_squared = engine_core::x87::x87_quiet(dot3(from_first, from_first));
        let second_squared = engine_core::x87::x87_quiet(dot3(from_second, from_second));
        let first_wins = second_squared > first_squared;
        let (squared, difference) = if first_wins {
            let other = word_of(e, SEGMENT_VERTICES + 2 + own);
            segment_feature(
                e,
                feature,
                first_code,
                u16::from_le_bytes([own.to_le_bytes()[0], own.to_le_bytes()[1]]),
                other,
            );
            (first_squared, from_first)
        } else {
            let other = word_of(e, SEGMENT_VERTICES + own);
            segment_feature(
                e,
                feature,
                second_code,
                u16::from_le_bytes([own.to_le_bytes()[0], own.to_le_bytes()[1]]),
                other,
            );
            (second_squared, from_second)
        };
        let root_ret = engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_6040, crate::crt::math::ci_sqrt(e,f64::from(squared)); registers f64::from(squared));
        let root_bits = x87_store32(root_ret.st0);
        let inverse_bits = x87_store32(x87_div(1.0, x87_load32(root_bits)));
        let inverse = f32::from_bits(inverse_bits);
        e.mem
            .set_u32(out + 0x10, x87_mul_store32(squared.to_bits(), inverse_bits));
        store_vec(e, out, difference.map(|lane| inverse * lane));
        1
    })
}
