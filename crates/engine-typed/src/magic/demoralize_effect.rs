//! `DemoralizeEffect` (the Xbox PDB unit `fallout shared/magic/demoralizeeffect`, translated in
//! `demoralizeeffect.rs`), native: the effect that makes its target flee from its caster, with
//! its copy, target check, start and finish.
//!
//! **Native.** Calls into this family go through `typed_call!`; the actor's vtable slots and
//! the combat controller stay by address.
//!
//! **Floats.** The magnitude is stored as a float through `x87_store32`; the -1.0 constant is
//! read as a quieted word.

use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{x87_quiet_bits, x87_store32};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `0059bb30` (thiscall): the effect's target (+0x24).
const EFFECT_TARGET: u32 = 0x0059_bb30;
/// `MagicFormulas::CheckTargetLevelMagnitude` (`006494d0`, cdecl: level, magnitude).
const CHECK_TARGET_LEVEL_MAGNITUDE: u32 = 0x0064_94d0;
/// `__RTDynamicCast` (`00ec43fb`, cdecl: object, vfDelta, source type, target type, isReference).
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// `MagicTarget`'s RTTI type descriptor (`.?AVMagicTarget@@`).
const MAGIC_TARGET_TYPE: u32 = 0x011a_0ef8;
/// `Creature`'s RTTI type descriptor (`.?AVCreature@@`).
const CREATURE_TYPE: u32 = 0x011a_106c;
/// `-1.0` (`float`, `01012054`).
const MINUS_ONE: u32 = 0x0101_2054;

/// The effect's target as an actor and its caster as an actor (null when missing).
fn actor_and_caster(e: &mut Engine, this: u32) -> (u32, u32) {
    let actor = if e.call(EFFECT_TARGET, &args![this]).u32() == 0 {
        0
    } else {
        let target = e.call(EFFECT_TARGET, &args![this]).u32();
        typed_call!(
            crate::magic::FAMILY,
            0x0082_2b40,
            crate::magic::magic_target::target_as_actor(e, crate::word_as(target))
        )
    };
    let caster = if typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, this)) == 0 {
        0
    } else {
        let caster = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, this));
        typed_call!(
            crate::magic::FAMILY,
            0x0081_5410,
            crate::magic::magic_caster::magic_caster_get_caster_as_actor(e, crate::word_as(caster))
        )
        .addr()
    };
    (actor, caster)
}

// Typed from 0080c8d0
pub fn demoralize_effect_copy(e: &mut Engine, this: Ptr) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x4cu32)
    )
    .addr();
    let base = this.addr();
    let copy = if block == 0 {
        0
    } else {
        let item = e.mem.u32(base + 0xc);
        let spell = e.mem.u32(base + 8);
        let caster = e.mem.u32(base + 0x28);
        typed_call!(
            crate::magic::FAMILY,
            0x0080_c890,
            crate::magic::effect_classes::demoralize_effect_construct(
                e,
                crate::word_as(block),
                crate::word_as(caster),
                crate::word_as(spell),
                crate::word_as(item)
            )
        )
        .addr()
    };
    let started = e.mem.u8(base + 0x48);
    e.mem.set_u8(copy.wrapping_add(0x48), started);
    e.vcall(base, 0x44, &args![copy]);
    copy
}

// Typed from 0080c980
pub fn demoralize_effect_check_target(e: &mut Engine, this: Ptr, target: u32) -> bool {
    let actor = if target == 0 {
        0
    } else {
        typed_call!(
            crate::magic::FAMILY,
            0x0082_2b40,
            crate::magic::magic_target::target_as_actor(e, crate::word_as(target))
        )
    };
    if actor == 0 || e.vcall(actor, 0x22c, &args![0u32]).bool() || e.vcall(actor, 0x2e8, &[]).bool()
    {
        return false;
    }
    let magnitude = x87_store32(f64::from(typed_call!(
        crate::animation::FAMILY,
        0x0049_5460,
        crate::animation::transform::scale_of(e, crate::word_as(this))
    )));
    let level = u32::from(
        engine_core::abi::RetVal::into_ret(typed_call!(
            crate::ai::FAMILY,
            0x0087_f9f0,
            crate::ai::actor_core_values::base_calculated_level(e, crate::word_as(actor))
        ))
        .u16(),
    );
    if !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::magic::FAMILY,
        CHECK_TARGET_LEVEL_MAGNITUDE,
        crate::magic::effect_updates::magic_formulas_check_target_level_magnitude(
            e,
            crate::word_as(level),
            crate::word_as(magnitude)
        )
    ))
    .bool()
    {
        return false;
    }
    let creature = e
        .call(
            RT_DYNAMIC_CAST,
            &args![target, 0u32, MAGIC_TARGET_TYPE, CREATURE_TYPE, 0u32],
        )
        .u32();
    creature != 0
        || !typed_call!(
            crate::forms::FAMILY,
            0x0060_8d80,
            crate::forms::methods::tesnpc_test_limit(e, crate::word_as(actor))
        )
}

// Typed from 0080ca50
pub fn demoralize_effect_start(e: &mut Engine, this: Ptr) {
    let (actor, caster) = actor_and_caster(e, this.addr());
    if actor == 0 || caster == 0 {
        return;
    }
    if e.vcall(actor, 0x428, &[]).u32() != 0 {
        let controller = e.vcall(actor, 0x428, &[]).u32();
        typed_call!(
            crate::ai::FAMILY,
            0x008d_0600,
            crate::ai::process_lists::print_lists(
                e,
                crate::word_as(controller),
                crate::word_as(caster),
                0u32
            )
        );
        e.mem.set_u8(this.addr() + 0x48, 1);
        return;
    }
    if typed_call!(
        crate::ai_queries::FAMILY,
        0x008a_6650,
        crate::ai_queries::queries::is_fleeing(e, crate::word_as(actor), 0u8)
    ) {
        return;
    }
    typed_call!(
        crate::ai::FAMILY,
        0x0088_1680,
        crate::ai::actor_core_packages::end_interrupt_package(e, crate::word_as(actor), false)
    );
    let minus_one = x87_quiet_bits(e.global::<u32>(MINUS_ONE));
    e.vcall(
        actor,
        0x410,
        &args![caster, 1u32, 1u32, 1u32, 0u32, 0u32, minus_one, minus_one],
    );
    e.mem.set_u8(this.addr() + 0x48, 1);
}

// Typed from 0080cb60
pub fn demoralize_effect_finish(e: &mut Engine, this: Ptr) {
    if e.mem.u8(this.addr() + 0x48) == 0 {
        return;
    }
    let (actor, caster) = actor_and_caster(e, this.addr());
    if actor == 0 {
        return;
    }
    if (typed_call!(
        crate::ai_queries::FAMILY,
        0x0049_3bb0,
        crate::ai_queries::queries::byte_at_104(e, crate::word_as(actor))
    ) != 0)
    {
        e.vcall(actor, 0x434, &args![caster]);
        if caster != 0 && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) != 0 {
            let object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
            e.vcall(
                object,
                0x33c,
                &args![
                    actor, caster, 1u32, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 1u32, 0u32
                ],
            );
        }
    } else if typed_call!(
        crate::ai_queries::FAMILY,
        0x008a_6650,
        crate::ai_queries::queries::is_fleeing(e, crate::word_as(actor), 0u8)
    ) {
        typed_call!(
            crate::ai::FAMILY,
            0x008a_6730,
            crate::ai::actor_packages::remove_flee_target(
                e,
                crate::word_as(actor),
                crate::word_as(caster)
            )
        );
    }
}

/// This unit's native functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0080_c8d0, demoralize_effect_copy(Ptr) -> u32),
        entry!(0x0080_c980, demoralize_effect_check_target(Ptr, u32) -> bool),
        entry!(0x0080_ca50, demoralize_effect_start(Ptr)),
        entry!(0x0080_cb60, demoralize_effect_finish(Ptr)),
    ]
}
