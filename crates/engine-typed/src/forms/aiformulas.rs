//! The AI formulas unit of `fallout shared` (batch forms-002): the derived skill value, the actor
//! value derivation callbacks, the follow radius helpers, the follower distance array and its
//! sort, each as the exe does it.
//!
//! **Native.** The float maths is done in place with the exe's x87 helpers; calls inside this batch
//! are `typed_call!`s. The addresses outside it stay calls by address, exactly as the translation
//! makes them: the setting accessor (`00403e20`), the float steps (`00406ce0`, `004e4450`), the
//! actor value table (`00643bf0`, `0047f060`), the clamped actor value (`0066ef50`,
//! `0066f190`), the actor's class (`00884350`, `005a5f40`), the float pair min/max
//! (`00404010`) and the array helpers (`00558dd0`, `0044ddc0`).
//!
//! Threads: [`Threads::Both`](engine_core::typed::Threads): these run on the main thread and on
//! others, so every float is kept as `f64` and stored as the `f32` the exe stores (`x87::*`).

use super::FAMILY;
use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

/// The vtable of the `BSSimpleArray` instance with RTTI name
/// `.?AV?$BSSimpleArray@UFollowerDist@@$0EAA@@` (read at the word before the vtable: its
/// complete object locator, then the type descriptor).
const FOLLOWER_DIST_ARRAY_VTABLE: u32 = 0x0104_f3e8;

/// `004e4450` (`cdecl`, one `float`, result in ST0; no Xbox PDB name).
const SECOND_SKILL_STEP: u32 = 0x004e_4450;
/// `ActorValueOwner::GetClampedActorFloatValue` (`0066ef50`, engine map; `thiscall`, one word;
/// result in ST0).
const GET_CLAMPED_ACTOR_FLOAT_VALUE: u32 = 0x0066_ef50;
/// `ActorValue::ClampActorValue` (`0066f190`, engine map; `cdecl`: actor value, `float`; result
/// in ST0).
const CLAMP_ACTOR_VALUE: u32 = 0x0066_f190;
/// Settings by the names their static initializers give them:
/// `fFollowSlowdownZoneWidth`, `fFollowStopZoneMinMult`, `fFollowWalkZoneMult`,
/// `fFollowMatchSpeedZoneWidth`, `fFollowSpaceBetweenFollowers` and
/// `iAIDistanceRadiusMinLocation`.
const SETTING_FOLLOW_SLOWDOWN_ZONE_WIDTH: u32 = 0x011c_de74;
const SETTING_FOLLOW_STOP_ZONE_MIN_MULT: u32 = 0x011c_d420;
const SETTING_FOLLOW_WALK_ZONE_MULT: u32 = 0x011c_e00c;
const SETTING_FOLLOW_MATCH_SPEED_ZONE_WIDTH: u32 = 0x011c_d85c;
const SETTING_FOLLOW_SPACE_BETWEEN_FOLLOWERS: u32 = 0x011c_d65c;
const SETTING_DISTANCE_RADIUS_MIN_LOCATION: u32 = 0x011c_de98;
/// The `double` 0.5 at `01011588`.
const HALF_DOUBLE: u32 = 0x0101_1588;

/// The address of a setting's value (`00403e20`).
fn setting(e: &mut Engine, setting: u32) -> u32 {
    typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(setting))
    )
}

/// `FLD dword [address]`.
pub(crate) fn load(e: &Engine, address: u32) -> f64 {
    x87_load32(e.mem.u32(address))
}

// Typed from 006442e0
pub fn fn_006442e0(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), FOLLOWER_DIST_ARRAY_VTABLE);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0084_54f0,
        crate::dispatch::refs::array_clear(e, crate::word_as(this), 1u8)
    );
}

// Typed from 00643c20
pub fn ai_formulas_calculate_derived_skill_value(
    e: &mut Engine,
    base: f32,
    first: f32,
    second: f32,
) -> f32 {
    let mut total = x87_quiet_bits(base.to_bits());
    let scale = setting(e, 0x011c_db30);
    let term = x87_store32(x87_mul(
        x87_load32(first.to_bits()),
        x87_m32(e.mem.u32(scale)),
    ));
    let step = f64::from(typed_call!(
        crate::crt::FAMILY,
        0x0040_6ce0,
        crate::crt::game_wrappers::floor_float(e, crate::word_as(x87_quiet_bits(term)))
    ));
    total = x87_store32(x87_add(step, x87_m32(total)));
    let scale = setting(e, 0x011c_dd84);
    let term = x87_store32(x87_mul(
        x87_load32(second.to_bits()),
        x87_m32(e.mem.u32(scale)),
    ));
    let step = e
        .call(SECOND_SKILL_STEP, &args![x87_quiet_bits(term)])
        .f64();
    total = x87_store32(x87_add(step, x87_m32(total)));
    f32::from_bits(x87_quiet_bits(total))
}

// Typed from 00643c90
pub fn ai_formulas_av_derive_skill(e: &mut Engine, owner: u32, index: u32, use_virtual: u8) -> f32 {
    e.with_stack(8, |e, locals| {
        let entry_word = locals.addr();
        let result = locals.addr() + 4;
        e.mem.set_u32(result, x87_store32(0.0));
        if !typed_call!(
            crate::forms::FAMILY,
            0x0047_f060,
            crate::forms::ai_form::is_skill(e, crate::word_as(index))
        ) {
            return f32::from_bits(e.mem.u32(result));
        }
        e.mem.set_u32(entry_word, 0xffff_ffff);
        typed_call!(
            FAMILY,
            0x0064_3bf0,
            super::unplaced_a_009::read_setting_table_row(
                e,
                crate::word_as(index),
                crate::word_as(entry_word),
                crate::word_as(result)
            )
        );
        let other_index = e.mem.u32(entry_word);
        if other_index != 0xffff_ffff {
            let (other_value, skill) = if use_virtual == 0 {
                let skill = e
                    .call(GET_CLAMPED_ACTOR_FLOAT_VALUE, &args![owner, 0xbu32])
                    .f64();
                let skill = x87_store32(skill);
                let other_value = e
                    .call(GET_CLAMPED_ACTOR_FLOAT_VALUE, &args![owner, other_index])
                    .f64();
                (x87_store32(other_value), skill)
            } else {
                let skill = clamped_sum(e, owner, 0xb);
                let other_value = clamped_sum(e, owner, other_index);
                (other_value, skill)
            };
            let base = f32::from_bits(x87_quiet_bits(e.mem.u32(result)));
            let value = typed_call!(
                FAMILY,
                0x0064_3c20,
                ai_formulas_calculate_derived_skill_value(
                    e,
                    base,
                    f32::from_bits(other_value),
                    f32::from_bits(skill),
                )
            );
            e.mem.set_u32(result, x87_store32(f64::from(value)));
        }
        let object = e.vcall(owner, 0x24, &args![]).u32();
        if object != 0
            && e.vcall(object, 0xf0, &args![]).bool()
            && e.vcall(object, 0x100, &args![]).bool()
            && typed_call!(
                crate::ai::FAMILY,
                0x0088_4350,
                crate::ai::actor_core_packages::class(e, crate::word_as(object))
            ) != 0
        {
            let class = typed_call!(
                crate::ai::FAMILY,
                0x0088_4350,
                crate::ai::actor_core_packages::class(e, crate::word_as(object))
            );
            if typed_call!(
                crate::scripts::FAMILY,
                0x005a_5f40,
                crate::scripts::conditions_p2b::fn_005a5f40(
                    e,
                    crate::word_as(class),
                    crate::word_as(index)
                )
            ) {
                let bonus = setting(e, 0x011c_cf5c);
                let sum = x87_add(x87_load32(e.mem.u32(result)), x87_m32(e.mem.u32(bonus)));
                e.mem.set_u32(result, x87_store32(sum));
            }
        }
        f32::from_bits(x87_quiet_bits(e.mem.u32(result)))
    })
}

/// The owner's vtable +0x04 and +0x18 values of `index` added and clamped
/// (`ActorValue::ClampActorValue`), as the `float` word the exe leaves in the argument slot.
fn clamped_sum(e: &mut Engine, owner: u32, index: u32) -> u32 {
    let first = e.vcall(owner, 0x4, &args![index]).f64();
    let second = e.vcall(owner, 0x18, &args![index]).f64();
    let sum = x87_store32(x87_add(second, first));
    let clamped = e
        .call(CLAMP_ACTOR_VALUE, &args![index, x87_quiet_bits(sum)])
        .f64();
    x87_store32(clamped)
}

/// `(clamped value 7 + s[add]) * s[scale]` as a `float` result.
fn scaled_value_7(e: &mut Engine, owner: u32, add: u32, scale: u32) -> u32 {
    let value = e
        .call(GET_CLAMPED_ACTOR_FLOAT_VALUE, &args![owner, 7u32])
        .f64();
    let add = setting(e, add);
    let sum = x87_add(load(e, add), value);
    let scale = setting(e, scale);
    x87_store32(x87_mul(load(e, scale), sum))
}

// Typed from 00643e40
pub fn fn_00643e40(e: &mut Engine, owner: u32, index: u32) -> f32 {
    let result = match index {
        0x13 => scaled_value_7(e, owner, 0x011c_df78, 0x011c_df44),
        0x14 => scaled_value_7(e, owner, 0x011c_de50, 0x011c_dce8),
        _ => x87_store32(0.0),
    };
    f32::from_bits(x87_quiet_bits(result))
}

// Typed from 00643ed0
pub fn fn_00643ed0(e: &mut Engine, owner: u32, index: u32) -> f32 {
    let mut result = x87_store32(0.0);
    if index == 0x38 {
        let scale = setting(e, 0x011c_daac);
        let value = e.vcall(owner, 0xc, &args![0x2du32]).f64();
        let term = x87_mul(value, x87_m32(e.mem.u32(scale)));
        let add = setting(e, 0x011c_d3a8);
        result = x87_store32(x87_add(load(e, add), term));
    }
    f32::from_bits(x87_quiet_bits(result))
}

// Typed from 00643f20
pub fn fn_00643f20(e: &mut Engine, radius: f32) -> f64 {
    let width = setting(e, SETTING_FOLLOW_SLOWDOWN_ZONE_WIDTH);
    let difference = x87_store32(x87_sub(
        x87_load32(radius.to_bits()),
        x87_m32(e.mem.u32(width)),
    ));
    let multiplier = setting(e, SETTING_FOLLOW_STOP_ZONE_MIN_MULT);
    let product = x87_store32(x87_mul(
        x87_load32(radius.to_bits()),
        x87_m32(e.mem.u32(multiplier)),
    ));
    f64::from(typed_call!(
        crate::draw_f::FAMILY,
        0x0040_4010,
        crate::draw_f::helpers::float_max(e, crate::word_as(product), crate::word_as(difference))
    ))
}

// Typed from 00643f70
pub fn ai_formulas_get_follow_radius_walk(e: &mut Engine, radius: f32) -> f32 {
    let multiplier = setting(e, SETTING_FOLLOW_WALK_ZONE_MULT);
    let product = x87_mul(x87_load32(radius.to_bits()), x87_m32(e.mem.u32(multiplier)));
    f32::from_bits(x87_store32(product))
}

// Typed from 00643f90
/// Unnamed in the engine map (cdecl): its argument, loaded (`FLD dword`).
pub fn fn_00643f90(_e: &mut Engine, radius: f32) -> f64 {
    x87_load32(radius.to_bits())
}

// Typed from 00643fa0
pub fn fn_00643fa0(e: &mut Engine, radius: f32) -> f32 {
    let width = setting(e, SETTING_FOLLOW_MATCH_SPEED_ZONE_WIDTH);
    let half = f64::from_bits(e.mem.u64(HALF_DOUBLE));
    let product = x87_mul(load(e, width), half);
    let sum = x87_add(product, x87_m32(radius.to_bits()));
    f32::from_bits(x87_store32(sum))
}

// Typed from 00643fd0
pub fn ai_formulas_get_follow_radius_match_speed(e: &mut Engine, radius: f32) -> f32 {
    let width = setting(e, SETTING_FOLLOW_MATCH_SPEED_ZONE_WIDTH);
    let sum = x87_add(x87_load32(radius.to_bits()), x87_m32(e.mem.u32(width)));
    f32::from_bits(x87_store32(sum))
}

/// The followers counted by [`ai_formulas_get_follow_radius_fudge_for_multiple_followers`]: each
/// actor of the list's nodes (from the word at +0xC) whose current package (`009344a0`) answers 1
/// to `0041ca90`. Calls `each` with the actor and its package.
fn for_each_follower(e: &mut Engine, list: u32, mut each: impl FnMut(&mut Engine, u32, u32)) {
    let mut node = e.mem.u32(list + 0xc);
    while node != 0 {
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let actor = e.mem.u32(item);
        let package = typed_call!(
            crate::ai_queries::FAMILY,
            0x0093_44a0,
            crate::ai_queries::queries::current_package(e, crate::word_as(actor))
        );
        if package != 0
            && engine_core::abi::RetVal::into_ret(typed_call!(
                crate::ai_queries::FAMILY,
                0x0041_ca90,
                crate::ai_queries::queries::package_type(e, crate::word_as(package))
            ))
            .u32()
                == 1
        {
            each(e, actor, package);
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
}

// Typed from 00643ff0
/// `AiFormulas::GetFollowRadiusFudgeForMultipleFollowers` (engine map), cdecl: 0.0 unless
/// `leader` has a follower list (`00422700` of `005d43c0`) whose nodes (from +0xC; none when the
/// first is empty, `008256d0`) hold followers (see [`for_each_follower`]). Then a stack
/// `BSSimpleArray<FollowerDist>` ([`fn_006442b0`], 0x10 bytes) gets for each follower its actor,
/// its distance to the leader (`004a7290` of `00439ef0` on both slot-125 (+0x1F4) answers, into a
/// 12-byte stack temporary), `iAIDistanceRadiusMinLocation` (overwritten by the package's radius,
/// `006787e0` with `actor` and 0) and its own radius (`008be1b0`); it is sorted (`006c8980` with
/// [`fn_00644300`]). Walking it, the running sum adds from the second element on the previous and
/// current radius (+0xC, summed and stored as a `double`) plus `fFollowSpaceBetweenFollowers`,
/// then becomes `00404010` of itself and the element's +0x8; at `actor`'s element the answer is
/// that sum minus its +0x8. The array is destroyed ([`fn_006442e0`]).
///
/// The exception-unwinding frame (`FS:[0]`) and the security-cookie word the exe pushes are not
/// translated.
pub fn ai_formulas_get_follow_radius_fudge_for_multiple_followers(
    e: &mut Engine,
    actor: u32,
    leader: u32,
) -> f32 {
    let mut answer = 0u32;
    let list = if leader != 0 {
        let process = typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(leader)
            )
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0042_2700,
            crate::dispatch::extra::followers(e, crate::word_as(process))
        )
        .addr()
    } else {
        0
    };
    if list == 0 {
        return f32::from_bits(answer);
    }
    let mut count = 0u32;
    let first = e.mem.u32(list + 0xc);
    if !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, first)) {
        for_each_follower(e, list, |_, _, _| count += 1);
    }
    if count == 0 {
        return f32::from_bits(answer);
    }
    e.with_stack(0x10, |e, array| {
        typed_call!(FAMILY, 0x0064_42b0, fn_006442b0(e, array, count));
        let mut index = 0u32;
        for_each_follower(e, list, |e, follower, package| {
            let element = typed_call!(
                crate::pathing::FAMILY,
                0x0055_8dd0,
                crate::pathing::navmesh::triangle_at(
                    e,
                    crate::word_as(array),
                    crate::word_as(index)
                )
            )
            .addr();
            e.mem.set_u32(element, follower);
            let follower_position = e.vcall(follower, 0x1f4, &args![]).u32();
            let leader_position = e.vcall(leader, 0x1f4, &args![]).u32();
            let distance = e.with_stack(0xc, |e, temporary| {
                let difference = e
                    .call(
                        0x0043_9ef0,
                        &args![leader_position, temporary, follower_position],
                    )
                    .u32();
                f64::from(typed_call!(
                    crate::pathing::FAMILY,
                    0x004a_7290,
                    crate::pathing::point::length_squared(e, crate::word_as(difference))
                ))
            });
            e.mem.set_u32(element + 4, x87_store32(distance));
            let minimum = e
                .call(0x0043_d4d0, &args![SETTING_DISTANCE_RADIUS_MIN_LOCATION])
                .u32();
            let minimum = e.mem.u32(minimum) as i32;
            e.mem.set_u32(element + 8, x87_store32(f64::from(minimum)));
            let own = f64::from(typed_call!(
                crate::ai::FAMILY,
                0x008b_e1b0,
                crate::ai::actor_p6b::radius(e, crate::word_as(follower))
            ));
            e.mem.set_u32(element + 0xc, x87_store32(own));
            let radius = f64::from(typed_call!(
                crate::forms::FAMILY,
                0x0067_87e0,
                crate::forms::package_place::radius_actor_to_ref_target(
                    e,
                    crate::word_as(package),
                    crate::word_as(actor),
                    0u8
                )
            ));
            e.mem.set_u32(element + 8, x87_store32(radius));
            index += 1;
        });
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006c_8980,
            crate::pathing::obstacle::array_sort(
                e,
                crate::word_as(array),
                crate::word_as(0x0064_4300u32)
            )
        );
        let mut sum = 0u32;
        let mut index = 0u32;
        while index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array)) {
            let element = typed_call!(
                crate::pathing::FAMILY,
                0x0055_8dd0,
                crate::pathing::navmesh::triangle_at(
                    e,
                    crate::word_as(array),
                    crate::word_as(index)
                )
            )
            .addr();
            if index > 0 {
                let previous = typed_call!(
                    crate::pathing::FAMILY,
                    0x0055_8dd0,
                    crate::pathing::navmesh::triangle_at(
                        e,
                        crate::word_as(array),
                        crate::word_as(index - 1)
                    )
                )
                .addr();
                let pair = x87_add(load(e, previous + 0xc), x87_m32(e.mem.u32(element + 0xc)));
                let spacing = setting(e, SETTING_FOLLOW_SPACE_BETWEEN_FOLLOWERS);
                let total = x87_add(load(e, spacing), pair);
                sum = x87_store32(x87_add(total, x87_m32(sum)));
            }
            let radius = x87_quiet_bits(e.mem.u32(element + 8));
            let running = x87_quiet_bits(sum);
            sum = x87_store32(f64::from(typed_call!(
                crate::draw_f::FAMILY,
                0x0040_4010,
                crate::draw_f::helpers::float_max(
                    e,
                    crate::word_as(running),
                    crate::word_as(radius)
                )
            )));
            let element = typed_call!(
                crate::pathing::FAMILY,
                0x0055_8dd0,
                crate::pathing::navmesh::triangle_at(
                    e,
                    crate::word_as(array),
                    crate::word_as(index)
                )
            )
            .addr();
            if e.mem.u32(element) == actor {
                let element = typed_call!(
                    crate::pathing::FAMILY,
                    0x0055_8dd0,
                    crate::pathing::navmesh::triangle_at(
                        e,
                        crate::word_as(array),
                        crate::word_as(index)
                    )
                )
                .addr();
                answer = x87_store32(x87_sub(x87_load32(sum), x87_m32(e.mem.u32(element + 8))));
                break;
            }
            index += 1;
        }
        typed_call!(FAMILY, 0x0064_42e0, fn_006442e0(e, array));
    });
    f32::from_bits(answer)
}

// Typed from 006442b0
pub fn fn_006442b0(e: &mut Engine, this: Ptr, count: u32) -> Ptr {
    e.mem.set_u32(this.addr(), FOLLOWER_DIST_ARRAY_VTABLE);
    typed_call!(
        crate::forms::FAMILY,
        0x0064_4400,
        crate::forms::operations::bs_simple_array_construct_2(
            e,
            crate::word_as(this),
            crate::word_as(count),
            crate::word_as(count)
        )
    );
    this
}

// Typed from 00644300
pub fn fn_00644300(e: &mut Engine, first: Ptr, second: Ptr) -> i32 {
    if typed_call!(FAMILY, 0x0064_4350, fn_00644350(e, first, second)) {
        1
    } else if typed_call!(FAMILY, 0x0064_4350, fn_00644350(e, second, first)) {
        -1
    } else {
        0
    }
}

// Typed from 00644350
pub fn fn_00644350(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    let mine = load(e, this.addr() + 8);
    let theirs = load(e, other.addr() + 8);
    if theirs == mine {
        load(e, other.addr() + 4) < load(e, this.addr() + 4)
    } else {
        load(e, other.addr() + 8) < load(e, this.addr() + 8)
    }
}

// Typed from 006443d0
pub fn fn_006443d0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0064_42e0, fn_006442e0(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0064_42e0, fn_006442e0(Ptr)),
        entry!(
            0x0064_3c20,
            ai_formulas_calculate_derived_skill_value(f32, f32, f32) -> f32
        ),
        entry!(0x0064_3c90, ai_formulas_av_derive_skill(u32, u32, u8) -> f32),
        entry!(0x0064_3e40, fn_00643e40(u32, u32) -> f32),
        entry!(0x0064_3ed0, fn_00643ed0(u32, u32) -> f32),
        entry!(0x0064_3f20, fn_00643f20(f32) -> f64),
        entry!(0x0064_3f70, ai_formulas_get_follow_radius_walk(f32) -> f32),
        entry!(0x0064_3f90, fn_00643f90(f32) -> f64),
        entry!(0x0064_3fa0, fn_00643fa0(f32) -> f32),
        entry!(
            0x0064_3fd0,
            ai_formulas_get_follow_radius_match_speed(f32) -> f32
        ),
        entry!(
            0x0064_3ff0,
            ai_formulas_get_follow_radius_fudge_for_multiple_followers(u32, u32) -> f32
        ),
        entry!(0x0064_42b0, fn_006442b0(Ptr, u32) -> Ptr),
        entry!(0x0064_4300, fn_00644300(Ptr, Ptr) -> i32),
        entry!(0x0064_4350, fn_00644350(Ptr, Ptr) -> bool),
        entry!(0x0064_43d0, fn_006443d0(Ptr, u32) -> Ptr),
    ]
}
