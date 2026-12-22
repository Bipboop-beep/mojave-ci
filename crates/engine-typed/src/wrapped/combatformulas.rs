use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

// Weapon / item methods outside this unit (thiscall on the weapon form unless noted).
/// `TESObjectWEAP::GetCurrentAmmo(holder)` (Xbox PDB).
const WEAPON_GET_CURRENT_AMMO: u32 = 0x0052_5980;
const THREE_QUARTERS_DOUBLE: u32 = 0x0101_de30;
const CONDITION_CURVE_SCALE_DOUBLE: u32 = 0x0105_1680;
const SETTING_DAMAGE_TO_WEAPON_VALUE: u32 = 0x011c_f150;

// ---- x87 helpers -----------------------------------------------------------------------------------

/// The high byte of the x87 status word after a compare with `operand`: C0
/// (`0x01`) when `st0 < operand`, C3 (`0x40`) when equal, nothing when `st0 > operand`, and
/// C0 | C2 | C3 (`0x45`) when either is a NaN.
fn x87_compare(st0: f64, operand: f64) -> u8 {
    if st0.is_nan() || operand.is_nan() {
        0x45
    } else if st0 > operand {
        0x00
    } else if st0 < operand {
        0x01
    } else {
        0x40
    }
}

// ---- small helpers ---------------------------------------------------------------------------------

/// The address a setting getter returns (`ECX` = the setting).
fn setting_pointer(e: &mut Engine, setting: u32) -> u32 {
    typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(setting))
    )
    .into_ret()
    .u32()
}

/// A float setting's value.
fn setting(e: &mut Engine, setting: u32) -> f32 {
    let pointer = setting_pointer(e, setting);
    x87_quiet(e.mem.f32(pointer))
}

// Typed from 00646260
/// The weapon damage setting, changed by the player's perks when the holder has ammunition.
pub fn fn_00646260(e: &mut Engine, holder: Ptr) -> f32 {
    let mut value = setting(e, SETTING_DAMAGE_TO_WEAPON_VALUE);
    let process: Ptr = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, holder))
        .into_ret()
        .ptr();
    let slot_result = e.vcall(process.addr(), 0x148, &[]).u32();
    let form: Ptr = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, slot_result))
        .into_ret()
        .ptr();
    if !form.is_null() {
        let first_ammo = e.call(WEAPON_GET_CURRENT_AMMO, &args![form, holder]).u32();
        if first_ammo != 0 {
            let ammo: Ptr = e.call(WEAPON_GET_CURRENT_AMMO, &args![form, holder]).ptr();
            let object = typed_call!(
                crate::ai::FAMILY,
                0x0092_3000,
                crate::ai::actor_step::member_at_d4(e, crate::word_as(ammo))
            )
            .into_ret()
            .u32();
            value = typed_call!(
                crate::forms::FAMILY,
                0x0059_a030,
                crate::forms::media::ammo_effects_apply(
                    e,
                    crate::word_as(4u32),
                    crate::word_as(object),
                    crate::word_as(x87_quiet(value))
                )
            )
            .into_ret()
            .f32();
        }
    }
    value
}

// Typed from 00646360
/// `CombatFormulas::CalcArmorRating`: the rating scaled by the armour's condition.
pub fn combat_formulas_calc_armor_rating(e: &mut Engine, rating: u16, condition: f32) -> f32 {
    let factor = typed_call!(
        crate::forms::FAMILY,
        0x0064_6d40,
        crate::forms::impact_records::condition_multiplier(e, crate::word_as(x87_quiet(condition)))
    )
    .into_ret()
    .f32();
    crate::native::to_float(x87_mul(rating as f64, factor as f64))
}

// Typed from 00646d00
/// How much of its effect an item keeps at this condition: all of it above three quarters.
pub fn fn_00646d00(e: &mut Engine, condition: f32) -> f32 {
    let threshold: f64 = e.global(THREE_QUARTERS_DOUBLE);
    if x87_compare(condition as f64, threshold) & 0x41 != 0 {
        let scale: f64 = e.global(CONDITION_CURVE_SCALE_DOUBLE);
        crate::native::to_float(x87_sub(
            1.0,
            x87_mul(x87_sub(threshold, condition as f64), scale),
        ))
    } else {
        1.0
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0064_6260, fn_00646260(Ptr) -> f32),
        entry!(0x0064_6360, combat_formulas_calc_armor_rating(u16, f32) -> f32),
        entry!(0x0064_6d00, fn_00646d00(f32) -> f32),
    ]
}
