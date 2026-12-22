//! The point helpers the pathing code calls on every node: differences, sums, scaling, lengths and
//! the square root and absolute value wrappers under them.
//!
//! Native float maths (ADR-0014's float rule, [`super`]'s floats): a helper whose every result is one
//! operation on two floats, stored, computes in plain `f32` on every thread (the same float either
//! way); the squared lengths, sums of products, run in [`Real`] at the thread's precision.

use super::layout::Point2;
use super::{float, FAMILY};
use crate::culling::layout::NiPoint3;
use crate::native::{directed_rounding, float_precision, Real};
use engine_core::ptr::{Field, Ptr};
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

/// `fabs` of a float (`00408860`), the result in `ST0`.
const FLOAT_ABS: u32 = 0x0040_8860;

/// The three floats of a new point, `(x, y, z)`, as `NiPoint3::NiPoint3` (`00416870`) takes them.
#[inline(always)]
fn new_point(e: &mut Engine, out: Ptr<NiPoint3>, x: f32, y: f32, z: f32) {
    typed_call!(leaf::FAMILY, 0x0041_6870, leaf::point3_new(e, out, x, y, z));
}

/// Each axis of two points combined by `op`, in plain `f32` (one operation on two floats).
#[inline(always)]
fn each(e: &Engine, a: Ptr<NiPoint3>, b: Ptr<NiPoint3>, op: impl Fn(f32, f32) -> f32) -> [f32; 3] {
    [NiPoint3::x, NiPoint3::y, NiPoint3::z].map(|f| op(e.get(a, f), e.get(b, f)))
}

// Typed from 00439ef0
/// `NiPoint3::operator-` (`thiscall(this, out, other)`): each axis `this - other` (the exe z first:
/// reads only), stored to a float and passed on, into a new point at `out`.
pub fn subtract(
    e: &mut Engine,
    this: Ptr<NiPoint3>,
    out: Ptr<NiPoint3>,
    other: Ptr<NiPoint3>,
) -> Ptr<NiPoint3> {
    let [x, y, z] = each(e, this, other, |a, b| {
        if directed_rounding() || !a.is_finite() || !b.is_finite() {
            use engine_core::x87::{x87_load32, x87_m32, x87_store32, x87_sub};
            f32::from_bits(x87_store32(x87_sub(
                x87_load32(a.to_bits()),
                x87_m32(b.to_bits()),
            )))
        } else {
            a - b
        }
    });
    new_point(e, out, x, y, z);
    out
}

/// FLD `a`, FADD float `b`, FSTP float: rounded as the thread's control word says.
#[inline(always)]
fn sum(a: f32, b: f32) -> f32 {
    if directed_rounding() || !a.is_finite() || !b.is_finite() {
        use engine_core::x87::{x87_add, x87_load32, x87_m32, x87_store32};
        f32::from_bits(x87_store32(x87_add(
            x87_load32(a.to_bits()),
            x87_m32(b.to_bits()),
        )))
    } else {
        a + b
    }
}

// Typed from 00439e90
/// `NiPoint3::operator+` (`thiscall(this, out, other)`): as [`subtract`] with sums.
pub fn add(
    e: &mut Engine,
    this: Ptr<NiPoint3>,
    out: Ptr<NiPoint3>,
    other: Ptr<NiPoint3>,
) -> Ptr<NiPoint3> {
    let [x, y, z] = each(e, this, other, sum);
    new_point(e, out, x, y, z);
    out
}

// Typed from 004a3760
/// `scalar * point` (`cdecl(out, scalar, point)`): each axis `scalar * point`.
pub fn scaled(
    e: &mut Engine,
    out: Ptr<NiPoint3>,
    scalar: f32,
    point: Ptr<NiPoint3>,
) -> Ptr<NiPoint3> {
    let [x, y, z] = [NiPoint3::x, NiPoint3::y, NiPoint3::z].map(|f| {
        let axis = e.get(point, f);
        if directed_rounding() || !scalar.is_finite() || !axis.is_finite() {
            use engine_core::x87::{x87_load32, x87_m32, x87_mul, x87_store32};
            f32::from_bits(x87_store32(x87_mul(
                x87_load32(scalar.to_bits()),
                x87_m32(axis.to_bits()),
            )))
        } else {
            scalar * axis
        }
    });
    new_point(e, out, x, y, z);
    out
}

// Typed from 00439180
/// `NiPoint3::operator*=` (`thiscall(this, scalar)`): each axis in place, x first.
pub fn scale_by(e: &mut Engine, this: Ptr<NiPoint3>, scalar: f32) -> Ptr<NiPoint3> {
    for f in [NiPoint3::x, NiPoint3::y, NiPoint3::z] {
        let value = e.get(this, f);
        // FLD axis, FMUL float, FSTP float: rounded as the thread's control word says.
        let v = if directed_rounding() || !value.is_finite() || !scalar.is_finite() {
            use engine_core::x87::{x87_load32, x87_m32, x87_mul, x87_store32};
            f32::from_bits(x87_store32(x87_mul(
                x87_load32(value.to_bits()),
                x87_m32(scalar.to_bits()),
            )))
        } else {
            value * scalar
        };
        e.set(this, f, v);
    }
    this
}

// Typed from 0063c8a0
/// `NiPoint3::operator+=` (`thiscall(this, other)`): each axis in place, x first.
pub fn add_to(e: &mut Engine, this: Ptr<NiPoint3>, other: Ptr<NiPoint3>) -> Ptr<NiPoint3> {
    for f in [NiPoint3::x, NiPoint3::y, NiPoint3::z] {
        let v = sum(e.get(this, f), e.get(other, f));
        e.set(this, f, v);
    }
    this
}

#[inline(always)]
fn squares<R: Real, const N: usize>(x: f32, rest: [f32; N]) -> f32 {
    let x = R::load(x.to_bits());
    let sum = rest.into_iter().fold(x * x, |sum, component| {
        let v = R::load(component.to_bits());
        sum + v * v
    });
    f32::from_bits(sum.store())
}

#[inline(always)]
fn squared<const N: usize>(x: f32, rest: [f32; N]) -> f32 {
    // At 004579af and 004579bd FADDP selects the NaN payload passed to sqrt.
    if directed_rounding() || !x.is_finite() || rest.iter().any(|v| !v.is_finite()) {
        use engine_core::x87::{x87_add, x87_load32, x87_m32, x87_mul, x87_store32};
        let square = |v: f32| x87_mul(x87_load32(v.to_bits()), x87_m32(v.to_bits()));
        let sum = rest
            .into_iter()
            .fold(square(x), |sum, v| x87_add(sum, square(v)));
        return f32::from_bits(x87_store32(sum));
    }
    if float_precision() {
        squares::<f32, N>(x, rest)
    } else {
        squares::<f64, N>(x, rest)
    }
}

#[inline(always)]
pub(crate) fn squared_xy<S>(e: &Engine, p: Ptr<S>, x: Field<S, f32>, y: Field<S, f32>) -> f32 {
    squared(e.get(p, x), [e.get(p, y)])
}

#[inline(always)]
pub(crate) fn squared_xyz(e: &Engine, p: Ptr<NiPoint3>) -> f32 {
    squared(
        e.get(p, NiPoint3::x),
        [e.get(p, NiPoint3::y), e.get(p, NiPoint3::z)],
    )
}

// Typed from 00595c80
/// The squared length of a point's x and y (`thiscall(this)`), stored to a float.
pub fn length_xy_squared(e: &mut Engine, this: Ptr<NiPoint3>) -> f32 {
    squared_xy(e, this, NiPoint3::x, NiPoint3::y)
}

// Typed from 004a7290
/// The squared length of a point (`thiscall(this)`), stored to a float.
pub fn length_squared(e: &mut Engine, this: Ptr<NiPoint3>) -> f32 {
    squared_xyz(e, this)
}

// Typed from 00457990
/// `NiPoint3::Length` (`thiscall(this)`): the squared length stored to a float, its root
/// (`004579e0`).
pub fn length(e: &mut Engine, this: Ptr<NiPoint3>) -> f32 {
    let squared = squared_xyz(e, this);
    typed_call!(FAMILY, 0x0045_79e0, root_of(e, squared))
}

// Typed from 00589850
/// `NiPoint2::Length` (`thiscall(this)`): as [`length`] in two axes.
pub fn length_2d(e: &mut Engine, this: Ptr<Point2>) -> f32 {
    let squared = squared_xy(e, this, Point2::x, Point2::y);
    typed_call!(FAMILY, 0x0045_79e0, root_of(e, squared))
}

// Typed from 00408840
/// `std::abs` of a float (`cdecl(value)`): `fabs` (`00408860`). Kept a call: the C runtime's `fabs`
/// saves and restores the x87 control word through `_ctrlfp`, the engine's copy of it too, and
/// it is not among the hot callees.
pub fn abs(e: &mut Engine, value: f32) -> f32 {
    e.call(FLOAT_ABS, &args![engine_core::x87::x87_quiet(value)])
        .f32()
}

// Typed from 004579e0
/// A float's square root (`cdecl(value)`), through `004019b0`.
pub fn root_of(e: &mut Engine, value: f32) -> f32 {
    typed_call!(FAMILY, 0x0040_19b0, root(e, value))
}

// Typed from 004019b0
/// A float's square root (`cdecl(value)`), through `004019d0`.
pub fn root(e: &mut Engine, value: f32) -> f32 {
    typed_call!(FAMILY, 0x0040_19d0, root_rounded(e, value))
}

// Typed from 004019d0
/// Keep the CRT's domain and NaN handling, including writes to the thread's errno.
pub fn root_rounded(e: &mut Engine, value: f32) -> f32 {
    let argument = engine_core::x87::x87_load32(value.to_bits());
    float(typed_call!(
        crate::crt::FAMILY,
        0x00ec_6054,
        crate::crt::math::sqrt(e, argument)
    ))
}

// Typed from 004a0bd0
/// The point negated (`thiscall(this, out)`): each axis loaded and its sign changed.
pub fn negated(e: &mut Engine, this: Ptr<NiPoint3>, out: Ptr<NiPoint3>) -> Ptr<NiPoint3> {
    let [x, y, z] = [NiPoint3::x, NiPoint3::y, NiPoint3::z].map(|f| -e.get(this, f));
    new_point(e, out, x, y, z);
    out
}

// Typed from 0069e0c0
/// A point on a circle (`thiscall(direction, out, radius)`): `(radius * x, radius * y, 0)` from a
/// direction's cosine and sine.
pub fn on_circle(
    e: &mut Engine,
    this: Ptr<Point2>,
    out: Ptr<NiPoint3>,
    radius: f32,
) -> Ptr<NiPoint3> {
    let y = radius * e.get(this, Point2::y);
    let x = radius * e.get(this, Point2::x);
    new_point(e, out, x, y, 0.0);
    out
}

// Typed from 006ab360
/// The address `this + 0xb4`, nothing read (a shared accessor: the multibound queue's first
/// item list, a form's `+0xb4` block, the sky's water fog colour).
pub fn member_b4(_e: &mut Engine, this: Ptr) -> Ptr {
    this.byte_add(0xb4)
}

// Typed from 006ab380
/// Copies the point at `+0x3c` of `this` to `out`, word by word; answers `out`.
pub fn copy_member_point(e: &mut Engine, this: Ptr, out: Ptr<NiPoint3>) -> Ptr<NiPoint3> {
    super::copy_point(e, this.byte_add(0x3c).cast(), out);
    out
}
