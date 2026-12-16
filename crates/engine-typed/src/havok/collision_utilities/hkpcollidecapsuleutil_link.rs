use engine_core::prelude::*;
use engine_core::x87::rsqrt_estimate;
const EPSILON: f32 = 1.192_092_9e-7;

const FIFTH: f64 = 0.200_000_002_980_232_24;

const TWO_POW_MINUS_20: f64 = 9.536_743_164_062_5e-7;

fn dot3(a: Vec4, b: Vec4) -> f32 {
    let p = [a[0] * b[0], a[1] * b[1], a[2] * b[2]];
    p[2] + (p[1] + p[0])
}

fn load(e: &Engine, at: u32) -> Vec4 {
    [
        e.mem.f32(at),
        e.mem.f32(at + 4),
        e.mem.f32(at + 8),
        e.mem.f32(at + 12),
    ]
}

fn negate(v: Vec4) -> Vec4 {
    v.map(|lane| f32::from_bits(lane.to_bits() ^ 0x8000_0000))
}

fn normalize_estimate(v: Vec4) -> Vec4 {
    let sum = dot3(v, v);
    let estimate = rsqrt_estimate(sum);
    let factor = if sum == 0.0 {
        0.0
    } else {
        (0.5 * estimate) * (3.0 - (sum * estimate) * estimate)
    };
    v.map(|lane| factor * lane)
}

fn scaled_add(scale: f32, direction: Vec4, base: Vec4) -> Vec4 {
    [
        scale * direction[0] + base[0],
        scale * direction[1] + base[1],
        scale * direction[2] + base[2],
        scale * direction[3] + base[3],
    ]
}

fn store(e: &mut Engine, at: u32, value: Vec4) {
    for (lane, component) in value.into_iter().enumerate() {
        e.mem.set_f32(
            at + 4 * u32::try_from(lane).expect("index fits in a game word"),
            component,
        );
    }
}

fn sub(a: Vec4, b: Vec4) -> Vec4 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]]
}

type Vec4 = [f32; 4];

// Typed from 00cd58b0
pub fn hk_collide_capsule_util_manifold_caps_vs_caps(
    e: &mut Engine,
    capsule_a: Ptr,
    radius_a: f32,
    capsule_b: Ptr,
    radius_b: f32,
    out: Ptr,
) -> u32 {
    if crate::native::float_precision() {
        manifold::<crate::native::Main24>(e, capsule_a, radius_a, capsule_b, radius_b, out)
    } else {
        manifold::<f64>(e, capsule_a, radius_a, capsule_b, radius_b, out)
    }
}

fn axis_determinant<R: crate::native::Real>(uuvv: R, uv: R) -> f32 {
    f32::from_bits((uuvv - uv * uv).store())
}

fn manifold<R: crate::native::Real>(
    e: &mut Engine,
    capsule_a: Ptr,
    radius_a: f32,
    capsule_b: Ptr,
    radius_b: f32,
    out: Ptr,
) -> u32 {
    let wide = |v: f32| R::load(v.to_bits());
    let stored = |v: R| f32::from_bits(v.store());
    let a_start = load(e, capsule_a.addr());
    let a_end = load(e, capsule_a.addr() + 0x10);
    let b_start = load(e, capsule_b.addr());
    let b_end = load(e, capsule_b.addr() + 0x10);
    let out = out.addr();

    let mut v = sub(b_end, b_start);
    let mut u = sub(a_end, a_start);
    let mut uv = x87_quiet(dot3(v, u));
    // Axis A is walked so that the two directions do not point apart.
    let (start, end) = if uv < 0.0 {
        uv = x87_quiet(-uv);
        u = negate(u);
        (a_end, a_start)
    } else {
        (a_start, a_end)
    };
    let r = sub(b_start, start);
    let ur = dot3(r, u);
    let vr = dot3(r, v);
    let uu = dot3(u, u);
    let vv = dot3(v, v);
    let (uv_d, ur_d, vr_d, uu_d, vv_d) = (wide(uv), wide(ur), wide(vr), wide(uu), wide(vv));
    let uuvv = vv_d * uu_d;
    let determinant = axis_determinant(uuvv, uv_d);
    let den = x87_quiet(determinant.abs());
    let den_d = wide(den);
    let num = stored(vv_d * ur_d - uv_d * vr_d);
    let num_d = wide(num);

    let mut status: u32;
    let mut s: f32;
    if num_d * den_d >= den_d * den_d {
        s = 1.0;
        status = 1;
    } else if num <= 0.0 {
        s = 0.0;
        status = 2;
    } else {
        let magnitude = x87_quiet(stored(uuvv).abs());
        let threshold = stored((uv_d * uv_d + wide(magnitude)) * R::narrow(TWO_POW_MINUS_20));
        if threshold < den {
            s = stored(num_d / den_d);
            status = 0;
        } else {
            s = 1.0;
            status = 1;
        }
    }

    // The parameter on B: its own clamps replace the status bits when it leaves 0..1.
    let w = stored(uv_d * wide(s) - vr_d);
    let t: f32;
    let mut clamped_t = true;
    if w >= vv {
        status = 4;
        t = 1.0;
    } else if w <= 0.0 {
        status = 8;
        t = 0.0;
    } else {
        t = stored(wide(w) / vv_d);
        clamped_t = false;
    }
    if clamped_t {
        let projected = stored(uv_d * wide(t) + ur_d);
        if projected <= 0.0 {
            status |= 2;
            s = 0.0;
        } else if uu <= projected {
            status |= 1;
            s = 1.0;
        } else {
            s = stored(wide(projected) / uu_d);
        }
    }

    let radius_sum = stored(wide(radius_a) + wide(radius_b));
    let on_a = scaled_add(s, u, start);
    let on_b = scaled_add(t, v, b_start);
    let difference = sub(on_a, on_b);
    let previous_gap = x87_quiet(e.mem.f32(out + 0x1c));
    let min_gap = if previous_gap < EPSILON {
        EPSILON
    } else {
        previous_gap
    };
    let distance = x87_quiet(dot3(difference, difference).sqrt());
    store(e, out + 0x10, difference);
    let inverse = stored(R::ONE / wide(distance));
    let gap = stored(wide(distance) - wide(radius_sum));

    if !(min_gap)
        .partial_cmp(&(gap))
        .is_some_and(|order| order.is_gt())
    {
        // Far enough apart: the normal is the scaled difference and the gap is stored.
        let scaled = difference.map(|lane| inverse * lane);
        store(e, out + 0x10, scaled);
        e.mem.set_f32(out + 0x1c, gap);
        return status;
    }
    let mut distance = distance;
    if EPSILON > distance {
        // The axes touch: the normal is any perpendicular of the direction of A.
        distance = 0.0;
        let magnitude = [u[0].abs(), u[1].abs(), u[2].abs()];
        // `pair` is the axis index swapped with the smallest-magnitude one (0 or 1), `other`
        // the component the perpendicular is built from (2 unless it is the smallest).
        let (pair, other, smallest) = if magnitude[0] > magnitude[1] {
            (0usize, 1usize, magnitude[1])
        } else {
            (1, 0, magnitude[0])
        };
        let third = if magnitude[2] < smallest { other } else { 2 };
        let mut normal = [0.0f32; 4];
        normal[pair] = x87_quiet(u[third]);
        normal[third] = x87_quiet(-u[pair]);
        store(e, out + 0x10, normalize_estimate(normal));
    } else {
        let scaled = difference.map(|lane| inverse * lane);
        store(e, out + 0x10, scaled);
    }
    let depth = x87_quiet(stored(wide(radius_b) - wide(distance)));
    let normal = load(e, out + 0x10);
    e.mem.set_f32(out + 0x1c, gap);
    store(e, out, scaled_add(depth, normal, on_a));
    if R::narrow(FIFTH) * uu_d * vv_d < den_d {
        return status;
    }

    // The overlap of almost parallel axes: a contact at each end of the shorter stretch.
    let inverse_product = stored(R::ONE / uuvv);
    let f3 = stored(wide(inverse_product) * vv_d);
    let f2 = stored(wide(inverse_product) * uu_d);
    let mut nvr = x87_quiet(-vr);
    let mut ur_loop = x87_quiet(ur);
    let mut s_point = start;
    let mut b_point = b_start;
    let mut slot = out + 0x20;
    for iteration in 0..2 {
        let mask = if iteration == 0 { 10 } else { 5 };
        if status & mask == 0 {
            'contact: {
                let mut s_side = false;
                if nvr > 0.0 {
                    if vv < nvr {
                        break 'contact;
                    }
                    if ur_loop > 0.0 {
                        if uu < ur_loop {
                            break 'contact;
                        }
                        let (ur_d, nvr_d) = (wide(ur_loop), wide(nvr));
                        s_side = ur_d * ur_d * wide(f3) < nvr_d * nvr_d * wide(f2);
                    }
                    if !s_side {
                        let step = stored(wide(nvr) * wide(f2));
                        b_point = scaled_add(step, v, b_point);
                    }
                } else if ur_loop > 0.0 {
                    if uu < ur_loop {
                        break 'contact;
                    }
                    s_side = true;
                }
                if s_side {
                    let step = stored(wide(ur_loop) * wide(f3));
                    s_point = scaled_add(step, u, s_point);
                }

                let offset = sub(s_point, b_point);
                let squared = dot3(offset, offset);
                let slot_gap = x87_quiet(e.mem.f32(slot + 0x1c));
                let limit = stored(wide(slot_gap) + wide(radius_sum));
                let limit_squared = stored(wide(limit) * wide(limit));
                if !(limit_squared)
                    .partial_cmp(&(squared))
                    .is_some_and(|order| order.is_gt())
                {
                    break 'contact;
                }
                let root = engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_6040, crate::crt::math::ci_sqrt(e,f64::from(squared)); registers f64::from(squared)).f32();
                let normal = if EPSILON < squared {
                    normalize_estimate(offset)
                } else {
                    load(e, out + 0x10)
                };
                store(e, slot + 0x10, normal);
                let depth = stored(wide(radius_b) - wide(root));
                let contact_gap = stored(wide(root) - wide(radius_sum));
                e.mem.set_f32(slot + 0x1c, contact_gap);
                store(e, slot, scaled_add(depth, normal, s_point));
            }
        }
        if iteration == 1 {
            break;
        }
        // The second pass walks both axes from their far ends.
        let (uv_d, uu_d, vv_d) = (wide(uv), wide(uu), wide(vv));
        let next_nvr = stored((vv_d - wide(nvr)) - uv_d);
        let next_ur = stored((uu_d - wide(ur_loop)) - uv_d);
        s_point = end;
        b_point = b_end;
        u = negate(u);
        v = negate(v);
        slot += 0x20;
        nvr = next_nvr;
        ur_loop = next_ur;
    }
    status
}

#[cfg(test)]
mod tests {
    use super::{axis_determinant, dot3};
    use crate::native::{Main24, Real};
    use engine_core::x87::{control_word, set_control_word};

    #[test]
    fn nearly_parallel_determinant_matches_x87() {
        let a = [1.1, 0., 0., 0.];
        let b = [0.8, 0.001, 0., 0.];
        let (uu, vv, uv) = (dot3(a, a), dot3(b, b), dot3(a, b));
        let saved = control_word();
        // Hardware results for FLD vv, FMUL uu, FLD uv, FMUL uv, FSUBP, FSTP.
        for cw in [0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f] {
            set_control_word(cw);
            let d = if cw == 0x027f {
                axis_determinant(f64::from(vv) * f64::from(uu), f64::from(uv))
            } else {
                let w = |v: f32| Main24::load(v.to_bits());
                axis_determinant(w(vv) * w(uu), w(uv))
            };
            set_control_word(saved);
            assert_eq!(
                d.to_bits(),
                if cw == 0x027f {
                    0x35a2_3d71
                } else {
                    0x35a0_0000
                },
                "{cw:04x}"
            );
        }
    }
}
