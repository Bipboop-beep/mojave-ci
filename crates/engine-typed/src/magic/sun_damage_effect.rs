//! `SunDamageEffect` (the Xbox PDB unit `sundamageeffect`, translated in `sundamageeffect.rs`):
//! the constructor and factory, `Copy`, `Update`, the shader hit effect's on and off,
//! `IsCausingDamage`, the sun sun_damage formula's inputs, and the save and load.
//!
//! **Native.** The `ActiveEffect` base's accessors, the reference's cell and flags, the hit
//! effect's constructor and the process lists are calls by address; the leaf family's one-word
//! getters are typed calls. The x87 steps are the engine's helpers, at the running thread's
//! precision, each float stored where the exe stores one.

use super::FAMILY;
use engine_core::prelude::*;

/// `SunDamageEffect`'s vtable (`0107c3ec`).
const SUN_DAMAGE_EFFECT_VTABLE: u32 = 0x0107_c3ec;
/// `ActiveEffect` fields (Xbox PDB).
const SPELL: u32 = 0x8;
const EFFECT: u32 = 0xc;
const CASTER: u32 = 0x28;
const HIT_EFFECTS: u32 = 0x40;
/// `fGlowEffect`, `bHitEffectApplied`, `bDoNotTakeDamageNextUpdate` (Xbox PDB).
const GLOW_EFFECT: u32 = 0x48;
const HIT_EFFECT_APPLIED: u32 = 0x4c;
const SKIP_NEXT_DAMAGE: u32 = 0x4d;

/// The `ActiveEffect` vtable slot `Copy` hands the sun_copy to (`CopyData`, +0x44).
const SLOT_COPY_DATA: u32 = 0x44;
/// The magic target's vtable slot +4 (no stack words): its reference.
const TARGET_SLOT_REFERENCE: u32 = 0x4;
/// The player (`PlayerCharacter*` global at `011dea3c`); its `MagicTarget` base is at +0x94.
const PLAYER: u32 = 0x011d_ea3c;
const PLAYER_MAGIC_TARGET: u32 = 0x94;
/// A `float` the effect keeps across calls (`011a14f8`): the countdown of the player's pain
/// reaction.
const PAIN_TIMER: u32 = 0x011a_14f8;
const PAIN_RESET_SETTING: u32 = 0x011d_1944;
const PAIN_RESTART_SETTING: u32 = 0x011d_18d8;
/// The `double`s the sun_damage and the countdown are compared with (`01016408`, `01012060`,
/// `010231b0`).
const DAMAGE_THRESHOLD: u32 = 0x0101_6408;
const COMPARED_DOUBLE: u32 = 0x0101_2060;
const RESTART_THRESHOLD: u32 = 0x0102_31b0;
/// The player's vtable slot +0x338 (three words: amount, 0.0, 0) the sun_damage goes to.
const PLAYER_SLOT_338: u32 = 0x338;
/// The object at `011dea10`, whose word at +0x68 the leaf family gets.
const TES: u32 = 0x011d_ea10;
/// `004ed230` (thiscall, three words): a float in `ST0`.
const WATER_VALUE: u32 = 0x004e_d230;
/// The reference's vtable slot +0x1F4 (no stack words): the address of its position.
const SLOT_POSITION: u32 = 0x1f4;

/// The `MagicShaderHitEffect` constructor (`0081f580`; thiscall, three words: reference,
/// shader, float) and the float it gets (`01012054`).
const SHADER_HIT_EFFECT_CONSTRUCTOR: u32 = 0x0081_f580;
const HIT_EFFECT_FLOAT: u32 = 0x0101_2054;
/// The hit effect's vtable slots +0xC4 (no stack words: whether it can be added) and +0 (one
/// word: the deleting destructor).
const SLOT_C4: u32 = 0xc4;
/// The process lists (`011e0e80`), `ProcessLists::AddTempEffect` (`00973fd0`, one word) and
/// `ProcessLists::FinishMagicShaderHitEffect` (`00974a50`, two words) (engine map).
const PROCESS_LISTS: u32 = 0x011e_0e80;
/// `ActiveEffect::GetSaveSize`, `::SaveGame`, `::LoadGame` (engine map, `00804f80`, `008050d0`,
/// `00805330`; thiscall, one word each).
const ACTIVE_EFFECT_GET_SAVE_SIZE: u32 = 0x0080_4f80;
/// The save game object (`011de45c`), its version byte (`008df040`, +0x80) and its raw write
/// (`008579b0`) and read (`008579e0`) (thiscall, two words: address, size).
const SAVE_GAME: u32 = 0x011d_e45c;
/// The save version from which `fGlowEffect` is saved.
const VERSION_GLOW: i32 = 0x71;

/// The save game object's version byte, as the exe compares it (`MOVZX`, signed `CMP`).
fn save_version(e: &mut Engine) -> i32 {
    let sun_save_game: u32 = e.global(SAVE_GAME);
    i32::from(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008d_f040,
        crate::ai::fields::highprocess_read_u8_at_80(e, crate::word_as(sun_save_game))
    ))
}

/// The target's reference: `pTarget`'s slot +4 (the caller has checked the target).
fn target_reference(e: &mut Engine, this: Ptr) -> u32 {
    let target = crate::forms::unplaced_a_005::read_word_24(e, this);
    e.vcall(target, TARGET_SLOT_REFERENCE, &args![]).u32()
}

/// The float both `sun_update` and [`sun_damage`] compute from the object `008d8520` answers (the same
/// instructions in each; x87, rounded to `float` at each `float` store): the `004ed230` value
/// (with 5, 1.0, 0.0) of its word at +0x10 (0.0 when null), and, when its word at +0x14 is not
/// null, that value times its float at +0xF4 plus the +0x14 word's `004ed230` value times
/// `1 - float at +0xF4` (the latter kept in a `double`).
fn blended_water_value(e: &mut Engine, object: u32) -> u32 {
    let mut value = if engine_core::typed_call!(
        crate::facegen::FAMILY,
        0x0044_edb0,
        crate::facegen::keyframe::word_at_10(e, crate::word_as(object))
    ) != 0
    {
        let word = engine_core::typed_call!(
            crate::facegen::FAMILY,
            0x0044_edb0,
            crate::facegen::keyframe::word_at_10(e, crate::word_as(object))
        );
        let result = e
            .call(WATER_VALUE, &args![word, 5u32, 1.0f32, 0.0f32])
            .f64();
        x87_store32(result)
    } else {
        x87_store32(0.0)
    };
    if engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(object))
    ) != 0
    {
        let weight = x87_store32(f64::from(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0064_47d0,
            crate::forms::fields::combatformulas_read_f32_at_f4(e, crate::word_as(object))
        )));
        value = x87_store32(x87_mul(x87_load32(value), x87_m32(weight)));
        // FLD weight; FLD1; FSUBRP: 1.0 - weight, stored as a `double`.
        let rest = x87_sub(1.0, x87_load32(weight));
        let word = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(object))
        );
        let other = e
            .call(WATER_VALUE, &args![word, 5u32, 1.0f32, 0.0f32])
            .f64();
        value = x87_store32(x87_add(x87_mul(other, rest), x87_m32(value)));
    }
    value
}

// Typed from 00829a70
/// The `SunDamageEffect` constructor (by the vtable `Copy` gives its copies; unnamed in the
/// engine map; `thiscall`, `RET 0xc`): the `ActiveEffect` constructor `00803d30` with the three
/// words, the vtable, `fGlowEffect` 0.0, `bDoNotTakeDamageNextUpdate` and `bHitEffectApplied`
/// cleared. Returns `this`.
pub fn sun_construct(e: &mut Engine, this: Ptr, caster: u32, spell: u32, effect: u32) -> Ptr {
    let base = this.addr();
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
    e.mem.set_u32(base, SUN_DAMAGE_EFFECT_VTABLE);
    e.mem.set_f32(base + GLOW_EFFECT, 0.0);
    e.mem.set_u8(base + SKIP_NEXT_DAMAGE, 0);
    e.mem.set_u8(base + HIT_EFFECT_APPLIED, 0);
    this
}

// Typed from 0082a0d0
pub fn sun_make(e: &mut Engine, caster: u32, spell: u32, effect: u32) -> u32 {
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
        0x0082_9a70,
        sun_construct(e, Ptr::new(block), caster, spell, effect)
    )
    .addr()
}

// Typed from 00829ac0
/// `SunDamageEffect::Copy` (Xbox PDB): allocates a `SunDamageEffect` (0x50 bytes), constructs it
/// with this effect's `pCaster`, `pSpell` and `pEffect` (0 when the allocation failed), lets
/// this effect sun_copy its data into it (vtable +0x44), then copies `fGlowEffect` (`FLD`/`FSTP`),
/// `bHitEffectApplied` and `bDoNotTakeDamageNextUpdate` into it (into address 0 too, as the exe
/// does, when the allocation failed). Returns the sun_copy.
pub fn sun_copy(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x50u32)
    )
    .addr();
    let sun_copy = if block == 0 {
        0
    } else {
        let caster = e.mem.u32(base + CASTER);
        let spell = e.mem.u32(base + SPELL);
        let effect = e.mem.u32(base + EFFECT);
        typed_call!(
            FAMILY,
            0x0082_9a70,
            sun_construct(e, Ptr::new(block), caster, spell, effect)
        )
        .addr()
    };
    e.vcall(base, SLOT_COPY_DATA, &args![sun_copy]);
    let glow = x87_quiet_bits(e.mem.u32(base + GLOW_EFFECT));
    e.mem.set_u32(sun_copy + GLOW_EFFECT, glow);
    let applied = e.mem.u8(base + HIT_EFFECT_APPLIED);
    e.mem.set_u8(sun_copy + HIT_EFFECT_APPLIED, applied);
    let skip = e.mem.u8(base + SKIP_NEXT_DAMAGE);
    e.mem.set_u8(sun_copy + SKIP_NEXT_DAMAGE, skip);
    sun_copy
}

// Typed from 00829bb0
/// `SunDamageEffect::Update` (Xbox PDB; `thiscall`, `RET 4`: the seconds). A set
/// `bDoNotTakeDamageNextUpdate` is cleared and nothing else happens. Without a target or its
/// reference nothing happens. A reference inside (`00575d10`) a cell without flag 0x80
/// (`00454b10`), or without a cell, turns the hit effect off (`00829e00` with 0) and, for the
/// player, restarts the pain countdown (`011a14f8`) from the setting `011d1944`. Otherwise the
/// sun_damage (`0082a1b0`, rounded to `float`) turns the hit effect on when it is above the
/// `double` at `01016408`; for the player such sun_damage times the seconds goes to its slot
/// +0x338 (with 0.0 and 0), the countdown triggers the pain reaction (`008a7d50` with 1, 1)
/// and restarts from `011d18d8` when below the `double` at `01012060`, restarts from
/// `011d1944` when equal to the `double` at `010231b0`, and loses the seconds. For the player
/// the function then computes the blended value of the object `008d8520` answers for
/// `011dea10` and keeps it nowhere (the calls are made).
pub fn sun_update(e: &mut Engine, this: Ptr, seconds: f32) {
    let base = this.addr();
    if e.mem.u8(base + SKIP_NEXT_DAMAGE) != 0 {
        e.mem.set_u8(base + SKIP_NEXT_DAMAGE, 0);
        return;
    }
    if crate::forms::unplaced_a_005::read_word_24(e, this) == 0 {
        return;
    }
    if target_reference(e, this) == 0 {
        return;
    }
    let reference = target_reference(e, this);
    let cell = engine_core::typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
    );
    let player: u32 = e.global(PLAYER);
    if (engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5d10,
        crate::cell_refs::reference_streams::tes_object_refr_get_interior(
            e,
            crate::word_as(reference)
        )
    ) != 0)
        && (cell == 0
            || !engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0045_4b10,
                crate::game_update::tes_cells::shows_sky(e, crate::word_as(cell))
            ))
    {
        typed_call!(FAMILY, 0x0082_9e00, sun_set_hit_effect(e, this, 0));
        if reference == player {
            let value = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0040_3e20,
                crate::game_update::readers::setting_float(e, crate::word_as(PAIN_RESET_SETTING))
            );
            let restart = x87_quiet_bits(e.mem.u32(value));
            e.set_global::<u32>(PAIN_TIMER, restart);
        }
        return;
    }
    let sun_damage = x87_store32(typed_call!(FAMILY, 0x0082_a1b0, sun_damage(e, this)));
    let threshold: f64 = e.global(DAMAGE_THRESHOLD);
    let above = x87_load32(sun_damage) > threshold;
    typed_call!(
        FAMILY,
        0x0082_9e00,
        sun_set_hit_effect(e, this, u8::from(above))
    );
    if reference != player {
        return;
    }
    let threshold: f64 = e.global(DAMAGE_THRESHOLD);
    if x87_load32(sun_damage) > threshold {
        let amount = x87_store32(x87_mul(x87_load32(sun_damage), x87_m32(seconds.to_bits())));
        let player: u32 = e.global(PLAYER);
        e.vcall(
            player,
            PLAYER_SLOT_338,
            &args![x87_quiet_bits(amount), 0.0f32, 0u32],
        );
        let timer = x87_load32(e.global::<u32>(PAIN_TIMER));
        let compared: f64 = e.global(COMPARED_DOUBLE);
        // TEST AH,0x05; JP: on to the pain reaction only when below (ordered).
        if timer < compared {
            let player: u32 = e.global(PLAYER);
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x008a_7d50,
                crate::ai::actor_ammo::trigger_pain(e, crate::word_as(player), 1u8, 1u8)
            );
            let value = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0040_3e20,
                crate::game_update::readers::setting_float(e, crate::word_as(PAIN_RESTART_SETTING))
            );
            let restart = x87_quiet_bits(e.mem.u32(value));
            e.set_global::<u32>(PAIN_TIMER, restart);
        } else {
            let timer = x87_load32(e.global::<u32>(PAIN_TIMER));
            let compared: f64 = e.global(RESTART_THRESHOLD);
            // TEST AH,0x44; JP: on only when equal (ordered).
            if timer == compared {
                let value = engine_core::typed_call!(
                    crate::game_update::FAMILY,
                    0x0040_3e20,
                    crate::game_update::readers::setting_float(
                        e,
                        crate::word_as(PAIN_RESET_SETTING)
                    )
                );
                let restart = x87_quiet_bits(e.mem.u32(value));
                e.set_global::<u32>(PAIN_TIMER, restart);
            }
        }
        let timer = x87_load32(e.global::<u32>(PAIN_TIMER));
        let left = x87_store32(x87_sub(timer, x87_m32(seconds.to_bits())));
        e.set_global::<u32>(PAIN_TIMER, left);
    }
    let holder: u32 = e.global(TES);
    let object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, holder));
    let _unused_value = blended_water_value(e, object);
}

// Typed from 00829e00
pub fn sun_set_hit_effect(e: &mut Engine, this: Ptr, on: u8) {
    let base = this.addr();
    let setting = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007d_f1d0,
        crate::interface::stats_menu::fn_007df1d0(e, crate::word_as(this))
    );
    let shader = engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_7820,
        crate::magic::effect_setting::effect_shader(e, crate::word_as(setting))
    );
    if shader == 0
        || crate::forms::unplaced_a_005::read_word_24(e, this) == 0
        || engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x0055_b980,
            crate::ai_queries::queries::word_at_2c(e, crate::word_as(this))
        ) != 4
    {
        return;
    }
    if on != 0 {
        let list = e.mem.u32(base + HIT_EFFECTS);
        if list != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) {
            return;
        }
        if e.mem.u32(base + HIT_EFFECTS) != 0 {
            let list = e.mem.u32(base + HIT_EFFECTS);
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0047_0470,
                crate::scene::containers::list_clear(e, crate::word_as(list))
            );
            let list = e.mem.u32(base + HIT_EFFECTS);
            if list != 0 {
                engine_core::typed_call!(
                    crate::scene::FAMILY,
                    0x0047_02f0,
                    crate::scene::containers::list_delete(e, crate::word_as(list), 1u32)
                );
            }
            e.mem.set_u32(base + HIT_EFFECTS, 0);
        }
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, 0x6cu32)
        );
        let effect = if block == 0 {
            0
        } else {
            let reference = target_reference(e, this);
            let float = x87_quiet_bits(e.global::<u32>(HIT_EFFECT_FLOAT));
            engine_core::typed_call!(
                crate::magic::FAMILY,
                0x0081_f580,
                crate::magic::shader_hit_effect::fn_0081f580(
                    e,
                    crate::word_as(block),
                    crate::word_as(reference),
                    crate::word_as(shader),
                    crate::word_as(float)
                )
            )
            .addr()
        };
        if e.vcall(effect, SLOT_C4, &args![]).bool() {
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0097_3fd0,
                crate::ai::process_lists::add_temp_effect(
                    e,
                    crate::word_as(PROCESS_LISTS),
                    crate::word_as(effect)
                )
            );
            let node_block = engine_core::typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, 8u32)
            )
            .addr();
            let node = if node_block == 0 {
                0
            } else {
                e.with_stack(4, |e, item| {
                    e.mem.set_u32(item.addr(), effect);
                    engine_core::typed_call!(
                        crate::scene::FAMILY,
                        0x0047_0440,
                        crate::scene::containers::node_new(
                            e,
                            crate::word_as(node_block),
                            crate::word_as(item)
                        )
                    )
                    .addr()
                })
            };
            e.mem.set_u32(base + HIT_EFFECTS, node);
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0098_4f60,
                crate::ai::fields::write_u32_at_18(e, crate::word_as(effect), crate::word_as(base))
            );
        } else if effect != 0 {
            e.vcall(effect, 0, &args![1u32]);
        }
        return;
    }
    if e.mem.u32(base + HIT_EFFECTS) == 0 {
        return;
    }
    let mut node = e.mem.u32(base + HIT_EFFECTS);
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let hit_effect = e.mem.u32(slot);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0046_1310,
            crate::forms::unplaced_members::set_byte_24(e, crate::word_as(hit_effect), 1u8)
        );
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0098_4f60,
            crate::ai::fields::write_u32_at_18(e, crate::word_as(hit_effect), 0u32)
        );
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    let list = e.mem.u32(base + HIT_EFFECTS);
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(list))
    );
    let list = e.mem.u32(base + HIT_EFFECTS);
    if list != 0 {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0047_02f0,
            crate::scene::containers::list_delete(e, crate::word_as(list), 1u32)
        );
    }
    e.mem.set_u32(base + HIT_EFFECTS, 0);
    let reference = target_reference(e, this);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0097_4a50,
        crate::ai::process_lists::processlists_finish_magic_shader_hit_effect(
            e,
            crate::word_as(PROCESS_LISTS),
            crate::word_as(reference),
            crate::word_as(shader)
        )
    );
}

// Typed from 0082a150
/// `SunDamageEffect::IsCausingDamage` (Xbox PDB): true when the target is the player's magic
/// target (the player + 0x94; null without a player) and the sun_damage (`0082a1b0`, the full
/// `ST0`) is above the `double` at `01016408` (ordered).
pub fn sun_is_causing_damage(e: &mut Engine, this: Ptr) -> bool {
    let player: u32 = e.global(PLAYER);
    let player_target = if player == 0 {
        0
    } else {
        player + PLAYER_MAGIC_TARGET
    };
    if crate::forms::unplaced_a_005::read_word_24(e, this) != player_target {
        return false;
    }
    let sun_damage = typed_call!(FAMILY, 0x0082_a1b0, sun_damage(e, this));
    let threshold: f64 = e.global(DAMAGE_THRESHOLD);
    sun_damage > threshold
}

// Typed from 0082a1b0
/// Unnamed in the engine map (`thiscall`): the sun sun_damage in `ST0`. 0.0 without a target
/// reference, or for a reference inside (`00575d10`) a cell without flag 0x80 or without a
/// cell. Otherwise `00649390` of the effect's magnitude (`00495460`), three floats of the
/// object `008d8520` answers for `011dea10` (`00966a20`, `00595ea0`, `00596030`), 1, its
/// blended value (see [`blended_water_value`]) and whether the reference stands at or below
/// its water height (when its cell has flag 2: `0057b0a0` against the position's z, vtable
/// +0x1F4).
pub fn sun_damage(e: &mut Engine, this: Ptr) -> f64 {
    let reference = if crate::forms::unplaced_a_005::read_word_24(e, this) != 0 {
        target_reference(e, this)
    } else {
        0
    };
    let cell = if reference != 0 {
        engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
        )
    } else {
        0
    };
    if reference == 0 {
        return 0.0;
    }
    if (engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5d10,
        crate::cell_refs::reference_streams::tes_object_refr_get_interior(
            e,
            crate::word_as(reference)
        )
    ) != 0)
        && (cell == 0
            || !engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0045_4b10,
                crate::game_update::tes_cells::shows_sky(e, crate::word_as(cell))
            ))
    {
        return 0.0;
    }
    let holder: u32 = e.global(TES);
    let object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, holder));
    let first = x87_store32(f64::from(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_6a20,
        crate::ai::playercharacter_p3::fn_00966a20(e, crate::word_as(object))
    )));
    let second = x87_store32(f64::from(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0059_5ea0,
        crate::forms::media::level_0(e, crate::word_as(object))
    )));
    let third = x87_store32(f64::from(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0059_6030,
        crate::forms::media::level_3(e, crate::word_as(object))
    )));
    let always: u8 = 1;
    let blended = blended_water_value(e, object);
    let mut under_water: u8 = 0;
    let cell = engine_core::typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
    );
    if engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0045_18e0,
        crate::scene::frame::cell_has_water(e, crate::word_as(cell))
    ) {
        let height = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0057_b0a0, crate::cell_refs::reference_streams::tes_object_refr_get_relevant_water_height(e, crate::word_as(reference)); registers reference).f64();
        let position = e.vcall(reference, SLOT_POSITION, &args![]).u32();
        let z = x87_load32(e.mem.u32(position + 8));
        // FCOMP; TEST AH,0x41; JP: set when below or equal (ordered).
        if z <= height {
            under_water = 1;
        }
    }
    let magnitude = x87_store32(f64::from(engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0049_5460,
        crate::animation::transform::scale_of(e, crate::word_as(this))
    )));
    engine_core::typed_call!(crate::magic::FAMILY, 0x00649390, crate::magic::effect_updates::falloff_between_limits(e, crate::word_as(magnitude), crate::word_as(x87_quiet_bits(first)), crate::word_as(x87_quiet_bits(second)), crate::word_as(x87_quiet_bits(third)), crate::word_as(u32::from(always)), crate::word_as(x87_quiet_bits(blended)), crate::word_as(u32::from(under_water))); registers magnitude, x87_quiet_bits(first), x87_quiet_bits(second), x87_quiet_bits(third), u32::from(always), x87_quiet_bits(blended), u32::from(under_water))
    .f64()
}

// Typed from 0082a390
pub fn sun_get_save_size(e: &mut Engine, this: Ptr, argument: u32) -> u16 {
    let mut size = e
        .call(ACTIVE_EFFECT_GET_SAVE_SIZE, &args![this, argument])
        .u16();
    if save_version(e) >= VERSION_GLOW {
        size = size.wrapping_add(4);
    }
    size
}

// Typed from 0082a3e0
pub fn sun_save_game(e: &mut Engine, this: Ptr, argument: u32) {
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0080_50d0,
        crate::magic::active_effect::active_effect_save_game(
            e,
            crate::word_as(this),
            crate::word_as(argument)
        )
    );
    if save_version(e) >= VERSION_GLOW {
        let sun_save_game: u32 = e.global(SAVE_GAME);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0085_79b0,
            crate::forms::operations::tessaveloadgame_invoke_memcpy(
                e,
                crate::word_as(sun_save_game),
                crate::word_as(this.addr() + GLOW_EFFECT),
                4u32
            )
        );
    }
}

// Typed from 0082a420
pub fn sun_load_game(e: &mut Engine, this: Ptr, argument: u32) {
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0080_5330,
        crate::magic::active_effect::active_effect_load_game(
            e,
            crate::word_as(this),
            crate::word_as(argument)
        )
    );
    if save_version(e) >= VERSION_GLOW {
        let sun_save_game: u32 = e.global(SAVE_GAME);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0085_79e0,
            crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
                e,
                crate::word_as(sun_save_game),
                crate::word_as(this.addr() + GLOW_EFFECT),
                4u32
            )
        );
    }
}

/// This module's functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0082_9a70, sun_construct(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x0082_9ac0, sun_copy(Ptr) -> u32),
        entry!(0x0082_9bb0, sun_update(Ptr, f32)),
        entry!(0x0082_9e00, sun_set_hit_effect(Ptr, u8)),
        entry!(0x0082_a0d0, sun_make(u32, u32, u32) -> u32),
        entry!(0x0082_a150, sun_is_causing_damage(Ptr) -> bool),
        entry!(0x0082_a1b0, sun_damage(Ptr) -> f64),
        entry!(0x0082_a390, sun_get_save_size(Ptr, u32) -> u16),
        entry!(0x0082_a3e0, sun_save_game(Ptr, u32)),
        entry!(0x0082_a420, sun_load_game(Ptr, u32)),
    ]
}
