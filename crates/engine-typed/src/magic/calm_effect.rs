//! `CalmEffect` (the Xbox PDB unit `fallout shared/magic/calmeffect`, translated in
//! `calmeffect.rs`), native: the effect that calms its target, with its copy, its target check
//! against the level formula, and its start, per-frame update and finish on the combat
//! controller.
//!
//! **Native.** Calls into this family go through `typed_call!`; the `ValueModifierEffect` base
//! methods, the target's vtable and the combat controller stay by address.
//!
//! **Floats.** The magnitude is stored as a float through `x87_store32`; the update's seconds
//! are passed as the exe passes them (`FLD`/`FSTP`, a signalling NaN quieted).

use engine_core::ptr::Ptr;
use engine_core::x87::{x87_quiet_bits, x87_store32};
use engine_core::{args, entry, AbiFn, Engine};

/// `0059bb30` (thiscall): the effect's target (+0x24).
const EFFECT_TARGET: u32 = 0x0059_bb30;
/// `MagicFormulas::CheckTargetLevelMagnitude` (`006494d0`, cdecl: level, magnitude).
const CHECK_TARGET_LEVEL_MAGNITUDE: u32 = 0x0064_94d0;
/// `ValueModifierEffect::Start` (`0082c000`).
const VALUE_MODIFIER_EFFECT_START: u32 = 0x0082_c000;
/// `ValueModifierEffect::Update` (`0082c660`, thiscall: one `float`).
const VALUE_MODIFIER_EFFECT_UPDATE: u32 = 0x0082_c660;
/// `ValueModifierEffect::Finish` (`0082c810`).
const VALUE_MODIFIER_EFFECT_FINISH: u32 = 0x0082_c810;

/// The effect's target as an actor (`00822b40` of `0059bb30`), null without a target.
pub(super) fn target_actor(e: &mut Engine, this: u32) -> u32 {
    if e.call(EFFECT_TARGET, &args![this]).u32() == 0 {
        0
    } else {
        let target = e.call(EFFECT_TARGET, &args![this]).u32();
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0082_2b40,
            crate::magic::magic_target::target_as_actor(e, crate::word_as(target))
        )
    }
}

// Typed from 0080a930
pub fn calm_effect_copy(e: &mut Engine, this: Ptr) -> u32 {
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x4cu32)
    )
    .addr();
    let copy = if block == 0 {
        0
    } else {
        let base = this.addr();
        let item = e.mem.u32(base + 0xc);
        let spell = e.mem.u32(base + 8);
        let caster = e.mem.u32(base + 0x28);
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0080_a900,
            crate::magic::effect_classes::calm_effect_construct(
                e,
                crate::word_as(block),
                crate::word_as(caster),
                crate::word_as(spell),
                crate::word_as(item)
            )
        )
        .addr()
    };
    e.vcall(this.addr(), 0x44, &args![copy]);
    copy
}

// Typed from 0080a9e0
pub fn calm_effect_check_target(e: &mut Engine, this: Ptr, target: u32) -> bool {
    let actor = if target == 0 {
        0
    } else {
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0082_2b40,
            crate::magic::magic_target::target_as_actor(e, crate::word_as(target))
        )
    };
    if actor == 0
        || e.vcall(actor, 0x22c, &args![0u32]).bool()
        || e.vcall(actor, 0x2e8, &[]).bool()
        || !(engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x0049_3bb0,
            crate::ai_queries::queries::byte_at_104(e, crate::word_as(actor))
        ) != 0)
    {
        return false;
    }
    let magnitude = f64::from(engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0049_5460,
        crate::animation::transform::scale_of(e, crate::word_as(this))
    ));
    let magnitude = x87_store32(magnitude);
    let level = u32::from(
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0087_f9f0,
            crate::ai::actor_core_values::base_calculated_level(e, crate::word_as(actor))
        ))
        .u16(),
    );
    engine_core::typed_call!(crate::magic::FAMILY, 0x006494d0, crate::magic::effect_updates::magic_formulas_check_target_level_magnitude(e, crate::word_as(level), crate::word_as(magnitude)); registers level, magnitude)
        .bool()
}

// Typed from 0080aa90
pub fn calm_effect_start(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(crate::magic::FAMILY, 0x0082c000, crate::magic::effect_updates::value_modifier_effect_start(e, crate::word_as(this)); registers this);
    let actor = target_actor(e, this.addr());
    if actor != 0 && e.vcall(actor, 0x428, &[]).u32() != 0 {
        let controller = e.vcall(actor, 0x428, &[]).u32();
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0098_07d0,
            crate::ai::lifecycle::combat_controller_start_calmed(e, crate::word_as(controller))
        );
    }
}

// Typed from 0080ab10
pub fn calm_effect_update(e: &mut Engine, this: Ptr, seconds: f32) {
    engine_core::typed_call!(crate::magic::FAMILY, 0x0082c660, crate::magic::effect_updates::value_modifier_effect_update(e, crate::word_as(this), crate::word_as(x87_quiet_bits(seconds.to_bits()))); registers this, x87_quiet_bits(seconds.to_bits()));
    let actor = target_actor(e, this.addr());
    if actor == 0 {
        return;
    }
    let calm = if actor != 0 && e.vcall(actor, 0x428, &[]).u32() != 0 {
        let controller = e.vcall(actor, 0x428, &[]).u32();
        u8::from(engine_core::typed_call!(
            crate::draw::FAMILY,
            0x0047_c850,
            crate::draw::shapes::answers_false(e, crate::word_as(controller))
        ))
    } else {
        1
    };
    if e.vcall(actor, 0x22c, &args![0u32]).bool() || e.vcall(actor, 0x2e8, &[]).bool() || calm == 0
    {
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0080_4210,
            crate::magic::active_effect::active_effect_dispel(e, crate::word_as(this), false)
        );
    }
}

// Typed from 0080abf0
pub fn calm_effect_finish(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(crate::magic::FAMILY, 0x0082c810, crate::magic::effect_updates::value_modifier_effect_finish(e, crate::word_as(this)); registers this);
    let actor = target_actor(e, this.addr());
    if actor != 0 && e.vcall(actor, 0x428, &[]).u32() != 0 {
        let controller = e.vcall(actor, 0x428, &[]).u32();
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(controller))
        );
    }
}

/// This unit's native functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0080_a930, calm_effect_copy(Ptr) -> u32),
        entry!(0x0080_a9e0, calm_effect_check_target(Ptr, u32) -> bool),
        entry!(0x0080_aa90, calm_effect_start(Ptr)),
        entry!(0x0080_ab10, calm_effect_update(Ptr, f32)),
        entry!(0x0080_abf0, calm_effect_finish(Ptr)),
    ]
}
