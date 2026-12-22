use engine_core::prelude::*;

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
/// `BGSEntryPoint::HandleEntryPoint` (`005e58f0`, `cdecl`, five words here).
const HANDLE_ENTRY_POINT: u32 = 0x005e_58f0;
/// The default weapon (the unarmed weapon form) at `011ca278`.
const DEFAULT_WEAPON: u32 = 0x011c_a278;
/// The player character.
const PLAYER: u32 = 0x011d_ea3c;
/// `0.0` (`double`).
const ZERO: u32 = 0x0101_2060;
/// `1.0` (`double`).
const ONE: u32 = 0x0101_2070;
/// `100.0` (`double`).
const HUNDRED_DOUBLE: u32 = 0x0101_7a40;
/// `100.0` (`float`).
const HUNDRED_FLOAT: u32 = 0x0101_6410;
/// `0.05` (`double`, the `float` 0.05 widened).
const FIVE_HUNDREDTHS: u32 = 0x0103_c7c8;

/// The x87 condition bits a compare leaves in the status word's high byte for `st0` compared with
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

/// The parity of the masked condition bits: set when the masked byte has an even number of bits.
fn parity_even(value: u8) -> bool {
    value.count_ones() % 2 == 0
}

/// A compare with 0: the branch is skipped unless `value > 0`.
fn above_zero(e: &Engine, value: f64) -> bool {
    fpu_compare(value, double_at(e, ZERO)) & 0x41 == 0
}

/// A compare with 0: taken (not skipped) when `value <= 0`.
fn at_most_zero(e: &Engine, value: f64) -> bool {
    !parity_even(fpu_compare(value, double_at(e, ZERO)) & 0x41)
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
        e.mem.u32(DEFAULT_WEAPON)
    }
}

/// The weapon's current ammunition's effect list for the aggressor
/// (`TESObjectWEAP::GetCurrentAmmo(weapon, aggressor)`, `00525980`, then `00923000` on it), or
/// 0 without ammunition.
fn ammo_effects(e: &mut Engine, this: Ptr<HitData>) -> u32 {
    let weapon = e.get(this, HitData::pWeapon);
    let aggressor = e.get(this, HitData::pAggressor);
    if e.call(0x0052_5980, &args![weapon, aggressor]).u32() == 0 {
        return 0;
    }
    let weapon = e.get(this, HitData::pWeapon);
    let aggressor = e.get(this, HitData::pAggressor);
    let ammo = e.call(0x0052_5980, &args![weapon, aggressor]).u32();
    typed_call!(
        crate::ai::FAMILY,
        0x0092_3000,
        crate::ai::actor_step::member_at_d4(e, crate::word_as(ammo))
    )
    .into_ret()
    .u32()
}

/// `0059a030(kind, effects, value)` (`cdecl`): the ammunition effects of `kind` applied to the
/// `float` `value`, stored as a `float`.
fn apply_ammo_effects(e: &mut Engine, kind: u32, effects: u32, value: u32) -> u32 {
    x87_store32(
        typed_call!(
            crate::forms::FAMILY,
            0x0059_a030,
            crate::forms::media::ammo_effects_apply(
                e,
                crate::word_as(kind),
                crate::word_as(effects),
                crate::word_as(x87_quiet_bits(value))
            )
        )
        .into_ret()
        .f64(),
    )
}

/// The `1 + 0.05 * GetClampedActorFloatValue(player, 8)` factor of `ReduceDamage` (the player's
/// `ActorValueOwner` at `+0xa4`), both steps stored as `float`s.
fn player_factor(e: &mut Engine) -> u32 {
    let player = e.mem.u32(PLAYER);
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
    let scaled = x87_mul(x87_load32(value), double_at(e, FIVE_HUNDREDTHS));
    x87_store32(x87_add(scaled, 1.0))
}

/// The target's actor value `index` through its `ActorValueOwner` (`+0xa4`) vtable slot `0xc`
/// (`ST0`).
fn target_actor_value(e: &mut Engine, target: u32, index: u32) -> f64 {
    e.vcall(target.wrapping_add(0xa4), 0xc, &args![index]).f64()
}

/// The minimum damage store in [`hit_data_reduce_damage`] (`0x9B6335`). JIP LN NVSE's G77 (JIP's own:
/// in whenever JIP is installed) does the same compare and store in SSE and marks the hit
/// armour-penetrated (`uiFlags` bit 31): the seam is asked with the hit where the store happens.
/// With the word's `INSTALLED` bit clear: one load, nothing asked.
#[inline]
fn armor_penetrated_seam(e: &mut Engine, this: Ptr<HitData>) {
    if e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0 {
        e.site(0x009b_6335, &[this.addr()]);
    }
}

// Typed from 009b5a30
/// `HitData::ReduceDamage`: takes block, armour, threshold, ammunition and perks off a hit on an actor.
pub fn hit_data_reduce_damage(e: &mut Engine, this: Ptr<HitData>, ignore_block: u32) {
    let target = e.get(this, HitData::pTarget);
    if target == 0 || !e.vcall(target, 0x100, &args![]).bool() {
        return;
    }
    let target = e.get(this, HitData::pTarget);
    if e.vcall(target.wrapping_add(0x94), 0x10, &args![]).bool() {
        e.set(this, HitData::fTotalDamage, 0);
        e.set(this, HitData::fHealthDamage, 0);
        e.set(this, HitData::fFatigueDamage, 0);
        return;
    }
    let damage = e.get(this, HitData::fHealthDamage);
    e.set(this, HitData::fTotalDamage, x87_quiet_bits(damage));
    let minimum_scale = setting_bits(e, 0x011c_ed4c);
    let damage = e.get(this, HitData::fHealthDamage);
    let minimum = x87_store32(x87_mul(x87_load32(damage), x87_m32(minimum_scale)));
    if e.get(this, HitData::pWeapon) != 0 {
        let effects = ammo_effects(e, this);
        let fatigue = e.get(this, HitData::fFatigueDamage);
        let fatigue = apply_ammo_effects(e, 5, effects, fatigue);
        e.set(this, HitData::fFatigueDamage, fatigue);
    }
    let hundred = x87_quiet_bits(e.mem.u32(HUNDRED_FLOAT));
    let target = e.get(this, HitData::pTarget);
    let resistance_value = x87_store32(target_actor_value(e, target, 0x12));
    let clamped = typed_call!(
        crate::draw_f::FAMILY,
        0x0040_ebd0,
        crate::draw_f::helpers::float_min(
            e,
            crate::word_as(resistance_value),
            crate::word_as(hundred)
        )
    )
    .into_ret()
    .f64();
    let mut resistance = x87_store32(x87_div(clamped, double_at(e, HUNDRED_DOUBLE)));
    let target = e.get(this, HitData::pTarget);
    if typed_call!(
        crate::ai::FAMILY,
        0x0056_6950,
        crate::ai::movement::force_next_update(e, crate::word_as(target))
    )
    .into_ret()
    .bool()
    {
        let factor = player_factor(e);
        resistance = x87_store32(x87_mul(x87_load32(resistance), x87_m32(factor)));
    }
    if e.get(this, HitData::pWeapon) != 0 {
        let effects = ammo_effects(e, this);
        resistance = apply_ammo_effects(e, 1, effects, resistance);
    }
    let cap = setting_bits(e, 0x011d_1020);
    let cap = x87_store32(x87_div(x87_load32(cap), double_at(e, HUNDRED_DOUBLE)));
    if !parity_even(fpu_compare(x87_load32(cap), x87_load32(resistance)) & 0x05) {
        resistance = x87_quiet_bits(cap);
    }
    let fatigue = e.get(this, HitData::fFatigueDamage);
    let armor_damage = if above_zero(e, x87_load32(fatigue)) {
        0
    } else {
        let damage = x87_quiet_bits(e.get(this, HitData::fHealthDamage));
        x87_store32(
            typed_call!(crate::forms::FAMILY, 0x0064_62e0, crate::forms::entry_conditions::combatformulas_query_setting_damage_to_armor_percentage(e, crate::word_as(damage), crate::word_as(x87_quiet_bits(resistance)))).into_ret().f64(),
        )
    };
    e.set(this, HitData::fArmorDamage, x87_quiet_bits(armor_damage));
    let damage = e.get(this, HitData::fHealthDamage);
    let kept = x87_sub(1.0, x87_load32(resistance));
    e.set(
        this,
        HitData::fHealthDamage,
        x87_store32(x87_mul(kept, x87_m32(damage))),
    );
    let target = e.get(this, HitData::pTarget);
    let threshold_value = x87_store32(target_actor_value(e, target, 0x4c));
    let mut threshold = x87_store32(
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_4010,
            crate::draw_f::helpers::float_max(
                e,
                crate::word_as(threshold_value),
                crate::word_as(0.0f32)
            )
        )
        .into_ret()
        .f64(),
    );
    let target = e.get(this, HitData::pTarget);
    if typed_call!(
        crate::ai::FAMILY,
        0x0056_6950,
        crate::ai::movement::force_next_update(e, crate::word_as(target))
    )
    .into_ret()
    .bool()
    {
        let factor = player_factor(e);
        threshold = x87_store32(x87_mul(x87_load32(threshold), x87_m32(factor)));
    }
    let original_threshold = x87_quiet_bits(threshold);
    if e.get(this, HitData::pWeapon) != 0 {
        let effects = ammo_effects(e, this);
        threshold = apply_ammo_effects(e, 2, effects, threshold);
    }
    if crate::crt::low_byte(ignore_block) == 0 {
        threshold = reduce_damage_block(e, this, threshold);
    }
    threshold = reduce_damage_entry_points(e, this, threshold);
    let marker =
        above_zero(e, x87_load32(original_threshold)) && at_most_zero(e, x87_load32(threshold));
    threshold = x87_store32(
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_4010,
            crate::draw_f::helpers::float_max(
                e,
                crate::word_as(0.0f32),
                crate::word_as(x87_quiet_bits(threshold))
            )
        )
        .into_ret()
        .f64(),
    );
    threshold = reduce_damage_projectiles(e, this, threshold);
    let weapon = e.get(this, HitData::pWeapon);
    if weapon != 0
        && typed_call!(
            crate::forms::FAMILY,
            0x0052_4b40,
            crate::forms::operations::tesobjectweap_address_of_data(e, crate::word_as(weapon))
        )
        .into_ret()
        .bool()
        && typed_call!(
            crate::game_update::FAMILY,
            0x0064_50c0,
            crate::game_update::readers::is_melee(e, crate::word_as(weapon))
        )
        .into_ret()
        .bool()
    {
        let weapon = e.get(this, HitData::pWeapon);
        let value = e.vcall(weapon.wrapping_add(0x9c), 0x10, &args![]).u16();
        let divisor = typed_call!(
            crate::ai::FAMILY,
            0x009b_65d0,
            crate::ai::methods::hitdata_get(
                e,
                crate::word_as(u32::from(value)),
                crate::word_as(1u32)
            )
        )
        .into_ret()
        .i32();
        let divisor = x87_store32(f64::from(divisor));
        let fraction = x87_div(x87_load32(threshold), x87_m32(divisor));
        let kept = x87_store32(x87_sub(1.0, fraction));
        let kept = x87_store32(
            typed_call!(
                crate::draw_f::FAMILY,
                0x0040_4010,
                crate::draw_f::helpers::float_max(
                    e,
                    crate::word_as(x87_quiet_bits(kept)),
                    crate::word_as(0.0f32)
                )
            )
            .into_ret()
            .f64(),
        );
        let damage = e.get(this, HitData::fHealthDamage);
        e.set(
            this,
            HitData::fHealthDamage,
            x87_store32(x87_mul(x87_load32(damage), x87_m32(kept))),
        );
    } else {
        let damage = e.get(this, HitData::fHealthDamage);
        e.set(
            this,
            HitData::fHealthDamage,
            x87_store32(x87_sub(x87_load32(damage), x87_m32(threshold))),
        );
    }
    reduce_damage_finish(e, this, minimum, threshold, marker);
}

/// The block part of `ReduceDamage` (`009b5a30`); returns the threshold.
fn reduce_damage_block(e: &mut Engine, this: Ptr<HitData>, threshold: u32) -> u32 {
    let mut threshold = threshold;
    let target = e.get(this, HitData::pTarget);
    let blocked = if e.vcall(target, 0x234, &args![]).bool() {
        false
    } else {
        let target = e.get(this, HitData::pTarget);
        typed_call!(
            crate::ai::FAMILY,
            0x0089_4d60,
            crate::ai::actor_steps::is_blocking(e, crate::word_as(target))
        )
        .into_ret()
        .bool()
    };
    let target = e.get(this, HitData::pTarget);
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, target));
    let unarmed_block = e.vcall(process, 0x148, &args![]).u32() == 0 && blocked;
    if !blocked {
        return threshold;
    }
    let source = match e.get(this, HitData::pSourceRef) {
        0 => e.get(this, HitData::pAggressor),
        source => source,
    };
    let target = e.get(this, HitData::pTarget);
    if !typed_call!(
        crate::ai::FAMILY,
        0x009a_6ae0,
        crate::ai::combat_utilities::facing::is_target_in_hit_cone(
            e,
            crate::word_as(target),
            crate::word_as(source),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .bool()
    {
        return threshold;
    }
    let target = e.get(this, HitData::pTarget);
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, target));
    let held = if e.vcall(process, 0x148, &args![]).u32() != 0 {
        let target = e.get(this, HitData::pTarget);
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, target));
        let item = e.vcall(process, 0x148, &args![]).u32();
        typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item))
    } else {
        0
    };
    set_flag(e, this, 1, 1);
    let player = e.mem.u32(PLAYER);
    if player == e.get(this, HitData::pTarget) {
        let value = x87_quiet_bits(setting_bits(e, 0x011d_0be4));
        let player = e.mem.u32(PLAYER);
        typed_call!(
            crate::ai::FAMILY,
            0x0094_4380,
            crate::ai::records::set_player_character_f_counter_attack_timer(
                e,
                crate::word_as(player),
                crate::word_as(value)
            )
        );
    }
    let mut drawn = 0u32;
    if held != 0 {
        let target = e.get(this, HitData::pTarget);
        if typed_call!(
            crate::ai::FAMILY,
            0x008a_16d0,
            crate::ai::actor_p3::actor_is_weapon_drawn(e, crate::word_as(target))
        )
        .into_ret()
        .bool()
        {
            drawn = 1;
        }
    }
    let skill_index = if e.get(this, HitData::pWeapon) != 0
        && held != 0
        && (typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_6390,
            crate::cell_refs::methods::modelloader_get_current_weapon(e, crate::word_as(held))
        )
        .into_ret()
        .u32()
            == 2
            || typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_6390,
                crate::cell_refs::methods::modelloader_get_current_weapon(e, crate::word_as(held))
            )
            .into_ret()
            .u32()
                == 1)
    {
        Some(0x26u32)
    } else if e.get(this, HitData::pWeapon) == 0
        || (held != 0
            && typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_6390,
                crate::cell_refs::methods::modelloader_get_current_weapon(e, crate::word_as(held))
            )
            .into_ret()
            .u32()
                == 0)
    {
        Some(0x2d)
    } else {
        None
    };
    let skill = match skill_index {
        Some(index) => {
            let target = e.get(this, HitData::pTarget);
            e.vcall(target.wrapping_add(0xa4), 8, &args![index]).u32()
        }
        None => 0,
    };
    let weapon = e.get(this, HitData::pWeapon);
    let no_block = unarmed_block
        && ((weapon != 0
            && !typed_call!(
                crate::game_update::FAMILY,
                0x0064_50c0,
                crate::game_update::readers::is_melee(e, crate::word_as(weapon))
            )
            .into_ret()
            .bool())
            || e.get(this, HitData::pSourceRef) != 0);
    let percent = if no_block {
        0
    } else {
        x87_store32(
            typed_call!(
                crate::forms::FAMILY,
                0x0064_63a0,
                crate::forms::entry_conditions::combatformulas_query_setting_block_skill_base(
                    e,
                    crate::word_as(skill)
                )
            )
            .into_ret()
            .f64(),
        )
    };
    e.set(this, HitData::fPercentBlocked, percent);
    let percent = e.get(this, HitData::fPercentBlocked);
    if above_zero(e, x87_load32(percent)) {
        threshold = x87_store32(x87_add(x87_load32(threshold), x87_m32(percent)));
    }
    set_flag(e, this, 2, drawn);
    threshold
}

/// The entry-point part of `ReduceDamage` (`009b5a30`); returns the threshold.
fn reduce_damage_entry_points(e: &mut Engine, this: Ptr<HitData>, threshold: u32) -> u32 {
    e.with_stack(8, |e, locals| {
        let lowered = locals.addr();
        let raised = lowered + 4;
        e.mem.set_u32(lowered, 0);
        if e.get(this, HitData::pAggressor) != 0 {
            if e.get(this, HitData::pWeapon) == 0 {
                let weapon = typed_call!(
                    crate::forms::FAMILY,
                    0x0048_39c0,
                    crate::forms::tesform::form_by_id(e, crate::word_as(0x1f4u32))
                )
                .into_ret()
                .u32();
                e.set(this, HitData::pWeapon, weapon);
            }
            let aggressor = e.get(this, HitData::pAggressor);
            let weapon = e.get(this, HitData::pWeapon);
            let target = e.get(this, HitData::pTarget);
            e.call(
                HANDLE_ENTRY_POINT,
                &args![0x3au32, aggressor, weapon, target, lowered],
            );
        }
        e.mem.set_u32(raised, 0);
        if e.get(this, HitData::pTarget) != 0 {
            let weapon = weapon_or_default(e, this);
            let target = e.get(this, HitData::pTarget);
            let aggressor = e.get(this, HitData::pAggressor);
            e.call(
                HANDLE_ENTRY_POINT,
                &args![0x38u32, target, aggressor, weapon, raised],
            );
        }
        let lowered = e.mem.u32(lowered);
        let raised = e.mem.u32(raised);
        let value = x87_sub(x87_load32(threshold), x87_m32(lowered));
        x87_store32(x87_add(value, x87_m32(raised)))
    })
}

/// The projectile split of `ReduceDamage` (`009b5a30`); returns the threshold.
fn reduce_damage_projectiles(e: &mut Engine, this: Ptr<HitData>, threshold: u32) -> u32 {
    let aggressor = e.get(this, HitData::pAggressor);
    if aggressor == 0 || typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, aggressor)) == 0
    {
        return threshold;
    }
    let aggressor = e.get(this, HitData::pAggressor);
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, aggressor));
    if e.vcall(process, 0x148, &args![]).u32() == 0 {
        return threshold;
    }
    let aggressor = e.get(this, HitData::pAggressor);
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, aggressor));
    let item = e.vcall(process, 0x148, &args![]).u32();
    if !e.call(0x004b_da70, &args![item, 0xcu32]).bool() {
        return threshold;
    }
    if !above_zero(e, x87_load32(threshold)) {
        return threshold;
    }
    let weapon = e.get(this, HitData::pWeapon);
    let aggressor = e.get(this, HitData::pAggressor);
    let projectiles = e
        .call(0x0052_5b20, &args![weapon, 1u32, 0u32, aggressor])
        .u8();
    x87_store32(x87_div(x87_m32(threshold), f64::from(projectiles)))
}

/// Shows the hit marker of `ReduceDamage` (`009b5a30`): `00709c60(marker)` for the player as
/// target, else `00709c80(marker)` for the player as aggressor unless the target's vtable slot
/// `0x22c` (with 0) is true.
fn reduce_damage_marker(e: &mut Engine, this: Ptr<HitData>, marker: bool) {
    let player = e.mem.u32(PLAYER);
    if e.get(this, HitData::pTarget) == player {
        typed_call!(
            crate::interface::FAMILY,
            0x0070_9c60,
            crate::interface::interface_cpp_p3::fn_00709c60(e, crate::word_as(u32::from(marker)))
        );
        return;
    }
    let player = e.mem.u32(PLAYER);
    if e.get(this, HitData::pAggressor) != player {
        return;
    }
    let target = e.get(this, HitData::pTarget);
    if !e.vcall(target, 0x22c, &args![0u32]).bool() {
        typed_call!(
            crate::interface::FAMILY,
            0x0070_9c80,
            crate::interface::interface_cpp_p3::fn_00709c80(e, crate::word_as(u32::from(marker)))
        );
    }
}

/// The end of `ReduceDamage` (`009b5a30`), from the ammunition effects of kind 0 on.
fn reduce_damage_finish(
    e: &mut Engine,
    this: Ptr<HitData>,
    minimum: u32,
    threshold: u32,
    marker: bool,
) {
    if e.get(this, HitData::pWeapon) != 0 {
        let effects = ammo_effects(e, this);
        let damage = e.get(this, HitData::fHealthDamage);
        let damage = apply_ammo_effects(e, 0, effects, damage);
        e.set(this, HitData::fHealthDamage, damage);
    }
    if e.get(this, HitData::pWeapon) != 0 {
        let aggressor = e.get(this, HitData::pAggressor);
        let weapon = e.get(this, HitData::pWeapon);
        let target = e.get(this, HitData::pTarget);
        e.call(
            HANDLE_ENTRY_POINT,
            &args![0u32, aggressor, weapon, target, this.addr() + 0x14],
        );
    }
    let fatigue = e.get(this, HitData::fFatigueDamage);
    if at_most_zero(e, x87_load32(fatigue)) {
        let damage = e.get(this, HitData::fHealthDamage);
        let over = x87_store32(x87_sub(x87_load32(damage), x87_m32(minimum)));
        let least = typed_call!(
            crate::draw_f::FAMILY,
            0x0040_ebd0,
            crate::draw_f::helpers::float_min(
                e,
                crate::word_as(x87_quiet_bits(threshold)),
                crate::word_as(x87_quiet_bits(over))
            )
        )
        .into_ret()
        .f64();
        let scale = setting_bits(e, 0x011c_f0fc);
        let extra = x87_store32(x87_mul(x87_load32(scale), least));
        let armor = e.get(this, HitData::fArmorDamage);
        e.set(
            this,
            HitData::fArmorDamage,
            x87_store32(x87_add(x87_load32(armor), x87_m32(extra))),
        );
    }
    let damage = e.get(this, HitData::fHealthDamage);
    if fpu_compare(x87_load32(minimum), x87_load32(damage)) & 0x41 == 0 {
        armor_penetrated_seam(e, this);
        e.set(this, HitData::fHealthDamage, x87_quiet_bits(minimum));
        reduce_damage_marker(e, this, marker);
        let aggressor = e.get(this, HitData::pAggressor);
        if aggressor != 0
            && typed_call!(
                crate::ai::FAMILY,
                0x0056_6950,
                crate::ai::movement::force_next_update(e, crate::word_as(aggressor))
            )
            .into_ret()
            .bool()
        {
            let aggressor = e.get(this, HitData::pAggressor);
            typed_call!(
                crate::ai::FAMILY,
                0x008d_5cb0,
                crate::ai::followerbarks::follower_barks_trigger_follower_bark(
                    e,
                    crate::word_as(aggressor),
                    crate::word_as(9u32)
                )
            );
        }
    } else if marker {
        reduce_damage_marker(e, this, marker);
    }
    let weapon = e.get(this, HitData::pWeapon);
    if weapon != 0
        && typed_call!(
            crate::ai::FAMILY,
            0x009b_6600,
            crate::ai::fields::middle_high_process_get_weapon_enchantment_visuals(
                e,
                crate::word_as(weapon)
            )
        )
        .into_ret()
        .i32()
            != -1
    {
        let hundred = x87_quiet_bits(e.mem.u32(HUNDRED_FLOAT));
        let weapon = e.get(this, HitData::pWeapon);
        let index = typed_call!(
            crate::ai::FAMILY,
            0x009b_6600,
            crate::ai::fields::middle_high_process_get_weapon_enchantment_visuals(
                e,
                crate::word_as(weapon)
            )
        )
        .addr();
        let target = e.get(this, HitData::pTarget);
        let value = x87_store32(target_actor_value(e, target, index));
        let clamped = typed_call!(
            crate::draw_f::FAMILY,
            0x0040_ebd0,
            crate::draw_f::helpers::float_min(e, crate::word_as(value), crate::word_as(hundred))
        )
        .into_ret()
        .f64();
        let fraction = x87_store32(x87_div(clamped, double_at(e, HUNDRED_DOUBLE)));
        let fraction_value = x87_load32(fraction);
        if above_zero(e, fraction_value)
            && !parity_even(fpu_compare(fraction_value, double_at(e, ONE)) & 0x41)
        {
            let damage = e.get(this, HitData::fHealthDamage);
            let kept = x87_sub(1.0, fraction_value);
            e.set(
                this,
                HitData::fHealthDamage,
                x87_store32(x87_mul(kept, x87_m32(damage))),
            );
        }
    }
    let fatigue = e.get(this, HitData::fFatigueDamage);
    let total = e.get(this, HitData::fTotalDamage);
    if above_zero(e, x87_load32(fatigue)) && above_zero(e, x87_load32(total)) {
        let damage = e.get(this, HitData::fHealthDamage);
        let total = e.get(this, HitData::fTotalDamage);
        let ratio = x87_store32(x87_div(x87_load32(damage), x87_m32(total)));
        let fatigue = e.get(this, HitData::fFatigueDamage);
        e.set(
            this,
            HitData::fFatigueDamage,
            x87_store32(x87_mul(x87_load32(fatigue), x87_m32(ratio))),
        );
    }
    let player = e.mem.u32(PLAYER);
    if e.get(this, HitData::pTarget) == player
        && typed_call!(
            crate::game_update::FAMILY,
            0x0052_5430,
            crate::game_update::readers::word_8_set(e, crate::word_as(0x011f_2250u32))
        )
        .into_ret()
        .bool()
    {
        for offset in [0x14u32, 0x18, 0x1c, 0x20, 0x28, 0x2c] {
            let scale = setting_bits(e, 0x011c_e9f0);
            let value = field(e, this, offset);
            set_field(
                e,
                this,
                offset,
                x87_store32(x87_mul(x87_load32(value), x87_m32(scale))),
            );
        }
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(
        0x009b_5a30,
        hit_data_reduce_damage(Ptr<HitData>, u32)
    )]
}
