//! Actor value scaling and explosion falloff. Keep the intermediate single-precision stores.
use super::{fields, inventory_stacks, FAMILY};
use crate::{crt, dispatch, game_update, magic, multibound, pathing};
use engine_core::prelude::*;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_load64, x87_m32, x87_mul, x87_quiet_bits, x87_store32,
    x87_sub,
};

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0064_7d10,walk_speed(u32,u32,u32,u8,u8,u8,u8)->f32),
        entry!(0x0064_7960,falloff(f32,f32)->f32),
        entry!(0x0064_79a0,danger_radius(f32,f32,f32)->f32),
        entry!(0x0064_7a30,health_percentage(u32,Ptr,f32)->f32),
        entry!(0x0064_7c00,scaled_magnitude(f32,f32)->f32),
        entry!(0x0064_7fd0,owner_speed(u32)->f32),
        entry!(0x0064_8050,endurance_rate(f32)->f32),
        entry!(0x0067_0700,damage_above_limit(f32,f32)->bool),
    ]
}

fn setting(e: &mut Engine, id: u32) -> u32 {
    let at = typed_call!(
        game_update::FAMILY,
        0x0040_3e20,
        game_update::readers::setting_float(e, id)
    );
    e.mem.u32(at)
}

fn constant(e: &Engine, address: u32) -> f64 {
    x87_load64(e.mem.u64(address))
}

fn quiet_float(bits: u32) -> f32 {
    f32::from_bits(x87_quiet_bits(bits))
}

// Typed from 00647960
pub fn falloff(e: &mut Engine, radius: f32, ratio: f32) -> f32 {
    let remaining = x87_store32(x87_sub(1.0, x87_load32(ratio.to_bits())));
    if x87_load32(remaining) < constant(e, 0x0101_2060) {
        return 0.0;
    }
    let curve = typed_call!(
        pathing::FAMILY,
        0x0045_79e0,
        pathing::point::root_of(e, quiet_float(remaining))
    );
    f32::from_bits(x87_store32(x87_mul(
        f64::from(curve),
        x87_m32(radius.to_bits()),
    )))
}

// Typed from 006479a0
pub fn danger_radius(e: &mut Engine, radius: f32, damage: f32, minimum: f32) -> f32 {
    let ratio = x87_store32(x87_div(
        x87_load32(minimum.to_bits()),
        x87_m32(damage.to_bits()),
    ));
    let value = x87_load32(ratio);
    if !(value <= constant(e, 0x0101_2070) || value.is_nan()) {
        return 0.0;
    }
    typed_call!(
        FAMILY,
        0x0064_7960,
        falloff(e, quiet_float(radius.to_bits()), quiet_float(ratio))
    )
}

// Typed from 00647a30
pub fn health_percentage(e: &mut Engine, owner: u32, other: Ptr, amount: f32) -> f32 {
    if owner == 0 || other.is_null() {
        return 0.0;
    }
    let byte = typed_call!(FAMILY, 0x0064_7ac0, fields::run_read_u8_at_62(e, other));
    let rate = x87_store32(x87_mul(f64::from(byte), constant(e, 0x0101_6408)));
    let health = x87_store32(e.vcall(owner, 4, &args![0x10u32]).f64());
    let zero = constant(e, 0x0101_2060);
    if x87_load32(health) <= zero {
        return quiet_float(amount.to_bits());
    }
    let rate = x87_load32(rate);
    if rate <= zero || rate.is_nan() {
        return 0.0;
    }
    let fraction = x87_div(x87_m32(amount.to_bits()), x87_mul(rate, x87_m32(health)));
    quiet_float(x87_store32(x87_mul(fraction, constant(e, 0x0101_7a40))))
}

// Typed from 00647c00
pub fn scaled_magnitude(e: &mut Engine, input: f32, level: f32) -> f32 {
    let mut value = x87_quiet_bits(input.to_bits());
    let mut scale = x87_store32(x87_div(x87_m32(level.to_bits()), constant(e, 0x0102_0758)));
    if x87_m32(scale) < constant(e, 0x0101_2060) {
        scale = x87_quiet_bits(e.mem.u32(0x0101_7b78));
    }
    if x87_m32(value) > constant(e, 0x0101_2060) {
        let weight = setting(e, 0x011d_003c);
        let remainder = x87_mul(x87_sub(1.0, x87_load32(weight)), x87_m32(value));
        let factor = setting(e, 0x011d_0138);
        let variable = x87_mul(x87_load32(factor), remainder);
        let exponent = quiet_float(setting(e, 0x011d_0c00));
        let curve = typed_call!(
            dispatch::FAMILY,
            0x004d_d130,
            dispatch::forward::renderer_forward_powf(e, quiet_float(scale), exponent)
        );
        let part = x87_mul(f64::from(curve), variable);
        let weight = setting(e, 0x011d_003c);
        value = x87_store32(x87_add(x87_mul(x87_load32(value), x87_m32(weight)), part));
    }
    let magnitude = typed_call!(
        magic::FAMILY,
        0x0040_8860,
        magic::effect_setting::float_abs(e, quiet_float(value))
    );
    if f64::from(magnitude) < constant(e, 0x0101_2070) || magnitude.is_nan() {
        return quiet_float(value);
    }
    let rounded = typed_call!(
        FAMILY,
        0x004b_d510,
        inventory_stacks::round_to_multiple(e, quiet_float(value), 1.0f32)
    );
    f32::from_bits(x87_store32(f64::from(rounded)))
}

// Typed from 00647fd0
pub fn owner_speed(e: &mut Engine, owner: u32) -> f32 {
    let value = e.vcall(owner, 0xc, &args![0x15u32]).f64();
    let fraction = x87_store32(x87_mul(value, constant(e, 0x0103_1148)));
    let base = x87_quiet_bits(setting(e, 0x011d_0cc0));
    let end = setting(e, 0x011d_0e1c);
    let start = setting(e, 0x011d_0cc0);
    let span = x87_sub(x87_load32(end), x87_m32(start));
    let speed = x87_store32(x87_add(x87_mul(span, x87_m32(fraction)), x87_m32(base)));
    if x87_load32(speed) < constant(e, 0x0101_2060) {
        0.0
    } else {
        quiet_float(speed)
    }
}

// Typed from 00648050
pub fn endurance_rate(e: &mut Engine, value: f32) -> f32 {
    let offset = setting(e, 0x011d_05ec);
    let factor = setting(e, 0x011d_0fd8);
    let scaled = x87_mul(x87_load32(value.to_bits()), constant(e, 0x0102_0758));
    quiet_float(x87_store32(x87_add(
        x87_mul(scaled, x87_m32(factor)),
        x87_m32(offset),
    )))
}

// Typed from 00670700
pub fn damage_above_limit(e: &mut Engine, damage: f32, health: f32) -> bool {
    let total = x87_load32(health.to_bits());
    let percent = if total <= constant(e, 0x0101_2060) || total.is_nan() {
        100
    } else {
        let fraction = x87_div(x87_load32(damage.to_bits()), x87_m32(health.to_bits()));
        let scaled = x87_mul(fraction, constant(e, 0x0101_7a40));
        let result = typed_call!(crt::FAMILY, 0x00ec_62c0, crt::math::ftol2_sse(e, scaled));
        crate::word_as::<i32>(engine_core::abi::RetVal::into_ret(result).u32())
    };
    let limit = typed_call!(
        multibound::FAMILY,
        0x0043_d4d0,
        multibound::getters::setting_value(e, Ptr::new(0x011d_6458))
    );
    percent > e.mem.i32(limit)
}

fn weapon_kind(e: &mut Engine, weapon: u32) -> i32 {
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_6390,
        crate::cell_refs::methods::modelloader_get_current_weapon(e, Ptr::new(weapon))
    )
}

fn leg_condition(e: &mut Engine, actor: u32, part: i32) -> f64 {
    f64::from(typed_call!(
        FAMILY,
        0x0064_6800,
        super::component_queries::combat_formulas_get_body_part_condition(
            e,
            Ptr::new(actor),
            part,
            false
        )
    ))
}

fn equipment_penalty(e: &mut Engine, weapon: u32, armor: u32, ignore_weapon: bool) -> u32 {
    let mut penalty = 0u32;
    if armor != 0 {
        let kind = typed_call!(
            FAMILY,
            0x0051_4410,
            super::file_records::query_in_order(e, Ptr::new(armor))
        );
        let setting_id = match kind {
            1 => Some(0x011d_0eac),
            2 => Some(0x011d_0024),
            _ => None,
        };
        if let Some(id) = setting_id {
            penalty = x87_store32(x87_add(0.0, x87_m32(setting(e, id))));
        }
    }
    if weapon != 0
        && !ignore_weapon
        && engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0064_6cb0,
            crate::forms::combat_formulas::two_handed(e, crate::word_as(weapon))
        )
    {
        let id = if weapon_kind(e, weapon) == 8 || weapon_kind(e, weapon) == 9 {
            0x011d_09ac
        } else if weapon_kind(e, weapon) != 2 {
            0x011d_08bc
        } else {
            return penalty;
        };
        penalty = x87_store32(x87_add(x87_load32(penalty), x87_m32(setting(e, id))));
    }
    penalty
}

// Typed from 00647d10
#[allow(clippy::too_many_arguments)] // The seven original arguments are passed by value.
pub fn walk_speed(
    e: &mut Engine,
    actor: u32,
    weapon: u32,
    armor: u32,
    walking: u8,
    ignore_weapon: u8,
    creature: u8,
    skip_override: u8,
) -> f32 {
    let penalty = equipment_penalty(e, weapon, armor, ignore_weapon != 0);
    let first = x87_sub(1.0, leg_condition(e, actor, 0x1d));
    let second = x87_sub(1.0, leg_condition(e, actor, 0x1e));
    let injured = x87_store32(x87_add(second, first));
    let mut factor = if x87_m32(injured) == constant(e, 0x0101_2070) {
        x87_quiet_bits(setting(e, 0x011d_11b8))
    } else if x87_m32(injured) == constant(e, 0x0101_1590) {
        x87_quiet_bits(setting(e, 0x011d_0268))
    } else {
        1f32.to_bits()
    };
    if skip_override == 0 && e.vcall(actor, 8, &args![0x48u32]).u32() != 0 {
        factor = 1f32.to_bits();
    }
    let skill = e.vcall(actor, 0xc, &args![0x15u32]).f64();
    let base = x87_store32(x87_mul(skill, constant(e, 0x0103_1148)));
    let scaled = x87_mul(x87_load32(base), x87_m32(setting(e, 0x011d_0448)));
    let mut speed = x87_quiet_bits(x87_store32(x87_mul(scaled, x87_m32(factor))));
    if creature != 0 && ignore_weapon != 0 {
        speed = x87_store32(x87_mul(x87_load32(speed), x87_m32(setting(e, 0x011d_0c30))));
    }
    speed = x87_store32(x87_mul(x87_sub(1.0, x87_load32(penalty)), x87_m32(speed)));
    if walking != 0 {
        speed = x87_store32(x87_mul(x87_load32(speed), x87_m32(setting(e, 0x011c_fff4))));
    }
    if x87_m32(speed) < constant(e, 0x0101_2060) {
        0.0
    } else {
        quiet_float(speed)
    }
}
