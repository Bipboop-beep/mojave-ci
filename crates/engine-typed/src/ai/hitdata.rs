use engine_core::prelude::*;
use engine_core::types::BSSimpleArray;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `HitData` (Xbox PDB), 0x64 bytes on PC as on the Xbox (the offsets below are the ones the
    /// PC code uses).
    pub struct HitData: 0x64 {
        /// `pAggressor` (Xbox PDB): `Actor *`.
        0x00 pAggressor: u32,
        /// `pTarget` (Xbox PDB): `Actor *`.
        0x04 pTarget: u32,
        /// `pSourceRef` (Xbox PDB): `TESObjectREFR *` (the explosion, for explosion hits).
        0x08 pSourceRef: u32,
        /// `eAttackSkill` (Xbox PDB): `ActorValue::Index`.
        0x0C eAttackSkill: u32,
        /// `eDamageLimb` (Xbox PDB): `BGSBodyPart::LIMB_ENUM`.
        0x10 eDamageLimb: u32,
        /// `fHealthDamage` (Xbox PDB).
        0x14 fHealthDamage: u32,
        /// `fTotalDamage` (Xbox PDB).
        0x18 fTotalDamage: u32,
        /// `fFatigueDamage` (Xbox PDB).
        0x1C fFatigueDamage: u32,
        /// `fTargetedLimbDamage` (Xbox PDB).
        0x20 fTargetedLimbDamage: u32,
        /// `fPercentBlocked` (Xbox PDB).
        0x24 fPercentBlocked: u32,
        /// `fArmorDamage` (Xbox PDB).
        0x28 fArmorDamage: u32,
        /// `fDamageToWeapon` (Xbox PDB).
        0x2C fDamageToWeapon: u32,
        /// `pWeapon` (Xbox PDB): `TESObjectWEAP *`.
        0x30 pWeapon: u32,
        /// `fWeaponHealth` (Xbox PDB).
        0x34 fWeaponHealth: u32,
        /// `pCriticalEffect` (Xbox PDB): `SpellItem *`.
        0x50 pCriticalEffect: u32,
        /// `pVATSCommand` (Xbox PDB): `VATS_COMMAND *`.
        0x54 pVATSCommand: u32,
        /// `uiFlags` (Xbox PDB).
        0x58 uiFlags: u32,
        /// `fBonusMult` (Xbox PDB).
        0x5C fBonusMult: u32,
        /// `iRefCount` (Xbox PDB).
        0x60 iRefCount: u32,
    }
}

/// `HitData::kHitLocation` (Xbox PDB), an `NiPoint3` at `+0x38`.
const HIT_LOCATION: u32 = 0x38;
/// `HitData::kHitDirection` (Xbox PDB), an `NiPoint3` at `+0x44`.
const HIT_DIRECTION: u32 = 0x44;
/// `00407e00` (unnamed in the engine map): `thiscall`, `RET 8`; sets (`value` non-zero) or
/// clears the bits `mask` of `uiFlags`.
const SET_FLAG: u32 = 0x0040_7e00;
/// `0058cba0` (unnamed in the engine map): `thiscall`, `RET 4`; whether any bit of `mask` is set.
const IS_FLAG_SET: u32 = 0x0058_cba0;
/// `00403e20` (unnamed in the engine map, `effectitem.cpp`): on a game setting, the address of
/// its value.
const SETTING_VALUE: u32 = 0x0040_3e20;
/// `BGSEntryPoint::HandleEntryPoint` (`005e58f0`, `cdecl`, five words here).
const HANDLE_ENTRY_POINT: u32 = 0x005e_58f0;
/// The default weapon (the unarmed weapon form) at `011ca278`.
const DEFAULT_WEAPON_011CA278: u32 = 0x011c_a278;
/// The player character.
const PLAYER_011DEA3C: u32 = 0x011d_ea3c;
/// `0.0` (`double`).
const ZERO_01012060: u32 = 0x0101_2060;
/// `1.0` (`double`).
const ONE_01012070: u32 = 0x0101_2070;
/// `10.0` (`double`).
const TEN_01020758: u32 = 0x0102_0758;
/// `0.05` (`double`, the `float` 0.05 widened).
const FIVE_HUNDREDTHS_0103C7C8: u32 = 0x0103_c7c8;
/// `_ftol2` (`00ec62c0`): the value in `ST0` (an `f64` argument) truncated, in `EAX`.
const FTOL: u32 = 0x00ec_62c0;

/// The x87 condition bits `FCOM` leaves in `AH` (after `FNSTSW AX`) for `st0` compared with
/// `st1`: C0 (0x01) for less, C3 (0x40) for equal, C3|C2|C0 (0x45) unordered, none for greater.
fn fpu_compare(st0: f64, st1: f64) -> u8 {
    if st0.is_nan() || st1.is_nan() {
        0x45
    } else if st0 < st1 {
        0x01
    } else if st0 == st1 {
        0x40
    } else {
        0
    }
}

/// The parity flag of `TEST AH,mask`: set when the masked byte has an even number of bits.
fn parity_even(value: u8) -> bool {
    value.count_ones() % 2 == 0
}

/// `FCOMP` against 0 then `TEST AH,0x41` / `JNZ`: the branch is skipped unless `value > 0`.
fn above_zero(e: &Engine, value: f64) -> bool {
    fpu_compare(value, double_at(e, ZERO_01012060)) & 0x41 == 0
}

/// `FCOMP` against 0 then `TEST AH,0x41` / `JP`: taken (not skipped) when `value <= 0`.
fn at_most_zero(e: &Engine, value: f64) -> bool {
    !parity_even(fpu_compare(value, double_at(e, ZERO_01012060)) & 0x41)
}

fn double_at(e: &Engine, address: u32) -> f64 {
    f64::from_bits(e.mem.u64(address))
}

/// The `float` value of the game setting `setting` (through `00403e20`), as its bits.
fn setting_bits(e: &mut Engine, setting: u32) -> u32 {
    let value = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(setting))
    )
    .into_ret()
    .u32();
    e.mem.u32(value)
}

fn field(e: &Engine, this: Ptr<HitData>, offset: u32) -> u32 {
    e.mem.u32(this.addr().wrapping_add(offset))
}

fn set_field(e: &mut Engine, this: Ptr<HitData>, offset: u32, value: u32) {
    e.mem.set_u32(this.addr().wrapping_add(offset), value);
}

fn set_flag(e: &mut Engine, this: Ptr<HitData>, mask: u32, value: u32) {
    typed_call!(
        crate::magic::FAMILY,
        0x0040_7e00,
        crate::magic::effect_setting::set_flags(
            e,
            crate::word_as(this),
            crate::word_as(mask),
            crate::word_as(value)
        )
    );
}

/// The weapon, or the default weapon (`011ca278`) when the hit has none.
fn weapon_or_default(e: &Engine, this: Ptr<HitData>) -> u32 {
    let weapon = e.get(this, HitData::pWeapon);
    if weapon != 0 {
        weapon
    } else {
        e.mem.u32(DEFAULT_WEAPON_011CA278)
    }
}

/// The `1 + 0.05 * GetClampedActorFloatValue(player, 8)` factor of `ReduceDamage` (the player's
/// `ActorValueOwner` at `+0xa4`), both steps stored as `float`s.
fn player_factor(e: &mut Engine) -> u32 {
    let player = e.mem.u32(PLAYER_011DEA3C);
    let value = x87_store32(
        typed_call!(
            crate::forms::FAMILY,
            0x0066_ef50,
            crate::forms::actorvalue::actor_value_owner_get_clamped_actor_float_value(
                e,
                crate::word_as(player.wrapping_add(0xa4)),
                crate::word_as(8u32)
            )
        )
        .into_ret()
        .f64(),
    );
    let scaled = x87_mul(x87_load32(value), double_at(e, FIVE_HUNDREDTHS_0103C7C8));
    x87_store32(x87_add(scaled, 1.0))
}

/// The target's actor value `index` through its `ActorValueOwner` (`+0xa4`) vtable slot `0xc`
/// (`ST0`).
fn target_actor_value(e: &mut Engine, target: u32, index: u32) -> f64 {
    e.vcall(target.wrapping_add(0xa4), 0xc, &args![index]).f64()
}

/// `HitData::ReduceDamage`'s address: the translations call it by address, so a wrap there (JIP
/// LN NVSE's O1, `CalculateHitDamageHook`) runs for every caller.
const HIT_DATA_REDUCE_DAMAGE: u32 = 0x009b_5a30;

/// `ReduceDamage(ignore_block)` on `hit`, called by address (thiscall, `RET 4`).
#[inline]
fn reduce_damage(e: &mut Engine, hit: Ptr<HitData>, ignore_block: u32) {
    e.call(HIT_DATA_REDUCE_DAMAGE, &args![hit, ignore_block]);
}

/// The `ReduceDamage` calls JIP LN NVSE's O1 (`bIgnoreDTDRFix`) defers to `SetTargetedLimb` by
/// their return addresses (`0x9B5628` after the call at `0x9B5623` in `InitializeHitData_ov3`,
/// `0x9B5707` after `0x9B5702` in `_ov4`): with the switch's bit set the seam at the call is
/// asked with the hit and the call's word, and an answer means the call is deferred (not made).
/// With the bit clear: one load, false (the call is made).
#[inline]
fn reduce_damage_deferred(e: &mut Engine, site: u32, hit: Ptr<HitData>, ignore_block: u32) -> bool {
    e.jip_patches() & engine_core::extend::jip_patches::IGNORE_DTDR_FIX != 0
        && e.site(site, &[hit.addr(), ignore_block]).is_some()
}

/// The limb step of [`hit_data_set_targeted_limb`] at `0x9B6E81`. JIP LN NVSE's G116
/// (`SetHitLocationHook`, a fix) replaces it up to `0x9B6EC4`: it runs a deferred
/// `CalculateHitDamage` and does the limb 0xE move itself; the seam is asked with the hit and
/// answers 1 when the limb was 0xE (nothing more to do), 0 otherwise (the part step goes on).
/// With the word's `FIXES` bit clear: one load, `None` (the translation's own limb 0xE step).
#[inline]
fn hit_location_seam(e: &mut Engine, hit: Ptr<HitData>) -> Option<u32> {
    if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
        return e.site(0x009b_6e81, &[hit.addr()]);
    }
    None
}

// Typed from 009b7060
/// `HitData::CheckCriticalStrike` (Xbox PDB). Nothing when the target's `+0x94` object's
/// vtable slot `0x10` is true or flag 0x800 is set. The chance is `00646d80(aggressor's
/// ActorValueOwner or 0, weapon or default)`, adjusted by entry points 1 (the aggressor's) and
/// 0x24 (the target's), plus setting `011ce46c` for a VATS hit, times 10; a sneak attack (the
/// aggressor's vtable slot `0x360`, a character target that is not slot `0x22c`, `004997b0` on
/// the aggressor, not already in combat with it, with no detection
/// (`Actor::GetDetectionLevelAgainstActor` after `Actor::LineOfSight`) multiplies it by
/// setting `011ce858` and sets flag 0x400. A roll `00487f50() % 1000` below the chance
/// (`_ftol2`) is a critical: flag 4, and with a weapon or the default weapon the critical
/// damage (the weapon's `00645c20`, or the health damage times setting `011ce57c` without
/// one) goes through entry point 2 and, when positive, is added to the health damage; flag 8
/// becomes `009b73b0(weapon)` and the critical effect `0051f4d0(weapon)`.
pub fn hit_data_check_critical_strike(e: &mut Engine, this: Ptr<HitData>) {
    let target = e.get(this, HitData::pTarget);
    if target != 0 && e.vcall(target.wrapping_add(0x94), 0x10, &args![]).bool() {
        return;
    }
    if typed_call!(
        crate::forms::FAMILY,
        0x0058_cba0,
        crate::forms::methods::hit_me_get_offset(e, crate::word_as(this), crate::word_as(0x800u32))
    )
    .into_ret()
    .bool()
    {
        return;
    }
    e.with_stack(8, |e, locals| {
        let chance_slot = locals.addr();
        let bonus_slot = chance_slot + 4;
        e.mem.set_u32(bonus_slot, 0);
        let weapon = weapon_or_default(e, this);
        let aggressor = e.get(this, HitData::pAggressor);
        let owner = if aggressor != 0 {
            aggressor.wrapping_add(0xa4)
        } else {
            0
        };
        let chance = x87_store32(
            typed_call!(
                crate::forms::FAMILY,
                0x0064_6d80,
                crate::forms::impact_records::owner_value_fraction(
                    e,
                    crate::word_as(owner),
                    crate::word_as(weapon)
                )
            )
            .into_ret()
            .f64(),
        );
        e.mem.set_u32(chance_slot, chance);
        let weapon = weapon_or_default(e, this);
        let aggressor = e.get(this, HitData::pAggressor);
        let target = e.get(this, HitData::pTarget);
        e.call(
            HANDLE_ENTRY_POINT,
            &args![1u32, aggressor, weapon, target, chance_slot],
        );
        let weapon = weapon_or_default(e, this);
        let target = e.get(this, HitData::pTarget);
        let aggressor = e.get(this, HitData::pAggressor);
        e.call(
            HANDLE_ENTRY_POINT,
            &args![0x24u32, target, weapon, aggressor, chance_slot],
        );
        let mut chance = e.mem.u32(chance_slot);
        if e.get(this, HitData::pVATSCommand) != 0 {
            let bonus = setting_bits(e, 0x011c_e46c);
            chance = x87_store32(x87_add(x87_load32(chance), x87_m32(bonus)));
        }
        chance = x87_store32(x87_mul(x87_load32(chance), double_at(e, TEN_01020758)));
        if critical_sneak_attack(e, this) {
            let scale = setting_bits(e, 0x011c_e858);
            chance = x87_store32(x87_mul(x87_load32(chance), x87_m32(scale)));
            set_flag(e, this, 0x400, 1);
        }
        let roll = typed_call!(
            crate::forms::FAMILY,
            0x0048_7f50,
            crate::forms::leveled_list::random_number(e)
        )
        .into_ret()
        .u32()
            % 1000;
        let limit = typed_call!(
            crate::crt::FAMILY,
            0x00ec_62c0,
            crate::crt::math::ftol2_sse(e, x87_load32(chance))
        )
        .into_ret()
        .u32() as i32;
        if roll as i32 >= limit {
            return;
        }
        set_flag(e, this, 4, 1);
        let weapon = weapon_or_default(e, this);
        if weapon == 0 {
            return;
        }
        let damage = if e.get(this, HitData::pWeapon) != 0 {
            let own = e.get(this, HitData::pWeapon);
            f64::from(
                typed_call!(
                    crate::forms::FAMILY,
                    0x0064_5c20,
                    crate::forms::unplaced_a_009::weapon_critical_damage(e, crate::word_as(own))
                )
                .into_ret()
                .u16(),
            )
        } else {
            let scale = setting_bits(e, 0x011c_e57c);
            let health = e.get(this, HitData::fHealthDamage);
            x87_mul(x87_load32(health), x87_m32(scale))
        };
        e.mem.set_u32(bonus_slot, x87_store32(damage));
        let aggressor = e.get(this, HitData::pAggressor);
        let target = e.get(this, HitData::pTarget);
        e.call(
            HANDLE_ENTRY_POINT,
            &args![2u32, aggressor, weapon, target, bonus_slot],
        );
        let bonus = e.mem.u32(bonus_slot);
        if above_zero(e, x87_load32(bonus)) {
            let health = e.get(this, HitData::fHealthDamage);
            e.set(
                this,
                HitData::fHealthDamage,
                x87_store32(x87_add(x87_load32(health), x87_m32(bonus))),
            );
        }
        let critical = typed_call!(
            crate::ai::FAMILY,
            0x009b_73b0,
            crate::ai::fields::hitdata_read_u8_at_1c8(e, crate::word_as(weapon))
        )
        .into_ret()
        .u8();
        set_flag(e, this, 8, u32::from(critical));
        let effect = typed_call!(
            crate::forms::FAMILY,
            0x0051_f4d0,
            crate::forms::unplaced_a_005::weapons::word_at_1cc(e, crate::word_as(weapon))
        )
        .into_ret()
        .u32();
        e.set(this, HitData::pCriticalEffect, effect);
    });
}

/// The sneak-attack test of `CheckCriticalStrike` (`009b7060`).
fn critical_sneak_attack(e: &mut Engine, this: Ptr<HitData>) -> bool {
    let aggressor = e.get(this, HitData::pAggressor);
    if aggressor == 0 || !e.vcall(aggressor, 0x360, &args![]).bool() {
        return false;
    }
    let target = e.get(this, HitData::pTarget);
    if target == 0 || !e.vcall(target, 0x100, &args![]).bool() {
        return false;
    }
    let target = e.get(this, HitData::pTarget);
    if e.vcall(target, 0x22c, &args![0u32]).bool() {
        return false;
    }
    let aggressor = e.get(this, HitData::pAggressor);
    if !typed_call!(
        crate::game_update::FAMILY,
        0x0049_97b0,
        crate::game_update::readers::is_walking(e, crate::word_as(aggressor))
    )
    .into_ret()
    .bool()
    {
        return false;
    }
    let target = e.get(this, HitData::pTarget);
    let aggressor = e.get(this, HitData::pAggressor);
    if typed_call!(
        crate::ai::FAMILY,
        0x008b_c700,
        crate::ai::actor_p6b::in_combat_with_actor(
            e,
            crate::word_as(target),
            crate::word_as(aggressor)
        )
    )
    .into_ret()
    .bool()
    {
        return false;
    }
    e.with_stack(4, |e, sight| {
        let target = e.get(this, HitData::pTarget);
        let aggressor = e.get(this, HitData::pAggressor);
        let seen = typed_call!(
            crate::ai::FAMILY,
            0x0088_b880,
            crate::ai::actor_p2_sight::line_of_sight(
                e,
                crate::word_as(target),
                crate::word_as(0u32),
                crate::word_as(aggressor),
                crate::word_as(1u32),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .u8();
        e.mem.set_u8(sight.addr(), seen);
        let target = e.get(this, HitData::pTarget);
        let aggressor = e.get(this, HitData::pAggressor);
        let level = typed_call!(
            crate::ai::FAMILY,
            0x008a_0d10,
            crate::ai::actor_p3::actor_get_detection_level_against_actor(
                e,
                crate::word_as(target),
                crate::word_as(0u32),
                crate::word_as(aggressor),
                crate::word_as(sight),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .i32();
        level <= 0
    })
}

// Typed from 009b73d0
/// `HitData::DetermineOutcome` (Xbox PDB). Only for a character target (vtable slot `0x100`)
/// whose `+0x94` object's slot `0x10` is false. A positive bonus multiplier applies to the
/// health, total and (for a non-`0x21c` aggressor with skill 0x2d) fatigue damage, first scaled
/// by setting `011ceae0` (no weapon or a `006450c0` weapon) or `011cf794` when it is at least 1
/// and flag 0x400 is set. A VATS command with more than one shot multiplies the damage for the
/// kill test. A hit on limb 0xe (the weapon): when the target's item (`0044ddc0` of its process's
/// slot `0x148` item) would break (`ItemChange::GetItemHealth(item, 0)` minus the limb damage at
/// most 0), flag 0x200 (slot `0x21c` true or `0046e8c0`) or 0x100. Another limb (not -1) of the
/// target's body part data (`004181e0(target)` slot `0x180`, `BGSBodyPartData::GetBodyPart`) that
/// is `008b4360`: the dismember chance (`008b4cf0`), explode flag (`008b4cd0`), and a crippled
/// limb (the limb's actor value, `005e5190`, above 0 and the limb damage taking it to at most 0)
/// sets flag 0x80. When the health (actor value 0x10) minus the scaled damage is at most 0: flag
/// 0x10, and for a limb the dismember / explode outcome (`00646e50`, unless the chance is 100 and
/// the limb explodes) sets flags 0x20 and 0x40.
pub fn hit_data_determine_outcome(e: &mut Engine, this: Ptr<HitData>) {
    let target = e.get(this, HitData::pTarget);
    if target == 0 || !e.vcall(target, 0x100, &args![]).bool() {
        return;
    }
    let target = e.get(this, HitData::pTarget);
    if e.vcall(target.wrapping_add(0x94), 0x10, &args![]).bool() {
        return;
    }
    let bonus = e.get(this, HitData::fBonusMult);
    if above_zero(e, x87_load32(bonus)) {
        apply_bonus(e, this);
    }
    let mut shots = 1.0f32.to_bits();
    let command = e.get(this, HitData::pVATSCommand);
    if command != 0 && i32::from(e.mem.u8(command.wrapping_add(8))) > 1 {
        let count = e.mem.u8(command.wrapping_add(8));
        shots = x87_store32(f64::from(count));
    }
    let mut chance = 0u32;
    let mut sure = false;
    let mut explodes = 0u8;
    let limb = e.get(this, HitData::eDamageLimb);
    if limb == 0xe {
        outcome_weapon_limb(e, this);
    } else if limb != u32::MAX {
        if let Some((part_chance, part_explodes)) = outcome_body_part(e, this) {
            chance = part_chance;
            explodes = part_explodes;
            sure = explodes != 0 && chance as i32 >= 100;
        }
    }
    let target = e.get(this, HitData::pTarget);
    let health = x87_store32(target_actor_value(e, target, 0x10));
    let damage = e.get(this, HitData::fHealthDamage);
    let scaled = x87_mul(x87_load32(damage), x87_m32(shots));
    let left = x87_sub(x87_m32(health), scaled);
    if !at_most_zero(e, left) {
        return;
    }
    set_flag(e, this, 0x10, 1);
    if e.get(this, HitData::eDamageLimb) == u32::MAX {
        return;
    }
    e.with_stack(4, |e, flags| {
        let dismember = flags.addr();
        let explode = dismember + 1;
        e.mem.set_u8(dismember, 0);
        e.mem.set_u8(explode, u8::from(sure));
        if !sure {
            let weapon = match e.get(this, HitData::pWeapon) {
                0 => {
                    if e.get(this, HitData::eAttackSkill) == 0x2d {
                        e.mem.u32(DEFAULT_WEAPON_011CA278)
                    } else {
                        0
                    }
                }
                weapon => weapon,
            };
            let target = e.get(this, HitData::pTarget);
            let owner = if target != 0 {
                target.wrapping_add(0xa4)
            } else {
                0
            };
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0064_6e50,
                crate::forms::combat_formulas::dismember_roll(
                    e,
                    crate::word_as(owner),
                    crate::word_as(weapon),
                    crate::word_as(chance),
                    crate::word_as(0u32),
                    crate::word_as(0u32),
                    crate::word_as(u32::from(explodes)),
                    crate::word_as(dismember),
                    crate::word_as(explode)
                )
            );
        }
        if e.mem.u8(dismember) != 0 {
            set_flag(e, this, 0x20, 1);
        }
        if e.mem.u8(explode) != 0 {
            set_flag(e, this, 0x40, 1);
        }
    });
}

/// The bonus-multiplier part of `DetermineOutcome` (`009b73d0`).
fn apply_bonus(e: &mut Engine, this: Ptr<HitData>) {
    let bonus = e.get(this, HitData::fBonusMult);
    let at_least_one = fpu_compare(x87_load32(bonus), double_at(e, ONE_01012070)) & 0x01 == 0;
    if at_least_one
        && typed_call!(
            crate::forms::FAMILY,
            0x0058_cba0,
            crate::forms::methods::hit_me_get_offset(
                e,
                crate::word_as(this),
                crate::word_as(0x400u32)
            )
        )
        .into_ret()
        .bool()
    {
        let weapon = e.get(this, HitData::pWeapon);
        let setting = if weapon == 0
            || typed_call!(
                crate::game_update::FAMILY,
                0x0064_50c0,
                crate::game_update::readers::is_melee(e, crate::word_as(weapon))
            )
            .into_ret()
            .bool()
        {
            0x011c_eae0
        } else {
            0x011c_f794
        };
        let scale = setting_bits(e, setting);
        let bonus = e.get(this, HitData::fBonusMult);
        e.set(
            this,
            HitData::fBonusMult,
            x87_store32(x87_mul(x87_load32(bonus), x87_m32(scale))),
        );
    }
    let scale_field = |e: &mut Engine, offset: u32| {
        let value = field(e, this, offset);
        let bonus = e.get(this, HitData::fBonusMult);
        set_field(
            e,
            this,
            offset,
            x87_store32(x87_mul(x87_load32(value), x87_m32(bonus))),
        );
    };
    scale_field(e, 0x14);
    let aggressor = e.get(this, HitData::pAggressor);
    if aggressor != 0
        && !e.vcall(aggressor, 0x21c, &args![]).bool()
        && e.get(this, HitData::eAttackSkill) == 0x2d
    {
        scale_field(e, 0x1c);
    }
    scale_field(e, 0x18);
}

/// The weapon-limb (0xe) part of `DetermineOutcome` (`009b73d0`).
fn outcome_weapon_limb(e: &mut Engine, this: Ptr<HitData>) {
    let target = e.get(this, HitData::pTarget);
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, target));
    let item = e.vcall(process, 0x148, &args![]).u32();
    let form = if item != 0 {
        typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item))
    } else {
        0
    };
    if form == 0 {
        return;
    }
    let health = x87_store32(
        typed_call!(
            crate::forms::FAMILY,
            0x004b_cdb0,
            crate::forms::component_queries::item_change_get_item_health(
                e,
                crate::word_as(item),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .f64(),
    );
    let limb_damage = e.get(this, HitData::fTargetedLimbDamage);
    if !at_most_zero(e, x87_sub(x87_load32(health), x87_m32(limb_damage))) {
        return;
    }
    let target = e.get(this, HitData::pTarget);
    if e.vcall(target, 0x21c, &args![]).bool()
        || typed_call!(
            crate::forms::FAMILY,
            0x0046_e8c0,
            crate::forms::fields::tesdatahandler_test_bit_5_at_100(e, crate::word_as(form))
        )
        .into_ret()
        .bool()
    {
        set_flag(e, this, 0x200, 1);
    } else {
        set_flag(e, this, 0x100, 1);
    }
}

/// The body-part part of `DetermineOutcome` (`009b73d0`): the dismember chance and explode flag
/// when the target's body part for the limb is `008b4360`.
fn outcome_body_part(e: &mut Engine, this: Ptr<HitData>) -> Option<(u32, u8)> {
    let target = e.get(this, HitData::pTarget);
    let data = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(target))
    )
    .into_ret()
    .u32();
    let parts = e.vcall(data, 0x180, &args![]).u32();
    if parts == 0 {
        return None;
    }
    let limb = e.get(this, HitData::eDamageLimb);
    let part = typed_call!(
        crate::forms::FAMILY,
        0x005e_50f0,
        crate::forms::bgsbodypartdata::bgs_body_part_data_get_body_part(
            e,
            crate::word_as(parts),
            crate::word_as(limb)
        )
    )
    .into_ret()
    .u32();
    if part == 0
        || !typed_call!(
            crate::ai::FAMILY,
            0x008b_4360,
            crate::ai::actor_dismember::part_flag_08(e, crate::word_as(part))
        )
        .into_ret()
        .bool()
    {
        return None;
    }
    let chance = u32::from(
        typed_call!(
            crate::ai::FAMILY,
            0x008b_4cf0,
            crate::ai::actor_dismember::part_byte_65(e, crate::word_as(part))
        )
        .into_ret()
        .u8(),
    );
    let explodes = typed_call!(
        crate::ai::FAMILY,
        0x008b_4cd0,
        crate::ai::actor_dismember::part_flag_40(e, crate::word_as(part))
    )
    .into_ret()
    .u8();
    let index = typed_call!(
        crate::forms::FAMILY,
        0x005e_5190,
        crate::forms::bgsbodypartdata::fn_005e5190(e, crate::word_as(part))
    )
    .into_ret()
    .u8() as i8 as i32 as u32;
    let target = e.get(this, HitData::pTarget);
    let value = x87_store32(target_actor_value(e, target, index));
    if above_zero(e, x87_load32(value)) {
        let limb_damage = e.get(this, HitData::fTargetedLimbDamage);
        if at_most_zero(e, x87_sub(x87_load32(value), x87_m32(limb_damage))) {
            set_flag(e, this, 0x80, 1);
        }
    }
    Some((chance, explodes))
}

/// `0066de30` (`ActionPoints::IsMeleeAttackAction`, engine map; cdecl(action)).
const IS_MELEE_ATTACK_ACTION: u32 = 0x0066_de30;
/// `00476c90` (thiscall): a projectile's weapon.
const PROJECTILE_WEAPON: u32 = 0x0047_6c90;
/// `ItemChange::GetItemHealth` (`004bcdb0`, thiscall(byte), ST0).
const GET_ITEM_HEALTH: u32 = 0x004b_cdb0;
/// `00598040` (thiscall on the aggressor, ST0): the aggressor's damage
/// factor.
const AGGRESSOR_DAMAGE_FACTOR: u32 = 0x0059_8040;
/// `GetClampedActorValue` (`0066ef20`, thiscall on an `ActorValueOwner`).
const GET_CLAMPED_ACTOR_VALUE: u32 = 0x0066_ef20;
/// `CombatFormulas::GetPowerAttackDamageMultiplier` (`00644520`, cdecl(value,
/// animation type), ST0).
const POWER_ATTACK_MULTIPLIER: u32 = 0x0064_4520;
/// `004997b0` (thiscall on the aggressor, byte; no Xbox PDB name).
const AGGRESSOR_TEST_004997B0: u32 = 0x0049_97b0;
/// `006450c0` (thiscall on the weapon, byte; no Xbox PDB name).
const WEAPON_TEST_006450C0: u32 = 0x0064_50c0;
/// The body-part data's part for a limb (`005e50f0`, thiscall(limb)).
const GET_BODY_PART: u32 = 0x005e_50f0;
/// A body part's limb (`005e5300`, thiscall).
const BODY_PART_LIMB: u32 = 0x005e_5300;
/// The target's limb for a node (`008b3ef0`, thiscall(node)).
const LIMB_FOR_NODE: u32 = 0x008b_3ef0;
/// `NiMatrix`-free point copy (`00458620`, cdecl(dest, source)).
const POINT_COPY: u32 = 0x0045_8620;
/// `200.0` (`float`): the limb ray's length.
const LIMB_RAY_LENGTH: u32 = 0x0102_226c;
/// `6.0` (`float`): the divisor of the fallback hit location's offset.
const LIMB_FALLBACK_SCALE: u32 = 0x0105_0c48;
/// `Actor::GetWeaponPosition` (`008a5340`, thiscall(out, byte)).
const GET_WEAPON_POSITION: u32 = 0x008a_5340;
/// `NiPoint3` difference (`00439ef0`, thiscall(out, other): `this - other`).
const POINT_SUBTRACT: u32 = 0x0043_9ef0;

// Typed from 009b5170
/// `HitData::InitializeHitData_ov3` (Xbox PDB; cdecl(`hit`, `aggressor`,
/// `target`, `item`, `power_attack` (its low byte))): the melee and unarmed
/// hit. Stores aggressor and target; the weapon is the item's object when
/// it is of form type 0x28 (`0044ddc0`, `00401170`), its health the item's
/// (`GetItemHealth(1)`, 1.0 without an item). The hit counts (`ok`) without
/// a VATS command, with one whose byte +4 is set, or with one whose byte +4
/// is clear when there is no weapon or `006450c0` answers true. The
/// aggressor's animation type comes from `005f2440(004301b0(virtual
/// +0x1E4, 4))`.
///
/// When it counts: with a weapon, the attack skill is `008d85e0(weapon)`,
/// the power-attack multiplier (unless the aggressor's virtual +0x21C or
/// `004997b0` answers true) `GetPowerAttackDamageMultiplier(skill value,
/// animation type)`, the damage `GetModifiedAttackDamage(owner, multiplier,
/// 0)` of the item, scaled by `command +8 / 00524b60(weapon)` (integer
/// division) for a VATS hit with flag 0x1000 and more than one shot, by the
/// setting at `011cf5d0` for `006450c0` and `00524b40`, and by the action's
/// factor (0x10: `008d9140(weapon)`, 0x11/0x14/0x15: the settings at
/// `011d0424`, `011d12d8`, `011d07b4`). Without a weapon: the aggressor's
/// virtual +0x444 as the damage when its virtual +0x21C answers true, else
/// `CombatFormulas::CalcHandToHandDamage` (`00646310`; the target's
/// virtual +0x230 byte) into the health and fatigue damage, skill 0x2D, and
/// the power-attack multiplier raises the bonus (`009b7840`) unless
/// `004997b0`. Then the aggressor's factor (`00598040`), the weapon damage
/// (`00646260(aggressor)` into +0x2C, for an aggressor whose virtual +0x360
/// answers true with a weapon `0046e8c0` says no to), the player factor for
/// `00566950(aggressor)`, `CheckCriticalStrike` and `ReduceDamage(0)`.
/// Always [`hit_data_set_targeted_limb`] with no projectile, and
/// `DetermineOutcome` when the hit counts.
pub fn hit_data_initialize_hit_data_ov3(
    e: &mut Engine,
    hit: Ptr<HitData>,
    aggressor: u32,
    target: u32,
    item: u32,
    power_attack: u32,
) {
    if hit.is_null() {
        return;
    }
    let power_attack = power_attack as u8;
    e.set(hit, HitData::pAggressor, aggressor);
    e.set(hit, HitData::pTarget, target);
    let mut weapon = 0;
    if item != 0 {
        let object = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
        if typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1170,
            crate::dispatch::form_words::byte_at_4(e, crate::word_as(object))
        )
        .into_ret()
        .u32()
            == 0x28
        {
            weapon = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
        }
    }
    e.set(hit, HitData::pWeapon, weapon);
    let health = if item != 0 {
        x87_store32(
            typed_call!(
                crate::forms::FAMILY,
                0x004b_cdb0,
                crate::forms::component_queries::item_change_get_item_health(
                    e,
                    crate::word_as(item),
                    crate::word_as(1u32)
                )
            )
            .into_ret()
            .f64(),
        )
    } else {
        x87_store32(1.0)
    };
    e.set(hit, HitData::fWeaponHealth, x87_quiet_bits(health));
    let command = e.get(hit, HitData::pVATSCommand);
    let mut counts = if command != 0 {
        e.mem.u8(command.wrapping_add(4)) != 0
    } else {
        true
    };
    let command = e.get(hit, HitData::pVATSCommand);
    if command != 0 && e.mem.u8(command.wrapping_add(4)) == 0 {
        let weapon = e.get(hit, HitData::pWeapon);
        if weapon == 0
            || typed_call!(
                crate::game_update::FAMILY,
                0x0064_50c0,
                crate::game_update::readers::is_melee(e, crate::word_as(weapon))
            )
            .into_ret()
            .bool()
        {
            counts = true;
        }
    }
    let animation = e.vcall(aggressor, 0x1e4, &args![]).u32();
    let group = typed_call!(
        crate::extra_data::FAMILY,
        0x0043_01b0,
        crate::extra_data::objects::sequence_word(
            e,
            crate::word_as(animation),
            crate::word_as(4u32)
        )
    )
    .into_ret()
    .u16();
    let animation_type = typed_call!(
        crate::animation::FAMILY,
        0x005f_2440,
        crate::animation::anim_group::type_of(e, crate::word_as(u32::from(group)))
    )
    .into_ret()
    .u32();
    if counts {
        if e.get(hit, HitData::pWeapon) != 0 {
            weapon_damage(e, hit, aggressor, item, power_attack, animation_type);
        } else {
            unarmed_damage(e, hit, aggressor, target, power_attack, animation_type);
        }
        if aggressor != 0 {
            let factor = typed_call!(
                crate::forms::FAMILY,
                0x0059_8040,
                crate::forms::media::level_float(e, crate::word_as(aggressor))
            )
            .into_ret()
            .f64();
            let damage = e.get(hit, HitData::fHealthDamage);
            let damage = x87_store32(x87_mul(factor, x87_m32(damage)));
            e.set(hit, HitData::fHealthDamage, damage);
        }
        if aggressor != 0
            && e.vcall(aggressor, 0x360, &args![]).bool()
            && e.get(hit, HitData::pWeapon) != 0
        {
            let weapon = e.get(hit, HitData::pWeapon);
            if !typed_call!(
                crate::forms::FAMILY,
                0x0046_e8c0,
                crate::forms::fields::tesdatahandler_test_bit_5_at_100(e, crate::word_as(weapon))
            )
            .into_ret()
            .bool()
            {
                let aggressor = e.get(hit, HitData::pAggressor);
                let damage = e.call(0x0064_6260, &args![aggressor]).f64();
                e.set(hit, HitData::fDamageToWeapon, x87_store32(damage));
            }
        }
        if typed_call!(
            crate::ai::FAMILY,
            0x0056_6950,
            crate::ai::movement::force_next_update(e, crate::word_as(aggressor))
        )
        .into_ret()
        .bool()
        {
            let factor = player_factor(e);
            let damage = e.get(hit, HitData::fHealthDamage);
            let damage = x87_store32(x87_mul(x87_load32(damage), x87_m32(factor)));
            e.set(hit, HitData::fHealthDamage, damage);
        }
        typed_call!(
            crate::ai::FAMILY,
            0x009b_7060,
            crate::ai::hitdata::hit_data_check_critical_strike(e, crate::word_as(hit))
        );
        if !reduce_damage_deferred(e, 0x009b_5623, hit, 0) {
            reduce_damage(e, hit, 0);
        }
    }
    typed_call!(
        crate::ai::FAMILY,
        0x009b_6620,
        crate::ai::hitdata::hit_data_set_targeted_limb(e, crate::word_as(hit), crate::word_as(0))
    );
    if counts {
        typed_call!(
            crate::ai::FAMILY,
            0x009b_73d0,
            crate::ai::hitdata::hit_data_determine_outcome(e, crate::word_as(hit))
        );
    }
}

/// The power-attack multiplier of [`hit_data_initialize_hit_data_ov3`]:
/// `GetPowerAttackDamageMultiplier(GetClampedActorValue(skill),
/// animation type)` stored as a `float`, or 1.0 without a power attack.
fn power_multiplier(
    e: &mut Engine,
    hit: Ptr<HitData>,
    aggressor: u32,
    power_attack: u8,
    animation_type: u32,
) -> u32 {
    if power_attack != 0 {
        let skill = e.get(hit, HitData::eAttackSkill);
        let value = typed_call!(
            crate::forms::FAMILY,
            0x0066_ef20,
            crate::forms::actorvalue::actor_value_owner_get_clamped_actor_value(
                e,
                crate::word_as(aggressor.wrapping_add(0xa4)),
                crate::word_as(skill)
            )
        )
        .into_ret()
        .u32();
        let multiplier = typed_call!(
            crate::forms::FAMILY,
            0x0064_4520,
            crate::forms::components::combat_formulas_get_power_attack_damage_multiplier(
                e,
                crate::word_as(value),
                crate::word_as(animation_type)
            )
        )
        .into_ret()
        .f64();
        x87_store32(multiplier)
    } else {
        x87_store32(1.0)
    }
}

/// The armed branch of [`hit_data_initialize_hit_data_ov3`].
fn weapon_damage(
    e: &mut Engine,
    hit: Ptr<HitData>,
    aggressor: u32,
    item: u32,
    power_attack: u8,
    animation_type: u32,
) {
    let mut multiplier = x87_store32(1.0);
    let weapon = e.get(hit, HitData::pWeapon);
    let skill = typed_call!(
        crate::ai::FAMILY,
        0x008d_85e0,
        crate::ai::actor_steps::word_15c(e, crate::word_as(weapon))
    )
    .into_ret()
    .u32();
    e.set(hit, HitData::eAttackSkill, skill);
    if !e.vcall(aggressor, 0x21c, &args![]).bool()
        && !typed_call!(
            crate::game_update::FAMILY,
            0x0049_97b0,
            crate::game_update::readers::is_walking(e, crate::word_as(aggressor))
        )
        .into_ret()
        .bool()
    {
        let value = power_multiplier(e, hit, aggressor, power_attack, animation_type);
        multiplier = x87_quiet_bits(value);
    }
    let owner = if aggressor != 0 {
        aggressor.wrapping_add(0xa4)
    } else {
        0
    };
    let damage = typed_call!(
        crate::forms::FAMILY,
        0x004b_df00,
        crate::forms::inventory_updates::item_change_get_modified_attack_damage(
            e,
            crate::word_as(item),
            crate::word_as(owner),
            crate::word_as(x87_quiet_bits(multiplier)),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .f64();
    e.set(hit, HitData::fHealthDamage, x87_store32(damage));
    let command = e.get(hit, HitData::pVATSCommand);
    if command != 0
        && i32::from(e.mem.u8(command.wrapping_add(8))) > 1
        && typed_call!(
            crate::forms::FAMILY,
            0x0058_cba0,
            crate::forms::methods::hit_me_get_offset(
                e,
                crate::word_as(hit),
                crate::word_as(0x1000u32)
            )
        )
        .into_ret()
        .bool()
    {
        let command = e.get(hit, HitData::pVATSCommand);
        let shots = i32::from(e.mem.u8(command.wrapping_add(8)));
        let weapon = e.get(hit, HitData::pWeapon);
        let per_shot = i32::from(
            typed_call!(
                crate::game_update::FAMILY,
                0x0052_4b60,
                crate::game_update::readers::ammo_per_shot(e, crate::word_as(weapon))
            )
            .into_ret()
            .u8(),
        );
        // `CDQ`/`IDIV`: signed division (a zero divisor faults in the exe).
        let ratio = shots / per_shot;
        let damage = e.get(hit, HitData::fHealthDamage);
        let damage = x87_store32(x87_mul(f64::from(ratio), x87_m32(damage)));
        e.set(hit, HitData::fHealthDamage, damage);
    }
    if e.get(hit, HitData::pVATSCommand) != 0 {
        let weapon = e.get(hit, HitData::pWeapon);
        if typed_call!(
            crate::game_update::FAMILY,
            0x0064_50c0,
            crate::game_update::readers::is_melee(e, crate::word_as(weapon))
        )
        .into_ret()
        .bool()
        {
            let weapon = e.get(hit, HitData::pWeapon);
            if typed_call!(
                crate::forms::FAMILY,
                0x0052_4b40,
                crate::forms::operations::tesobjectweap_address_of_data(e, crate::word_as(weapon))
            )
            .into_ret()
            .bool()
            {
                scale_health_damage(e, hit, 0x011c_f5d0);
            }
        }
    }
    let command = e.get(hit, HitData::pVATSCommand);
    if command != 0 {
        match e.mem.u32(command) {
            0x10 => {
                let weapon = e.get(hit, HitData::pWeapon);
                let factor = typed_call!(
                    crate::ai::FAMILY,
                    0x008d_9140,
                    crate::ai::fields::high_process_get_package_end_timer_value(
                        e,
                        crate::word_as(weapon)
                    )
                )
                .into_ret()
                .f64();
                let damage = e.get(hit, HitData::fHealthDamage);
                let damage = x87_store32(x87_mul(factor, x87_m32(damage)));
                e.set(hit, HitData::fHealthDamage, damage);
            }
            0x11 => scale_health_damage(e, hit, 0x011d_0424),
            0x14 => scale_health_damage(e, hit, 0x011d_12d8),
            0x15 => scale_health_damage(e, hit, 0x011d_07b4),
            _ => {}
        }
    }
}

/// `fHealthDamage *= setting` (`FLD` the damage, `FMUL` the setting's
/// `float`, `FSTP`).
fn scale_health_damage(e: &mut Engine, hit: Ptr<HitData>, setting: u32) {
    let value = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(setting))
    )
    .into_ret()
    .u32();
    let damage = e.get(hit, HitData::fHealthDamage);
    let damage = x87_store32(x87_mul(x87_load32(damage), x87_m32(e.mem.u32(value))));
    e.set(hit, HitData::fHealthDamage, damage);
}

/// The unarmed branch of [`hit_data_initialize_hit_data_ov3`].
fn unarmed_damage(
    e: &mut Engine,
    hit: Ptr<HitData>,
    aggressor: u32,
    target: u32,
    power_attack: u8,
    animation_type: u32,
) {
    if e.vcall(aggressor, 0x21c, &args![]).bool() {
        let damage = e.vcall(aggressor, 0x444, &args![]).i32();
        e.set(hit, HitData::fHealthDamage, x87_store32(f64::from(damage)));
        return;
    }
    let blocked = if target != 0 {
        e.vcall(target, 0x230, &args![]).u8()
    } else {
        0
    };
    let owner = if aggressor != 0 {
        aggressor.wrapping_add(0xa4)
    } else {
        0
    };
    typed_call!(
        crate::forms::FAMILY,
        0x0064_6310,
        crate::forms::entry_conditions::combat_formulas_calc_hand_to_hand_damage(
            e,
            crate::word_as(owner),
            crate::word_as(u32::from(blocked)),
            crate::word_as(hit.addr() + 0x14),
            crate::word_as(hit.addr() + 0x1c)
        )
    );
    e.set(hit, HitData::eAttackSkill, 0x2d);
    let multiplier = power_multiplier(e, hit, aggressor, power_attack, animation_type);
    let multiplier = x87_quiet_bits(multiplier);
    if !typed_call!(
        crate::game_update::FAMILY,
        0x0049_97b0,
        crate::game_update::readers::is_walking(e, crate::word_as(aggressor))
    )
    .into_ret()
    .bool()
    {
        e.inline_helper().call(
            0x009b_7840,
            &args![hit, f32::from_bits(x87_quiet_bits(multiplier))],
        );
    }
}

// Typed from 009b5650
/// `HitData::InitializeHitData_ov4` (Xbox PDB; cdecl(`hit`, `aggressor`,
/// `target`, `item`, `projectile`)): the projectile hit. Stores aggressor
/// and target, the projectile's weapon (`00476c90`, 0 without a
/// projectile), the item's health (`GetItemHealth(1)`, 1.0 without one),
/// the projectile as source, the projectile's damage (`00885d70`) times
/// the aggressor's factor (`00598040`, with an aggressor) as health and
/// total damage; then `CheckCriticalStrike`, `ReduceDamage(1)`,
/// [`hit_data_set_targeted_limb`] with the projectile and
/// `DetermineOutcome`.
pub fn hit_data_initialize_hit_data_ov4(
    e: &mut Engine,
    hit: Ptr<HitData>,
    aggressor: u32,
    target: u32,
    item: u32,
    projectile: u32,
) {
    if hit.is_null() {
        return;
    }
    e.set(hit, HitData::pAggressor, aggressor);
    e.set(hit, HitData::pTarget, target);
    let weapon = if projectile != 0 {
        typed_call!(
            crate::scene::FAMILY,
            0x0047_6c90,
            crate::scene::frame::word_at_f8(e, crate::word_as(projectile))
        )
        .into_ret()
        .u32()
    } else {
        0
    };
    e.set(hit, HitData::pWeapon, weapon);
    let health = if item != 0 {
        x87_store32(
            typed_call!(
                crate::forms::FAMILY,
                0x004b_cdb0,
                crate::forms::component_queries::item_change_get_item_health(
                    e,
                    crate::word_as(item),
                    crate::word_as(1u32)
                )
            )
            .into_ret()
            .f64(),
        )
    } else {
        x87_store32(1.0)
    };
    e.set(hit, HitData::fWeaponHealth, x87_quiet_bits(health));
    e.set(hit, HitData::pSourceRef, projectile);
    let damage = typed_call!(
        crate::ai::FAMILY,
        0x0088_5d70,
        crate::ai::actor_p2_speed::float_dc(e, crate::word_as(projectile))
    )
    .into_ret()
    .f64();
    e.set(hit, HitData::fHealthDamage, x87_store32(damage));
    if aggressor != 0 {
        let factor = typed_call!(
            crate::forms::FAMILY,
            0x0059_8040,
            crate::forms::media::level_float(e, crate::word_as(aggressor))
        )
        .into_ret()
        .f64();
        let damage = e.get(hit, HitData::fHealthDamage);
        let damage = x87_store32(x87_mul(factor, x87_m32(damage)));
        e.set(hit, HitData::fHealthDamage, damage);
    }
    let damage = e.get(hit, HitData::fHealthDamage);
    e.set(hit, HitData::fTotalDamage, x87_quiet_bits(damage));
    typed_call!(
        crate::ai::FAMILY,
        0x009b_7060,
        crate::ai::hitdata::hit_data_check_critical_strike(e, crate::word_as(hit))
    );
    if !reduce_damage_deferred(e, 0x009b_5702, hit, 1) {
        reduce_damage(e, hit, 1);
    }
    typed_call!(
        crate::ai::FAMILY,
        0x009b_6620,
        crate::ai::hitdata::hit_data_set_targeted_limb(
            e,
            crate::word_as(hit),
            crate::word_as(projectile)
        )
    );
    typed_call!(
        crate::ai::FAMILY,
        0x009b_73d0,
        crate::ai::hitdata::hit_data_determine_outcome(e, crate::word_as(hit))
    );
}

// Typed from 009b58d0
/// `HitData::InitializeImpactData` (Xbox PDB; cdecl(`hit`, a word it does
/// not read, `target`, `damage`, `impact`)): no aggressor, the target, the
/// damage as health and total damage. The hit location is the target's
/// virtual +0x1F4 point moved a quarter of the way toward the impact point
/// (`impact +4`; `00439ef0`, `004a3760(0.25)`, `0063c8a0`) with the impact's
/// z; the direction is the impact's (+0x10). With a target, the limb is
/// `008b3ef0(008b3d70(impact point - direction, impact point))`. Then
/// `ReduceDamage(1)` and `DetermineOutcome`.
pub fn hit_data_initialize_impact_data(
    e: &mut Engine,
    hit: Ptr<HitData>,
    _unused_1: u32,
    target: u32,
    damage: f32,
    impact: u32,
) {
    if hit.is_null() {
        return;
    }
    e.with_stack(0x38, |e, frame| {
        let ebp = frame.addr() + 0x38;
        let location = ebp - 0xc;
        e.set(hit, HitData::pAggressor, 0);
        e.set(hit, HitData::pTarget, target);
        let damage = x87_quiet_bits(damage.to_bits());
        e.set(hit, HitData::fHealthDamage, damage);
        e.set(hit, HitData::fTotalDamage, damage);
        let point = e.vcall(target, 0x1f4, &args![]).u32();
        for word in 0..3 {
            let value = e.mem.u32(point.wrapping_add(4 * word));
            e.mem.set_u32(location + 4 * word, value);
        }
        let point = e.vcall(target, 0x1f4, &args![]).u32();
        let offset = typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(impact.wrapping_add(4)),
                crate::word_as(ebp - 0x1c),
                crate::word_as(point)
            )
        )
        .addr();
        let quarter = x87_quiet_bits(e.mem.u32(0x0101_622c));
        let scaled = typed_call!(
            crate::pathing::FAMILY,
            0x004a_3760,
            crate::pathing::point::scaled(
                e,
                crate::word_as(ebp - 0x28),
                crate::word_as(quarter),
                crate::word_as(offset)
            )
        )
        .addr();
        typed_call!(
            crate::pathing::FAMILY,
            0x0063_c8a0,
            crate::pathing::point::add_to(e, crate::word_as(location), crate::word_as(scaled))
        );
        let z = x87_quiet_bits(e.mem.u32(impact.wrapping_add(0xc)));
        e.mem.set_u32(location + 8, z);
        for word in 0..3 {
            let value = e.mem.u32(location + 4 * word);
            set_field(e, hit, HIT_LOCATION + 4 * word, value);
            let value = e.mem.u32(impact.wrapping_add(0x10 + 4 * word));
            set_field(e, hit, HIT_DIRECTION + 4 * word, value);
        }
        if target != 0 {
            let start: Vec<u32> = (0..3)
                .map(|word| e.mem.u32(impact.wrapping_add(4 + 4 * word)))
                .collect();
            let back = typed_call!(
                crate::pathing::FAMILY,
                0x0043_9ef0,
                crate::pathing::point::subtract(
                    e,
                    crate::word_as(impact.wrapping_add(4)),
                    crate::word_as(ebp - 0x34),
                    crate::word_as(impact.wrapping_add(0x10))
                )
            )
            .addr();
            let end: Vec<u32> = (0..3).map(|word| e.mem.u32(back + 4 * word)).collect();
            let node = typed_call!(
                crate::ai::FAMILY,
                0x008b_3d70,
                crate::ai::actor_dismember::ray_hit_value(
                    e,
                    crate::word_as(target),
                    crate::word_as(end[0]),
                    crate::word_as(end[1]),
                    crate::word_as(end[2]),
                    crate::word_as(start[0]),
                    crate::word_as(start[1]),
                    crate::word_as(start[2])
                )
            )
            .into_ret()
            .u32();
            let limb = typed_call!(
                crate::ai::FAMILY,
                0x008b_3ef0,
                crate::ai::actor_dismember::hit_location_for_node(
                    e,
                    crate::word_as(target),
                    crate::word_as(node)
                )
            )
            .into_ret()
            .u32();
            e.set(hit, HitData::eDamageLimb, limb);
        }
    });
    reduce_damage(e, hit, 1);
    typed_call!(
        crate::ai::FAMILY,
        0x009b_73d0,
        crate::ai::hitdata::hit_data_determine_outcome(e, crate::word_as(hit))
    );
}

// Typed from 009b6620
/// `HitData::SetTargetedLimb` (Xbox PDB; thiscall(`projectile`), `RET 4`).
/// Only for a character target (virtual +0x100). The limb comes from, in
/// order: a VATS command's body part (+0x10; `005e5130` on the target's
/// body-part data, the base object's virtual +0x180; 0xE without a part)
/// or, for one without a part, 0 for a melee action with flag 0x800, else
/// a ray (melee) or 0xE; a projectile's impact on the target (`009c3ee0`:
/// its limb +0x24 and part, the hit location +4, the direction
/// `009b7010` + the impact normal, normalized); otherwise a ray.
///
/// The ray: from the aggressor's eye (`008aff80`) along its eye vector
/// (200 units, `0045bb20`) through a hit caster (`008d6f30`, `00626dd0`,
/// `00626d20`, `00626b30`, `00621210`, `005609f0`); each hit whose
/// reference is the target (`004b5820`, `0056f930`) and whose body
/// `004b59f0` accepts moves the weapon position (`00458620`), sets the hit
/// location and direction once, and adds its limb's body part (not 0xE)
/// to a weighted random (`009b7990`, weight `005dc980`) unless it is
/// there (`009b79d0`). Without such a hit, with both 3D roots: the hit
/// location is the target's bound center plus (weapon position - center)
/// / 6 and the direction center - aggressor center, and a pick
/// (`00c806b0`, 200 units) adds its node's part the same way (limb -1
/// excepted). With a hit, the limb is the picked part's (`00822650`) or
/// -1.
///
/// Then a limb 0xE moves the health damage to the targeted limb damage
/// (times the setting at `011ce5d0` for VATS) and clears it; a part gives
/// the limb and the limb damage `00647a30(target owner, part, health
/// damage)` (times the setting at `011cfa40` when the target's virtual
/// +0x360 says so, times `009b7040(weapon)` with a weapon) and raises the
/// bonus to the part's `00639b20` (1.0 without a weapon or for
/// `006450c0`).
pub fn hit_data_set_targeted_limb(e: &mut Engine, hit: Ptr<HitData>, projectile: u32) {
    let target = e.get(hit, HitData::pTarget);
    if target == 0 || !e.vcall(target, 0x100, &args![]).bool() {
        return;
    }
    e.with_stack(0x200, |e, frame| {
        let ebp = frame.addr() + 0x200;
        let target = e.get(hit, HitData::pTarget);
        let base = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_81e0,
            crate::extra_data::access::save_form(e, crate::word_as(target))
        )
        .into_ret()
        .u32();
        let parts = e.vcall(base, 0x180, &args![]).u32();
        let mut part = 0u32;
        let mut cast_ray = false;
        let command = e.get(hit, HitData::pVATSCommand);
        if command != 0 {
            let wanted = e.mem.u32(command.wrapping_add(0x10));
            if wanted != u32::MAX {
                if parts != 0 {
                    part = typed_call!(
                        crate::forms::FAMILY,
                        0x005e_5130,
                        crate::forms::bgsbodypartdata::bgs_body_part_data_get_body_part_ov2(
                            e,
                            crate::word_as(parts),
                            crate::word_as(wanted)
                        )
                    )
                    .into_ret()
                    .u32();
                    let limb = if part != 0 {
                        typed_call!(
                            crate::forms::FAMILY,
                            0x005e_5300,
                            crate::forms::bgsbodypartdata::fn_005e5300(e, crate::word_as(part))
                        )
                        .into_ret()
                        .u32()
                    } else {
                        0xe
                    };
                    e.set(hit, HitData::eDamageLimb, limb);
                }
            } else {
                let action = e.mem.u32(command);
                if typed_call!(
                    crate::forms::FAMILY,
                    0x0066_de30,
                    crate::forms::actionpoints::action_points_is_melee_attack_action(
                        e,
                        crate::word_as(action)
                    )
                )
                .into_ret()
                .bool()
                {
                    if typed_call!(
                        crate::forms::FAMILY,
                        0x0058_cba0,
                        crate::forms::methods::hit_me_get_offset(
                            e,
                            crate::word_as(hit),
                            crate::word_as(0x800u32)
                        )
                    )
                    .into_ret()
                    .bool()
                    {
                        e.set(hit, HitData::eDamageLimb, 0);
                    } else {
                        cast_ray = true;
                    }
                } else {
                    e.set(hit, HitData::eDamageLimb, 0xe);
                }
            }
        } else if projectile != 0 {
            let target = e.get(hit, HitData::pTarget);
            let impact = typed_call!(
                crate::ai::FAMILY,
                0x009c_3ee0,
                crate::ai::projectile::fn_009c3ee0(
                    e,
                    crate::word_as(projectile),
                    crate::word_as(target)
                )
            )
            .into_ret()
            .u32();
            if impact != 0 {
                let limb = e.mem.u32(impact.wrapping_add(0x24));
                e.set(hit, HitData::eDamageLimb, limb);
                part = typed_call!(
                    crate::forms::FAMILY,
                    0x005e_50f0,
                    crate::forms::bgsbodypartdata::bgs_body_part_data_get_body_part(
                        e,
                        crate::word_as(parts),
                        crate::word_as(limb)
                    )
                )
                .into_ret()
                .u32();
                for word in 0..3 {
                    let value = e.mem.u32(impact.wrapping_add(4 + 4 * word));
                    set_field(e, hit, HIT_LOCATION + 4 * word, value);
                }
                let direction = e
                    .inline_helper()
                    .call(0x009b_7010, &args![projectile, ebp - 0x3c])
                    .ptr::<()>();
                for word in 0..3 {
                    let value = e.mem.u32(direction.addr() + 4 * word);
                    set_field(e, hit, HIT_DIRECTION + 4 * word, value);
                }
                let direction = hit.addr() + HIT_DIRECTION;
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x004a_0c10,
                    crate::dispatch::math::normalize(e, crate::word_as(direction))
                );
                let normal = typed_call!(
                    crate::pathing::FAMILY,
                    0x004a_0bd0,
                    crate::pathing::point::negated(
                        e,
                        crate::word_as(impact.wrapping_add(0x10)),
                        crate::word_as(ebp - 0x48)
                    )
                )
                .addr();
                typed_call!(
                    crate::pathing::FAMILY,
                    0x0063_c8a0,
                    crate::pathing::point::add_to(
                        e,
                        crate::word_as(direction),
                        crate::word_as(normal)
                    )
                );
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x004a_0c10,
                    crate::dispatch::math::normalize(e, crate::word_as(direction))
                );
            }
        } else {
            cast_ray = true;
        }
        if cast_ray {
            if let Some(picked) = limb_ray(e, hit, parts, ebp) {
                part = picked;
            }
        }
        apply_limb(e, hit, part);
    });
}

/// The ray of [`hit_data_set_targeted_limb`] on its frame (`ebp`): `None`
/// when nothing was hit (the limb stays), else the picked body part (0
/// for none, the limb then -1).
fn limb_ray(e: &mut Engine, hit: Ptr<HitData>, parts: u32, ebp: u32) -> Option<u32> {
    let weapon_position = ebp - 0x54;
    let eye = ebp - 0x60;
    let eye_vector = ebp - 0x6c;
    let start = ebp - 0x78;
    let random = Ptr::new(ebp - 0xb0);
    let aggressor = e.get(hit, HitData::pAggressor);
    typed_call!(
        crate::ai::FAMILY,
        0x008a_5340,
        crate::ai::actor_alert::weapon_position(
            e,
            crate::word_as(aggressor),
            crate::word_as(weapon_position),
            crate::word_as(1u32)
        )
    );
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, eye));
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, eye_vector));
    let aggressor = e.get(hit, HitData::pAggressor);
    typed_call!(
        crate::ai::FAMILY,
        0x008a_ff80,
        crate::ai::actor_melee::eye_vector(
            e,
            crate::word_as(aggressor),
            crate::word_as(eye),
            crate::word_as(eye_vector),
            crate::word_as(0u32)
        )
    );
    for word in 0..3 {
        let value = e.mem.u32(eye + 4 * word);
        e.mem.set_u32(start + 4 * word, value);
    }
    let length = x87_quiet_bits(e.mem.u32(LIMB_RAY_LENGTH));
    typed_call!(
        crate::dispatch::FAMILY,
        0x0045_bb20,
        crate::dispatch::math::times(
            e,
            crate::word_as(eye_vector),
            crate::word_as(ebp - 0x84),
            crate::word_as(length)
        )
    );
    let length = x87_quiet_bits(e.mem.u32(LIMB_RAY_LENGTH));
    let mut found = false;
    typed_call!(
        crate::ai::FAMILY,
        0x009b_7870,
        crate::ai::operations::hitdata_construct(e, crate::word_as(random))
    );
    let aggressor = e.get(hit, HitData::pAggressor);
    let caster = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(aggressor))
    )
    .into_ret()
    .u32();
    if caster != 0 {
        let aggressor = e.get(hit, HitData::pAggressor);
        let not_player = u32::from(aggressor != e.mem.u32(PLAYER_011DEA3C));
        let cast = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x0062_6dd0,
            crate::havok::melee_casters::lookup(
                e,
                crate::word_as(not_player),
                crate::word_as(1u32)
            )
        );
        let source = typed_call!(
            crate::game_update::FAMILY,
            0x0045_43c0,
            crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(caster))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::havok::FAMILY,
            0x0062_6d20,
            crate::havok::hit_caster::hit_caster_add(
                e,
                crate::word_as(cast),
                crate::word_as(source)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x0062_6b30,
            crate::havok::melee_casters::cast(
                e,
                crate::word_as(cast),
                crate::word_as(start),
                crate::word_as(eye_vector),
                crate::word_as(length)
            )
        );
        let collector = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, cast));
        let result = typed_call!(
            crate::havok::FAMILY,
            0x0062_1210,
            crate::havok::camera_caster::has_hits(
                e,
                crate::word_as(collector),
                crate::word_as(ebp - 0xbd)
            )
        )
        .into_ret()
        .u32();
        if typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_09f0,
            crate::cell_refs::fields::tesobjectrefr_read_i8(e, crate::word_as(result))
        )
        .into_ret()
        .bool()
        {
            let mut index = 0i32;
            loop {
                let hits = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0046_0140,
                    crate::dispatch::refs::at_10(e, crate::word_as(collector))
                )
                .addr();
                let count = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, hits))
                    .into_ret()
                    .i32();
                if index >= count {
                    break;
                }
                let hits = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0046_0140,
                    crate::dispatch::refs::at_10(e, crate::word_as(collector))
                )
                .addr();
                let entry = typed_call!(
                    crate::magic::FAMILY,
                    0x0080_7770,
                    crate::magic::telekinesis::element_at(
                        e,
                        crate::word_as(hits),
                        crate::word_as(index as u32)
                    )
                )
                .into_ret()
                .u32();
                let local = ebp - 0x140;
                engine_core::typed_call!(
                    crate::env::FAMILY,
                    0x0063_2d40,
                    crate::env::cast::copy_contact(e, crate::word_as(local), crate::word_as(entry))
                );
                let collidable = e.mem.u32(ebp - 0xf8);
                let body = typed_call!(
                    crate::forms::FAMILY,
                    0x004b_5820,
                    crate::forms::file_records::get_av_object_for_collidable(
                        e,
                        crate::word_as(collidable)
                    )
                )
                .into_ret()
                .u32();
                let reference = typed_call!(
                    crate::scene::FAMILY,
                    0x0056_f930,
                    crate::scene::helpers::reference_for_3d(e, crate::word_as(body))
                )
                .into_ret()
                .u32();
                if reference != 0 && reference == e.get(hit, HitData::pTarget) {
                    let point = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, local));
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0045_8620,
                        crate::cell_refs::tes_p2::fn_00458620(
                            e,
                            crate::word_as(weapon_position),
                            crate::word_as(point)
                        )
                    );
                    let collidable = e.mem.u32(ebp - 0xf8);
                    if typed_call!(
                        crate::forms::FAMILY,
                        0x004b_59f0,
                        crate::forms::operations::globalfunc_query_in_order(
                            e,
                            crate::word_as(collidable)
                        )
                    )
                    .into_ret()
                    .u32()
                        != 0
                    {
                        if !found {
                            found = true;
                            let point =
                                typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, local));
                            typed_call!(
                                crate::cell_refs::FAMILY,
                                0x0045_8620,
                                crate::cell_refs::tes_p2::fn_00458620(
                                    e,
                                    crate::word_as(hit.addr() + HIT_LOCATION),
                                    crate::word_as(point)
                                )
                            );
                            for word in 0..3 {
                                let value = e.mem.u32(eye_vector + 4 * word);
                                set_field(e, hit, HIT_DIRECTION + 4 * word, value);
                            }
                        }
                        let limb = node_limb(e, hit, body);
                        if limb != u32::MAX && limb != 0xe {
                            add_part(e, random, parts, limb);
                        }
                    }
                }
                index += 1;
            }
        }
    }
    if !found {
        let target = e.get(hit, HitData::pTarget);
        let target_root = e.vcall(target, 0x1d0, &args![]).u32() != 0;
        if target_root {
            let aggressor = e.get(hit, HitData::pAggressor);
            if e.vcall(aggressor, 0x1d0, &args![]).u32() != 0 {
                found = pick_limb(e, hit, parts, random, ebp);
            }
        }
    }
    let picked = if found {
        let part = typed_call!(
            crate::magic::FAMILY,
            0x0082_2650,
            crate::magic::effect_processing::magicshaderhiteffect_query_roll(
                e,
                crate::word_as(random)
            )
        )
        .into_ret()
        .u32();
        let limb = if part != 0 {
            typed_call!(
                crate::forms::FAMILY,
                0x005e_5300,
                crate::forms::bgsbodypartdata::fn_005e5300(e, crate::word_as(part))
            )
            .into_ret()
            .u32()
        } else {
            u32::MAX
        };
        e.set(hit, HitData::eDamageLimb, limb);
        Some(part)
    } else {
        None
    };
    typed_call!(
        crate::ai::FAMILY,
        0x009b_78e0,
        crate::ai::operations::hitdata_destruct(e, crate::word_as(random))
    );
    picked
}

/// The target's limb for a collision body: its node (virtual +0xC) or,
/// without one, `009611e0(body)`, through `008b3ef0`.
fn node_limb(e: &mut Engine, hit: Ptr<HitData>, body: u32) -> u32 {
    let node = if e.vcall(body, 0xc, &args![]).u32() != 0 {
        e.vcall(body, 0xc, &args![]).u32()
    } else {
        typed_call!(
            crate::ai::FAMILY,
            0x0096_11e0,
            crate::ai::actor_frame::word_at_18(e, crate::word_as(body))
        )
        .into_ret()
        .u32()
    };
    let target = e.get(hit, HitData::pTarget);
    typed_call!(
        crate::ai::FAMILY,
        0x008b_3ef0,
        crate::ai::actor_dismember::hit_location_for_node(
            e,
            crate::word_as(target),
            crate::word_as(node)
        )
    )
    .into_ret()
    .u32()
}

/// Adds the limb's body part to the weighted random once (weight
/// `005dc980`).
fn add_part(e: &mut Engine, random: Ptr, parts: u32, limb: u32) {
    let part = typed_call!(
        crate::forms::FAMILY,
        0x005e_50f0,
        crate::forms::bgsbodypartdata::bgs_body_part_data_get_body_part(
            e,
            crate::word_as(parts),
            crate::word_as(limb)
        )
    )
    .into_ret()
    .u32();
    if part != 0
        && !e
            .inline_helper()
            .call(0x009b_79d0, &args![random, part])
            .bool()
    {
        let weight = typed_call!(
            crate::scripts::FAMILY,
            0x005d_c980,
            crate::scripts::fields::tesscriptfunctions_read_u8_at_64(e, crate::word_as(part))
        )
        .into_ret()
        .u8();
        e.inline_helper()
            .call(0x009b_7990, &args![random, part, u32::from(weight)]);
    }
}

/// The fallback of the limb ray: the hit location and direction from the
/// two bound centers and a pick from the weapon position.
fn pick_limb(e: &mut Engine, hit: Ptr<HitData>, parts: u32, random: Ptr, ebp: u32) -> bool {
    let target_center = ebp - 0x164;
    let aggressor_center = ebp - 0x170;
    for (actor, out) in [
        (e.get(hit, HitData::pTarget), target_center),
        (e.get(hit, HitData::pAggressor), aggressor_center),
    ] {
        let root = e.vcall(actor, 0x1d0, &args![]).u32();
        let bound = typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, root));
        let center = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, bound));
        for word in 0..3 {
            let value = e.mem.u32(center.wrapping_add(4 * word));
            e.mem.set_u32(out + 4 * word, value);
        }
    }
    let aggressor = e.get(hit, HitData::pAggressor);
    let position = typed_call!(
        crate::ai::FAMILY,
        0x008a_5340,
        crate::ai::actor_alert::weapon_position(
            e,
            crate::word_as(aggressor),
            crate::word_as(ebp - 0x194),
            crate::word_as(1u32)
        )
    )
    .addr();
    let offset = typed_call!(
        crate::pathing::FAMILY,
        0x0043_9ef0,
        crate::pathing::point::subtract(
            e,
            crate::word_as(position),
            crate::word_as(ebp - 0x188),
            crate::word_as(target_center)
        )
    )
    .addr();
    let scale = x87_quiet_bits(e.mem.u32(LIMB_FALLBACK_SCALE));
    let scaled = typed_call!(
        crate::dispatch::FAMILY,
        0x0053_d280,
        crate::dispatch::math::divided(
            e,
            crate::word_as(offset),
            crate::word_as(ebp - 0x17c),
            crate::word_as(scale)
        )
    )
    .addr();
    let location = typed_call!(
        crate::pathing::FAMILY,
        0x0043_9e90,
        crate::pathing::point::add(
            e,
            crate::word_as(target_center),
            crate::word_as(ebp - 0x1a0),
            crate::word_as(scaled)
        )
    )
    .addr();
    for word in 0..3 {
        let value = e.mem.u32(location + 4 * word);
        set_field(e, hit, HIT_LOCATION + 4 * word, value);
    }
    let direction = typed_call!(
        crate::pathing::FAMILY,
        0x0043_9ef0,
        crate::pathing::point::subtract(
            e,
            crate::word_as(target_center),
            crate::word_as(ebp - 0x1ac),
            crate::word_as(aggressor_center)
        )
    )
    .addr();
    for word in 0..3 {
        let value = e.mem.u32(direction + 4 * word);
        set_field(e, hit, HIT_DIRECTION + 4 * word, value);
    }
    let ray = ebp - 0x1c0;
    let origin = ebp - 0x1d0;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x0062_40d0,
        crate::havok::collision_listener::construct_record(e, crate::word_as(ray))
    );
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, origin));
    typed_call!(
        crate::dispatch::FAMILY,
        0x004a_3e00,
        crate::dispatch::math::havok_vector(e, crate::word_as(origin), crate::word_as(ebp - 0x54))
    );
    typed_call!(
        crate::ai::FAMILY,
        0x008a_50f0,
        crate::ai::actor_alert::copy_xyz_from(e, crate::word_as(ray), crate::word_as(origin))
    );
    let length = x87_quiet_bits(e.mem.u32(LIMB_RAY_LENGTH));
    typed_call!(
        crate::ai::FAMILY,
        0x008a_50d0,
        crate::ai::actor_alert::set_lane_3(e, crate::word_as(ray), crate::word_as(length))
    );
    let target = e.get(hit, HitData::pTarget);
    let root = e.vcall(target, 0x1d0, &args![]).u32();
    let picked = typed_call!(
        crate::havok::FAMILY,
        0x00c8_06b0,
        crate::havok::entity_simulation::bhkutilfunctions_update_frame_bytes(
            e,
            crate::word_as(root),
            crate::word_as(ray),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .u32();
    if picked == 0 {
        return false;
    }
    let collidable = typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b560,
        crate::dispatch::scene::loaded_handle(e, crate::word_as(picked))
    )
    .into_ret()
    .u32();
    let body = typed_call!(
        crate::forms::FAMILY,
        0x004b_5820,
        crate::forms::file_records::get_av_object_for_collidable(e, crate::word_as(collidable))
    )
    .into_ret()
    .u32();
    if body != 0 {
        let limb = node_limb(e, hit, body);
        if limb != u32::MAX {
            add_part(e, random, parts, limb);
        }
    }
    true
}

/// The damage part of [`hit_data_set_targeted_limb`].
fn apply_limb(e: &mut Engine, hit: Ptr<HitData>, part: u32) {
    match hit_location_seam(e, hit) {
        Some(0) => {}
        Some(_) => return,
        None => {
            if limb_0xe_step(e, hit) {
                return;
            }
        }
    }
    apply_part(e, hit, part);
}

/// The exe's limb 0xE step (`0x9B6E81` to `0x9B6EBF`): true when it ran.
fn limb_0xe_step(e: &mut Engine, hit: Ptr<HitData>) -> bool {
    if e.get(hit, HitData::eDamageLimb) == 0xe {
        let damage = x87_quiet_bits(e.get(hit, HitData::fHealthDamage));
        e.set(hit, HitData::fTargetedLimbDamage, damage);
        if e.get(hit, HitData::pVATSCommand) != 0 {
            let value = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3e20,
                crate::game_update::readers::setting_float(e, crate::word_as(0x011c_e5d0u32))
            )
            .into_ret()
            .u32();
            let damage = e.get(hit, HitData::fTargetedLimbDamage);
            let damage = x87_store32(x87_mul(x87_load32(damage), x87_m32(e.mem.u32(value))));
            e.set(hit, HitData::fTargetedLimbDamage, damage);
        }
        e.set(hit, HitData::fHealthDamage, x87_store32(0.0));
        return true;
    }
    false
}

/// The part step of [`hit_data_set_targeted_limb`] (`0x9B6EC4` on).
fn apply_part(e: &mut Engine, hit: Ptr<HitData>, part: u32) {
    if part == 0 {
        return;
    }
    // The exe tests the part again here.
    let limb = if part != 0 {
        typed_call!(
            crate::forms::FAMILY,
            0x005e_5300,
            crate::forms::bgsbodypartdata::fn_005e5300(e, crate::word_as(part))
        )
        .into_ret()
        .u32()
    } else {
        u32::MAX
    };
    e.set(hit, HitData::eDamageLimb, limb);
    let target = e.get(hit, HitData::pTarget);
    let owner = if target != 0 {
        target.wrapping_add(0xa4)
    } else {
        0
    };
    let damage = x87_quiet_bits(e.get(hit, HitData::fHealthDamage));
    let limb_damage = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0064_7a30,
        crate::forms::scales::health_percentage(
            e,
            crate::word_as(owner),
            crate::word_as(part),
            crate::word_as(damage)
        )
    ))
    .f64();
    e.set(hit, HitData::fTargetedLimbDamage, x87_store32(limb_damage));
    let target = e.get(hit, HitData::pTarget);
    if e.vcall(target, 0x360, &args![]).bool() {
        let value = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(0x011c_fa40u32))
        )
        .into_ret()
        .u32();
        let damage = e.get(hit, HitData::fTargetedLimbDamage);
        let damage = x87_store32(x87_mul(x87_load32(damage), x87_m32(e.mem.u32(value))));
        e.set(hit, HitData::fTargetedLimbDamage, damage);
    }
    let mut bonus = x87_store32(
        typed_call!(
            crate::sky::FAMILY,
            0x0063_9b20,
            crate::sky::precipitation::float_at_5c(e, crate::word_as(part))
        )
        .into_ret()
        .f64(),
    );
    let weapon = e.get(hit, HitData::pWeapon);
    if weapon == 0
        || typed_call!(
            crate::game_update::FAMILY,
            0x0064_50c0,
            crate::game_update::readers::is_melee(e, crate::word_as(weapon))
        )
        .into_ret()
        .bool()
    {
        bonus = x87_store32(1.0);
    }
    let weapon = e.get(hit, HitData::pWeapon);
    if weapon != 0 {
        let factor = typed_call!(
            crate::ai::FAMILY,
            0x009b_7040,
            crate::ai::methods::hitdata_get_step(e, crate::word_as(Ptr::<()>::new(weapon)))
        )
        .into_ret()
        .f32();
        let damage = e.get(hit, HitData::fTargetedLimbDamage);
        let damage = x87_store32(x87_mul(f64::from(factor), x87_m32(damage)));
        e.set(hit, HitData::fTargetedLimbDamage, damage);
    }
    e.inline_helper().call(
        0x009b_7840,
        &args![hit, f32::from_bits(x87_quiet_bits(bonus))],
    );
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x009b_5170,
            hit_data_initialize_hit_data_ov3(Ptr<HitData>, u32, u32, u32, u32)
        ),
        entry!(
            0x009b_5650,
            hit_data_initialize_hit_data_ov4(Ptr<HitData>, u32, u32, u32, u32)
        ),
        entry!(
            0x009b_58d0,
            hit_data_initialize_impact_data(Ptr<HitData>, u32, u32, f32, u32)
        ),
        entry!(0x009b_6620, hit_data_set_targeted_limb(Ptr<HitData>, u32)),
        entry!(0x009b_7060, hit_data_check_critical_strike(Ptr<HitData>)),
        entry!(0x009b_73d0, hit_data_determine_outcome(Ptr<HitData>)),
    ]
}
