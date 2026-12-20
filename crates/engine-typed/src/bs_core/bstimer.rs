//! `BSCore/bstimer` (Xbox PDB source unit), subsystem `BSCore`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.

use engine_core::prelude::*;
use engine_core::x87::{x87_add, x87_div, x87_mul, x87_store32, x87_sub};

/// `Sleep` (KERNEL32 import slot).
const SLEEP_IMPORT: u32 = 0x00fd_f104;
/// `0.0` (`double`), the value `fClamp` is compared with.
const ZERO: u32 = 0x0101_2060;
/// Milliseconds to seconds, stored as the exact widening of 0.001f32.
const MILLISECONDS_TO_SECONDS: u32 = 0x0101_6978;
/// `BSTimer::fGlobalTimeMultiplier` (Xbox PDB static `float`).
const GLOBAL_TIME_MULTIPLIER: u32 = 0x011a_c3a0;

crate::image! {
    /// `BSTimer` (Xbox PDB), 0x20 bytes.
    pub struct BSTimer / BSTimerImage: 0x20 {
0x00 cDisableCounter: u8,
0x1 reserved_1: [u8; 3],
0x04 fClamp: f32,
0x08 fClampRemainder: f32,
0x0C fDelta: f32,
0x10 fDeltaUnmodified: f32,
0x14 iLastTime: u32,
0x18 iFirstTime: u32,
0x1c reserved_1c: [u8; 1],
0x1D bZeroDelta: bool,
0x1e reserved_1e: [u8; 2],
}
}

/// `FISTP qword` with the control word set to truncate (`OR 0xC00`): the
/// integer indefinite `i64::MIN` for NaN and values out of range.
fn whole_ticks(value: f32) -> u32 {
    let bytes = engine_core::x87::fistp_chop64(f64::from(value)).to_le_bytes();
    u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
}
// Typed from 00aa4ee0
/// Advance the frame timer and update elapsed time.
pub fn fn_00aa4ee0(e: &mut Engine, this: Ptr<BSTimer>, now: u32) {
    let mut time = now.wrapping_sub(e.get(this, BSTimer::iFirstTime));
    if e.get(this, BSTimer::cDisableCounter) != 0 {
        e.set(this, BSTimer::fDelta, 0.0);
        return;
    }
    let clamp = e.get(this, BSTimer::fClamp);
    let zero: f64 = e.global(ZERO);
    if x87_load32(clamp.to_bits()) == zero {
        let mut elapsed = time.wrapping_sub(e.get(this, BSTimer::iLastTime));
        if elapsed == 0 {
            e.set(this, BSTimer::bZeroDelta, true);
            elapsed = 1;
        } else {
            e.set(this, BSTimer::bZeroDelta, false);
            if elapsed > 0xa6 {
                elapsed = 0xa6;
            }
        }
        if elapsed < 10 {
            e.call(SLEEP_IMPORT, &args![10 - elapsed]);
            elapsed = 10;
        }
        let seconds = x87_mul(f64::from(elapsed), e.global(MILLISECONDS_TO_SECONDS));
        e.set(this, BSTimer::fDelta, f32::from_bits(x87_store32(seconds)));
    } else {
        let remainder = e.get(this, BSTimer::fClampRemainder);
        let clamp = e.get(this, BSTimer::fClamp);
        let sum = x87_add(x87_load32(remainder.to_bits()), x87_m32(clamp.to_bits()));
        e.set(
            this,
            BSTimer::fClampRemainder,
            f32::from_bits(x87_store32(sum)),
        );
        let remainder = e.get(this, BSTimer::fClampRemainder);
        // `FISTP qword` truncating; `FILD` of the low word alone (the high
        // word is stored as 0), then `FSUBR`.
        let whole = whole_ticks(remainder);
        let rest = x87_sub(
            x87_m32(e.get(this, BSTimer::fClampRemainder).to_bits()),
            f64::from(whole),
        );
        e.set(
            this,
            BSTimer::fClampRemainder,
            f32::from_bits(x87_store32(rest)),
        );
        time = e.get(this, BSTimer::iLastTime).wrapping_add(whole);
        let clamp = e.get(this, BSTimer::fClamp);
        let seconds = x87_mul(
            x87_load32(clamp.to_bits()),
            e.global(MILLISECONDS_TO_SECONDS),
        );
        e.set(this, BSTimer::fDelta, f32::from_bits(x87_store32(seconds)));
    }
    e.set(this, BSTimer::iLastTime, time);
    let delta = e.get(this, BSTimer::fDelta);
    e.set(
        this,
        BSTimer::fDeltaUnmodified,
        f32::from_bits(x87_quiet_bits(delta.to_bits())),
    );
    let delta = e.get(this, BSTimer::fDelta);
    let multiplier: u32 = e.global(GLOBAL_TIME_MULTIPLIER);
    let scaled = x87_mul(x87_load32(delta.to_bits()), x87_m32(multiplier));
    e.set(this, BSTimer::fDelta, f32::from_bits(x87_store32(scaled)));
}

// Typed from 00aa50a0
/// Increment the byte tracking nested timer disables.
pub fn bs_timer_disable(e: &mut Engine, this: Ptr<BSTimer>) {
    let counter = e.get(this, BSTimer::cDisableCounter);
    let next = e.get(this, BSTimer::cDisableCounter).wrapping_add(1);
    e.set(this, BSTimer::cDisableCounter, next);
    if counter != 0 {
        return;
    }
    let now = e.call(GET_TICK_COUNT_IMPORT, &args![]).u32();
    let last = now.wrapping_sub(e.get(this, BSTimer::iLastTime));
    e.set(this, BSTimer::iLastTime, last);
    let first = now.wrapping_sub(e.get(this, BSTimer::iFirstTime));
    e.set(this, BSTimer::iFirstTime, first);
}

/// The float `SetGlobalTimeMultiplier` always stores the new value in and `00aa4e40` moves
/// `fGlobalTimeMultiplier` towards (`011ac3a4`; by its use the Xbox PDB static
/// `fGlobalTimeMultiplierTarget`, the address not confirmed by a name), and the float rate
/// of that move (`011ac3ac`).
const GLOBAL_TIME_MULTIPLIER_TARGET: u32 = 0x011a_c3a4;
const GLOBAL_TIME_MULTIPLIER_RATE: u32 = 0x011a_c3ac;
/// `GetTickCount` (KERNEL32 import slot).
const GET_TICK_COUNT_IMPORT: u32 = 0x00fd_f060;
/// `bUseGlobalTimeMultiplierTarget` (Xbox PDB, `+0x1c`; not in the layout above).
const USE_TARGET: u32 = 0x1c;

// Typed from 00aa4db0
/// Set the global time scale target and apply the configured transition policy.
pub fn bs_timer_set_global_time_multiplier(
    e: &mut Engine,
    this: Ptr<BSTimer>,
    value: u32,
    immediate: u32,
) {
    let use_target = e.mem.u8(this.addr() + USE_TARGET);
    e.mem
        .set_u32(GLOBAL_TIME_MULTIPLIER_TARGET, x87_quiet_bits(value));
    if use_target != 0 {
        if immediate & 0xff != 0 {
            let target = x87_quiet_bits(e.mem.u32(GLOBAL_TIME_MULTIPLIER_TARGET));
            e.mem.set_u32(GLOBAL_TIME_MULTIPLIER, target);
        }
        return;
    }
    let multiplier = x87_load32(e.mem.u32(GLOBAL_TIME_MULTIPLIER));
    if multiplier == x87_load32(value) {
        return;
    }
    let delta = x87_load32(e.get(this, BSTimer::fDelta).to_bits());
    let divided = x87_div(delta, x87_m32(e.mem.u32(GLOBAL_TIME_MULTIPLIER)));
    e.set(this, BSTimer::fDelta, f32::from_bits(x87_store32(divided)));
    e.mem.set_u32(GLOBAL_TIME_MULTIPLIER, x87_quiet_bits(value));
    let delta = x87_load32(e.get(this, BSTimer::fDelta).to_bits());
    let product = x87_mul(delta, x87_m32(e.mem.u32(GLOBAL_TIME_MULTIPLIER)));
    e.set(this, BSTimer::fDelta, f32::from_bits(x87_store32(product)));
}

// Typed from 00aa4e40
/// Unnamed in the engine map (unit `bstimer`; no argument): moves
/// `fGlobalTimeMultiplier` towards the target at `011ac3a4` by the rate at `011ac3ac`: below
/// the target it is multiplied by `rate + 1` and capped at the target; above it (ordered)
/// by `1 - rate` and raised back to the target when it falls below. Equal or unordered:
/// unchanged.
pub fn fn_00aa4e40(e: &mut Engine) {
    let target = |e: &Engine| x87_load32(e.mem.u32(GLOBAL_TIME_MULTIPLIER_TARGET));
    let multiplier = |e: &Engine| x87_load32(e.mem.u32(GLOBAL_TIME_MULTIPLIER));
    let rate = |e: &Engine| x87_load32(e.mem.u32(GLOBAL_TIME_MULTIPLIER_RATE));
    // FLD mult; FLD target; FCOMPP; TEST AH,0x41; JNZ: falls through when target > mult.
    if multiplier(e) < target(e) {
        let factor = x87_add(rate(e), 1.0);
        let grown = x87_mul(factor, x87_m32(e.mem.u32(GLOBAL_TIME_MULTIPLIER)));
        e.mem.set_u32(GLOBAL_TIME_MULTIPLIER, x87_store32(grown));
        // TEST AH,5; JP: capped when target < mult.
        if multiplier(e) > target(e) {
            let capped = x87_quiet_bits(e.mem.u32(GLOBAL_TIME_MULTIPLIER_TARGET));
            e.mem.set_u32(GLOBAL_TIME_MULTIPLIER, capped);
        }
        return;
    }
    // TEST AH,5; JP: only target < mult goes on.
    if multiplier(e).partial_cmp(&target(e)) != Some(std::cmp::Ordering::Greater) {
        return;
    }
    // FLD rate; FLD1; FSUBRP (DE E1): 1 - rate.
    let factor = x87_sub(1.0, rate(e));
    let shrunk = x87_mul(factor, x87_m32(e.mem.u32(GLOBAL_TIME_MULTIPLIER)));
    e.mem.set_u32(GLOBAL_TIME_MULTIPLIER, x87_store32(shrunk));
    // TEST AH,0x41; JNZ: raised to the target when target > mult.
    if multiplier(e) < target(e) {
        let raised = x87_quiet_bits(e.mem.u32(GLOBAL_TIME_MULTIPLIER_TARGET));
        e.mem.set_u32(GLOBAL_TIME_MULTIPLIER, raised);
    }
}

// Typed from 00aa5040
/// Refresh the time baseline when the last disable is lifted.
pub fn bs_timer_enable(e: &mut Engine, this: Ptr<BSTimer>) {
    let counter = e.get(this, BSTimer::cDisableCounter);
    if counter == 0 {
        return;
    }
    let counter = e.get(this, BSTimer::cDisableCounter);
    e.set(this, BSTimer::cDisableCounter, counter.wrapping_sub(1));
    if e.get(this, BSTimer::cDisableCounter) != 0 {
        return;
    }
    let now = e.call(GET_TICK_COUNT_IMPORT, &args![]).u32();
    let last = now.wrapping_sub(e.get(this, BSTimer::iLastTime));
    e.set(this, BSTimer::iLastTime, last);
    let first = now.wrapping_sub(e.get(this, BSTimer::iFirstTime));
    e.set(this, BSTimer::iFirstTime, first);
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00aa_50a0, bs_timer_disable(Ptr<BSTimer>)),
        entry!(0x00aa_4ee0, fn_00aa4ee0(Ptr<BSTimer>, u32)),
        entry!(
            0x00aa_4db0,
            bs_timer_set_global_time_multiplier(Ptr<BSTimer>, u32, u32)
        ),
        entry!(0x00aa_4e40, fn_00aa4e40()),
        entry!(0x00aa_5040, bs_timer_enable(Ptr<BSTimer>)),
    ]
}
