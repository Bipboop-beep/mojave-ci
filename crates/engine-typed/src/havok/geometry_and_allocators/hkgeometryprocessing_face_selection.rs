use crate::havok::FAMILY;
use crate::native::{Main24, Real};
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::x87_step;
const HALF_PI_DOUBLE: u32 = 0x0103_0f38;

const MINUS_ONE_FLOAT: u32 = 0x0101_2054;

const THREE_DOUBLE: u32 = 0x0102_1928;

const TWO_DOUBLE: u32 = 0x0101_1590;

const ZERO_SCALAR: u32 = 0x0101_1d78;

fn store_vec4(e: &mut Engine, at: u32, v: Vec4) {
    for (i, lane) in v.into_iter().enumerate() {
        e.mem.set_u32(
            at + 4 * u32::try_from(i).expect("one of four lanes"),
            lane.to_bits(),
        );
    }
}

type Vec4 = [f32; 4];

const ANGLE_DIVISOR_DOUBLE: u32 = 0x0101_ff40;

const HALF_DOUBLE: u32 = 0x0101_1588;

const ONE_DOUBLE: u32 = 0x0101_2070;

const ONE_FLOAT: u32 = 0x0101_2068;

const PARALLEL_EPSILON: u32 = 0x0104_da4c;

const REFINE_HALF: u32 = 0x0101_6248;

const REFINE_THREE: u32 = 0x0101_7718;

const THIRD_SCALAR: u32 = 0x0106_c2e0;

const ZERO_VECTOR: u32 = 0x010c_7160;

fn add4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] + b[i])
}

use crate::havok::mesh_geometry::compare_flags;

fn edge_term(x: Vec4, y: Vec4, normal: Vec4) -> f32 {
    sum3(mul4(
        sub4(
            mul4(rotate_d2(x), rotate_c9(y)),
            mul4(rotate_c9(x), rotate_d2(y)),
        ),
        normal,
    ))
}

pub(in crate::havok) fn float_to_x87(value: f32) -> f64 {
    let bits = super::quiet_bits(value.to_bits());
    if f32::from_bits(bits).is_nan() {
        let sign = u64::from(bits >> 31) << 63;
        f64::from_bits(sign | 0x7ff0_0000_0000_0000 | (u64::from(bits & 0x007f_ffff) << 29))
    } else {
        f64::from(value)
    }
}

use crate::havok::gsk_contacts::hkpgsk_dispatch::ld as load_vec4;

fn mul4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] * b[i])
}

use crate::havok::mesh_geometry::refined_inverse_length;

fn rotate_c9(v: Vec4) -> Vec4 {
    shufps(v, v, 0xc9)
}

fn rotate_d2(v: Vec4) -> Vec4 {
    shufps(v, v, 0xd2)
}

fn sub4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] - b[i])
}

use crate::havok::maths::sum3;

use crate::havok::debug_display_helpers::support_99_a_difference_exactly_at_the_limit_counts_as_different_vector::test_parity_even;

pub(in crate::havok) fn triangle_normal(ab: Vec4, ac: Vec4) -> Vec4 {
    sub4(
        mul4(rotate_d2(ac), rotate_c9(ab)),
        mul4(rotate_c9(ac), rotate_d2(ab)),
    )
}

use crate::havok::mesh_geometry::geometry_shufps as shufps;

const LARGEST_DISTANCE: u32 = 0x0104_da48;

/// A float store and its reload: the value rounded to a float.
fn kept(v: Main24) -> Main24 {
    Main24::load(v.store())
}

// Typed from 00de9650
pub fn square_to_direction(e: &mut Engine, input: u32, out: u32) {
    let load = |e: &Engine, at: u32| Main24::load(e.mem.u32(at));
    let one = Main24::ONE;
    let two = Main24::narrow(e.mem.f64(TWO_DOUBLE));
    let minus_one = load(e, MINUS_ONE_FLOAT);
    // Every step rounds at the thread's precision, and the kept values to a float as well.
    let x = kept(load(e, input) * two - one);
    let y = kept(load(e, input + 4) * two - one);
    let sum = kept(y + x);
    let difference = kept(y - x);
    // Fold each quadrant at its diagonal. The radius is stored before division.
    let (radius, sign, ratio) = if y >= Main24::ZERO {
        if x >= Main24::ZERO {
            if sum <= one {
                (sum, one, y / sum)
            } else {
                let r = kept(two - sum);
                (r, minus_one, (one - x) / r)
            }
        } else if difference <= one {
            (difference, one, one - x / difference)
        } else {
            let r = kept(two - difference);
            (r, minus_one, (one - y) / r + one)
        }
    } else if x < Main24::ZERO {
        if sum >= minus_one {
            let r = -sum;
            (r, one, two - y / r)
        } else {
            let r = kept(sum + two);
            (r, minus_one, (x + one) / r + two)
        }
    } else {
        let three = Main24::narrow(e.mem.f64(THREE_DOUBLE));
        if difference >= minus_one {
            let r = -difference;
            (r, one, x / r + three)
        } else {
            let r = kept(difference + two);
            (r, minus_one, (y + one) / r + three)
        }
    };
    let angle = if radius == Main24::ZERO {
        0.0
    } else {
        kept(kept(ratio) * Main24::narrow(e.mem.f64(HALF_PI_DOUBLE))).wide()
    };
    let square = kept(radius * radius);
    let argument = kept(two - square).wide();
    let returned = |v: Ret| kept(Main24::narrow(v.f64()));
    let root = returned(
        engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_6040, crate::crt::math::ci_sqrt(e,argument); registers argument),
    );
    let length = kept(root * radius);
    let cosine = returned(
        engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_9f70, crate::crt::trig::ci_cos(e,angle); registers angle),
    );
    let cosine_term = (cosine * length).store();
    let sine = returned(
        engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_a0a0, crate::crt::trig::ci_sin(e,angle); registers angle),
    );
    let sine_term = (sine * length).store();
    let third = ((one - square) * sign).store();
    let last = e.mem.f32(ZERO_SCALAR);
    store_vec4(
        e,
        out,
        [
            f32::from_bits(cosine_term),
            f32::from_bits(sine_term),
            f32::from_bits(third),
            last,
        ],
    );
}

// Typed from 00de98c0
pub fn direction_to_square(e: &mut Engine, input: u32, out: u32) {
    let load = |e: &Engine, at: u32| Main24::load(e.mem.u32(at));
    let one = Main24::ONE;
    let one_double = Main24::narrow(e.mem.f64(ONE_DOUBLE));
    let two = Main24::narrow(e.mem.f64(TWO_DOUBLE));
    let minus_one = load(e, MINUS_ONE_FLOAT);
    let y = super::quiet(e.mem.f32(input + 4));
    let x_coordinate = super::quiet(e.mem.f32(input));
    let angle = Main24::narrow(f64::from(engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_ff80, crate::havok::matrix_and_memory_ops::hkmathtypes_computation::hk_math_atan2f_approximation(e,crate::word_as(y),crate::word_as(x_coordinate)); registers y, x_coordinate).f32()));
    let a = kept((angle + angle) / Main24::narrow(e.mem.f64(ANGLE_DIVISOR_DOUBLE)));
    let z = load(e, input + 8);
    let lower = z < Main24::ZERO;
    let squared = kept(if lower { z + one_double } else { one - z }).wide();
    let radius = kept(Main24::narrow(engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_6040, crate::crt::math::ci_sqrt(e,squared); registers squared).f64()));
    // The second coordinate uses the first stored float in the lower hemisphere.
    let (u, v) = if lower {
        if a >= Main24::ZERO {
            if a <= one {
                let u = kept(one - a * radius);
                (u, kept(two - radius - u))
            } else {
                let u = kept((two - a) * radius - one_double);
                (u, kept(two - radius + u))
            }
        } else if a >= minus_one {
            let u = kept(a * radius + one_double);
            (u, kept(radius - two + u))
        } else {
            let u = kept((a + two) * radius - one_double);
            (u, kept(radius - two - u))
        }
    } else if a >= Main24::ZERO {
        if a < one {
            let v = kept(a * radius);
            (kept(radius - v), v)
        } else {
            let v = kept((two - a) * radius);
            (kept(v - radius), v)
        }
    } else if a > minus_one {
        let v = kept(a * radius);
        (kept(radius + v), v)
    } else {
        let v = kept((a + two) * -radius);
        (kept(-(radius + v)), v)
    };
    let half = Main24::narrow(e.mem.f64(HALF_DOUBLE));
    let first = ((u + one) * half).store();
    let second = ((one + v) * half).store();
    let zero = e.mem.f32(ZERO_SCALAR);
    store_vec4(
        e,
        out,
        [f32::from_bits(first), f32::from_bits(second), zero, zero],
    );
}

// Typed from 00de9f10
pub fn hk_geometry_processing_squared_distance_from_point_to_triangle(
    e: &mut Engine,
    point: u32,
    a: u32,
    b: u32,
    c: u32,
    out: u32,
    barycentric: u32,
) -> f32 {
    let va = load_vec4(e, a);
    let vb = load_vec4(e, b);
    let vc = load_vec4(e, c);
    let ac = sub4(vc, va);
    let ab = sub4(vb, va);
    let normal = triangle_normal(ab, ac);
    let squared = sum3(mul4(normal, normal));
    let zero = e.mem.f32(ZERO_SCALAR);
    let inverse = refined_inverse_length(
        squared,
        zero,
        e.mem.f32(REFINE_HALF),
        e.mem.f32(REFINE_THREE),
    );
    let vp = load_vec4(e, point);
    let unit = mul4([inverse; 4], normal);
    let offset = e.mem.f32(ZERO_VECTOR) - sum3(mul4(unit, va));
    let offset_lane = super::quiet(offset);
    let plane = [unit[0], unit[1], unit[2], offset_lane];
    let plane_sum = {
        let products = mul4(plane, vp);
        let low = products[1] + products[0];
        (products[2] + low) + plane[3]
    };
    let negative = -super::quiet(plane_sum);
    let projected = add4(mul4([negative; 4], plane), vp);
    let a_q = sub4(va, projected);
    let b_q = sub4(vb, projected);
    let c_q = sub4(vc, projected);
    let edge_terms = [
        edge_term(b_q, a_q, plane),
        edge_term(c_q, b_q, plane),
        edge_term(a_q, c_q, plane),
    ];
    let inside = edge_terms.iter().all(|term| 0.0 < float_to_x87(*term));
    if inside {
        store_vec4(e, out, plane);
        if barycentric != 0 {
            let area = |left: Vec4, right: Vec4| {
                let cross = sub4(
                    mul4(rotate_d2(left), rotate_c9(right)),
                    mul4(rotate_c9(left), rotate_d2(right)),
                );
                sum3(mul4(cross, cross)).sqrt()
            };
            // The lanes are [|cq x bq|, |cq x aq|, |bq x aq|, 0].
            let weights = [area(c_q, b_q), area(a_q, c_q), area(b_q, a_q), zero];
            let total = sum3(weights);
            let epsilon = super::quiet(e.mem.f32(PARALLEL_EPSILON));
            let flags = compare_flags(float_to_x87(epsilon), float_to_x87(total));
            if !test_parity_even(flags, 5) {
                let inverse = e.mem.f32(ONE_FLOAT) / total;
                store_vec4(e, barycentric, mul4([inverse; 4], weights));
            } else {
                let third = e.mem.f32(THIRD_SCALAR);
                store_vec4(e, barycentric, [third, third, third, zero]);
            }
        }
        if plane_sum < 0.0 {
            let minus_one = [e.mem.f32(MINUS_ONE_FLOAT); 4];
            let flipped = mul4(minus_one, load_vec4(e, out));
            store_vec4(e, out, flipped);
        }
        return super::quiet(plane_sum * plane_sum);
    }
    // Outside: the closest point on each edge (the exe keeps the three parameters at
    // words of its frame and the three squared distances next to them).
    e.with_stack(0x60, |e, frame| {
        let base = frame.addr();
        let edges = [
            (a, b, 0x10u32, 0x30u32),
            (b, c, 0x14, 0x40),
            (c, a, 0x18, 0x50),
        ];
        let mut squared_distances = [0.0f32; 3];
        for (index, (from, to, fraction, vector)) in edges.into_iter().enumerate() {
            let distance = typed_call!(
                FAMILY,
                0x00de_9e10,
                crate::havok::vector_geometry::project_origin_onto_segment(
                    e,
                    point,
                    from,
                    to,
                    base + vector,
                    base + fraction
                )
            );
            squared_distances[index] = crate::native::to_float(float_to_x87(distance));
        }
        let [d1, d2, d3] = squared_distances.map(float_to_x87);
        let closest = if (compare_flags(d2, d1) & 0x41) != 0 {
            if (compare_flags(d3, d2) & 0x41) == 0 {
                1
            } else {
                2
            }
        } else if (compare_flags(d3, d1) & 0x41) != 0 {
            2
        } else {
            0
        };
        let offset_vector = load_vec4(
            e,
            base + 0x30 + 0x10 * u32::try_from(closest).expect("one of three edges"),
        );
        store_vec4(e, out, offset_vector);
        if barycentric != 0 {
            let zero = e.mem.f32(ZERO_SCALAR);
            let fraction = |e: &Engine, slot: u32| e.mem.f32(base + slot);
            let complement = |value: f32| crate::native::to_float(1.0 - float_to_x87(value));
            let weights = match closest {
                2 => {
                    let t = fraction(e, 0x18);
                    Some([t, zero, complement(t), zero])
                }
                1 => {
                    let t = fraction(e, 0x14);
                    Some([zero, complement(t), t, zero])
                }
                0 => {
                    let t = fraction(e, 0x10);
                    Some([complement(t), t, zero, zero])
                }
                _ => None,
            };
            if let Some(weights) = weights {
                store_vec4(e, barycentric, weights);
            }
        }
        super::quiet(squared_distances[closest])
    })
}

// Typed from 00dea450
pub fn segment_distance(
    e: &mut Engine,
    a: u32,
    b: u32,
    c: u32,
    d: u32,
    along_ab: u32,
    along_cd: u32,
) -> f32 {
    let va = load_vec4(e, a);
    let vb = load_vec4(e, b);
    let vc = load_vec4(e, c);
    let vd = load_vec4(e, d);
    let e1 = sub4(vd, vc);
    let w0 = sub4(vc, va);
    let d1 = sub4(vb, va);
    let b_dot = sum3(mul4(e1, d1));
    let p_dot = sum3(mul4(w0, d1));
    let q_dot = sum3(mul4(e1, w0));
    let a_dot = sum3(mul4(d1, d1));
    let e_dot = sum3(mul4(e1, e1));
    // Round the determinant and numerator separately before dividing.
    let a64 = f64::from(a_dot);
    let b64 = f64::from(b_dot);
    let denominator = (x87_step(a64) * f64::from(e_dot) - x87_step(b64) * b64).single();
    if denominator.abs().partial_cmp(&e.mem.f32(PARALLEL_EPSILON))
        != Some(std::cmp::Ordering::Greater)
    {
        e.mem.set_f32(along_cd, 0.0);
        e.mem.set_f32(along_ab, 0.0);
        return super::quiet(e.mem.f32(LARGEST_DISTANCE));
    }
    let numerator = (x87_step(a64) * f64::from(q_dot) - x87_step(b64) * f64::from(p_dot)).single();
    let stored_s =
        crate::native::to_float(-f64::from(numerator) / f64::from(denominator)).clamp(0.0, 1.0);
    e.mem.set_f32(along_cd, stored_s);
    let moved = mul4([stored_s; 4], e1);
    let q_point = add4(moved, vc);
    let to_q = sub4(va, q_point);
    let f = sum3(mul4(to_q, d1));
    let t_unclamped = e.mem.f32(ZERO_VECTOR) - f / a_dot;
    let stored_t = super::quiet(t_unclamped).clamp(0.0, 1.0);
    e.mem.set_f32(along_ab, stored_t);
    let p_point = add4(mul4([stored_t; 4], d1), va);
    let gap = sub4(p_point, q_point);
    super::quiet(sum3(mul4(gap, gap)).sqrt())
}
