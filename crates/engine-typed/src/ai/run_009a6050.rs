use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// `004030b0` (unnamed, `alchemyitem.cpp` per the engine map): `thiscall` on the object
/// slot `+0x428` gives; a reference (or null).
const SLOT_OBJECT_REFERENCE: u32 = 0x0040_30b0;
/// `009a6ae0` (unnamed, `combatutilities.cpp`): `cdecl`, three words (the actor, the
/// candidate, a float out pointer or null); a `bool`.
const CAN_REACH: u32 = 0x009a_6ae0;
/// `CombatUtilities::GetDistanceBetweenFacingActors` (`009a64d0`, Xbox PDB): `cdecl`,
/// three words; a float in `ST0`.
const DISTANCE_BETWEEN_FACING_ACTORS: u32 = 0x009a_64d0;
/// `0x011e0e80`: the object `00717e50` is called on.
const PROCESS_OWNER: u32 = 0x011e_0e80;
/// `00717e50` (named `BaseProcess::GetActorPackageThatIsRunning` in the engine map; a
/// folded body): `thiscall`, no stack words; the list the loop walks.
const ACTOR_LIST: u32 = 0x0071_7e50;
/// `005be5c0` (unnamed): `thiscall`, one word (`RET 4`, given 0); the list's count.
const LIST_COUNT: u32 = 0x005b_e5c0;
/// `00968670` (unnamed, `playercharacter.cpp`): `thiscall`, one word (`RET 4`); element
/// `index` of the list.
const LIST_ELEMENT: u32 = 0x0096_8670;
/// `0x011f2250`: the array whose count (`0044ddc0`) is compared with 4.
const COUNTED_ARRAY: u32 = 0x011f_2250;
/// The player character pointer (`0x011dea3c`).
const PLAYER: u32 = 0x011d_ea3c;
/// `005d43c0` (unnamed): `thiscall`; the candidate's extra-data list.
const EXTRA_LIST: u32 = 0x005d_43c0;
/// `00422700` (unnamed, `extradatalist.cpp`): `thiscall` on that list; an extra-data
/// object whose `+0xc` is the first node of a list of references.
const FOLLOWER_EXTRA: u32 = 0x0042_2700;
/// `MobileObject::GetCurrentProcessType` (`00931850`, Xbox PDB): `thiscall`, a word.
const GET_CURRENT_PROCESS_TYPE: u32 = 0x0093_1850;
/// `Actor::LineOfSight` (`0088b880`, Xbox PDB): `thiscall`, five words (`RET 0x14`).
const LINE_OF_SIGHT: u32 = 0x0088_b880;
/// The float `FLT_MAX` (`0x01016970`) each distance starts from.
const FLOAT_MAX: u32 = 0x0101_6970;

/// Whether the actor's reach test passes for `candidate` and gives a distance no larger
/// than `best` (`FCOMPP` on `best` against it: taken when `C0` is clear). Returns the
/// distance float when taken.
fn reach_distance(e: &mut Engine, actor: u32, candidate: u32, best: u32) -> Option<u32> {
    e.with_stack(4, |e, local| {
        e.mem
            .set_u32(local.addr(), x87_quiet_bits(e.mem.u32(FLOAT_MAX)));
        let reached = typed_call!(
            crate::ai::FAMILY,
            0x009a_6ae0,
            crate::ai::combat_utilities::facing::is_target_in_hit_cone(
                e,
                crate::word_as(actor),
                crate::word_as(candidate),
                crate::word_as(local)
            )
        )
        .into_ret()
        .u8()
            != 0;
        let distance = e.mem.u32(local.addr());
        if reached && x87_load32(best) >= x87_load32(distance) {
            Some(distance)
        } else {
            None
        }
    })
}

/// The candidate filter the loop applies to the list's actors and to their followers:
/// not the actor itself, `owner`'s slot `+0x22c` (with 0) false or the actor is the
/// player, slot `+0x1d0` non-zero, and within `range` (`009a64d0` with 0; `FCOMPP` of
/// `range` against it, taken when `C0` is clear).
fn in_range(e: &mut Engine, actor: u32, owner: u32, candidate: u32, range: f32) -> bool {
    if candidate == actor {
        return false;
    }
    if e.vcall(owner, 0x22c, &args![0u32]).u8() != 0 && actor != e.mem.u32(PLAYER) {
        return false;
    }
    if e.vcall(candidate, 0x1d0, &[]).u32() == 0 {
        return false;
    }
    let distance = typed_call!(
        crate::ai::FAMILY,
        0x009a_64d0,
        crate::ai::combat_utilities::facing::get_distance_between_facing_actors(
            e,
            crate::word_as(actor),
            crate::word_as(candidate),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .f64();
    x87_load32(range.to_bits()) >= distance
}

// Typed from 009a60e0
/// Unnamed in the engine map (`cdecl`, two words; the removed `crates/world/src/melee.rs` traced it):
/// the actor `actor` should go for within `range`. The object its slot `+0x428` gives
/// (as a reference, `004030b0`) is answered when `009a6ae0` passes for it and it is within
/// `range` (`009a64d0` with 1); when it is set but fails, 0. Without one, the actors of the
/// list `00717e50` gives (count `005be5c0`, elements `00968670`; an element counts when its
/// slot `+0x100` is true) are searched, skipping one whose slot `+0x22c` is true while the
/// array at `0x011f2250` holds 4 items: each that passes the filter (`in_range`) and is
/// reached with a distance no larger than the best so far becomes the best, and so does each
/// reference in its follower list (`005d43c0`, `00422700`, from `+0xc`) that is set, has
/// process type 0 (`00931850`) and passes the same filter (the owner's slot `+0x22c` is
/// asked, not the follower's). The player, when not `actor`, then replaces the best when
/// within `range` and reached no farther (the best distance is not updated). A best
/// actor that `actor` must see (slot `+0x360`) but does not (`Actor::LineOfSight` of the
/// player with 1, it, 1, 0, 0) gives 0.
pub fn fn_009a60e0(e: &mut Engine, actor: u32, range: f32) -> u32 {
    let target = if e.vcall(actor, 0x428, &[]).u32() == 0 {
        0
    } else {
        let object = e.vcall(actor, 0x428, &[]).u32();
        typed_call!(
            crate::magic::FAMILY,
            0x0040_30b0,
            crate::magic::alchemy_item::addiction_item(e, crate::word_as(object))
        )
        .into_ret()
        .u32()
    };
    if target != 0
        && typed_call!(
            crate::ai::FAMILY,
            0x009a_6ae0,
            crate::ai::combat_utilities::facing::is_target_in_hit_cone(
                e,
                crate::word_as(actor),
                crate::word_as(target),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .u8()
            != 0
    {
        let distance = typed_call!(
            crate::ai::FAMILY,
            0x009a_64d0,
            crate::ai::combat_utilities::facing::get_distance_between_facing_actors(
                e,
                crate::word_as(actor),
                crate::word_as(target),
                crate::word_as(1u32)
            )
        )
        .into_ret()
        .f64();
        if x87_load32(range.to_bits()) >= distance {
            return target;
        }
    }
    if target != 0 {
        return 0;
    }

    let mut best = 0u32;
    let mut best_distance = x87_quiet_bits(e.mem.u32(FLOAT_MAX));
    let mut index = 0u32;
    loop {
        let list = typed_call!(
            crate::ai::FAMILY,
            0x0071_7e50,
            crate::ai::baseprocess::fn_00717e50(e, crate::word_as(PROCESS_OWNER))
        )
        .into_ret()
        .u32();
        let count = typed_call!(
            crate::process::FAMILY,
            0x005b_e5c0,
            crate::process::array::level_tail(e, crate::word_as(list), crate::word_as(0u32))
        )
        .into_ret()
        .u32();
        if index >= count {
            break;
        }
        let list = typed_call!(
            crate::ai::FAMILY,
            0x0071_7e50,
            crate::ai::baseprocess::fn_00717e50(e, crate::word_as(PROCESS_OWNER))
        )
        .into_ret()
        .u32();
        let element = typed_call!(
            crate::dispatch::FAMILY,
            0x0096_8670,
            crate::dispatch::refs::array_item(e, crate::word_as(list), crate::word_as(index))
        )
        .into_ret()
        .u32();
        let candidate = if element != 0 && e.vcall(element, 0x100, &[]).u8() != 0 {
            element
        } else {
            0
        };
        let skip = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, COUNTED_ARRAY)) == 4
            && candidate != 0
            && e.vcall(candidate, 0x22c, &args![0u32]).u8() != 0;
        if !skip {
            if candidate != 0 && in_range(e, actor, candidate, candidate, range) {
                if let Some(distance) = reach_distance(e, actor, candidate, best_distance) {
                    best = candidate;
                    best_distance = x87_quiet_bits(distance);
                }
            }
            if candidate != 0 {
                let extra_list = typed_call!(
                    crate::scripts::FAMILY,
                    0x005d_43c0,
                    crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                        e,
                        crate::word_as(candidate)
                    )
                )
                .into_ret()
                .u32();
                let followers = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0042_2700,
                    crate::dispatch::extra::followers(e, crate::word_as(extra_list))
                )
                .addr();
                if followers != 0 {
                    let mut node = e.mem.u32(followers + 0xc);
                    while node != 0 {
                        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                        if e.mem.u32(slot) == 0 {
                            break;
                        }
                        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                        let follower = e.mem.u32(slot);
                        if follower != 0
                            && typed_call!(
                                crate::ai::FAMILY,
                                0x0093_1850,
                                crate::ai::mobile_object::current_process_type(
                                    e,
                                    crate::word_as(follower)
                                )
                            )
                            .into_ret()
                            .u32()
                                == 0
                            && in_range(e, actor, candidate, follower, range)
                        {
                            if let Some(distance) =
                                reach_distance(e, actor, follower, best_distance)
                            {
                                best = follower;
                                best_distance = x87_quiet_bits(distance);
                            }
                        }
                        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
                    }
                }
            }
        }
        index = index.wrapping_add(1);
    }

    if actor != e.mem.u32(PLAYER) {
        let player = e.mem.u32(PLAYER);
        let distance = typed_call!(
            crate::ai::FAMILY,
            0x009a_64d0,
            crate::ai::combat_utilities::facing::get_distance_between_facing_actors(
                e,
                crate::word_as(actor),
                crate::word_as(player),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .f64();
        let distance = x87_store32(distance);
        let player = e.mem.u32(PLAYER);
        let reached = e.with_stack(4, |e, local| {
            e.mem
                .set_u32(local.addr(), x87_quiet_bits(e.mem.u32(FLOAT_MAX)));
            let reached = typed_call!(
                crate::ai::FAMILY,
                0x009a_6ae0,
                crate::ai::combat_utilities::facing::is_target_in_hit_cone(
                    e,
                    crate::word_as(actor),
                    crate::word_as(player),
                    crate::word_as(local)
                )
            )
            .into_ret()
            .u8()
                != 0;
            (reached, e.mem.u32(local.addr()))
        });
        if x87_load32(range.to_bits()) >= x87_load32(distance)
            && reached.0
            && x87_load32(best_distance) >= x87_load32(reached.1)
        {
            best = e.mem.u32(PLAYER);
        }
    }

    if best != 0 && e.vcall(actor, 0x360, &[]).u8() != 0 {
        let player = e.mem.u32(PLAYER);
        let seen = typed_call!(
            crate::ai::FAMILY,
            0x0088_b880,
            crate::ai::actor_p2_sight::line_of_sight(
                e,
                crate::word_as(player),
                crate::word_as(1u32),
                crate::word_as(best),
                crate::word_as(1u32),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .u8();
        if seen == 0 {
            best = 0;
        }
    }
    best
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x009a_60e0, fn_009a60e0(u32, f32) -> u32)]
}
