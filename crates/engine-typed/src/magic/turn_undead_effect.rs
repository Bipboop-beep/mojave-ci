//! `TurnUndeadEffect` (the Xbox PDB unit `turnundeadeffect`, translated in
//! `turnundeadeffect.rs`): the constructor and factory, `Copy`, `CheckTarget`, `Start` and
//! `Finish`, `CheckDeletedCaster`, and the save and load of `bTurned`.
//!
//! **Native.** The `ActiveEffect` base's constructor and the target and caster getters are calls
//! by address (the effect and caster getters are the leaf family's); the target actor's virtual
//! slots stay virtual calls. The magnitude is an x87 value stored to 32 bits.

use super::FAMILY;
use engine_core::prelude::*;

/// `ActiveEffect::CheckDeletedCaster` (engine map), thiscall (effect, reference).
const ACTIVE_EFFECT_CHECK_DELETED_CASTER: u32 = 0x0080_6200;

/// `bTurned` (Xbox PDB): the byte at +0x48 of a `TurnUndeadEffect`.
const TURNED: u32 = 0x48;
/// `TurnUndeadEffect`'s vtable (`0107c53c`).
const TURN_UNDEAD_EFFECT_VTABLE: u32 = 0x0107_c53c;
/// `ActiveEffect`'s virtual slot +0x44 (`CopyData`, Xbox PDB order).
const SLOT_COPY_DATA: u32 = 0x44;
/// The effect's target (`0059bb30`, thiscall; folded code: the word at +0x24).
const EFFECT_TARGET: u32 = 0x0059_bb30;
/// `__RTDynamicCast` (CRT), cdecl, and the type descriptors of `MagicTarget` and `Creature`.
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const TYPE_MAGIC_TARGET: u32 = 0x011a_0ef8;
const TYPE_CREATURE: u32 = 0x011a_106c;
/// The target actor's virtual slots: +0x22c (with 0), +0x2e8, +0x428 (a word) and +0x434 (with
/// the caster).
const SLOT_ACTOR_22C: u32 = 0x22c;
const SLOT_ACTOR_2E8: u32 = 0x2e8;
const SLOT_ACTOR_428: u32 = 0x428;
const SLOT_ACTOR_434: u32 = 0x434;
/// The word's virtual slot +0x33c, called by `Finish`.
const SLOT_33C: u32 = 0x33c;
/// The save/load singleton (pointer global) and its block write (`008579b0`) and read
/// (`008579e0`), thiscall (address, size), `RET 8`.
const SAVE_LOAD_GAME: u32 = 0x011d_e45c;

/// The target and caster actors of an effect, each 0 when the effect has none (`0059bb30`/
/// `00822b40` and `0045cd60`/`00815410`, the getters called twice as the exe does).
fn target_and_caster(e: &mut Engine, this: Ptr) -> (u32, u32) {
    let target = if e.call(EFFECT_TARGET, &args![this]).u32() != 0 {
        let target = e.call(EFFECT_TARGET, &args![this]).u32();
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0082_2b40,
            crate::magic::magic_target::target_as_actor(e, crate::word_as(target))
        )
    } else {
        0
    };
    let caster = if typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, this)) != 0 {
        let caster = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, this));
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0081_5410,
            crate::magic::magic_caster::magic_caster_get_caster_as_actor(e, crate::word_as(caster))
        )
        .addr()
    } else {
        0
    };
    (target, caster)
}

// Typed from 0080ba50
pub fn turn_undead_check_deleted(e: &mut Engine, this: Ptr, reference: u32) -> bool {
    let deleted = e
        .call(ACTIVE_EFFECT_CHECK_DELETED_CASTER, &args![this, reference])
        .u8();
    if deleted != 0 {
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0080_4210,
            crate::magic::active_effect::active_effect_dispel(e, crate::word_as(this), true)
        );
    }
    deleted != 0
}

// Typed from 0082b370
pub fn turn_undead_construct(
    e: &mut Engine,
    this: Ptr,
    caster: u32,
    spell: u32,
    effect: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0080_3d30,
        crate::magic::active_effect_lifetime::construct(
            e,
            crate::word_as(this),
            crate::word_as(caster),
            crate::word_as(spell),
            crate::word_as(effect)
        )
    );
    e.mem.set_u32(this.addr(), TURN_UNDEAD_EFFECT_VTABLE);
    e.mem.set_u8(this.addr() + TURNED, 0);
    this
}

// Typed from 0082b6d0
pub fn turn_undead_make(e: &mut Engine, caster: u32, spell: u32, effect: u32) -> u32 {
    let memory = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x4cu32)
    )
    .addr();
    if memory == 0 {
        return 0;
    }
    typed_call!(
        FAMILY,
        0x0082_b370,
        turn_undead_construct(e, Ptr::new(memory), caster, spell, effect)
    )
    .addr()
}

// Typed from 0082b3b0
pub fn turn_undead_copy(e: &mut Engine, this: Ptr) -> u32 {
    let memory = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x4cu32)
    )
    .addr();
    let turn_undead_copy = if memory == 0 {
        0
    } else {
        let caster = e.mem.u32(this.addr() + 0x28);
        let spell = e.mem.u32(this.addr() + 8);
        let effect = e.mem.u32(this.addr() + 0xc);
        typed_call!(
            FAMILY,
            0x0082_b370,
            turn_undead_construct(e, Ptr::new(memory), caster, spell, effect)
        )
        .addr()
    };
    let turned = e.mem.u8(this.addr() + TURNED);
    e.mem.set_u8(turn_undead_copy.wrapping_add(TURNED), turned);
    e.vcall(this.addr(), SLOT_COPY_DATA, &args![turn_undead_copy]);
    turn_undead_copy
}

// Typed from 0082b460
pub fn turn_undead_check_target(e: &mut Engine, this: Ptr, target: u32) -> bool {
    let actor = if target != 0 {
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0082_2b40,
            crate::magic::magic_target::target_as_actor(e, crate::word_as(target))
        )
    } else {
        0
    };
    if actor == 0 {
        return false;
    }
    if e.vcall(actor, SLOT_ACTOR_22C, &args![0u32]).bool() {
        return false;
    }
    if e.vcall(actor, SLOT_ACTOR_2E8, &args![]).bool() {
        return false;
    }
    let magnitude = x87_store32(f64::from(engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0049_5460,
        crate::animation::transform::scale_of(e, crate::word_as(this))
    )));
    let level = u32::from(
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0087_f9f0,
            crate::ai::actor_core_values::base_calculated_level(e, crate::word_as(actor))
        ))
        .u16(),
    );
    if !engine_core::typed_call!(
        FAMILY,
        0x0064_94d0,
        super::effect_updates::magic_formulas_check_target_level_magnitude(
            e, crate::word_as(level), crate::word_as(magnitude)
        ); registers level, magnitude
    )
    .bool()
    {
        return false;
    }
    let creature = e
        .call(
            RT_DYNAMIC_CAST,
            &args![target, 0u32, TYPE_MAGIC_TARGET, TYPE_CREATURE, 0u32],
        )
        .u32();
    if creature != 0 {
        return false;
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0060_8d80,
        crate::forms::methods::tesnpc_test_limit(e, crate::word_as(actor))
    )
}

// Typed from 0082b530
pub fn turn_undead_start(e: &mut Engine, this: Ptr) {
    let (target, caster) = target_and_caster(e, this);
    if target == 0 || caster == 0 {
        return;
    }
    if e.vcall(target, SLOT_ACTOR_428, &args![]).u32() == 0 {
        return;
    }
    let word = e.vcall(target, SLOT_ACTOR_428, &args![]).u32();
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008d_0600,
        crate::ai::process_lists::print_lists(
            e,
            crate::word_as(word),
            crate::word_as(caster),
            0u32
        )
    );
    e.mem.set_u8(this.addr() + TURNED, 1);
}

// Typed from 0082b5e0
pub fn turn_undead_finish(e: &mut Engine, this: Ptr) {
    if e.mem.u8(this.addr() + TURNED) == 0 {
        return;
    }
    let (target, caster) = target_and_caster(e, this);
    if target == 0
        || !(engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x0049_3bb0,
            crate::ai_queries::queries::byte_at_104(e, crate::word_as(target))
        ) != 0)
    {
        return;
    }
    e.vcall(target, SLOT_ACTOR_434, &args![caster]);
    if caster == 0 || typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, target)) == 0 {
        return;
    }
    let word = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, target));
    e.vcall(
        word,
        SLOT_33C,
        &args![target, caster, 1u32, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 1u32, 0u32],
    );
}

// Typed from 0082b750
pub fn turn_undead_save_game(e: &mut Engine, this: Ptr, word: u32) {
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0080_50d0,
        crate::magic::active_effect::active_effect_save_game(
            e,
            crate::word_as(this),
            crate::word_as(word)
        )
    );
    let game = e.mem.u32(SAVE_LOAD_GAME);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0085_79b0,
        crate::forms::operations::tessaveloadgame_invoke_memcpy(
            e,
            crate::word_as(game),
            crate::word_as(this.addr() + TURNED),
            1u32
        )
    );
}

// Typed from 0082b780
pub fn turn_undead_load_game(e: &mut Engine, this: Ptr, word: u32) {
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0080_5330,
        crate::magic::active_effect::active_effect_load_game(
            e,
            crate::word_as(this),
            crate::word_as(word)
        )
    );
    let game = e.mem.u32(SAVE_LOAD_GAME);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0085_79e0,
        crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
            e,
            crate::word_as(game),
            crate::word_as(this.addr() + TURNED),
            1u32
        )
    );
}

/// This module's functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0080_ba50, turn_undead_check_deleted(Ptr, u32) -> bool),
        entry!(0x0082_b370, turn_undead_construct(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x0082_b3b0, turn_undead_copy(Ptr) -> u32),
        entry!(0x0082_b460, turn_undead_check_target(Ptr, u32) -> bool),
        entry!(0x0082_b530, turn_undead_start(Ptr)),
        entry!(0x0082_b5e0, turn_undead_finish(Ptr)),
        entry!(0x0082_b6d0, turn_undead_make(u32, u32, u32) -> u32),
        entry!(0x0082_b750, turn_undead_save_game(Ptr, u32)),
        entry!(0x0082_b780, turn_undead_load_game(Ptr, u32)),
    ]
}
