use super::hkpmeshweldingutility_convex_pairs::cross;
use super::hkpmeshweldingutility_convex_pairs::load;
use super::hkpmeshweldingutility_convex_pairs::normalizing_scale;
use super::hkpmeshweldingutility_convex_pairs::store;
use super::hkpmeshweldingutility_convex_pairs::sum3;
use super::hkpmeshweldingutility_dispatch::close3;
use engine_core::prelude::*;
const VERTEX_TOLERANCE: u32 = 0x0101_7d00;

type Lanes = [f32; 4];

const NORMAL_SIGN_MASK: u32 = 0x010c_4c00;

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

// Typed from 00ddcf60
pub fn both_points_on_a_vertex_needs_each_to_match_one(
    e: &mut Engine,
    result: Ptr,
    p: Ptr,
    q: Ptr,
    triangle: Ptr,
) -> Ptr {
    let tolerance = e.global::<f32>(VERTEX_TOLERANCE);
    let on_vertex = |e: &Engine, point: Ptr| {
        let point = load(e, point.addr());
        [0x20, 0x30, 0x40]
            .into_iter()
            .any(|offset| close3(load(e, triangle.addr() + offset), point, tolerance))
    };
    let both = on_vertex(e, p) && on_vertex(e, q);
    e.mem.set_u8(result.addr(), u8::from(both));
    result
}

// Typed from 00ddd940
pub fn the_prism_has_the_triangle_planes_and_three_side_planes(
    e: &mut Engine,
    out: Ptr,
    triangle: Ptr,
    margin: f32,
) -> Ptr {
    let t = triangle.addr();
    let (v0_at, v1_at, v2_at) = (t + 0x20, t + 0x30, t + 0x40);
    let o = out.addr();
    e.with_stack(0x10, |e, normal_buffer| {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00dd_d620,
            crate::havok::vector_geometry::normalise_edge_cross_product(
                e,
                crate::word_as(v0_at),
                crate::word_as(v1_at),
                crate::word_as(v2_at),
                crate::word_as(normal_buffer)
            )
        );
        let margin = -x87_quiet(margin);
        let (v0, v1, v2) = (load(e, v0_at), load(e, v1_at), load(e, v2_at));
        let n = load(e, normal_buffer.addr());
        let edge1 = sub(v1, v0);
        let edge0 = sub(v0, v2);
        let edge2 = sub(v2, v1);
        store(e, o, n);
        let distance = dot3(v0, n);
        e.mem.set_u32(
            o + 0xc,
            x87_store32(x87_sub(f64::from(margin), x87_m32(distance.to_bits()))),
        );
        let mask = load(e, NORMAL_SIGN_MASK);
        let flipped: Lanes =
            std::array::from_fn(|lane| f32::from_bits(n[lane].to_bits() ^ mask[lane].to_bits()));
        store(e, o + 0x10, flipped);
        let flipped_distance = dot3(flipped, v0);
        e.mem.set_u32(
            o + 0x1c,
            x87_store32(x87_sub(
                f64::from(margin),
                x87_m32(flipped_distance.to_bits()),
            )),
        );
        let sides = [(edge1, v0, 0x20u32), (edge2, v1, 0x30), (edge0, v2, 0x40)];
        for (edge, vertex, offset) in sides {
            let side = cross(edge, n);
            let scale = normalizing_scale(e, sum3(mul(side, side)));
            let scaled = mul(splat(scale), side);
            store(e, o + offset, scaled);
            let side_distance = dot3(scaled, vertex);
            e.mem.set_u32(
                o + offset + 0xc,
                x87_store32(x87_sub(f64::from(margin), x87_m32(side_distance.to_bits()))),
            );
        }
    });
    out
}
