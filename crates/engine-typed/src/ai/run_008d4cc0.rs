use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// The double 0.0 the armour values are compared with (`.rdata`).
const ZERO_DOUBLE: u32 = 0x0101_2060;
/// `0087d880` (`thiscall`, no stack words, no engine-map name): the base value (`ST0`).
const BASE_VALUE: u32 = 0x0087_d880;
/// The object at `this` +0xA4 with its own vtable (by its use, the actor-value interface);
/// its slots +0xC, +0x10, +0x14 and +0x18 take an index and answer `ST0`.
const VALUES: u32 = 0xa4;

/// Shared body of `fn_008d4cc0` and `fn_008d4db0`: the base value (`0087d880`, stored as a
/// float), replaced by the value of `this`'s vtable slot +0x48C `(index, &flag)` when that
/// sets the flag, plus each slot of `VALUES` in `slots` (the first `FADD` of the float, the
/// later ones of the running double), stored at `field` and answered.
fn computed_armour_value(e: &mut Engine, this: u32, field: u32, index: u32, slots: &[u32]) -> f32 {
    let mut base = x87_store32(
        typed_call!(
            crate::ai::FAMILY,
            0x0087_d880,
            crate::ai::methods::object_get(e, crate::word_as(this))
        )
        .into_ret()
        .f64(),
    );
    e.with_stack(4, |e, flag| {
        let flag = flag.addr();
        e.mem.set_u8(flag, 0);
        let other = x87_store32(e.vcall(this, 0x48c, &args![index, flag]).f64());
        if e.mem.u8(flag) != 0 {
            base = x87_quiet_bits(other);
        }
    });
    let values = this + VALUES;
    let first = e.vcall(values, slots[0], &args![index]).f64();
    let mut total = x87_add(first, x87_m32(base));
    for slot in &slots[1..] {
        let value = e.vcall(values, *slot, &args![index]).f64();
        total = x87_add(value, total);
    }
    let stored = x87_store32(total);
    e.mem.set_u32(this + field, stored);
    f32::from_bits(x87_quiet_bits(stored))
}

// Typed from 008d4cc0
/// Unnamed in the engine map (`thiscall`, no stack words; answers `ST0`): `fArmorRating`
/// (+0x1B8, see `fn_008d4e80`) while it is not below 0.0 (ordered; an unordered value
/// recomputes); otherwise recomputes it for index 0x12: the base value, the overriding
/// value of vtable slot +0x48C when it sets its flag, plus the values of slots +0x18,
/// +0x10 and +0x14 of the object at +0xA4, stores it and answers it.
pub fn fn_008d4cc0(e: &mut Engine, this: u32) -> f32 {
    let stored = e.mem.u32(this + 0x1b8);
    // FCOMP; TEST AH,0x1; JNZ: below or unordered recomputes.
    if x87_load32(stored) >= e.mem.f64(ZERO_DOUBLE) {
        return f32::from_bits(x87_quiet_bits(stored));
    }
    computed_armour_value(e, this, 0x1b8, 0x12, &[0x18, 0x10, 0x14])
}

// Typed from 008d4db0
/// Unnamed in the engine map (`thiscall`, no stack words; answers `ST0`): as `fn_008d4cc0`
/// for `fArmorThreshold` (+0x1BC) with index 0x4C and the slots +0x18 and +0x14.
pub fn fn_008d4db0(e: &mut Engine, this: u32) -> f32 {
    let stored = e.mem.u32(this + 0x1bc);
    // FCOMP; TEST AH,0x1; JNZ: below or unordered recomputes.
    if x87_load32(stored) >= e.mem.f64(ZERO_DOUBLE) {
        return f32::from_bits(x87_quiet_bits(stored));
    }
    computed_armour_value(e, this, 0x1bc, 0x4c, &[0x18, 0x14])
}

// Typed from 008d4ff0
/// Runs `008ab3a0` on `this` with `value`, then clears the word at +0x140.
pub fn fn_008d4ff0(e: &mut Engine, this: u32, value: u32) {
    typed_call!(
        crate::ai::FAMILY,
        0x008a_b3a0,
        crate::ai::actor_save_buffer::load_game_buffer(
            e,
            crate::word_as(this),
            crate::word_as(value)
        )
    );
    // JIP LN NVSE's game patch at `0x8D5003` (step 3.9-GE, PLAN-3.9 G04) returns here
    // (`leave; ret 4`): a creature keeps the flag word it loaded. The seam answers whether the
    // clear is skipped. One load while the patches are off.
    if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0
        && e.site(0x008d_5003, &[this]).is_some()
    {
        return;
    }
    e.mem.set_u32(this + 0x140, 0);
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x008d_4cc0, fn_008d4cc0(u32) -> f32),
        entry!(0x008d_4db0, fn_008d4db0(u32) -> f32),
        entry!(0x008d_4ff0, fn_008d4ff0(u32, u32)),
    ]
}
