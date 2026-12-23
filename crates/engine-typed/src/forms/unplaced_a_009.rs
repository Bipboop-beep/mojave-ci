//! AI, actor-value, weapon DPS, and condition formula helpers converted from batch
//! `unplaced-a-009`.

use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

use super::FAMILY;
use crate::{ai, cell_refs, crt, draw_f, extra_data, game_update, multibound, pathing};

/// `24.0` (`f64`).
const HOURS_PER_DAY: u32 = 0x0103_56d8;
/// `0.0` (`f64`).
const DOUBLE_ZERO: u32 = 0x0101_2060;
/// `1.0` (`f64`).
const DOUBLE_ONE: u32 = 0x0101_2070;
/// `2.0` (`f64`).
const DOUBLE_TWO: u32 = 0x0101_1590;
/// `10.0` (`f64`).
const DOUBLE_TEN: u32 = 0x0102_0758;
/// `100.0` (`f64`).
const DOUBLE_HUNDRED: u32 = 0x0101_7a40;
/// Mod-effect `0xC` damage multiplier (`1.3`, `f64`).
const MOD_DAMAGE_FACTOR: u32 = 0x0105_1678;
/// Upper bound (`100.0`, `f32`) for critical-chance clamping.
const CRITICAL_MAX: u32 = 0x0101_6410;
/// Critical-chance factor (`f64`).
const CRITICAL_FACTOR: u32 = 0x0101_6408;
/// Bonus damage multipliers (`f32`) controlled by `flag_a` and `flag_b`.
const FLAG_A_FACTOR: u32 = 0x0101_62c0;
const FLAG_B_FACTOR: u32 = 0x0105_0ff8;
/// Player character pointer global.
const PLAYER_POINTER: u32 = 0x011d_ea3c;

/// 16-byte rows of four game-setting pointers read by `pick_range_table_values`.
const RANGE_TABLE: u32 = 0x011c_d680;
/// Parallel word and setting-pointer tables read by `read_setting_table_row`.
const WORD_TABLE: u32 = 0x0119_b144;
const SETTING_TABLE_ROW: u32 = 0x0119_b17c;
/// Setting-pointer tables indexed by kind in `calculate_spread_amount`.
const SPREAD_TABLE_A: u32 = 0x0119_b194;
const SPREAD_TABLE_B: u32 = 0x0119_b1ac;

/// Game settings used by `calculate_pickpocket_chance`.
const PICKPOCKET_FIRST: (u32, u32) = (0x011c_def8, 0x011c_d8e4);
const PICKPOCKET_SECOND: (u32, u32) = (0x011c_d48c, 0x011c_dec8);
const PICKPOCKET_THIRD: (u32, u32) = (0x011c_da88, 0x011c_d8a8);
const PICKPOCKET_MINIMUM: u32 = 0x011c_dffc;
const PICKPOCKET_MAXIMUM: u32 = 0x011c_da40;

/// Game settings used by `calculate_weapon_dps`.
const DAMAGE_SETTING: u32 = 0x011c_e2c0;
const SKILL_BASE_SETTING: u32 = 0x011c_ece8;
const SKILL_SCALE_SETTING: u32 = 0x011c_f350;
const UNARMED_SETTING: u32 = 0x011c_f810;
const PLAYER_RATE_SETTING: u32 = 0x011c_f6c0;
const RATE_SETTING: u32 = 0x011c_fbf0;
const ATTACK_SETTING_A: u32 = 0x011c_eef0;
const ATTACK_SETTING_B: u32 = 0x011c_f21c;
const CLIP_SETTING: u32 = 0x011c_f888;

/// Game settings used by `calculate_medicine_effectiveness` and `calculate_survival_effectiveness`.
const MEDICINE_BASE: u32 = 0x011d_17d0;
const MEDICINE_FACTOR: u32 = 0x011d_1674;
const SURVIVAL_BASE: u32 = 0x011d_1854;
const SURVIVAL_FACTOR: u32 = 0x011d_1a54;

/// Game settings and format strings used by `format_limb_condition_string`.
const STAGE_NAME_SETTING: u32 = 0x011d_30b4;
const BROKEN_NAME_SETTING: u32 = 0x011d_41a4;
const FORMAT_TWO: u32 = 0x0101_2058;
const FORMAT_ONE: u32 = 0x0101_9f08;

/// Overridable or non-native callees kept as `e.call`.
const HAS_MOD_EFFECT: u32 = 0x004b_da70;
const CURRENT_AMMO: u32 = 0x0052_5980;
const WEAPON_PROJECTILE: u32 = 0x0052_5a90;
const PROJECTILE_COUNT: u32 = 0x0052_5b20;
const CLIP_ROUNDS: u32 = 0x004f_e160;
const HANDLE_ENTRY_POINT: u32 = 0x005e_58f0;
const HEALTH_FACTOR_CURVE: u32 = 0x0064_6d00;
const FORMAT_BOUNDED: u32 = 0x0040_6d00;

/// Returns the address of a float game setting's value (`00403e20`).
fn setting_addr(e: &mut Engine, setting: u32) -> u32 {
    typed_call!(
        game_update::FAMILY,
        0x0040_3e20,
        game_update::readers::setting_float(e, setting)
    )
}

/// Returns the address of an integer game setting's value (`0043d4d0`).
fn int_setting_addr(e: &mut Engine, setting: u32) -> u32 {
    typed_call!(
        multibound::FAMILY,
        0x0043_d4d0,
        multibound::getters::setting_value(e, Ptr::new(setting))
    )
}

/// Truncates `value` via CRT `_ftol2_sse` (`00ec62c0`) and returns the low 32-bit signed word.
fn ftol(e: &mut Engine, value: f64) -> i32 {
    typed_call!(crt::FAMILY, 0x00ec_62c0, crt::math::ftol2_sse(e, value); registers value).i32()
}

use super::aiformulas::load as load_f32;

/// Reads a `f32` memory operand for x87 arithmetic (`x87_m32`).
fn operand_f32(e: &Engine, address: u32) -> f64 {
    x87_m32(e.mem.u32(address))
}

/// Reads a float game setting via `FLD dword`.
fn setting_load(e: &mut Engine, setting: u32) -> f64 {
    let addr = setting_addr(e, setting);
    load_f32(e, addr)
}

/// Rounds an x87 value through a 32-bit float store and reload.
fn round_f32(value: f64) -> f64 {
    x87_load32(x87_store32(value))
}

/// Returns a 32-bit float bit pattern with any signaling NaN quieted.
fn float_result(bits: u32) -> f32 {
    f32::from_bits(x87_quiet_bits(bits))
}

/// Calls `RandomFloat` (`00476b70`) and returns its `ST0` result loaded onto x87.
fn random_float(e: &mut Engine, low_bits: u32, high_bits: u32) -> f64 {
    let v = typed_call!(
        FAMILY,
        0x0047_6b70,
        super::operations::random_float(e, f32::from_bits(low_bits), f32::from_bits(high_bits))
    );
    x87_load32(v.to_bits())
}

/// Calls `float_max` (`00404010`) and returns its `ST0` result loaded onto x87.
fn float_max(e: &mut Engine, first_bits: u32, second_bits: u32) -> f64 {
    let v = typed_call!(
        draw_f::FAMILY,
        0x0040_4010,
        draw_f::helpers::float_max(e, f32::from_bits(first_bits), f32::from_bits(second_bits))
    );
    x87_load32(v.to_bits())
}

/// Returns the `Actor` base pointer `0xA4` bytes before an `ActorValueOwner` (null stays null).
fn owner_actor(owner: u32) -> u32 {
    if owner != 0 {
        owner.wrapping_sub(0xa4)
    } else {
        0
    }
}

/// Returns `s[add] + clamped_float_av(owner, index) * s[scale]` as an `f32`.
fn clamped_linear(e: &mut Engine, owner: u32, index: u32, scale: u32, add: u32) -> f32 {
    let value = typed_call!(
        FAMILY,
        0x0066_ef50,
        super::actorvalue::actor_value_owner_get_clamped_actor_float_value(e, owner, index)
    );
    let scale = setting_addr(e, scale);
    let term = x87_mul(load_f32(e, scale), value);
    let add = setting_addr(e, add);
    let result = x87_store32(x87_add(load_f32(e, add), term));
    float_result(result)
}

/// Reads the weapon's projectile data pointer (`004fd3c0` on `00525a90(weapon, 0)`).
fn projectile_data(e: &mut Engine, weapon: u32) -> u32 {
    let projectile = e.call(WEAPON_PROJECTILE, &args![weapon, 0u32]).u32();
    typed_call!(
        FAMILY,
        0x004f_d3c0,
        super::fields::read_u32_at_84(e, Ptr::new(projectile))
    )
}

/// Returns whether the weapon has a non-null projectile with non-null data.
fn has_projectile_data(e: &mut Engine, weapon: u32) -> bool {
    if e.call(WEAPON_PROJECTILE, &args![weapon, 0u32]).u32() == 0 {
        return false;
    }
    projectile_data(e, weapon) != 0
}

/// Returns the weapon's type enum value (`00446390`).
fn weapon_type(e: &mut Engine, weapon: u32) -> i32 {
    typed_call!(
        cell_refs::FAMILY,
        0x0044_6390,
        cell_refs::methods::modelloader_get_current_weapon(e, Ptr::new(weapon))
    )
}

// Typed from 006429e0
/// Picks a random hour between `from` and `to`, wrapping across midnight by 24 hours when
/// `to < from`.
pub fn random_hour_in_range(e: &mut Engine, from: f32, to: f32) -> f32 {
    let start = x87_load32(from.to_bits());
    let end = x87_load32(to.to_bits());
    let end = if end < start {
        x87_add(end, e.global(HOURS_PER_DAY))
    } else {
        end
    };
    let end_bits = x87_store32(end);
    let random = random_float(e, x87_quiet_bits(from.to_bits()), x87_quiet_bits(end_bits));
    let random = round_f32(random);
    let wrapped = round_f32(x87_sub(random, e.global(HOURS_PER_DAY)));
    let zero: f64 = e.global(DOUBLE_ZERO);
    let result = if wrapped >= zero { wrapped } else { random };
    float_result(x87_store32(result))
}

// Typed from 00642a60
/// Sums setting-weighted terms for level, counts, factors, and weights, truncating each product
/// with `_ftol2_sse` and omitting the count and weight terms when `skip` is non-zero.
#[allow(clippy::too_many_arguments)]
pub fn calculate_weighted_score(
    e: &mut Engine,
    base: i32,
    level: i32,
    count: i32,
    scaled: i32,
    factor: i32,
    first: i32,
    second: i32,
    weight: i32,
    other: i32,
    extra: i32,
    skip: u8,
) -> i32 {
    let offset = setting_addr(e, 0x011c_ddec);
    let scale = setting_addr(e, 0x011c_df38);
    let level_value = f64::from(level);
    let level_base = setting_addr(e, 0x011c_d014);
    let term = x87_sub(level_value, load_f32(e, level_base));
    let term = x87_mul(term, operand_f32(e, scale));
    let term = x87_add(term, operand_f32(e, offset));
    let level_term = ftol(e, term);

    let mut count_term = 0;
    if skip == 0 {
        let per = setting_addr(e, 0x011c_cfe4);
        let product = x87_mul(f64::from(scaled), operand_f32(e, per));
        let add = setting_addr(e, 0x011c_d228);
        let mul = setting_addr(e, 0x011c_dc28);
        let term = x87_mul(f64::from(count), operand_f32(e, mul));
        let term = x87_add(term, operand_f32(e, add));
        let term = x87_mul(term, product);
        count_term = ftol(e, term);
    }

    let factor_setting = setting_addr(e, 0x011c_dfa8);
    let factor_term = ftol(e, load_f32(e, factor_setting)).wrapping_mul(factor);

    let first_value = f64::from(first);
    let first_setting = setting_addr(e, 0x011c_ddc4);
    let first_product = x87_mul(load_f32(e, first_setting), first_value);
    let add = setting_addr(e, 0x011c_d890);
    let second_value = f64::from(second);
    let second_setting = setting_addr(e, 0x011c_ddc4);
    let term = x87_mul(load_f32(e, second_setting), second_value);
    let term = x87_add(term, operand_f32(e, add));
    let term = x87_mul(term, first_product);
    let pair_term = ftol(e, term);

    let mut weight_term = 0;
    if skip == 0 {
        let weight_setting = setting_addr(e, 0x011c_d2d0);
        weight_term = ftol(e, load_f32(e, weight_setting)).wrapping_mul(weight);
    }

    let other_setting = setting_addr(e, 0x011c_d438);
    let other_term = ftol(e, load_f32(e, other_setting)).wrapping_mul(other);

    base.wrapping_add(level_term)
        .wrapping_add(count_term)
        .wrapping_add(factor_term)
        .wrapping_add(pair_term)
        .wrapping_add(weight_term)
        .wrapping_add(other_term)
        .wrapping_add(extra)
}

// Typed from 00642bc0
/// Computes the simplified detection score from range, visibility flags, and held-item factors,
/// returning `1` for sums strictly in `(0.0, 1.0)` and `_ftol2_sse` truncation otherwise.
#[allow(clippy::too_many_arguments)]
pub fn calculate_detection_base(
    e: &mut Engine,
    tenths: i32,
    sign_word: i32,
    distance: f32,
    percent: i32,
    added: i32,
    flag_a: u8,
    flag_b: u8,
    flag_c: u8,
    product_factor: i32,
    held: i32,
    long_range: u8,
) -> i32 {
    let total_setting = setting_addr(e, 0x011c_d7e4);
    let total = x87_store32(load_f32(e, total_setting));
    let flag_b_word = i32::from(flag_b != 0);
    let flag_a_word = i32::from(flag_a != 0);
    let flag_c_word = i32::from(flag_c != 0);

    let low = setting_addr(e, 0x011c_df04);
    let high = setting_addr(e, 0x011c_dd9c);
    let low_again = setting_addr(e, 0x011c_df04);
    let span = x87_sub(load_f32(e, high), operand_f32(e, low_again));
    let tenths_divisor: f64 = e.global(DOUBLE_TEN);
    let fraction = x87_div(f64::from(tenths), tenths_divisor);
    let base_term = x87_mul(span, fraction);
    let base_term = x87_add(base_term, operand_f32(e, low));
    let base_bits = x87_store32(base_term);

    let flag_b_value = f64::from(flag_b_word);
    let weight = setting_addr(e, 0x011c_dfc0);
    let sum = x87_mul(load_f32(e, weight), flag_b_value);
    let sum = x87_add(sum, 1.0);
    let flag_a_value = f64::from(flag_a_word);
    let weight = setting_addr(e, 0x011c_d774);
    let product = x87_mul(load_f32(e, weight), flag_a_value);
    let sum = x87_add(product, sum);
    let flag_c_value = f64::from(flag_c_word);
    let weight = setting_addr(e, 0x011c_dbd4);
    let product = x87_mul(load_f32(e, weight), flag_c_value);
    let sum = x87_add(product, sum);
    let sum = x87_mul(sum, x87_m32(base_bits));
    let base_bits = x87_store32(sum);

    let positive = i32::from(sign_word > 0);
    let range = if long_range != 0 {
        let scale = setting_addr(e, 0x011c_dcbc);
        let range = setting_addr(e, 0x011c_d7d8);
        x87_mul(load_f32(e, scale), operand_f32(e, range))
    } else {
        let range = setting_addr(e, 0x011c_d7d8);
        load_f32(e, range)
    };
    let range_bits = x87_store32(range);
    let ratio = x87_sub(x87_load32(range_bits), x87_m32(distance.to_bits()));
    let ratio = x87_div(ratio, x87_m32(range_bits));
    let ratio_bits = x87_quiet_bits(x87_store32(ratio));
    let clamped = float_max(e, ratio_bits, x87_store32(0.0));
    let clamped_bits = x87_store32(clamped);
    let exponent = setting_addr(e, 0x011c_d304);
    let exponent_value = load_f32(e, exponent);
    let power = typed_call!(
        crt::FAMILY,
        0x00ec_9ac0,
        crt::math_a::pow(e, x87_load32(clamped_bits), exponent_value)
    );
    let power_bits = x87_store32(power);
    let mut scaled_power = x87_quiet_bits(power_bits);
    if positive == 0 {
        let factor = setting_addr(e, 0x011c_d2e8);
        scaled_power = x87_store32(x87_mul(x87_load32(power_bits), operand_f32(e, factor)));
    }

    let per = setting_addr(e, 0x011c_d080);
    let product_term = ftol(e, load_f32(e, per)).wrapping_mul(product_factor);
    let weight = setting_addr(e, 0x011c_e024);
    let first = x87_mul(x87_load32(scaled_power), operand_f32(e, weight));
    let first = x87_store32(x87_mul(first, f64::from(product_term)));
    let first = float_max(e, x87_quiet_bits(first), x87_store32(0.0));
    let first_bits = x87_store32(first);

    let add = setting_addr(e, 0x011c_db84);
    let added_term = x87_add(f64::from(added), operand_f32(e, add));
    let scale = setting_addr(e, 0x011c_d08c);
    let added_bits = x87_store32(x87_mul(load_f32(e, scale), added_term));
    let percent_word = 100i32.wrapping_sub(percent) / 100;
    let percent_bits = x87_store32(f64::from(percent_word));
    let second = x87_mul(f64::from(held), x87_m32(power_bits));
    let second = x87_mul(second, x87_m32(added_bits));
    let second = x87_mul(second, x87_m32(percent_bits));
    let second = x87_store32(second);
    let second = float_max(e, x87_quiet_bits(second), x87_store32(0.0));
    let second_bits = x87_store32(second);
    let _base_times_power = x87_store32(x87_mul(x87_load32(base_bits), x87_m32(power_bits)));

    let sum = x87_add(x87_load32(total), x87_m32(first_bits));
    let sum = x87_add(sum, x87_m32(second_bits));
    let value = x87_load32(x87_store32(sum));
    let one: f64 = e.global(DOUBLE_ONE);
    if value < one && value > e.global::<f64>(DOUBLE_ZERO) {
        1
    } else {
        ftol(e, value)
    }
}

// Typed from 00642e80
/// Divides `value` by setting `011cd240` and truncates when the setting is below `value`,
/// otherwise returns `1`.
pub fn divide_above_threshold(e: &mut Engine, value: f32) -> i32 {
    let mut result = 1;
    let limit = setting_addr(e, 0x011c_d240);
    if load_f32(e, limit) < x87_load32(value.to_bits()) {
        let divisor = setting_addr(e, 0x011c_d240);
        let quotient = x87_div(x87_load32(value.to_bits()), operand_f32(e, divisor));
        result = ftol(e, quotient);
    }
    result
}

// Typed from 00642ed0
/// Computes full actor detection components, writes the three float terms to `out_first`,
/// `out_second`, and `out_third`, and returns the integer detection score.
#[allow(clippy::too_many_arguments)]
pub fn calculate_detection_level(
    e: &mut Engine,
    tenths: i32,
    base: i32,
    sign_word: i32,
    multiplier: i32,
    distance: f32,
    added: i32,
    percent: i32,
    zero_multiplier: u8,
    scaled: i32,
    flag_a: u8,
    flag_b: u8,
    flag_c: u8,
    flag_d: u8,
    flag_e: u8,
    product_factor: i32,
    count: i32,
    long_range: u8,
    flag_f: u8,
    mode: i32,
    out_first: Ptr,
    out_second: Ptr,
    out_third: Ptr,
    subtract_a: i32,
    subtract_b: i32,
    subtract_c: i32,
) -> i32 {
    let total_setting = setting_addr(e, 0x011c_d7e4);
    let total = x87_store32(load_f32(e, total_setting));

    let mut offset = base;
    let start = int_setting_addr(e, 0x011c_d8c0);
    let mut limit = e.mem.i32(start);
    let per = int_setting_addr(e, 0x011c_d13c);
    offset = subtract_b
        .wrapping_sub(subtract_a)
        .wrapping_mul(e.mem.i32(per))
        .wrapping_add(offset);
    let per = int_setting_addr(e, 0x011c_d4c0);
    limit = limit.wrapping_sub(subtract_b.wrapping_mul(e.mem.i32(per)));
    let pair = typed_call!(
        FAMILY,
        0x0064_7b70,
        super::methods::object_get_3(e, limit, 0)
    );
    offset = pair.wrapping_add(offset);
    offset = offset.wrapping_sub(subtract_c);

    let flag_e_word = i32::from(flag_e != 0);
    let flag_d_word = i32::from(flag_d != 0);
    let flag_f_word = i32::from(flag_f != 0);

    let mut mode_bonus = x87_store32(0.0);
    if mode == 1 {
        let bonus = setting_addr(e, 0x011c_dbf8);
        mode_bonus = x87_quiet_bits(e.mem.u32(bonus));
    } else {
        let compare: f64 = e.global(DOUBLE_TWO);
        if f64::from(mode) == compare {
            let bonus = setting_addr(e, 0x011c_d1e0);
            mode_bonus = x87_quiet_bits(e.mem.u32(bonus));
        }
    }

    let low = setting_addr(e, 0x011c_df04);
    let high = setting_addr(e, 0x011c_dd9c);
    let low_again = setting_addr(e, 0x011c_df04);
    let span = x87_sub(load_f32(e, high), operand_f32(e, low_again));
    let tenths_divisor: f64 = e.global(DOUBLE_TEN);
    let fraction = x87_div(f64::from(tenths), tenths_divisor);
    let base_term = x87_mul(span, fraction);
    let base_term = x87_add(base_term, operand_f32(e, low));
    let base_term = x87_store32(base_term);

    let flag_e_value = f64::from(flag_e_word);
    let weight = setting_addr(e, 0x011c_dfc0);
    let sum = x87_mul(load_f32(e, weight), flag_e_value);
    let sum = x87_add(sum, 1.0);
    let flag_d_value = f64::from(flag_d_word);
    let weight = setting_addr(e, 0x011c_d774);
    let product = x87_mul(load_f32(e, weight), flag_d_value);
    let sum = x87_add(product, sum);
    let flag_f_value = f64::from(flag_f_word);
    let weight = setting_addr(e, 0x011c_dbd4);
    let product = x87_mul(load_f32(e, weight), flag_f_value);
    let sum = x87_add(product, sum);
    let sum = x87_add(sum, x87_m32(mode_bonus));
    let sum = x87_mul(sum, x87_m32(base_term));
    let base_bits = x87_store32(sum);

    let held = if zero_multiplier != 0 { 0 } else { multiplier };
    let positive = i32::from(sign_word > 0);
    let flag_b_word = i32::from(flag_b != 0);
    let flag_c_word = i32::from(flag_c != 0);
    let flag_a_word = i32::from(flag_a != 0);

    let range = if long_range != 0 {
        let scale = setting_addr(e, 0x011c_dcbc);
        let range = setting_addr(e, 0x011c_d7d8);
        x87_mul(load_f32(e, scale), operand_f32(e, range))
    } else {
        let range = setting_addr(e, 0x011c_d7d8);
        load_f32(e, range)
    };
    let range_bits = x87_store32(range);
    let ratio = x87_sub(x87_load32(range_bits), x87_m32(distance.to_bits()));
    let ratio = x87_div(ratio, x87_m32(range_bits));
    let ratio_bits = x87_quiet_bits(x87_store32(ratio));
    let clamped = float_max(e, ratio_bits, x87_store32(0.0));
    let clamped_bits = x87_store32(clamped);
    let exponent = setting_addr(e, 0x011c_d304);
    let exponent_value = load_f32(e, exponent);
    let power = typed_call!(
        crt::FAMILY,
        0x00ec_9ac0,
        crt::math_a::pow(e, x87_load32(clamped_bits), exponent_value)
    );
    let power_bits = x87_store32(power);
    let mut scaled_power = x87_quiet_bits(power_bits);
    if positive == 0 && mode != 1 {
        let factor = setting_addr(e, 0x011c_d2e8);
        scaled_power = x87_store32(x87_mul(x87_load32(power_bits), operand_f32(e, factor)));
    }

    let flag_a_value = f64::from(flag_a_word);
    let add = setting_addr(e, 0x011c_d258);
    let per = setting_addr(e, 0x011c_dc80);
    let term = x87_mul(f64::from(scaled), operand_f32(e, per));
    let term = x87_add(term, operand_f32(e, add));
    let term = x87_mul(term, flag_a_value);
    let scaled_bits = x87_store32(term);
    let mut factor_bits = x87_store32(1.0);
    if flag_c_word != 0 {
        let factor = setting_addr(e, 0x011c_d148);
        factor_bits = x87_quiet_bits(e.mem.u32(factor));
    }
    let scaled_bits = x87_store32(x87_mul(x87_load32(scaled_bits), x87_m32(factor_bits)));
    let per = setting_addr(e, 0x011c_d080);
    let product_term = ftol(e, load_f32(e, per)).wrapping_mul(product_factor);
    let weight = setting_addr(e, 0x011c_e024);
    let left = x87_mul(x87_load32(scaled_power), operand_f32(e, weight));
    let right = x87_add(f64::from(product_term), x87_m32(scaled_bits));
    let first = x87_store32(x87_mul(left, right));
    let first = float_max(e, x87_quiet_bits(first), x87_store32(0.0));
    let first_bits = x87_store32(first);
    e.mem.set_u32(out_first.addr(), x87_quiet_bits(first_bits));

    let flag_a_value = f64::from(flag_a_word);
    let weight = setting_addr(e, 0x011c_dd18);
    let sum = x87_mul(load_f32(e, weight), flag_a_value);
    let sum = x87_add(sum, 1.0);
    let flag_c_value = f64::from(flag_c_word);
    let weight = setting_addr(e, 0x011c_d2dc);
    let product = x87_mul(load_f32(e, weight), flag_c_value);
    let sum_bits = x87_store32(x87_add(product, sum));
    let add = setting_addr(e, 0x011c_db84);
    let added_term = x87_add(f64::from(added), operand_f32(e, add));
    let scale = setting_addr(e, 0x011c_d08c);
    let added_bits = x87_store32(x87_mul(load_f32(e, scale), added_term));
    let percent_word = 100i32.wrapping_sub(percent) / 100;
    let percent_bits = x87_store32(f64::from(percent_word));
    let count_factor = if count <= 1 {
        1.0
    } else {
        let one: f64 = e.global(DOUBLE_ONE);
        let extra = x87_sub(f64::from(count), one);
        let weight = setting_addr(e, 0x011c_deec);
        let term = x87_mul(load_f32(e, weight), extra);
        x87_add(term, 1.0)
    };
    let count_bits = x87_store32(count_factor);
    let second = x87_mul(f64::from(held), x87_m32(power_bits));
    let second = x87_mul(second, x87_m32(sum_bits));
    let second = x87_mul(second, x87_m32(added_bits));
    let second = x87_mul(second, x87_m32(percent_bits));
    let second = x87_mul(second, x87_m32(count_bits));
    let second = x87_store32(second);
    let second = float_max(e, x87_quiet_bits(second), x87_store32(0.0));
    let mut second_bits = x87_store32(second);
    if zero_multiplier != 0 {
        let factor = setting_addr(e, 0x011c_d310);
        second_bits = x87_store32(x87_mul(x87_load32(second_bits), operand_f32(e, factor)));
    }
    e.mem
        .set_u32(out_second.addr(), x87_quiet_bits(second_bits));

    let offset_bits = x87_store32(f64::from(offset.wrapping_mul(flag_b_word)));
    let distance_term = x87_store32(x87_mul(x87_load32(base_bits), x87_m32(power_bits)));
    let weight = setting_addr(e, 0x011c_da04);
    let third = x87_sub(x87_load32(distance_term), x87_m32(offset_bits));
    let third_bits = x87_store32(x87_mul(third, operand_f32(e, weight)));
    e.mem.set_u32(out_third.addr(), x87_quiet_bits(third_bits));

    let sum = x87_add(x87_load32(total), x87_m32(first_bits));
    let sum = x87_add(sum, x87_m32(second_bits));
    let sum = x87_add(sum, x87_m32(third_bits));
    let value = x87_load32(x87_store32(sum));
    let one: f64 = e.global(DOUBLE_ONE);
    if value < one && value > e.global::<f64>(DOUBLE_ZERO) {
        1
    } else {
        ftol(e, value)
    }
}

// Typed from 00643400
/// Calculates pickpocket success chance from three setting-weighted terms and clamps the
/// truncated integer result against the minimum and maximum pickpocket settings.
pub fn calculate_pickpocket_chance(e: &mut Engine, first: i32, second: i32, third: f32) -> i32 {
    let add = setting_addr(e, PICKPOCKET_FIRST.0);
    let scale = setting_addr(e, PICKPOCKET_FIRST.1);
    let term = x87_mul(f64::from(first), operand_f32(e, scale));
    let first_bits = x87_store32(x87_add(term, operand_f32(e, add)));
    let add = setting_addr(e, PICKPOCKET_SECOND.0);
    let scale = setting_addr(e, PICKPOCKET_SECOND.1);
    let term = x87_mul(f64::from(second), operand_f32(e, scale));
    let second_bits = x87_store32(x87_add(term, operand_f32(e, add)));
    let add = setting_addr(e, PICKPOCKET_THIRD.0);
    let scale = setting_addr(e, PICKPOCKET_THIRD.1);
    let term = x87_mul(load_f32(e, scale), x87_m32(third.to_bits()));
    let third_bits = x87_store32(x87_add(term, operand_f32(e, add)));
    let sum = x87_add(x87_load32(first_bits), x87_m32(second_bits));
    let sum = x87_add(sum, x87_m32(third_bits));
    let mut result = ftol(e, sum);
    let value = f64::from(result);
    let minimum = setting_addr(e, PICKPOCKET_MINIMUM);
    if load_f32(e, minimum) > value {
        let minimum = setting_addr(e, PICKPOCKET_MINIMUM);
        result = ftol(e, load_f32(e, minimum));
    } else {
        let value = f64::from(result);
        let maximum = setting_addr(e, PICKPOCKET_MAXIMUM);
        if load_f32(e, maximum) < value {
            let maximum = setting_addr(e, PICKPOCKET_MAXIMUM);
            result = ftol(e, load_f32(e, maximum));
        }
    }
    result
}

// Typed from 006434f0
/// Evaluates `(s[11cdb0c] - (level * s[11cd7f0] + s[11cd550])) / 2.0`.
pub fn calculate_level_scaled_half(e: &mut Engine, level: i32, _unused_2: u32) -> f32 {
    let add = setting_addr(e, 0x011c_d550);
    let per = setting_addr(e, 0x011c_d7f0);
    let term = x87_mul(f64::from(level), operand_f32(e, per));
    let term = x87_store32(x87_add(term, operand_f32(e, add)));
    let top = setting_addr(e, 0x011c_db0c);
    let difference = x87_sub(load_f32(e, top), x87_m32(term));
    let divisor: f64 = e.global(DOUBLE_TWO);
    let result = x87_store32(x87_div(difference, divisor));
    float_result(result)
}

// Typed from 00643540
/// Samples a random hour and random float from row `index` of the setting-range table at
/// `011cd680` and writes them to `*hour` and `*value`.
pub fn pick_range_table_values(e: &mut Engine, index: i32, hour: Ptr, value: Ptr) {
    let row = (index as u32).wrapping_shl(4).wrapping_add(RANGE_TABLE);
    let to_setting = e.mem.u32(row + 4);
    let to = setting_addr(e, to_setting);
    let to = float_result(e.mem.u32(to));
    let from_setting = e.mem.u32(row);
    let from = setting_addr(e, from_setting);
    let from = float_result(e.mem.u32(from));
    let picked = typed_call!(FAMILY, 0x0064_29e0, random_hour_in_range(e, from, to));
    e.mem
        .set_u32(hour.addr(), x87_store32(x87_load32(picked.to_bits())));
    let high_setting = e.mem.u32(row + 0xc);
    let high = setting_addr(e, high_setting);
    let high = x87_quiet_bits(e.mem.u32(high));
    let low_setting = e.mem.u32(row + 8);
    let low = setting_addr(e, low_setting);
    let low = x87_quiet_bits(e.mem.u32(low));
    let random = random_float(e, low, high);
    e.mem.set_u32(value.addr(), x87_store32(random));
}

// Typed from 006435c0
/// Computes a randomized amount around `(level * s[11cdc10] * s[tableB[kind]] + 1) *
/// s[11cdc74] * s[tableA[kind]]` spread by `±s[11cd1d4]`.
pub fn calculate_spread_amount(e: &mut Engine, level: i32, kind: i32) -> f32 {
    let level_bits = x87_store32(f64::from(level));
    let base = setting_addr(e, 0x011c_dc74);
    let entry = e
        .mem
        .u32(SPREAD_TABLE_A.wrapping_add((kind as u32).wrapping_mul(4)));
    let factor = setting_addr(e, entry);
    let amount_bits = x87_store32(x87_mul(load_f32(e, base), operand_f32(e, factor)));
    let base = setting_addr(e, 0x011c_dc10);
    let entry = e
        .mem
        .u32(SPREAD_TABLE_B.wrapping_add((kind as u32).wrapping_mul(4)));
    let factor = setting_addr(e, entry);
    let scale_bits = x87_store32(x87_mul(load_f32(e, base), operand_f32(e, factor)));
    let term = x87_mul(x87_load32(level_bits), x87_m32(scale_bits));
    let term = x87_add(term, 1.0);
    let amount_bits = x87_store32(x87_mul(term, x87_m32(amount_bits)));
    let spread = setting_addr(e, 0x011c_d1d4);
    let low = x87_sub(1.0, load_f32(e, spread));
    let low = x87_store32(x87_mul(low, x87_m32(amount_bits)));
    let spread = setting_addr(e, 0x011c_d1d4);
    let high = x87_add(load_f32(e, spread), 1.0);
    let high = x87_store32(x87_mul(high, x87_m32(amount_bits)));
    let random = random_float(e, x87_quiet_bits(low), x87_quiet_bits(high));
    float_result(x87_store32(random))
}

// Typed from 00643670
/// Actor-value derivation callback for health: reads actor value 7 via vtable `+0x20`, clamps
/// it, and delegates to `calculate_actor_health_value`.
pub fn av_derive_health(e: &mut Engine, owner: u32, _unused_2: u32) -> f32 {
    let value = x87_store32(e.vcall(owner, 0x20, &args![7u32]).f64());
    let clamped = typed_call!(
        FAMILY,
        0x0066_f190,
        super::actorvalue::actor_value_clamp_actor_value(
            e,
            7,
            f32::from_bits(x87_quiet_bits(value))
        )
    );
    let clamped = float_result(x87_store32(clamped));
    typed_call!(
        FAMILY,
        0x0064_36c0,
        calculate_actor_health_value(e, owner, clamped)
    )
}

// Typed from 006436c0
/// Derives an actor's base health from `value` according to whether the actor is a PC or NPC,
/// applying NPC health overrides or per-level increments.
pub fn calculate_actor_health_value(e: &mut Engine, owner: u32, value: f32) -> f32 {
    let mut result = x87_store32(0.0);
    let actor = owner_actor(owner);
    let first = e.vcall(actor, 0x218, &args![]).bool();
    let second = e.vcall(actor, 0x360, &args![]).bool();
    if second {
        let add = setting_addr(e, 0x011c_d120);
        let sum = x87_add(x87_load32(value.to_bits()), operand_f32(e, add));
        let scale = setting_addr(e, 0x011c_d270);
        result = x87_store32(x87_mul(load_f32(e, scale), sum));
    } else if first {
        let add = setting_addr(e, 0x011c_d27c);
        let sum = x87_add(x87_load32(value.to_bits()), operand_f32(e, add));
        let scale = setting_addr(e, 0x011c_d544);
        result = x87_store32(x87_mul(load_f32(e, scale), sum));
    }
    let test = (typed_call!(
        ai::FAMILY,
        0x0087_f4e0,
        ai::actor_core_values::base_slot_144(e, Ptr::new(actor))
    ) & 0xff)
        != 0;
    if test && first && !second {
        let object = typed_call!(
            extra_data::FAMILY,
            0x0041_81e0,
            extra_data::access::save_form(e, actor)
        );
        let count = typed_call!(
            FAMILY,
            0x0060_3fc0,
            super::actor_inventory::calculate_health(e, crate::word_as(object), false)
        ) as u32;
        result = x87_store32(f64::from(count));
    } else if second {
        let holder = actor.wrapping_add(0xa4);
        if e.vcall(holder, 0x28, &args![]).u16() > 0 {
            let count = i32::from(e.vcall(holder, 0x28, &args![]).u16()) - 1;
            let weight = setting_addr(e, 0x011c_dea4);
            let term = x87_mul(load_f32(e, weight), f64::from(count));
            result = x87_store32(x87_add(term, x87_m32(result)));
        }
    }
    float_result(result)
}

// Typed from 00643820
/// Actor-value derivation callback for fatigue: reads actor value 7 via vtable `+0x20`, clamps
/// it, and delegates to `calculate_actor_fatigue_value`.
pub fn av_derive_fatigue(e: &mut Engine, owner: u32, _unused_2: u32) -> f32 {
    let value = x87_store32(e.vcall(owner, 0x20, &args![7u32]).f64());
    let clamped = typed_call!(
        FAMILY,
        0x0066_f190,
        super::actorvalue::actor_value_clamp_actor_value(
            e,
            7,
            f32::from_bits(x87_quiet_bits(value))
        )
    );
    let clamped = float_result(x87_store32(clamped));
    typed_call!(
        FAMILY,
        0x0064_3870,
        calculate_actor_fatigue_value(e, owner, clamped)
    )
}

// Typed from 00643870
/// Derives an actor's base fatigue from `value` according to whether the actor is a PC or NPC,
/// applying NPC fatigue overrides or per-level increments.
pub fn calculate_actor_fatigue_value(e: &mut Engine, owner: u32, value: f32) -> f32 {
    let mut result = x87_store32(0.0);
    let actor = owner_actor(owner);
    let first = e.vcall(actor, 0x218, &args![]).bool();
    let second = e.vcall(actor, 0x360, &args![]).bool();
    if second {
        let add = setting_addr(e, 0x011c_d638);
        let scale = setting_addr(e, 0x011c_d7b0);
        let term = x87_mul(x87_load32(value.to_bits()), operand_f32(e, scale));
        result = x87_store32(x87_add(term, operand_f32(e, add)));
    } else if first {
        let add = setting_addr(e, 0x011c_d974);
        let scale = setting_addr(e, 0x011c_e018);
        let term = x87_mul(x87_load32(value.to_bits()), operand_f32(e, scale));
        result = x87_store32(x87_add(term, operand_f32(e, add)));
    }
    let test = (typed_call!(
        ai::FAMILY,
        0x0087_f4e0,
        ai::actor_core_values::base_slot_144(e, Ptr::new(actor))
    ) & 0xff)
        != 0;
    if test && first && !second {
        let object = typed_call!(
            extra_data::FAMILY,
            0x0041_81e0,
            extra_data::access::save_form(e, actor)
        );
        let count = typed_call!(
            FAMILY,
            0x0060_40d0,
            super::actor_inventory::calculate_fatigue(e, crate::word_as(object), true)
        ) as u32;
        result = x87_store32(f64::from(count));
    } else if second {
        let holder = actor.wrapping_add(0xa4);
        if e.vcall(holder, 0x28, &args![]).u16() > 0 {
            let count = i32::from(e.vcall(holder, 0x28, &args![]).u16()) - 1;
            let weight = setting_addr(e, 0x011c_dadc);
            let term = x87_mul(load_f32(e, weight), f64::from(count));
            result = x87_store32(x87_add(term, x87_m32(result)));
        }
    }
    float_result(result)
}

// Typed from 006439d0
/// Actor-value derivation callback: `s[11cd5a4] + clamped_av(0xA) * s[11cd7bc]`.
pub fn av_derive_crit_chance(e: &mut Engine, owner: u32, _unused_2: u32) -> f32 {
    clamped_linear(e, owner, 0xa, 0x011c_d7bc, 0x011c_d5a4)
}

// Typed from 00643a10
/// Actor-value derivation callback: `s[11cde08] + clamped_av(5) * s[11cdd00]`.
pub fn av_derive_carry_weight(e: &mut Engine, owner: u32, _unused_2: u32) -> f32 {
    clamped_linear(e, owner, 5, 0x011c_dd00, 0x011c_de08)
}

// Typed from 00643a50
/// Actor-value derivation callback returning float setting `011cda70`.
pub fn av_derive_constant_setting(e: &mut Engine, _unused_1: u32, _unused_2: u32) -> f32 {
    let value = setting_addr(e, 0x011c_da70);
    float_result(e.mem.u32(value))
}

// Typed from 00643a70
/// Actor-value derivation callback selecting one of five float settings for clamped actor value
/// 7 in `6..=10`, or `0.0` outside that range.
pub fn av_derive_endurance_table(e: &mut Engine, owner: u32, _unused_2: u32) -> f32 {
    let mut result = x87_store32(0.0);
    let value = typed_call!(
        FAMILY,
        0x0066_ef20,
        super::actorvalue::actor_value_owner_get_clamped_actor_value(e, owner, 7)
    ) as u32;
    let chosen = match value.wrapping_sub(6) {
        0 => Some(0x011c_d4d8),
        1 => Some(0x011c_d360),
        2 => Some(0x011c_da10),
        3 => Some(0x011c_d6e4),
        4 => Some(0x011c_dd54),
        _ => None,
    };
    if let Some(chosen) = chosen {
        let value = setting_addr(e, chosen);
        result = x87_quiet_bits(e.mem.u32(value));
    }
    float_result(result)
}

// Typed from 00643b10
/// Actor-value derivation callback: `clamped_av(0xB) * s[11cdb48] + s[11cdee0]`.
pub fn av_derive_ap_linear(e: &mut Engine, owner: u32, _unused_2: u32) -> f32 {
    let add = setting_addr(e, 0x011c_dee0);
    let value = typed_call!(
        FAMILY,
        0x0066_ef50,
        super::actorvalue::actor_value_owner_get_clamped_actor_float_value(e, owner, 0xb)
    );
    let scale = setting_addr(e, 0x011c_db48);
    let term = x87_mul(load_f32(e, scale), value);
    let result = x87_store32(x87_add(term, operand_f32(e, add)));
    float_result(result)
}

// Typed from 00643b50
/// Actor-value derivation callback for actor value `0x11`: adds `floor((clamped_av(5) +
/// s[11cd89c]) * s[11cd12c])` when positive, otherwise returns `0.0`.
pub fn av_derive_unarmed_damage(e: &mut Engine, owner: u32, index: i32) -> f32 {
    let mut result = x87_store32(0.0);
    if index == 0x11 {
        let value = typed_call!(
            FAMILY,
            0x0066_ef50,
            super::actorvalue::actor_value_owner_get_clamped_actor_float_value(e, owner, 5)
        );
        let add = setting_addr(e, 0x011c_d89c);
        let sum = x87_add(load_f32(e, add), value);
        let scale = setting_addr(e, 0x011c_d12c);
        let product = x87_store32(x87_mul(load_f32(e, scale), sum));
        let rounded = typed_call!(
            crt::FAMILY,
            0x0040_6ce0,
            crt::game_wrappers::floor_float(e, f32::from_bits(x87_quiet_bits(product)))
        );
        let rounded = x87_store32(x87_load32(rounded.to_bits()));
        let zero: f64 = e.global(DOUBLE_ZERO);
        if x87_load32(rounded) > zero {
            result = x87_store32(x87_add(x87_load32(result), x87_m32(rounded)));
        }
    }
    float_result(result)
}

// Typed from 00643bd0
/// Actor-value derivation callback delegating to `AiFormulas::AVDeriveSkill(owner, index, 0)`.
pub fn av_derive_skill_direct(e: &mut Engine, owner: u32, index: u32) -> f32 {
    let value = typed_call!(
        FAMILY,
        0x0064_3c90,
        super::aiformulas::ai_formulas_av_derive_skill(e, owner, index, 0)
    );
    float_result(x87_store32(x87_load32(value.to_bits())))
}

// Typed from 00643bf0
/// Reads row `index` from the word table `0119b144` and setting table `0119b17c`, writing the
/// word to `*word` and the resolved float setting to `*value`.
pub fn read_setting_table_row(e: &mut Engine, index: i32, word: Ptr, value: Ptr) {
    let offset = (index as u32).wrapping_mul(4);
    let entry = e.mem.u32(WORD_TABLE.wrapping_add(offset));
    e.mem.set_u32(word.addr(), entry);
    let entry = e.mem.u32(SETTING_TABLE_ROW.wrapping_add(offset));
    let address = setting_addr(e, entry);
    let bits = x87_quiet_bits(e.mem.u32(address));
    e.mem.set_u32(value.addr(), bits);
}

// Typed from 00645380
/// Calculates weapon (or unarmed) damage per second for an actor value owner, preserving x87
/// step order, overridable callees, and the JIP `uNPCPerks` seam at `0x0064_570f`.
#[allow(clippy::too_many_arguments)]
pub fn calculate_weapon_dps(
    e: &mut Engine,
    owner: u32,
    weapon: u32,
    health: f32,
    use_perks: u8,
    item: u32,
    ignore_clip: u8,
    no_jam_index: u8,
    skill_override: i32,
    crit_chance: f32,
    crit_damage_mult: f32,
    flag_a: u8,
    flag_b: u8,
    ammo: u32,
) -> f32 {
    let zero = e.global::<f64>(DOUBLE_ZERO);
    let health_loaded = x87_load32(health.to_bits());
    if health_loaded <= zero {
        return 0.0;
    }
    let mut result = 0f32.to_bits();
    let mut clip_rounds: i32 = 1;
    let mut damage: u32;
    let mut critical = 0f32.to_bits();
    // The initial rate is overwritten on both paths, but its source is read before the callbacks.
    let _initial_rate = x87_quiet_bits(e.global::<u32>(0x0101_6970));
    let mut rate: u32;
    let condition = x87_quiet_bits(health.to_bits());
    let mut mod_flag_clip = 0u8;
    let shots = if weapon != 0 {
        let v = typed_call!(
            FAMILY,
            0x0064_5ca0,
            weapon_shots_per_second_base(e, Ptr::new(weapon))
        );
        x87_store32(x87_load32(v.to_bits()))
    } else {
        1f32.to_bits()
    };
    let mut shots = x87_quiet_bits(shots);
    let mut mod_flag_damage = 0u8;
    let scaled = x87_store32(x87_mul(x87_load32(condition), e.global::<f64>(DOUBLE_TEN)));
    let curve = typed_call!(
        FAMILY,
        0x004b_d510,
        super::inventory_stacks::round_to_multiple(e, f32::from_bits(x87_quiet_bits(scaled)), 1.0)
    );
    let mut jam_index = ftol(e, x87_load32(curve.to_bits()));
    let mut mod_damage = 0f32.to_bits();
    let ammo = if ammo == weapon { 0 } else { ammo };
    let actor = owner_actor(owner);
    let is_player_character = e.vcall(actor, 0x21c, &[]).u8();
    if item != 0 {
        mod_damage = e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), mod_damage);
            let _ = typed_call!(
                FAMILY,
                0x004b_d8d0,
                super::component_queries::item_change_has_mod_effect_active(
                    e,
                    Ptr::new(item),
                    1,
                    slot,
                )
            );
            e.mem.u32(slot.addr())
        });
        mod_flag_clip = e.call(HAS_MOD_EFFECT, &args![item, 2u32]).u8();
        e.call(HAS_MOD_EFFECT, &args![item, 8u32]);
        let sps = typed_call!(
            FAMILY,
            0x0064_5dc0,
            super::impact_records::combat_formulas_get_weapon_shots_per_second(
                e,
                Ptr::new(actor),
                Ptr::new(weapon),
                false,
                Ptr::new(item),
            )
        );
        shots = x87_store32(x87_load32(sps.to_bits()));
        mod_flag_damage = e.call(HAS_MOD_EFFECT, &args![item, 0xcu32]).u8();
    }

    if weapon != 0 {
        let damage_setting = setting_addr(e, DAMAGE_SETTING);
        let base = e.vcall(weapon.wrapping_add(0x9c), 0x10, &[]).u16();
        damage = x87_store32(x87_mul(f64::from(base), x87_m32(e.mem.u32(damage_setting))));
        damage = x87_store32(x87_add(x87_load32(damage), x87_m32(mod_damage)));
        if mod_flag_damage != 0 {
            damage = x87_store32(x87_mul(
                x87_load32(damage),
                e.global::<f64>(MOD_DAMAGE_FACTOR),
            ));
        }
        let ammo = if ammo != 0 {
            ammo
        } else {
            e.call(CURRENT_AMMO, &args![weapon, 0u32]).u32()
        };
        let ammo_data = if ammo != 0 {
            typed_call!(
                ai::FAMILY,
                0x0092_3000,
                ai::actor_step::member_at_d4(e, ammo)
            )
        } else {
            0
        };
        let applied = typed_call!(
            FAMILY,
            0x0059_a030,
            super::media::ammo_effects_apply(
                e,
                0,
                ammo_data,
                f32::from_bits(x87_quiet_bits(damage))
            )
        );
        damage = x87_store32(x87_load32(applied.to_bits()));
        if has_projectile_data(e, weapon) {
            let data = projectile_data(e, weapon);
            let proj_dmg = typed_call!(
                pathing::FAMILY,
                0x006a_78f0,
                pathing::navmesh_search::center_radius(e, Ptr::new(data))
            );
            let count = e
                .call(
                    PROJECTILE_COUNT,
                    &args![weapon, u32::from(mod_flag_damage), 0u32, actor],
                )
                .u8();
            damage = x87_store32(x87_add(
                x87_mul(f64::from(count), x87_load32(proj_dmg.to_bits())),
                x87_m32(damage),
            ));
        }
        match weapon_type(e, weapon) {
            -1 | 0 | 1 | 2 | 13 => {}
            10 | 11 => {
                if has_projectile_data(e, weapon) {
                    let damage_setting = setting_addr(e, DAMAGE_SETTING);
                    let data = projectile_data(e, weapon);
                    let proj_dmg = typed_call!(
                        pathing::FAMILY,
                        0x006a_78f0,
                        pathing::navmesh_search::center_radius(e, Ptr::new(data))
                    );
                    damage = x87_store32(x87_mul(
                        x87_load32(proj_dmg.to_bits()),
                        x87_m32(e.mem.u32(damage_setting)),
                    ));
                }
                jam_index = 10;
            }
            _ => {
                clip_rounds = e
                    .call(CLIP_ROUNDS, &args![weapon, u32::from(mod_flag_clip)])
                    .i32();
            }
        }
        if skill_override == -1 {
            let skill = if owner != 0 {
                let actor_value = typed_call!(
                    ai::FAMILY,
                    0x008d_85e0,
                    ai::actor_steps::word_15c(e, Ptr::new(weapon))
                );
                let value = typed_call!(
                    FAMILY,
                    0x0066_ef50,
                    super::actorvalue::actor_value_owner_get_clamped_actor_float_value(
                        e,
                        owner,
                        actor_value,
                    )
                );
                x87_div(value, e.global::<f64>(DOUBLE_HUNDRED))
            } else {
                1.0
            };
            let base = setting_addr(e, SKILL_BASE_SETTING);
            let scale = setting_load(e, SKILL_SCALE_SETTING);
            let factor = x87_add(x87_mul(scale, skill), x87_m32(e.mem.u32(base)));
            damage = x87_store32(x87_mul(factor, x87_m32(damage)));
        } else {
            let skill = x87_store32(x87_div(
                f64::from(skill_override),
                e.global::<f64>(DOUBLE_HUNDRED),
            ));
            let base = setting_addr(e, SKILL_BASE_SETTING);
            let scale = setting_load(e, SKILL_SCALE_SETTING);
            let factor = x87_add(x87_mul(scale, x87_m32(skill)), x87_m32(e.mem.u32(base)));
            damage = x87_store32(x87_mul(factor, x87_m32(damage)));
        }
        let jip_perks = use_perks == 0
            && e.jip_patches() & engine_core::extend::jip_patches::NPC_PERKS != 0
            && e.site(0x0064_570f, &[actor]).is_some();
        if use_perks != 0 || jip_perks {
            damage = e.with_stack(4, |e, slot| {
                e.mem.set_u32(slot.addr(), damage);
                e.call(HANDLE_ENTRY_POINT, &args![0u32, actor, weapon, actor, slot]);
                e.mem.u32(slot.addr())
            });
        }
        rate = x87_quiet_bits(shots);
        if weapon_type(e, weapon) != 10
            && weapon_type(e, weapon) != 11
            && weapon_type(e, weapon) != 13
        {
            let index = if no_jam_index != 0 { 0 } else { jam_index };
            let rounds = f64::from(clip_rounds);
            let jam = typed_call!(
                FAMILY,
                0x0064_77b0,
                super::impact_records::combat_formulas_get_weapon_condition_jam_mult(e, index)
            );
            let jammed = x87_mul(x87_load32(jam.to_bits()), rounds);
            let reload = typed_call!(FAMILY, 0x0064_5ce0, weapon_reload_time(e, Ptr::new(weapon)));
            rate = x87_store32(x87_add(
                x87_mul(x87_load32(reload.to_bits()), jammed),
                x87_m32(rate),
            ));
        }
        rate = x87_store32(x87_div(f64::from(clip_rounds), x87_m32(rate)));
        let clip_limit_address = int_setting_addr(e, CLIP_SETTING);
        let clip_limit = e.mem.i32(clip_limit_address);
        if (clip_rounds <= clip_limit || ignore_clip != 0)
            && weapon_type(e, weapon) != 1
            && weapon_type(e, weapon) != 2
            && weapon_type(e, weapon) != 0
            && weapon_type(e, weapon) != 10
            && weapon_type(e, weapon) != 13
            && weapon_type(e, weapon) != 11
        {
            let attack = typed_call!(FAMILY, 0x0064_5cc0, weapon_attack_time(e, Ptr::new(weapon)));
            rate = x87_store32(x87_add(x87_load32(attack.to_bits()), x87_m32(rate)));
        }
        let is_npc = actor != e.global::<u32>(PLAYER_POINTER);
        if is_npc
            && typed_call!(
                FAMILY,
                0x004c_0c30,
                super::component_queries::inventorychanges_get_weapon_type(e, Ptr::new(weapon))
            )
        {
            if !typed_call!(
                FAMILY,
                0x0052_4b40,
                super::operations::tesobjectweap_address_of_data(e, Ptr::new(weapon))
            ) {
                let first = typed_call!(
                    FAMILY,
                    0x0064_5c60,
                    weapon_refraction_a(e, Ptr::new(weapon))
                );
                let second = typed_call!(
                    ai::FAMILY,
                    0x0064_5c40,
                    ai::fields::middle_high_process_get_script_refraction_power(
                        e,
                        Ptr::new(weapon)
                    )
                );
                let mean = x87_store32(x87_div(
                    x87_add(x87_load32(second.to_bits()), x87_load32(first.to_bits())),
                    e.global::<f64>(DOUBLE_TWO),
                ));
                let period = x87_store32(x87_div(1.0, x87_load32(shots)));
                if x87_load32(period) < x87_load32(mean) {
                    let extra = x87_store32(x87_sub(x87_load32(mean), x87_m32(period)));
                    rate = x87_store32(x87_add(
                        x87_mul(f64::from(clip_rounds), x87_m32(extra)),
                        x87_m32(rate),
                    ));
                }
            }
            let adjusted = typed_call!(
                FAMILY,
                0x0052_4b40,
                super::operations::tesobjectweap_address_of_data(e, Ptr::new(weapon))
            ) || typed_call!(
                FAMILY,
                0x0064_5c80,
                weapon_has_flag_0x200(e, Ptr::new(weapon))
            );
            if adjusted {
                let first = setting_addr(e, ATTACK_SETTING_A);
                let second = setting_addr(e, ATTACK_SETTING_B);
                let sum = x87_add(x87_load32(e.mem.u32(first)), x87_m32(e.mem.u32(second)));
                let divisor = setting_load(e, ATTACK_SETTING_B);
                rate = x87_store32(x87_mul(x87_div(sum, divisor), x87_m32(rate)));
            }
        }
        let mut chance = 0f32.to_bits();
        let crit_loaded = x87_load32(crit_chance.to_bits());
        if crit_loaded != e.global::<f64>(DOUBLE_ZERO) {
            chance = x87_store32(x87_mul(crit_loaded, e.global::<f64>(DOUBLE_HUNDRED)));
        }
        let chance = if owner != 0 {
            x87_store32(e.vcall(owner, 0xc, &args![0xeu32]).f64())
        } else {
            x87_quiet_bits(chance)
        };
        let scaled_chance = x87_mul(x87_load32(chance), e.global::<f64>(DOUBLE_ONE));
        let weapon_chance = typed_call!(
            ai::FAMILY,
            0x008d_1eb0,
            ai::character::equipped_weight(e, Ptr::new(weapon))
        );
        critical = x87_store32(x87_mul(x87_load32(weapon_chance.to_bits()), scaled_chance));
        let high = x87_quiet_bits(e.global::<u32>(CRITICAL_MAX));
        critical = e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), critical);
            typed_call!(
                game_update::FAMILY,
                0x0053_30e0,
                game_update::image_space::clamp(e, slot.addr(), 0f32.to_bits(), high)
            );
            e.mem.u32(slot.addr())
        });
        critical = x87_store32(x87_mul(
            x87_load32(critical),
            e.global::<f64>(CRITICAL_FACTOR),
        ));
        if weapon != 0
            && typed_call!(
                FAMILY,
                0x0052_4b40,
                super::operations::tesobjectweap_address_of_data(e, Ptr::new(weapon))
            )
            && x87_load32(shots) != e.global::<f64>(DOUBLE_ZERO)
        {
            critical = x87_store32(x87_div(x87_load32(critical), x87_m32(shots)));
        }
    } else {
        if is_player_character != 0 {
            let unarmed = e.vcall(actor, 0x444, &[]).i32();
            damage = x87_store32(f64::from(unarmed));
        } else {
            let value = if owner != 0 {
                x87_store32(e.vcall(owner, 0xc, &args![0x38u32]).f64())
            } else {
                0f32.to_bits()
            };
            let unarmed = setting_load(e, UNARMED_SETTING);
            damage = x87_store32(x87_mul(unarmed, x87_m32(value)));
            let skill = if owner != 0 {
                let value = typed_call!(
                    FAMILY,
                    0x0066_ef50,
                    super::actorvalue::actor_value_owner_get_clamped_actor_float_value(
                        e, owner, 0x2d,
                    )
                );
                x87_div(value, e.global::<f64>(DOUBLE_HUNDRED))
            } else {
                0.0
            };
            let scale = setting_load(e, SKILL_SCALE_SETTING);
            damage = x87_store32(x87_add(x87_mul(scale, skill), x87_m32(damage)));
        }
        let rate_setting = if is_player_character != 0 {
            PLAYER_RATE_SETTING
        } else {
            RATE_SETTING
        };
        let value = setting_addr(e, rate_setting);
        rate = x87_quiet_bits(e.mem.u32(value));
    }

    let factor = x87_store32(
        e.call(
            HEALTH_FACTOR_CURVE,
            &args![x87_quiet_bits(health.to_bits())],
        )
        .f64(),
    );
    damage = x87_store32(x87_mul(x87_load32(damage), x87_m32(factor)));
    let critical_damage = if weapon != 0 {
        let value = typed_call!(
            FAMILY,
            0x0064_5c20,
            weapon_critical_damage(e, Ptr::new(weapon))
        );
        x87_store32(f64::from(value))
    } else {
        0f32.to_bits()
    };
    let mut critical_damage = x87_quiet_bits(critical_damage);
    if x87_load32(crit_damage_mult.to_bits()) != e.global::<f64>(DOUBLE_ZERO)
        && x87_load32(critical_damage) != e.global::<f64>(DOUBLE_ZERO)
    {
        critical_damage = x87_store32(x87_mul(
            x87_load32(critical_damage),
            x87_m32(crit_damage_mult.to_bits()),
        ));
    }
    let factor_a = if flag_a != 0 {
        x87_quiet_bits(e.global::<u32>(FLAG_A_FACTOR))
    } else {
        1f32.to_bits()
    };
    let factor_b = if flag_b != 0 {
        x87_quiet_bits(e.global::<u32>(FLAG_B_FACTOR))
    } else {
        1f32.to_bits()
    };
    let sum = x87_add(
        x87_mul(x87_load32(critical), x87_m32(critical_damage)),
        x87_m32(damage),
    );
    let flags = x87_mul(x87_load32(factor_a), x87_m32(factor_b));
    let total = x87_store32(x87_mul(f64::from(clip_rounds), x87_mul(sum, flags)));
    if x87_load32(rate) != e.global::<f64>(DOUBLE_ZERO) {
        result = x87_store32(x87_div(x87_load32(total), x87_m32(rate)));
    }
    f32::from_bits(x87_quiet_bits(result))
}

// Typed from 00645c20
/// Returns the 16-bit critical damage value at offset `+0x1C0` of a weapon.
pub fn weapon_critical_damage(e: &mut Engine, this: Ptr) -> u16 {
    e.mem.u16(this.addr().wrapping_add(0x1c0))
}

// Typed from 00645c60
/// Returns the float at offset `+0x178` of a weapon, quieting signaling NaNs.
pub fn weapon_refraction_a(e: &mut Engine, this: Ptr) -> f32 {
    x87_quiet(e.mem.f32(this.addr() + 0x178))
}

// Typed from 00645c80
/// Returns whether bit `0x200` is set in the weapon flags word at `+0x12C`.
pub fn weapon_has_flag_0x200(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u32(this.addr() + 0x12c) & 0x200 != 0
}

// Typed from 00645ca0
/// Returns the float at offset `+0x14C` of a weapon, quieting signaling NaNs.
pub fn weapon_shots_per_second_base(e: &mut Engine, this: Ptr) -> f32 {
    x87_quiet(e.mem.f32(this.addr() + 0x14c))
}

// Typed from 00645cc0
/// Returns the float at offset `+0x150` of a weapon, quieting signaling NaNs.
pub fn weapon_attack_time(e: &mut Engine, this: Ptr) -> f32 {
    x87_quiet(e.mem.f32(this.addr() + 0x150))
}

// Typed from 00645ce0
/// Returns the float at offset `+0x154` of a weapon, quieting signaling NaNs.
pub fn weapon_reload_time(e: &mut Engine, this: Ptr) -> f32 {
    x87_quiet(e.mem.f32(this.addr() + 0x154))
}

// Typed from 00649530
/// Computes medicine effectiveness from clamped actor value `0x25` scaled by `011d1674` and
/// offset by `011d17d0`.
pub fn calculate_medicine_effectiveness(e: &mut Engine, owner: Ptr) -> f32 {
    let value = typed_call!(
        FAMILY,
        0x0066_ef50,
        super::actorvalue::actor_value_owner_get_clamped_actor_float_value(e, owner.addr(), 0x25)
    );
    let divisor = f64::from_bits(e.mem.u64(DOUBLE_HUNDRED));
    let fraction = x87_store32(x87_div(value, divisor));
    let base = setting_addr(e, MEDICINE_BASE);
    let factor = setting_addr(e, MEDICINE_FACTOR);
    let product = x87_mul(x87_load32(fraction), operand_f32(e, factor));
    let sum = x87_add(product, operand_f32(e, base));
    f32::from_bits(x87_store32(sum))
}

// Typed from 00649580
/// Computes survival effectiveness from clamped actor value `0x2C` scaled by `011d1a54` and
/// offset by `011d1854`.
pub fn calculate_survival_effectiveness(e: &mut Engine, owner: Ptr) -> f32 {
    let value = typed_call!(
        FAMILY,
        0x0066_ef50,
        super::actorvalue::actor_value_owner_get_clamped_actor_float_value(e, owner.addr(), 0x2c)
    );
    let divisor = f64::from_bits(e.mem.u64(DOUBLE_HUNDRED));
    let fraction = x87_store32(x87_div(value, divisor));
    let base = setting_addr(e, SURVIVAL_BASE);
    let factor = setting_addr(e, SURVIVAL_FACTOR);
    let product = x87_mul(x87_load32(fraction), operand_f32(e, factor));
    let sum = x87_add(product, operand_f32(e, base));
    f32::from_bits(x87_store32(sum))
}

// Typed from 006495d0
/// Formats a limb condition message into `buffer` (`size` bytes) for actor value indices
/// `0x19..=0x1E` (crippled stage) or `0x1F` (broken), leaving `buffer` empty otherwise.
pub fn format_limb_condition_string(e: &mut Engine, value: i32, name: u32, buffer: u32, size: u32) {
    if buffer == 0 {
        return;
    }
    e.mem.set_u8(buffer, 0);
    if value < 0x19 {
        return;
    }
    if value <= 0x1e {
        let text = typed_call!(
            game_update::FAMILY,
            0x0040_3df0,
            game_update::readers::setting_string(e, STAGE_NAME_SETTING)
        );
        if name != 0 {
            e.call(FORMAT_BOUNDED, &args![buffer, size, FORMAT_TWO, name, text]);
        } else {
            e.call(FORMAT_BOUNDED, &args![buffer, size, FORMAT_ONE, text]);
        }
    } else if value == 0x1f {
        let text = typed_call!(
            game_update::FAMILY,
            0x0040_3df0,
            game_update::readers::setting_string(e, BROKEN_NAME_SETTING)
        );
        e.call(FORMAT_BOUNDED, &args![buffer, size, FORMAT_ONE, text]);
    }
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0064_29e0, random_hour_in_range(f32, f32) -> f32),
        entry!(
            0x0064_2a60,
            calculate_weighted_score(i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, u8) -> i32
        ),
        entry!(
            0x0064_2bc0,
            calculate_detection_base(i32, i32, f32, i32, i32, u8, u8, u8, i32, i32, u8) -> i32
        ),
        entry!(0x0064_2e80, divide_above_threshold(f32) -> i32),
        entry!(
            0x0064_2ed0,
            calculate_detection_level(
                i32, i32, i32, i32, f32, i32, i32, u8, i32, u8, u8, u8, u8, u8, i32, i32, u8, u8,
                i32, Ptr, Ptr, Ptr, i32, i32, i32
            ) -> i32
        ),
        entry!(0x0064_3400, calculate_pickpocket_chance(i32, i32, f32) -> i32),
        entry!(0x0064_34f0, calculate_level_scaled_half(i32, u32) -> f32),
        entry!(0x0064_3540, pick_range_table_values(i32, Ptr, Ptr)),
        entry!(0x0064_35c0, calculate_spread_amount(i32, i32) -> f32),
        entry!(0x0064_3670, av_derive_health(u32, u32) -> f32),
        entry!(0x0064_36c0, calculate_actor_health_value(u32, f32) -> f32),
        entry!(0x0064_3820, av_derive_fatigue(u32, u32) -> f32),
        entry!(0x0064_3870, calculate_actor_fatigue_value(u32, f32) -> f32),
        entry!(0x0064_39d0, av_derive_crit_chance(u32, u32) -> f32),
        entry!(0x0064_3a10, av_derive_carry_weight(u32, u32) -> f32),
        entry!(0x0064_3a50, av_derive_constant_setting(u32, u32) -> f32),
        entry!(0x0064_3a70, av_derive_endurance_table(u32, u32) -> f32),
        entry!(0x0064_3b10, av_derive_ap_linear(u32, u32) -> f32),
        entry!(0x0064_3b50, av_derive_unarmed_damage(u32, i32) -> f32),
        entry!(0x0064_3bd0, av_derive_skill_direct(u32, u32) -> f32),
        entry!(0x0064_3bf0, read_setting_table_row(i32, Ptr, Ptr)),
        entry!(
            0x0064_5380,
            calculate_weapon_dps(u32, u32, f32, u8, u32, u8, u8, i32, f32, f32, u8, u8, u32) -> f32
        ),
        entry!(0x0064_5c20, weapon_critical_damage(Ptr) -> u16),
        entry!(0x0064_5c60, weapon_refraction_a(Ptr) -> f32),
        entry!(0x0064_5c80, weapon_has_flag_0x200(Ptr) -> bool),
        entry!(0x0064_5ca0, weapon_shots_per_second_base(Ptr) -> f32),
        entry!(0x0064_5cc0, weapon_attack_time(Ptr) -> f32),
        entry!(0x0064_5ce0, weapon_reload_time(Ptr) -> f32),
        entry!(0x0064_9530, calculate_medicine_effectiveness(Ptr) -> f32),
        entry!(0x0064_9580, calculate_survival_effectiveness(Ptr) -> f32),
        entry!(
            0x0064_95d0,
            format_limb_condition_string(i32, u32, u32, u32)
        ),
    ]
}
