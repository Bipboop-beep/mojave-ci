//! Small functions that natives of several crates call: addresses inside an object, which one body
//! gives for many classes, and the float check. They are no members of `leaves`, so a test that
//! stands in for one of them leaves that family's direct calls on.

use super::{Family, FamilyId, Threads};
use crate::abi::{AbiFn, OneWord};
use crate::ptr::Ptr;
use crate::x87::x87_step;
use crate::Engine;

/// This family's bit: what each `typed_call!` of it names.
pub const FAMILY: FamilyId = FamilyId::new(43);

/// `NV_TYPED=shared`. On unless `NV_TYPED` says otherwise (`NV_TYPED=off` or `shared:off`): its
/// functions ran as members of `topic_search` and `topic_order` before.
pub static SHARED: Family = Family {
    name: "shared",
    id: FAMILY,
    past_gate: true,
    threads: Threads::Both,
    stage2: false,
    funcs,
};

/// The `double` 0.0 [`approx_equal`] compares its epsilon with.
const ZERO: u32 = 0x0101_2060;

// Typed from 004612e0
/// `this + 0x108`: on the data handler, the first node of its topic list. One body for several
/// classes.
#[inline(always)]
pub fn address_plus_108(_e: &mut Engine, this: impl OneWord) -> u32 {
    this.one_word().wrapping_add(0x108)
}

// Typed from 005d8a70
/// `this + 0x2c`: on a topic, the first node of its list of per-quest entries. One body for
/// several classes.
#[inline(always)]
pub fn address_plus_2c(_e: &mut Engine, this: impl OneWord) -> u32 {
    this.one_word().wrapping_add(0x2c)
}

// Typed from 00717e50
/// `this + 4`: on a per-quest entry, its info array. One body for many classes (a process's
/// running package among them, through its vtable).
#[inline(always)]
pub fn address_plus_4(_e: &mut Engine, this: impl OneWord) -> u32 {
    this.one_word().wrapping_add(4)
}

// Typed from 0040eb10
/// Whether `a` and `b` differ by less than `epsilon` (cdecl, three floats): false when `epsilon`
/// is below the `double` 0.0 at `01012060`, else `epsilon > |a - b|` in doubles, the difference
/// taken as `a - b` when `b < a` and as `b - a` otherwise (also with a NaN). A NaN gives false.
#[inline]
pub fn approx_equal(e: &mut Engine, a: f32, b: f32, epsilon: f32) -> bool {
    let zero: f64 = e.global(ZERO);
    if f64::from(epsilon) < zero {
        return false;
    }
    let (a, b) = (f64::from(a), f64::from(b));
    let difference = if b < a {
        (x87_step(a) - b).value()
    } else {
        (x87_step(b) - a).value()
    };
    f64::from(epsilon) > difference
}

fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        crate::entry!(0x0046_12e0, address_plus_108(Ptr) -> u32),
        crate::entry!(0x005d_8a70, address_plus_2c(Ptr) -> u32),
        crate::entry!(0x0071_7e50, address_plus_4(Ptr) -> u32),
        crate::entry!(0x0040_eb10, approx_equal(f32, f32, f32) -> bool),
    ]
}
