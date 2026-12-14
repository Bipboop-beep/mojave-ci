//! `LimbConditionEffect` (the Xbox PDB unit `fallout/magic/limbconditioneffect`, translated in
//! `limbconditioneffect.rs`), native: the effect that damages one limb or all of them, with its
//! constructor and create, copy, copy data and actor-value modification.
//!
//! **Native.** Calls into this family go through `typed_call!`; the `ValueModifierEffect` base
//! methods, the allocator and the limb settings stay by address.
//!
//! **Floats.** Every x87 step is computed at the running thread's precision (engine-core's x87
//! helpers), each stored as a float where the exe stores one.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `LimbConditionEffect`'s vtable (`0107a3fc`).
const LIMB_CONDITION_EFFECT_VTABLE: u32 = 0x0107_a3fc;
/// `ValueModifierEffect::ModifyActorValue` (`0082ca50`, `thiscall`, `RET 0xC`:
/// actor, `float` value, actor value index).
const VALUE_MODIFIER_EFFECT_MODIFY_ACTOR_VALUE: u32 = 0x0082_ca50;
/// `__RTDynamicCast` and the RTTI type descriptors `.?AVActiveEffect@@` and
/// `.?AVLimbConditionEffect@@`.
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const TYPE_ACTIVE_EFFECT: u32 = 0x011a_0d1c;
const TYPE_LIMB_CONDITION_EFFECT: u32 = 0x011a_118c;
/// The `float` setting read (and its product left unused) for a single limb (`011d1860`).
const SINGLE_LIMB_SETTING: u32 = 0x011d_1860;
/// The `float` setting that scales the value for every limb (`011d17ac`).
const ALL_LIMBS_SETTING: u32 = 0x011d_17ac;
/// The limb condition actor values run for "every limb": indices 0x19 to 0x1F.
const FIRST_LIMB_VALUE: u32 = 0x19;
const END_LIMB_VALUE: u32 = 0x20;

// Typed from 0080f060
pub fn fn_0080f060(e: &mut Engine, this: Ptr, caster: u32, spell: u32, effect: u32) -> Ptr {
    typed_call!(
        crate::magic::FAMILY,
        0x0082_ba60,
        crate::magic::value_modifier_effect::value_modifier_effect_construct(
            e,
            crate::word_as(this),
            crate::word_as(caster),
            crate::word_as(spell),
            crate::word_as(effect)
        )
    );
    e.mem.set_u32(this.addr(), LIMB_CONDITION_EFFECT_VTABLE);
    e.mem.set_u32(this.addr().wrapping_add(0x4c), 0xffff_ffff);
    this
}

// Typed from 0080f0a0
pub fn limb_condition_effect_copy(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x50u32)
    )
    .addr();
    let copy = if block != 0 {
        let caster = e.mem.u32(base + 0x28);
        let spell = e.mem.u32(base + 8);
        let effect = e.mem.u32(base + 0xc);
        typed_call!(
            FAMILY,
            0x0080_f060,
            fn_0080f060(e, Ptr::new(block), caster, spell, effect)
        )
        .addr()
    } else {
        0
    };
    e.vcall(base, 0x44, &args![copy]);
    copy
}

// Typed from 0080f150
pub fn limb_condition_effect_copy_data(e: &mut Engine, this: Ptr, target: u32) {
    typed_call!(
        crate::magic::FAMILY,
        0x0082_bbe0,
        crate::magic::operations::value_modifier_effect_copy_data(
            e,
            crate::word_as(this),
            crate::word_as(target)
        )
    );
    let limb_effect = e
        .call(
            RT_DYNAMIC_CAST,
            &args![
                target,
                0u32,
                TYPE_ACTIVE_EFFECT,
                TYPE_LIMB_CONDITION_EFFECT,
                0u32
            ],
        )
        .u32();
    if limb_effect != 0 {
        let part = e.mem.u32(this.addr().wrapping_add(0x4c));
        e.mem.set_u32(limb_effect.wrapping_add(0x4c), part);
    }
}

// Typed from 0080f1a0
pub fn fn_0080f1a0(e: &mut Engine, caster: u32, spell: u32, effect: u32) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x50u32)
    )
    .addr();
    if block != 0 {
        typed_call!(
            FAMILY,
            0x0080_f060,
            fn_0080f060(e, Ptr::new(block), caster, spell, effect)
        )
        .addr()
    } else {
        0
    }
}

// Typed from 0080f220
pub fn limb_condition_effect_modify_actor_value(
    e: &mut Engine,
    this: Ptr,
    actor: u32,
    value: f32,
    _unused_3: u32,
) {
    let part = e.mem.u32(this.addr().wrapping_add(0x4c));
    if part != 0xffff_ffff {
        let setting = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(SINGLE_LIMB_SETTING))
        );
        let _unused_product = x87_store32(x87_mul(
            x87_load32(value.to_bits()),
            x87_m32(e.mem.u32(setting)),
        ));
        let value = x87_quiet_bits(value.to_bits());
        engine_core::typed_call!(crate::magic::FAMILY, 0x0082ca50, crate::magic::effect_updates::value_modifier_effect_modify_actor_value(e, crate::word_as(this), crate::word_as(actor), crate::word_as(value), crate::word_as(part)); registers this, actor, value, part);
    } else {
        let setting = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(ALL_LIMBS_SETTING))
        );
        let scaled = x87_store32(x87_mul(
            x87_load32(value.to_bits()),
            x87_m32(e.mem.u32(setting)),
        ));
        for index in FIRST_LIMB_VALUE..END_LIMB_VALUE {
            engine_core::typed_call!(crate::magic::FAMILY, 0x0082ca50, crate::magic::effect_updates::value_modifier_effect_modify_actor_value(e, crate::word_as(this), crate::word_as(actor), crate::word_as(x87_quiet_bits(scaled)), crate::word_as(index)); registers this, actor, x87_quiet_bits(scaled), index);
        }
    }
}

/// This unit's native functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0080_f060, fn_0080f060(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x0080_f0a0, limb_condition_effect_copy(Ptr) -> u32),
        entry!(0x0080_f150, limb_condition_effect_copy_data(Ptr, u32)),
        entry!(0x0080_f1a0, fn_0080f1a0(u32, u32, u32) -> u32),
        entry!(
            0x0080_f220,
            limb_condition_effect_modify_actor_value(Ptr, u32, f32, u32)
        ),
    ]
}
