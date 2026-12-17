//! Extended squared-distance queries (`gamebryo-020`, 10 functions):
//! - point-parallelogram (`00eb6150`, reusing `distance::Terms`)
//! - segment-parallelogram / moving-segment (`00eaff20`)
//! - triangle-moving-segment (`00eb3230`)
//! - point-box (`00eb42e0`), segment-box (`00eb50f0`) and its five Eberly octant helpers
//!   (`00eb4490`, `00eb4590`, `00eb4cd0`, `00eb4de0`, `00eb5010`).

use super::bv_common::{
    abs_r, copy_words, dbl, finish_r, is_nan_r, load_r, spill_r, store_one, store_r, use_x87,
    TWO_DOUBLE,
};
use super::distance::{self, dot_pair_in, update_best, Terms};
use super::FAMILY;
use crate::native::{Main24, Real};
use crate::{crt, pathing};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet_bits;
use engine_core::{entry, typed_call, AbiFn, Engine};

/// Float `1e-5` (`010718c0`), double ~1e-5 (`0101dae8`), and double `0.0` (`01012060`).
const EPSILON_FLOAT: u32 = 0x0107_18c0;
const PARALLEL_FACTOR: u32 = 0x0101_dae8;
const ZERO_DOUBLE: u32 = 0x0101_2060;

#[inline]
fn move_float(e: &mut Engine, from: u32, to: u32) {
    let word = x87_quiet_bits(e.mem.u32(from));
    e.mem.set_u32(to, word);
}

fn far_side_s_par<R: Real>(e: &mut Engine, terms: Terms<R>, t_out: u32) -> f64 {
    let Terms {
        a00,
        a01,
        a11,
        b0,
        b1,
        c,
    } = terms;
    let tmp = spill_r(b1 + a01);
    if tmp < R::ZERO || is_nan_r(tmp) {
        let minus = spill_r(-tmp);
        if minus < a11 || is_nan_r(minus) || is_nan_r(a11) {
            let q = spill_r(minus / a11);
            store_r(e, t_out, q);
            let sum = a00 + tmp * q;
            return finish_r((sum + (b0 + b0)) + c);
        }
        store_one::<R>(e, t_out);
        let x = (a01 + b0) + b1;
        let sum = (a00 + a11) + c;
        return finish_r((x + x) + sum);
    }
    e.mem.set_u32(t_out, 0);
    finish_r((a00 + (b0 + b0)) + c)
}

#[allow(clippy::neg_cmp_op_on_partial_ord)]
fn point_parallelogram_in<R: Real>(
    e: &mut Engine,
    point: Ptr,
    shape: Ptr,
    out_s: Ptr,
    out_t: Ptr,
) -> f64 {
    let (p, sh, s_out, t_out) = (point.addr(), shape.addr(), out_s.addr(), out_t.addr());
    let (terms, det) = Terms::<R>::from_point_shape(e, p, sh);
    let Terms {
        a00,
        a01,
        a11,
        b0,
        b1,
        c,
    } = terms;
    let epsilon = load_r::<R>(e, EPSILON_FLOAT);
    if !(epsilon <= det) {
        return e.with_stack(0x18, |e, segment| {
            let seg = segment.addr();
            copy_words(e, seg, sh, 3);
            let along_second = a00 < a11 || is_nan_r(a00) || is_nan_r(a11);
            let (edge, zeroed, out) = if along_second {
                (0x18u32, s_out, t_out)
            } else {
                (0xc, t_out, s_out)
            };
            copy_words(e, seg + 0xc, sh.wrapping_add(edge), 3);
            e.mem.set_u32(zeroed, 0);
            typed_call!(
                FAMILY,
                0x00ea_f1f0,
                distance::point_segment(e, point, segment, Ptr::new(out))
            )
        });
    }
    let (s, t) = terms.write_parameters(e, s_out, t_out);
    if R::ZERO > s {
        if R::ZERO > t {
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
        let tmp = a01 + b0;
        let tmp_stored = spill_r(tmp);
        if tmp_stored < R::ZERO {
            store_one::<R>(e, t_out);
            return terms.far_side_t(e, tmp, tmp_stored, s_out);
        }
        e.mem.set_u32(s_out, 0);
        return terms.clamp_edge(e, b1, a11, t_out);
    }
    if s <= det {
        if t < R::ZERO {
            e.mem.set_u32(t_out, 0);
            return terms.clamp_edge(e, b0, a00, s_out);
        }
        if t <= det {
            return terms.interior(e, det, s_out, t_out);
        }
        store_one::<R>(e, t_out);
        let tmp = a01 + b0;
        let tmp_stored = spill_r(tmp);
        if tmp_stored >= R::ZERO {
            e.mem.set_u32(s_out, 0);
            return finish_r((a11 + (b1 + b1)) + c);
        }
        return terms.far_side_t(e, tmp, tmp_stored, s_out);
    }
    if t < R::ZERO {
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
        return far_side_s_par(e, terms, t_out);
    }
    if t <= det {
        store_one::<R>(e, s_out);
        return far_side_s_par(e, terms, t_out);
    }
    let tmp0 = b0 + a01;
    let tmp0_stored = spill_r(tmp0);
    let minus = spill_r(-tmp0_stored);
    if minus < a00 {
        store_one::<R>(e, t_out);
        if tmp0_stored < R::ZERO || is_nan_r(tmp0_stored) {
            let q = spill_r(minus / a00);
            store_r(e, s_out, q);
            let sum = tmp0_stored * q + a11;
            return finish_r((sum + (b1 + b1)) + c);
        }
        e.mem.set_u32(s_out, 0);
        return finish_r((a11 + (b1 + b1)) + c);
    }
    store_one::<R>(e, s_out);
    let tmp1 = spill_r(a01 + b1);
    if tmp1 < R::ZERO || is_nan_r(tmp1) {
        let minus = spill_r(-tmp1);
        if minus < a11 || is_nan_r(minus) || is_nan_r(a11) {
            let q = spill_r(minus / a11);
            store_r(e, t_out, q);
            let sum = a00 + tmp1 * q;
            return finish_r((sum + (b0 + b0)) + c);
        }
        store_one::<R>(e, t_out);
        let y = b1 + tmp0;
        let sum = (a00 + a11) + c;
        return finish_r(sum + (y + y));
    }
    e.mem.set_u32(t_out, 0);
    finish_r((a00 + (b0 + b0)) + c)
}

// Typed from 00eb6150
/// `NiSqrDistance::Compute` (point to parallelogram).
pub fn point_parallelogram(e: &mut Engine, point: Ptr, shape: Ptr, out_s: Ptr, out_t: Ptr) -> f64 {
    if use_x87() {
        point_parallelogram_in::<Main24>(e, point, shape, out_s, out_t)
    } else {
        point_parallelogram_in::<f64>(e, point, shape, out_s, out_t)
    }
}

/// Frame offsets for `segment_parallelogram` (`00eaff20`).
const PAR_BLOCK: u32 = 0x64;
const PAR_SUM: u32 = 0x58;
const PAR_END: u32 = 0x4c;
const PAR_FIRST: u32 = 0x18;
const PAR_SECOND: u32 = 0x14;
const PAR_OTHER: u32 = 0x10;

#[derive(Clone, Copy)]
enum ParOut {
    Slot(u32),
    Zero,
    One,
}

#[allow(clippy::neg_cmp_op_on_partial_ord)]
fn par_region<R: Real>(value: R) -> u8 {
    if value < R::ZERO {
        0
    } else if !(value <= R::ONE) {
        2
    } else {
        1
    }
}

struct SegmentParallelogram {
    segment: u32,
    shape: u32,
    r_out: u32,
    s_out: u32,
    t_out: u32,
    frame: u32,
    best: u32,
}

impl SegmentParallelogram {
    fn slot(&self, offset: u32) -> u32 {
        self.frame + offset
    }

    fn origin_block(&self, e: &mut Engine, edge: u32) {
        copy_words(e, self.slot(PAR_BLOCK), self.shape, 3);
        copy_words(e, self.slot(PAR_BLOCK) + 0xc, self.shape + edge, 3);
    }

    fn corner_block(&self, e: &mut Engine, corner: u32, edge: u32) {
        let o = self.shape;
        let sum = typed_call!(
            pathing::FAMILY,
            0x0043_9e90,
            pathing::point::add(
                e,
                Ptr::new(o),
                Ptr::new(self.slot(PAR_SUM)),
                Ptr::new(o + corner)
            )
        )
        .addr();
        copy_words(e, self.slot(PAR_BLOCK), sum, 3);
        copy_words(e, self.slot(PAR_BLOCK) + 0xc, o + edge, 3);
    }

    fn against_block<R: Real>(&self, e: &mut Engine, first: u32, second: u32) -> u32 {
        let d = typed_call!(
            FAMILY,
            0x00ea_f310,
            distance::segment_segment(
                e,
                Ptr::new(self.segment),
                Ptr::new(self.slot(PAR_BLOCK)),
                Ptr::new(first),
                Ptr::new(second)
            )
        );
        R::narrow(d).store()
    }

    fn against_shape<R: Real>(&self, e: &mut Engine, point: u32, first: u32, second: u32) -> u32 {
        let d = typed_call!(
            FAMILY,
            0x00eb_6150,
            point_parallelogram(
                e,
                Ptr::new(point),
                Ptr::new(self.shape),
                Ptr::new(first),
                Ptr::new(second)
            )
        );
        R::narrow(d).store()
    }

    fn end_by_call(&self, e: &mut Engine) -> u32 {
        let s = self.segment;
        let sum = typed_call!(
            pathing::FAMILY,
            0x0043_9e90,
            pathing::point::add(
                e,
                Ptr::new(s),
                Ptr::new(self.slot(PAR_SUM)),
                Ptr::new(s + 0xc)
            )
        )
        .addr();
        copy_words(e, self.slot(PAR_END), sum, 3);
        self.slot(PAR_END)
    }

    fn write<R: Real>(&self, e: &mut Engine, values: [ParOut; 3]) {
        for (value, out) in values.into_iter().zip([self.r_out, self.s_out, self.t_out]) {
            match value {
                ParOut::Slot(offset) => move_float(e, self.slot(offset), out),
                ParOut::Zero => e.mem.set_u32(out, 0),
                ParOut::One => store_one::<R>(e, out),
            }
        }
    }

    fn try_edge<R: Real>(&mut self, e: &mut Engine, edge_t: ParOut, mark: bool) {
        let candidate = self.against_block::<R>(e, self.slot(PAR_FIRST), self.slot(PAR_OTHER));
        if mark {
            match edge_t {
                ParOut::Zero => e.mem.set_u32(self.slot(PAR_SECOND), 0),
                ParOut::One => store_one::<R>(e, self.slot(PAR_SECOND)),
                ParOut::Slot(_) => {}
            }
        }
        if update_best::<R>(&mut self.best, candidate) {
            self.write::<R>(
                e,
                [ParOut::Slot(PAR_FIRST), ParOut::Slot(PAR_OTHER), edge_t],
            );
        }
    }

    fn edges<R: Real>(&mut self, e: &mut Engine, s: u8, t: u8, mark: bool) {
        let (r_out, s_out, t_out) = (self.r_out, self.s_out, self.t_out);
        match (s, t) {
            (1, 0) => {
                self.origin_block(e, 0xc);
                self.best = self.against_block::<R>(e, r_out, s_out);
                e.mem.set_u32(t_out, 0);
            }
            (1, _) => {
                self.corner_block(e, 0x18, 0xc);
                self.best = self.against_block::<R>(e, r_out, s_out);
                store_one::<R>(e, t_out);
            }
            (0, _) => {
                self.origin_block(e, 0x18);
                self.best = self.against_block::<R>(e, r_out, t_out);
                e.mem.set_u32(s_out, 0);
                if t == 0 {
                    self.origin_block(e, 0xc);
                    self.try_edge::<R>(e, ParOut::Zero, mark);
                } else if t == 2 {
                    self.corner_block(e, 0x18, 0xc);
                    self.try_edge::<R>(e, ParOut::One, mark);
                }
            }
            _ => {
                self.corner_block(e, 0xc, 0x18);
                self.best = self.against_block::<R>(e, r_out, t_out);
                store_one::<R>(e, s_out);
                if t == 0 {
                    self.origin_block(e, 0xc);
                    self.try_edge::<R>(e, ParOut::Zero, mark);
                } else if t == 2 {
                    self.corner_block(e, 0x18, 0xc);
                    self.try_edge::<R>(e, ParOut::One, mark);
                }
            }
        }
    }

    fn try_end<R: Real>(&mut self, e: &mut Engine, point: u32, r_end: ParOut) {
        let candidate =
            self.against_shape::<R>(e, point, self.slot(PAR_OTHER), self.slot(PAR_SECOND));
        if update_best::<R>(&mut self.best, candidate) {
            self.write::<R>(
                e,
                [r_end, ParOut::Slot(PAR_OTHER), ParOut::Slot(PAR_SECOND)],
            );
        }
    }
}

#[allow(clippy::neg_cmp_op_on_partial_ord)]
fn segment_parallelogram_in<R: Real>(
    e: &mut Engine,
    segment: Ptr,
    shape: Ptr,
    out_r: Ptr,
    out_s: Ptr,
    out_t: Ptr,
) -> f64 {
    let (seg, par) = (segment.addr(), shape.addr());
    let (e0, e1) = (par + 0xc, par + 0x18);
    let dir = seg + 0xc;
    e.with_stack(0x7c, |e, frame| {
        let mut st = SegmentParallelogram {
            segment: seg,
            shape: par,
            r_out: out_r.addr(),
            s_out: out_s.addr(),
            t_out: out_t.addr(),
            frame: frame.addr(),
            best: 0,
        };
        let sum = st.slot(PAR_SUM);
        let nx = load_r::<R>(e, e1 + 8) * load_r::<R>(e, e0 + 4)
            - load_r::<R>(e, e1 + 4) * load_r::<R>(e, e0 + 8);
        let ny = load_r::<R>(e, e0 + 8) * load_r::<R>(e, e1)
            - load_r::<R>(e, e0) * load_r::<R>(e, e1 + 8);
        let nz = load_r::<R>(e, e1 + 4) * load_r::<R>(e, e0)
            - load_r::<R>(e, e1) * load_r::<R>(e, e0 + 4);
        for (i, n) in (0u32..).zip([nx, ny, nz]) {
            store_r(e, sum + 4 * i, n);
        }
        let [nx, ny, nz] = [0u32, 4, 8].map(|i| load_r::<R>(e, sum + i));
        let [dx, dy, dz] = [0u32, 4, 8].map(|i| load_r::<R>(e, dir + i));
        let along = (ny * dy + nx * dx) + nz * dz;
        let along = spill_r(abs_r(spill_r(along)));
        let normal_squared = spill_r((ny * ny + nx * nx) + nz * nz);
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
        let parallel = !(along > limit);
        let mut solution = None;
        if !parallel {
            for i in [0u32, 4, 8] {
                store_r(
                    e,
                    sum + i,
                    load_r::<R>(e, par + i) - load_r::<R>(e, seg + i),
                );
            }
            let a00 = spill_r(dot_pair_in::<R>(e, dir, dir));
            let a01 = spill_r(-spill_r(dot_pair_in::<R>(e, e0, dir)));
            let a02 = spill_r(-spill_r(dot_pair_in::<R>(e, e1, dir)));
            let a11 = spill_r(dot_pair_in::<R>(e, e0, e0));
            let a12 = spill_r(dot_pair_in::<R>(e, e1, e0));
            let a22 = spill_r(dot_pair_in::<R>(e, e1, e1));
            let b0 = spill_r(-spill_r(dot_pair_in::<R>(e, dir, sum)));
            let b1 = spill_r(dot_pair_in::<R>(e, e0, sum));
            let b2 = spill_r(dot_pair_in::<R>(e, e1, sum));
            let cof00 = spill_r(a22 * a11 - a12 * a12);
            let cof01 = spill_r(a12 * a02 - a22 * a01);
            let cof02 = spill_r(a12 * a01 - a11 * a02);
            let det = spill_r((cof01 * a01 + cof00 * a00) + cof02 * a02);
            store_r(e, st.slot(PAR_OTHER), cof00);
            store_r(e, st.slot(PAR_SECOND), a22);
            store_r(e, st.slot(PAR_FIRST), a02);
            let epsilon = load_r::<R>(e, EPSILON_FLOAT);
            if spill_r(abs_r(det)) >= epsilon {
                let cof12 = spill_r(a02 * a01 - a12 * a00);
                let inverse = spill_r(R::ONE / det);
                let u0 = spill_r((-b0) * inverse);
                let u1 = spill_r((-b1) * inverse);
                let u2 = spill_r((-b2) * inverse);
                let r = spill_r((u1 * cof01 + u0 * cof00) + u2 * cof02);
                store_r(e, st.r_out, r);
                let cof11 = spill_r(a22 * a00 - a02 * a02);
                let s = spill_r((cof11 * u1 + u0 * cof01) + u2 * cof12);
                store_r(e, st.s_out, s);
                let cof22 = spill_r(a11 * a00 - a01 * a01);
                let t = spill_r((u0 * cof02 + u1 * cof12) + cof22 * u2);
                store_r(e, st.t_out, t);
                let terms = [a00, a01, a02, a11, a12, a22, b0, b1, b2];
                solution = Some((r, s, t, terms));
            }
        }
        let Some((r, s, t, terms)) = solution else {
            st.origin_block(e, 0xc);
            st.best = st.against_block::<R>(e, st.r_out, st.s_out);
            e.mem.set_u32(st.t_out, 0);
            copy_words(e, st.slot(PAR_BLOCK) + 0xc, e1, 3);
            let candidate = st.against_block::<R>(e, st.slot(PAR_FIRST), st.slot(PAR_SECOND));
            e.mem.set_u32(st.slot(PAR_OTHER), 0);
            if update_best::<R>(&mut st.best, candidate) {
                st.write::<R>(
                    e,
                    [
                        ParOut::Slot(PAR_FIRST),
                        ParOut::Zero,
                        ParOut::Slot(PAR_SECOND),
                    ],
                );
            }
            for i in [0u32, 4, 8] {
                store_r(e, sum + i, load_r::<R>(e, e1 + i) + load_r::<R>(e, par + i));
            }
            copy_words(e, st.slot(PAR_BLOCK), sum, 3);
            copy_words(e, st.slot(PAR_BLOCK) + 0xc, e0, 3);
            let candidate = st.against_block::<R>(e, st.slot(PAR_FIRST), st.slot(PAR_OTHER));
            store_one::<R>(e, st.slot(PAR_SECOND));
            if update_best::<R>(&mut st.best, candidate) {
                st.write::<R>(
                    e,
                    [
                        ParOut::Slot(PAR_FIRST),
                        ParOut::Slot(PAR_OTHER),
                        ParOut::One,
                    ],
                );
            }
            for i in [0u32, 4, 8] {
                store_r(e, sum + i, load_r::<R>(e, e0 + i) + load_r::<R>(e, par + i));
            }
            copy_words(e, st.slot(PAR_BLOCK), sum, 3);
            copy_words(e, st.slot(PAR_BLOCK) + 0xc, e1, 3);
            let candidate = st.against_block::<R>(e, st.slot(PAR_FIRST), st.slot(PAR_SECOND));
            store_one::<R>(e, st.slot(PAR_OTHER));
            if update_best::<R>(&mut st.best, candidate) {
                st.write::<R>(
                    e,
                    [
                        ParOut::Slot(PAR_FIRST),
                        ParOut::One,
                        ParOut::Slot(PAR_SECOND),
                    ],
                );
            }
            let candidate = st.against_shape::<R>(e, seg, st.slot(PAR_OTHER), st.slot(PAR_SECOND));
            e.mem.set_u32(st.slot(PAR_FIRST), 0);
            if update_best::<R>(&mut st.best, candidate) {
                st.write::<R>(
                    e,
                    [
                        ParOut::Zero,
                        ParOut::Slot(PAR_OTHER),
                        ParOut::Slot(PAR_SECOND),
                    ],
                );
            }
            let x = load_r::<R>(e, seg) + load_r::<R>(e, dir);
            let y = load_r::<R>(e, dir + 4) + load_r::<R>(e, seg + 4);
            let z = load_r::<R>(e, dir + 8) + load_r::<R>(e, seg + 8);
            for (i, v) in (0u32..).zip([x, y, z]) {
                store_r(e, sum + 4 * i, v);
            }
            copy_words(e, st.slot(PAR_END), sum, 3);
            st.try_end::<R>(e, st.slot(PAR_END), ParOut::One);
            return R::load(st.best).wide();
        };
        let (rr, sr, tr) = (par_region(r), par_region(s), par_region(t));
        if (sr, tr) == (1, 1) {
            match rr {
                0 => {
                    st.best = st.against_shape::<R>(e, seg, st.s_out, st.t_out);
                    e.mem.set_u32(st.r_out, 0);
                }
                2 => {
                    let end = st.end_by_call(e);
                    st.best = st.against_shape::<R>(e, end, st.s_out, st.t_out);
                    store_one::<R>(e, st.r_out);
                }
                _ => {
                    let [a00, a01, a02, a11, a12, a22, b0, b1, b2] = terms;
                    let q_f = typed_call!(leaf::FAMILY, 0x004b_6190, leaf::point3_dot(e, sum, sum));
                    let q = R::load(q_f.to_bits());
                    let r = load_r::<R>(e, st.r_out);
                    let s = load_r::<R>(e, st.s_out);
                    let two = dbl::<R>(e, TWO_DOUBLE);
                    let x = b1 * two + (t * a12 + (r * a01 + s * a11));
                    let xs = x * s;
                    let y = ((a01 * s + r * a00) + t * a02) + b0 * two;
                    let z = y * r + xs;
                    let w = ((a12 * s + r * a02) + t * a22) + two * b2;
                    let total = q + (w * t + z);
                    return finish_r(total);
                }
            }
            return R::load(st.best).wide();
        }
        st.edges::<R>(e, sr, tr, rr != 1);
        match rr {
            0 => st.try_end::<R>(e, seg, ParOut::Zero),
            2 => {
                if (sr, tr) == (0, 1) {
                    st.against_shape::<R>(e, seg, st.slot(PAR_OTHER), st.slot(PAR_SECOND));
                }
                let end = st.end_by_call(e);
                st.try_end::<R>(e, end, ParOut::One);
            }
            _ => {}
        }
        R::load(st.best).wide()
    })
}

// Typed from 00eaff20
/// `NiSqrDistance::Compute` (segment to parallelogram / swept segment).
pub fn segment_parallelogram(
    e: &mut Engine,
    segment: Ptr,
    shape: Ptr,
    out_r: Ptr,
    out_s: Ptr,
    out_t: Ptr,
) -> f64 {
    if use_x87() {
        segment_parallelogram_in::<Main24>(e, segment, shape, out_r, out_s, out_t)
    } else {
        segment_parallelogram_in::<f64>(e, segment, shape, out_r, out_s, out_t)
    }
}

fn triangle_moving_segment_in<R: Real>(
    e: &mut Engine,
    triangle: Ptr,
    moving: Ptr,
    out_first: Ptr,
    out_second: Ptr,
    out_segment: Ptr,
    out_time: Ptr,
) -> f64 {
    let (tri, seg) = (triangle.addr(), moving.addr());
    let (s, t, p, time) = (
        out_first.addr(),
        out_second.addr(),
        out_segment.addr(),
        out_time.addr(),
    );
    e.with_stack(0x48, |e, frame| {
        let f = frame.addr();
        let block = f + 0x2c;
        let (a, b, c, d) = (f + 0x10, f + 0x14, f + 0x18, f + 0x1c);

        copy_words(e, block, tri, 6);
        let dist = typed_call!(
            FAMILY,
            0x00ea_ff20,
            segment_parallelogram(e, Ptr::new(block), moving, out_first, out_segment, out_time)
        );
        let mut best = R::narrow(dist).store();
        e.mem.set_u32(t, 0);

        copy_words(e, block + 0xc, tri.wrapping_add(0x18), 3);
        let dist = R::narrow(typed_call!(
            FAMILY,
            0x00ea_ff20,
            segment_parallelogram(
                e,
                Ptr::new(block),
                moving,
                Ptr::new(a),
                Ptr::new(d),
                Ptr::new(c)
            )
        ))
        .store();
        e.mem.set_u32(b, 0);
        if R::load(best) > R::load(dist) {
            best = dist;
            e.mem.set_u32(s, 0);
            move_float(e, a, t);
            move_float(e, d, p);
            move_float(e, c, time);
        }

        for i in [0u32, 4, 8] {
            store_r(
                e,
                block + i,
                load_r::<R>(e, tri.wrapping_add(0xc + i)) + load_r::<R>(e, block + i),
            );
        }
        for i in [0u32, 4, 8] {
            store_r(
                e,
                block + 0xc + i,
                load_r::<R>(e, block + 0xc + i) - load_r::<R>(e, tri.wrapping_add(0xc + i)),
            );
        }
        let dist = R::narrow(typed_call!(
            FAMILY,
            0x00ea_ff20,
            segment_parallelogram(
                e,
                Ptr::new(block),
                moving,
                Ptr::new(a),
                Ptr::new(d),
                Ptr::new(c)
            )
        ))
        .store();
        let along = load_r::<R>(e, a);
        store_r(e, b, R::ONE - along);
        if R::load(best) > R::load(dist) {
            best = dist;
            move_float(e, b, s);
            store_r(e, t, along);
            move_float(e, d, p);
            move_float(e, c, time);
        }

        copy_words(e, block, seg, 6);
        let dist = R::narrow(typed_call!(
            FAMILY,
            0x00eb_1d20,
            distance::segment_triangle(
                e,
                Ptr::new(block),
                triangle,
                Ptr::new(d),
                Ptr::new(b),
                Ptr::new(a)
            )
        ))
        .store();
        e.mem.set_u32(c, 0);
        if R::load(best) > R::load(dist) {
            best = dist;
            move_float(e, b, s);
            move_float(e, a, t);
            move_float(e, d, p);
            e.mem.set_u32(time, 0);
        }

        for i in [0u32, 4, 8] {
            store_r(
                e,
                block + i,
                load_r::<R>(e, seg.wrapping_add(0x18 + i)) + load_r::<R>(e, seg.wrapping_add(i)),
            );
        }
        copy_words(e, block + 0xc, seg.wrapping_add(0xc), 3);
        let dist = R::narrow(typed_call!(
            FAMILY,
            0x00eb_1d20,
            distance::segment_triangle(
                e,
                Ptr::new(block),
                triangle,
                Ptr::new(d),
                Ptr::new(b),
                Ptr::new(a)
            )
        ))
        .store();
        let one = R::ONE.store();
        e.mem.set_u32(c, one);
        if R::load(best) > R::load(dist) {
            best = dist;
            move_float(e, b, s);
            move_float(e, a, t);
            move_float(e, d, p);
            e.mem.set_u32(time, one);
        }

        store_r(e, block, load_r::<R>(e, seg) + load_r::<R>(e, seg + 0xc));
        store_r(
            e,
            block + 4,
            load_r::<R>(e, seg + 0x10) + load_r::<R>(e, seg + 4),
        );
        store_r(
            e,
            block + 8,
            load_r::<R>(e, seg + 0x14) + load_r::<R>(e, seg + 8),
        );
        copy_words(e, block + 0xc, seg.wrapping_add(0x18), 3);
        let dist = R::narrow(typed_call!(
            FAMILY,
            0x00eb_1d20,
            distance::segment_triangle(
                e,
                Ptr::new(block),
                triangle,
                Ptr::new(c),
                Ptr::new(b),
                Ptr::new(a)
            )
        ))
        .store();
        if R::load(best) > R::load(dist) {
            best = dist;
            move_float(e, b, s);
            move_float(e, a, t);
            e.mem.set_u32(p, one);
            move_float(e, c, time);
        }
        R::load(best).wide()
    })
}

// Typed from 00eb3230
/// `NiSqrDistance::Compute` (triangle to moving segment).
pub fn triangle_moving_segment(
    e: &mut Engine,
    triangle: Ptr,
    moving: Ptr,
    out_first: Ptr,
    out_second: Ptr,
    out_segment: Ptr,
    out_time: Ptr,
) -> f64 {
    if use_x87() {
        triangle_moving_segment_in::<Main24>(
            e,
            triangle,
            moving,
            out_first,
            out_second,
            out_segment,
            out_time,
        )
    } else {
        triangle_moving_segment_in::<f64>(
            e,
            triangle,
            moving,
            out_first,
            out_second,
            out_segment,
            out_time,
        )
    }
}

#[inline]
fn at(base: u32, index: u32) -> u32 {
    base.wrapping_add(index.wrapping_mul(4))
}

fn add_square_in<R: Real>(e: &mut Engine, sum: u32, excess: R) {
    let excess = spill_r(excess);
    store_r(e, sum, excess * excess + load_r::<R>(e, sum));
}

fn clamp_component_in<R: Real>(
    e: &mut Engine,
    point: u32,
    extents: u32,
    sum: u32,
    index: u32,
    point_first: bool,
) {
    let component = at(point, index);
    let limit = at(extents, index);
    let value = load_r::<R>(e, component);
    let extent = load_r::<R>(e, limit);
    if -extent > value {
        let excess = if point_first {
            value + extent
        } else {
            extent + value
        };
        add_square_in(e, sum, excess);
        store_r(e, component, -extent);
    } else if extent < value {
        let excess = value - extent;
        add_square_in(e, sum, excess);
        store_r(e, component, extent);
    }
}

fn axis_dot_in<R: Real>(e: &Engine, axis: u32, offset: [R; 3]) -> R {
    let x = load_r::<R>(e, axis) * offset[0];
    let y = load_r::<R>(e, axis.wrapping_add(4)) * offset[1];
    let z = load_r::<R>(e, axis.wrapping_add(8)) * offset[2];
    (x + y) + z
}

fn point_box_in<R: Real>(
    e: &mut Engine,
    point: Ptr,
    nibox: Ptr,
    out0: Ptr,
    out1: Ptr,
    out2: Ptr,
) -> f64 {
    let (p, b) = (point.addr(), nibox.addr());
    let mut sum = 0u32;
    let d = [0u32, 4, 8]
        .map(|offset| spill_r(load_r::<R>(e, p + offset) - load_r::<R>(e, b.wrapping_add(offset))));
    let mut coordinates = [R::ZERO; 3];
    for (axis, coordinate) in (0u32..).zip(coordinates.iter_mut()) {
        let mut value = spill_r(axis_dot_in::<R>(e, b.wrapping_add(0xc + 0xc * axis), d));
        let limit = b.wrapping_add(0x30 + 4 * axis);
        let extent = load_r::<R>(e, limit);
        let base = if axis == 0 {
            dbl::<R>(e, ZERO_DOUBLE)
        } else {
            R::load(sum)
        };
        if -extent > value {
            let excess = spill_r(value + extent);
            sum = (excess * excess + base).store();
            value = spill_r(-extent);
        } else if extent < value {
            let excess = spill_r(value - extent);
            sum = (excess * excess + base).store();
            value = spill_r(extent);
        }
        *coordinate = value;
    }
    store_r(e, out0.addr(), coordinates[0]);
    store_r(e, out1.addr(), coordinates[1]);
    store_r(e, out2.addr(), coordinates[2]);
    R::load(sum).wide()
}

// Typed from 00eb42e0
/// `NiSqrDistance::Compute` (point to oriented box).
pub fn point_box(e: &mut Engine, point: Ptr, nibox: Ptr, out0: Ptr, out1: Ptr, out2: Ptr) -> f64 {
    if use_x87() {
        point_box_in::<Main24>(e, point, nibox, out0, out1, out2)
    } else {
        point_box_in::<f64>(e, point, nibox, out0, out1, out2)
    }
}

fn seg_box_case_no_zeros_none_in<R: Real>(e: &mut Engine, point: Ptr, nibox: Ptr, sum: Ptr) {
    let extents = nibox.addr().wrapping_add(0x30);
    for index in 0..3 {
        clamp_component_in::<R>(e, point.addr(), extents, sum.addr(), index, false);
    }
}

// Typed from 00eb4490
/// Eberly line-box helper (`CaseNoZeros` degenerate all-zero direction): clamps all three axes.
pub fn seg_box_case_all_zeros(e: &mut Engine, point: Ptr, nibox: Ptr, sum: Ptr) {
    if use_x87() {
        seg_box_case_no_zeros_none_in::<Main24>(e, point, nibox, sum);
    } else {
        seg_box_case_no_zeros_none_in::<f64>(e, point, nibox, sum);
    }
}

struct BoxFace {
    point: u32,
    direction: u32,
    extents: u32,
    offsets: u32,
    parameter: u32,
    sum: u32,
    i0: u32,
    i1: u32,
    i2: u32,
}

#[derive(Clone, Copy)]
struct FaceEdge<R: Real> {
    length: R,
    a: R,
    b: R,
    test: R,
}

impl BoxFace {
    fn d<R: Real>(&self, e: &Engine, index: u32) -> R {
        load_r::<R>(e, at(self.direction, index))
    }

    fn extent(&self, index: u32) -> u32 {
        at(self.extents, index)
    }

    fn p(&self, index: u32) -> u32 {
        at(self.point, index)
    }

    fn m(&self, index: u32) -> u32 {
        at(self.offsets, index)
    }

    fn finish<R: Real>(&self, e: &mut Engine, total: R, parameter: R, coordinates: [R; 3]) {
        store_r(e, self.sum, total + load_r::<R>(e, self.sum));
        store_r(e, self.parameter, parameter);
        store_r(e, self.p(self.i0), coordinates[0]);
        store_r(e, self.p(self.i1), coordinates[1]);
        store_r(e, self.p(self.i2), coordinates[2]);
    }

    fn parameter<R: Real>(&self, e: &Engine, delta: R, length: R, index: u32) -> R {
        let d = self.d::<R>(e, index);
        let total = spill_r(length + d * d);
        spill_r((-delta) / total)
    }

    fn first_edge<R: Real>(&self, e: &Engine, plus: &[u32; 3]) -> FaceEdge<R> {
        let (d0, d2) = (self.d::<R>(e, self.i0), self.d::<R>(e, self.i2));
        let length = spill_r(d0 * d0 + d2 * d2);
        let a = d0 * load_r::<R>(e, self.m(self.i0));
        let b = d2 * R::load(plus[self.i2 as usize]);
        let plus1 = R::load(plus[self.i1 as usize]);
        let test = spill_r(plus1 * length - (b + a) * self.d::<R>(e, self.i1));
        FaceEdge { length, a, b, test }
    }

    fn second_edge<R: Real>(&self, e: &Engine, plus: &[u32; 3]) -> FaceEdge<R> {
        let (d0, d1) = (self.d::<R>(e, self.i0), self.d::<R>(e, self.i1));
        let length = spill_r(d0 * d0 + d1 * d1);
        let a = d0 * load_r::<R>(e, self.m(self.i0));
        let b = a + d1 * R::load(plus[self.i1 as usize]);
        let test = spill_r(length * R::load(plus[self.i2 as usize]) - self.d::<R>(e, self.i2) * b);
        FaceEdge { length, a, b, test }
    }

    fn finish_first_edge<R: Real>(&self, e: &mut Engine, edge: &FaceEdge<R>, plus: &[u32; 3]) {
        let FaceEdge { length, a, b, test } = *edge;
        let plus1 = R::load(plus[self.i1 as usize]);
        let plus2 = R::load(plus[self.i2 as usize]);
        let m0 = load_r::<R>(e, self.m(self.i0));
        let extent0 = load_r::<R>(e, self.extent(self.i0));
        let extent1 = load_r::<R>(e, self.extent(self.i1));
        let extent2 = load_r::<R>(e, self.extent(self.i2));
        let d1 = self.d::<R>(e, self.i1);
        let limit = (length + length) * extent1;
        if limit >= test {
            let t = spill_r(test / length);
            let step = spill_r(plus1 - t);
            let delta = spill_r(b + (a + d1 * step));
            let parameter = self.parameter(e, delta, length, self.i1);
            let total = (plus2 * plus2 + (m0 * m0 + step * step)) + delta * parameter;
            let along = t - extent1;
            self.finish(e, total, parameter, [extent0, along, -extent2]);
        } else {
            let c = d1 * load_r::<R>(e, self.m(self.i1));
            let delta = spill_r(b + (a + c));
            let parameter = self.parameter(e, delta, length, self.i1);
            let m1 = load_r::<R>(e, self.m(self.i1));
            let total = ((m0 * m0 + m1 * m1) + plus2 * plus2) + delta * parameter;
            self.finish(e, total, parameter, [extent0, extent1, -extent2]);
        }
    }

    fn finish_second_edge<R: Real>(&self, e: &mut Engine, edge: &FaceEdge<R>, plus: &[u32; 3]) {
        let FaceEdge {
            length, b, test, ..
        } = *edge;
        let plus1 = R::load(plus[self.i1 as usize]);
        let plus2 = R::load(plus[self.i2 as usize]);
        let m0 = load_r::<R>(e, self.m(self.i0));
        let extent0 = load_r::<R>(e, self.extent(self.i0));
        let extent1 = load_r::<R>(e, self.extent(self.i1));
        let extent2 = load_r::<R>(e, self.extent(self.i2));
        let d2 = self.d::<R>(e, self.i2);
        let limit = (length + length) * extent2;
        if limit >= test {
            let t = spill_r(test / length);
            let step = spill_r(plus2 - t);
            let delta = spill_r(b + d2 * step);
            let parameter = self.parameter(e, delta, length, self.i2);
            let total = (step * step + (m0 * m0 + plus1 * plus1)) + delta * parameter;
            let along = t - extent2;
            self.finish(e, total, parameter, [extent0, -extent1, along]);
        } else {
            let delta = spill_r(b + d2 * load_r::<R>(e, self.m(self.i2)));
            let parameter = self.parameter(e, delta, length, self.i2);
            let m2 = load_r::<R>(e, self.m(self.i2));
            let total = (m2 * m2 + (m0 * m0 + plus1 * plus1)) + delta * parameter;
            self.finish(e, total, parameter, [extent0, -extent1, extent2]);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn seg_box_face_in<R: Real>(
    e: &mut Engine,
    point: Ptr,
    i1: u32,
    i2: u32,
    direction: Ptr,
    nibox: Ptr,
    i0: u32,
    offsets: Ptr,
    parameter: Ptr,
    sum: Ptr,
) {
    let face = BoxFace {
        point: point.addr(),
        direction: direction.addr(),
        extents: nibox.addr().wrapping_add(0x30),
        offsets: offsets.addr(),
        parameter: parameter.addr(),
        sum: sum.addr(),
        i0,
        i1,
        i2,
    };
    let mut plus = [0u32; 3];
    for index in [i1, i2] {
        plus[index as usize] =
            (load_r::<R>(e, face.p(index)) + load_r::<R>(e, face.extent(index))).store();
    }
    let d0 = face.d::<R>(e, i0);
    let m0 = load_r::<R>(e, face.m(i0));
    let first = face.d::<R>(e, i1) * m0 <= d0 * R::load(plus[i1 as usize]);
    let second = m0 * face.d::<R>(e, i2) <= d0 * R::load(plus[i2 as usize]);
    if first && second {
        let extent0 = load_r::<R>(e, face.extent(i0));
        store_r(e, face.p(i0), extent0);
        let inverse = spill_r(R::ONE / d0);
        let shift1 = (face.d::<R>(e, i1) * m0) * inverse;
        store_r(e, face.p(i1), load_r::<R>(e, face.p(i1)) - shift1);
        let shift2 = (m0 * face.d::<R>(e, i2)) * inverse;
        store_r(e, face.p(i2), load_r::<R>(e, face.p(i2)) - shift2);
        store_r(e, face.parameter, (-m0) * inverse);
    } else if first {
        let edge = face.first_edge::<R>(e, &plus);
        face.finish_first_edge(e, &edge, &plus);
    } else if second {
        let edge = face.second_edge::<R>(e, &plus);
        face.finish_second_edge(e, &edge, &plus);
    } else {
        let edge = face.first_edge::<R>(e, &plus);
        if edge.test >= R::ZERO {
            face.finish_first_edge(e, &edge, &plus);
            return;
        }
        let other = face.second_edge::<R>(e, &plus);
        if other.test >= R::ZERO {
            face.finish_second_edge(e, &other, &plus);
            return;
        }
        let delta = spill_r(other.b + edge.b);
        let d2 = face.d::<R>(e, i2);
        let length = spill_r(d2 * d2 + other.length);
        let value = spill_r((-delta) / length);
        let plus1 = R::load(plus[i1 as usize]);
        let plus2 = R::load(plus[i2 as usize]);
        let total = (plus2 * plus2 + (plus1 * plus1 + m0 * m0)) + delta * value;
        let extent0 = load_r::<R>(e, face.extent(i0));
        let extent1 = load_r::<R>(e, face.extent(i1));
        let extent2 = load_r::<R>(e, face.extent(i2));
        face.finish(e, total, value, [extent0, -extent1, -extent2]);
    }
}

// Typed from 00eb4590
/// Eberly line-box `Face` helper.
#[allow(clippy::too_many_arguments)]
pub fn seg_box_face(
    e: &mut Engine,
    point: Ptr,
    i1: u32,
    i2: u32,
    direction: Ptr,
    nibox: Ptr,
    i0: u32,
    offsets: Ptr,
    parameter: Ptr,
    sum: Ptr,
) {
    if use_x87() {
        seg_box_face_in::<Main24>(
            e, point, i1, i2, direction, nibox, i0, offsets, parameter, sum,
        );
    } else {
        seg_box_face_in::<f64>(
            e, point, i1, i2, direction, nibox, i0, offsets, parameter, sum,
        );
    }
}

fn seg_box_case_no_zeros_in<R: Real>(
    e: &mut Engine,
    nibox: Ptr,
    parameter: Ptr,
    sum: Ptr,
    point: Ptr,
    direction: Ptr,
) {
    let p = point.addr();
    let d = direction.addr();
    let extents = nibox.addr().wrapping_add(0x30);
    e.with_stack(12, |e, locals| {
        let m = locals.addr();
        for index in 0..3 {
            store_r(
                e,
                at(m, index),
                load_r::<R>(e, at(p, index)) - load_r::<R>(e, at(extents, index)),
            );
        }
        let m0 = load_r::<R>(e, m);
        let m1 = load_r::<R>(e, m + 4);
        let a = spill_r(load_r::<R>(e, d + 4) * m0);
        let b = spill_r(load_r::<R>(e, d) * m1);
        let (i0, i1, i2) = if b <= a {
            let c = spill_r(m0 * load_r::<R>(e, d + 8));
            let f = spill_r(load_r::<R>(e, d) * load_r::<R>(e, m + 8));
            if f <= c {
                (0, 1, 2)
            } else {
                (2, 0, 1)
            }
        } else {
            let c = spill_r(m1 * load_r::<R>(e, d + 8));
            let f = spill_r(load_r::<R>(e, d + 4) * load_r::<R>(e, m + 8));
            if f <= c {
                (1, 2, 0)
            } else {
                (2, 0, 1)
            }
        };
        typed_call!(
            FAMILY,
            0x00eb_4590,
            seg_box_face(e, point, i1, i2, direction, nibox, i0, locals, parameter, sum)
        );
    });
}

// Typed from 00eb4cd0
/// Eberly line-box `CaseNoZeros` (all 3 direction components positive).
pub fn seg_box_case_no_zeros(
    e: &mut Engine,
    nibox: Ptr,
    parameter: Ptr,
    sum: Ptr,
    point: Ptr,
    direction: Ptr,
) {
    if use_x87() {
        seg_box_case_no_zeros_in::<Main24>(e, nibox, parameter, sum, point, direction);
    } else {
        seg_box_case_no_zeros_in::<f64>(e, nibox, parameter, sum, point, direction);
    }
}

#[allow(clippy::too_many_arguments)]
fn seg_box_case_0_in<R: Real>(
    e: &mut Engine,
    i0: u32,
    i1: u32,
    point: Ptr,
    direction: Ptr,
    nibox: Ptr,
    i2: u32,
    parameter: Ptr,
    sum: Ptr,
) {
    let p = point.addr();
    let d = direction.addr();
    let extents = nibox.addr().wrapping_add(0x30);
    let s = sum.addr();
    let out = parameter.addr();
    let minus0 = spill_r(load_r::<R>(e, at(p, i0)) - load_r::<R>(e, at(extents, i0)));
    let minus1 = spill_r(load_r::<R>(e, at(p, i1)) - load_r::<R>(e, at(extents, i1)));
    let product0 = spill_r(load_r::<R>(e, at(d, i1)) * minus0);
    let product1 = spill_r(load_r::<R>(e, at(d, i0)) * minus1);
    let d0 = load_r::<R>(e, at(d, i0));
    let d1 = load_r::<R>(e, at(d, i1));
    let inv_len = || spill_r(R::ONE / (d0 * d0 + d1 * d1));
    if product1 <= product0 {
        let extent0 = load_r::<R>(e, at(extents, i0));
        store_r(e, at(p, i0), extent0);
        let plus1 = spill_r(load_r::<R>(e, at(p, i1)) + load_r::<R>(e, at(extents, i1)));
        let delta = spill_r(product0 - d0 * plus1);
        if delta >= R::ZERO {
            let inverse = inv_len();
            store_r(e, s, (delta * delta) * inverse + load_r::<R>(e, s));
            let extent1 = load_r::<R>(e, at(extents, i1));
            store_r(e, at(p, i1), -extent1);
            let across = minus0 * d0 + plus1 * d1;
            store_r(e, out, -(across * inverse));
        } else {
            let inverse = spill_r(R::ONE / d0);
            store_r(e, at(p, i1), load_r::<R>(e, at(p, i1)) - product0 * inverse);
            store_r(e, out, (-minus0) * inverse);
        }
    } else {
        let extent1 = load_r::<R>(e, at(extents, i1));
        store_r(e, at(p, i1), extent1);
        let plus0 = spill_r(load_r::<R>(e, at(extents, i0)) + load_r::<R>(e, at(p, i0)));
        let delta = spill_r(product1 - d1 * plus0);
        if delta >= R::ZERO {
            let inverse = inv_len();
            store_r(e, s, (delta * delta) * inverse + load_r::<R>(e, s));
            let extent0 = load_r::<R>(e, at(extents, i0));
            store_r(e, at(p, i0), -extent0);
            let across = minus1 * d1 + plus0 * d0;
            store_r(e, out, -(across * inverse));
        } else {
            let inverse = spill_r(R::ONE / d1);
            store_r(e, at(p, i0), load_r::<R>(e, at(p, i0)) - product1 * inverse);
            store_r(e, out, (-minus1) * inverse);
        }
    }
    clamp_component_in::<R>(e, p, extents, s, i2, true);
}

// Typed from 00eb4de0
/// Eberly line-box `Case0` (one zero direction component `i2`).
#[allow(clippy::too_many_arguments)]
pub fn seg_box_case_one_zero(
    e: &mut Engine,
    i0: u32,
    i1: u32,
    point: Ptr,
    direction: Ptr,
    nibox: Ptr,
    i2: u32,
    parameter: Ptr,
    sum: Ptr,
) {
    if use_x87() {
        seg_box_case_0_in::<Main24>(e, i0, i1, point, direction, nibox, i2, parameter, sum);
    } else {
        seg_box_case_0_in::<f64>(e, i0, i1, point, direction, nibox, i2, parameter, sum);
    }
}

#[allow(clippy::too_many_arguments)]
fn seg_box_case_00_in<R: Real>(
    e: &mut Engine,
    point: Ptr,
    i1: u32,
    i2: u32,
    sum: Ptr,
    nibox: Ptr,
    i0: u32,
    direction: Ptr,
    parameter: Ptr,
) {
    let p = point.addr();
    let extents = nibox.addr().wrapping_add(0x30);
    let limit = load_r::<R>(e, at(extents, i0));
    let value = (limit - load_r::<R>(e, at(p, i0))) / load_r::<R>(e, at(direction.addr(), i0));
    store_r(e, parameter.addr(), value);
    store_r(e, at(p, i0), limit);
    clamp_component_in::<R>(e, p, extents, sum.addr(), i1, true);
    clamp_component_in::<R>(e, p, extents, sum.addr(), i2, false);
}

// Typed from 00eb5010
/// Eberly line-box `Case00` (two zero direction components `i1`, `i2`).
#[allow(clippy::too_many_arguments)]
pub fn seg_box_case_two_zeros(
    e: &mut Engine,
    point: Ptr,
    i1: u32,
    i2: u32,
    sum: Ptr,
    nibox: Ptr,
    i0: u32,
    direction: Ptr,
    parameter: Ptr,
) {
    if use_x87() {
        seg_box_case_00_in::<Main24>(e, point, i1, i2, sum, nibox, i0, direction, parameter);
    } else {
        seg_box_case_00_in::<f64>(e, point, i1, i2, sum, nibox, i0, direction, parameter);
    }
}

#[allow(clippy::neg_cmp_op_on_partial_ord)]
fn segment_box_in<R: Real>(
    e: &mut Engine,
    segment: Ptr,
    nibox: Ptr,
    parameter: Ptr,
    out0: Ptr,
    out1: Ptr,
    out2: Ptr,
) -> f64 {
    let (s, b, out) = (segment.addr(), nibox.addr(), parameter.addr());
    let d = [0u32, 4, 8]
        .map(|offset| spill_r(load_r::<R>(e, s + offset) - load_r::<R>(e, b.wrapping_add(offset))));
    let mut local = [0u32; 6];
    for axis in 0..3u32 {
        local[axis as usize] = axis_dot_in::<R>(e, b.wrapping_add(0xc + 0xc * axis), d).store();
    }
    let u = s.wrapping_add(0xc);
    for axis in 0..3u32 {
        let a = b.wrapping_add(0xc + 0xc * axis);
        let x = load_r::<R>(e, a) * load_r::<R>(e, u);
        let y = load_r::<R>(e, a + 4) * load_r::<R>(e, u + 4);
        let z = load_r::<R>(e, a + 8) * load_r::<R>(e, u + 8);
        local[3 + axis as usize] = ((y + x) + z).store();
    }
    let mut reflected = [false; 3];
    for axis in 0..3 {
        if R::ZERO > R::load(local[3 + axis]) {
            reflected[axis] = true;
            local[axis] = (-R::load(local[axis])).store();
            local[3 + axis] = (-R::load(local[3 + axis])).store();
        }
    }
    e.mem.set_u32(out, 0);
    let positive = [3usize, 4, 5].map(|slot| R::ZERO < R::load(local[slot]));
    let (sum_value, mut coordinates) = e.with_stack(0x1c, |e, frame| {
        let sum = frame.addr();
        let point = sum + 4;
        let direction = sum + 0x10;
        e.mem.set_u32(sum, 0);
        for (slot, &word) in (0u32..).zip(local.iter()) {
            e.mem.set_u32(point + 4 * slot, word);
        }
        let (p, dir, total) = (Ptr::new(point), Ptr::new(direction), Ptr::new(sum));
        match positive {
            [true, true, true] => typed_call!(
                FAMILY,
                0x00eb_4cd0,
                seg_box_case_no_zeros(e, nibox, parameter, total, p, dir)
            ),
            [true, true, false] => typed_call!(
                FAMILY,
                0x00eb_4de0,
                seg_box_case_one_zero(e, 0, 1, p, dir, nibox, 2, parameter, total)
            ),
            [true, false, true] => typed_call!(
                FAMILY,
                0x00eb_4de0,
                seg_box_case_one_zero(e, 0, 2, p, dir, nibox, 1, parameter, total)
            ),
            [true, false, false] => typed_call!(
                FAMILY,
                0x00eb_5010,
                seg_box_case_two_zeros(e, p, 1, 2, total, nibox, 0, dir, parameter)
            ),
            [false, true, true] => typed_call!(
                FAMILY,
                0x00eb_4de0,
                seg_box_case_one_zero(e, 1, 2, p, dir, nibox, 0, parameter, total)
            ),
            [false, true, false] => typed_call!(
                FAMILY,
                0x00eb_5010,
                seg_box_case_two_zeros(e, p, 0, 2, total, nibox, 1, dir, parameter)
            ),
            [false, false, true] => typed_call!(
                FAMILY,
                0x00eb_5010,
                seg_box_case_two_zeros(e, p, 0, 1, total, nibox, 2, dir, parameter)
            ),
            [false, false, false] => typed_call!(
                FAMILY,
                0x00eb_4490,
                seg_box_case_all_zeros(e, p, nibox, total)
            ),
        }
        let coordinates = [0u32, 4, 8].map(|offset| e.mem.u32(point + offset));
        (e.mem.u32(sum), coordinates)
    });
    let value = load_r::<R>(e, out);
    if !(value >= R::ZERO) {
        e.mem.set_u32(out, 0);
        let d = typed_call!(
            FAMILY,
            0x00eb_42e0,
            point_box(e, segment, nibox, out0, out1, out2)
        );
        return spill_r(R::narrow(d)).wide();
    }
    if R::ONE < value {
        e.mem.set_u32(out, 1.0f32.to_bits());
        return e.with_stack(12, |e, end| {
            store_r(e, end.addr(), load_r::<R>(e, s) + load_r::<R>(e, u));
            store_r(
                e,
                end.addr() + 4,
                load_r::<R>(e, u + 4) + load_r::<R>(e, s + 4),
            );
            store_r(
                e,
                end.addr() + 8,
                load_r::<R>(e, u + 8) + load_r::<R>(e, s + 8),
            );
            let d = typed_call!(
                FAMILY,
                0x00eb_42e0,
                point_box(e, end, nibox, out0, out1, out2)
            );
            spill_r(R::narrow(d)).wide()
        });
    }
    for (axis, word) in coordinates.iter_mut().enumerate() {
        if reflected[axis] {
            *word = (-R::load(*word)).store();
        }
    }
    for (target, word) in [out0, out1, out2].iter().zip(coordinates) {
        e.mem.set_u32(target.addr(), R::load(word).store());
    }
    R::load(sum_value).wide()
}

// Typed from 00eb50f0
/// `NiSqrDistance::Compute` (segment to oriented box).
pub fn segment_box(
    e: &mut Engine,
    segment: Ptr,
    nibox: Ptr,
    parameter: Ptr,
    out0: Ptr,
    out1: Ptr,
    out2: Ptr,
) -> f64 {
    if use_x87() {
        segment_box_in::<Main24>(e, segment, nibox, parameter, out0, out1, out2)
    } else {
        segment_box_in::<f64>(e, segment, nibox, parameter, out0, out1, out2)
    }
}

/// This module's functions, by exe address.
#[rustfmt::skip]
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ea_ff20, segment_parallelogram(Ptr, Ptr, Ptr, Ptr, Ptr) -> f64),
        entry!(0x00eb_3230, triangle_moving_segment(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr) -> f64),
        entry!(0x00eb_42e0, point_box(Ptr, Ptr, Ptr, Ptr, Ptr) -> f64),
        entry!(0x00eb_4490, seg_box_case_all_zeros(Ptr, Ptr, Ptr)),
        entry!(0x00eb_4590, seg_box_face(Ptr, u32, u32, Ptr, Ptr, u32, Ptr, Ptr, Ptr)),
        entry!(0x00eb_4cd0, seg_box_case_no_zeros(Ptr, Ptr, Ptr, Ptr, Ptr)),
        entry!(0x00eb_4de0, seg_box_case_one_zero(u32, u32, Ptr, Ptr, Ptr, u32, Ptr, Ptr)),
        entry!(0x00eb_5010, seg_box_case_two_zeros(Ptr, u32, u32, Ptr, Ptr, u32, Ptr, Ptr)),
        entry!(0x00eb_50f0, segment_box(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr) -> f64),
        entry!(0x00eb_6150, point_parallelogram(Ptr, Ptr, Ptr, Ptr) -> f64),
    ]
}
