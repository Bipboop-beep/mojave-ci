//! `CombatFormulas`' unit (the Xbox PDB's `combatformulas` source unit, `00644520` to `00647920`,
//! with `00525ae0`): the combat style's block, attack, power attack and dodge scores and its field
//! getters, the weapon damage (`CalcWeaponDamage`, its display figure, the hand to hand damage),
//! the rate of fire and the shots a second, the damage figure for the combat rating, the
//! knock-down and knock-back, the arrow gravity and the death force, the limb and arm conditions,
//! the gun spread, the dismemberment roll, the V.A.T.S. chance to hit, the jam settings, the
//! strength and skill penalties and the explosion power. Three stay translated, as JIP LN NVSE
//! replaces them (`overridable.tsv`): the damage to the weapon (`00646260`), `CalcArmorRating`
//! (`00646360`) and the weapon condition's damage factor (`00646d00`); those are called by
//! address. `006450c0`, the melee test, is the game update family's (`readers::is_melee`).
//!
//! **Native.** The exe's order of reads, stores and calls stays, and so do its stack buffers (the
//! floats `HandleEntryPoint` and the mod effect test update, the clamped words). Natives are called
//! with `typed_call!`, the folded getters the unit borrows from other classes too (`00408840`,
//! `0040ebd0`, `00404010`, `0045cd80`, `00525430`, `00566950`, `005f2370`, `005f2440`,
//! `005f3780`, `00663b60`, `006b05d0`, `006ca4e0`, `006d2c40`, `006d6d90`, `00798420`,
//! `0084d030`, `008d85e0`, `00923000`, `00950a60`), `__RTDynamicCast` and `_ftol2_sse`. Called by
//! address: what has no native body and the overridable addresses (`00525980`, `00525a90`,
//! `004bda70`, `00646d00`). Virtual calls stay
//! virtual. The one-line bodies are done in place: a float setting's value (`00403e20`, the
//! setting's +4) and an integer setting's (`0043d4d0`, the same) for the fixed settings, and the
//! form type (`00401170`, the byte at +4).
//!
//! **Which thread.** Main, and the AI threads for the combat scores. The float code is the exe's
//! x87 arithmetic under the running thread's control word ([`x87_add`], [`x87_sub`], [`x87_mul`],
//! [`x87_div`]), each `FSTP dword` the float the exe stores ([`x87_store32`]); a float the exe
//! loads with `FLD` is quiet ([`x87_load32`]), one it takes as an operand is not ([`x87_m32`]).
//! The truncations are the exe's `FISTP` under the chopping control word it sets
//! ([`x87_fistp64_chop`]) or the C runtime's typed `_ftol2_sse`.

use crate::{ai, animation, crt, draw_f, game_update, pathing};
use engine_core::x87::{
    x87_add, x87_div, x87_fistp64_chop, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32,
    x87_sub, X87Ext,
};
use engine_core::{args, typed_call, Engine, Ptr};
use std::cmp::Ordering::{Equal, Less};

// ---- callees by address ----
/// `rand()`'s wrapper.
const RANDOM: u32 = 0x0048_7f50;
/// `BGSEntryPoint::HandleEntryPoint` (`cdecl`: the entry point, its forms, the float it updates).
const HANDLE_ENTRY_POINT: u32 = 0x005e_58f0;
/// The damage figure (13 words, translated by address in its own unit).
const DAMAGE_FIGURE: u32 = 0x0064_5380;
/// A perk entry's float (`cdecl(entry, form, float)`).
const APPLY_PERK_ENTRY_FLOAT: u32 = 0x0059_a030;
/// `RandomFloat(low, high)`.
const RANDOM_FLOAT: u32 = 0x0047_6b70;
/// A float rounded (`00476b20`).
const ROUND_FLOAT: u32 = 0x0047_6b20;
/// The clamps of the word a pointer addresses (`cdecl(&word, low, high)`): signed, unsigned.
const CLAMP_INT: u32 = 0x0064_7ba0;
const CLAMP_UINT: u32 = 0x0064_7bd0;
/// The weapon's current ammunition (`thiscall(weapon, holder)`; JIP LN may replace it) and its
/// ammunition object (`00525a90`, the same).
const WEAPON_CURRENT_AMMO: u32 = 0x0052_5980;
const WEAPON_AMMO_OBJECT: u32 = 0x0052_5a90;
/// The weapon's projectiles a shot (`thiscall(weapon, mod, 0, actor)`, a byte).
const WEAPON_PROJECTILES: u32 = 0x0052_5b20;
/// The weapon's flag byte +0x100 bit 1 test, and its spread (`thiscall(weapon, 0)`).
const WEAPON_FLAG_2: u32 = 0x0052_4b40;
const WEAPON_SPREAD: u32 = 0x0052_4b80;
/// The weapon's type (signed byte +0xf4).
const WEAPON_TYPE: u32 = 0x0044_6390;
/// The weapon type tests: 3 to 13, 3 to 9, thrown.
const WEAPON_IS_GUN: u32 = 0x004c_0c30;
const WEAPON_IS_GUN_3_TO_9: u32 = 0x004c_0c60;
const WEAPON_IS_THROWN: u32 = 0x004c_0bf0;
/// The weapon's skill requirement (`008d8160`), its float getters `008d1eb0` and `00821640`, its
/// speed (`004e4620`, +0xf8), its mod effect value (`thiscall(weapon, effect, 0)`), its clip
/// (`thiscall(weapon, mod)`), its class (`00522c80`).
const WEAPON_SKILL_REQUIREMENT: u32 = 0x008d_8160;
const WEAPON_FLOAT_8D1EB0: u32 = 0x008d_1eb0;
const WEAPON_FLOAT_821640: u32 = 0x0082_1640;
const WEAPON_SPEED: u32 = 0x004e_4620;
const WEAPON_MOD_EFFECT_VALUE: u32 = 0x004b_cf60;
const WEAPON_CLIP_ROUNDS: u32 = 0x004f_e160;
const WEAPON_CLASS: u32 = 0x0052_2c80;
/// The inventory entry's mod effect tests: with its value (`004bd8d0`), and the plain one (JIP LN
/// may replace it).
const ITEM_MOD_EFFECT_VALUE: u32 = 0x004b_d8d0;
const ITEM_HAS_MOD_EFFECT: u32 = 0x004b_da70;
/// The weapon's attack animation groups and their lookups (`00645dc0`).
const WEAPON_ATTACK_GROUP: u32 = 0x0051_e2a0;
const WEAPON_ATTACK_GROUP_2: u32 = 0x0051_f5f0;
const ANIMATIONS_FIND_GROUP: u32 = 0x0049_5740;
const ANIMATIONS_SEQUENCE: u32 = 0x0049_6500;
/// The table of the weapon types' animation entries.
const WEAPON_TYPE_ANIMATIONS: u32 = 0x0118_a838;
/// The ammunition's value word (`004fd3c0`), the factor of it (`006479e0`), the projectile's byte
/// (`005dc980`), an actor's ammunition (`008a7f80`), the dismemberment override (`008a16b0`), the
/// reference's flag test (`00452370`), the tangent (`0057dd70`).
const AMMO_VALUE: u32 = 0x004f_d3c0;
const AMMO_FACTOR: u32 = 0x0064_79e0;
const PROJECTILE_BYTE: u32 = 0x005d_c980;
const ACTOR_AMMO: u32 = 0x008a_7f80;
const DISMEMBER_OVERRIDE: u32 = 0x008a_16b0;
const REFERENCE_FLAG_TEST: u32 = 0x0045_2370;
const TANGENT: u32 = 0x0057_dd70;
/// An actor value (`thiscall(owner, index)`, a float in `ST0`; `0066ef20` an integer).
const ACTOR_VALUE: u32 = 0x0066_ef50;
const ACTOR_VALUE_INT: u32 = 0x0066_ef20;
/// The weapon condition's damage factor (JIP LN replaces it).
const CONDITION_DAMAGE_FACTOR: u32 = 0x0064_6d00;
/// The combat style's getters of other classes' units (folded bodies, one field each).
const STYLE_POWER_ATTACK_CHANCE: u32 = 0x0055_24b0;
const STYLE_BLOCK_SKILL_MULT: u32 = 0x0088_5d70;
const STYLE_BLOCK_DURING_ATTACK_MULT: u32 = 0x009a_5480;
const STYLE_BLOCK_NO_ATTACK_MULT: u32 = 0x004e_45e0;
const STYLE_ATTACK_HAND_BONUS: u32 = 0x0051_b8e0;
const STYLE_ATTACK_SKILL_BASE: u32 = 0x004e_4600;
const STYLE_ATTACK_SKILL_MULT: u32 = 0x0096_6a20;
const STYLE_ATTACK_NO_ATTACK_MULT: u32 = 0x004e_4620;
const STYLE_DODGE_SPEED_BASE: u32 = 0x0099_e040;
const STYLE_DODGE_FATIGUE_BASE: u32 = 0x0048_ee50;
const STYLE_DODGE_NO_ATTACK_MULT: u32 = 0x009a_1260;
const STYLE_DODGE_BACK_DURING_ATTACK_MULT: u32 = 0x0045_36e0;
const STYLE_DODGE_BACK_NO_ATTACK_MULT: u32 = 0x0045_3700;
const STYLE_DODGE_FORWARD_ATTACKING_MULT: u32 = 0x0097_9260;
const STYLE_DODGE_FORWARD_NOT_ATTACKING_MULT: u32 = 0x0088_5bd0;

// ---- globals ----
/// The player.
const PLAYER: u32 = 0x011d_ea3c;
/// The `ActorValueOwner` inside an actor.
const ACTOR_VALUE_OWNER: u32 = 0xa4;
/// The type descriptors the casts name.
const TYPE_ACTOR_VALUE_OWNER: u32 = 0x0119_9c1c;
const TYPE_ACTOR: u32 = 0x0118_46d4;
const TYPE_REFERENCE: u32 = 0x0118_41cc;
/// The objects `00525430` and `0084d030` are asked about in `CalcWeaponDamage`.
const VATS_MODE: u32 = 0x011f_2250;
const MELEE_SCALE: u32 = 0x011f_6394;
/// The doubles and floats the code reads.
const DOUBLE_ZERO: u32 = 0x0101_2060;
const DOUBLE_ONE: u32 = 0x0101_2070;
const DOUBLE_HALF: u32 = 0x0101_1588;
const DOUBLE_TWO: u32 = 0x0101_1590;
const DOUBLE_THREE: u32 = 0x0102_1928;
const DOUBLE_TEN: u32 = 0x0102_0758;
const DOUBLE_HUNDRED: u32 = 0x0101_7a40;
const DOUBLE_THOUSAND: u32 = 0x0101_7b70;
const DOUBLE_TEN_THOUSAND: u32 = 0x0102_f078;
const DOUBLE_ONE_AND_A_HALF: u32 = 0x0101_6ff0;
const DOUBLE_FORTY_EIGHT: u32 = 0x0103_57a0;
const DOUBLE_HUNDREDTH: u32 = 0x0101_6408;
const DOUBLE_FIVE_HUNDREDTHS: u32 = 0x0103_c7c8;
const DOUBLE_PI: u32 = 0x0101_ff40;
const DOUBLE_DEGREES_TO_RADIANS: u32 = 0x0102_3128;
const DOUBLE_SPLIT_BEAM: u32 = 0x0105_1678;
const FLOAT_HUNDRED: u32 = 0x0101_6410;
const FLOAT_QUARTER: u32 = 0x0101_622c;
/// The V.A.T.S. log's texts.
const EMPTY_TEXT: u32 = 0x0101_1584;
const LOG_TWO_TEXTS: u32 = 0x0101_996c;
const LOG_GRENADE_TARGET: u32 = 0x0105_1878;
const LOG_DESTRUCTIBLE_TARGET: u32 = 0x0105_1860;
const LOG_OUT_OF_EXPLOSION_RANGE: u32 = 0x0105_1840;
const LOG_OUT_OF_THROWN_RANGE: u32 = 0x0105_181c;
const LOG_MOD_MAX_RANGE: u32 = 0x0105_17e4;
const LOG_ARM_CONDITION: u32 = 0x0105_17ac;
const LOG_BOUND_SIZE: u32 = 0x0105_1788;
const LOG_SPREAD_FACTOR: u32 = 0x0105_175c;
const LOG_TARGET_AREA: u32 = 0x0105_1720;
const LOG_GRENADE_CHANCE: u32 = 0x0105_16f4;
const LOG_MELEE_ASSUME_100: u32 = 0x0105_16d0;
const LOG_MELEE_OUT_OF_RANGE: u32 = 0x0105_16a8;
const LOG_STEALTH_BONUS: u32 = 0x0105_1688;
/// The log's variadic slot, and its two leading words.
const SLOT_LOG: u32 = 0x14;

// ---- game settings ----
const KNOCKDOWN_AGIL_MULT: u32 = 0x011c_e064;
const VATS_MAX_CHANCE: u32 = 0x011c_e10c;
const COMBAT_EXPLODE_PART_CHANCE: u32 = 0x011c_e2fc;
const DAMAGE_WEAPON_MULT: u32 = 0x011c_e2c0;
const AI_MELEE_WEAPON_MULT: u32 = 0x011c_e448;
const WEAP_STRENGTH_REQ_PENALTY: u32 = 0x011c_e534;
const CRIPPLED_ARMS_1H_SPREAD_PENALTY: u32 = 0x011c_e60c;
const KNOCKBACK_AGIL_BASE: u32 = 0x011c_e660;
const DAMAGE_POWER_ATTACK_BONUS: u32 = 0x011c_e678;
const VATS_DESTRUCTIBLE_MULT: u32 = 0x011c_e6fc;
const KNOCKDOWN_AGIL_BASE: u32 = 0x011c_e78c;
const KNOCKDOWN_CHANCE: u32 = 0x011c_e808;
const RUNNING_SPREAD_PENALTY: u32 = 0x011c_e830;
const BLOCK_SKILL_BASE: u32 = 0x011c_e840;
const VATS_SKILL_FACTOR: u32 = 0x011c_e99c;
const KNOCKBACK_AGIL_MULT: u32 = 0x011c_ea68;
const VATS_GRENADE_TARGET_AREA: u32 = 0x011c_eb20;
const MIN_GUN_SPREAD_VALUE: u32 = 0x011c_eb8c;
const KNOCKDOWN_CURRENT_HEALTH_THRESHOLD: u32 = 0x011c_ebc8;
const AI_MELEE_HAND_MULT: u32 = 0x011c_ec70;
const ARROW_GRAVITY_MULT: u32 = 0x011c_ec88;
const KNOCKDOWN_DAMAGE_MULT: u32 = 0x011c_ecd0;
const DAMAGE_SKILL_BASE: u32 = 0x011c_ece8;
const VATS_GRENADE_RANGE_MULT: u32 = 0x011c_ed00;
const UNAIMED_SPREAD_PENALTY: u32 = 0x011c_edd0;
const VATS_STEALTH_MULT: u32 = 0x011c_ee54;
const KNOCKDOWN_DAMAGE_BASE: u32 = 0x011c_eecc;
const CRIPPLED_ARMS_2H_SPREAD_PENALTY: u32 = 0x011c_ef38;
const VATS_THROWN_WEAPON_RANGE_MULT: u32 = 0x011c_ef80;
const CRIPPLED_ARM_2H_SPREAD_PENALTY: u32 = 0x011c_f008;
const ARROW_GRAVITY_BASE: u32 = 0x011c_f044;
const CRIPPLED_ARM_1H_SPREAD_PENALTY: u32 = 0x011c_f068;
const DAMAGE_TO_ARMOR_PERCENTAGE: u32 = 0x011c_f0fc;
const KNOCKDOWN_BASE_HEALTH_THRESHOLD: u32 = 0x011c_f1a4;
const BLOCK_SCORE_NO_SHIELD_MULT: u32 = 0x011c_f258;
const AI_DODGE_FAVOR_LEFT_RIGHT_MULT: u32 = 0x011c_f288;
const COMBAT_DISMEMBER_PART_CHANCE: u32 = 0x011c_f2ec;
const DAMAGE_SKILL_MULT: u32 = 0x011c_f350;
const VATS_HIT_CHANCE_MULT: u32 = 0x011c_f504;
const VATS_GRENADE_SKILL_FACTOR: u32 = 0x011c_f528;
const DEATH_FORCE_DAMAGE_MIN: u32 = 0x011c_f618;
const DEATH_FORCE_RANGED_DAMAGE_MAX: u32 = 0x011c_f624;
const STANDING_SPREAD_PENALTY: u32 = 0x011c_f648;
const WALKING_SPREAD_PENALTY: u32 = 0x011c_f654;
const VATS_MELEE_MAX_DISTANCE: u32 = 0x011c_f678;
const DEATH_FORCE_FORCE_MIN: u32 = 0x011c_f724;
const WOBBLE_TO_SKILL_CONVERSION: u32 = 0x011c_f7f8;
const COMBAT_DISTANCE: u32 = 0x011c_f84c;
const VATS_GRENADE_CHANCE_MULT: u32 = 0x011c_f8bc;
const AI_DODGE_DECISION_BASE: u32 = 0x011c_f8f8;
const DEATH_FORCE_RANGED_FORCE_MAX: u32 = 0x011c_f950;
const KNOCKBACK_DAMAGE_BASE: u32 = 0x011c_f9bc;
const KNOCKBACK_DAMAGE_MULT: u32 = 0x011c_fa1c;
const VATS_SCREEN_PERCENT_FACTOR: u32 = 0x011c_fab0;
const DAMAGE_ARM_CONDITION_MULT: u32 = 0x011c_faec;
const DEATH_FORCE_FORCE_MAX: u32 = 0x011c_fb9c;
const VATS_GRENADE_RANGE_MIN: u32 = 0x011c_fba8;
const DAMAGE_ARM_CONDITION_BASE: u32 = 0x011c_fcb0;
const DEATH_FORCE_RANGED_FORCE_MIN: u32 = 0x011c_fd04;
const DEATH_FORCE_RANGED_DAMAGE_MIN: u32 = 0x011c_fd58;
const BLOCK_SKILL_MULT: u32 = 0x011c_fd8c;
const ARROW_WEAK_GRAVITY: u32 = 0x011c_fdf0;
const VATS_SPREAD_MULT: u32 = 0x011c_fe08;
const VATS_RANGE_SPREAD_MAX: u32 = 0x011c_fe50;
const DEATH_FORCE_DAMAGE_MAX: u32 = 0x011c_fe74;
/// The ten `fWeaponConditionJam` and `fWeaponConditionReloadJam` settings, by condition decile.
const JAM_SETTINGS: u32 = 0x0119_b26c;
const RELOAD_JAM_SETTINGS: u32 = 0x0119_b2bc;

// ---- fields ----
/// `TESCombatStyle` (Xbox PDB): the dodge chance and its left/right chance, the block chance,
/// the attack's recoil-stagger and unconscious bonuses, the power attack's unconscious bonus, the
/// dodge-during-attack multiplier, the block skill base, the attack's during-attack and
/// during-block multipliers, the power attack's fatigue base and multiplier.
const STYLE_DODGE_CHANCE: u32 = 0x58;
const STYLE_DODGE_LEFT_RIGHT_CHANCE: u32 = 0x59;
const STYLE_BLOCK_CHANCE: u32 = 0x7c;
const STYLE_ATTACK_RECOIL_STAGGER_BONUS: u32 = 0x80;
const STYLE_ATTACK_UNCONSCIOUS_BONUS: u32 = 0x84;
const STYLE_POWER_ATTACK_UNCONSCIOUS_BONUS: u32 = 0x94;
const STYLE_DODGE_DURING_ATTACK_MULT: u32 = 0xc4;
const STYLE_BLOCK_SKILL_BASE: u32 = 0xe0;
const STYLE_ATTACK_DURING_ATTACK_MULT: u32 = 0xf4;
const STYLE_ATTACK_DURING_BLOCK_MULT: u32 = 0xfc;
const STYLE_POWER_ATTACK_FATIGUE_BASE: u32 = 0x100;
const STYLE_POWER_ATTACK_FATIGUE_MULT: u32 = 0x104;
/// `TESObjectWEAP`: the type (signed byte), the flag byte, the byte +0x11c, the range float, the
/// flags word +0x12c, the attack speed float; the sub-object at +0x9c whose slot 0x10 gives the
/// damage.
const WEAPON_TYPE_BYTE: u32 = 0xf4;
const WEAPON_FLAGS: u32 = 0x100;
const WEAPON_BYTE_11C: u32 = 0x11c;
const WEAPON_RANGE: u32 = 0x124;
const WEAPON_FLAGS_12C: u32 = 0x12c;
const WEAPON_ATTACK_SPEED: u32 = 0x130;
const WEAPON_DAMAGE_OBJECT: u32 = 0x9c;
const SLOT_DAMAGE: u32 = 0x10;
/// A reference's slots: whether it is an actor, whether it is a grenade target, its ammunition.
const SLOT_IS_ACTOR: u32 = 0x100;
const SLOT_IS_GRENADE: u32 = 0x224;
const SLOT_AMMO: u32 = 0x188;
/// An actor value owner's slots: an integer value, a value's base, a value.
const SLOT_VALUE_INT: u32 = 0x8;
const SLOT_VALUE_BASE: u32 = 0x4;
const SLOT_VALUE: u32 = 0xc;

// ---- helpers ----
fn at(base: u32, offset: u32) -> u32 {
    base.wrapping_add(offset)
}

/// `FLD dword`: a float in memory as the x87 loads it (a signalling NaN quieted).
fn load(e: &Engine, addr: u32) -> f64 {
    x87_load32(e.mem.u32(addr))
}

/// A float in memory as an arithmetic instruction's operand (a signalling NaN still signalling).
fn operand(e: &Engine, addr: u32) -> f64 {
    x87_m32(e.mem.u32(addr))
}

/// `FSTP dword`, then `FLD` of it: the value rounded to a float.
fn store(value: f64) -> f64 {
    f64::from(f32::from_bits(x87_store32(value)))
}

/// The same as the `f32` a function answers.
fn store32(value: f64) -> f32 {
    f32::from_bits(x87_store32(value))
}

/// A fixed float setting's value's address (`00403e20` in place: the setting's +4).
fn setting_at(setting: u32) -> u32 {
    at(setting, 4)
}

/// A fixed float setting's value, loaded (`FLD dword [EAX]`).
fn setting(e: &Engine, setting: u32) -> f64 {
    load(e, setting_at(setting))
}

/// A fixed float setting's value as an operand (`FMUL dword [EAX]` and the like).
fn setting_operand(e: &Engine, setting: u32) -> f64 {
    operand(e, setting_at(setting))
}

/// A fixed integer setting's value (`0043d4d0` in place: the setting's +4).
fn integer_setting(e: &Engine, setting: u32) -> i32 {
    e.mem.i32(setting_at(setting))
}

fn double(e: &Engine, addr: u32) -> f64 {
    e.mem.f64(addr)
}

fn random(e: &mut Engine) -> u32 {
    e.call(RANDOM, &[]).u32()
}

fn player(e: &Engine) -> u32 {
    e.mem.u32(PLAYER)
}

/// `actor ? actor + 0xa4 : 0`.
fn actor_value_owner(actor: u32) -> u32 {
    if actor == 0 {
        0
    } else {
        at(actor, ACTOR_VALUE_OWNER)
    }
}

fn weapon_type(e: &mut Engine, weapon: u32) -> i32 {
    e.call(WEAPON_TYPE, &args![weapon]).i32()
}

fn is_melee(e: &mut Engine, weapon: u32) -> bool {
    typed_call!(
        game_update::FAMILY,
        0x0064_50c0,
        game_update::readers::is_melee(e, weapon)
    )
}

fn float_min(e: &mut Engine, a: f32, b: f32) -> f32 {
    typed_call!(
        draw_f::FAMILY,
        0x0040_ebd0,
        draw_f::helpers::float_min(e, a, b)
    )
}

fn float_max(e: &mut Engine, a: f32, b: f32) -> f32 {
    typed_call!(
        draw_f::FAMILY,
        0x0040_4010,
        draw_f::helpers::float_max(e, a, b)
    )
}

fn actor_value(e: &mut Engine, owner: u32, index: u32) -> f64 {
    e.call(ACTOR_VALUE, &args![owner, index]).f64()
}

/// `HandleEntryPoint(entry, forms.., &value)` over a float local starting at `start`: the value
/// after.
fn entry_point(e: &mut Engine, entry: u32, forms: &[u32], start: f32) -> f32 {
    e.with_stack(4, |e, slot| {
        e.mem.set_f32(slot.addr(), start);
        let mut words = vec![entry];
        words.extend_from_slice(forms);
        words.push(slot.addr());
        e.call(HANDLE_ENTRY_POINT, &words);
        e.mem.f32(slot.addr())
    })
}

/// The V.A.T.S. log's line (`log->Print(1, 3, format, ..)`, a variadic member taking `this`).
fn log_line(e: &mut Engine, log: u32, format: u32, values: &[f64]) {
    let mut words = vec![1, 3, format];
    for value in values {
        let bits = value.to_bits();
        words.push(crt::low_word(bits));
        words.push((bits >> 32) as u32);
    }
    e.vcall(log, SLOT_LOG, &words);
}

// Typed from 00644810
/// Whether the combat style makes a power attack: never when `suppress`; with `cPowerAttackChance`
/// 0 never and 100 or more always; otherwise the chance plus `fPowerAttackRecoilStaggerBonus`
/// (`recoil_stagger`), `fPowerAttackUnconsciousBonus` (`unconscious`) and
/// `fPowerAttackFatigueMult * (1 - fatigue) + fPowerAttackFatigueBase` must not be below a
/// `rand() % 100` roll.
pub fn power_attack_roll(
    e: &mut Engine,
    style: u32,
    fatigue: f32,
    recoil_stagger: bool,
    unconscious: bool,
    suppress: bool,
) -> bool {
    if suppress {
        return false;
    }
    let chance = e.call(STYLE_POWER_ATTACK_CHANCE, &args![style]).u8() as i8;
    let chance = f64::from(chance);
    if chance == double(e, DOUBLE_ZERO) {
        return false;
    }
    if chance >= double(e, DOUBLE_HUNDRED) {
        return true;
    }
    let recoil_bonus = if recoil_stagger {
        store(f64::from(typed_call!(
            pathing::FAMILY,
            0x006c_a4e0,
            pathing::builder_accessors::initial_heading(e, style)
        )))
    } else {
        0.0
    };
    let unconscious_bonus = if unconscious {
        store(f64::from(typed_call!(
            crate::forms::FAMILY,
            0x0064_4930,
            crate::forms::fields::combatformulas_read_f32_at_94(e, Ptr::new(style))
        )))
    } else {
        0.0
    };
    let base = f64::from(typed_call!(
        crate::forms::FAMILY,
        0x0064_4950,
        crate::forms::fields::combatformulas_read_f32_at_100(e, Ptr::new(style))
    ));
    let rest = x87_sub(1.0, x87_load32(fatigue.to_bits()));
    let mult = f64::from(typed_call!(
        crate::forms::FAMILY,
        0x0064_4970,
        crate::forms::fields::combatformulas_read_f32_at_104(e, Ptr::new(style))
    ));
    let fatigue_term = store(x87_add(x87_mul(mult, rest), base));
    let sum = x87_add(x87_add(recoil_bonus, unconscious_bonus), fatigue_term);
    let chance = store(x87_add(sum, chance));
    let roll = store(f64::from(random(e) % 100));
    chance >= roll
}

/// One of the dodge decision's scores: `(rand() % 5 + 1) * (fAIDodgeDecisionBase * mult)`.
fn dodge_roll(e: &mut Engine, mult: f64) -> f64 {
    let scale = x87_mul(setting(e, AI_DODGE_DECISION_BASE), mult);
    let roll = f64::from(random(e) % 5 + 1);
    store(x87_mul(roll, scale))
}

// Typed from 00644a70
/// The combat style's dodge decision (0, 1, 2, 4 or 8): three rolled scores, back
/// (`fDodgeBackDuringAttackMult` or `fDodgeBackNoAttackMult` by `back_attacking`), forward
/// (`fDodgeForwardWhileAttackingMult` or `fDodgeForwardNotAttackingMult` by `forward_attacking`)
/// and sideways (`fAIDodgeFavorLeftRightMult` when `favor_sides`); `mask` bit 1 or `no_back` zeroes
/// the back score, bit 0 the forward one. 2 when back leads, or when `second * 0.5` is above
/// `first`; 1 when forward leads and `second * 1.5` is below `first`; else two `rand() % 100` rolls
/// against `cDodgeLeftRightChance` and 48 pick 4 or 8 unless `mask` bit 2 or 3 forbids it.
#[allow(clippy::too_many_arguments)]
pub fn dodge_decision(
    e: &mut Engine,
    style: u32,
    forward_attacking: bool,
    back_attacking: bool,
    first: f32,
    second: f32,
    favor_sides: bool,
    no_back: bool,
    mask: u16,
) -> u16 {
    let back_mult = if back_attacking {
        e.call(STYLE_DODGE_BACK_DURING_ATTACK_MULT, &args![style])
            .f64()
    } else {
        e.call(STYLE_DODGE_BACK_NO_ATTACK_MULT, &args![style]).f64()
    };
    let mut back = dodge_roll(e, store(back_mult));
    let forward_mult = if forward_attacking {
        e.call(STYLE_DODGE_FORWARD_ATTACKING_MULT, &args![style])
            .f64()
    } else {
        e.call(STYLE_DODGE_FORWARD_NOT_ATTACKING_MULT, &args![style])
            .f64()
    };
    let mut forward = dodge_roll(e, store(forward_mult));
    if mask & 2 != 0 || no_back {
        back = 0.0;
    }
    if mask & 1 != 0 {
        forward = 0.0;
    }
    let favor = if favor_sides {
        store(setting(e, AI_DODGE_FAVOR_LEFT_RIGHT_MULT))
    } else {
        1.0
    };
    let sideways = dodge_roll(e, favor);
    let first = x87_load32(first.to_bits());
    let second = x87_load32(second.to_bits());
    if (forward <= back && sideways < back) || x87_mul(second, double(e, DOUBLE_HALF)) > first {
        return 2;
    }
    if back < forward
        && sideways < forward
        && x87_mul(second, double(e, DOUBLE_ONE_AND_A_HALF)) < first
    {
        return 1;
    }
    let roll = store(f64::from(random(e) % 100));
    let sides = typed_call!(
        crate::forms::FAMILY,
        0x0064_4cc0,
        crate::forms::fields::combatformulas_read_i8_at_59(e, Ptr::new(style))
    );
    if !matches!(roll.partial_cmp(&f64::from(sides)), Some(Less | Equal)) {
        return 0;
    }
    let roll = store(f64::from(random(e) % 100));
    if roll <= double(e, DOUBLE_FORTY_EIGHT) {
        if mask & 4 == 0 {
            return 4;
        }
    } else if mask & 8 == 0 {
        return 8;
    }
    0
}

// Typed from 00646cb0
/// Whether the weapon's type (the signed byte at +0xf4) is 2, 5, 6, 8 or 9 (the exe's jump table
/// over the type less 2): the two-handed types.
pub fn two_handed(e: &mut Engine, this: u32) -> bool {
    matches!(e.mem.i8(at(this, WEAPON_TYPE_BYTE)), 2 | 5 | 6 | 8 | 9)
}

// Typed from 00646e50
/// The dismemberment roll: a `rand() % 100` roll sets the byte at `explode` when below the explode
/// chance (`explode_base + extra` when `direct`, else `(extra + iCombatExplodePartChance) *
/// explode_base / 100` by `_ftol2_sse`), else the byte at `dismember` when below `dismember_base +
/// iCombatDismemberPartChance` (both cleared first). With a target and one of them set, the
/// target's override (`008a16b0`) 1, 2 or 3 makes it dismember only, explode only or neither. The
/// first word is unused.
#[allow(clippy::too_many_arguments)]
pub fn dismember_roll(
    e: &mut Engine,
    _unused_0: u32,
    target: u32,
    explode_base: i32,
    dismember_base: i32,
    extra: i32,
    direct: bool,
    dismember: u32,
    explode: u32,
) {
    e.mem.set_u8(dismember, 0);
    e.mem.set_u8(explode, 0);
    let roll = (random(e) % 100) as i32;
    let explode_chance = if direct {
        explode_base.wrapping_add(extra)
    } else {
        let sum = extra.wrapping_add(integer_setting(e, COMBAT_EXPLODE_PART_CHANCE));
        let scale = x87_mul(f64::from(explode_base), double(e, DOUBLE_HUNDREDTH));
        let chance = x87_mul(f64::from(sum), scale);
        let whole = typed_call!(crt::FAMILY, 0x00ec_62c0, crt::math::ftol2_sse(e, chance));
        i32::from_le_bytes(crt::low_word(whole).to_le_bytes())
    };
    let dismember_chance =
        dismember_base.wrapping_add(integer_setting(e, COMBAT_DISMEMBER_PART_CHANCE));
    if roll < explode_chance {
        e.mem.set_u8(explode, 1);
    } else if roll < dismember_chance {
        e.mem.set_u8(dismember, 1);
    }
    if target != 0 && (e.mem.u8(explode) != 0 || e.mem.u8(dismember) != 0) {
        let (explode_value, dismember_value) =
            match e.call(DISMEMBER_OVERRIDE, &args![target]).u32() {
                1 => (0, 1),
                2 => (1, 0),
                3 => (0, 0),
                _ => return,
            };
        e.mem.set_u8(explode, explode_value);
        e.mem.set_u8(dismember, dismember_value);
    }
}

// Typed from 00646f70
/// `CombatFormulas::GetVATSChanceToHit` (Xbox PDB, `cdecl`, 12 words): the chance (a fraction) that
/// an attack on `target` hits in V.A.T.S. A weapon that is not melee: 0 out of a fused
/// projectile's range; a thrown one by its range odds, the arm condition and the grenade skill; a
/// gun (0 beyond the range of one with flag 0x20) by its spread cone against the target's area and
/// the visible share; destructible and grenade targets as a percentage below 1 made 1. Melee: 100
/// within `fVATSMeleeMaxDistance`. Then the stealth bonus (the target's value 0x31 or the
/// shooter's 0x30 above 0, and the player's entry point 0x45 not above 0), at most
/// `fVATSMaxChance`, over 100. `log`, when not null, gets the exe's debug lines. The fourth and
/// fifth words are unused.
#[allow(clippy::too_many_arguments)]
pub fn vats_chance_to_hit(
    e: &mut Engine,
    shooter: u32,
    target: u32,
    weapon: u32,
    _unused_3: u32,
    _unused_4: u32,
    spread_bonus: f32,
    projectile: u32,
    ammo: u32,
    base_chance: f32,
    distance: f32,
    bound_size: f32,
    log: u32,
) -> f32 {
    let mut chance = 0.0;
    let destructible = target != 0
        && e.call(REFERENCE_FLAG_TEST, &args![target]).bool()
        && !e.vcall(target, SLOT_IS_ACTOR, &[]).bool();
    let grenade = e.vcall(target, SLOT_IS_GRENADE, &[]).bool();
    let target_owner = if target != 0 && e.vcall(target, SLOT_IS_ACTOR, &[]).bool() {
        actor_value_owner(target)
    } else {
        0
    };
    let mut base_value = if projectile != 0 {
        f64::from(e.call(PROJECTILE_BYTE, &args![projectile]).u8())
    } else if ammo != 0 {
        f64::from(typed_call!(
            crate::forms::FAMILY,
            0x0064_7730,
            crate::forms::impact_records::adjusted_form_byte(e, Ptr::new(ammo), false)
        ))
    } else {
        1.0
    };
    if grenade {
        base_value = 1.0;
    }
    if log != 0 && (destructible || grenade) {
        let grenade_text = if grenade {
            LOG_GRENADE_TARGET
        } else {
            EMPTY_TEXT
        };
        let destructible_text = if destructible {
            LOG_DESTRUCTIBLE_TARGET
        } else {
            EMPTY_TEXT
        };
        e.vcall(
            log,
            SLOT_LOG,
            &args![1u32, 3u32, LOG_TWO_TEXTS, destructible_text, grenade_text],
        );
    }
    let screen = store32(setting(e, VATS_SCREEN_PERCENT_FACTOR));
    let visible_share = store(f64::from(float_min(e, screen, 1.0)));
    let seen = x87_mul(visible_share, x87_m32(base_chance.to_bits()));
    let visible = store(x87_add(seen, x87_sub(1.0, visible_share)));
    let zero = double(e, DOUBLE_ZERO);
    let hundred = double(e, DOUBLE_HUNDRED);
    let distance_loaded = x87_load32(distance.to_bits());
    if weapon != 0 && !is_melee(e, weapon) {
        if typed_call!(
            crate::forms::FAMILY,
            0x0052_5ae0,
            crate::forms::methods::combat_formulas_get_arm_condition(
                e,
                Ptr::new(weapon),
                Ptr::new(shooter)
            )
        )
        .addr()
            != 0
        {
            let fused = typed_call!(
                crate::forms::FAMILY,
                0x0052_5ae0,
                crate::forms::methods::combat_formulas_get_arm_condition(
                    e,
                    Ptr::new(weapon),
                    Ptr::new(shooter)
                )
            )
            .addr();
            let height = typed_call!(
                game_update::FAMILY,
                0x0045_cd80,
                game_update::tes_settings::world_space_water_height(e, Ptr::new(fused))
            );
            if f64::from(height) != zero {
                if log != 0 {
                    log_line(e, log, LOG_OUT_OF_EXPLOSION_RANGE, &[]);
                }
                return 0.0;
            }
        }
        if e.call(WEAPON_IS_THROWN, &args![weapon]).bool() {
            let range = store(f64::from(typed_call!(
                crate::forms::FAMILY,
                0x0064_6f50,
                crate::forms::fields::combatformulas_read_f32_at_124(e, Ptr::new(weapon))
            )));
            let thrown_range = x87_mul(range, setting_operand(e, VATS_THROWN_WEAPON_RANGE_MULT));
            if distance_loaded > thrown_range {
                if log != 0 {
                    log_line(e, log, LOG_OUT_OF_THROWN_RANGE, &[]);
                }
                return 0.0;
            }
            let max_range = store(x87_mul(range, setting_operand(e, VATS_GRENADE_RANGE_MULT)));
            let gap = store(x87_sub(
                max_range,
                setting_operand(e, VATS_GRENADE_RANGE_MIN),
            ));
            let beyond = store32(x87_sub(
                distance_loaded,
                setting_operand(e, VATS_GRENADE_RANGE_MIN),
            ));
            let beyond = f64::from(float_max(e, beyond, 0.0));
            let odds = store(x87_sub(1.0, x87_div(beyond, gap)));
            let kind = if weapon != 0 {
                weapon_type(e, weapon)
            } else {
                0
            };
            let arms = typed_call!(
                crate::forms::FAMILY,
                0x0064_6880,
                crate::forms::entry_conditions::combatformulas_query_case(
                    e,
                    Ptr::new(shooter),
                    kind
                )
            );
            let arm = if f64::from(arms) <= zero {
                store(x87_sub(1.0, setting(e, CRIPPLED_ARM_1H_SPREAD_PENALTY)))
            } else {
                1.0
            };
            let skill = typed_call!(
                ai::FAMILY,
                0x008d_85e0,
                ai::actor_steps::word_15c(e, Ptr::new(weapon))
            );
            let skill = actor_value(e, shooter, skill);
            let skill_term = x87_div(
                x87_mul(setting(e, VATS_GRENADE_SKILL_FACTOR), skill),
                hundred,
            );
            let base = x87_sub(1.0, setting(e, VATS_SKILL_FACTOR));
            let skill_part = store(x87_mul(x87_add(base, skill_term), arm));
            let sum = x87_add(odds, skill_part);
            let sum = x87_mul(sum, setting_operand(e, VATS_GRENADE_CHANCE_MULT));
            chance = store(x87_mul(sum, hundred));
            if log != 0 {
                log_line(e, log, LOG_MOD_MAX_RANGE, &[max_range, gap, odds]);
                log_line(e, log, LOG_ARM_CONDITION, &[arm, skill_part, chance]);
            }
        } else {
            if e.call(WEAPON_IS_GUN_3_TO_9, &args![weapon]).bool()
                && typed_call!(
                    crate::forms::FAMILY,
                    0x0064_7790,
                    crate::forms::fields::combatformulas_test_bit_5_at_12c(e, Ptr::new(weapon))
                )
            {
                let range = typed_call!(
                    crate::forms::FAMILY,
                    0x0064_6f50,
                    crate::forms::fields::combatformulas_read_f32_at_124(e, Ptr::new(weapon))
                );
                if distance_loaded > f64::from(range) {
                    return 0.0;
                }
            }
            let mut spread_factor = 1.0;
            if e.call(WEAPON_IS_GUN_3_TO_9, &args![weapon]).bool() {
                let spread = e.call(WEAPON_SPREAD, &args![weapon, 0u32]).f64();
                spread_factor = store(x87_add(spread, x87_m32(spread_bonus.to_bits())));
            }
            let angle = x87_mul(spread_factor, setting_operand(e, VATS_SPREAD_MULT));
            let angle = store32(x87_mul(angle, double(e, DOUBLE_DEGREES_TO_RADIANS)));
            let tangent = e.call(TANGENT, &args![angle]).f64();
            let radius = store(x87_mul(tangent, x87_m32(distance.to_bits())));
            let area = store(x87_mul(x87_mul(radius, radius), double(e, DOUBLE_PI)));
            let bound = x87_load32(bound_size.to_bits());
            let mut target_area = store(x87_mul(
                x87_div(bound, double(e, DOUBLE_THREE)),
                x87_m32(bound_size.to_bits()),
            ));
            if grenade {
                target_area = store(setting(e, VATS_GRENADE_TARGET_AREA));
            } else {
                let diameter = x87_add(radius, radius);
                if bound > diameter {
                    let share = x87_div(diameter, x87_m32(bound_size.to_bits()));
                    target_area = store(x87_mul(share, target_area));
                }
                if destructible {
                    target_area = store(x87_mul(
                        target_area,
                        setting_operand(e, VATS_DESTRUCTIBLE_MULT),
                    ));
                }
            }
            let mut range_spread = 0.0;
            if area > zero {
                let maximum = store32(setting(e, VATS_RANGE_SPREAD_MAX));
                let ratio = store32(x87_div(target_area, area));
                range_spread = store(f64::from(float_min(e, ratio, maximum)));
            }
            let product = x87_mul(setting(e, VATS_HIT_CHANCE_MULT), visible);
            let product = x87_mul(x87_mul(product, range_spread), base_value);
            chance = store(product);
            if log != 0 {
                log_line(e, log, LOG_BOUND_SIZE, &[bound, base_value]);
                log_line(e, log, LOG_SPREAD_FACTOR, &[spread_factor, radius, area]);
                log_line(
                    e,
                    log,
                    LOG_TARGET_AREA,
                    &[target_area, range_spread, chance],
                );
            }
        }
        if destructible || grenade {
            chance = store(x87_mul(chance, hundred));
            if chance > zero && chance < double(e, DOUBLE_ONE) {
                chance = 1.0;
            }
            if log != 0 {
                log_line(e, log, LOG_GRENADE_CHANCE, &[chance]);
            }
        }
    } else if setting(e, VATS_MELEE_MAX_DISTANCE) >= distance_loaded {
        if log != 0 {
            log_line(e, log, LOG_MELEE_ASSUME_100, &[]);
        }
        chance = store(load(e, FLOAT_HUNDRED));
    } else if log != 0 {
        log_line(e, log, LOG_MELEE_OUT_OF_RANGE, &[]);
    }
    if target_owner != 0
        && (e.vcall(target_owner, SLOT_VALUE_INT, &args![0x31u32]).i32() > 0
            || e.vcall(shooter, SLOT_VALUE_INT, &args![0x30u32]).i32() > 0)
    {
        if log != 0 {
            let bonus = x87_mul(chance, setting_operand(e, VATS_STEALTH_MULT));
            log_line(e, log, LOG_STEALTH_BONUS, &[chance, bonus]);
        }
        let current_player = player(e);
        let perk = entry_point(e, 0x45, &[current_player], 0.0);
        if x87_load32(perk.to_bits()) <= zero {
            chance = store(x87_mul(chance, setting_operand(e, VATS_STEALTH_MULT)));
        }
    }
    let maximum = store32(setting(e, VATS_MAX_CHANCE));
    let limited = float_min(e, store32(chance), maximum);
    store32(x87_div(f64::from(limited), hundred))
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, engine_core::AbiFn)> {
    use engine_core::entry;
    vec![
        entry!(0x0064_4810, power_attack_roll(u32, f32, bool, bool, bool) -> bool),
        entry!(0x0064_4a70, dodge_decision(u32, bool, bool, f32, f32, bool, bool, u16) -> u16),
        entry!(0x0064_6cb0, two_handed(u32) -> bool),
        entry!(
            0x0064_6e50,
            dismember_roll(u32, u32, i32, i32, i32, bool, u32, u32)
        ),
        entry!(0x0064_6f70, vats_chance_to_hit(u32, u32, u32, u32, u32, f32, u32, u32, f32, f32, f32, u32) -> f32),
    ]
}
