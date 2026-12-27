//! The differential test of `CombatFormulas`' unit (`engine_typed::forms::combat_formulas`) against
//! its translation (`combatformulas.rs`).
//!
//! The natives the unit calls run as themselves: the unit's own (each function's callees in the
//! unit), the folded getters it borrows (`00408840`, `0040ebd0`, `00404010`, `0045cd80`,
//! `00525430`, `00566950`, `005f2370`, `005f2440`, `005f3780`, `00663b60`, `006b05d0`, `006ca4e0`,
//! `006d2c40`, `006d6d90`, `00798420`, `0084d030`, `008d85e0`, `00923000`, `00950a60` and the
//! actor's animation it reaches), the melee test, the settings' getters, `__RTDynamicCast` (over
//! RTTI records the world builds) and `_ftol2_sse`. The objects are zeroed blocks with the fields
//! each test sets and a vtable per class.
//!
//! What stands in: every callee with no native body (the combat style's and the weapon's getters,
//! the weapon's ammunition and its mod effects, the actor values, `rand` and `RandomFloat`,
//! `HandleEntryPoint`, the damage figure `00645380`, the clamps and the rounding, the tangent, the
//! dismemberment override, the animation lookups) and the wrapped family's `00525980`, `00525a90`,
//! `004bda70` and `00646d00`, each answering what the case holds, and the vtable slots (the actor
//! values by index, the rest a word or a float the case holds).
//!
//! The float code runs under both threads' control words (24-bit on main, 53-bit on the others):
//! the float tests' inputs (1 + 2^-23, 1/3, 0.1 and the sweeps) round differently at the two
//! precisions, so a sum or product done in plain `f64` or `f32` math shows on one of them.

#[path = "rtti/records.rs"]
mod rtti_records;

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::typed::leaf::LEAVES;
use engine_typed::ai::AI;
use engine_typed::animation::ANIMATION;
use engine_typed::crt::CRT;
use engine_typed::draw_f::DRAW_F;
use engine_typed::facegen::FACEGEN;
use engine_typed::forms::{combat_formulas as cf, FORMS};
use engine_typed::game_update::GAME_UPDATE;
use engine_typed::interface::INTERFACE;
use engine_typed::pathing::PATHING;
use engine_typed::scripts::SCRIPTS;
use rtti_records::Rtti;

/// Where the stand-ins find their answers.
const CONTROL: u32 = 0x0350_0000;
/// A stand-in's answer: the word (`EAX`) at its slot, the double (`ST0`) 8 bytes on.
const ANSWERS: u32 = CONTROL;
/// The vtable slots' answers: a word and a double each, by slot.
const SLOT_ANSWERS: u32 = CONTROL + 0x4000;
/// The actor values by index (doubles), and the integer ones (words).
const VALUES: u32 = CONTROL + 0x8000;
const INT_VALUES: u32 = CONTROL + 0x8800;
/// `rand`'s rolls in turn: the count handed out, then the rolls.
const ROLLS: u32 = CONTROL + 0x9000;
/// What `HandleEntryPoint` multiplies the float it updates by.
const ENTRY_FACTOR: u32 = CONTROL + 0x9100;
/// What the mod effect value test writes.
const MOD_VALUE: u32 = CONTROL + 0x9104;
/// The vtables, one per class (`VTABLES + 0x800 * class`, the locator in the word before).
const VTABLES: u32 = CONTROL + 0xa004;
const RTTI_AREA: u32 = 0x0351_0000;
/// Stand-in function addresses: every class's slot `s` holds `VT_FN + s`.
const VT_FN: u32 = 0x00ff_4000;

/// The classes: a plain object, an actor (a reference), its actor value owner (at +0xa4), a
/// reference that is no actor.
const PLAIN: u32 = 0;
const ACTOR: u32 = 1;
const OWNER: u32 = 2;
const CLASSES: u32 = 4;

// The type descriptors the casts name.
const TYPE_ACTOR_VALUE_OWNER: u32 = 0x0119_9c1c;
const TYPE_ACTOR: u32 = 0x0118_46d4;
const TYPE_REFERENCE: u32 = 0x0118_41cc;

// The exe's globals.
const PLAYER: u32 = 0x011d_ea3c;
const MELEE_SCALE: u32 = 0x011f_6394;
const WEAPON_TYPE_ANIMATIONS: u32 = 0x0118_a838;
const JAM_SETTINGS: u32 = 0x0119_b26c;
const RELOAD_JAM_SETTINGS: u32 = 0x0119_b2bc;

// The vtable slots.
const SLOT_VALUE_BASE: u32 = 0x4;
const SLOT_VALUE_INT: u32 = 0x8;
const SLOT_VALUE: u32 = 0xc;
const SLOT_DAMAGE: u32 = 0x10;
const SLOT_LOG: u32 = 0x14;
const SLOT_IS_ACTOR: u32 = 0x100;
const SLOT_AMMO: u32 = 0x188;
const SLOT_ANIMATION: u32 = 0x1b8;
const SLOT_IS_GRENADE: u32 = 0x224;

// The callees with no native body, each a stand-in answering its slot of `ANSWERS`.
const RANDOM: u32 = 0x0048_7f50;
const HANDLE_ENTRY_POINT: u32 = 0x005e_58f0;
const DAMAGE_FIGURE: u32 = 0x0064_5380;
const APPLY_PERK_ENTRY_FLOAT: u32 = 0x0059_a030;
const RANDOM_FLOAT: u32 = 0x0047_6b70;
const ROUND_FLOAT: u32 = 0x0047_6b20;
const CLAMP_INT: u32 = 0x0064_7ba0;
const CLAMP_UINT: u32 = 0x0064_7bd0;
const WEAPON_CURRENT_AMMO: u32 = 0x0052_5980;
const WEAPON_AMMO_OBJECT: u32 = 0x0052_5a90;
const WEAPON_PROJECTILES: u32 = 0x0052_5b20;
const WEAPON_FLAG_2: u32 = 0x0052_4b40;
const WEAPON_SPREAD: u32 = 0x0052_4b80;
const WEAPON_TYPE: u32 = 0x0044_6390;
const WEAPON_IS_GUN: u32 = 0x004c_0c30;
const WEAPON_IS_GUN_3_TO_9: u32 = 0x004c_0c60;
const WEAPON_IS_THROWN: u32 = 0x004c_0bf0;
const WEAPON_SKILL_REQUIREMENT: u32 = 0x008d_8160;
const WEAPON_FLOAT_8D1EB0: u32 = 0x008d_1eb0;
const WEAPON_FLOAT_821640: u32 = 0x0082_1640;
/// The weapon's speed, and the combat style's no-attack multiplier (one body).
const WEAPON_SPEED: u32 = 0x004e_4620;
const WEAPON_MOD_EFFECT_VALUE: u32 = 0x004b_cf60;
const WEAPON_CLIP_ROUNDS: u32 = 0x004f_e160;
const WEAPON_CLASS: u32 = 0x0052_2c80;
const ITEM_MOD_EFFECT_VALUE: u32 = 0x004b_d8d0;
const ITEM_HAS_MOD_EFFECT: u32 = 0x004b_da70;
const WEAPON_ATTACK_GROUP: u32 = 0x0051_e2a0;
const WEAPON_ATTACK_GROUP_2: u32 = 0x0051_f5f0;
const ANIMATIONS_FIND_GROUP: u32 = 0x0049_5740;
const ANIMATIONS_SEQUENCE: u32 = 0x0049_6500;
const AMMO_VALUE: u32 = 0x004f_d3c0;
const AMMO_FACTOR: u32 = 0x0064_79e0;
const PROJECTILE_BYTE: u32 = 0x005d_c980;
const ACTOR_AMMO: u32 = 0x008a_7f80;
const DISMEMBER_OVERRIDE: u32 = 0x008a_16b0;
const REFERENCE_FLAG_TEST: u32 = 0x0045_2370;
const TANGENT: u32 = 0x0057_dd70;
const ACTOR_VALUE: u32 = 0x0066_ef50;
const ACTOR_VALUE_INT: u32 = 0x0066_ef20;
const CONDITION_DAMAGE_FACTOR: u32 = 0x0064_6d00;
const STYLE_POWER_ATTACK_CHANCE: u32 = 0x0055_24b0;
const STYLE_BLOCK_SKILL_MULT: u32 = 0x0088_5d70;
const STYLE_BLOCK_DURING_ATTACK_MULT: u32 = 0x009a_5480;
const STYLE_BLOCK_NO_ATTACK_MULT: u32 = 0x004e_45e0;
const STYLE_ATTACK_HAND_BONUS: u32 = 0x0051_b8e0;
const STYLE_ATTACK_SKILL_BASE: u32 = 0x004e_4600;
const STYLE_ATTACK_SKILL_MULT: u32 = 0x0096_6a20;
const STYLE_DODGE_SPEED_BASE: u32 = 0x0099_e040;
const STYLE_DODGE_FATIGUE_BASE: u32 = 0x0048_ee50;
const STYLE_DODGE_NO_ATTACK_MULT: u32 = 0x009a_1260;
const STYLE_DODGE_BACK_DURING_ATTACK_MULT: u32 = 0x0045_36e0;
const STYLE_DODGE_BACK_NO_ATTACK_MULT: u32 = 0x0045_3700;
const STYLE_DODGE_FORWARD_ATTACKING_MULT: u32 = 0x0097_9260;
const STYLE_DODGE_FORWARD_NOT_ATTACKING_MULT: u32 = 0x0088_5bd0;

/// The stand-ins that answer their slot of `ANSWERS` and do nothing else.
const ANSWERED: &[u32] = &[
    DAMAGE_FIGURE,
    APPLY_PERK_ENTRY_FLOAT,
    RANDOM_FLOAT,
    WEAPON_CURRENT_AMMO,
    WEAPON_AMMO_OBJECT,
    WEAPON_PROJECTILES,
    WEAPON_FLAG_2,
    WEAPON_SPREAD,
    WEAPON_TYPE,
    WEAPON_IS_GUN,
    WEAPON_IS_GUN_3_TO_9,
    WEAPON_IS_THROWN,
    WEAPON_SKILL_REQUIREMENT,
    WEAPON_FLOAT_8D1EB0,
    WEAPON_FLOAT_821640,
    WEAPON_SPEED,
    WEAPON_MOD_EFFECT_VALUE,
    WEAPON_CLIP_ROUNDS,
    WEAPON_CLASS,
    ITEM_HAS_MOD_EFFECT,
    WEAPON_ATTACK_GROUP,
    WEAPON_ATTACK_GROUP_2,
    ANIMATIONS_FIND_GROUP,
    ANIMATIONS_SEQUENCE,
    AMMO_VALUE,
    AMMO_FACTOR,
    PROJECTILE_BYTE,
    ACTOR_AMMO,
    DISMEMBER_OVERRIDE,
    REFERENCE_FLAG_TEST,
    TANGENT,
    CONDITION_DAMAGE_FACTOR,
    STYLE_POWER_ATTACK_CHANCE,
    STYLE_BLOCK_SKILL_MULT,
    STYLE_BLOCK_DURING_ATTACK_MULT,
    STYLE_BLOCK_NO_ATTACK_MULT,
    STYLE_ATTACK_HAND_BONUS,
    STYLE_ATTACK_SKILL_BASE,
    STYLE_ATTACK_SKILL_MULT,
    STYLE_DODGE_SPEED_BASE,
    STYLE_DODGE_FATIGUE_BASE,
    STYLE_DODGE_NO_ATTACK_MULT,
    STYLE_DODGE_BACK_DURING_ATTACK_MULT,
    STYLE_DODGE_BACK_NO_ATTACK_MULT,
    STYLE_DODGE_FORWARD_ATTACKING_MULT,
    STYLE_DODGE_FORWARD_NOT_ATTACKING_MULT,
];

/// The settings the unit reads (their value at +4) and what this test gives each: values a
/// product or sum of which rounds differently at 24 and 53 bits.
const SETTINGS: &[(u32, f32)] = &[
    (0x011c_e064, 0.1),    // fKnockdownAgilMult
    (0x011c_e10c, 95.0),   // fVATSMaxChance
    (0x011c_e2c0, 1.1),    // fDamageWeaponMult
    (0x011c_e448, 0.3),    // fAIMeleeWeaponMult
    (0x011c_e534, 0.15),   // fWeapStrengthReqPenalty
    (0x011c_e60c, 1.7),    // fCrippledArmsOneHandedSpreadPenalty
    (0x011c_e660, 2.25),   // fKnockbackAgilBase
    (0x011c_e678, 1.3),    // fDamagePowerAttackBonus
    (0x011c_e6fc, 1.9),    // fVATSDestructibleMult
    (0x011c_e78c, 0.7),    // fKnockdownAgilBase
    (0x011c_e808, 0.6),    // fKnockdownChance
    (0x011c_e830, 3.3),    // fRunningSpreadPenalty
    (0x011c_e840, 7.1),    // fBlockSkillBase
    (0x011c_e99c, 0.35),   // fVATSSkillFactor
    (0x011c_ea68, 0.45),   // fKnockbackAgilMult
    (0x011c_eb20, 13.7),   // fVATSGrenadeTargetArea
    (0x011c_eb8c, 0.9),    // fMinGunSpreadValue
    (0x011c_ebc8, 10.1),   // fKnockdownCurrentHealthThreshold
    (0x011c_ec70, 0.7),    // fAIMeleeHandMult
    (0x011c_ec88, 0.01),   // fArrowGravityMult
    (0x011c_ecd0, 0.05),   // fKnockdownDamageMult
    (0x011c_ece8, 0.55),   // fDamageSkillBase
    (0x011c_ed00, 1.15),   // fVATSGrenadeRangeMult
    (0x011c_edd0, 2.1),    // fUnaimedSpreadPenalty
    (0x011c_ee54, 1.45),   // fVATSStealthMult
    (0x011c_eecc, 0.3),    // fKnockdownDamageBase
    (0x011c_ef38, 2.7),    // fCrippledArmsTwoHandedSpreadPenalty
    (0x011c_ef80, 1.35),   // fVATSThrownWeaponRangeMult
    (0x011c_f008, 1.3),    // fCrippledArmTwoHandedSpreadPenalty
    (0x011c_f044, 0.7),    // fArrowGravityBase
    (0x011c_f068, 0.65),   // fCrippledArmOneHandedSpreadPenalty
    (0x011c_f0fc, 0.15),   // fDamageToArmorPercentage
    (0x011c_f1a4, 30.3),   // fKnockdownBaseHealthThreshold
    (0x011c_f258, 0.3),    // fBlockScoreNoShieldMult
    (0x011c_f288, 1.1),    // fAIDodgeFavorLeftRightMult
    (0x011c_f350, 0.45),   // fDamageSkillMult
    (0x011c_f504, 0.95),   // fVATSHitChanceMult
    (0x011c_f528, 0.4),    // fVATSGrenadeSkillFactor
    (0x011c_f618, 10.1),   // fDeathForceDamageMin
    (0x011c_f624, 77.7),   // fDeathForceRangedDamageMax
    (0x011c_f648, 1.1),    // fStandingSpreadPenalty
    (0x011c_f654, 1.7),    // fWalkingSpreadPenalty
    (0x011c_f678, 150.0),  // fVATSMeleeMaxDistance
    (0x011c_f724, 300.3),  // fDeathForceForceMin
    (0x011c_f7f8, 0.3),    // fWobbleToSkillConversion
    (0x011c_f84c, 1.3),    // fCombatDistance
    (0x011c_f8bc, 0.85),   // fVATSGrenadeChanceMult
    (0x011c_f8f8, 0.7),    // fAIDodgeDecisionBase
    (0x011c_f950, 900.9),  // fDeathForceRangedForceMax
    (0x011c_f9bc, 0.1),    // fKnockbackDamageBase
    (0x011c_fa1c, 0.3),    // fKnockbackDamageMult
    (0x011c_fab0, 0.7),    // fVATSScreenPercentFactor
    (0x011c_faec, 0.35),   // fDamageArmConditionMult
    (0x011c_fb9c, 1100.1), // fDeathForceForceMax
    (0x011c_fba8, 100.3),  // fVATSGrenadeRangeMin
    (0x011c_fcb0, 0.65),   // fDamageArmConditionBase
    (0x011c_fd04, 200.2),  // fDeathForceRangedForceMin
    (0x011c_fd58, 5.1),    // fDeathForceRangedDamageMin
    (0x011c_fd8c, 0.3),    // fBlockSkillMult
    (0x011c_fdf0, 0.9),    // fArrowWeakGravity
    (0x011c_fe08, 1.25),   // fVATSSpreadMult
    (0x011c_fe50, 0.95),   // fVATSRangeSpreadMax
    (0x011c_fe74, 99.9),   // fDeathForceDamageMax
];
/// The integer settings (`iCombatExplodePartChance`, `iCombatDismemberPartChance`).
const INT_SETTINGS: &[(u32, i32)] = &[(0x011c_e2fc, 25), (0x011c_f2ec, 60)];
/// The jam tables' settings: ten each, every one with its value at +4.
const JAM_SETTING_OBJECTS: u32 = 0x011c_c000;

/// The exe's doubles and floats the unit reads.
const DOUBLES: &[(u32, f64)] = &[
    (0x0101_2060, 0.0),
    (0x0101_2070, 1.0),
    (0x0101_1588, 0.5),
    (0x0101_1590, 2.0),
    (0x0102_1928, 3.0),
    (0x0102_0758, 10.0),
    (0x0101_7a40, 100.0),
    (0x0101_7b70, 1000.0),
    (0x0102_f078, 10000.0),
    (0x0101_6ff0, 1.5),
    (0x0103_57a0, 49.0),
    (0x0101_6408, 0.01f32 as f64),
    (0x0103_c7c8, 0.05f32 as f64),
    (0x0101_ff40, std::f32::consts::PI as f64),
    (0x0102_3128, (std::f32::consts::PI / 180.0) as f64),
    (0x0105_1678, 1.3),
];
const FLOAT_HUNDRED: u32 = 0x0101_6410;
const FLOAT_QUARTER: u32 = 0x0101_622c;

/// The one-line bodies the natives do in place, which the translations call.
const IN_PLACE: &[u32] = &[
    0x0040_3e20, // a float setting's value
    0x0043_d4d0, // an integer setting's value
    0x0040_1170, // the form type
    0x00ec_75b1, // `_isnan`, which the animation group's time getter (`005f3780`) tests in place
];

/// The families the unit's calls reach.
fn families(d: Diff) -> Diff {
    d.family_with_doubles(&FORMS)
        .family(&LEAVES)
        .family(&CRT)
        .family(&DRAW_F)
        .family_with_doubles(&AI)
        .family_with_doubles(&ANIMATION)
        .family(&FACEGEN)
        .family(&GAME_UPDATE)
        .family(&INTERFACE)
        .family(&PATHING)
        .family_with_doubles(&SCRIPTS)
        .ignore_calls(IN_PLACE)
}

trait Unit {
    fn unit(self) -> Diff;
}

impl Unit for Diff {
    fn unit(self) -> Diff {
        families(self)
    }
}

fn answer_at(addr: u32) -> u32 {
    let slot = ANSWERED
        .iter()
        .chain(&[
            RANDOM,
            HANDLE_ENTRY_POINT,
            ITEM_MOD_EFFECT_VALUE,
            ACTOR_VALUE,
        ])
        .position(|&a| a == addr)
        .expect("a stand-in's address") as u32;
    ANSWERS + 0x10 * slot
}

/// Sets the word (`EAX`) and the double (`ST0`) the stand-in at `addr` answers.
fn set_answer(e: &mut Engine, addr: u32, word: u32, st0: f64) {
    e.mem.set_u32(answer_at(addr), word);
    e.mem.set_f64(answer_at(addr) + 8, st0);
}

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn answered<const A: u32>(e: &mut Engine, _: &[u32]) -> Ret {
    Ret {
        eax: e.mem.u32(answer_at(A)),
        st0: e.mem.f64(answer_at(A) + 8),
        ..Ret::default()
    }
}

macro_rules! register_answered {
    ($e:expr, $($addr:expr),* $(,)?) => {
        $( $e.register($addr, answered::<{ $addr }>); )*
    };
}

fn slot_answered<const S: u32>(e: &mut Engine, _: &[u32]) -> Ret {
    Ret {
        eax: e.mem.u32(SLOT_ANSWERS + 4 * S),
        st0: e.mem.f64(SLOT_ANSWERS + 0x2000 + 8 * S),
        ..Ret::default()
    }
}

/// Sets the word and the double vtable slot `slot` answers.
fn set_slot(e: &mut Engine, slot: u32, word: u32, st0: f64) {
    e.mem.set_u32(SLOT_ANSWERS + 4 * slot, word);
    e.mem.set_f64(SLOT_ANSWERS + 0x2000 + 8 * slot, st0);
}

/// An actor value by its index (the word after `this`), as a double.
fn value_of(e: &mut Engine, a: &[u32]) -> Ret {
    Ret {
        st0: e.mem.f64(VALUES + 8 * (a[1] & 0xff)),
        ..Ret::default()
    }
}

/// An integer actor value by its index.
fn int_value_of(e: &mut Engine, a: &[u32]) -> Ret {
    ret(e.mem.u32(INT_VALUES + 4 * (a[1] & 0xff)))
}

fn vtable(class: u32) -> u32 {
    VTABLES + 0x800 * class
}

/// A zeroed object of `class` of `size` bytes.
fn object(e: &mut Engine, class: u32, size: u32) -> u32 {
    let o = e.mem.alloc(size);
    e.mem.set_u32(o, vtable(class));
    o
}

/// An actor: a reference with its actor value owner at +0xa4, form type `0x3b`.
fn actor(e: &mut Engine) -> u32 {
    let a = object(e, ACTOR, 0x700);
    e.mem.set_u8(a + 4, 0x3b);
    e.mem.set_u32(a + 0xa4, vtable(OWNER));
    a
}

/// A weapon (`TESObjectWEAP`): its `eType` byte (+0xf4), the flags at +0x100 and +0x12c, the
/// projectile count (+0x11c), range (+0x124), attack speed (+0x130), skill (+0x15c) and grouping
/// (+0x19c); its damage component (+0x9c) has the plain vtable, whose slot 0x10 answers.
fn weapon(e: &mut Engine, kind: u32, flags: u32, flags_12c: u32) -> u32 {
    let w = object(e, PLAIN, 0x200);
    e.mem.set_u8(w + 4, 0x28);
    e.mem.set_u32(w + 0x9c, vtable(PLAIN));
    e.mem.set_u8(w + 0xf4, kind as u8);
    e.mem.set_u32(w + 0x100, flags);
    e.mem.set_u8(w + 0x11c, 3);
    e.mem.set_f32(w + 0x124, 1.1);
    e.mem.set_u32(w + 0x12c, flags_12c);
    e.mem.set_f32(w + 0x130, 1.3);
    e.mem.set_u32(w + 0x15c, 0x26);
    e.mem.set_u32(w + 0x19c, 7);
    w
}

/// A combat style's data: the fields its getters read (the dodge and block chances, the bonuses
/// and multipliers), with `first` and `second` in the floats the scores add and multiply.
fn style(e: &mut Engine, first: f32, second: f32) -> u32 {
    let s = e.mem.alloc(0x120);
    e.mem.set_i8(s + 0x58, 30);
    e.mem.set_i8(s + 0x59, 55);
    e.mem.set_i8(s + 0x7c, 20);
    e.mem.set_i8(s + 0x7d, 15);
    e.mem.set_f32(s + 0x80, first);
    e.mem.set_f32(s + 0x84, second);
    e.mem.set_f32(s + 0x90, first);
    e.mem.set_f32(s + 0x94, second);
    e.mem.set_f32(s + 0xb4, second);
    e.mem.set_f32(s + 0xc4, first);
    e.mem.set_f32(s + 0xe0, second);
    e.mem.set_f32(s + 0xf4, first);
    e.mem.set_f32(s + 0xfc, second);
    e.mem.set_f32(s + 0x100, first);
    e.mem.set_f32(s + 0x104, second);
    s
}

/// The globals, the vtables and their RTTI records, the player and the stand-ins.
fn world(e: &mut Engine) {
    e.map(CONTROL, 0xe000);
    for page in [
        0x0101_1000,
        0x0101_2000,
        0x0101_6000,
        0x0101_7000,
        0x0101_f000,
        0x0102_0000,
        0x0102_1000,
        0x0102_3000,
        0x0102_f000,
        0x0103_5000,
        0x0103_c000,
        0x0105_1000,
        0x0118_a000,
        0x0119_b000,
        0x011c_c000,
        0x011d_e000,
        0x011f_2000,
        0x011f_6000,
    ] {
        e.map(page, 0x1000);
    }
    e.map(0x011c_e000, 0x2000);
    for &(addr, value) in DOUBLES {
        e.mem.set_f64(addr, value);
    }
    e.mem.set_f32(FLOAT_HUNDRED, 100.0);
    e.mem.set_f32(FLOAT_QUARTER, 0.25);
    for &(setting, value) in SETTINGS {
        e.mem.set_f32(setting + 4, value);
    }
    for &(setting, value) in INT_SETTINGS {
        e.mem.set_i32(setting + 4, value);
    }
    // The jam tables: ten setting objects each, the n-th's value n / 10 + 0.1.
    for (table, base) in [(JAM_SETTINGS, 0), (RELOAD_JAM_SETTINGS, 10)] {
        for i in 0..10u32 {
            let setting = JAM_SETTING_OBJECTS + 8 * (base + i);
            e.mem.set_u32(table + 4 * i, setting);
            e.mem.set_f32(setting + 4, (base + i) as f32 / 10.0 + 0.1);
        }
    }
    e.mem.set_f32(MELEE_SCALE + 0xc, 1.1);
    for kind in 0..12 {
        e.mem.set_u32(WEAPON_TYPE_ANIMATIONS + 4 * kind, kind + 1);
    }

    // The vtables and their RTTI records: an actor casts to an actor and a reference, its owner
    // (at +0xa4) to the actor, a reference to a reference.
    Rtti::name_types(e, &[TYPE_ACTOR_VALUE_OWNER, TYPE_ACTOR, TYPE_REFERENCE]);
    let mut rtti = Rtti::new(e, RTTI_AREA, 0x1000);
    let back = 0u32.wrapping_sub(0xa4);
    let finds: [&[(u32, u32)]; CLASSES as usize] = [
        &[],
        &[(TYPE_ACTOR, 0), (TYPE_REFERENCE, 0)],
        &[(TYPE_ACTOR, back), (TYPE_REFERENCE, back)],
        &[(TYPE_REFERENCE, 0)],
    ];
    for class in 0..CLASSES {
        let locator = rtti.class(e, finds[class as usize], &[TYPE_ACTOR_VALUE_OWNER]);
        Rtti::give(e, vtable(class), locator);
        for slot in (0..0x7f0).step_by(4) {
            e.mem.set_u32(vtable(class) + slot, VT_FN + slot);
        }
    }
    e.register(VT_FN + SLOT_VALUE_BASE, value_of);
    e.register(VT_FN + SLOT_VALUE_INT, int_value_of);
    e.register(VT_FN + SLOT_VALUE, value_of);
    e.register(VT_FN + SLOT_DAMAGE, slot_answered::<SLOT_DAMAGE>);
    e.register(VT_FN + SLOT_LOG, slot_answered::<SLOT_LOG>);
    e.register(VT_FN + SLOT_IS_ACTOR, slot_answered::<SLOT_IS_ACTOR>);
    e.register(VT_FN + SLOT_AMMO, slot_answered::<SLOT_AMMO>);
    e.register(VT_FN + SLOT_ANIMATION, slot_answered::<SLOT_ANIMATION>);
    e.register(VT_FN + SLOT_IS_GRENADE, slot_answered::<SLOT_IS_GRENADE>);
    set_slot(e, SLOT_DAMAGE, 31, 0.0);

    // The actor values: index n is n / 3 + 1.1 (doubles), the integer ones n * 3 + 5.
    for i in 0..0x80u32 {
        e.mem.set_f64(VALUES + 8 * i, f64::from(i) / 3.0 + 1.1);
        e.mem.set_u32(INT_VALUES + 4 * i, i * 3 + 5);
    }

    register_answered!(
        e,
        DAMAGE_FIGURE,
        APPLY_PERK_ENTRY_FLOAT,
        RANDOM_FLOAT,
        WEAPON_CURRENT_AMMO,
        WEAPON_AMMO_OBJECT,
        WEAPON_PROJECTILES,
        WEAPON_FLAG_2,
        WEAPON_SPREAD,
        WEAPON_TYPE,
        WEAPON_IS_GUN,
        WEAPON_IS_GUN_3_TO_9,
        WEAPON_IS_THROWN,
        WEAPON_SKILL_REQUIREMENT,
        WEAPON_FLOAT_8D1EB0,
        WEAPON_FLOAT_821640,
        WEAPON_SPEED,
        WEAPON_MOD_EFFECT_VALUE,
        WEAPON_CLIP_ROUNDS,
        WEAPON_CLASS,
        ITEM_HAS_MOD_EFFECT,
        WEAPON_ATTACK_GROUP,
        WEAPON_ATTACK_GROUP_2,
        ANIMATIONS_FIND_GROUP,
        ANIMATIONS_SEQUENCE,
        AMMO_VALUE,
        AMMO_FACTOR,
        PROJECTILE_BYTE,
        ACTOR_AMMO,
        DISMEMBER_OVERRIDE,
        REFERENCE_FLAG_TEST,
        TANGENT,
        CONDITION_DAMAGE_FACTOR,
        STYLE_POWER_ATTACK_CHANCE,
        STYLE_BLOCK_SKILL_MULT,
        STYLE_BLOCK_DURING_ATTACK_MULT,
        STYLE_BLOCK_NO_ATTACK_MULT,
        STYLE_ATTACK_HAND_BONUS,
        STYLE_ATTACK_SKILL_BASE,
        STYLE_ATTACK_SKILL_MULT,
        STYLE_DODGE_SPEED_BASE,
        STYLE_DODGE_FATIGUE_BASE,
        STYLE_DODGE_NO_ATTACK_MULT,
        STYLE_DODGE_BACK_DURING_ATTACK_MULT,
        STYLE_DODGE_BACK_NO_ATTACK_MULT,
        STYLE_DODGE_FORWARD_ATTACKING_MULT,
        STYLE_DODGE_FORWARD_NOT_ATTACKING_MULT,
    );
    // The style's float getters answer values that round: 1 + 2^-23 and 1/3 and their kin.
    for (i, &addr) in [
        STYLE_BLOCK_SKILL_MULT,
        STYLE_BLOCK_DURING_ATTACK_MULT,
        STYLE_BLOCK_NO_ATTACK_MULT,
        STYLE_ATTACK_HAND_BONUS,
        STYLE_ATTACK_SKILL_BASE,
        STYLE_ATTACK_SKILL_MULT,
        STYLE_DODGE_SPEED_BASE,
        STYLE_DODGE_FATIGUE_BASE,
        STYLE_DODGE_NO_ATTACK_MULT,
        STYLE_DODGE_BACK_DURING_ATTACK_MULT,
        STYLE_DODGE_BACK_NO_ATTACK_MULT,
        STYLE_DODGE_FORWARD_ATTACKING_MULT,
        STYLE_DODGE_FORWARD_NOT_ATTACKING_MULT,
    ]
    .iter()
    .enumerate()
    {
        let value = f64::from(f32::from_bits(0x3f80_0001)) + i as f64 / 3.0;
        set_answer(e, addr, 0, f64::from(value as f32));
    }
    set_answer(e, STYLE_POWER_ATTACK_CHANCE, 40, 0.0);
    set_answer(e, WEAPON_SPEED, 0, f64::from(1.1f32));
    set_answer(e, WEAPON_FLOAT_821640, 0, f64::from(0.7f32));
    set_answer(e, WEAPON_FLOAT_8D1EB0, 0, f64::from(1.3f32));
    set_answer(e, WEAPON_SPREAD, 0, f64::from(0.3f32));
    set_answer(e, WEAPON_MOD_EFFECT_VALUE, 0, f64::from(2.7f32));
    set_answer(e, WEAPON_PROJECTILES, 3, 0.0);
    set_answer(e, WEAPON_CLIP_ROUNDS, 7, 0.0);
    set_answer(e, WEAPON_SKILL_REQUIREMENT, 75, 0.0);
    set_answer(e, AMMO_FACTOR, 0, f64::from(1.1f32));
    set_answer(e, CONDITION_DAMAGE_FACTOR, 0, f64::from(0.9f32));
    set_answer(e, APPLY_PERK_ENTRY_FLOAT, 0, f64::from(13.1f32));
    set_answer(e, DAMAGE_FIGURE, 0, f64::from(33.3f32));
    set_answer(e, TANGENT, 0, f64::from(0.1f32));
    set_answer(e, RANDOM_FLOAT, 0, f64::from(0.4f32));
    set_answer(e, ANIMATIONS_FIND_GROUP, 0x1234, 0.0);

    // `rand` hands out the rolls in turn (17, 93, 2, 58, 41 and on).
    e.register(RANDOM, |e, _| {
        let n = e.mem.u32(ROLLS);
        e.mem.set_u32(ROLLS, n + 1);
        ret(e.mem.u32(ROLLS + 4 + 4 * (n % 0x30)))
    });
    for i in 0..0x30u32 {
        e.mem.set_u32(
            ROLLS + 4 + 4 * i,
            [17, 93, 2, 58, 41, 999, 0, 77][i as usize % 8] + i,
        );
    }
    // `HandleEntryPoint(entry, forms.., &value)`: the float behind its last word times the factor.
    e.register(HANDLE_ENTRY_POINT, |e, a| {
        let at = a[a.len() - 1];
        let value = e.mem.f32(at) * e.mem.f32(ENTRY_FACTOR);
        e.mem.set_f32(at, value);
        Ret::default()
    });
    e.mem.set_f32(ENTRY_FACTOR, 1.25);
    // The inventory entry's mod effect value: writes its float through the third word.
    e.register(ITEM_MOD_EFFECT_VALUE, |e, a| {
        let value = e.mem.u32(MOD_VALUE);
        e.mem.set_u32(a[2], value);
        ret(1)
    });
    e.mem.set_f32(MOD_VALUE, 0.3);
    e.register(ACTOR_VALUE, value_of);
    e.register(ACTOR_VALUE_INT, int_value_of);
    // The clamps of the word behind the pointer, and the rounding of a float.
    e.register(CLAMP_INT, |e, a| {
        let value = e.mem.i32(a[0]).clamp(a[1] as i32, a[2] as i32);
        e.mem.set_i32(a[0], value);
        Ret::default()
    });
    e.register(CLAMP_UINT, |e, a| {
        let value = e.mem.u32(a[0]).clamp(a[1], a[2]);
        e.mem.set_u32(a[0], value);
        Ret::default()
    });
    e.register(ROUND_FLOAT, |_, a| Ret {
        st0: f64::from(f32::from_bits(a[0]).round()),
        ..Ret::default()
    });

    // The player: an actor without a process.
    let player = actor(e);
    e.mem.set_u32(PLAYER, player);
}

/// The word of a setup's float, swept (`Input::F32`) or listed by its bits (`Input::Of`).
fn bits(case: &Case, i: usize) -> u32 {
    case.words()[i]
}

#[test]
fn power_attack_roll() {
    // The style's chance: 0, 100 and over, and between (the roll decides).
    Diff::new(entry!(
        0x0064_4810,
        cf::power_attack_roll(u32, f32, bool, bool, bool) -> bool
    ))
    .unit()
    .inputs(&[
        Input::Of(&[0, 40, 100, 0x81, 75]),
        Input::F32,
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Of(&[0, 1, 3]),
    ])
    .setup(|e, case| {
        world(e);
        set_answer(e, STYLE_POWER_ATTACK_CHANCE, case.word(0), 0.0);
        e.mem.set_u32(ROLLS, case.word(5));
        let s = style(e, 0.3, 1.1);
        vec![s, bits(case, 1), case.word(2), case.word(3), case.word(4)]
    })
    .run()
    .assert_same();
}

#[test]
fn dodge_decision() {
    // The rolls from each start of the queue, the masks, both distances' orders.
    Diff::new(entry!(
        0x0064_4a70,
        cf::dodge_decision(u32, bool, bool, f32, f32, bool, bool, u16) -> u16
    ))
    .unit()
    .inputs(&[
        Input::Flag,
        Input::Flag,
        // 0x3fc0_0002 is 0x3f80_0001 * 1.5 rounded to 24 bits (to even), but not to 53.
        Input::Of(&[0x3f80_0000, 0x4120_0000, 0x7fc0_0000, 0x3fc0_0002]),
        Input::Of(&[0x3f80_0001, 0x4000_0000, 0x4040_0000]),
        Input::Flag,
        Input::Flag,
        Input::Of(&[0, 1, 2, 4, 8, 0xc, 0xf]),
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8]),
    ])
    .max_cases(12_096)
    .setup(|e, case| {
        world(e);
        e.mem.set_u32(ROLLS, case.word(7));
        // The extra start makes the fourth roll pass and the fifth hit the cutoff.
        if case.word(7) == 8 {
            e.mem.set_u32(ROLLS + 4 + 4 * 11, 0);
            e.mem.set_u32(ROLLS + 4 + 4 * 12, 49);
        }
        let s = style(e, 0.3, 1.1);
        vec![
            s,
            case.word(0),
            case.word(1),
            case.word(2),
            case.word(3),
            case.word(4),
            case.word(5),
            case.word(6),
        ]
    })
    .run()
    .assert_same();
}

/// The weapon types and the flags at +0x12c the weapon getters of one field or flag each read.
const WEAPON_KINDS_AND_FLAGS: &[Input] = &[
    Input::Of(&[0, 1, 2, 3, 5, 6, 7, 8, 9, 10, 0xfe]),
    Input::Of(&[0, 0x20, 0x40, 0xffff_ffbf]),
];

/// A weapon of the case's type and flags at +0x12c, its range a NaN that moves with the flags.
fn weapon_of_kind(e: &mut Engine, case: &Case) -> Vec<u32> {
    world(e);
    let w = weapon(e, case.word(0), 0, case.word(1));
    e.mem
        .set_u32(w + 0x124, 0x7fa0_0001u32.wrapping_add(case.word(1)));
    vec![w]
}

#[test]
fn weapon_flags() {
    Diff::new(entry!(0x0064_6cb0, cf::two_handed(u32) -> bool))
        .unit()
        .inputs(WEAPON_KINDS_AND_FLAGS)
        .setup(weapon_of_kind)
        .run()
        .assert_same();
}

#[test]
fn dismember_roll() {
    Diff::new(entry!(
        0x0064_6e50,
        cf::dismember_roll(u32, u32, i32, i32, i32, bool, u32, u32)
    ))
    .unit()
    .inputs(&[
        Input::Flag,
        Input::Of(&[0, 30, 100]),
        Input::Of(&[0, 20, 0xffff_ffc4]),
        Input::Of(&[0, 15]),
        Input::Flag,
        Input::Of(&[0, 1, 2, 3, 4]),
        Input::Of(&[0, 2, 4]),
    ])
    .max_cases(2048)
    .setup(|e, case| {
        world(e);
        let target = if case.word(0) != 0 { actor(e) } else { 0 };
        set_answer(e, DISMEMBER_OVERRIDE, case.word(5), 0.0);
        e.mem.set_u32(ROLLS, case.word(6));
        let out = e.mem.alloc(8);
        e.mem.set_u32(out, 0x0101_0101);
        vec![
            0,
            target,
            case.word(1),
            case.word(2),
            case.word(3),
            case.word(4),
            out,
            out + 4,
        ]
    })
    .run()
    .assert_same();
}

/// A V.A.T.S. log: an object whose slot 0x14 prints.
fn vats_log(e: &mut Engine) -> u32 {
    object(e, PLAIN, 0x20)
}

#[test]
fn vats_chance_to_hit() {
    // Melee and guns and thrown weapons; the target an actor, a destructible or a grenade; a
    // projectile, ammunition or neither; the range limits; the log or none; the stealth bonus.
    Diff::new(entry!(
        0x0064_6f70,
        cf::vats_chance_to_hit(u32, u32, u32, u32, u32, f32, u32, u32, f32, f32, f32, u32) -> f32
    ))
    .unit()
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2]),
        Input::Flag,
        Input::Of(&[0x4120_0000, 0x447a_0000, 0x3f80_0001]),
        Input::Of(&[0x3eaa_aaab, 0x4120_0000]),
        Input::Flag,
        Input::Flag,
    ])
    .max_cases(4096)
    .setup(|e, case| {
        world(e);
        let shooter = actor(e);
        // The weapon: none (melee by the hand), melee, a gun with its range flag, a thrown one.
        let w = match case.word(0) {
            0 => 0,
            1 => weapon(e, 1, 0, 0),
            2 => weapon(e, 4, 0, 0x20),
            _ => weapon(e, 10, 0, 0),
        };
        set_answer(e, WEAPON_TYPE, 3, 0.0);
        set_answer(e, WEAPON_IS_THROWN, u32::from(case.word(0) == 3), 0.0);
        set_answer(e, WEAPON_IS_GUN_3_TO_9, u32::from(case.word(0) == 2), 0.0);
        // The target: an actor, a destructible reference, a grenade.
        let target = actor(e);
        set_slot(e, SLOT_IS_ACTOR, u32::from(case.word(1) == 0), 0.0);
        set_slot(e, SLOT_IS_GRENADE, u32::from(case.word(1) == 2), 0.0);
        set_answer(e, REFERENCE_FLAG_TEST, u32::from(case.word(1) == 1), 0.0);
        let projectile = if case.word(2) == 1 {
            e.mem.alloc(0x10)
        } else {
            0
        };
        let ammo = if case.word(2) == 2 {
            weapon(e, 3, 0, 0)
        } else {
            0
        };
        set_answer(e, PROJECTILE_BYTE, 2, 0.0);
        let fused = e.mem.alloc(0x100);
        e.mem
            .set_f32(fused + 0x7c, if case.word(3) != 0 { 1.5 } else { 0.0 });
        set_answer(e, WEAPON_AMMO_OBJECT, fused * case.word(6), 0.0);
        let log = if case.word(7) != 0 { vats_log(e) } else { 0 };
        e.mem.set_u32(INT_VALUES + 4 * 0x31, case.word(6));
        vec![
            shooter + 0xa4,
            target,
            w,
            0,
            0,
            0x3dcc_cccd,
            projectile,
            ammo,
            0x3f80_0001,
            case.word(4),
            case.word(5),
            log,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn vats_weapon_range_limits() {
    // At 006471c4 (thrown) and 006473a4 (gun), equality stays in range.
    // 128 * 1.35f32 is exact. 131 * 1.35f32 rounds up at 24 bits, so at that
    // rounded distance the 53-bit comparison should reject the throw.
    Diff::new(entry!(
        0x0064_6f70,
        cf::vats_chance_to_hit(u32, u32, u32, u32, u32, f32, u32, u32, f32, f32, f32, u32) -> f32
    ))
    .unit()
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        world(e);
        let shooter = actor(e);
        let target = actor(e);
        set_slot(e, SLOT_IS_ACTOR, 1, 0.0);
        let thrown = case.word(0) != 0;
        let w = weapon(e, if thrown { 10 } else { 4 }, 0, 0x20);
        set_answer(e, WEAPON_IS_THROWN, u32::from(thrown), 0.0);
        set_answer(e, WEAPON_IS_GUN_3_TO_9, u32::from(!thrown), 0.0);
        let range = if case.word(0) == 2 { 131.0 } else { 128.0 };
        e.mem.set_f32(w + 0x124, range);
        let multiplier = e.mem.f32(0x011c_ef80 + 4); // fVATSThrownWeaponRangeMult
        let limit = if thrown { range * multiplier } else { range };
        let distance = limit.to_bits() - 1 + case.word(1);
        vec![
            shooter + 0xa4,
            target,
            w,
            0,
            0,
            0,
            0,
            0,
            1.0f32.to_bits(),
            distance,
            10.0f32.to_bits(),
            vats_log(e),
        ]
    })
    .run()
    .assert_same();
}
