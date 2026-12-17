use super::shared::load_vec4;
use super::shared::mul4_sse;
use super::shared::rounded;
use super::shared::shufps;
use super::shared::store_float;
use super::shared::sub4_sse;
use engine_core::prelude::*;
use engine_core::x87::rsqrt_estimate;
type Vec4 = [f32; 4];

const HALVES: u32 = 0x010c_71d0;

const THREES: u32 = 0x010c_71c0;

fn sum3_sse(v: Vec4) -> f32 {
    engine_core::sse::add(v[2], engine_core::sse::add(v[1], v[0]))
}

// Typed from 00e61e70
pub fn gives_inverse_edge_lengths_and_the_normal_length(e: &mut Engine, triangle: Ptr, out: Ptr) {
    let t = triangle.addr();
    let p2 = load_vec4(e, t + 0x20);
    let p0 = load_vec4(e, t);
    let p1 = load_vec4(e, t + 0x10);
    let a = sub4_sse(p0, p2);
    let b = sub4_sse(p2, p1);
    let c = sub4_sse(p1, p0);
    let first = mul4_sse(shufps(a, a, 0xc9), shufps(b, b, 0xd2));
    let second = mul4_sse(shufps(a, a, 0xd2), shufps(b, b, 0xc9));
    let normal = sub4_sse(second, first);
    let squares = [
        sum3_sse(mul4_sse(b, b)),
        sum3_sse(mul4_sse(a, a)),
        sum3_sse(mul4_sse(c, c)),
        sum3_sse(mul4_sse(normal, normal)),
    ];
    let slots = squares.map(|value| x87_quiet_bits(value.to_bits()));
    let lengths = slots.map(f32::from_bits);
    let threes = load_vec4(e, THREES);
    let halves = load_vec4(e, HALVES);
    let estimate = lengths.map(rsqrt_estimate);
    let times = mul4_sse(mul4_sse(estimate, lengths), estimate);
    let refined = mul4_sse(sub4_sse(threes, times), mul4_sse(halves, estimate));
    let o = out.addr();
    for (lane, value) in refined.iter().enumerate() {
        e.mem.set_u32(
            o + 4 * u32::try_from(lane).expect("index fits in a game word"),
            x87_quiet_bits(value.to_bits()),
        );
    }
    let product = rounded(x87_load32(slots[3]) * x87_load32(refined[3].to_bits()));
    e.mem.set_u32(o + 0x10, store_float(product));
}
