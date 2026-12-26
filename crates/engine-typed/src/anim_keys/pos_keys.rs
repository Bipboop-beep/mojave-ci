//! The position keys (the Xbox PDB's `NiPosKey` source unit): `NiPosKey::GenInterp` and the key
//! types' interpolation functions it reaches through the table at `011f3ca8` (none: the zero point;
//! linear; Bezier and TCB, the cubic of the key's precomputed coefficients). Native maths at the
//! running thread's precision ([`Real`]), each float the exe stores rounded to a float (these
//! functions store every step).
//!
//! `GenInterp` does the interpolation of a known key type in place, with no call: a table word
//! holding one of the functions here. Any other word is called by address as the exe does.

use super::float_keys::hermite_split;
use super::key_ops::{commit_inserted_keys, grow_and_split_keys, insert_position};
use super::search::{ratio, round, search, LOWEST_TIME};
use super::{Keys, FAMILY};
use crate::native::{directed_rounding, float_precision, Main24, Real};
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_load32, x87_quiet_bits, x87_store32};
use engine_core::{args, typed_call, Engine};

/// The position key types' interpolation functions, one word per key type (`cdecl`, (ratio, key,
/// next key, &point)).
const INTERPOLATIONS: u32 = 0x011f_3ca8;
/// The functions the table holds (`00a276a0`'s and `00a298f0`'s registrations): none (key type 0),
/// linear (1), Bezier (2) and TCB (3).
pub(crate) const NO_INTERPOLATION: u32 = 0x00a2_7470;
pub(crate) const LINEAR: u32 = 0x00a2_a7f0;
pub(crate) const BEZIER: u32 = 0x00a2_7c80;
pub(crate) const TCB: u32 = 0x00a2_af70;
/// The zero point the empty interpolation copies (`011f426c`, three floats).
const ZERO_POINT: u32 = 0x011f_426c;

/// A float word as `R`.
#[inline(always)]
fn ld<R: Real>(e: &Engine, at: u32) -> R {
    R::load(e.mem.u32(at))
}

/// The linear interpolation `next * t + key * (1 - t)` of the two keys' points (+4), each product
/// and sum stored as a float, in the exe's order of operands.
fn linear_point<R: Real>(e: &Engine, t: R, key: u32, next: u32) -> [u32; 3] {
    let rest = round(R::ONE - t);
    let k = |i: u32| ld::<R>(e, key.wrapping_add(4 + 4 * i));
    let n = |i: u32| ld::<R>(e, next.wrapping_add(4 + 4 * i));
    let a = [round(k(0) * rest), round(k(1) * rest), round(rest * k(2))];
    let b = [round(n(0) * t), round(n(1) * t), round(t * n(2))];
    [
        (b[0] + a[0]).store(),
        (a[1] + b[1]).store(),
        (b[2] + a[2]).store(),
    ]
}

/// The cubic `point + t (tangent + t (a + t b))` of one key, with its point at +4 and its tangent
/// and coefficients at `tangent`, `a` and `b`, every step stored as a float (the Bezier and TCB
/// keys).
fn cubic_point(e: &Engine, t: u32, key: u32, tangent: u32, a: u32, b: u32) -> [u32; 3] {
    // FLD quiets the coefficient and ratio NaNs. Keep the x87 choice when
    // two NaNs meet, at either precision, including the in-place path.
    let t = Main24::load(t);
    let at = |offset: u32, i: u32| ld::<Main24>(e, key.wrapping_add(offset + 4 * i));
    let lane = |i: u32| {
        let bt = round(at(b, i) * t);
        let sum = round(at(a, i) + bt);
        let scaled = round(sum * t);
        let inner = round(at(tangent, i) + scaled);
        let outer = round(inner * t);
        (at(4, i) + outer).store()
    };
    [lane(0), lane(1), lane(2)]
}

/// What the key type's function `function` writes for the ratio `t` between `key` and `next`, done
/// in place; `None` for a function this does not know.
pub(crate) fn interpolate<R: Real>(
    e: &Engine,
    function: u32,
    t: u32,
    key: u32,
    next: u32,
) -> Option<[u32; 3]> {
    Some(match function {
        NO_INTERPOLATION => [0u32, 4, 8].map(|o| e.mem.u32(ZERO_POINT + o)),
        LINEAR => linear_point(e, R::load(t), key, next),
        BEZIER => cubic_point(e, t, key, 0x1c, 0x28, 0x34),
        TCB => cubic_point(e, t, key, 0x28, 0x34, 0x40),
        _ => return None,
    })
}

/// `GenInterp`'s point, updating `last_index` (see [`gen_interp`]).
pub(crate) fn point<R: Real>(
    e: &mut Engine,
    time: f32,
    keys: u32,
    key_type: u32,
    count: u32,
    last_index: &mut u32,
    key_size: u32,
) -> [u32; 3] {
    if count == 1 || time == LOWEST_TIME {
        return [4u32, 8, 0xc].map(|o| e.mem.u32(keys.wrapping_add(o)));
    }
    let keys = Keys::new(keys, key_size);
    let time = f64::from(time);
    let found = search(e, time, keys, count, *last_index);
    let t = ratio::<R>(time, &found);
    let (key, next) = (keys.at(found.index), keys.at(found.next_index));
    *last_index = found.index;
    let function = e
        .mem
        .u32(INTERPOLATIONS.wrapping_add(key_type.wrapping_mul(4)));
    if let Some(point) = interpolate::<R>(e, function, t, key, next) {
        return point;
    }
    e.with_stack(12, |e, local| {
        e.call(function, &args![t, key, next, local]);
        [0u32, 4, 8].map(|o| e.mem.u32(local.addr() + o))
    })
}

// Typed from 00a27490
/// `NiPosKey::GenInterp` (Xbox PDB, `cdecl`, the point returned through `result`): with one key, or
/// at time `-FLT_MAX`, the first key's point (+4). Otherwise the key search and the key type's
/// interpolation (the table at `011f3ca8`) between the keys `index` and `next_index` with the
/// ratio; the last index becomes `index`. A search running off the end still interpolates (towards
/// the key at `next_index`, past the array). Answers `result`.
#[allow(clippy::too_many_arguments)]
pub fn gen_interp(
    e: &mut Engine,
    result: Ptr,
    time: f32,
    keys: Ptr,
    key_type: u32,
    count: u32,
    last_index: Ptr,
    key_size: u8,
) -> Ptr {
    let size = u32::from(key_size);
    let (result, keys, last_index) = (result.addr(), keys.addr(), last_index.addr());
    Ptr::new(gen_interp_at(
        e, result, time, keys, key_type, count, last_index, size,
    ))
}

/// [`gen_interp`] on plain words (the key size its low byte), for a caller that does it in place
/// with the call noted. Answers `result`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn gen_interp_at(
    e: &mut Engine,
    result: u32,
    time: f32,
    keys: u32,
    key_type: u32,
    count: u32,
    last_index: u32,
    key_size: u32,
) -> u32 {
    let first = count == 1 || time == LOWEST_TIME;
    let mut last = if first { 0 } else { e.mem.u32(last_index) };
    let size = key_size & 0xff;
    let point = if directed_rounding() {
        point::<Main24>(e, time, keys, key_type, count, &mut last, size)
    } else if float_precision() {
        point::<f32>(e, time, keys, key_type, count, &mut last, size)
    } else {
        point::<f64>(e, time, keys, key_type, count, &mut last, size)
    };
    if !first {
        e.mem.set_u32(last_index, last);
    }
    for (i, word) in (0u32..).zip(point) {
        e.mem.set_u32(result.wrapping_add(4 * i), word);
    }
    result
}

/// One of the table's functions as the exe registers it: [`interpolate`] with `function`, the point
/// stored at `result`.
fn interpolation(e: &mut Engine, function: u32, t: f32, key: Ptr, next: Ptr, result: Ptr) {
    let (t, key, next) = (t.to_bits(), key.addr(), next.addr());
    let point = if directed_rounding() {
        interpolate::<Main24>(e, function, t, key, next)
    } else if float_precision() {
        interpolate::<f32>(e, function, t, key, next)
    } else {
        interpolate::<f64>(e, function, t, key, next)
    };
    for (i, word) in (0u32..).zip(point.into_iter().flatten()) {
        e.mem.set_u32(result.addr().wrapping_add(4 * i), word);
    }
}

// Typed from 00a27470
/// The position keys' function for no interpolation (`cdecl`, (ratio, key, next key, &point)): the
/// zero point (`011f426c`) at `point`; the other words are not read.
pub fn none(e: &mut Engine, t: f32, key: Ptr, next: Ptr, result: Ptr) {
    interpolation(e, NO_INTERPOLATION, t, key, next, result);
}

// Typed from 00a2a7f0
/// The linear position keys' interpolation (`cdecl`, (ratio, key, next key, &point)): `next * t +
/// key * (1 - t)` of the two keys' points (+4), each product and sum stored as a float.
pub fn linear(e: &mut Engine, t: f32, key: Ptr, next: Ptr, result: Ptr) {
    interpolation(e, LINEAR, t, key, next, result);
}

// Typed from 00a27c80
/// The Bezier position keys' interpolation (`cdecl`, (ratio, key, next key (not read), &point)):
/// per lane `point + t (tangent + t (a + t b))` with the key's point (+4), outgoing tangent (+0x1c)
/// and coefficients a (+0x28) and b (+0x34), each step stored as a float.
pub fn bezier(e: &mut Engine, t: f32, key: Ptr, next: Ptr, result: Ptr) {
    interpolation(e, BEZIER, t, key, next, result);
}

// Typed from 00a2af70
/// The TCB position keys' interpolation (`cdecl`, (ratio, key, next key (not read), &point)): the
/// same cubic with the key's outgoing tangent at +0x28 and coefficients at +0x34 and +0x40.
pub fn tcb(e: &mut Engine, t: f32, key: Ptr, next: Ptr, result: Ptr) {
    interpolation(e, TCB, t, key, next, result);
}

/// The Bezier position keys' cubic, as their derivatives read it: the key's value (+4), out
/// tangent (+0x1c) and its two coefficients `a` (+0x28) and `b` (+0x34), three floats each.
const CUBIC_TANGENT: u32 = 0x1c;
const CUBIC_A: u32 = 0x28;
const CUBIC_B: u32 = 0x34;

/// Three floats at `at`, as `R`.
fn three<R: Real>(e: &Engine, at: u32) -> [R; 3] {
    [0u32, 4, 8].map(|offset| R::load(e.mem.u32(at.wrapping_add(offset))))
}

/// The cubic's first derivative at `t` at precision `R`: per lane `out + (2a + 3t * b) * t`, each
/// step rounded to a float as the exe stores it.
pub(crate) fn slope<R: Real>(e: &Engine, t: f32, key: u32) -> [u32; 3] {
    let t = R::load(t.to_bits());
    let two = R::ONE + R::ONE;
    let three_t = round((two + R::ONE) * t);
    let [a0, a1, a2] = three::<R>(e, key.wrapping_add(CUBIC_A));
    let [b0, b1, b2] = three::<R>(e, key.wrapping_add(CUBIC_B));
    let [o0, o1, o2] = three::<R>(e, key.wrapping_add(CUBIC_TANGENT));
    let lane = |out: R, a: R, b: R| {
        let sum = round(round(a * two) + round(b * three_t));
        (out + round(sum * t)).store()
    };
    [lane(o0, a0, b0), lane(o1, a1, b1), lane(o2, a2, b2)]
}

/// The cubic's second derivative at `t` at precision `R`: per lane `2a + 6t * b`.
fn curvature<R: Real>(e: &Engine, t: f32, key: u32) -> [u32; 3] {
    let two = R::ONE + R::ONE;
    let six = two * (two + R::ONE);
    let six_t = round(R::load(t.to_bits()) * six);
    let [a0, a1, a2] = three::<R>(e, key.wrapping_add(CUBIC_A));
    let [b0, b1, b2] = three::<R>(e, key.wrapping_add(CUBIC_B));
    let lane = |a: R, b: R| (round(a * two) + round(b * six_t)).store();
    [lane(a0, b0), lane(a1, b1), lane(a2, b2)]
}

/// Three words at `at`.
fn set_three(e: &mut Engine, at: u32, words: [u32; 3]) {
    for (i, word) in (0u32..).zip(words) {
        e.mem.set_u32(at.wrapping_add(4 * i), word);
    }
}

// Typed from 00a27d60
/// The Bezier position keys' first derivative (no Xbox PDB name; `cdecl`, (time, key, next key (not
/// read), &out); the first derivative table's position row holds it): per lane `out + (2a + 3t *
/// b) * t` from the key's cubic, at the running thread's precision.
pub fn bezier_slope(e: &mut Engine, t: f32, key: Ptr, _next: u32, out: Ptr) {
    let words = if directed_rounding() {
        slope::<Main24>(e, t, key.addr())
    } else if float_precision() {
        slope::<f32>(e, t, key.addr())
    } else {
        slope::<f64>(e, t, key.addr())
    };
    set_three(e, out.addr(), words);
}

// Typed from 00a27e40
/// The Bezier position keys' second derivative (no Xbox PDB name; `cdecl`, (time, key, next key (not
/// read), &out)): per lane `2a + 6t * b` from the key's cubic, at the running thread's precision.
pub fn bezier_curvature(e: &mut Engine, t: f32, key: Ptr, _next: u32, out: Ptr) {
    let words = if directed_rounding() {
        curvature::<Main24>(e, t, key.addr())
    } else if float_precision() {
        curvature::<f32>(e, t, key.addr())
    } else {
        curvature::<f64>(e, t, key.addr())
    };
    set_three(e, out.addr(), words);
}

/// Default 3D point when `count == 0` (`011f365c`).
const NO_KEYS_POINT: u32 = 0x011f_365c;
/// Position-key row (row 1) of first and second derivative tables.
const FIRST_DERIVATIVES: u32 = 0x011f_3c18;
const SECOND_DERIVATIVES: u32 = 0x011f_3b88;
/// Flat-curvature threshold `1e-6` (`010959f4`).
const FLAT_CURVATURE: u32 = 0x0109_59f4;
/// `double` constants `2.0` and `3.0` in `.rdata`.
const TWO_DOUBLE: u32 = 0x0101_1590;
const THREE_DOUBLE: u32 = 0x0102_1928;
/// Curvature sample count (`int`) and step (`float`) globals.
const CURVATURE_SAMPLES: u32 = 0x011a_7ed4;
const CURVATURE_STEP: u32 = 0x011f_3658;
/// Size of one Bezier position key (`NiBezPosKey`).
const BEZ_POS_KEY_SIZE: u32 = 0x40;

fn copy_words(e: &mut Engine, to: u32, from: u32, words: u32) {
    for i in 0..words {
        let word = e.mem.u32(from.wrapping_add(4 * i));
        e.mem.set_u32(to.wrapping_add(4 * i), word);
    }
}

// Typed from 00a276a0
/// `NiPosKey::GenInterpDefault`: copies default/endpoint point or delegates to
/// `NiPosKey::GenInterp` starting at index 0.
pub fn gen_interp_default(
    e: &mut Engine,
    result: Ptr,
    time: f32,
    keys: Ptr,
    kind: u32,
    count: u32,
    size: u32,
) -> Ptr {
    if count == 0 {
        copy_words(e, result.addr(), NO_KEYS_POINT, 3);
        return result;
    }
    let t = x87_load32(time.to_bits());
    if x87_load32(e.mem.u32(keys.addr())) > t {
        copy_words(e, result.addr(), keys.addr() + 4, 3);
        return result;
    }
    let last = count.wrapping_sub(1).wrapping_mul(size & 0xff);
    let last = keys.addr().wrapping_add(last);
    if x87_load32(e.mem.u32(last)) < t {
        copy_words(e, result.addr(), last.wrapping_add(4), 3);
        return result;
    }
    e.with_stack(4, |e, last_index| {
        e.mem.set_u32(last_index.addr(), 0);
        let t_bits = x87_store32(t);
        typed_call!(
            FAMILY,
            0x00a2_7490,
            gen_interp(
                e,
                result,
                crate::word_as(t_bits),
                keys,
                kind,
                count,
                last_index,
                crate::word_as(size)
            );
            words result, t_bits, keys, kind, count, last_index, size
        );
    });
    result
}

#[allow(clippy::too_many_arguments)]
fn curve_frame_at<R: Real>(
    e: &mut Engine,
    time: f32,
    key: Ptr,
    next: Ptr,
    kind: u32,
    tangent: Ptr,
    normal: Ptr,
    binormal: Ptr,
    curvature: Ptr,
) {
    let first_derivative = e
        .mem
        .u32(FIRST_DERIVATIVES.wrapping_add(kind.wrapping_mul(4)));
    let second_derivative = e
        .mem
        .u32(SECOND_DERIVATIVES.wrapping_add(kind.wrapping_mul(4)));
    let t = x87_quiet_bits(time.to_bits());
    let (x, y, z, d2x, d2y, d2z) = e.with_stack(0x18, |e, locals| {
        let d1 = locals.addr();
        let d2 = d1 + 0xc;
        e.call(first_derivative, &args![t, key, next, d1]);
        e.call(second_derivative, &args![t, key, next, d2]);
        (
            ld::<R>(e, d1),
            ld::<R>(e, d1 + 4),
            ld::<R>(e, d1 + 8),
            ld::<R>(e, d2),
            ld::<R>(e, d2 + 4),
            ld::<R>(e, d2 + 8),
        )
    });
    let speed2 = round((y * y + x * x) + z * z);
    let speed_raw = typed_call!(
        crate::crt::FAMILY,
        0x00ec_6040,
        crate::crt::math::ci_sqrt(e, f64::from(f32::from_bits(speed2.store())))
    );
    let speed = round(R::narrow(speed_raw));
    let inverse = round(R::ONE / speed);
    let tx = (x * inverse).store();
    let ty = (y * inverse).store();
    let tz = (inverse * z).store();
    let t_at = tangent.addr();
    e.mem.set_u32(t_at, tx);
    e.mem.set_u32(t_at + 4, ty);
    e.mem.set_u32(t_at + 8, tz);
    let cx = round(d2z * y - d2y * z);
    let cy = round(z * d2x - x * d2z);
    let cz = round(x * d2y - d2x * y);
    let cross2 = round((cy * cy + cx * cx) + cz * cz);
    let cross_raw = typed_call!(
        crate::crt::FAMILY,
        0x00ec_6040,
        crate::crt::math::ci_sqrt(e, f64::from(f32::from_bits(cross2.store())))
    );
    let cross = round(R::narrow(cross_raw));
    let bend = ((cross * inverse) * inverse).store();
    let bend_quiet = x87_quiet_bits(bend);
    e.mem.set_u32(curvature.addr(), bend_quiet);
    let size = R::load(bend_quiet & 0x7fff_ffff);
    let flat = ld::<R>(e, FLAT_CURVATURE);
    let n_at = normal.addr();
    if flat < size {
        let dot = round(d2z * z + (d2x * x + d2y * y));
        let px = round(x * dot);
        let py = round(y * dot);
        let pz = round(dot * z);
        let qx = round(d2x * speed2);
        let qy = round(d2y * speed2);
        let qz = round(speed2 * d2z);
        e.mem.set_u32(n_at, (qx - px).store());
        e.mem.set_u32(n_at + 4, (qy - py).store());
        e.mem.set_u32(n_at + 8, (qz - pz).store());
    } else {
        e.mem.set_u32(curvature.addr(), 0);
        let abs_at = |e: &Engine, at: u32| R::load(x87_quiet_bits(e.mem.u32(at)) & 0x7fff_ffff);
        let use_xy = flat < abs_at(e, t_at) || flat < abs_at(e, t_at + 4);
        if use_xy {
            let word = x87_quiet_bits(e.mem.u32(t_at + 4));
            e.mem.set_u32(n_at, word);
            let word = x87_quiet_bits(e.mem.u32(t_at)) ^ 0x8000_0000;
            e.mem.set_u32(n_at + 4, word);
            e.mem.set_u32(n_at + 8, 0);
        } else {
            let word = x87_quiet_bits(e.mem.u32(t_at + 4));
            e.mem.set_u32(n_at + 8, word);
            let word = x87_quiet_bits(e.mem.u32(t_at + 8)) ^ 0x8000_0000;
            e.mem.set_u32(n_at + 4, word);
            e.mem.set_u32(n_at, 0);
        }
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x004a_0c10,
        crate::dispatch::math::normalize(e, crate::word_as(normal))
    );
    let lane = |e: &Engine, a: u32, b: u32, c: u32, d: u32| {
        (ld::<R>(e, a) * ld::<R>(e, b) - ld::<R>(e, c) * ld::<R>(e, d)).store()
    };
    let bx = lane(e, n_at + 8, t_at + 4, t_at + 8, n_at + 4);
    let by = lane(e, n_at, t_at + 8, n_at + 8, t_at);
    let bz = lane(e, t_at, n_at + 4, n_at, t_at + 4);
    e.mem.set_u32(binormal.addr(), bx);
    e.mem.set_u32(binormal.addr() + 4, by);
    e.mem.set_u32(binormal.addr() + 8, bz);
}

// Typed from 00a277c0
/// `NiPosKey::CoordinateFrame`: computes the Frenet frame `(tangent, normal, binormal)` and
/// curvature at `time` from the position-key derivative tables.
#[allow(clippy::too_many_arguments)]
pub fn curve_frame(
    e: &mut Engine,
    time: f32,
    key: Ptr,
    next: Ptr,
    kind: u32,
    tangent: Ptr,
    normal: Ptr,
    binormal: Ptr,
    curvature: Ptr,
) {
    if directed_rounding() {
        curve_frame_at::<Main24>(
            e, time, key, next, kind, tangent, normal, binormal, curvature,
        );
    } else if float_precision() {
        curve_frame_at::<f32>(
            e, time, key, next, kind, tangent, normal, binormal, curvature,
        );
    } else {
        curve_frame_at::<f64>(
            e, time, key, next, kind, tangent, normal, binormal, curvature,
        );
    }
}

fn bez_fill_at<R: Real>(e: &mut Engine, keys: Ptr, count: u32) {
    let mut remaining = count.wrapping_sub(1);
    if remaining == 0 {
        return;
    }
    let two = R::narrow(f64::from_bits(e.mem.u64(TWO_DOUBLE)));
    let three = R::narrow(f64::from_bits(e.mem.u64(THREE_DOUBLE)));
    let mut key = keys.addr();
    loop {
        let next = key.wrapping_add(BEZ_POS_KEY_SIZE);
        let mut out2 = [R::ZERO; 3];
        let mut delta3 = [R::ZERO; 3];
        for lane in 0..3u32 {
            out2[lane as usize] = round(ld::<R>(e, key + 0x1c + 4 * lane) * two);
        }
        let mut sum = [R::ZERO; 3];
        for lane in 0..3u32 {
            sum[lane as usize] = round(ld::<R>(e, next + 0x10 + 4 * lane) + out2[lane as usize]);
        }
        let mut delta = [R::ZERO; 3];
        for lane in 0..3u32 {
            delta[lane as usize] =
                round(ld::<R>(e, next + 4 + 4 * lane) - ld::<R>(e, key + 4 + 4 * lane));
        }
        for lane in 0..3 {
            delta3[lane] = round(delta[lane] * three);
        }
        for lane in 0..3u32 {
            let a = delta3[lane as usize] - sum[lane as usize];
            e.mem.set_u32(key + 0x28 + 4 * lane, a.store());
        }
        let mut delta_again = [R::ZERO; 3];
        for lane in 0..3u32 {
            delta_again[lane as usize] =
                round(ld::<R>(e, next + 4 + 4 * lane) - ld::<R>(e, key + 4 + 4 * lane));
        }
        let mut delta2 = [R::ZERO; 3];
        for lane in 0..3 {
            delta2[lane] = round(delta_again[lane] * two);
        }
        let mut tangents = [R::ZERO; 3];
        for lane in 0..3u32 {
            tangents[lane as usize] =
                round(ld::<R>(e, next + 0x10 + 4 * lane) + ld::<R>(e, key + 0x1c + 4 * lane));
        }
        for lane in 0..3u32 {
            let b = tangents[lane as usize] - delta2[lane as usize];
            e.mem.set_u32(key + 0x34 + 4 * lane, b.store());
        }
        key = next;
        remaining = remaining.wrapping_sub(1);
        if remaining == 0 {
            break;
        }
    }
}

// Typed from 00a27ee0
/// `NiBezPosKey::FillDerivedVals`: fills cubic coefficients `a` (+0x28) and `b` (+0x34) for the
/// first `count - 1` Bezier position keys.
pub fn bez_fill(e: &mut Engine, keys: Ptr, count: u32, _unused_2: u32) {
    if directed_rounding() {
        bez_fill_at::<Main24>(e, keys, count);
    } else if float_precision() {
        bez_fill_at::<f32>(e, keys, count);
    } else {
        bez_fill_at::<f64>(e, keys, count);
    }
}

fn bez_curve_measure_at<R: Real>(e: &mut Engine, keys: Ptr, count: u32) -> f32 {
    let mut maximum = 0.0f32.to_bits();
    let mut remaining = count.wrapping_sub(1);
    if remaining != 0 {
        let mut key = keys.addr();
        e.with_stack(0x18, |e, locals| {
            let first = locals.addr();
            let second = first + 0xc;
            loop {
                let next = key.wrapping_add(BEZ_POS_KEY_SIZE);
                let mut index = 0i32;
                if e.global::<i32>(CURVATURE_SAMPLES) >= 0 {
                    loop {
                        let step = ld::<R>(e, CURVATURE_STEP);
                        let time = x87_quiet_bits((R::narrow(f64::from(index)) * step).store());
                        typed_call!(
                            FAMILY,
                            0x00a2_7d60,
                            bezier_slope(
                                e,
                                f32::from_bits(time),
                                Ptr::new(key),
                                next,
                                Ptr::new(first)
                            )
                        );
                        typed_call!(
                            FAMILY,
                            0x00a2_7e40,
                            bezier_curvature(
                                e,
                                f32::from_bits(time),
                                Ptr::new(key),
                                next,
                                Ptr::new(second)
                            )
                        );
                        let (d1x, d1y, d1z) = (
                            ld::<R>(e, first),
                            ld::<R>(e, first + 4),
                            ld::<R>(e, first + 8),
                        );
                        let (d2x, d2y, d2z) = (
                            ld::<R>(e, second),
                            ld::<R>(e, second + 4),
                            ld::<R>(e, second + 8),
                        );
                        let cross_x = round(d1y * d2z - d1z * d2y);
                        let cross_y = round(d1z * d2x - d2z * d1x);
                        let cross_z = round(d2y * d1x - d2x * d1y);
                        let length2 =
                            round(cross_z * cross_z + (cross_x * cross_x + cross_y * cross_y));
                        let root_raw = typed_call!(
                            crate::crt::FAMILY,
                            0x00ec_6040,
                            crate::crt::math::ci_sqrt(
                                e,
                                f64::from(f32::from_bits(length2.store()))
                            )
                        );
                        let root = round(R::narrow(root_raw));
                        let speed2 = round((d1x * d1x + d1y * d1y) + d1z * d1z);
                        let curvature = round(root / speed2);
                        if R::load(maximum) < curvature {
                            maximum = curvature.store();
                        }
                        index += 1;
                        if index > e.global::<i32>(CURVATURE_SAMPLES) {
                            break;
                        }
                    }
                }
                remaining = remaining.wrapping_sub(1);
                key = next;
                if remaining == 0 {
                    break;
                }
            }
        });
    }
    f32::from_bits(x87_quiet_bits(maximum))
}

// Typed from 00a28060
/// `NiBezPosKey::ComputeMaxCurvature`: samples `|d1 x d2| / |d1|^2` across all Bezier position
/// key spans and returns the maximum.
pub fn bez_curve_measure(e: &mut Engine, keys: Ptr, count: u32) -> f32 {
    if directed_rounding() {
        bez_curve_measure_at::<Main24>(e, keys, count)
    } else if float_precision() {
        bez_curve_measure_at::<f32>(e, keys, count)
    } else {
        bez_curve_measure_at::<f64>(e, keys, count)
    }
}

fn finish_bez_insert(e: &mut Engine, keys: Ptr, count: Ptr, old: u32, new: u32) -> bool {
    commit_inserted_keys(e, keys, count, old, new);
    let n = e.mem.u32(count.addr());
    typed_call!(
        FAMILY,
        0x00a2_7ee0,
        bez_fill(e, Ptr::new(new), n, BEZ_POS_KEY_SIZE)
    );
    true
}

// Typed from 00a282a0
/// `NiBezPosKey::Insert`: inserts a 0x40-byte Bezier position key at `time`, splits adjacent
/// tangents per axis via `00a420e0`, and refills cubic coefficients via `00a27ee0`.
pub fn insert_bez(e: &mut Engine, time: f32, keys: Ptr, count: Ptr) -> bool {
    let old = e.mem.u32(keys.addr());
    let time_word = x87_quiet_bits(time.to_bits());
    e.with_stack(0x70, |e, locals| {
        let l = locals.addr();
        let index_word = l;
        let (next_time, previous_time) = (l + 4, l + 8);
        let (previous_out, next_in, value) = (l + 0x10, l + 0x1c, l + 0x28);
        let (next_value, previous_value) = (l + 0x34, l + 0x40);
        let (new_in, new_out, at_time) = (l + 0x4c, l + 0x58, l + 0x64);
        e.mem.set_u32(l + 0xc, old);
        let n = e.mem.u32(count.addr());
        let found = typed_call!(
            FAMILY,
            0x00a3_d5d0,
            insert_position(
                e,
                f32::from_bits(time_word),
                Ptr::new(old),
                n,
                Ptr::new(index_word),
                BEZ_POS_KEY_SIZE
            )
        );
        if !found {
            return false;
        }
        let new = grow_and_split_keys(e, old, count, index_word, BEZ_POS_KEY_SIZE, None);
        let n = e.mem.u32(count.addr());
        typed_call!(
            FAMILY,
            0x00a2_76a0,
            gen_interp_default(
                e,
                Ptr::new(at_time),
                f32::from_bits(time_word),
                Ptr::new(old),
                2,
                n,
                BEZ_POS_KEY_SIZE
            )
        );
        let key = (e.mem.u32(index_word) << 6).wrapping_add(new);
        let time_st = x87_load32(time.to_bits());
        e.mem.set_u32(key, x87_store32(time_st));
        copy_words(e, key.wrapping_add(4), at_time, 3);
        copy_words(e, key.wrapping_add(0x10), ZERO_POINT, 3);
        copy_words(e, key.wrapping_add(0x1c), ZERO_POINT, 3);
        let index = e.mem.u32(index_word);
        if index == 0 || index == e.mem.u32(count.addr()) {
            return finish_bez_insert(e, keys, count, old, new);
        }
        let at = (index << 6).wrapping_add(new);
        let previous = at.wrapping_sub(BEZ_POS_KEY_SIZE);
        let following = at.wrapping_add(BEZ_POS_KEY_SIZE);
        let quiet = |e: &Engine, from: u32| x87_quiet_bits(e.mem.u32(from));
        let word = quiet(e, previous);
        e.mem.set_u32(previous_time, word);
        copy_words(e, previous_value, previous.wrapping_add(4), 3);
        copy_words(e, previous_out, previous.wrapping_add(0x1c), 3);
        let word = quiet(e, following);
        e.mem.set_u32(next_time, word);
        copy_words(e, value, key.wrapping_add(4), 3);
        copy_words(e, next_value, following.wrapping_add(4), 3);
        copy_words(e, next_in, following.wrapping_add(0x10), 3);
        let ts = x87_store32(time_st);
        for lane in 0..3u32 {
            let pv = quiet(e, previous_value + 4 * lane);
            let pt = quiet(e, previous_time);
            let nv = quiet(e, next_value + 4 * lane);
            let nt = quiet(e, next_time);
            let val = quiet(e, value + 4 * lane);
            typed_call!(
                FAMILY,
                0x00a4_20e0,
                hermite_split(
                    e,
                    f32::from_bits(pv),
                    f32::from_bits(pt),
                    Ptr::new(previous_out + 4 * lane),
                    f32::from_bits(nv),
                    f32::from_bits(nt),
                    Ptr::new(next_in + 4 * lane),
                    f32::from_bits(ts),
                    val,
                    Ptr::new(new_in + 4 * lane),
                    Ptr::new(new_out + 4 * lane)
                )
            );
        }
        copy_words(e, previous.wrapping_add(0x1c), previous_out, 3);
        copy_words(e, key.wrapping_add(0x10), new_in, 3);
        copy_words(e, key.wrapping_add(0x1c), new_out, 3);
        copy_words(e, following.wrapping_add(0x10), next_in, 3);
        finish_bez_insert(e, keys, count, old, new)
    })
}
