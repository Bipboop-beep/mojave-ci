//! Native float maths for typed code that runs on main and on the AI threads (ADR-0014's float rule):
//! the running thread's x87 precision decides what a step of the exe's code rounds to, so a function
//! is written once over [`Real`] and run as `f32` on main (24 bits: every operation rounds to a float)
//! or as `f64` on the AI threads (53 bits: every operation rounds to a double, and only the exe's float
//! stores round to a float). Each is the exe's arithmetic on its thread, without the x87 helpers.
//!
//! Where those types are not exact, [`Main24`] is the x87 model: each step through the x87 helpers,
//! with the x87's exponent range at 24 bits (a step beyond a float's range neither overflows nor
//! becomes a denormal until a store) and the x87's choice where two NaNs meet. It is several times
//! slower, so a function that needs it on some inputs picks per call ([`arithmetic_in`], [`exact!`]):
//! `f32` or `f64` where every input keeps them exact, the model for the rest.
//!
//! This is the one shared place for that rule: typed code of any family that needs the per-thread
//! precision choice uses these, so there is a single module for it. Keep it small.

use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_sqrt, x87_store32, x87_sub,
};
use std::ops::{Add, Div, Mul, Neg, Sub};

/// Whether the running game thread computes at a float's precision: its x87 control word's precision
/// bits are 00 (main, once Direct3D set them).
#[inline]
pub(crate) fn float_precision() -> bool {
    engine_core::x87::control_word() & 0x0300 == 0
}

#[inline]
pub(crate) fn directed_rounding() -> bool {
    const ROUNDING_CONTROL: u16 = 0x0c00;
    engine_core::x87::control_word() & ROUNDING_CONTROL != 0
}

/// The type that gives the x87's result of one function's float inputs on the running thread
/// ([`arithmetic_in`]).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Arithmetic {
    /// `f32`.
    Float,
    /// `f64`.
    Double,
    /// [`Main24`].
    X87,
}

/// The magnitudes (a float's bits without the sign, both ends included) of the inputs that keep a
/// function's steps exact in `f32` at 24 bits (`float`) and in `f64` at 53 bits (`double`); 0 is
/// always in. Each function's range comes with the bounds that show it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Range {
    pub(crate) float: [u32; 2],
    pub(crate) double: [u32; 2],
}

/// The anim keys' range, for a function of a few sums and products (with at most four factors in a
/// product, as `00a42070`'s value has). At 24 bits every input 0 or a magnitude from 2^-12 to 2^19:
/// every nonzero step stays between about 2^-117 and 2^80, in a float's normal range, where the x87
/// rounds as `f32` does. At 53 bits every magnitude at most 2^19: every nonzero step stays between
/// 2^-596 and 2^169 (a ratio's quotient, whose store to infinity is alike on both), in a double's
/// normal range; the steps of a sum of products stay below about 2^80, so no float stored between
/// them overflows; and no NaN can arise but a `0 / 0` (which a caller gives to [`Main24`]: the x87's
/// indefinite is negative, an ARM host's positive).
pub(crate) const KEYS: Range = Range {
    float: [0x3980_0000, 0x4900_0000],
    double: [0, 0x4900_0000],
};

/// The arithmetic that gives the x87's result for the float words `inputs` under the running
/// thread's control word, rounding to nearest: `f32` at 24 bits and `f64` at 53 bits when every
/// input is within `range`, [`Main24`] otherwise, and under any other precision or rounding.
#[inline]
pub(crate) fn arithmetic_in(inputs: &[u32], range: Range) -> Arithmetic {
    let within = |[lowest, highest]: [u32; 2]| {
        inputs.iter().all(|bits| {
            let m = bits & 0x7fff_ffff;
            m == 0 || m.wrapping_sub(lowest) <= highest - lowest
        })
    };
    match engine_core::x87::control_word() & 0x0f00 {
        0x0000 if within(range.float) => Arithmetic::Float,
        0x0200 if within(range.double) => Arithmetic::Double,
        _ => Arithmetic::X87,
    }
}

/// `$e` with `R` the type [`arithmetic_in`] picks for the float words `$inputs` in `$range`
/// ([`KEYS`] when it is left out).
macro_rules! exact {
    ($inputs:expr, $e:expr) => {
        $crate::native::exact!($inputs, $crate::native::KEYS, $e)
    };
    ($inputs:expr, $range:expr, $e:expr) => {
        match $crate::native::arithmetic_in($inputs, $range) {
            $crate::native::Arithmetic::Float => {
                type R = f32;
                $e
            }
            $crate::native::Arithmetic::Double => {
                type R = f64;
                $e
            }
            $crate::native::Arithmetic::X87 => {
                type R = $crate::native::Main24;
                $e
            }
        }
    };
}
pub(crate) use exact;

/// Asserts that [`arithmetic_in`] takes `range` for the magnitudes `float` at 24 bits and `double`
/// at 53 bits: both ends and 0 (and the smallest denormal where the range starts at 0), either
/// sign, take plain arithmetic, and the float just past each end (beyond 0 and below an infinity,
/// which is past every range) the x87 model.
#[cfg(test)]
pub(crate) fn assert_range(range: Range, float: [u32; 2], double: [u32; 2]) {
    let saved = engine_core::x87::control_word();
    let precisions = [
        (0x007f, Arithmetic::Float, float),
        (0x027f, Arithmetic::Double, double),
    ];
    for (word, plain, [lowest, highest]) in precisions {
        engine_core::x87::set_control_word(word);
        for sign in [0, 0x8000_0000] {
            for m in [0, lowest.max(1), highest] {
                let got = arithmetic_in(&[m | sign], range);
                assert_eq!(got, plain, "{:#010x} under {word:#06x}", m | sign);
            }
            for m in [lowest.wrapping_sub(1), highest + 1] {
                if m != 0 && m != u32::MAX {
                    let got = arithmetic_in(&[m | sign], range);
                    assert_eq!(got, Arithmetic::X87, "{:#010x} under {word:#06x}", m | sign);
                }
            }
        }
    }
    engine_core::x87::set_control_word(saved);
}

/// A float store of a double (`FSTP dword`): rounded to the nearest float.
#[allow(clippy::cast_possible_truncation)]
#[inline]
pub(crate) fn to_float(value: f64) -> f32 {
    value as f32
}

/// One arithmetic step's result rounded to a float's 24 bits (to nearest, ties to even, the
/// exponent kept), as the exe's x87 arithmetic rounds on the main thread. Infinities, NaNs and
/// zeros as they are.
#[inline]
pub(crate) fn round_to_24_bits(value: f64) -> f64 {
    let bits = value.to_bits();
    let exponent = (bits >> 52) & 0x7ff;
    if exponent == 0 || exponent == 0x7ff {
        return value;
    }
    const DROPPED: u64 = (1 << 29) - 1;
    const HALF: u64 = 1 << 28;
    let rest = bits & DROPPED;
    let kept = bits >> 29;
    let up = rest > HALF || (rest == HALF && kept & 1 != 0);
    f64::from_bits((kept + u64::from(up)) << 29)
}

/// The type one function computes in on the running thread ([`float_precision`]): `f32` or `f64`.
pub(crate) trait Real:
    Copy
    + PartialOrd
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
{
    const ZERO: Self;
    const ONE: Self;
    /// `FLD dword` of a float's bits.
    fn load(bits: u32) -> Self;
    /// A float memory operand of an arithmetic instruction (`FMUL dword` and the like): as
    /// [`Real::load`], except that the x87 model keeps a signalling NaN signalling, so that where
    /// it meets a quiet NaN the quiet one is the result.
    #[inline]
    fn operand(bits: u32) -> Self {
        Self::load(bits)
    }
    /// `FSTP dword`: rounded to a float, as its bits.
    fn store(self) -> u32;
    /// `FSQRT` at this precision.
    fn sqrt(self) -> Self;
    /// The value as a double, for a callee that takes one.
    fn wide(self) -> f64;
    /// A callee's double result at this precision (rounded to a float on main).
    fn narrow(value: f64) -> Self;
}

impl Real for f32 {
    const ZERO: f32 = 0.0;
    const ONE: f32 = 1.0;
    #[inline]
    fn load(bits: u32) -> f32 {
        f32::from_bits(bits)
    }
    #[inline]
    fn store(self) -> u32 {
        self.to_bits()
    }
    #[inline]
    fn sqrt(self) -> f32 {
        f32::sqrt(self)
    }
    #[inline]
    fn wide(self) -> f64 {
        f64::from(self)
    }
    #[inline]
    fn narrow(value: f64) -> f32 {
        to_float(value)
    }
}

impl Real for f64 {
    const ZERO: f64 = 0.0;
    const ONE: f64 = 1.0;
    #[inline]
    fn load(bits: u32) -> f64 {
        f64::from(f32::from_bits(bits))
    }
    #[inline]
    fn store(self) -> u32 {
        to_float(self).to_bits()
    }
    #[inline]
    fn sqrt(self) -> f64 {
        f64::sqrt(self)
    }
    #[inline]
    fn wide(self) -> f64 {
        self
    }
    #[inline]
    fn narrow(value: f64) -> f64 {
        value
    }
}

/// A value on the x87 stack: an `f64` each step rounds as the x87 helpers do, at the running
/// thread's precision (24 bits on the main thread, with the x87's exponent range), with the x87's
/// choice of NaN.
#[derive(Clone, Copy, PartialEq, PartialOrd, Debug)]
pub(crate) struct Main24(f64);

impl Add for Main24 {
    type Output = Main24;
    #[inline]
    fn add(self, other: Main24) -> Main24 {
        Main24(x87_add(self.0, other.0))
    }
}

impl Sub for Main24 {
    type Output = Main24;
    #[inline]
    fn sub(self, other: Main24) -> Main24 {
        Main24(x87_sub(self.0, other.0))
    }
}

impl Mul for Main24 {
    type Output = Main24;
    #[inline]
    fn mul(self, other: Main24) -> Main24 {
        Main24(x87_mul(self.0, other.0))
    }
}

impl Div for Main24 {
    type Output = Main24;
    #[inline]
    fn div(self, other: Main24) -> Main24 {
        Main24(x87_div(self.0, other.0))
    }
}

impl Neg for Main24 {
    type Output = Main24;
    /// `FCHS`: the sign flipped, NaNs too.
    #[inline]
    fn neg(self) -> Main24 {
        Main24(-self.0)
    }
}

impl Real for Main24 {
    const ZERO: Main24 = Main24(0.0);
    const ONE: Main24 = Main24(1.0);
    /// `FLD dword`: exact, a signalling NaN quieted.
    #[inline]
    fn load(bits: u32) -> Main24 {
        Main24(x87_load32(bits))
    }
    /// A float memory operand as the instruction sees it: exact, a signalling NaN still signalling.
    #[inline]
    fn operand(bits: u32) -> Main24 {
        Main24(x87_m32(bits))
    }
    #[inline]
    fn store(self) -> u32 {
        x87_store32(self.0)
    }
    #[inline]
    fn sqrt(self) -> Main24 {
        Main24(x87_sqrt(self.0))
    }
    #[inline]
    fn wide(self) -> f64 {
        self.0
    }
    /// A double as the x87 holds it after `FLD qword` or as a memory operand: exact (each one the
    /// emission loads is a constant or an integer).
    #[inline]
    fn narrow(value: f64) -> Main24 {
        Main24(value)
    }
}
