//! `ShieldEffect` (the Xbox PDB unit `shieldeffect`, translated in `shieldeffect.rs`): the
//! constructor, `Copy`, `CopyData`, the factory, `Start`, `Update`, `Finish`,
//! `ModifyAdditionalActorValue`, and the save size, save and load of `eAdditionalActorValue`.
//!
//! **Native.** The base `ValueModifierEffect` constructor (`0082ba60`) is this family's
//! ([`super::value_modifier_effect`]); the base's other methods, the effect item's getters and
//! the actor's vtable slots are calls by address. The x87 steps are the engine's helpers.

use super::value_modifier_effect;
use super::FAMILY;
use engine_core::prelude::*;

/// `ShieldEffect`'s vtable (`0107c1fc`, RTTI `.?AVShieldEffect@@`).
const SHIELD_EFFECT_VTABLE: u32 = 0x0107_c1fc;
/// `eAdditionalActorValue` (Xbox PDB) +0x4C.
const ADDITIONAL_ACTOR_VALUE: u32 = 0x4c;
/// `ActiveEffect` fields (Xbox PDB).
const SPELL: u32 = 0x8;
const EFFECT: u32 = 0xc;
const MAGNITUDE: u32 = 0x1c;
const DURATION: u32 = 0x20;
const CASTER: u32 = 0x28;
const SPELL_TYPE: u32 = 0x2c;

/// `ValueModifierEffect::Start`, `::Update` (one float), `::Finish` (engine map, `0082c000`,
/// `0082c660`, `0082c810`; thiscall).
const VALUE_MODIFIER_EFFECT_START: u32 = 0x0082_c000;
const VALUE_MODIFIER_EFFECT_UPDATE: u32 = 0x0082_c660;
const VALUE_MODIFIER_EFFECT_FINISH: u32 = 0x0082_c810;
/// `ValueModifierEffect::GetSaveSize`, `::SaveGame`, `::LoadGame` (engine map, `00802d90`,
/// `00802db0`, `00802dd0`; thiscall, one word each).
const VALUE_MODIFIER_EFFECT_GET_SAVE_SIZE: u32 = 0x0080_2d90;
/// `__RTDynamicCast` (engine map, `00ec43fb`; cdecl, five words) and the type descriptors of
/// `ActiveEffect` and `ShieldEffect`.
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
const ACTIVE_EFFECT_TYPE: u32 = 0x011a_0d1c;
const SHIELD_EFFECT_TYPE: u32 = 0x011a_14b0;
/// `0059bb30` (thiscall): the effect's `pTarget` (+0x24).
const ACTIVE_EFFECT_TARGET: u32 = 0x0059_bb30;
/// The `double` the duration is compared with (`01012060`).
const COMPARED_DOUBLE: u32 = 0x0101_2060;
/// The actor value index that `008282e0` leaves alone (0x4D).
const SKIPPED_ACTOR_VALUE: u32 = 0x4d;
/// The spell type `008282e0` and `008281b0` treat apart (4).
const SPELL_TYPE_4: u32 = 4;
/// The actor's vtable slots +0x3B4 (two words), +0x39C and +0x3AC (three words).
const ACTOR_SLOT_3B4: u32 = 0x3b4;
const ACTOR_SLOT_39C: u32 = 0x39c;
const ACTOR_SLOT_3AC: u32 = 0x3ac;
/// The `ActiveEffect` vtable slot `Copy` hands the shield_copy to (`CopyData`, +0x44).
const SLOT_COPY_DATA: u32 = 0x44;
/// The save game object (`011de45c`), its version byte (`008df040`, +0x80) and its raw write
/// (`008579b0`) and read (`008579e0`) (thiscall, two words: address, size).
const SAVE_GAME: u32 = 0x011d_e45c;
/// The save version from which `eAdditionalActorValue` is saved.
const VERSION_ADDITIONAL_VALUE: i32 = 0x6e;

/// The save game object's version byte, as the exe compares it (`MOVZX`, signed `CMP`).
fn save_version(e: &mut Engine) -> i32 {
    let shield_save_game: u32 = e.global(SAVE_GAME);
    i32::from(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008d_f040,
        crate::ai::fields::highprocess_read_u8_at_80(e, crate::word_as(shield_save_game))
    ))
}

/// Whether the effect's `EffectSetting` has flag 2 (`00825c00`, `00403e60`).
fn setting_flag_2(e: &mut Engine, this: Ptr) -> bool {
    let item = e.mem.u32(this.addr() + EFFECT);
    let setting = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(item))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_3e60,
        crate::dispatch::forward::effectitem_forward(e, crate::word_as(setting), 2u32)
    )
}

/// The effect's target as an actor (`0059bb30`, then `00822b40` when there is a target), or 0.
pub(super) fn target_actor(e: &mut Engine, this: Ptr) -> u32 {
    if e.call(ACTIVE_EFFECT_TARGET, &args![this]).u32() == 0 {
        return 0;
    }
    let target = e.call(ACTIVE_EFFECT_TARGET, &args![this]).u32();
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0082_2b40,
        crate::magic::magic_target::target_as_actor(e, crate::word_as(target))
    )
}

// Typed from 00827f20
pub fn shield_construct(e: &mut Engine, this: Ptr, caster: u32, spell: u32, effect: u32) -> Ptr {
    typed_call!(
        FAMILY,
        0x0082_ba60,
        value_modifier_effect::value_modifier_effect_construct(e, this, caster, spell, effect)
    );
    e.mem.set_u32(this.addr(), SHIELD_EFFECT_VTABLE);
    let value = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_3ea0,
        crate::magic::operations::effectitem_query_i_actor_value(e, crate::word_as(effect))
    ))
    .u32();
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0067_3400,
        crate::ai::fields::low_process_set_second_generic_location(
            e,
            crate::word_as(this),
            crate::word_as(value)
        )
    );
    this
}

// Typed from 008280a0
pub fn shield_make(e: &mut Engine, caster: u32, spell: u32, effect: u32) -> u32 {
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x50u32)
    )
    .addr();
    if block == 0 {
        return 0;
    }
    typed_call!(
        FAMILY,
        0x0082_7f20,
        shield_construct(e, Ptr::new(block), caster, spell, effect)
    )
    .addr()
}

// Typed from 00827fa0
/// `ShieldEffect::Copy` (Xbox PDB): allocates a `ShieldEffect` (0x50 bytes), constructs it with
/// this effect's `pCaster`, `pSpell` and `pEffect` (0 when the allocation failed), lets this
/// effect shield_copy its data into it (vtable +0x44 with the shield_copy) and returns the shield_copy.
pub fn shield_copy(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x50u32)
    )
    .addr();
    let shield_copy = if block == 0 {
        0
    } else {
        let caster = e.mem.u32(base + CASTER);
        let spell = e.mem.u32(base + SPELL);
        let effect = e.mem.u32(base + EFFECT);
        typed_call!(
            FAMILY,
            0x0082_7f20,
            shield_construct(e, Ptr::new(block), caster, spell, effect)
        )
        .addr()
    };
    e.vcall(base, SLOT_COPY_DATA, &args![shield_copy]);
    shield_copy
}

// Typed from 00828050
pub fn shield_copy_data(e: &mut Engine, this: Ptr, target: u32) {
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0082_bbe0,
        crate::magic::operations::value_modifier_effect_copy_data(
            e,
            crate::word_as(this),
            crate::word_as(target)
        )
    );
    let cast = e
        .call(
            DYNAMIC_CAST,
            &args![target, 0u32, ACTIVE_EFFECT_TYPE, SHIELD_EFFECT_TYPE, 0u32],
        )
        .u32();
    if cast != 0 {
        let value = e.mem.u32(this.addr() + ADDITIONAL_ACTOR_VALUE);
        e.mem.set_u32(cast + ADDITIONAL_ACTOR_VALUE, value);
    }
}

// Typed from 00828120
/// `ShieldEffect::Start` (Xbox PDB): the `ValueModifierEffect` shield_start (`0082c000`); then, when
/// the effect setting has flag 2 or `fDuration` equals the `double` at `01012060` (`FCOMP`,
/// `TEST AH,0x44`, `JP`: equal and ordered), adds `fMagnitude` to the target actor's additional
/// value (`008282e0`).
pub fn shield_start(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    engine_core::typed_call!(crate::magic::FAMILY, 0x0082c000, crate::magic::effect_updates::value_modifier_effect_start(e, crate::word_as(this)); registers this);
    if !setting_flag_2(e, this) {
        let duration = x87_load32(e.mem.u32(base + DURATION));
        let compared: f64 = e.global(COMPARED_DOUBLE);
        if duration != compared {
            return;
        }
    }
    let actor = target_actor(e, this);
    let magnitude = x87_quiet(e.mem.f32(base + MAGNITUDE));
    typed_call!(
        FAMILY,
        0x0082_82e0,
        shield_modify_additional_actor_value(e, this, actor, magnitude)
    );
}

// Typed from 008281b0
/// `ShieldEffect::Update` (Xbox PDB; `thiscall`, `RET 4`): the `ValueModifierEffect` shield_update with
/// the seconds (`0082c660`); then, unless the effect setting has flag 2, when `fDuration` is
/// greater than the `double` at `01012060` (ordered) or the spell type is 4, adds
/// `fMagnitude * seconds` (x87, rounded to `float`) to the target actor's additional value
/// (`008282e0`).
pub fn shield_update(e: &mut Engine, this: Ptr, seconds: f32) {
    let base = this.addr();
    engine_core::typed_call!(crate::magic::FAMILY, 0x0082c660, crate::magic::effect_updates::value_modifier_effect_update(e, crate::word_as(this), crate::word_as(x87_quiet(seconds))); registers this, x87_quiet(seconds));
    if setting_flag_2(e, this) {
        return;
    }
    let actor = target_actor(e, this);
    let duration = x87_load32(e.mem.u32(base + DURATION));
    let compared: f64 = e.global(COMPARED_DOUBLE);
    // TEST AH,0x41; JZ: straight on when greater (ordered).
    let greater = duration > compared;
    if !greater && e.mem.u32(base + SPELL_TYPE) != SPELL_TYPE_4 {
        return;
    }
    let amount = x87_mul(
        x87_load32(e.mem.u32(base + MAGNITUDE)),
        x87_m32(seconds.to_bits()),
    );
    let amount = f32::from_bits(x87_store32(amount));
    typed_call!(
        FAMILY,
        0x0082_82e0,
        shield_modify_additional_actor_value(e, this, actor, x87_quiet(amount))
    );
}

// Typed from 00828260
/// `ShieldEffect::Finish` (Xbox PDB): the `ValueModifierEffect` shield_finish (`0082c810`); then, when
/// the effect setting has flag 2, takes `fMagnitude` back off the target actor's additional
/// value (`008282e0` with `-fMagnitude`, `FCHS`).
pub fn shield_finish(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    engine_core::typed_call!(crate::magic::FAMILY, 0x0082c810, crate::magic::effect_updates::value_modifier_effect_finish(e, crate::word_as(this)); registers this);
    if !setting_flag_2(e, this) {
        return;
    }
    let actor = target_actor(e, this);
    let magnitude = x87_quiet(e.mem.f32(base + MAGNITUDE));
    typed_call!(
        FAMILY,
        0x0082_82e0,
        shield_modify_additional_actor_value(e, this, actor, -magnitude)
    );
}

// Typed from 008282e0
pub fn shield_modify_additional_actor_value(e: &mut Engine, this: Ptr, actor: u32, amount: f32) {
    let base = this.addr();
    if actor == 0
        || engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0068_a810,
            crate::magic::fields::bstempeffectparticle_read_u32_at_4c(e, crate::word_as(this))
        ) == SKIPPED_ACTOR_VALUE
    {
        return;
    }
    let amount = x87_quiet(amount);
    if e.mem.u32(base + SPELL_TYPE) == SPELL_TYPE_4 {
        let index = engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0068_a810,
            crate::magic::fields::bstempeffectparticle_read_u32_at_4c(e, crate::word_as(this))
        );
        e.vcall(actor, ACTOR_SLOT_3B4, &args![index, amount]);
        return;
    }
    let slot = if setting_flag_2(e, this) {
        ACTOR_SLOT_39C
    } else {
        ACTOR_SLOT_3AC
    };
    let index = engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0068_a810,
        crate::magic::fields::bstempeffectparticle_read_u32_at_4c(e, crate::word_as(this))
    );
    e.vcall(actor, slot, &args![index, amount, 0u32]);
}

// Typed from 008283a0
pub fn shield_get_save_size(e: &mut Engine, this: Ptr, argument: u32) -> u16 {
    let mut size = e
        .call(VALUE_MODIFIER_EFFECT_GET_SAVE_SIZE, &args![this, argument])
        .u16();
    if save_version(e) >= VERSION_ADDITIONAL_VALUE {
        size = size.wrapping_add(4);
    }
    size
}

// Typed from 008283f0
pub fn shield_save_game(e: &mut Engine, this: Ptr, argument: u32) {
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0080_2db0,
        crate::magic::absorb_effect::value_modifier_effect_save_game(
            e,
            crate::word_as(this),
            crate::word_as(argument)
        )
    );
    if save_version(e) >= VERSION_ADDITIONAL_VALUE {
        let shield_save_game: u32 = e.global(SAVE_GAME);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0085_79b0,
            crate::forms::operations::tessaveloadgame_invoke_memcpy(
                e,
                crate::word_as(shield_save_game),
                crate::word_as(this.addr() + ADDITIONAL_ACTOR_VALUE),
                4u32
            )
        );
    }
}

// Typed from 00828430
pub fn shield_load_game(e: &mut Engine, this: Ptr, argument: u32) {
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0080_2dd0,
        crate::magic::absorb_effect::value_modifier_effect_load_game(
            e,
            crate::word_as(this),
            crate::word_as(argument)
        )
    );
    if save_version(e) >= VERSION_ADDITIONAL_VALUE {
        let shield_save_game: u32 = e.global(SAVE_GAME);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0085_79e0,
            crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
                e,
                crate::word_as(shield_save_game),
                crate::word_as(this.addr() + ADDITIONAL_ACTOR_VALUE),
                4u32
            )
        );
    }
}

/// This module's functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0082_7f20, shield_construct(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x0082_7fa0, shield_copy(Ptr) -> u32),
        entry!(0x0082_8050, shield_copy_data(Ptr, u32)),
        entry!(0x0082_80a0, shield_make(u32, u32, u32) -> u32),
        entry!(0x0082_8120, shield_start(Ptr)),
        entry!(0x0082_81b0, shield_update(Ptr, f32)),
        entry!(0x0082_8260, shield_finish(Ptr)),
        entry!(
            0x0082_82e0,
            shield_modify_additional_actor_value(Ptr, u32, f32)
        ),
        entry!(0x0082_83a0, shield_get_save_size(Ptr, u32) -> u16),
        entry!(0x0082_83f0, shield_save_game(Ptr, u32)),
        entry!(0x0082_8430, shield_load_game(Ptr, u32)),
    ]
}
