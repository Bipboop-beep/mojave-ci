//! The condition functions of `engine-fallout-script`'s `tesconditionfunctions_p2.rs`,
//! `005a2a50` to `005a4480`: the second part of the condition commands (ghost, services, barter
//! gold, time passing, armor rating, ownership, sneaking, running, friend hits, combat, interiors,
//! misc stats, evil and victim tests, dangerous water, platforms, essentials, the calendar, VATS
//! helpers, crimes, alignment, perks, factions, idles, radiation, map markers, weapon health,
//! threat ratios, emotion and more), with their shared helpers: the result store, the debug lines
//! and the actor test. Typed as members of the scripts family.
//!
//! A body is `cdecl` with the exe's four stack words: the reference, a second parameter (or a
//! second reference), a number and the result `double*`. Every callee stays by address except the
//! family's own typed ones and the leaf helpers.
//!
//! **Threads and floats.** Conditions run where the script runs, on the main thread or an AI
//! thread (the family says `Threads::Both`): the doubles are computed as the translation does and
//! rounded where it stores a float. Logic, comparisons and integers are exact.

use super::conditions::actor_of;
use super::conditions::set_result;
use super::conditions::trace_enabled;
use super::conditions::trace_result;
use engine_core::abi::RetVal;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_step;
use engine_core::{args, typed_call, Engine};

// ---- Exe data, globals and virtual slots ------------------------------------------------

/// Offset in the TLS block of the form `IsActorVictim` compares with.
const TLS_CRIME_VICTIM: u32 = 0x26c;
/// The debug print (varargs).
const DEBUG_PRINT: u32 = 0x0070_3c00;
/// `PlayerCharacter*` global.
const PLAYER: u32 = 0x011d_ea3c;
/// The `Calendar` singleton.
const CALENDAR: u32 = 0x011d_e7b8;

/// Virtual `IsActor` (vtable `+0x100`).
const VSLOT_IS_ACTOR: u32 = 0x100;
/// Virtual (vtable `+0x218`) on an actor: a byte test.
const VSLOT_ACTOR_TEST_218: u32 = 0x218;
/// Virtual (vtable `+0x22c`) on an actor, called with 0: a byte test.
const VSLOT_ACTOR_TEST_22C: u32 = 0x22c;
/// Virtual (vtable `+0x60`) on the actor's middle-high process: a byte test.
const VSLOT_PROCESS_TEST_60: u32 = 0x60;
/// Virtual (vtable `+0x69c`) on the actor's middle-high process: a `float` in ST0.
const VSLOT_PROCESS_FLOAT_69C: u32 = 0x69c;
/// Virtual `IsMobileObject` (vtable `+0xfc`).
const VSLOT_IS_MOBILE_OBJECT: u32 = 0xfc;

/// The form type `fn_005a3b90` requires of a reference's base form.
const FORM_TYPE_SPEAKER_SOURCE: u32 = 0x16;
/// The form type `GetArmorRatingUpper` requires of the worn item's form.
const FORM_TYPE_ARMOR: u32 = 0x18;

/// The table of pointers `fn_005a3370` indexes; the value is at `+4` of the entry.
const MISC_STAT_TABLE: u32 = 0x011c_6d50;
/// The `int` global `fn_005a3650` returns.
const INT_GLOBAL_5A3650: u32 = 0x0119_f344;

/// `InventoryChanges::GetWornItem`: `this` the changes and (slot, 0).
const INVENTORY_GET_WORN_ITEM: u32 = 0x004c_8c10;

const PLAYER_IS_ACTION_ACTIVE: u32 = 0x0096_3ce0;

/// `-1.0`, `0.0` and `2.0` (`double`s in the exe's data).
const DOUBLE_MINUS_ONE: u32 = 0x0101_a6b0;
const DOUBLE_ZERO: u32 = 0x0101_2060;
const DOUBLE_TWO: u32 = 0x0101_1590;

// ---- Shared helpers --------------------------------------------------------------------

/// With the debug lines on, the format the result selects (`zero` for a result equal to 0.0,
/// else `nonzero`); `None` with them off.
pub(super) fn trace_choice(e: &mut Engine, result: Ptr, zero: u32, nonzero: u32) -> Option<u32> {
    if !trace_enabled(e) {
        return None;
    }
    Some(if e.mem.f64(result.addr()) == 0.0 {
        zero
    } else {
        nonzero
    })
}

/// The name of a form through the cdecl name function.
fn form_name(e: &mut Engine, form: Ptr) -> u32 {
    typed_call!(
        crate::forms::FAMILY,
        0x0048_2720,
        crate::forms::methods::tes_full_name_get_full_name(e, crate::word_as(form))
    )
    .addr()
}

pub(super) fn set_minus_one(e: &mut Engine, result: Ptr) {
    let minus_one: f64 = e.global(DOUBLE_MINUS_ONE);
    set_result(e, result, minus_one);
}

// ---- The condition functions -----------------------------------------------------------

// Typed from 005a2a50
/// Condition function without Xbox PDB name: always 0.0, no debug line.
pub fn fn_005a2a50(
    e: &mut Engine,
    _reference: u32,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    true
}

// Typed from 005a2a60
/// `Script::GetGhostConditionFunction`: 1.0 when the reference is an actor and it is a ghost.
pub fn script_get_ghost_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if !actor.is_null()
        && (typed_call!(
            crate::ai::FAMILY,
            0x008a_ce90,
            crate::ai::actor_life_state::is_ghost(e, crate::word_as(actor))
        ) != 0)
    {
        set_result(e, result, 1.0);
    }
    if trace_enabled(e) {
        // "GetGhost >> %0.2f"
        trace_result(e, 0x0103_5bfc, result);
    }
    true
}

// Typed from 005a2af0
/// `Script::GetOffersServiceConditionFunction`: 1.0 when the reference is an actor and it offers
/// services.
pub fn script_get_offers_service_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if !actor.is_null()
        && typed_call!(
            crate::ai::FAMILY,
            0x008a_c680,
            crate::ai::actor_save_buffer::package_offers_services(e, crate::word_as(actor))
        )
    {
        set_result(e, result, 1.0);
    }
    // "%s is not offering services" / "%s  is offering services"
    if let Some(format) = trace_choice(e, result, 0x0103_5c10, 0x0103_5c2c) {
        let name = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_d520,
            crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(actor))
        );
        e.call(DEBUG_PRINT, &args![format, name]);
    }
    true
}

// Typed from 005a2ba0
/// `Script::GetBarterGoldConditionFunction`: the actor's base barter gold. Leaves the result alone
/// for a reference that is not an actor.
pub fn script_get_barter_gold_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    let actor = actor_of(e, reference);
    if !actor.is_null() {
        let gold = u32::from(typed_call!(
            crate::ai::FAMILY,
            0x0088_4320,
            crate::ai::actor_core_packages::barter_gold_base(e, crate::word_as(actor))
        ));
        set_result(e, result, gold as f64);
        if trace_enabled(e) {
            let gold = u32::from(typed_call!(
                crate::ai::FAMILY,
                0x0088_4320,
                crate::ai::actor_core_packages::barter_gold_base(e, crate::word_as(actor))
            ));
            // "%s  has %d barter gold currently"
            e.call(DEBUG_PRINT, &args![0x0103_5c48u32, actor, gold]);
        }
    }
    true
}

// Typed from 005a2c30
pub fn fn_005a2c30(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    actor_of(e, reference);
    set_result(e, result, 0.0);
    true
}

// Typed from 005a2c70
/// `Script::IsTimePassingConditionFunction`: 1.0 when the player is sleeping or resting. Does not
/// clear the result first.
pub fn script_is_time_passing_condition_function(
    e: &mut Engine,
    _reference: u32,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    let player = e.global::<u32>(PLAYER);
    if typed_call!(
        crate::ai::FAMILY,
        0x0094_df60,
        crate::ai::movement::is_sleeping_or_resting(e, crate::word_as(player))
    ) {
        set_result(e, result, 1.0);
    }
    // "Time is not passing" / "Time is passing"
    if let Some(format) = trace_choice(e, result, 0x0103_5c6c, 0x0103_5c80) {
        e.call(DEBUG_PRINT, &args![format]);
    }
    true
}

// Typed from 005a2ce0
/// `Script::GetArmorRatingUpperConditionFunction`: for the item worn in slot 2 (upper body) whose
/// form is of the armor type: 1.0, or 2.0 when the armor test answers non-zero; 0.0 otherwise. The
/// `ItemChange` obtained from the worn-item lookup is destroyed (flag 1).
pub fn script_get_armor_rating_upper_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    let actor = actor_of(e, reference);
    set_result(e, result, 0.0);
    if !actor.is_null() {
        let changes = engine_core::Ptr::<()>::new(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_f220,
            crate::forms::component_queries::inventory_changes_get_inventory_changes(
                e,
                crate::word_as(reference)
            )
        ));
        if !changes.is_null() {
            let worn = e
                .call(INVENTORY_GET_WORN_ITEM, &args![changes, 2u32, 0u32])
                .ptr::<()>();
            if !worn.is_null() {
                let mut armor = Ptr::<()>::NULL;
                if !typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, worn))
                    .into_ret()
                    .ptr::<()>()
                    .is_null()
                {
                    let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, worn))
                        .into_ret()
                        .ptr::<()>();
                    if u32::from(typed_call!(
                        crate::dispatch::FAMILY,
                        0x0040_1170,
                        crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
                    )) == FORM_TYPE_ARMOR
                    {
                        armor = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, worn))
                            .into_ret()
                            .ptr::<()>();
                    }
                }
                if !armor.is_null() {
                    if engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0051_4410,
                        crate::forms::file_records::query_in_order(e, crate::word_as(armor))
                    ) != 0
                    {
                        let two: f64 = e.global(DOUBLE_TWO);
                        set_result(e, result, two);
                    } else {
                        set_result(e, result, 1.0);
                    }
                }
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0044_59e0,
                    crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_12(
                        e,
                        crate::word_as(worn),
                        1u32
                    )
                );
            }
        }
    }
    if trace_enabled(e) {
        // "Armor Rating upper body is %0.2f"
        trace_result(e, 0x0103_5c90, result);
    }
    true
}

// Typed from 005a2e20
pub fn fn_005a2e20(e: &mut Engine, reference: Ptr, form: Ptr, _param2: u32, result: Ptr) -> bool {
    let mut owner = form;
    if owner.is_null() {
        let player = e.global::<u32>(PLAYER);
        owner = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, player))
            .into_ret()
            .ptr();
    }
    if !reference.is_null() && !owner.is_null() {
        let list = typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(reference)
            )
        );
        if engine_core::abi::RetVal::into_ret(typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8660,
            crate::extra_data::access::ownership(e, crate::word_as(list))
        ))
        .ptr::<()>()
            == owner
        {
            set_result(e, result, 1.0);
        }
    }
    // "%s is not the owner" / "%s is the owner"
    if let Some(format) = trace_choice(e, result, 0x0103_5cb4, 0x0103_5cc8) {
        let name = form_name(e, owner);
        e.call(DEBUG_PRINT, &args![format, name]);
    }
    true
}

// Typed from 005a2ed0
/// `Script::GetCellOwnershipConditionFunction`: 1.0 when the owner of the cell (the first
/// parameter) is the form (the second parameter). Does not clear the result first.
pub fn script_get_cell_ownership_condition_function(
    e: &mut Engine,
    _reference: u32,
    cell: Ptr,
    owner: Ptr,
    result: Ptr,
) -> bool {
    if engine_core::abi::RetVal::into_ret(typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_6a40,
        crate::cell_refs::components::tes_object_cell_get_owner(e, crate::word_as(cell))
    ))
    .ptr::<()>()
        == owner
    {
        set_result(e, result, 1.0);
    }
    // "%s is not the owner" / "%s is the owner"
    if let Some(format) = trace_choice(e, result, 0x0103_5cb4, 0x0103_5cc8) {
        let name = form_name(e, owner);
        e.call(DEBUG_PRINT, &args![format, name]);
    }
    true
}

// Typed from 005a2f60
/// Condition function without Xbox PDB name, debug lines "is sneaking": 1.0 when the actor is
/// sneaking. Asks it even for a null actor.
pub fn fn_005a2f60(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if typed_call!(
        crate::game_update::FAMILY,
        0x0049_97b0,
        crate::game_update::readers::is_walking(e, crate::word_as(actor))
    ) {
        set_result(e, result, 1.0);
    }
    // "%s is not sneaking" / "%s is sneaking"
    if let Some(format) = trace_choice(e, result, 0x0103_5cd8, 0x0103_5cec) {
        let name = form_name(e, actor);
        e.call(DEBUG_PRINT, &args![format, name]);
    }
    true
}

// Typed from 005a3010
/// `Script::IsRunningConditionFunction`: 1.0 when `Actor::IsRunning` says so. Asks it even for a
/// null actor.
pub fn script_is_running_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if typed_call!(
        crate::ai::FAMILY,
        0x0088_4730,
        crate::ai::actor_core_packages::is_running(e, crate::word_as(actor))
    ) {
        set_result(e, result, 1.0);
    }
    // "%s is not running" / "%s is running"
    if let Some(format) = trace_choice(e, result, 0x0103_5cfc, 0x0103_5d10) {
        let name = form_name(e, actor);
        e.call(DEBUG_PRINT, &args![format, name]);
    }
    true
}

// Typed from 005a30c0
/// `Script::GetFriendHitConditionFunction`: the friend-hit count of the actor's extra data list;
/// 0.0 and no debug line for a reference that is not an actor. The debug line names the player and
/// the actor.
pub fn script_get_friend_hit_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if actor.is_null() {
        return true;
    }
    let list = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(actor))
    );
    let count = engine_core::abi::RetVal::into_ret(typed_call!(
        crate::extra_data::FAMILY,
        0x0042_2640,
        crate::extra_data::followers::friend_hit_count(e, crate::word_as(list))
    ))
    .i32();
    set_result(e, result, count as f64);
    if trace_enabled(e) {
        let value = e.mem.f64(result.addr());
        let actor_name = form_name(e, actor);
        let player = Ptr::<()>::new(e.global::<u32>(PLAYER));
        let player_name = form_name(e, player);
        // "%s has hit %s %0.2f times"
        e.call(
            DEBUG_PRINT,
            &args![0x0103_5d20u32, player_name, actor_name, value],
        );
    }
    true
}

// Typed from 005a3180
/// `Script::IsInCombatConditionFunction`: 1.0 when the byte test says the actor is in combat; for
/// the player the value is instead `PlayerCharacter::IsPlayerCharacterInCombat`, called with a
/// local byte that starts as 0.
pub fn script_is_in_combat_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if !actor.is_null()
        && (typed_call!(
            crate::ai_queries::FAMILY,
            0x0049_3bb0,
            crate::ai_queries::queries::byte_at_104(e, crate::word_as(actor))
        ) != 0)
    {
        set_result(e, result, 1.0);
    }
    let player = e.global::<u32>(PLAYER);
    if actor.addr() == player {
        let in_combat = e.with_stack(1, |e, out| {
            u32::from(typed_call!(
                crate::ai::FAMILY,
                0x0095_3c50,
                crate::ai::actor_steps::player_in_combat(
                    e,
                    crate::word_as(player),
                    crate::word_as(out)
                )
            )) & 0xff
        });
        set_result(e, result, in_combat as f64);
    }
    // "%s is not in combat" / "%s is in combat"
    if let Some(format) = trace_choice(e, result, 0x0103_5d3c, 0x0103_5d50) {
        let name = form_name(e, actor);
        e.call(DEBUG_PRINT, &args![format, name]);
    }
    true
}

// Typed from 005a3270
/// `Script::IsInInteriorConditionFunction`: 1.0 when the reference has a parent cell and it is an
/// interior.
pub fn script_is_in_interior_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    if !reference.is_null()
        && !engine_core::abi::RetVal::into_ret(typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
        ))
        .ptr::<()>()
        .is_null()
    {
        let cell = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
        );
        if typed_call!(
            crate::game_update::FAMILY,
            0x0042_5fd0,
            crate::game_update::frame::cell_is_interior(e, crate::word_as(cell))
        ) {
            set_result(e, result, 1.0);
        }
    }
    // "%s is not an Interior" / "%s is in an Interior"
    if let Some(format) = trace_choice(e, result, 0x0103_5d60, 0x0103_5d78) {
        let name = form_name(e, reference);
        e.call(DEBUG_PRINT, &args![format, name]);
    }
    true
}

// Typed from 005a3310
/// `Script::GetPCMiscStatConditionFunction`: the player's misc stat whose index is the first
/// parameter.
pub fn script_get_pc_misc_stat_condition_function(
    e: &mut Engine,
    _reference: u32,
    index: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    let value = typed_call!(super::FAMILY, 0x005a_3370, fn_005a3370(e, index)) as i32;
    set_result(e, result, value as f64);
    if trace_enabled(e) {
        // "Player misc stat value %.02f"
        trace_result(e, 0x0103_5d90, result);
    }
    true
}

// Typed from 005a3370
pub fn fn_005a3370(e: &mut Engine, index: u32) -> u32 {
    let entry = e.mem.u32(MISC_STAT_TABLE + index.wrapping_mul(4));
    e.mem.u32(entry + 4)
}

// Typed from 005a3390
/// `Script::IsActorEvilConditionFunction`: 1.0 when `TESObjectREFR::IsPartofEvilFaction` says the
/// actor is. A reference that is not an actor gets 0.0 and no debug line.
pub fn script_is_actor_evil_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    let actor = actor_of(e, reference);
    set_result(e, result, 0.0);
    if !actor.is_null() {
        if typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_78a0,
            crate::cell_refs::refr_ownership::is_part_of_evil_faction(e, crate::word_as(actor))
        ) {
            set_result(e, result, 1.0);
        }
        // "%s  is not evil " / "%s  is evil "
        if let Some(format) = trace_choice(e, result, 0x0103_5db0, 0x0103_5dc4) {
            let name = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_d520,
                crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(actor))
            );
            e.call(DEBUG_PRINT, &args![format, name]);
        }
    }
    true
}

// Typed from 005a3460
/// `Script::IsActorVictimConditionFunction`: for an actor whose virtual `+0x218` answers yes, 1.0
/// when its base form is non-null and is the form kept in the TLS block at `+0x26c` (the current
/// crime victim).
pub fn script_is_actor_victim_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    let actor = actor_of(e, reference);
    set_result(e, result, 0.0);
    if !actor.is_null() && e.vcall(actor.addr(), VSLOT_ACTOR_TEST_218, &args![]).bool() {
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, actor));
        let tls = e.tls();
        if base != 0 && base == e.mem.u32(tls + TLS_CRIME_VICTIM) {
            set_result(e, result, 1.0);
        }
        // "%s  is not a crime victim " / "%s  crime victim "
        if let Some(format) = trace_choice(e, result, 0x0103_5dd4, 0x0103_5df0) {
            let name = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_d520,
                crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(actor))
            );
            e.call(DEBUG_PRINT, &args![format, name]);
        }
    }
    true
}

// Typed from 005a3570
pub fn fn_005a3570(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if !actor.is_null()
        && !typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor))
            .into_ret()
            .ptr::<()>()
            .is_null()
    {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
        if e.vcall(process, VSLOT_PROCESS_TEST_60, &args![]).bool() {
            set_result(e, result, 1.0);
        }
    }
    true
}

// Typed from 005a35f0
pub fn fn_005a35f0(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if !actor.is_null()
        && (typed_call!(
            crate::ai::FAMILY,
            0x0087_f510,
            crate::ai::actor_core_values::byte_4e_or_base(e, crate::word_as(actor))
        ) != 0)
    {
        set_result(e, result, 1.0);
    }
    true
}

// Typed from 005a3650
pub fn fn_005a3650(
    e: &mut Engine,
    _reference: u32,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    let value = e.global::<u32>(INT_GLOBAL_5A3650) as i32;
    set_result(e, result, value as f64);
    true
}

// Typed from 005a3670
pub fn fn_005a3670(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    if !reference.is_null() {
        actor_of(e, reference);
    }
    true
}

// Typed from 005a36b0
/// `Script::IsInDangerousWaterConditionFunction`: for an actor that has the flag byte
/// `fn_005a3740` reads, standing in a cell with a water type whose form says it is dangerous: 1.0.
pub fn script_is_in_dangerous_water_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if !actor.is_null()
        && typed_call!(super::FAMILY, 0x005a_3740, fn_005a3740(e, actor)) != 0
        && !engine_core::abi::RetVal::into_ret(typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(actor))
        ))
        .ptr::<()>()
        .is_null()
    {
        let cell = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(actor))
        );
        if !engine_core::abi::RetVal::into_ret(typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_7770,
            crate::cell_refs::components::tes_object_cell_get_water_type(e, crate::word_as(cell))
        ))
        .ptr::<()>()
        .is_null()
        {
            let cell = typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(actor))
            );
            let water = typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_7770,
                crate::cell_refs::components::tes_object_cell_get_water_type(
                    e,
                    crate::word_as(cell)
                )
            )
            .addr();
            if typed_call!(
                crate::forms::FAMILY,
                0x0058_0060,
                crate::forms::records::teswaterform_get_dangerous(e, crate::word_as(water))
            ) {
                set_result(e, result, 1.0);
            }
        }
    }
    true
}

// Typed from 005a3740
/// The byte at `+0x14c` of the actor.
pub fn fn_005a3740(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr() + 0x14c)
}

// Typed from 005a3760
pub fn fn_005a3760(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    if typed_call!(super::FAMILY, 0x005a_3790, fn_005a3790(e, reference)) {
        set_result(e, result, 1.0);
    }
    true
}

// Typed from 005a3790
/// True when bit `0x00100000` of the form flags (`this + 0x08`) is set.
pub fn fn_005a3790(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u32(this.addr() + 0x08) & 0x0010_0000 != 0
}

// Typed from 005a37b0
/// `Script::IsXboxConditionFunction`: 1.0 when the platform test says yes, else 0.0.
pub fn script_is_xbox_condition_function(
    e: &mut Engine,
    _reference: u32,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let console = typed_call!(
        crate::interface::FAMILY,
        0x0070_9d40,
        crate::interface::interface_cpp_p3::fn_00709d40(e)
    );
    set_result(e, result, if console { 1.0 } else { 0.0 });
    if trace_enabled(e) {
        // "IsXBox >> %1.0f"
        trace_result(e, 0x0103_5e04, result);
    }
    true
}

// Typed from 005a3820
/// `Script::IsPS3ConditionFunction`: always 0.0.
pub fn script_is_ps3_condition_function(
    e: &mut Engine,
    _reference: u32,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    if trace_enabled(e) {
        // "IsPS3 >> %1.0f"
        trace_result(e, 0x0103_5e14, result);
    }
    true
}

// Typed from 005a3870
/// `Script::IsPCConditionFunction`: 0.0 when the platform test says yes, else 1.0 (the opposite of
/// `IsXbox`).
pub fn script_is_pc_condition_function(
    e: &mut Engine,
    _reference: u32,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 1.0);
    let console = typed_call!(
        crate::interface::FAMILY,
        0x0070_9d40,
        crate::interface::interface_cpp_p3::fn_00709d40(e)
    );
    set_result(e, result, if console { 0.0 } else { 1.0 });
    if trace_enabled(e) {
        // "IsPC >> %1.0f"
        trace_result(e, 0x0103_5e24, result);
    }
    true
}

// Typed from 005a3980
/// `Script::IsEssentialConditionFunction`: 1.0 when the reference is an actor and
/// `Actor::GetEssential` says so. Does not check for a null reference.
pub fn script_is_essential_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    if e.vcall(reference.addr(), VSLOT_IS_ACTOR, &args![]).bool()
        && typed_call!(
            crate::ai::FAMILY,
            0x0087_f3d0,
            crate::ai::actor_core_values::get_essential(e, crate::word_as(reference))
        )
    {
        set_result(e, result, 1.0);
    }
    true
}

// Typed from 005a39d0
pub fn fn_005a39d0(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    if e.vcall(reference.addr(), VSLOT_IS_ACTOR, &args![]).bool() {
        set_result(e, result, 1.0);
    }
    true
}

// Typed from 005a3a00
pub fn fn_005a3a00(
    e: &mut Engine,
    _reference: u32,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let player = e.global::<u32>(PLAYER);
    if e.mem.u8(player + 0x20c) != 0 {
        set_result(e, result, 1.0);
    }
    true
}

// Typed from 005a3a30
/// Condition function without Xbox PDB name: for an actor whose virtual `+0x22c` (called with 0)
/// answers yes and that has a middle-high process whose float (virtual `+0x69c`) is positive, the
/// calendar's whole value (as a `float`) minus that float; else 0.0.
pub fn fn_005a3a30(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    if !reference.is_null()
        && e.vcall(reference.addr(), VSLOT_ACTOR_TEST_22C, &args![0u32])
            .bool()
        && e.vcall(reference.addr(), VSLOT_IS_ACTOR, &args![]).bool()
        && !typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, reference))
            .into_ret()
            .ptr::<()>()
            .is_null()
    {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, reference));
        let value = e.vcall(process, VSLOT_PROCESS_FLOAT_69C, &args![]).f32();
        let zero: f64 = e.global(DOUBLE_ZERO);
        if value as f64 > zero {
            let whole = typed_call!(
                crate::dispatch::FAMILY,
                0x0086_7e30,
                crate::dispatch::misc_018::fn_00867e30(e, crate::word_as(CALENDAR))
            );
            set_result(
                e,
                result,
                (x87_step((whole as f32) as f64) - value as f64).value(),
            );
        }
    }
    true
}

// Typed from 005a3af0
pub fn fn_005a3af0(
    e: &mut Engine,
    _reference: u32,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let player = e.global::<u32>(PLAYER);
    let value = engine_core::abi::RetVal::into_ret(typed_call!(
        crate::process::FAMILY,
        0x0096_4060,
        crate::process::update::first_action_kind(e, crate::word_as(player))
    ))
    .i32();
    set_result(e, result, value as f64);
    true
}

// Typed from 005a3b20
/// `Script::IsPlayerActionActiveConditionFunction`: the byte answer of the player's action test
/// for the action in the first parameter (0 or 1).
pub fn script_is_player_action_active_condition_function(
    e: &mut Engine,
    _reference: u32,
    action: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let player = e.global::<u32>(PLAYER);
    let active = e
        .call(PLAYER_IS_ACTION_ACTIVE, &args![player, action])
        .u32()
        & 0xff;
    set_result(e, result, active as f64);
    if trace_enabled(e) {
        // "IsActionInList >> %0.2f"
        trace_result(e, 0x0103_5e34, result);
    }
    true
}

// Typed from 005a3b90
/// Condition function without Xbox PDB name: 1.0 when the reference's base form has type `0x16`
/// and its `+0x90` value equals the first parameter.
pub fn fn_005a3b90(e: &mut Engine, reference: Ptr, value: u32, _param2: u32, result: Ptr) -> bool {
    set_result(e, result, 0.0);
    if !reference.is_null() {
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
        if u32::from(typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1170,
            crate::dispatch::form_words::byte_at_4(e, crate::word_as(base))
        )) == FORM_TYPE_SPEAKER_SOURCE
        {
            let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
            if typed_call!(
                crate::forms::FAMILY,
                0x0051_6bf0,
                crate::forms::fields::tesobjectcont_read_u32_at_90(e, crate::word_as(base))
            ) == value
            {
                set_result(e, result, 1.0);
            }
        }
    }
    true
}

// Typed from 005a3bf0
pub fn fn_005a3bf0(e: &mut Engine, _reference: u32, value: u32, _param2: u32, result: Ptr) -> bool {
    set_result(e, result, 0.0);
    let player = e.global::<u32>(PLAYER);
    if typed_call!(
        crate::ai::FAMILY,
        0x0096_6c10,
        crate::ai::playercharacter_p3::fn_00966c10(
            e,
            crate::word_as(player),
            crate::word_as(value)
        )
    ) {
        set_result(e, result, 1.0);
    }
    true
}

// Typed from 005a3c30
/// Condition function without Xbox PDB name: for an actor with a part object, the `int` at its
/// `+0x10`; -1.0 otherwise.
pub fn fn_005a3c30(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    let minus_one: f64 = e.global(DOUBLE_MINUS_ONE);
    set_result(e, result, minus_one);
    let actor = actor_of(e, reference);
    if !actor.is_null()
        && !engine_core::abi::RetVal::into_ret(typed_call!(
            crate::ai::FAMILY,
            0x008a_5270,
            crate::ai::actor_alert::process_slot_770(e, crate::word_as(actor))
        ))
        .ptr::<()>()
        .is_null()
    {
        let part = typed_call!(
            crate::ai::FAMILY,
            0x008a_5270,
            crate::ai::actor_alert::process_slot_770(e, crate::word_as(actor))
        );
        let value = e.mem.u32(part + 0x10) as i32;
        set_result(e, result, value as f64);
    }
    true
}

// Typed from 005a3c90
/// Condition function without Xbox PDB name: for an actor with a part object, 1.0 when its flag
/// test with mask 4 answers yes.
pub fn fn_005a3c90(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if !actor.is_null()
        && !engine_core::abi::RetVal::into_ret(typed_call!(
            crate::ai::FAMILY,
            0x008a_5270,
            crate::ai::actor_alert::process_slot_770(e, crate::word_as(actor))
        ))
        .ptr::<()>()
        .is_null()
    {
        let part = typed_call!(
            crate::ai::FAMILY,
            0x008a_5270,
            crate::ai::actor_alert::process_slot_770(e, crate::word_as(actor))
        );
        let flagged = typed_call!(
            crate::forms::FAMILY,
            0x0058_cba0,
            crate::forms::methods::hit_me_get_offset(e, crate::word_as(part), 4u32)
        );
        set_result(e, result, if flagged { 1.0 } else { 0.0 });
    }
    true
}

// Typed from 005a3d00
pub fn fn_005a3d00(
    e: &mut Engine,
    _reference: u32,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let player = e.global::<u32>(PLAYER);
    if !(typed_call!(
        crate::game_update::FAMILY,
        0x004e_af60,
        crate::game_update::readers::third_person(e, crate::word_as(player))
    ) != 0)
    {
        set_result(e, result, 1.0);
    }
    true
}

// Typed from 005a3d30
/// `Script::GetCauseofDeathConditionFunction`: -1.0, or for an actor the cause of death. The
/// reference is not checked for null.
pub fn script_get_causeof_death_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_minus_one(e, result);
    if e.vcall(reference.addr(), VSLOT_IS_ACTOR, &args![]).bool() {
        let cause = typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_30d0,
            crate::cell_refs::components::tesobjectrefr_query_in_order_4(
                e,
                crate::word_as(reference)
            )
        );
        set_result(e, result, cause as f64);
    }
    if trace_enabled(e) {
        // "Cause of death is >> %0.2f"
        trace_result(e, 0x0103_5e4c, result);
    }
    true
}

// Typed from 005a3db0
/// `Script::IsLimbGoneConditionFunction`: 1.0 when the reference is an actor and
/// `TESObjectREFR::GetDismembered` says the limb `param1` is gone.
pub fn script_is_limb_gone_condition_function(
    e: &mut Engine,
    reference: Ptr,
    param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if !actor.is_null()
        && typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_3090,
            crate::cell_refs::components::tes_object_refr_get_dismembered(
                e,
                crate::word_as(actor),
                crate::word_as(param1)
            )
        )
    {
        set_result(e, result, 1.0);
    }
    true
}

// Typed from 005a3e10
/// `Script::GetKillingBlowLimbConditionFunction`: -1.0, or for an actor
/// `TESObjectREFR::GetLastHitLimb`. The reference is not checked for null.
pub fn script_get_killing_blow_limb_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_minus_one(e, result);
    if e.vcall(reference.addr(), VSLOT_IS_ACTOR, &args![]).bool() {
        let limb = typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_3110,
            crate::cell_refs::components::tes_object_refr_get_last_hit_limb(
                e,
                crate::word_as(reference)
            )
        );
        set_result(e, result, limb as f64);
    }
    if trace_enabled(e) {
        // "Last hit limb is >> %0.0f"
        trace_result(e, 0x0103_5e68, result);
    }
    true
}

// Typed from 005a3e90
pub fn fn_005a3e90(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if !actor.is_null() {
        let player = e.global::<u32>(PLAYER);
        let value = e
            .vcall(actor.addr(), VSLOT_ACTOR_INT_344, &args![player, 0u32])
            .i32();
        let setting = e
            .call(SETTING_GET_INT_ADDRESS, &args![SETTING_OBJECT])
            .u32();
        let limit = e.mem.u32(setting) as i32;
        if value >= limit {
            set_result(e, result, 1.0);
        }
    }
    true
}

// Typed from 005a3f00
/// `Script::GetKillerConditionFunction`: for an actor whose virtual `+0x22c` (called with 0)
/// answers yes, 1.0 when `param1` is the word at `+0xc0` of the actor. The debug line is only
/// printed for actors.
pub fn script_get_killer_condition_function(
    e: &mut Engine,
    reference: Ptr,
    param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if !actor.is_null() {
        if e.vcall(actor.addr(), VSLOT_ACTOR_TEST_22C, &args![0u32])
            .bool()
            && param1 == e.mem.u32(actor.addr() + ACTOR_KILLER_OFFSET)
        {
            set_result(e, result, 1.0);
        }
        if trace_enabled(e) {
            // "IsKiller >> %0.2f"
            trace_result(e, 0x0103_5e84, result);
        }
    }
    true
}

// Typed from 005a3fa0
/// `Script::GetKillerObjectConditionFunction`: for an actor with a process whose virtual
/// `+0x22c` answers yes and a non-null `param1`: takes the actor's dismemberment extra data and
/// sets 1.0 when the node test says yes. Unlike its neighbours it does not clear the result first,
/// so a caller's value is left (and printed) when nothing sets it.
pub fn script_get_killer_object_condition_function(
    e: &mut Engine,
    reference: Ptr,
    param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    let actor = actor_of(e, reference);
    if !actor.is_null() {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
        if process != 0
            && e.vcall(actor.addr(), VSLOT_ACTOR_TEST_22C, &args![0u32])
                .bool()
            && param1 != 0
        {
            let list = typed_call!(
                crate::scripts::FAMILY,
                0x005d_43c0,
                crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                    e,
                    crate::word_as(actor)
                )
            );
            let extra = e
                .call(EXTRA_LIST_GET_DISMEMBERMENT_EXTRA, &args![list])
                .u32();
            let node = typed_call!(
                crate::scene::FAMILY,
                0x0082_5c00,
                crate::scene::frame::word_at_14(e, crate::word_as(extra))
            );
            if node != 0 {
                let found = e.with_stack(4, |e, slot| {
                    e.mem.set_u32(slot.addr(), node);
                    // 005a4031: `00500940` takes no stack word (plain RET); the pushed node
                    // address is the word of `005f65d0` (RET 4).
                    let list_node = typed_call!(
                        crate::scripts::FAMILY,
                        0x0050_0940,
                        crate::scripts::run::plus_18(e, crate::word_as(param1))
                    );
                    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x005f_65d0,
                        crate::forms::record_values::list_contains(
                            e,
                            crate::word_as(list_node),
                            crate::word_as(slot)
                        )
                    ))
                    .bool()
                });
                if found {
                    set_result(e, result, 1.0);
                }
            }
        }
    }
    if trace_enabled(e) {
        // "IsKillerObject >> %0.2f"
        trace_result(e, 0x0103_5e98, result);
    }
    true
}

// Typed from 005a4090
/// Condition function without Xbox PDB name: when `param1` and `param2` are both non-null, the
/// value `0048c1b0(param1 + 0x24, param2)`; otherwise the result is left alone.
pub fn fn_005a4090(e: &mut Engine, _reference: u32, param1: u32, param2: u32, result: Ptr) -> bool {
    if param2 != 0 && param1 != 0 {
        let value = e
            .call(REACTION_FORM_GET_VALUE, &args![param1 + 0x24, param2])
            .i32();
        set_result(e, result, value as f64);
    }
    true
}

// Typed from 005a40d0
/// Condition function without Xbox PDB name: for an actor, the lowest of the low four bits of the
/// actor flags word that is set, as 1.0 / 2.0 / 3.0 / 4.0; 0.0 for none.
pub fn fn_005a40d0(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if !actor.is_null() {
        let flags = typed_call!(
            crate::ai::FAMILY,
            0x0088_46e0,
            crate::ai::actor_frame::mover_flags(e, crate::word_as(actor))
        ) & 0xf;
        if flags & 1 != 0 {
            set_result(e, result, 1.0);
        } else if flags & 2 != 0 {
            let two: f64 = e.global(DOUBLE_TWO);
            set_result(e, result, two);
        } else if flags & 4 != 0 {
            let three: f64 = e.global(DOUBLE_THREE);
            set_result(e, result, three);
        } else if flags & 8 != 0 {
            let four: f64 = e.global(DOUBLE_FOUR);
            set_result(e, result, four);
        }
    }
    true
}

// Typed from 005a4160
/// Condition function without Xbox PDB name: for an actor, 1.0 when bit `0x10` of the flags word
/// is set, else 2.0 when bit `0x20` is.
pub fn fn_005a4160(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if !actor.is_null() {
        let flags = typed_call!(
            crate::ai::FAMILY,
            0x0088_46e0,
            crate::ai::actor_frame::mover_flags(e, crate::word_as(actor))
        ) & 0x30;
        if flags & 0x10 != 0 {
            set_result(e, result, 1.0);
        } else if flags & 0x20 != 0 {
            let two: f64 = e.global(DOUBLE_TWO);
            set_result(e, result, two);
        }
    }
    true
}

// Typed from 005a41c0
/// `Script::GetAnimActionConditionFunction`: -1.0, or for an actor `Actor::GetAnimAction`.
pub fn script_get_anim_action_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_minus_one(e, result);
    let actor = actor_of(e, reference);
    if !actor.is_null() {
        let action = typed_call!(
            crate::ai::FAMILY,
            0x008a_7570,
            crate::ai::actor_steps::anim_action(e, crate::word_as(actor))
        );
        set_result(e, result, action as f64);
    }
    true
}

// Typed from 005a4210
pub fn fn_005a4210(e: &mut Engine, reference: u32, param1: u32, _param2: u32, result: Ptr) -> bool {
    if reference == 0 || reference == param1 {
        set_result(e, result, 0.0);
    } else {
        set_result(e, result, 1.0);
    }
    true
}

// Typed from 005a4240
/// Condition function without Xbox PDB name: for an actor whose virtual `+0x3f8` returns an
/// object, the count of that object.
pub fn fn_005a4240(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if !actor.is_null() {
        let object = e
            .vcall(actor.addr(), VSLOT_REF_COUNTED_OBJECT, &args![])
            .u32();
        if object != 0 {
            let count = typed_call!(
                crate::ai::FAMILY,
                0x0099_0890,
                crate::ai::methods::bs_simple_array_get_offset(e, crate::word_as(object))
            );
            set_result(e, result, count as f64);
        }
    }
    true
}

// Typed from 005a42b0
pub fn fn_005a42b0(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if !actor.is_null() {
        let object = e
            .vcall(actor.addr(), VSLOT_REF_COUNTED_OBJECT, &args![])
            .ptr::<()>();
        if !object.is_null() {
            let value = typed_call!(super::FAMILY, 0x005a_4320, fn_005a4320(e, object));
            set_result(e, result, value as f64);
        }
    }
    true
}

// Typed from 005a4320
/// Calls `0044ddc0` on `this + 8` and returns its result.
pub fn fn_005a4320(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(
        leaf::FAMILY,
        0x0044_ddc0,
        leaf::word_at_8(e, this.addr() + 8)
    )
}

// Typed from 005a4340
pub fn fn_005a4340(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if !actor.is_null() && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) != 0 {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
        let value = e.vcall(process, VSLOT_PROCESS_BYTE_388, &args![]).u32() & 0xff;
        set_result(e, result, value as f64);
    }
    true
}

// Typed from 005a43b0
/// Condition function without Xbox PDB name: for an actor, the byte test of the process lists
/// with the actor.
pub fn fn_005a43b0(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let actor = actor_of(e, reference);
    if !actor.is_null() {
        let value = e
            .call(PROCESS_LISTS_TEST_REFERENCE, &args![PROCESS_LISTS, actor])
            .u32()
            & 0xff;
        set_result(e, result, value as f64);
    }
    true
}

// Typed from 005a4410
/// `Script::GetIsObjectTypeConditionFunction`: 1.0 when the form type of the reference's base
/// form is `param1`. Neither the reference nor the base form is checked for null.
pub fn script_get_is_object_type_condition_function(
    e: &mut Engine,
    reference: Ptr,
    param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
    let form_type = u32::from(typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1170,
        crate::dispatch::form_words::byte_at_4(e, crate::word_as(base))
    ));
    if form_type == param1 {
        set_result(e, result, 1.0);
    }
    if trace_enabled(e) {
        // "GetIsObjectType is  >> %0.2f"
        trace_result(e, 0x0103_5eb0, result);
    }
    true
}

// Typed from 005a4480
/// `Script::GetDialogueEmotionConditionFunction`: 0.0, or when the reference's virtual `+0xfc`
/// answers yes: the emotion (virtual `+0x2d0`), changed to -1.0 when the byte at `+0x86` of the
/// reference is zero. The reference is not checked for null.
pub fn script_get_dialogue_emotion_condition_function(
    e: &mut Engine,
    reference: Ptr,
    _param1: u32,
    _param2: u32,
    result: Ptr,
) -> bool {
    set_result(e, result, 0.0);
    if e.vcall(reference.addr(), VSLOT_IS_MOBILE_OBJECT, &args![])
        .bool()
    {
        let emotion = e.vcall(reference.addr(), VSLOT_EMOTION, &args![]).i32();
        set_result(e, result, emotion as f64);
        if typed_call!(
            crate::scripts::FAMILY,
            0x005a_4520,
            crate::scripts::conditions_p2b::fn_005a4520(e, crate::word_as(reference))
        ) == 0
        {
            set_minus_one(e, result);
        }
    }
    if trace_enabled(e) {
        // "GetEmotion >> %0.2f"
        trace_result(e, 0x0103_5ed0, result);
    }
    true
}

// ---- Exe data, globals and virtual slots of the later functions -------------------------

/// `3.0` and `4.0` (`double`s in the exe's data); `2.0` is [`DOUBLE_TWO`].
const DOUBLE_THREE: u32 = 0x0102_1928;
const DOUBLE_FOUR: u32 = 0x0101_db80;

/// Virtual (vtable `+0x344`) on an actor, called with (the player, 0): an `int`.
const VSLOT_ACTOR_INT_344: u32 = 0x344;
/// The static object whose method `0043d4d0` returns the address of an `int` setting.
const SETTING_OBJECT: u32 = 0x011d_0844;
const SETTING_GET_INT_ADDRESS: u32 = 0x0043_d4d0;
/// `[this + 0xc0]` of an actor is the value `GetKiller` compares with.
const ACTOR_KILLER_OFFSET: u32 = 0xc0;
/// `ExtraDataList::GetDismembermentExtra`, then an unnamed getter that
/// `GetKillerObject` chains on its result.
const EXTRA_LIST_GET_DISMEMBERMENT_EXTRA: u32 = 0x0042_e8c0;
/// `tesreactionform`: `this` the object at `param1 + 0x24`, one argument.
const REACTION_FORM_GET_VALUE: u32 = 0x0048_c1b0;
/// Virtual (vtable `+0x3f8`) on a reference: an object (or null) that `fn_005a4240` and
/// `fn_005a42b0` count.
const VSLOT_REF_COUNTED_OBJECT: u32 = 0x3f8;
/// Virtual (vtable `+0x388`) on the actor's middle-high process: a byte.
const VSLOT_PROCESS_BYTE_388: u32 = 0x388;
/// The process-list singleton and its byte test of a reference.
const PROCESS_LISTS: u32 = 0x011e_0e80;
const PROCESS_LISTS_TEST_REFERENCE: u32 = 0x0097_3d50;
/// Virtual (vtable `+0x2d0`) on a reference: the emotion.
const VSLOT_EMOTION: u32 = 0x2d0;
