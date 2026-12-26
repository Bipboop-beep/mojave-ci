//! `NiSqrDistance::Compute` overloads: point-segment (`00eaf1f0`), point-triangle (`00eb5450`),
//! segment-segment (`00eaf310`) and segment-triangle (`00eb1d20`). Shared Eberly quadratic
//! `Terms` and far-side helpers are also reused by the parallelogram distance in batch 020.

use super::bv_common::{
    abs_r, copy_words, dbl, finish_r, is_nan_r, load_r, spill_r, store_one, store_r, use_x87,
    ONE_DOUBLE, PARALLEL_LIMIT, TWO_DOUBLE,
};
use super::FAMILY;
use crate::native::{Main24, Real};
use crate::{crt, pathing};
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{entry, typed_call, AbiFn, Engine};

/// Double ~1e-5 (`0101dae8`) used by segment-triangle parallelism test.
const PARALLEL_FACTOR: u32 = 0x0101_dae8;

/// Eberly's quadratic distance terms for point-triangle, point-parallelogram, and segment-segment.
#[derive(Clone, Copy)]
pub(super) struct Terms<R: Real> {
    pub(super) a00: R,
    pub(super) a01: R,
    pub(super) a11: R,
    pub(super) b0: R,
    pub(super) b1: R,
    pub(super) c: R,
}

impl<R: Real> Terms<R> {
    /// Terms for a point and a triangle/parallelogram (`origin +0`, `e0 +0xc`, `e1 +0x18`),
    /// plus `det = |a00 * a11 - a01^2|` (stored).
    pub(super) fn from_point_shape(e: &Engine, point: u32, shape: u32) -> (Self, R) {
        let ld = |offset: u32| load_r::<R>(e, shape.wrapping_add(offset));
        let [dx, dy, dz] =
            [0u32, 4, 8].map(|i| spill_r(ld(i) - load_r::<R>(e, point.wrapping_add(i))));
        let dot = |u: u32, v: u32| {
            let s = ld(u + 4) * ld(v + 4) + ld(u) * ld(v);
            spill_r(s + ld(u + 8) * ld(v + 8))
        };
        let a00 = dot(0xc, 0xc);
        let a01 = dot(0x18, 0xc);
        let a11 = dot(0x18, 0x18);
        let s = ld(0xc) * dx + ld(0x10) * dy;
        let b0 = spill_r(ld(0x14) * dz + s);
        let s = ld(0x1c) * dy + ld(0x18) * dx;
        let b1 = spill_r(s + ld(0x20) * dz);
        let s = dy * dy + dx * dx;
        let c = spill_r(dz * dz + s);
        let det = spill_r(a11 * a00 - a01 * a01);
        (
            Self {
                a00,
                a01,
                a11,
                b0,
                b1,
                c,
            },
            spill_r(abs_r(det)),
        )
    }

    /// Terms for two segments (`origin +0`, `direction +0xc`), plus `det = |a00 * a11 - a01^2|`.
    fn from_segments(e: &Engine, first: u32, second: u32) -> (Self, R) {
        let ld = |at: u32, offset: u32| load_r::<R>(e, at.wrapping_add(offset));
        let op = |at: u32, offset: u32| R::operand(e.mem.u32(at.wrapping_add(offset)));
        // FSUB and FMUL use the right operand directly from memory. Only FLD quiets
        // a signalling NaN before it meets the other operand.
        let [dx, dy, dz] = [0u32, 4, 8].map(|i| spill_r(ld(first, i) - op(second, i)));
        let dot = |u: u32, v: u32| {
            let s = ld(u, 0x10) * op(v, 0x10) + ld(u, 0xc) * op(v, 0xc);
            spill_r(s + ld(u, 0x14) * op(v, 0x14))
        };
        let a00 = dot(first, first);
        let a01 = spill_r(-dot(second, first));
        let a11 = dot(second, second);
        let s = ld(first, 0xc) * dx + ld(first, 0x10) * dy;
        let b0 = spill_r(ld(first, 0x14) * dz + s);
        let s = ld(second, 0x10) * dy + ld(second, 0xc) * dx;
        let b1 = spill_r(-spill_r(s + ld(second, 0x14) * dz));
        let s = dy * dy + dx * dx;
        let c = spill_r(dz * dz + s);
        let det = spill_r(a11 * a00 - a01 * a01);
        (
            Self {
                a00,
                a01,
                a11,
                b0,
                b1,
                c,
            },
            spill_r(abs_r(det)),
        )
    }

    /// Writes unnormalized `s = a01*b1 - a11*b0` and `t = a01*b0 - a00*b1`.
    pub(super) fn write_parameters(self, e: &mut Engine, s_out: u32, t_out: u32) -> (R, R) {
        let s = spill_r(self.b1 * self.a01 - self.b0 * self.a11);
        store_r(e, s_out, s);
        let t = spill_r(self.b0 * self.a01 - self.b1 * self.a00);
        store_r(e, t_out, t);
        (s, t)
    }

    /// Clamps one parameter on `[0, 1]` along an edge where the other parameter is 0.
    pub(super) fn clamp_edge(self, e: &mut Engine, b: R, a: R, out: u32) -> f64 {
        if R::ZERO <= b {
            e.mem.set_u32(out, 0);
            return finish_r(self.c);
        }
        let minus = spill_r(-b);
        if minus < a || is_nan_r(minus) || is_nan_r(a) {
            let q = spill_r(minus / a);
            store_r(e, out, q);
            finish_r(b * q + self.c)
        } else {
            store_one::<R>(e, out);
            finish_r((a + (b + b)) + self.c)
        }
    }

    /// Interior projection: scales stored `s` and `t` by `1 / det` and evaluates quadratic form.
    pub(super) fn interior(self, e: &mut Engine, det: R, s_out: u32, t_out: u32) -> f64 {
        let Self {
            a00,
            a01,
            a11,
            b0,
            b1,
            c,
        } = self;
        let two = dbl::<R>(e, TWO_DOUBLE);
        let inverse = spill_r(R::ONE / det);
        let s = spill_r(load_r::<R>(e, s_out) * inverse);
        store_r(e, s_out, s);
        let t = spill_r(inverse * load_r::<R>(e, t_out));
        store_r(e, t_out, t);
        let x = a11 * t + s * a01;
        let w = b1 * two + x;
        let wt = w * t;
        let v = (a01 * t + a00 * s) + two * b0;
        finish_r(v * s + wt + c)
    }

    /// Far edge `s + t = 1` of a triangle once `numer > 0`.
    fn far_edge(
        self,
        e: &mut Engine,
        numer: R,
        two: R,
        first: (u32, R, R),
        second: (u32, R, R),
    ) -> f64 {
        let (first_out, first_b, first_a) = first;
        let (second_out, second_b, second_a) = second;
        let denom = spill_r((self.a00 - self.a01 * two) + self.a11);
        if denom <= numer {
            store_one::<R>(e, first_out);
            e.mem.set_u32(second_out, 0);
            return finish_r((two * first_b + first_a) + self.c);
        }
        let q = spill_r(numer / denom);
        store_r(e, first_out, q);
        store_r(e, second_out, R::ONE - q);
        let a = two * second_b + second_a;
        let b = a + self.c;
        finish_r(b - numer * q)
    }

    /// Far side `t = 1` shared by segment-segment (`00eaf310`) and point-parallelogram (`00eb6150`).
    pub(super) fn far_side_t(self, e: &mut Engine, tmp: R, tmp_stored: R, s_out: u32) -> f64 {
        let Self {
            a00, a11, b1, c, ..
        } = self;
        let minus = spill_r(-tmp_stored);
        if minus < a00 || is_nan_r(minus) || is_nan_r(a00) {
            let q = spill_r(minus / a00);
            store_r(e, s_out, q);
            let sum = tmp_stored * q + a11;
            return finish_r((sum + (b1 + b1)) + c);
        }
        store_one::<R>(e, s_out);
        let sum = (a00 + a11) + c;
        let x = tmp + b1;
        finish_r(sum + (x + x))
    }

    /// Far side `s = 1` (already written) for segment-segment (`00eaf310`).
    fn far_side_s_seg(self, e: &mut Engine, t_out: u32) -> f64 {
        let Self {
            a00,
            a01,
            a11,
            b0,
            b1,
            c,
        } = self;
        let tmp = spill_r(a01 + b1);
        if tmp < R::ZERO || is_nan_r(tmp) {
            let minus = spill_r(-tmp);
            if minus < a11 || is_nan_r(minus) || is_nan_r(a11) {
                let q = spill_r(minus / a11);
                store_r(e, t_out, q);
                let sum = a00 + tmp * q;
                return finish_r((sum + (b0 + b0)) + c);
            }
            store_one::<R>(e, t_out);
            let sum = (a00 + a11) + c;
            let x = tmp + b0;
            return finish_r(sum + (x + x));
        }
        e.mem.set_u32(t_out, 0);
        finish_r((a00 + (b0 + b0)) + c)
    }
}

fn point_segment_in<R: Real>(e: &mut Engine, point: u32, segment: u32, out: u32) -> f64 {
    let mut d = [0u32, 4, 8].map(|offset| {
        (load_r::<R>(e, point.wrapping_add(offset)) - load_r::<R>(e, segment.wrapping_add(offset)))
            .store()
    });
    let (dx, dy, dz) = (R::load(d[0]), R::load(d[1]), R::load(d[2]));
    let along = load_r::<R>(e, segment.wrapping_add(0x10)) * dy
        + dx * load_r::<R>(e, segment.wrapping_add(0xc));
    let along = spill_r(load_r::<R>(e, segment.wrapping_add(0x14)) * dz + along);
    store_r(e, out, along);
    if along <= R::ZERO {
        e.mem.set_u32(out, 0);
    } else {
        let (ux, uy, uz) = (
            load_r::<R>(e, segment.wrapping_add(0xc)),
            load_r::<R>(e, segment.wrapping_add(0x10)),
            load_r::<R>(e, segment.wrapping_add(0x14)),
        );
        let length = spill_r((uy * uy + ux * ux) + uz * uz);
        if length <= along {
            store_one::<R>(e, out);
            for (axis, (slot, value)) in (0u32..).zip(d.iter_mut().zip([dx, dy, dz])) {
                let offset = 4 * axis;
                *slot = (value - load_r::<R>(e, segment.wrapping_add(0xc + offset))).store();
            }
        } else {
            let ratio = spill_r(along / length);
            store_r(e, out, ratio);
            let step = [
                (load_r::<R>(e, segment.wrapping_add(0xc)) * ratio).store(),
                (load_r::<R>(e, segment.wrapping_add(0x10)) * ratio).store(),
                (ratio * load_r::<R>(e, segment.wrapping_add(0x14))).store(),
            ];
            for (axis, value) in [dx, dy, dz].iter().enumerate() {
                d[axis] = (*value - R::load(step[axis])).store();
            }
        }
    }
    let (dx, dy, dz) = (R::load(d[0]), R::load(d[1]), R::load(d[2]));
    let sum = dy * dy + dx * dx;
    spill_r(dz * dz + sum).wide()
}

// Typed from 00eaf1f0
/// `NiSqrDistance::Compute` (Xbox PDB; `cdecl`): squared distance from point to segment.
pub fn point_segment(e: &mut Engine, point: Ptr, segment: Ptr, parameter: Ptr) -> f64 {
    if use_x87() {
        point_segment_in::<Main24>(e, point.addr(), segment.addr(), parameter.addr())
    } else {
        point_segment_in::<f64>(e, point.addr(), segment.addr(), parameter.addr())
    }
}

fn point_triangle_in<R: Real>(
    e: &mut Engine,
    point: u32,
    triangle: u32,
    s_out: u32,
    t_out: u32,
) -> f64 {
    let (terms, det) = Terms::<R>::from_point_shape(e, point, triangle);
    let Terms {
        a00,
        a01,
        a11,
        b0,
        b1,
        c,
    } = terms;
    let (s, t) = terms.write_parameters(e, s_out, t_out);
    let two = dbl::<R>(e, TWO_DOUBLE);
    if t + s <= det {
        if R::ZERO > s {
            if t < R::ZERO && b0 < R::ZERO {
                e.mem.set_u32(t_out, 0);
                return terms.clamp_edge(e, b0, a00, s_out);
            }
            e.mem.set_u32(s_out, 0);
            return terms.clamp_edge(e, b1, a11, t_out);
        }
        if R::ZERO > t {
            e.mem.set_u32(t_out, 0);
            return terms.clamp_edge(e, b0, a00, s_out);
        }
        return terms.interior(e, det, s_out, t_out);
    }
    if R::ZERO > s {
        let tmp0 = spill_r(b0 + a01);
        let tmp1 = spill_r(b1 + a11);
        if tmp0 < tmp1 {
            let numer = spill_r(tmp1 - tmp0);
            return terms.far_edge(e, numer, two, (s_out, b0, a00), (t_out, b1, a11));
        }
        e.mem.set_u32(s_out, 0);
        if tmp1 <= R::ZERO {
            store_one::<R>(e, t_out);
            return finish_r((a11 + (b1 + b1)) + c);
        }
        if b1 >= R::ZERO {
            e.mem.set_u32(t_out, 0);
            return finish_r(c);
        }
        let q = spill_r(-b1 / a11);
        store_r(e, t_out, q);
        return finish_r(b1 * q + c);
    }
    if R::ZERO > t {
        let tmp0 = spill_r(b1 + a01);
        let tmp1 = spill_r(b0 + a00);
        if tmp0 < tmp1 {
            let numer = spill_r(tmp1 - tmp0);
            let denom = spill_r((a00 - a01 * two) + a11);
            if denom <= numer {
                store_one::<R>(e, t_out);
                e.mem.set_u32(s_out, 0);
                return finish_r((two * b1 + a11) + c);
            }
            let q = spill_r(numer / denom);
            store_r(e, t_out, q);
            store_r(e, s_out, R::ONE - q);
            let a = a00 + two * b0;
            let b = a + c;
            return finish_r(b - numer * q);
        }
        e.mem.set_u32(t_out, 0);
        if tmp1 <= R::ZERO {
            store_one::<R>(e, s_out);
            return finish_r((a00 + (b0 + b0)) + c);
        }
        if b0 >= R::ZERO {
            e.mem.set_u32(s_out, 0);
            return finish_r(c);
        }
        let q = spill_r(-b0 / a00);
        store_r(e, s_out, q);
        return finish_r(b0 * q + c);
    }
    let numer = spill_r((b1 + a11) - (b0 + a01));
    if numer <= R::ZERO {
        e.mem.set_u32(s_out, 0);
        store_one::<R>(e, t_out);
        return finish_r((a11 + (b1 + b1)) + c);
    }
    terms.far_edge(e, numer, two, (s_out, b0, a00), (t_out, b1, a11))
}

// Typed from 00eb5450
/// `NiSqrDistance::Compute_ov4` (Xbox PDB; `cdecl`): squared distance from point to triangle.
pub fn point_triangle(e: &mut Engine, point: Ptr, triangle: Ptr, out_s: Ptr, out_t: Ptr) -> f64 {
    if use_x87() {
        point_triangle_in::<Main24>(e, point.addr(), triangle.addr(), out_s.addr(), out_t.addr())
    } else {
        point_triangle_in::<f64>(e, point.addr(), triangle.addr(), out_s.addr(), out_t.addr())
    }
}

fn cross_squared_in<R: Real>(e: &Engine, first: u32, second: u32) -> R {
    let ld = |at: u32, offset: u32| load_r::<R>(e, at.wrapping_add(offset));
    let op = |at: u32, offset: u32| R::operand(e.mem.u32(at.wrapping_add(offset)));
    let x = spill_r(ld(first, 0x10) * op(second, 0x14) - ld(first, 0x14) * op(second, 0x10));
    let y = spill_r(ld(second, 0xc) * op(first, 0x14) - ld(first, 0xc) * op(second, 0x14));
    let z = spill_r(ld(first, 0xc) * op(second, 0x10) - ld(second, 0xc) * op(first, 0x10));
    let s = y * y + x * x;
    spill_r(s + z * z)
}

fn parallel_segments_in<R: Real>(e: &mut Engine, terms: Terms<R>, s_out: u32, t_out: u32) -> f64 {
    let Terms {
        a00,
        a01,
        a11,
        b0,
        b1,
        c,
    } = terms;
    let two = dbl::<R>(e, TWO_DOUBLE);
    if R::ZERO < a01 {
        if b0 >= R::ZERO {
            e.mem.set_u32(s_out, 0);
            e.mem.set_u32(t_out, 0);
            return finish_r(c);
        }
        let minus = spill_r(-b0);
        if minus <= a00 {
            store_r(e, s_out, minus / a00);
            e.mem.set_u32(t_out, 0);
            return finish_r(b0 * load_r::<R>(e, s_out) + c);
        }
        store_one::<R>(e, s_out);
        let v = spill_r(b0 + a00);
        let minus = spill_r(-v);
        if minus < a01 || is_nan_r(minus) || is_nan_r(a01) {
            let q = spill_r(minus / a01);
            store_r(e, t_out, q);
            let z = a01 + b1;
            let twice = z * two;
            let w = a11 * q + twice;
            let wq = w * q;
            let a = a00 + two * b0;
            return finish_r(wq + (a + c));
        }
        store_one::<R>(e, t_out);
        let y = (a01 + b0) + b1;
        let sum = (a00 + a11) + c;
        return finish_r((y + y) + sum);
    }
    let minus = spill_r(-b0);
    if minus >= a00 {
        store_one::<R>(e, s_out);
        e.mem.set_u32(t_out, 0);
        return finish_r((a00 + (b0 + b0)) + c);
    }
    if b0 <= R::ZERO {
        store_r(e, s_out, minus / a00);
        e.mem.set_u32(t_out, 0);
        return finish_r(b0 * load_r::<R>(e, s_out) + c);
    }
    e.mem.set_u32(s_out, 0);
    if -a01 <= b0 {
        store_one::<R>(e, t_out);
        return finish_r((a11 + (b1 + b1)) + c);
    }
    let q = spill_r(minus / a01);
    store_r(e, t_out, q);
    let w = a11 * q + (b1 + b1);
    finish_r(w * q + c)
}

#[allow(clippy::neg_cmp_op_on_partial_ord)]
fn segment_segment_in<R: Real>(
    e: &mut Engine,
    first: u32,
    second: u32,
    s_out: u32,
    t_out: u32,
) -> f64 {
    let (terms, det) = Terms::<R>::from_segments(e, first, second);
    let Terms {
        a00,
        a01,
        a11,
        b0,
        b1,
        c,
    } = terms;
    let limit = load_r::<R>(e, PARALLEL_LIMIT);
    if !(cross_squared_in::<R>(e, first, second) > limit) {
        return parallel_segments_in(e, terms, s_out, t_out);
    }
    let (s, t) = terms.write_parameters(e, s_out, t_out);
    if R::ZERO <= s {
        if s <= det {
            if t < R::ZERO || is_nan_r(t) {
                e.mem.set_u32(t_out, 0);
                return terms.clamp_edge(e, b0, a00, s_out);
            }
            if t <= det {
                return terms.interior(e, det, s_out, t_out);
            }
            store_one::<R>(e, t_out);
            let tmp = spill_r(a01 + b0);
            if tmp >= R::ZERO {
                e.mem.set_u32(s_out, 0);
                return finish_r((a11 + (b1 + b1)) + c);
            }
            return terms.far_side_t(e, tmp, tmp, s_out);
        }
        if t < R::ZERO || is_nan_r(t) {
            let minus = spill_r(-b0);
            if minus < a00 {
                e.mem.set_u32(t_out, 0);
                if R::ZERO <= b0 {
                    e.mem.set_u32(s_out, 0);
                    return finish_r(c);
                }
                let q = spill_r(minus / a00);
                store_r(e, s_out, q);
                return finish_r(b0 * q + c);
            }
            store_one::<R>(e, s_out);
            return terms.far_side_s_seg(e, t_out);
        }
        if t <= det {
            store_one::<R>(e, s_out);
            return terms.far_side_s_seg(e, t_out);
        }
        let tmp0 = spill_r(b0 + a01);
        let minus = spill_r(-tmp0);
        if minus <= a00 {
            store_one::<R>(e, t_out);
            if tmp0 < R::ZERO || is_nan_r(tmp0) {
                let q = spill_r(minus / a00);
                store_r(e, s_out, q);
                let sum = tmp0 * q + a11;
                return finish_r((sum + (b1 + b1)) + c);
            }
            e.mem.set_u32(s_out, 0);
            return finish_r((a11 + (b1 + b1)) + c);
        }
        store_one::<R>(e, s_out);
        let tmp1 = spill_r(a01 + b1);
        let minus = spill_r(-tmp1);
        if minus < a11 || is_nan_r(minus) || is_nan_r(a11) {
            if tmp1 > R::ZERO {
                e.mem.set_u32(t_out, 0);
                return finish_r((a00 + (b0 + b0)) + c);
            }
            let q = spill_r(minus / a11);
            store_r(e, t_out, q);
            let sum = a00 + tmp1 * q;
            return finish_r((sum + (b0 + b0)) + c);
        }
        store_one::<R>(e, t_out);
        let sum = (a00 + a11) + c;
        let x = tmp1 + b0;
        return finish_r(sum + (x + x));
    }
    if R::ZERO > t || is_nan_r(t) {
        if b0 < R::ZERO {
            e.mem.set_u32(t_out, 0);
            return terms.clamp_edge(e, b0, a00, s_out);
        }
        e.mem.set_u32(s_out, 0);
        return terms.clamp_edge(e, b1, a11, t_out);
    }
    if t <= det {
        e.mem.set_u32(s_out, 0);
        return terms.clamp_edge(e, b1, a11, t_out);
    }
    let tmp = spill_r(a01 + b0);
    if tmp < R::ZERO {
        store_one::<R>(e, t_out);
        return terms.far_side_t(e, tmp, tmp, s_out);
    }
    e.mem.set_u32(s_out, 0);
    let u = spill_r(b1 + a11);
    if u <= R::ZERO {
        store_one::<R>(e, t_out);
        return finish_r((a11 + (b1 + b1)) + c);
    }
    if R::ZERO <= b1 {
        e.mem.set_u32(t_out, 0);
        return finish_r(c);
    }
    let q = spill_r(-b1 / a11);
    store_r(e, t_out, q);
    finish_r(b1 * q + c)
}

// Typed from 00eaf310
/// `NiSqrDistance::Compute_ov2` (Xbox PDB; `cdecl`): squared distance between two segments.
pub fn segment_segment(e: &mut Engine, first: Ptr, second: Ptr, out_s: Ptr, out_t: Ptr) -> f64 {
    // Main24 follows the running control word. Native f64 loses the x87 NaN
    // selection at 53 bits when the two parameters have competing payloads.
    segment_segment_in::<Main24>(e, first.addr(), second.addr(), out_s.addr(), out_t.addr())
}

#[derive(Clone, Copy)]
enum OutSlot {
    Slot(u32),
    Zero,
    One,
}

struct SegmentTriangle {
    segment: u32,
    triangle: u32,
    r_out: u32,
    s_out: u32,
    t_out: u32,
    frame: u32,
    best: u32,
}

impl SegmentTriangle {
    fn slot(&self, offset: u32) -> u32 {
        self.frame + offset
    }

    fn block(&self) -> u32 {
        self.slot(0x48)
    }

    fn edge_block(&self, e: &mut Engine, edge: u32) {
        copy_words(e, self.block(), self.triangle, 3);
        copy_words(e, self.block() + 0xc, self.triangle + edge, 3);
    }

    fn far_edge_by_calls(&self, e: &mut Engine) {
        let (o, e0, e1) = (self.triangle, self.triangle + 0xc, self.triangle + 0x18);
        let scratch = self.slot(0x60);
        let sum = typed_call!(
            pathing::FAMILY,
            0x0043_9e90,
            pathing::point::add(e, Ptr::new(o), Ptr::new(scratch), Ptr::new(e0))
        )
        .addr();
        copy_words(e, self.block(), sum, 3);
        let diff = typed_call!(
            pathing::FAMILY,
            0x0043_9ef0,
            pathing::point::subtract(e, Ptr::new(e1), Ptr::new(scratch), Ptr::new(e0))
        )
        .addr();
        copy_words(e, self.block() + 0xc, diff, 3);
    }

    fn far_edge_inline<R: Real>(&self, e: &mut Engine) {
        let (o, e0, e1) = (self.triangle, self.triangle + 0xc, self.triangle + 0x18);
        let b = self.block();
        let x = load_r::<R>(e, o) + load_r::<R>(e, e0);
        let y = load_r::<R>(e, e0 + 4) + load_r::<R>(e, o + 4);
        let z = load_r::<R>(e, e0 + 8) + load_r::<R>(e, o + 8);
        for (i, v) in (0u32..).zip([x, y, z]) {
            store_r(e, b + 4 * i, v);
        }
        for i in [0u32, 4, 8] {
            store_r(
                e,
                b + 0xc + i,
                load_r::<R>(e, e1 + i) - load_r::<R>(e, e0 + i),
            );
        }
    }

    fn end_by_call(&self, e: &mut Engine) -> u32 {
        let s = self.segment;
        let sum = typed_call!(
            pathing::FAMILY,
            0x0043_9e90,
            pathing::point::add(e, Ptr::new(s), Ptr::new(self.slot(0x60)), Ptr::new(s + 0xc))
        )
        .addr();
        copy_words(e, self.slot(0x3c), sum, 3);
        self.slot(0x3c)
    }

    fn end_inline<R: Real>(&self, e: &mut Engine) -> u32 {
        let s = self.segment;
        let x = load_r::<R>(e, s) + load_r::<R>(e, s + 0xc);
        let y = load_r::<R>(e, s + 0x10) + load_r::<R>(e, s + 4);
        let z = load_r::<R>(e, s + 0x14) + load_r::<R>(e, s + 8);
        let end = self.slot(0x3c);
        for (i, v) in (0u32..).zip([x, y, z]) {
            store_r(e, end + 4 * i, v);
        }
        end
    }

    fn against_block<R: Real>(&self, e: &mut Engine, first: u32, second: u32) -> u32 {
        let d = typed_call!(
            FAMILY,
            0x00ea_f310,
            segment_segment(
                e,
                Ptr::new(self.segment),
                Ptr::new(self.block()),
                Ptr::new(first),
                Ptr::new(second)
            )
        );
        R::narrow(d).store()
    }

    fn point_against_triangle<R: Real>(
        &self,
        e: &mut Engine,
        point: u32,
        first: u32,
        second: u32,
    ) -> u32 {
        let d = typed_call!(
            FAMILY,
            0x00eb_5450,
            point_triangle(
                e,
                Ptr::new(point),
                Ptr::new(self.triangle),
                Ptr::new(first),
                Ptr::new(second)
            )
        );
        R::narrow(d).store()
    }

    fn write<R: Real>(&self, e: &mut Engine, values: [OutSlot; 3]) {
        for (value, out) in values.into_iter().zip([self.r_out, self.s_out, self.t_out]) {
            match value {
                OutSlot::Slot(offset) => {
                    let word = x87_quiet_bits(e.mem.u32(self.slot(offset)));
                    e.mem.set_u32(out, word);
                }
                OutSlot::Zero => e.mem.set_u32(out, 0),
                OutSlot::One => store_one::<R>(e, out),
            }
        }
    }

    fn try_first_edge<R: Real>(&mut self, e: &mut Engine) {
        self.edge_block(e, 0xc);
        let d = self.against_block::<R>(e, self.slot(0x18), self.slot(0x10));
        if update_best::<R>(&mut self.best, d) {
            self.write::<R>(e, [OutSlot::Slot(0x18), OutSlot::Slot(0x10), OutSlot::Zero]);
        }
    }

    fn try_far_edge<R: Real>(&mut self, e: &mut Engine, inline: bool) {
        if inline {
            self.far_edge_inline::<R>(e);
        } else {
            self.far_edge_by_calls(e);
        }
        let d = self.against_block::<R>(e, self.slot(0x18), self.slot(0x14));
        let u = load_r::<R>(e, self.slot(0x14));
        store_r(e, self.slot(0x10), R::ONE - u);
        if update_best::<R>(&mut self.best, d) {
            self.write::<R>(
                e,
                [
                    OutSlot::Slot(0x18),
                    OutSlot::Slot(0x10),
                    OutSlot::Slot(0x14),
                ],
            );
        }
    }

    fn try_end<R: Real>(&mut self, e: &mut Engine, point: u32, r_end: OutSlot) {
        let d = self.point_against_triangle::<R>(e, point, self.slot(0x10), self.slot(0x14));
        if update_best::<R>(&mut self.best, d) {
            self.write::<R>(e, [r_end, OutSlot::Slot(0x10), OutSlot::Slot(0x14)]);
        }
    }

    fn start_with_edge<R: Real>(&mut self, e: &mut Engine, edge: u32) {
        self.edge_block(e, edge);
        let (own, other) = if edge == 0x18 {
            (self.t_out, self.s_out)
        } else {
            (self.s_out, self.t_out)
        };
        self.best = self.against_block::<R>(e, self.r_out, own);
        e.mem.set_u32(other, 0);
    }

    fn start_with_far_edge<R: Real>(&mut self, e: &mut Engine) {
        self.far_edge_by_calls(e);
        self.best = self.against_block::<R>(e, self.r_out, self.t_out);
        let s = R::ONE - load_r::<R>(e, self.t_out);
        store_r(e, self.s_out, s);
    }
}

pub(super) fn update_best<R: Real>(best: &mut u32, candidate: u32) -> bool {
    if R::load(*best) > R::load(candidate) {
        *best = candidate;
        true
    } else {
        false
    }
}

pub(super) fn dot_pair_in<R: Real>(e: &Engine, u: u32, v: u32) -> R {
    let s = load_r::<R>(e, u + 4) * load_r::<R>(e, v + 4) + load_r::<R>(e, u) * load_r::<R>(e, v);
    s + load_r::<R>(e, u + 8) * load_r::<R>(e, v + 8)
}

#[allow(clippy::neg_cmp_op_on_partial_ord)]
fn segment_triangle_in<R: Real>(
    e: &mut Engine,
    seg: u32,
    tri: u32,
    r_out: u32,
    s_out: u32,
    t_out: u32,
) -> f64 {
    let (e0, e1) = (tri + 0xc, tri + 0x18);
    let dir = seg + 0xc;
    e.with_stack(0x7c, |e, frame| {
        let mut st = SegmentTriangle {
            segment: seg,
            triangle: tri,
            r_out,
            s_out,
            t_out,
            frame: frame.addr(),
            best: 0,
        };
        let d = st.slot(0x48);
        for i in [0u32, 4, 8] {
            store_r(e, d + i, load_r::<R>(e, tri + i) - load_r::<R>(e, seg + i));
        }
        let a00 = spill_r(dot_pair_in::<R>(e, dir, dir));
        let a01 = spill_r(-spill_r(dot_pair_in::<R>(e, e0, dir)));
        let a02 = spill_r(-spill_r(dot_pair_in::<R>(e, e1, dir)));
        let a11 = spill_r(dot_pair_in::<R>(e, e0, e0));
        let a12 = {
            let s = load_r::<R>(e, e1 + 4) * load_r::<R>(e, e0 + 4)
                + load_r::<R>(e, e0) * load_r::<R>(e, e1);
            spill_r(s + load_r::<R>(e, e1 + 8) * load_r::<R>(e, e0 + 8))
        };
        let a22 = spill_r(dot_pair_in::<R>(e, e1, e1));
        let nx = spill_r(
            load_r::<R>(e, e1 + 8) * load_r::<R>(e, e0 + 4)
                - load_r::<R>(e, e1 + 4) * load_r::<R>(e, e0 + 8),
        );
        let ny = spill_r(
            load_r::<R>(e, e1) * load_r::<R>(e, e0 + 8)
                - load_r::<R>(e, e1 + 8) * load_r::<R>(e, e0),
        );
        let nz = spill_r(
            load_r::<R>(e, e0) * load_r::<R>(e, e1 + 4)
                - load_r::<R>(e, e1) * load_r::<R>(e, e0 + 4),
        );
        let [dx, dy, dz] = [0u32, 4, 8].map(|i| load_r::<R>(e, dir + i));
        let along = (nx * dx + ny * dy) + nz * dz;
        let along = spill_r(abs_r(spill_r(along)));
        let normal_squared = spill_r(nz * nz + (ny * ny + nx * nx));
        let normal_length = spill_r(R::narrow(typed_call!(
            crt::FAMILY,
            0x00ec_6040,
            crt::math::ci_sqrt(e, normal_squared.wide())
        )));
        let direction_squared = spill_r((dx * dx + dy * dy) + dz * dz);
        let direction_length = spill_r(R::narrow(typed_call!(
            crt::FAMILY,
            0x00ec_6040,
            crt::math::ci_sqrt(e, direction_squared.wide())
        )));
        let factor = dbl::<R>(e, PARALLEL_FACTOR);
        let limit = spill_r((direction_length * normal_length) * factor);
        if !(along > limit) {
            st.start_with_edge::<R>(e, 0xc);
            st.edge_block(e, 0x18);
            let candidate = st.against_block::<R>(e, st.slot(0x18), st.slot(0x14));
            e.mem.set_u32(st.slot(0x10), 0);
            if update_best::<R>(&mut st.best, candidate) {
                st.write::<R>(e, [OutSlot::Slot(0x18), OutSlot::Zero, OutSlot::Slot(0x14)]);
            }
            st.try_far_edge::<R>(e, true);
            let candidate = st.point_against_triangle::<R>(e, seg, st.slot(0x10), st.slot(0x14));
            e.mem.set_u32(st.slot(0x18), 0);
            if update_best::<R>(&mut st.best, candidate) {
                st.write::<R>(e, [OutSlot::Zero, OutSlot::Slot(0x10), OutSlot::Slot(0x14)]);
            }
            let end = st.end_inline::<R>(e);
            st.try_end::<R>(e, end, OutSlot::One);
            return R::load(st.best).wide();
        }
        let cof00 = spill_r(a22 * a11 - a12 * a12);
        let cof01 = spill_r(a12 * a02 - a22 * a01);
        let cof02 = spill_r(a12 * a01 - a11 * a02);
        let cof12 = spill_r(a02 * a01 - a12 * a00);
        let det = spill_r((cof01 * a01 + cof00 * a00) + cof02 * a02);
        let inverse = spill_r(R::ONE / det);
        let q0 = spill_r(dot_pair_in::<R>(e, dir, d));
        let u0 = spill_r(-(-q0) * inverse);
        let q1 = spill_r(dot_pair_in::<R>(e, e0, d));
        let u1 = spill_r(-q1 * inverse);
        let q2 = spill_r(dot_pair_in::<R>(e, e1, d));
        let u2 = spill_r(-q2 * inverse);
        let r = spill_r((u1 * cof01 + u0 * cof00) + u2 * cof02);
        store_r(e, st.r_out, r);
        let cof11 = spill_r(a22 * a00 - a02 * a02);
        let s = spill_r((cof11 * u1 + u0 * cof01) + u2 * cof12);
        store_r(e, st.s_out, s);
        let cof22 = spill_r(a00 * a11 - a01 * a01);
        let t = spill_r((u0 * cof02 + u1 * cof12) + cof22 * u2);
        store_r(e, st.t_out, t);
        let one = dbl::<R>(e, ONE_DOUBLE);
        let within = load_r::<R>(e, st.s_out) + t <= one;
        if R::ZERO > r {
            if within {
                if R::ZERO > s {
                    st.start_with_edge::<R>(e, 0x18);
                    if R::ZERO > t {
                        st.try_first_edge::<R>(e);
                        e.mem.set_u32(st.slot(0x14), 0);
                    }
                } else if R::ZERO > t {
                    st.start_with_edge::<R>(e, 0xc);
                } else {
                    st.best = st.point_against_triangle::<R>(e, seg, st.s_out, st.t_out);
                    e.mem.set_u32(st.r_out, 0);
                    return R::load(st.best).wide();
                }
            } else if R::ZERO > s {
                st.start_with_edge::<R>(e, 0x18);
                st.try_far_edge::<R>(e, true);
            } else if R::ZERO > t {
                st.start_with_edge::<R>(e, 0xc);
                st.try_far_edge::<R>(e, false);
            } else {
                st.start_with_far_edge::<R>(e);
            }
            st.try_end::<R>(e, seg, OutSlot::Zero);
            return R::load(st.best).wide();
        }
        if !(R::ONE < r || is_nan_r(r)) {
            if within {
                if R::ZERO > s {
                    st.start_with_edge::<R>(e, 0x18);
                    if R::ZERO > t {
                        st.try_first_edge::<R>(e);
                    }
                } else if R::ZERO > t {
                    st.start_with_edge::<R>(e, 0xc);
                } else {
                    return 0.0;
                }
            } else if R::ZERO > s {
                st.start_with_edge::<R>(e, 0x18);
                st.try_far_edge::<R>(e, false);
            } else if R::ZERO > t {
                st.start_with_edge::<R>(e, 0xc);
                st.try_far_edge::<R>(e, false);
            } else {
                st.start_with_far_edge::<R>(e);
            }
            return R::load(st.best).wide();
        }
        if within {
            if R::ZERO > s {
                st.start_with_edge::<R>(e, 0x18);
                if R::ZERO > t {
                    st.try_first_edge::<R>(e);
                    e.mem.set_u32(st.slot(0x14), 0);
                }
            } else if R::ZERO > t {
                st.start_with_edge::<R>(e, 0xc);
            } else {
                let end = st.end_by_call(e);
                st.best = st.point_against_triangle::<R>(e, end, st.s_out, st.t_out);
                store_one::<R>(e, st.r_out);
                return R::load(st.best).wide();
            }
        } else if R::ZERO > s {
            st.start_with_edge::<R>(e, 0x18);
            st.try_far_edge::<R>(e, false);
        } else if R::ZERO > t {
            st.start_with_edge::<R>(e, 0xc);
            st.try_far_edge::<R>(e, false);
        } else {
            st.start_with_far_edge::<R>(e);
        }
        let end = st.end_by_call(e);
        st.try_end::<R>(e, end, OutSlot::One);
        R::load(st.best).wide()
    })
}

// Typed from 00eb1d20
/// `NiSqrDistance::Compute_ov3` (Xbox PDB; `cdecl`): squared distance between segment and triangle.
pub fn segment_triangle(
    e: &mut Engine,
    segment: Ptr,
    triangle: Ptr,
    out_r: Ptr,
    out_s: Ptr,
    out_t: Ptr,
) -> f64 {
    if use_x87() {
        segment_triangle_in::<Main24>(
            e,
            segment.addr(),
            triangle.addr(),
            out_r.addr(),
            out_s.addr(),
            out_t.addr(),
        )
    } else {
        segment_triangle_in::<f64>(
            e,
            segment.addr(),
            triangle.addr(),
            out_r.addr(),
            out_s.addr(),
            out_t.addr(),
        )
    }
}

/// This module's functions, by exe address.
#[rustfmt::skip]
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ea_f1f0, point_segment(Ptr, Ptr, Ptr) -> f64),
        entry!(0x00eb_5450, point_triangle(Ptr, Ptr, Ptr, Ptr) -> f64),
        entry!(0x00ea_f310, segment_segment(Ptr, Ptr, Ptr, Ptr) -> f64),
        entry!(0x00eb_1d20, segment_triangle(Ptr, Ptr, Ptr, Ptr, Ptr) -> f64),
    ]
}
