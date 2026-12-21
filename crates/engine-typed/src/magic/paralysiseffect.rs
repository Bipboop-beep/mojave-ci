use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

const VALUE_MODIFIER_START: u32 = 0x0082_c000;
const VALUE_MODIFIER_UPDATE: u32 = 0x0082_c660;
/// `0059bb30` (`thiscall`): the effect's magic target;
/// `MagicTarget::GetTargetAsActor` (engine map, `00822b40`).
const EFFECT_TARGET_0059BB30: u32 = 0x0059_bb30;
const GET_TARGET_AS_ACTOR: u32 = 0x0082_2b40;
/// `MobileObject::StopCurrentDialogue` (engine map, `00934250`, `thiscall`).
const STOP_CURRENT_DIALOGUE: u32 = 0x0093_4250;
/// `ActiveEffect::Dispel` (engine map, `00804210`, `thiscall`, one word).
const DISPEL: u32 = 0x0080_4210;

/// The effect's target as an actor (`0059bb30`, then
/// `MagicTarget::GetTargetAsActor`), or 0.
fn target_actor(e: &mut Engine, this: Ptr) -> u32 {
    if typed_call!(
        crate::forms::FAMILY,
        0x0059_bb30,
        crate::forms::unplaced_a_005::creature_notes_misc::word_at_24(e, crate::word_as(this))
    )
    .into_ret()
    .u32()
        == 0
    {
        return 0;
    }
    let target = typed_call!(
        crate::forms::FAMILY,
        0x0059_bb30,
        crate::forms::unplaced_a_005::creature_notes_misc::word_at_24(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::magic::FAMILY,
        0x0082_2b40,
        crate::magic::magic_target::target_as_actor(e, crate::word_as(target))
    )
    .into_ret()
    .u32()
}

// Typed from 008263c0
/// `ParalysisEffect::Start` (engine map; `thiscall`): with a target actor,
/// stops its dialogue (`MobileObject::StopCurrentDialogue`), calls its
/// slot +0x234 (the answer is not used) and `ValueModifierEffect::Start`.
pub fn paralysis_effect_start(e: &mut Engine, this: Ptr) {
    let actor = target_actor(e, this);
    if actor == 0 {
        return;
    }
    typed_call!(
        crate::ai::FAMILY,
        0x0093_4250,
        crate::ai::mobile_object_dialogue::stop_current_dialogue(e, crate::word_as(actor))
    );
    e.vcall(actor, 0x234, &[]);
    typed_call!(
        crate::magic::FAMILY,
        0x0082_c000,
        crate::magic::effect_updates::value_modifier_effect_start(e, crate::word_as(this))
    );
}

// Typed from 00826430
/// `ParalysisEffect::Update` (engine map; `thiscall`, `RET 4`: the elapsed
/// seconds): `ValueModifierEffect::Update` with the seconds, then the
/// effect is dispelled (with 1) when the target actor's slot +0x22C (with
/// 0) answers true.
pub fn paralysis_effect_update(e: &mut Engine, this: Ptr, seconds: f32) {
    let seconds = x87_quiet_bits(seconds.to_bits());
    typed_call!(
        crate::magic::FAMILY,
        0x0082_c660,
        crate::magic::effect_updates::value_modifier_effect_update(
            e,
            crate::word_as(this),
            crate::word_as(seconds)
        )
    );
    let actor = target_actor(e, this);
    if actor != 0 && e.vcall(actor, 0x22c, &args![0u32]).bool() {
        typed_call!(
            crate::magic::FAMILY,
            0x0080_4210,
            crate::magic::active_effect::active_effect_dispel(
                e,
                crate::word_as(this),
                crate::word_as(1u32)
            )
        );
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0082_63c0, paralysis_effect_start(Ptr)),
        entry!(0x0082_6430, paralysis_effect_update(Ptr, f32)),
    ]
}
