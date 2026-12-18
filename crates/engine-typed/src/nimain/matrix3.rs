//! `NiMatrix3`: vertex transform, angle-axis extraction, transpose-times, tridiagonalization,
//! QL eigensolver, Euler conversions, snap, viewer string and binary load/save.

use super::helpers::{ni_alloc, read_u32_stream, write_u32_stream};
use super::math;
use super::plane::widen;
use super::quaternion::{dbl, fst, ld, magnitude, spill};
use crate::native::{float_precision, Main24, Real};
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_fsincos32, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// Exe constants for angle extraction, tolerances and viewer formatting.
const ONE_DOUBLE: u32 = 0x0101_2070;
const HALF_DOUBLE: u32 = 0x0101_1588;
const MINUS_ONE_DOUBLE: u32 = 0x0101_a6b0;
const FOUR_DOUBLE: u32 = 0x0101_db80;
const ANGLE_OFFSET_DOUBLE: u32 = 0x0101_2060;
const PI_FLOAT: u32 = 0x0109_afc0;
const HALF_PI_FLOAT: u32 = 0x011a_9444;
const AXIS_EPSILON: u32 = 0x0109_59f4;
const ZERO_EPSILON: u32 = 0x0109_afc4;
const VIEWER_FORMAT: u32 = 0x0109_afc8;

/// `NiSprintf` (`cdecl`: buffer, size, format, arguments).
const NI_SPRINTF: u32 = 0x00a3_05b0;

fn put9(e: &mut Engine, at: u32, words: [u32; 9]) {
    for (i, w) in words.iter().enumerate() {
        e.mem.set_u32(at + 4 * u32::try_from(i).unwrap_or(0), *w);
    }
}

fn about_x(sin: u32, cos: u32) -> [u32; 9] {
    let (one, zero) = (1.0f32.to_bits(), 0.0f32.to_bits());
    let minus_sin = x87_quiet_bits(sin) ^ 0x8000_0000;
    [one, zero, zero, zero, cos, sin, zero, minus_sin, cos]
}

fn about_y(sin: u32, cos: u32) -> [u32; 9] {
    let (one, zero) = (1.0f32.to_bits(), 0.0f32.to_bits());
    let minus_sin = x87_quiet_bits(sin) ^ 0x8000_0000;
    [cos, zero, minus_sin, zero, one, zero, sin, zero, cos]
}

fn about_z(sin: u32, cos: u32) -> [u32; 9] {
    let (one, zero) = (1.0f32.to_bits(), 0.0f32.to_bits());
    let minus_sin = x87_quiet_bits(sin) ^ 0x8000_0000;
    [cos, sin, zero, minus_sin, cos, zero, zero, zero, one]
}

fn compose(e: &mut Engine, this: Ptr, outer: [u32; 9], middle: [u32; 9], inner: [u32; 9]) {
    e.with_stack(0x90, |e, locals| {
        let (o, m, i, r) = (
            locals.addr(),
            locals.addr() + 0x24,
            locals.addr() + 0x48,
            locals.addr() + 0x6c,
        );
        put9(e, o, outer);
        put9(e, m, middle);
        put9(e, i, inner);
        let first = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_f8d0,
            crate::dispatch::math::multiply(e, Ptr::new(m), Ptr::new(r), Ptr::new(i))
        );
        let second = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_f8d0,
            crate::dispatch::math::multiply(e, Ptr::new(o), Ptr::new(m), first)
        );
        for word in 0..9 {
            let value = e.mem.u32(second.addr() + 4 * word);
            e.mem.set_u32(this.addr() + 4 * word, value);
        }
    });
}

fn crt_sqrt<R: Real>(e: &mut Engine, value: R) -> R {
    let arg = spill(value).wide();
    let root = typed_call!(
        crate::crt::FAMILY,
        0x00ec_6040,
        crate::crt::math::ci_sqrt(e, arg)
    );
    spill(R::narrow(root))
}

fn transform_vertices_in<R: Real>(
    e: &mut Engine,
    m: u32,
    t: u32,
    count: u32,
    source: u32,
    destination: u32,
) {
    for index in 0..count {
        let s = source.wrapping_add(index.wrapping_mul(12));
        let d = destination.wrapping_add(index.wrapping_mul(12));
        let x = ((ld::<R>(e, m) * ld::<R>(e, s) + ld::<R>(e, t))
            + ld::<R>(e, m + 4) * ld::<R>(e, s + 4))
            + ld::<R>(e, s + 8) * ld::<R>(e, m + 8);
        fst(e, d, x);
        let y = ((ld::<R>(e, m + 0xc) * ld::<R>(e, s) + ld::<R>(e, t + 4))
            + ld::<R>(e, m + 0x10) * ld::<R>(e, s + 4))
            + ld::<R>(e, m + 0x14) * ld::<R>(e, s + 8);
        fst(e, d + 4, y);
        let z = ((ld::<R>(e, m + 0x18) * ld::<R>(e, s) + ld::<R>(e, t + 8))
            + ld::<R>(e, s + 4) * ld::<R>(e, m + 0x1c))
            + ld::<R>(e, m + 0x20) * ld::<R>(e, s + 8);
        fst(e, d + 8, z);
    }
}

// Typed from 00a582f0
pub fn transform_vertices(
    e: &mut Engine,
    matrix: Ptr,
    translation: Ptr,
    count: u32,
    source: Ptr,
    destination: Ptr,
) {
    if float_precision() {
        transform_vertices_in::<Main24>(
            e,
            matrix.addr(),
            translation.addr(),
            count,
            source.addr(),
            destination.addr(),
        );
    } else {
        transform_vertices_in::<f64>(
            e,
            matrix.addr(),
            translation.addr(),
            count,
            source.addr(),
            destination.addr(),
        );
    }
}

fn axis_error<R: Real>(e: &Engine, m: u32, x: R, y: R, z: R) -> R {
    let row = |row: u32, own: R| {
        let sum = (x * ld::<R>(e, row) + y * ld::<R>(e, row + 4)) + z * ld::<R>(e, row + 8);
        spill(sum - own)
    };
    let (ex, ey, ez) = (row(m, x), row(m + 0xc, y), row(m + 0x18, z));
    spill((ey * ey + ex * ex) + ez * ez)
}

#[allow(clippy::neg_cmp_op_on_partial_ord)]
fn to_angle_axis_in<R: Real>(e: &mut Engine, m: u32, angle: u32, x: u32, y: u32, z: u32) {
    let one = dbl::<R>(e, ONE_DOUBLE);
    let half = dbl::<R>(e, HALF_DOUBLE);
    let trace = ((ld::<R>(e, m) + ld::<R>(e, m + 0x10)) + ld::<R>(e, m + 0x20)).store();
    let cosine = spill((R::load(trace) - one) * half);
    let minus_one = dbl::<R>(e, MINUS_ONE_DOUBLE);
    let value = if !(cosine > minus_one) {
        ld::<R>(e, PI_FLOAT)
    } else if !(R::ONE > cosine) {
        R::ZERO
    } else {
        let raw = typed_call!(
            crate::crt::FAMILY,
            0x00ec_a1d0,
            crate::crt::math_a::ci_acos(e, cosine.wide())
        );
        spill(R::narrow(raw))
    };
    fst(e, angle, spill(value));

    fst(e, x, ld::<R>(e, m + 0x14) - ld::<R>(e, m + 0x1c));
    fst(e, y, ld::<R>(e, m + 0x18) - ld::<R>(e, m + 8));
    let z_value = spill(ld::<R>(e, m + 4) - ld::<R>(e, m + 0xc));
    fst(e, z, z_value);
    let (xv, yv) = (ld::<R>(e, x), ld::<R>(e, y));
    let squares = z_value * z_value + (xv * xv + yv * yv);
    let length = crt_sqrt(e, squares);
    let epsilon = ld::<R>(e, AXIS_EPSILON);
    if length > epsilon {
        let inverse = spill(R::ONE / length);
        fst(e, x, ld::<R>(e, x) * inverse);
        fst(e, y, ld::<R>(e, y) * inverse);
        fst(e, z, inverse * ld::<R>(e, z));
        return;
    }
    if !(R::ONE < ld::<R>(e, angle)) {
        fst(e, x, R::ONE);
        fst(e, y, R::ZERO);
        fst(e, z, R::ZERO);
        return;
    }
    for (row, out) in [(m, x), (m + 0x10, y)] {
        let half_sum = (ld::<R>(e, row) + one) * half;
        let root = crt_sqrt(e, half_sum);
        fst(e, out, root);
    }
    let half_sum = (ld::<R>(e, m + 0x20) + one) * half;
    let z_value = crt_sqrt(e, half_sum);
    fst(e, z, z_value);
    if !(epsilon > axis_error(e, m, ld::<R>(e, x), ld::<R>(e, y), z_value)) {
        let negated = spill(-z_value);
        fst(e, z, negated);
        if !(epsilon > axis_error(e, m, ld::<R>(e, x), ld::<R>(e, y), negated)) {
            let negated = spill(-ld::<R>(e, y));
            fst(e, y, negated);
        }
    }
}

// Typed from 00a58550
pub fn to_angle_axis(e: &mut Engine, this: Ptr, angle: Ptr, x: Ptr, y: Ptr, z: Ptr) {
    if float_precision() {
        to_angle_axis_in::<Main24>(e, this.addr(), angle.addr(), x.addr(), y.addr(), z.addr());
    } else {
        to_angle_axis_in::<f64>(e, this.addr(), angle.addr(), x.addr(), y.addr(), z.addr());
    }
}

fn transpose_times_in<R: Real>(e: &mut Engine, a: u32, r: u32, b: u32) {
    type Product = (u32, u32);
    let entries: [(u32, [Product; 3]); 9] = [
        (0x00, [(b, a), (b + 0xc, a + 0xc), (b + 0x18, a + 0x18)]),
        (
            0x0c,
            [(a + 0x10, b + 0xc), (a + 4, b), (b + 0x18, a + 0x1c)],
        ),
        (
            0x18,
            [(a + 0x14, b + 0xc), (a + 8, b), (b + 0x18, a + 0x20)],
        ),
        (
            0x04,
            [(b + 4, a), (b + 0x10, a + 0xc), (a + 0x18, b + 0x1c)],
        ),
        (
            0x10,
            [(b + 0x10, a + 0x10), (b + 4, a + 4), (b + 0x1c, a + 0x1c)],
        ),
        (
            0x1c,
            [(b + 0x10, a + 0x14), (b + 4, a + 8), (b + 0x1c, a + 0x20)],
        ),
        (
            0x08,
            [(b + 8, a), (b + 0x14, a + 0xc), (a + 0x18, b + 0x20)],
        ),
        (
            0x14,
            [(b + 0x14, a + 0x10), (b + 8, a + 4), (b + 0x20, a + 0x1c)],
        ),
        (
            0x20,
            [(b + 0x14, a + 0x14), (b + 8, a + 8), (b + 0x20, a + 0x20)],
        ),
    ];
    for (offset, products) in entries {
        let term = |(loaded, operand): Product| ld::<R>(e, loaded) * ld::<R>(e, operand);
        let sum = (term(products[0]) + term(products[1])) + term(products[2]);
        fst(e, r + offset, sum);
    }
}

// Typed from 00a588a0
pub fn transpose_times(e: &mut Engine, this: Ptr, result: Ptr, other: Ptr) -> Ptr {
    if float_precision() {
        transpose_times_in::<Main24>(e, this.addr(), result.addr(), other.addr());
    } else {
        transpose_times_in::<f64>(e, this.addr(), result.addr(), other.addr());
    }
    result
}

#[allow(clippy::neg_cmp_op_on_partial_ord)]
fn tridiagonalize_in<R: Real>(e: &mut Engine, m: u32, d: u32, s: u32) -> bool {
    let quiet = |e: &Engine, at: u32| x87_quiet_bits(e.mem.u32(at));
    let (a, b) = (quiet(e, m + 4), quiet(e, m + 8));
    let (c11, c12, c22) = (quiet(e, m + 0x10), quiet(e, m + 0x14), quiet(e, m + 0x20));
    let first = quiet(e, m);
    e.mem.set_u32(d, first);
    let bv = R::load(b);
    let mag = magnitude(bv);
    let one = 1.0f32.to_bits();
    let zero = 0.0f32.to_bits();
    if !(mag >= ld::<R>(e, ZERO_EPSILON)) {
        e.mem.set_u32(d + 4, c11);
        e.mem.set_u32(d + 8, c22);
        e.mem.set_u32(s, a);
        e.mem.set_u32(s + 4, c12);
        put9(e, m, [one, zero, zero, zero, one, zero, zero, zero, one]);
        return false;
    }
    let av = R::load(a);
    let length = crt_sqrt(e, bv * bv + av * av);
    fst(e, s, length);
    let inverse = spill(R::ONE / length);
    let a = (inverse * R::load(a)).store();
    let b = (inverse * R::load(b)).store();
    let (av, bv) = (R::load(a), R::load(b));
    let (c11, c12, c22) = (R::load(c11), R::load(c12), R::load(c22));
    let difference_b = (c22 - c11) * bv;
    let q = spill((av + av) * c12 + difference_b);
    let qb = q * bv;
    fst(e, d + 4, c11 + qb);
    fst(e, d + 8, c22 - qb);
    fst(e, s + 4, c12 - q * av);
    let minus_a = (-av).store();
    put9(e, m, [one, zero, zero, zero, a, b, zero, b, minus_a]);
    true
}

// Typed from 00a58990
pub fn tridiagonalize(e: &mut Engine, this: Ptr, diagonal: Ptr, sub_diagonal: Ptr) -> bool {
    if float_precision() {
        tridiagonalize_in::<Main24>(e, this.addr(), diagonal.addr(), sub_diagonal.addr())
    } else {
        tridiagonalize_in::<f64>(e, this.addr(), diagonal.addr(), sub_diagonal.addr())
    }
}

fn rotate_pair<R: Real>(e: &mut Engine, a_at: u32, b_at: u32, cosine: R, sine: R) {
    let old_b = ld::<R>(e, b_at);
    let a_first = ld::<R>(e, a_at);
    fst(e, b_at, a_first * sine + old_b * cosine);
    let a_second = ld::<R>(e, a_at);
    fst(e, a_at, a_second * cosine - old_b * sine);
}

fn plane_rotation<R: Real>(e: &mut Engine, top: R, bottom: R, one: R) -> (R, R, R, bool) {
    let bottom_size = magnitude(bottom);
    let top_size = magnitude(top);
    let top_smaller = top_size <= bottom_size;
    let ratio = if top_smaller {
        spill(top / bottom)
    } else {
        spill(bottom / top)
    };
    let root = crt_sqrt(e, ratio * ratio + one);
    let first = spill(R::ONE / root);
    let second = spill(ratio * first);
    if top_smaller {
        (second, first, root, true)
    } else {
        (first, second, root, false)
    }
}

struct FinalBlock {
    low: u32,
    high: u32,
    between: u32,
    other: u32,
    sum: (u32, u32),
    rows: [(u32, u32); 3],
}

fn finish_block<R: Real>(e: &mut Engine, m: u32, d: u32, s: u32, block: &FinalBlock) -> bool {
    let (low, high, between) = (d + block.low, d + block.high, s + block.between);
    fst(e, s + block.other, R::ZERO);
    let low_size = magnitude(ld::<R>(e, low));
    let sizes = spill(low_size + magnitude(ld::<R>(e, high)));
    let between_size = magnitude(ld::<R>(e, between));
    if sizes == between_size + sizes {
        fst(e, between, R::ZERO);
        return true;
    }
    let sum = spill(ld::<R>(e, d + block.sum.0) + ld::<R>(e, d + block.sum.1));
    let difference = spill(ld::<R>(e, low) - ld::<R>(e, high));
    let four = dbl::<R>(e, FOUR_DOUBLE);
    let quadruple = (ld::<R>(e, between) * four) * ld::<R>(e, between);
    let discriminant = difference * difference + quadruple;
    let root = crt_sqrt(e, discriminant);
    let half = dbl::<R>(e, HALF_DOUBLE);
    let low_value = ((sum - root) * half).store();
    let high_value = ((sum + root) * half).store();
    let (x, y) = if difference >= R::ZERO {
        let x = x87_quiet_bits(e.mem.u32(between));
        (x, (ld::<R>(e, low) - R::load(low_value)).store())
    } else {
        let x = (ld::<R>(e, high) - R::load(low_value)).store();
        (x, x87_quiet_bits(e.mem.u32(between)))
    };
    let (xv, yv) = (R::load(x), R::load(y));
    let length = crt_sqrt(e, yv * yv + xv * xv);
    let inverse = spill(R::ONE / length);
    let cosine = spill(inverse * R::load(x));
    let sine = spill(inverse * R::load(y));
    for (a_at, b_at) in block.rows {
        rotate_pair(e, m + a_at, m + b_at, cosine, sine);
    }
    e.mem.set_u32(low, x87_quiet_bits(low_value));
    e.mem.set_u32(high, x87_quiet_bits(high_value));
    fst(e, between, R::ZERO);
    true
}

fn ql_algorithm_in<R: Real>(e: &mut Engine, m: u32, d: u32, s: u32) -> bool {
    let one = dbl::<R>(e, ONE_DOUBLE);
    for _ in 0..32 {
        let size1 = magnitude(ld::<R>(e, d + 4));
        let size0 = magnitude(ld::<R>(e, d));
        let upper = spill(size0 + size1);
        let e0_size = magnitude(ld::<R>(e, s));
        if upper == e0_size + upper {
            let block = FinalBlock {
                low: 4,
                high: 8,
                between: 4,
                other: 0,
                sum: (8, 4),
                rows: [(4, 8), (0x10, 0x14), (0x1c, 0x20)],
            };
            return finish_block::<R>(e, m, d, s, &block);
        }
        let lower = spill(size1 + magnitude(ld::<R>(e, d + 8)));
        let e1_size = magnitude(ld::<R>(e, s + 4));
        if lower == e1_size + lower {
            let block = FinalBlock {
                low: 0,
                high: 4,
                between: 0,
                other: 4,
                sum: (0, 4),
                rows: [(0, 4), (0xc, 0x10), (0x18, 0x1c)],
            };
            return finish_block::<R>(e, m, d, s, &block);
        }

        let e0 = ld::<R>(e, s);
        let g = spill((ld::<R>(e, d + 4) - ld::<R>(e, d)) / (e0 + e0));
        let r = crt_sqrt(e, R::ONE + g * g);
        let e1 = spill(ld::<R>(e, s + 4));
        let d2_minus_d0 = (ld::<R>(e, d + 8) - ld::<R>(e, d)).store();
        let denominator = if g >= R::ZERO { g + r } else { g - r };
        let f = spill(ld::<R>(e, s) / denominator + R::load(d2_minus_d0));

        let (cosine, sine, _, _) = plane_rotation(e, f, e1, one);
        rotate_pair(e, m + 4, m + 8, cosine, sine);
        rotate_pair(e, m + 0x10, m + 0x14, cosine, sine);
        rotate_pair(e, m + 0x1c, m + 0x20, cosine, sine);
        let e1 = ld::<R>(e, s + 4);
        let p = spill((ld::<R>(e, d + 4) - ld::<R>(e, d + 8)) * sine + (e1 + e1) * cosine);
        let e0_cosine = spill(ld::<R>(e, s) * cosine);
        let e0_sine = spill(ld::<R>(e, s) * sine);
        let w = spill(cosine * p - ld::<R>(e, s + 4));
        let p = spill(sine * p);

        let (cosine, sine, root, top_smaller) = plane_rotation(e, w, e0_sine, R::ONE);
        let scaled = if top_smaller { e0_sine } else { w };
        fst(e, s + 4, scaled * root);
        rotate_pair(e, m, m + 4, cosine, sine);
        rotate_pair(e, m + 0xc, m + 0x10, cosine, sine);
        rotate_pair(e, m + 0x18, m + 0x1c, cosine, sine);

        let g = spill(ld::<R>(e, d + 4) - p);
        fst(e, d + 8, p + ld::<R>(e, d + 8));
        let k = spill((ld::<R>(e, d) - g) * sine + (e0_cosine + e0_cosine) * cosine);
        fst(e, s, cosine * k - e0_cosine);
        let shift = spill(sine * k);
        fst(e, d + 4, g + shift);
        fst(e, d, ld::<R>(e, d) - shift);
    }
    false
}

// Typed from 00a58b00
pub fn ql_algorithm(e: &mut Engine, this: Ptr, diagonal: Ptr, sub_diagonal: Ptr) -> bool {
    if float_precision() {
        ql_algorithm_in::<Main24>(e, this.addr(), diagonal.addr(), sub_diagonal.addr())
    } else {
        ql_algorithm_in::<f64>(e, this.addr(), diagonal.addr(), sub_diagonal.addr())
    }
}

fn call_fast_atan2<R: Real>(e: &mut Engine, first_bits: u32, second_bits: u32) -> R {
    let ans = typed_call!(
        super::FAMILY,
        0x00a8_11f0,
        math::fast_atan2(e, f32::from_bits(first_bits), f32::from_bits(second_bits))
    );
    R::load(ans.to_bits())
}

#[allow(clippy::neg_cmp_op_on_partial_ord)]
fn to_euler_xyz_in<R: Real>(
    e: &mut Engine,
    m: u32,
    x_angle: u32,
    y_angle: u32,
    z_angle: u32,
) -> bool {
    let a = spill(ld::<R>(e, m + 8));
    let minus_one = dbl::<R>(e, MINUS_ONE_DOUBLE);
    let half_pi = ld::<R>(e, HALF_PI_FLOAT);
    let local = if !(a > minus_one) {
        (-half_pi).store()
    } else if !(R::ONE > a) {
        half_pi.store()
    } else {
        let angle = typed_call!(
            crate::crt::FAMILY,
            0x00ec_9650,
            crate::crt::arith::ci_asin(e, a.wide())
        );
        spill(R::narrow(angle)).store()
    };
    let half_pi = ld::<R>(e, HALF_PI_FLOAT);
    let y = spill(-R::load(local));
    fst(e, y_angle, y);
    let negated = |e: &Engine, at: u32| (-ld::<R>(e, at)).store();
    let copied = |e: &Engine, at: u32| ld::<R>(e, at).store();
    if y < half_pi {
        if -half_pi < y {
            let (first, second) = (negated(e, m + 0x14), copied(e, m + 0x20));
            let x = call_fast_atan2::<R>(e, first, second);
            fst(e, x_angle, -x);
            let (first, second) = (negated(e, m + 4), copied(e, m));
            let z = call_fast_atan2::<R>(e, first, second);
            fst(e, z_angle, -z);
            return true;
        }
        let (first, second) = (copied(e, m + 0xc), copied(e, m + 0x10));
        let r = call_fast_atan2::<R>(e, first, second).store();
        fst(e, z_angle, R::ZERO);
        let offset = dbl::<R>(e, ANGLE_OFFSET_DOUBLE);
        fst(e, x_angle, R::load(r) - offset);
        return false;
    }
    let (first, second) = (copied(e, m + 0xc), copied(e, m + 0x10));
    let r = call_fast_atan2::<R>(e, first, second).store();
    fst(e, z_angle, R::ZERO);
    fst(e, x_angle, R::ZERO - R::load(r));
    false
}

// Typed from 00a592c0
pub fn to_euler_angles_xyz(
    e: &mut Engine,
    this: Ptr,
    x_angle: Ptr,
    y_angle: Ptr,
    z_angle: Ptr,
) -> bool {
    if float_precision() {
        to_euler_xyz_in::<Main24>(
            e,
            this.addr(),
            x_angle.addr(),
            y_angle.addr(),
            z_angle.addr(),
        )
    } else {
        to_euler_xyz_in::<f64>(
            e,
            this.addr(),
            x_angle.addr(),
            y_angle.addr(),
            z_angle.addr(),
        )
    }
}

#[allow(clippy::neg_cmp_op_on_partial_ord)]
fn to_euler_zxy_in<R: Real>(
    e: &mut Engine,
    m: u32,
    z_angle: u32,
    x_angle: u32,
    y_angle: u32,
) -> bool {
    let value = spill(ld::<R>(e, m + 0x1c));
    let minus_one = dbl::<R>(e, MINUS_ONE_DOUBLE);
    let half_pi = ld::<R>(e, HALF_PI_FLOAT);
    let local = if !(value > minus_one) {
        (-half_pi).store()
    } else if !(R::ONE > value) {
        half_pi.store()
    } else {
        let angle = typed_call!(
            crate::crt::FAMILY,
            0x00ec_9650,
            crate::crt::arith::ci_asin(e, value.wide())
        );
        spill(R::narrow(angle)).store()
    };
    let x = spill(-R::load(local));
    fst(e, x_angle, x);
    let negated = |e: &Engine, at: u32| (-ld::<R>(e, at)).store();
    let copied = |e: &Engine, at: u32| x87_quiet_bits(e.mem.u32(at));
    if x < half_pi {
        if -half_pi < x {
            let (first, second) = (negated(e, m + 4), copied(e, m + 0x10));
            let z = call_fast_atan2::<R>(e, first, second);
            fst(e, z_angle, -z);
            let (first, second) = (negated(e, m + 0x18), copied(e, m + 0x20));
            let y = call_fast_atan2::<R>(e, first, second);
            fst(e, y_angle, -y);
            return true;
        }
        let (first, second) = (copied(e, m + 8), copied(e, m));
        let r = call_fast_atan2::<R>(e, first, second).store();
        fst(e, y_angle, R::ZERO);
        let offset = dbl::<R>(e, ANGLE_OFFSET_DOUBLE);
        fst(e, z_angle, R::load(r) - offset);
        return false;
    }
    let (first, second) = (copied(e, m + 8), copied(e, m));
    let r = call_fast_atan2::<R>(e, first, second).store();
    fst(e, y_angle, R::ZERO);
    fst(e, z_angle, R::ZERO - R::load(r));
    false
}

// Typed from 00a59400
pub fn to_euler_angles_zxy(
    e: &mut Engine,
    this: Ptr,
    z_angle: Ptr,
    x_angle: Ptr,
    y_angle: Ptr,
) -> bool {
    if float_precision() {
        to_euler_zxy_in::<Main24>(
            e,
            this.addr(),
            z_angle.addr(),
            x_angle.addr(),
            y_angle.addr(),
        )
    } else {
        to_euler_zxy_in::<f64>(
            e,
            this.addr(),
            z_angle.addr(),
            x_angle.addr(),
            y_angle.addr(),
        )
    }
}

// Typed from 00a59540
pub fn from_euler_angles_xyz(e: &mut Engine, this: Ptr, x: f32, y: f32, z: f32) {
    let (sx, cx) = x87_fsincos32(x.to_bits());
    let (sy, cy) = x87_fsincos32(y.to_bits());
    let (sz, cz) = x87_fsincos32(z.to_bits());
    compose(e, this, about_x(sx, cx), about_y(sy, cy), about_z(sz, cz));
}

// Typed from 00a59660
pub fn from_euler_angles_zxy(e: &mut Engine, this: Ptr, z: f32, x: f32, y: f32) {
    let (sx, cx) = x87_fsincos32(x.to_bits());
    let (sy, cy) = x87_fsincos32(y.to_bits());
    let (sz, cz) = x87_fsincos32(z.to_bits());
    compose(e, this, about_z(sz, cz), about_x(sx, cx), about_y(sy, cy));
}

// Typed from 00a59780
pub fn from_euler_angles_zyx(e: &mut Engine, this: Ptr, z: f32, y: f32, x: f32) {
    let (sx, cx) = x87_fsincos32(x.to_bits());
    let (sy, cy) = x87_fsincos32(y.to_bits());
    let (sz, cz) = x87_fsincos32(z.to_bits());
    compose(e, this, about_z(sz, cz), about_y(sy, cy), about_x(sx, cx));
}

// Typed from 00a598a0
pub fn snap(e: &mut Engine, this: Ptr) {
    let limit = f32::from_bits(e.mem.u32(ZERO_EPSILON));
    for entry in 0..9 {
        let at = this.addr() + 4 * entry;
        let bits = e.mem.u32(at);
        let value = f32::from_bits(bits);
        let size = f32::from_bits(x87_quiet_bits(bits) & 0x7fff_ffff);
        if size <= limit && value != 0.0 {
            e.mem.set_u32(at, 0.0f32.to_bits());
        }
    }
}

// Typed from 00a598f0
pub fn get_viewer_string(e: &mut Engine, this: Ptr, prefix: Ptr) -> Ptr {
    let mut length = 0u32;
    while e.mem.u8(prefix.addr().wrapping_add(length)) != 0 {
        length = length.wrapping_add(1);
    }
    let size = length.wrapping_add(0x80);
    let buffer = ni_alloc(e, size);
    let mut words = args![buffer, size, VIEWER_FORMAT, prefix];
    for entry in 0..9 {
        let value = widen(e.mem.u32(this.addr() + 4 * entry));
        words.extend(args![value]);
    }
    e.call(NI_SPRINTF, &words);
    Ptr::new(buffer)
}

// Typed from 00a59980
pub fn eigen_solve_symmetric(e: &mut Engine, this: Ptr, eigenvalues: Ptr, eigenvectors: Ptr) {
    e.with_stack(0x2c, |e, frame| {
        let sub_diagonal = frame;
        let copy = frame.addr() + 8;
        for word in 0..9 {
            let value = e.mem.u32(this.addr() + 4 * word);
            e.mem.set_u32(copy + 4 * word, value);
        }
        let flipped = typed_call!(
            super::FAMILY,
            0x00a5_8990,
            tridiagonalize(e, Ptr::new(copy), eigenvalues, sub_diagonal)
        );
        typed_call!(
            super::FAMILY,
            0x00a5_8b00,
            ql_algorithm(e, Ptr::new(copy), eigenvalues, sub_diagonal)
        );
        let out = eigenvectors.addr();
        for (index, source) in [0u32, 3, 6, 1, 4, 7].into_iter().enumerate() {
            let value = x87_quiet_bits(e.mem.u32(copy + 4 * source));
            e.mem
                .set_u32(out + 4 * u32::try_from(index).unwrap_or(0), value);
        }
        for (index, source) in [(6u32, 2u32), (7, 5), (8, 8)] {
            let bits = x87_quiet_bits(e.mem.u32(copy + 4 * source));
            let value = if flipped { bits ^ 0x8000_0000 } else { bits };
            e.mem.set_u32(out + 4 * index, value);
        }
    });
}

// Typed from 00a59a30
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.with_stack(4, |e, count| {
        for word in 0..9 {
            read_u32_stream(e, stream, this.addr() + 4 * word, count.addr());
        }
    });
}

// Typed from 00a59a90
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(super::FAMILY, 0x00a5_98a0, snap(e, this));
    e.with_stack(4, |e, count| {
        for word in 0..9 {
            write_u32_stream(e, stream, this.addr() + 4 * word, count.addr());
        }
    });
}

// Typed from 00a85520
pub fn scale(e: &mut Engine, this: Ptr, result: Ptr, factor: f32) -> Ptr {
    let (m, r) = (this.addr(), result.addr());
    let s = x87_load32(factor.to_bits());
    e.mem
        .set_u32(r, x87_store32(x87_mul(x87_load32(e.mem.u32(m)), s)));
    for i in 1..8u32 {
        let product = x87_mul(x87_load32(e.mem.u32(m.wrapping_add(4 * i))), s);
        e.mem.set_u32(r.wrapping_add(4 * i), x87_store32(product));
    }
    let last = x87_mul(s, x87_m32(e.mem.u32(m.wrapping_add(0x20))));
    e.mem.set_u32(r.wrapping_add(0x20), x87_store32(last));
    result
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a5_82f0, transform_vertices(Ptr, Ptr, u32, Ptr, Ptr)),
        entry!(0x00a5_8550, to_angle_axis(Ptr, Ptr, Ptr, Ptr, Ptr)),
        entry!(0x00a5_88a0, transpose_times(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00a5_8990, tridiagonalize(Ptr, Ptr, Ptr) -> bool),
        entry!(0x00a5_8b00, ql_algorithm(Ptr, Ptr, Ptr) -> bool),
        entry!(
            0x00a5_92c0,
            to_euler_angles_xyz(Ptr, Ptr, Ptr, Ptr) -> bool
        ),
        entry!(
            0x00a5_9400,
            to_euler_angles_zxy(Ptr, Ptr, Ptr, Ptr) -> bool
        ),
        entry!(0x00a5_9540, from_euler_angles_xyz(Ptr, f32, f32, f32)),
        entry!(0x00a5_9660, from_euler_angles_zxy(Ptr, f32, f32, f32)),
        entry!(0x00a5_9780, from_euler_angles_zyx(Ptr, f32, f32, f32)),
        entry!(0x00a5_98a0, snap(Ptr)),
        entry!(0x00a5_98f0, get_viewer_string(Ptr, Ptr) -> Ptr),
        entry!(0x00a5_9980, eigen_solve_symmetric(Ptr, Ptr, Ptr)),
        entry!(0x00a5_9a30, load_binary(Ptr, Ptr)),
        entry!(0x00a5_9a90, save_binary(Ptr, Ptr)),
        entry!(0x00a8_5520, scale(Ptr, Ptr, f32) -> Ptr),
    ]
}
