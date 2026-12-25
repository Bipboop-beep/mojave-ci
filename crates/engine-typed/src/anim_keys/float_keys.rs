//! The float keys (the Xbox PDB's `NiFloatKey` source unit): `NiFloatKey::GenInterp` and the key
//! types' interpolation functions it reaches through the table at `011f3c90` (linear, Bezier, TCB,
//! step, and the empty function of a key without interpolation), with the cubic Hermite value and
//! the linear blend they share. Native maths at the running thread's precision ([`Real`]): each
//! operation rounded as the exe's x87 code rounds it there, each float the exe stores rounded to a
//! float. The value (the blend, the Hermite value, the key types' functions and `GenInterp`'s ratio)
//! is done per call in the arithmetic exact for its inputs (`crate::native::exact!`): `f32` or
//! `f64` for ordinary values, the x87 model (`Main24`) for the rest: on the main thread the x87
//! keeps its exponent range, so a step beyond a float's range neither overflows nor becomes a
//! denormal until a store, and where two NaNs meet it takes the one with the larger significand,
//! not the operand SSE takes.
//!
//! `GenInterp` does the interpolation of a known key type in place, with no call: a table word
//! holding one of the functions here. Any other word (none in the game) is called by address as the
//! exe does.

use super::key_ops::{commit_inserted_keys, grow_and_split_keys, insert_position};
use super::search::{ratio, round, search, Search, LOWEST_TIME};
use super::{Keys, FAMILY};
use crate::native::{directed_rounding, exact, float_precision, to_float, Main24, Real};
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_load32, x87_quiet_bits, x87_store32};
use engine_core::{args, typed_call, Engine};

/// The float key types' interpolation functions, one word per key type (`cdecl`, (ratio, key, next
/// key, &result)).
const INTERPOLATIONS: u32 = 0x011f_3c90;
/// The functions the table holds (`00a26d70`'s, `00a298f0`'s and `00a2bde0`'s registrations): the
/// empty function (key type 0), linear (1), Bezier (2), TCB (3) and step (5).
const NO_INTERPOLATION: u32 = 0x00a2_9680;
const LINEAR: u32 = 0x00a2_a560;
const BEZIER: u32 = 0x00a2_6fe0;
const TCB: u32 = 0x00a2_c610;
const STEP: u32 = 0x00a2_d200;

/// A float word as `R`.
#[inline(always)]
fn ld<R: Real>(e: &Engine, at: u32) -> R {
    R::load(e.mem.u32(at))
}

/// `00a42050`'s blend `t * b + (1 - t) * a`, rounded to a float.
fn lerp_value<R: Real>(t: R, a: R, b: R) -> u32 {
    let from_a = (R::ONE - t) * a;
    let from_b = t * b;
    (from_b + from_a).store()
}

/// [`hermite_value`] of the float words `[t, start, start tangent, end, end tangent]`, each loaded
/// (`FLD dword`), in the arithmetic exact for them ([`exact!`]).
fn hermite_words(x: [u32; 5]) -> u32 {
    exact!(&x, {
        let w = R::load;
        hermite_value(w(x[0]), w(x[1]), w(x[2]), w(x[3]), w(x[4]))
    })
}

/// `00a42070`'s cubic Hermite value at `t` (its two coefficients stored as floats, as the exe keeps
/// them in an argument's stack word), rounded to a float.
fn hermite_value<R: Real>(t: R, start: R, start_tangent: R, end: R, end_tangent: R) -> u32 {
    let two = R::ONE + R::ONE;
    let three = two + R::ONE;
    let difference = end - start;
    let cubic = round((start_tangent + end_tangent) - difference * two);
    let quadratic = round(difference * three - (end_tangent + two * start_tangent));
    let inner = (cubic * t + quadratic) * t;
    ((start_tangent + inner) * t + start).store()
}

/// The value the step keys pick: the first key's while 1.0 is above `t` (a NaN takes the second),
/// copied through the x87 as the exe copies it (`FLD`, `FSTP`: a signalling NaN comes out quiet).
fn step_value(e: &Engine, t: f32, key: u32, next: u32) -> u32 {
    let chosen = if 1.0 > t { key } else { next };
    x87_quiet_bits(e.mem.u32(chosen.wrapping_add(4)))
}

/// What the key type's function `function` writes for the ratio `t` between `key` and `next`, done
/// in place; `None` for a function this does not know.
fn interpolate(e: &Engine, function: u32, t: u32, key: u32, next: u32) -> Option<u32> {
    let at = |base: u32, offset: u32| e.mem.u32(base.wrapping_add(offset));
    Some(match function {
        // The empty function leaves the result word as it is: the ratio, which it held.
        NO_INTERPOLATION => t,
        // `00a2a560` loads the keys' values (`FLD dword`) and passes them to `00a42050`.
        LINEAR => {
            let x = [t, at(key, 4), at(next, 4)];
            exact!(&x, lerp_value(R::load(t), R::load(x[1]), R::load(x[2])))
        }
        BEZIER => hermite_words([t, at(key, 4), at(key, 0xc), at(next, 4), at(next, 8)]),
        TCB => hermite_words([t, at(key, 4), at(key, 0x18), at(next, 4), at(next, 0x14)]),
        STEP => step_value(e, f32::from_bits(t), key, next),
        _ => return None,
    })
}

/// `GenInterp`'s ratio (`00a26ce5` to `00a26cf4`) of `time` between the keys `found` gives, in the
/// arithmetic exact for the three times ([`exact!`]). Equal key times take the x87 model: at the
/// time itself the ratio is `0 / 0`, the x87's negative indefinite, which `f32` and `f64` give
/// positive on an ARM host.
fn key_ratio(time: f64, found: &Search) -> u32 {
    if found.previous_time == found.next_time {
        return ratio::<Main24>(time, found);
    }
    // Every time is a float (`FLD dword`), so the narrowing is exact.
    let times = [time, found.previous_time, found.next_time].map(|x| to_float(x).to_bits());
    exact!(&times, ratio::<R>(time, found))
}

/// `GenInterp`'s value as a float word, updating `last_index` (see [`gen_interp`]).
fn value(
    e: &mut Engine,
    time: f32,
    keys: u32,
    key_type: u32,
    count: u32,
    last_index: &mut u32,
    key_size: u32,
) -> u32 {
    let first_value = keys.wrapping_add(4);
    if count == 1 || time == LOWEST_TIME {
        return e.mem.u32(first_value);
    }
    let keys = Keys::new(keys, key_size);
    let time = f64::from(time);
    let found = search(e, time, keys, count, *last_index);
    *last_index = found.index;
    let key = keys.at(found.index);
    if found.next_index >= count {
        return e.mem.u32(key.wrapping_add(4));
    }
    let t = key_ratio(time, &found);
    let next = keys.at(found.next_index);
    let function = e
        .mem
        .u32(INTERPOLATIONS.wrapping_add(key_type.wrapping_mul(4)));
    if let Some(value) = interpolate(e, function, t, key, next) {
        return value;
    }
    e.with_stack(4, |e, out| {
        e.mem.set_u32(out.addr(), t);
        e.call(function, &args![t, key, next, out]);
        e.mem.u32(out.addr())
    })
}

// Typed from 00a26b40
/// `NiFloatKey::GenInterp` (Xbox PDB, `cdecl`, the value in ST0): with one key, or at time
/// `-FLT_MAX`, the first key's value (+4). Otherwise the key search; when it ran off the end
/// (`next_index >= count`) the value of the key at `index`, else the key type's interpolation (the
/// table at `011f3c90`) between the keys `index` and `next_index` with the ratio. Either way the
/// last index becomes `index`.
pub fn gen_interp(
    e: &mut Engine,
    time: f32,
    keys: Ptr,
    key_type: u32,
    count: u32,
    last_index: Ptr,
    key_size: u8,
) -> f64 {
    let size = u32::from(key_size);
    gen_interp_at(
        e,
        time,
        keys.addr(),
        key_type,
        count,
        last_index.addr(),
        size,
    )
}

/// [`gen_interp`] on plain words (the key size its low byte), for a caller that does it in place
/// with the call noted: the value as ST0 holds it.
pub(crate) fn gen_interp_at(
    e: &mut Engine,
    time: f32,
    keys: u32,
    key_type: u32,
    count: u32,
    last_index: u32,
    key_size: u32,
) -> f64 {
    let first = count == 1 || time == LOWEST_TIME;
    let mut last = if first { 0 } else { e.mem.u32(last_index) };
    let size = key_size & 0xff;
    let bits = value(e, time, keys, key_type, count, &mut last, size);
    if !first {
        e.mem.set_u32(last_index, last);
    }
    f64::from(f32::from_bits(bits))
}

// Typed from 00a42050
/// The linear blend of `a` and `b` by `t` (`cdecl`, three floats, the value in ST0): `t * b + (1 -
/// t) * a`, rounded to a float.
pub fn lerp(_e: &mut Engine, t: f32, a: f32, b: f32) -> f64 {
    let x = [t, a, b].map(f32::to_bits);
    // `a` is `FMUL dword`'s memory operand (`00a4205a`): a signalling NaN there meets a quiet one
    // as it is.
    let bits = exact!(
        &x,
        lerp_value(R::load(x[0]), R::operand(x[1]), R::load(x[2]))
    );
    f64::from(f32::from_bits(bits))
}

// Typed from 00a42070
/// The cubic Hermite value at `t` of the segment from `start` (tangent `start_tangent`) to `end`
/// (tangent `end_tangent`) (`cdecl`, five floats, the value in ST0): `start + t (start_tangent + t
/// (c2 + t c3))` with `c3 = (start_tangent + end_tangent) - 2 (end - start)` and `c2 = 3 (end -
/// start) - (end_tangent + 2 start_tangent)`, each coefficient stored as a float, rounded to a
/// float.
pub fn hermite(
    _e: &mut Engine,
    t: f32,
    start: f32,
    start_tangent: f32,
    end: f32,
    end_tangent: f32,
) -> f64 {
    let x = [t, start, start_tangent, end, end_tangent].map(f32::to_bits);
    f64::from(f32::from_bits(hermite_words(x)))
}

/// One of the table's functions as the exe registers it: [`interpolate`] with `function`, the value
/// stored at `result`.
fn interpolation(e: &mut Engine, function: u32, t: f32, key: Ptr, next: Ptr, result: Ptr) {
    let (t, key, next) = (t.to_bits(), key.addr(), next.addr());
    if let Some(value) = interpolate(e, function, t, key, next) {
        e.mem.set_u32(result.addr(), value);
    }
}

// Typed from 00a2a560
/// The linear float keys' interpolation (`cdecl`, (ratio, key, next key, &result)): the blend of
/// the two keys' values (+4) by the ratio ([`lerp`]) at `result`.
pub fn linear(e: &mut Engine, t: f32, key: Ptr, next: Ptr, result: Ptr) {
    interpolation(e, LINEAR, t, key, next, result);
}

// Typed from 00a26fe0
/// The Bezier float keys' interpolation (`cdecl`, (ratio, key, next key, &result)): [`hermite`] of
/// the key's value (+4) and outgoing tangent (+0xc) and the next key's value and incoming tangent
/// (+8).
pub fn bezier(e: &mut Engine, t: f32, key: Ptr, next: Ptr, result: Ptr) {
    interpolation(e, BEZIER, t, key, next, result);
}

// Typed from 00a2c610
/// The TCB float keys' interpolation (`cdecl`, (ratio, key, next key, &result)): [`hermite`] of the
/// key's value (+4) and outgoing tangent (+0x18) and the next key's value and incoming tangent
/// (+0x14).
pub fn tcb(e: &mut Engine, t: f32, key: Ptr, next: Ptr, result: Ptr) {
    interpolation(e, TCB, t, key, next, result);
}

// Typed from 00a2d200
/// The step float keys' interpolation (`cdecl`, (ratio, key, next key, &result)): the key's value
/// (+4) while 1.0 is above the ratio, else the next key's.
pub fn step(e: &mut Engine, t: f32, key: Ptr, next: Ptr, result: Ptr) {
    interpolation(e, STEP, t, key, next, result);
}

/// The `double` 2.0 (`01011590`) and 3.0 (`01021928`) constants the Hermite split reads.
const TWO: u32 = 0x0101_1590;
const THREE: u32 = 0x0102_1928;

#[allow(clippy::too_many_arguments)]
fn hermite_split_in<R: Real>(
    e: &mut Engine,
    start_value: f32,
    start_time: f32,
    start_tangent: Ptr,
    end_value: f32,
    end_time: f32,
    end_tangent: Ptr,
    time: f32,
    first: Ptr,
    second: Ptr,
) {
    let (s, t) = (start_tangent.addr(), end_tangent.addr());
    let d = round(R::load(end_value.to_bits()) - R::load(start_value.to_bits()));
    let end = R::load(end_time.to_bits());
    let start = R::load(start_time.to_bits());
    let span = round(end - start);
    let at = R::load(time.to_bits());
    let before = round(at - start);
    let after = round(end - at);
    let quotient = before / span;
    let u = round(quotient);
    let two = R::narrow(f64::from_bits(e.mem.u64(TWO)));
    let twice_d = d * two;
    let cubic = round((ld::<R>(e, s) - twice_d) + ld::<R>(e, t));
    let three = R::narrow(f64::from_bits(e.mem.u64(THREE)));
    let thrice_cubic_u = (cubic * three) * u;
    let thrice_d = d * three;
    let twice_s = ld::<R>(e, s) * two;
    let quadratic = round((thrice_d - twice_s) - ld::<R>(e, t));
    let sum = two * quadratic + thrice_cubic_u;
    let slope = round((sum * u + ld::<R>(e, s)) / span);
    e.mem.set_u32(first.addr(), slope.store());
    e.mem.set_u32(second.addr(), (slope * after).store());
    let first_value = ld::<R>(e, first.addr());
    e.mem.set_u32(first.addr(), (before * first_value).store());
    let scaled = quotient * ld::<R>(e, s);
    e.mem.set_u32(s, scaled.store());
    let ratio = after / span;
    let scaled = ratio * ld::<R>(e, t);
    e.mem.set_u32(t, scaled.store());
}

// Typed from 00a420e0
/// Splits a Hermite segment at `time` (`cdecl`, ten words; word 7 unused): writes the new key's
/// incoming and outgoing tangents to `first` and `second` and scales `start_tangent` and
/// `end_tangent` for the two sub-intervals.
#[allow(clippy::too_many_arguments)]
pub fn hermite_split(
    e: &mut Engine,
    start_value: f32,
    start_time: f32,
    start_tangent: Ptr,
    end_value: f32,
    end_time: f32,
    end_tangent: Ptr,
    time: f32,
    _unused_7: u32,
    first: Ptr,
    second: Ptr,
) {
    if directed_rounding() {
        hermite_split_in::<Main24>(
            e,
            start_value,
            start_time,
            start_tangent,
            end_value,
            end_time,
            end_tangent,
            time,
            first,
            second,
        );
    } else if float_precision() {
        hermite_split_in::<f32>(
            e,
            start_value,
            start_time,
            start_tangent,
            end_value,
            end_time,
            end_tangent,
            time,
            first,
            second,
        );
    } else {
        hermite_split_in::<f64>(
            e,
            start_value,
            start_time,
            start_tangent,
            end_value,
            end_time,
            end_tangent,
            time,
            first,
            second,
        );
    }
}

/// Default float returned when `count == 0` (`011f3650`).
const NO_KEYS_VALUE: u32 = 0x011f_3650;

// Typed from 00a26d70
/// `NiFloatKey::GenInterpDefault`: returns the default float without keys, the first/last key
/// value outside the time range, or delegates to `NiFloatKey::GenInterp` starting at index 0.
pub fn gen_interp_default(
    e: &mut Engine,
    time: f32,
    keys: Ptr,
    kind: u32,
    count: u32,
    size: u32,
) -> f64 {
    if count == 0 {
        return x87_load32(e.mem.u32(NO_KEYS_VALUE));
    }
    let t = x87_load32(time.to_bits());
    if x87_load32(e.mem.u32(keys.addr())) > t {
        return x87_load32(e.mem.u32(keys.addr() + 4));
    }
    let last = count.wrapping_sub(1).wrapping_mul(size & 0xff);
    let last = keys.addr().wrapping_add(last);
    if x87_load32(e.mem.u32(last)) < t {
        return x87_load32(e.mem.u32(last.wrapping_add(4)));
    }
    e.with_stack(4, |e, last_index| {
        e.mem.set_u32(last_index.addr(), 0);
        let t_bits = x87_store32(t);
        typed_call!(
            FAMILY,
            0x00a2_6b40,
            gen_interp(
                e,
                crate::word_as(t_bits),
                keys,
                kind,
                count,
                last_index,
                crate::word_as(size)
            );
            words t_bits, keys, kind, count, last_index, size
        )
    })
}

// Typed from 00a27080
/// Inserts a 16-byte Bezier float key at `time` into `*keys`/`*count`, splitting adjacent
/// Hermite tangents through `00a420e0` when inserted between existing keys.
pub fn insert_bez(e: &mut Engine, time: f32, keys: Ptr, count: Ptr) -> bool {
    const BEZ_KEY_SIZE: u32 = 0x10;
    let old = e.mem.u32(keys.addr());
    let time_word = x87_quiet_bits(time.to_bits());
    e.with_stack(0x20, |e, locals| {
        let locals = locals.addr();
        let index_word = locals;
        let previous_out = locals + 4;
        let value_word = locals + 8;
        let next_time = locals + 0xc;
        let next_value = locals + 0x10;
        let previous_time = locals + 0x14;
        let previous_value = locals + 0x18;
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
                BEZ_KEY_SIZE
            )
        );
        if !found {
            return false;
        }
        let new = grow_and_split_keys(e, old, count, index_word, BEZ_KEY_SIZE, None);
        let n = e.mem.u32(count.addr());
        let value = typed_call!(
            FAMILY,
            0x00a2_6d70,
            gen_interp_default(
                e,
                f32::from_bits(time_word),
                Ptr::new(old),
                2,
                n,
                BEZ_KEY_SIZE
            )
        );
        e.mem.set_u32(value_word, x87_store32(value));
        let key = (e.mem.u32(index_word) << 4).wrapping_add(new);
        let time_st = x87_load32(time.to_bits());
        e.mem.set_u32(key, x87_store32(time_st));
        let value_st = x87_load32(e.mem.u32(value_word));
        e.mem.set_u32(key.wrapping_add(4), x87_store32(value_st));
        e.mem.set_u32(key.wrapping_add(8), 0);
        e.mem.set_u32(key.wrapping_add(0xc), 0);
        let index = e.mem.u32(index_word);
        if index != 0 && index != e.mem.u32(count.addr()) {
            let at = (index << 4).wrapping_add(new);
            let copy = |e: &mut Engine, to: u32, from: u32| {
                let word = x87_quiet_bits(e.mem.u32(from));
                e.mem.set_u32(to, word);
            };
            copy(e, previous_value, at.wrapping_sub(0xc));
            copy(e, previous_time, at.wrapping_sub(0x10));
            copy(e, previous_out, at.wrapping_sub(4));
            copy(e, next_value, at.wrapping_add(0x14));
            copy(e, next_time, at.wrapping_add(0x10));
            copy(e, value_word, at.wrapping_add(0x18));
            let pushed = |e: &Engine, from: u32| x87_quiet_bits(e.mem.u32(from));
            let pv = pushed(e, previous_value);
            let pt = pushed(e, previous_time);
            let nv = pushed(e, next_value);
            let nt = pushed(e, next_time);
            let ts = x87_store32(time_st);
            let vs = x87_store32(value_st);
            typed_call!(
                FAMILY,
                0x00a4_20e0,
                hermite_split(
                    e,
                    f32::from_bits(pv),
                    f32::from_bits(pt),
                    Ptr::new(previous_out),
                    f32::from_bits(nv),
                    f32::from_bits(nt),
                    Ptr::new(value_word),
                    f32::from_bits(ts),
                    vs,
                    Ptr::new(previous_value),
                    Ptr::new(previous_time)
                )
            );
            copy(e, at.wrapping_sub(4), previous_out);
            copy(e, key.wrapping_add(8), previous_value);
            copy(e, key.wrapping_add(0xc), previous_time);
            copy(e, at.wrapping_add(0x18), value_word);
        }
        commit_inserted_keys(e, keys, count, old, new);
        true
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::native::{arithmetic_in, Arithmetic, KEYS};
    use engine_core::x87::{set_control_word, DEFAULT_CONTROL_WORD};

    /// Floats at and beside the fast paths' limits (2^-12 and 2^19, both signs, the zeros), ordinary
    /// values one apart (cancellation), the smallest denormal, `FLT_MAX` and a signalling NaN.
    const EDGES: [u32; 16] = [
        0,
        0x8000_0000,
        0x397f_ffff,
        0x3980_0000,
        0x3980_0001,
        0xb980_0000,
        0x48ff_ffff,
        0x4900_0000,
        0x4900_0001,
        0xc900_0000,
        0x3f80_0000,
        0x3f80_0001,
        0xbfc0_0000,
        1,
        0x7f7f_ffff,
        0x7f80_0001,
    ];

    /// Every combination of `n` of [`EDGES`].
    fn combinations<const N: usize>() -> impl Iterator<Item = [u32; N]> {
        (0..EDGES.len().pow(N as u32)).map(|mut i| {
            std::array::from_fn(|_| {
                let word = EDGES[i % EDGES.len()];
                i /= EDGES.len();
                word
            })
        })
    }

    #[test]
    fn exact_arithmetic_is_the_x87_model() {
        // Under the main thread's word and the other threads', the blend, the Hermite value and the
        // ratio in the arithmetic `exact!` picks give the x87 model's float; the inputs past the
        // limits must take the model.
        for word in [0x007f, DEFAULT_CONTROL_WORD] {
            set_control_word(word);
            for x in combinations::<3>() {
                let [t, a, b] = x;
                let w = Main24::load;
                let model = lerp_value(w(t), Main24::operand(a), w(b));
                let fast = exact!(&x, lerp_value(R::load(t), R::operand(a), R::load(b)));
                assert_eq!(fast, model, "lerp {x:08x?} under {word:#06x}");
                let search = Search {
                    index: 0,
                    next_index: 1,
                    previous_time: f64::from(f32::from_bits(a)),
                    next_time: f64::from(f32::from_bits(b)),
                };
                let time = f64::from(f32::from_bits(t));
                let model = ratio::<Main24>(time, &search);
                assert_eq!(
                    key_ratio(time, &search),
                    model,
                    "ratio {x:08x?} under {word:#06x}"
                );
            }
            for x in combinations::<5>() {
                let model = {
                    let w = Main24::load;
                    hermite_value(w(x[0]), w(x[1]), w(x[2]), w(x[3]), w(x[4]))
                };
                assert_eq!(
                    hermite_words(x),
                    model,
                    "hermite {x:08x?} under {word:#06x}"
                );
            }
        }
        set_control_word(0x007f);
        assert_eq!(arithmetic_in(&[0x4900_0001], KEYS), Arithmetic::X87);
        assert_eq!(arithmetic_in(&[0x397f_ffff], KEYS), Arithmetic::X87);
        set_control_word(DEFAULT_CONTROL_WORD);
        assert_eq!(arithmetic_in(&[0x4900_0000, 1], KEYS), Arithmetic::Double);
        assert_eq!(arithmetic_in(&[0x4900_0001], KEYS), Arithmetic::X87);
        assert_eq!(arithmetic_in(&[0x7f7f_ffff], KEYS), Arithmetic::X87);
        assert_eq!(arithmetic_in(&[0x7f80_0000], KEYS), Arithmetic::X87);
        // Rounding down at 24 bits, the reserved precision 01 and 64 bits take the model.
        for word in [0x047f, 0x017f, 0x037f] {
            set_control_word(word);
            assert_eq!(
                arithmetic_in(&[0x3f80_0000], KEYS),
                Arithmetic::X87,
                "{word:#06x}"
            );
        }
        set_control_word(DEFAULT_CONTROL_WORD);
    }
}
