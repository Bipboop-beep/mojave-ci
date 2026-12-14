//! `FrenzyEffect` (the Xbox PDB unit `fallout/magic/frenzyeffect`, translated in
//! `frenzyeffect.rs`), native: the effect that turns its target against everyone, with its
//! constructor and create, copy, target check, start, finish, save size, save and load.
//!
//! **Native.** Calls into this family go through `typed_call!`; the `ValueModifierEffect` base
//! methods, the caster and target lookups, the actor list and the actor's vtable slots stay by
//! address.
//!
//! **Floats.** The magnitude is stored as a float through `x87_store32`.

use super::active_effect::{load_bytes, save_bytes};
use super::calm_effect::target_actor;
use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_store32;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `FrenzyEffect`'s vtable (stored by its constructor).
const FRENZY_EFFECT_VTABLE: u32 = 0x0107_a16c;
/// The byte at +0x4c: set by `Start` when the target turned on the caster.
const STARTED: u32 = 0x4c;
/// `__RTDynamicCast` (`00ec43fb`, cdecl: object, vfDelta, source type, target type, isReference).
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// `MagicTarget`'s RTTI type descriptor (`.?AVMagicTarget@@`).
const MAGIC_TARGET_TYPE: u32 = 0x011a_0ef8;
/// `Character`'s RTTI type descriptor (`.?AVCharacter@@`).
const CHARACTER_TYPE: u32 = 0x011a_0f14;
/// `MagicFormulas::CheckTargetLevelMagnitude` (`006494d0`, cdecl: level, magnitude).
const CHECK_TARGET_LEVEL_MAGNITUDE: u32 = 0x0064_94d0;
/// `ValueModifierEffect::Start` (`0082c000`).
const VALUE_MODIFIER_EFFECT_START: u32 = 0x0082_c000;
/// `ValueModifierEffect::Finish` (`0082c810`).
const VALUE_MODIFIER_EFFECT_FINISH: u32 = 0x0082_c810;
/// `ValueModifierEffect::GetSaveSize` (`00802d90`, thiscall: one word; returns `AX`).
const VALUE_MODIFIER_EFFECT_GET_SAVE_SIZE: u32 = 0x0080_2d90;
/// `BaseProcess::GetActorPackageThatIsRunning` (map name, `00717e50`, thiscall on the
/// process lists, no stack words; the body here gives a list of actors).
const ACTOR_LIST: u32 = 0x0071_7e50;
/// The `ProcessLists` object (`011e0e80`).
const PROCESS_LISTS: u32 = 0x011e_0e80;

// Typed from 0080dbb0
/// Unnamed (`frenzyeffect`; thiscall, three words): the `FrenzyEffect` constructor: the
/// `ValueModifierEffect` part (`0082ba60` with the three words), its vtable and the byte at
/// +0x4c clear; returns `this`.
pub fn fn_0080dbb0(e: &mut Engine, this: Ptr, caster: u32, spell: u32, item: u32) -> u32 {
    typed_call!(
        crate::magic::FAMILY,
        0x0082_ba60,
        crate::magic::value_modifier_effect::value_modifier_effect_construct(
            e,
            crate::word_as(this),
            crate::word_as(caster),
            crate::word_as(spell),
            crate::word_as(item)
        )
    );
    e.mem.set_u32(this.addr(), FRENZY_EFFECT_VTABLE);
    e.mem.set_u8(this.addr() + STARTED, 0);
    this.addr()
}

// Typed from 0080dbf0
pub fn frenzy_effect_copy(e: &mut Engine, this: Ptr) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x50u32)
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
            FAMILY,
            0x0080_dbb0,
            fn_0080dbb0(e, Ptr::new(block), caster, spell, item)
        )
    };
    let started = e.mem.u8(base + STARTED);
    e.mem.set_u8(copy.wrapping_add(STARTED), started);
    e.vcall(base, 0x44, &args![copy]);
    copy
}

// Typed from 0080dca0
pub fn frenzy_effect_check_target(e: &mut Engine, this: Ptr, target: u32) -> bool {
    let character = e
        .call(
            RT_DYNAMIC_CAST,
            &args![target, 0u32, MAGIC_TARGET_TYPE, CHARACTER_TYPE, 0u32],
        )
        .u32();
    if character == 0
        || e.vcall(character, 0x22c, &args![0u32]).bool()
        || e.vcall(character, 0x2e8, &[]).bool()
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
            crate::ai::actor_core_values::base_calculated_level(e, crate::word_as(character))
        ))
        .u16(),
    );
    engine_core::typed_call!(crate::magic::FAMILY, 0x006494d0, crate::magic::effect_updates::magic_formulas_check_target_level_magnitude(e, crate::word_as(level), crate::word_as(magnitude)); registers level, magnitude)
        .bool()
}

// Typed from 0080dd30
pub fn frenzy_effect_start(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(crate::magic::FAMILY, 0x0082c000, crate::magic::effect_updates::value_modifier_effect_start(e, crate::word_as(this)); registers this);
    let actor = target_actor(e, this.addr());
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
    if actor != 0
        && caster != 0
        && (typed_call!(
            crate::ai_queries::FAMILY,
            0x0049_3bb0,
            crate::ai_queries::queries::byte_at_104(e, crate::word_as(actor))
        ) != 0)
    {
        e.mem.set_u8(this.addr() + STARTED, 1);
    }
}

// Typed from 0080ddd0
pub fn frenzy_effect_finish(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(crate::magic::FAMILY, 0x0082c810, crate::magic::effect_updates::value_modifier_effect_finish(e, crate::word_as(this)); registers this);
    if e.mem.u8(this.addr() + STARTED) != 0 {
        return;
    }
    let actor = target_actor(e, this.addr());
    if actor == 0
        || !(typed_call!(
            crate::ai_queries::FAMILY,
            0x0049_3bb0,
            crate::ai_queries::queries::byte_at_104(e, crate::word_as(actor))
        ) != 0)
    {
        return;
    }
    e.vcall(actor, 0x434, &args![0u32]);
    let list = e.call(ACTOR_LIST, &args![PROCESS_LISTS]).u32();
    let mut index = 0u32;
    while index
        < typed_call!(
            crate::process::FAMILY,
            0x005b_e5c0,
            crate::process::array::level_tail(e, crate::word_as(list), 0u32)
        )
    {
        let other = typed_call!(
            crate::dispatch::FAMILY,
            0x0096_8670,
            crate::dispatch::refs::array_item(e, crate::word_as(list), crate::word_as(index))
        );
        if other != actor {
            let other = if other != 0 && e.vcall(other, 0x100, &[]).bool() {
                other
            } else {
                0
            };
            if other != 0 {
                typed_call!(
                    crate::ai::FAMILY,
                    0x008a_6730,
                    crate::ai::actor_packages::remove_flee_target(
                        e,
                        crate::word_as(other),
                        crate::word_as(actor)
                    )
                );
                if (typed_call!(
                    crate::ai_queries::FAMILY,
                    0x0049_3bb0,
                    crate::ai_queries::queries::byte_at_104(e, crate::word_as(other))
                ) != 0)
                {
                    e.vcall(other, 0x434, &args![actor]);
                }
            }
        }
        index += 1;
    }
}

// Typed from 0080df10
/// Unnamed (`frenzyeffect`; cdecl, three words): a new 0x50-byte `FrenzyEffect`
/// (`fn_0080dbb0` with the three words; null when the allocation fails).
pub fn fn_0080df10(e: &mut Engine, caster: u32, spell: u32, item: u32) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x50u32)
    )
    .addr();
    if block == 0 {
        0
    } else {
        typed_call!(
            FAMILY,
            0x0080_dbb0,
            fn_0080dbb0(e, Ptr::new(block), caster, spell, item)
        )
    }
}

// Typed from 0080df90
/// Unnamed (`frenzyeffect`; the `FrenzyEffect` save size): `ValueModifierEffect::GetSaveSize`
/// plus the byte at +0x4c. Returns `AX`.
pub fn fn_0080df90(e: &mut Engine, this: Ptr, argument: u32) -> u16 {
    let mut size = 0u16;
    let base = e
        .call(VALUE_MODIFIER_EFFECT_GET_SAVE_SIZE, &args![this, argument])
        .u16();
    size = size.wrapping_add(base);
    size.wrapping_add(1)
}

// Typed from 0080dfd0
pub fn frenzy_effect_save_game(e: &mut Engine, this: Ptr, argument: u32) {
    typed_call!(
        crate::magic::FAMILY,
        0x0080_2db0,
        crate::magic::absorb_effect::value_modifier_effect_save_game(
            e,
            crate::word_as(this),
            crate::word_as(argument)
        )
    );
    save_bytes(e, this.addr() + STARTED, 1);
}

// Typed from 0080e000
pub fn frenzy_effect_load_game(e: &mut Engine, this: Ptr, argument: u32) {
    typed_call!(
        crate::magic::FAMILY,
        0x0080_2dd0,
        crate::magic::absorb_effect::value_modifier_effect_load_game(
            e,
            crate::word_as(this),
            crate::word_as(argument)
        )
    );
    load_bytes(e, this.addr() + STARTED, 1);
}

/// This unit's native functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0080_dbb0, fn_0080dbb0(Ptr, u32, u32, u32) -> u32),
        entry!(0x0080_dbf0, frenzy_effect_copy(Ptr) -> u32),
        entry!(0x0080_dca0, frenzy_effect_check_target(Ptr, u32) -> bool),
        entry!(0x0080_dd30, frenzy_effect_start(Ptr)),
        entry!(0x0080_ddd0, frenzy_effect_finish(Ptr)),
        entry!(0x0080_df10, fn_0080df10(u32, u32, u32) -> u32),
        entry!(0x0080_df90, fn_0080df90(Ptr, u32) -> u16),
        entry!(0x0080_dfd0, frenzy_effect_save_game(Ptr, u32)),
        entry!(0x0080_e000, frenzy_effect_load_game(Ptr, u32)),
    ]
}
