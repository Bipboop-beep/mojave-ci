//! `Actor` (`fallout/ai/actor`, its Xbox PDB source unit), part 3: its functions from
//! `00891d70` to `008a4af0` (batches ai-005 and ai-006), turned native from the translation in
//! `engine-fallout-ai` (`units/fallout_ai/actor_p3.rs`).
//!
//! - The inventory: the gold, the objects test, picking a reference up and removing it from the
//!   world, paying gold, adding, giving and dropping items.
//! - `Actor::ShouldTalkTo`, `Actor::InitPackageLocations`, the fatigue and health percentages.
//! - Attacks: `Actor::QueueAttack`, `Actor::StartAttack`, the block animation's update, the idle,
//!   recoil and movement-direction groups, the animation's speed multiplier.
//! - Animation groups: `Actor::PickAnimations`, `Actor::GetAnimGroup` and its duration, the
//!   avoid and surface packages.
//! - Combat hits: `Actor::CombatHit`, `Actor::HitMe` (with its two forms), the blocked attack, the
//!   head tracking test.
//! - Death and life: `Actor::Kill`, `Actor::Resurrect`, the life state, the critical stage,
//!   `Actor::StopCombat` and the combat state's clear, the full restore, the current speed, the
//!   detection level against another actor, the drawn weapon test, a random worn armour.
//! - The small getters and setters the unit holds beside them.
//!
//! **Native.** The code follows the translation call for call: the callees other families type are
//! typed calls, this unit's own functions and the AI family's other members are typed calls of
//! the family, every slot is called through the slot and every other callee by address, as the exe
//! calls it; the members that hold an extender's seam (`0087f3d0`, `0088c650`, `0088c830`,
//! `0088e8d0`, `008a73e0`) are called by address too.
//! `Actor::StopCombat` (`008a06c0`), which a plugin may override, is called by address. Every
//! `e.site`, `e.jip_patches` and `e.hook_users` check of the translation stays at its point: the
//! seams of JIP LN NVSE and JohnnyGuitar NVSE in `Actor::HitMe` (`0089abdc`, `0089b455`,
//! `0089d2ff`), `Actor::Kill` (`0089dc0e`, `0089e790`, `0089f351`, `0089f4a4`), the control flag
//! test (`008a04b2`), the full restore (`008a0963`), the detection level (`008a0dab`, `008a1291`,
//! `008a131d`, `008a147c`, `008a152d`) and the life state (`008a19cf`).
//!
//! **Threads and floats.** The combat, detection and animation code runs on main and on the AI
//! threads, so the family's row says both. Every computed float is the translation's, which
//! computes in `f64` and rounds to `f32` where the exe stores a float: the exe's result at the AI
//! threads' 53-bit precision.

use super::{
    actor_alert, actor_ammo, actor_core, actor_core_packages, actor_core_values, actor_dialogue,
    actor_dismember, actor_factions, actor_life_state, actor_melee, actor_mover, actor_p2_equip,
    actor_p2_frame, actor_p2_hit, actor_p2_items, actor_p2_sight, actor_p2_speed, actor_p2_trap,
    actor_p6, actor_p6b, actor_p7, actor_packages, actor_pathing, actor_reactions, mobile_object,
    mobile_object_dialogue, word_as, FAMILY,
};
use crate::native::to_float;
use crate::{
    ai_queries, animation, cell_refs, crt, dispatch, draw, extra_data, forms, game_update, havok,
    interface, magic, multibound, pathing, process, scene, scripts,
};
use engine_core::prelude::*;
use engine_core::x87::fistp_chop64;
use engine_core::x87::x87_step;

/// `Interface::QueueMenuCreate`: called by address, with the six words the exe pushes (the
/// typed version reads five).
/// The global `PlayerCharacter *` (`thePlayer`).
const PLAYER_CHARACTER: u32 = 0x011d_ea3c;
/// The `ProcessLists` singleton (its address is the `this` of `0096f450`).
const PROCESS_LISTS: u32 = 0x011e_0e80;

/// Form type byte accessor: `*(u8 *)(form + 4)`.
/// `InventoryChanges::GetGoldAmount`.
const INVENTORY_CHANGES_GET_GOLD_AMOUNT: u32 = 0x004c_b320;
/// `InventoryChanges::ContainerHasObjects`.
const CONTAINER_HAS_OBJECTS: u32 = 0x004c_ffe0;
/// `InventoryChanges::GetInventoryItem`.
const GET_INVENTORY_ITEM: u32 = 0x004d_0650;
/// `GarbageCollector::Add` (cdecl).
const GARBAGE_COLLECTOR_ADD: u32 = 0x0086_7f90;
/// `TESObjectCELL::RemoveReference`.
/// `TESObjectWEAP::GetCurrentAmmo`.
const WEAPON_GET_CURRENT_AMMO: u32 = 0x0052_5980;
/// `TESObjectWEAP::GetAmmoRegenRate` (returns a `float` in ST0).
const WEAPON_GET_AMMO_REGEN_RATE: u32 = 0x0070_9430;
/// `ItemChange::HasModEffectActive_ov2` (engine map name; takes a mod effect
/// number).
const ITEM_CHANGE_HAS_MOD_EFFECT_ACTIVE: u32 = 0x004b_da70;
/// Scalar deleting destructor of the inventory entry objects the code gets
/// from `Actor` virtual slot `0x3bc` and `GetInventoryItem` (flag 1 = delete).
/// Clears the list returned by `ProcessLists` (the temporary list's
/// `RemoveAll`).
/// Scalar deleting destructor of that temporary list (flag 1 = delete).
/// `0096f450`: the list of actors the process lists find for a form id and
/// actor (`this` = [`PROCESS_LISTS`]).
const PROCESS_LISTS_FIND_ACTORS: u32 = 0x0096_f450;
/// `Actor` virtual slot `0x17c`: the item-adding worker (10 words) the
/// item functions end in.
const ACTOR_SLOT_ADD_ITEM: u32 = 0x17c;
/// `Actor` virtual slot `0x22c` (returns a bool, takes one word).
const ACTOR_SLOT_22C: u32 = 0x22c;
/// `Actor` virtual slot `0x3bc`: returns a freshly allocated inventory entry
/// (one word argument, `6`).
const ACTOR_SLOT_3BC: u32 = 0x3bc;
/// `Actor` virtual slot `0x218`.
const ACTOR_SLOT_218: u32 = 0x218;
/// `Actor` virtual slot `0x1e4` (`Actor::GetAnimation` in the `Character`
/// vtable).
const ACTOR_SLOT_GET_ANIMATION: u32 = 0x1e4;
/// `Actor` virtual slot `0x1e8`.
const ACTOR_SLOT_1E8: u32 = 0x1e8;
/// `Actor` virtual slot `0x3ec` (4 words).
const ACTOR_SLOT_3EC: u32 = 0x3ec;
/// `Actor` virtual slot `0x1f4`: returns a pointer to a position (z at +8).
const ACTOR_SLOT_POSITION: u32 = 0x1f4;
/// Process virtual slot `0x148` (`MiddleHighProcess::GetCurrentWeapon` in
/// the high process vtable).
const PROCESS_SLOT_CURRENT_WEAPON: u32 = 0x148;
/// Process virtual slot `0x14c` (`MiddleHighProcess::GetCurrentAmmo` in the
/// high process vtable).
const PROCESS_SLOT_CURRENT_AMMO: u32 = 0x14c;
/// Process virtual slot `0x1cc` (`MiddleHighProcess::ForceWeaponDrawnSheathed`
/// in the high process vtable; `drawn`, two animation objects, the actor).
const PROCESS_SLOT_FORCE_WEAPON_DRAWN: u32 = 0x1cc;

/// `0.0` (`double`).
const ZERO_DOUBLE: u32 = 0x0101_2060;
/// `FLT_MAX` (`float`).
const FLOAT_MAX: u32 = 0x0108_4100;

layout! {
    /// `Actor` (Xbox PDB). Only the fields this part uses, at their PC
    /// offsets (the Xbox PDB's offsets minus `0x10` from `pCurrentProcess`
    /// on, since `TESForm` is `0x18` bytes on PC). The size is the Xbox
    /// PDB's; the PC allocation size has not been checked, so do not
    /// allocate an `Actor` by it.
    pub struct Actor: 0x1c4 {
        0x68 pCurrentProcess: Ptr,
        0x74 fUpdateTargetTimer: f32,
        0xAC pRagdollController: Ptr,
        0x104 bInCombat: bool,
        0x108 eLifeState: u32,
        0x10C eCriticalStage: u32,
        0x110 eQueuedattack: u32,
        0x158 fHeadTrackTimer: f32,
        0x198 pInitialPackage: u32,
        0xC0 pMyKiller: Ptr,
    }
}

fn player(e: &Engine) -> Ptr<Actor> {
    Ptr::new(e.global::<u32>(PLAYER_CHARACTER))
}

fn extra_data_list_of(e: &mut Engine, refr: Ptr) -> Ptr {
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(refr))
    ))
    .ptr()
}

fn form_type(e: &mut Engine, form: Ptr) -> u32 {
    u32::from(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1170,
        crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
    ))
}

fn base_form(e: &mut Engine, refr: Ptr) -> Ptr {
    typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, refr))
        .into_ret()
        .ptr()
}

fn entry_form(e: &mut Engine, entry: Ptr) -> Ptr {
    typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry))
        .into_ret()
        .ptr()
}

/// The first extra data list of an inventory entry, `0` when it has none
/// (`if (list) first = *list->item_slot`).
fn first_extra_data_list(e: &mut Engine, entry: Ptr) -> Ptr {
    let mut first = Ptr::NULL;
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, entry)) != 0 {
        let list = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, entry))
            .into_ret()
            .ptr::<()>();
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
        first = Ptr::new(e.mem.u32(slot));
    }
    first
}

/// Deletes an inventory entry object, if there is one.
fn delete_entry(e: &mut Engine, entry: Ptr) {
    if !entry.is_null() {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_59e0,
            crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_12(
                e,
                crate::word_as(entry),
                1u32
            )
        );
    }
}

/// Walks the actors found by `0096f450` and calls `visit` on each until a
/// null item, then clears and deletes the temporary list.
fn visit_found_actors(e: &mut Engine, list: Ptr, mut visit: impl FnMut(&mut Engine, Ptr)) {
    let mut node = list;
    while !node.is_null() {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        if e.mem.u32(slot) == 0 {
            break;
        }
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let actor = Ptr::new(e.mem.u32(slot));
        visit(e, actor);
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node))
            .into_ret()
            .ptr();
    }
    if !list.is_null() {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0047_0470,
            crate::scene::containers::list_clear(e, crate::word_as(list))
        );
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0047_02f0,
            crate::scene::containers::list_delete(e, crate::word_as(list), 1u32)
        );
    }
}

// Typed from 00891d70
pub fn actor_get_gold_amount(e: &mut Engine, this: Ptr<Actor>) -> u32 {
    let mut gold = 0;
    let extra = extra_data_list_of(e, this.cast());
    let changes = typed_call!(
        extra_data::FAMILY,
        0x0041_8520,
        extra_data::access::container_changes(e, word_as(extra))
    )
    .into_ret()
    .ptr::<()>();
    if !changes.is_null() {
        gold = e
            .call(INVENTORY_CHANGES_GET_GOLD_AMOUNT, &args![changes])
            .u32();
    }
    gold
}

// Typed from 00891db0
pub fn actor_has_objects(
    e: &mut Engine,
    this: Ptr<Actor>,
    arg_1: u32,
    arg_2: u32,
    arg_3: u32,
    arg_4: u32,
    arg_5: u32,
) -> bool {
    let extra = extra_data_list_of(e, this.cast());
    let changes = typed_call!(
        extra_data::FAMILY,
        0x0041_8520,
        extra_data::access::container_changes(e, word_as(extra))
    )
    .into_ret()
    .ptr::<()>();
    if changes.is_null() {
        return false;
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004c_ffe0,
        crate::forms::inventorychanges::inventory_changes_container_has_objects(
            e,
            crate::word_as(changes),
            crate::word_as(arg_1),
            crate::word_as(arg_2),
            crate::word_as(arg_3),
            crate::word_as(arg_5),
            crate::word_as(arg_4),
            crate::word_as(this)
        )
    )
}

// Typed from 00892460
pub fn actor_remove_picked_up_object_from_world(e: &mut Engine, refr: Ptr, delete_it: u8) {
    let world = e.vcall(refr.addr(), 0x1d0, &args![]).u32();
    typed_call!(
        crate::havok::FAMILY,
        0x00c6_a270,
        crate::havok::display_streams::bhk_world_activate(
            e,
            crate::word_as(world),
            crate::word_as(1u32),
            crate::word_as(1u32),
            crate::word_as(0u32)
        )
    );
    if delete_it == 0 {
        engine_core::typed_call!(
            crate::refr_3d::FAMILY,
            0x0057_2230,
            crate::refr_3d::queries::tes_object_refr_mark_as_picked_up(e, crate::word_as(refr))
        );
    } else {
        let cell = typed_call!(
            ai_queries::FAMILY,
            0x008d_6f30,
            ai_queries::queries::word_at_40(e, word_as(refr))
        )
        .into_ret()
        .ptr::<()>();
        e.vcall(refr.addr(), 0x1c0, &args![]);
        e.call(GARBAGE_COLLECTOR_ADD, &args![refr]);
        if !cell.is_null() {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_ca90,
                crate::cell_refs::scene_effects::tes_object_cell_remove_reference(
                    e,
                    crate::word_as(cell),
                    crate::word_as(refr)
                )
            );
        }
    }
}

// Typed from 008924e0
pub fn actor_pay_gold_to_actor(e: &mut Engine, this: Ptr<Actor>, arg_1: u32, arg_2: u32) {
    let extra = extra_data_list_of(e, this.cast());
    let changes = typed_call!(
        extra_data::FAMILY,
        0x0041_8520,
        extra_data::access::container_changes(e, word_as(extra))
    )
    .into_ret()
    .ptr::<()>();
    typed_call!(
        crate::forms::FAMILY,
        0x004c_b4b0,
        crate::forms::component_queries::inventory_changes_remove_gold(
            e,
            changes,
            this.addr(),
            word_as(arg_2),
            arg_1
        )
    );
}

/// `current / base` of an actor value of the owner at `this + 0xa4`
/// (slot `0x00` gives the base as an integer, slot `0x0c` the current value),
/// `1.0` when the base is 0.
fn actor_value_percentage(e: &mut Engine, this: Ptr<Actor>, actor_value: u32) -> f32 {
    let base = e.vcall(this.addr() + 0xa4, 0x00, &args![actor_value]).i32();
    let result = if base == 0 {
        1.0
    } else {
        let current = e.vcall(this.addr() + 0xa4, 0x0c, &args![actor_value]).f32();
        current as f64 / base as f64
    };
    to_float(result)
}

// Typed from 00893530
pub fn actor_get_fatigue_percentage(e: &mut Engine, this: Ptr<Actor>) -> f32 {
    actor_value_percentage(e, this, 0x16)
}

// Typed from 00893590
pub fn actor_get_health_percentage(e: &mut Engine, this: Ptr<Actor>) -> f32 {
    actor_value_percentage(e, this, 0x10)
}

/// `Actor` slots `0x1e4` and `0x1e8` give the two objects the process needs
/// to force the weapon drawn (`drawn` 1) or sheathed (0); the process is read
/// after those calls.
fn force_weapon_drawn(e: &mut Engine, this: Ptr<Actor>, drawn: u32) {
    let biped_a = e
        .vcall(this.addr(), ACTOR_SLOT_GET_ANIMATION, &args![])
        .u32();
    let biped_b = e.vcall(this.addr(), ACTOR_SLOT_1E8, &args![]).u32();
    let process = e.get(this, Actor::pCurrentProcess);
    e.vcall(
        process.addr(),
        PROCESS_SLOT_FORCE_WEAPON_DRAWN,
        &args![drawn, biped_b, biped_a, this],
    );
}

/// Whether `ammo_form` is the ammunition of the process's current weapon
/// (`TESObjectWEAP::GetCurrentAmmo` of the current weapon's form).
fn current_weapon_takes_ammo(e: &mut Engine, this: Ptr<Actor>, ammo_form: Ptr) -> bool {
    let process = e.get(this, Actor::pCurrentProcess);
    let weapon = e
        .vcall(process.addr(), PROCESS_SLOT_CURRENT_WEAPON, &args![])
        .ptr::<()>();
    let weapon_form = entry_form(e, weapon);
    let ammo = e
        .call(WEAPON_GET_CURRENT_AMMO, &args![weapon_form, this])
        .ptr::<()>();
    ammo_form == ammo
}

/// The tail both pickup functions share once the picked-up form is the
/// current weapon's ammunition: when the weapon has no ammunition regeneration
/// (`TESObjectWEAP::GetAmmoRegenRate` of the weapon with mod effect 6, at
/// most 0.0), the weapon is equipped again through `Actor` slot `0x3ec`.
fn requip_weapon_if_no_ammo_regen(e: &mut Engine, this: Ptr<Actor>) {
    let process = e.get(this, Actor::pCurrentProcess);
    let item = e
        .vcall(process.addr(), PROCESS_SLOT_CURRENT_WEAPON, &args![])
        .ptr::<()>();
    let mod_active = e
        .call(ITEM_CHANGE_HAS_MOD_EFFECT_ACTIVE, &args![item, 6u32])
        .u8();
    let item = e
        .vcall(process.addr(), PROCESS_SLOT_CURRENT_WEAPON, &args![])
        .ptr::<()>();
    let weapon_form = entry_form(e, item);
    let rate = e
        .call(WEAPON_GET_AMMO_REGEN_RATE, &args![weapon_form, mod_active])
        .f32() as f64;
    let zero: f64 = e.global(ZERO_DOUBLE);
    if rate <= zero {
        let item = e
            .vcall(process.addr(), PROCESS_SLOT_CURRENT_WEAPON, &args![])
            .ptr::<()>();
        let mod_active = e
            .call(ITEM_CHANGE_HAS_MOD_EFFECT_ACTIVE, &args![item, 2u32])
            .u8();
        let drawn = typed_call!(FAMILY, 0x008a_16d0, actor_is_weapon_drawn(e, this))
            .into_ret()
            .u8();
        let item = e
            .vcall(process.addr(), PROCESS_SLOT_CURRENT_WEAPON, &args![])
            .ptr::<()>();
        let weapon_form = entry_form(e, item);
        e.vcall(
            this.addr(),
            ACTOR_SLOT_3EC,
            &args![weapon_form, drawn, mod_active, 0u32],
        );
    }
}

// Typed from 00891e00
pub fn fn_00891e00(e: &mut Engine, this: Ptr<Actor>, refr: Ptr, count: u32, flag: u8) {
    let mut count = count;
    let mut flag = flag;
    let player = player(e);

    e.vcall(refr.addr(), 0x4c, &args![0u32]);
    let base = if refr.is_null() {
        Ptr::NULL
    } else {
        base_form(e, refr)
    };
    let base_type = if base.is_null() {
        0
    } else {
        form_type(e, base)
    };

    // Everyone who has this reference as their package target stops
    // targeting it.
    let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, refr));
    let list = e
        .call(
            PROCESS_LISTS_FIND_ACTORS,
            &args![PROCESS_LISTS, form_id, this],
        )
        .ptr::<()>();
    typed_call!(
        FAMILY,
        0x008a_ded0,
        actor_melee::play_pickup_sound(e, this.cast(), word_as(base), 1u8, 0u8)
    );
    visit_found_actors(e, list, |e, target| {
        let on_this_reference = !target.is_null()
            && Ptr::new(typed_call!(
                FAMILY,
                0x0088_1650,
                actor_core_packages::current_package_target(e, word_as(target))
            )) == refr;
        if on_this_reference {
            typed_call!(
                FAMILY,
                0x0088_1620,
                actor_core_packages::set_current_target(e, word_as(target), word_as(this))
            );
        } else {
            typed_call!(
                FAMILY,
                0x0088_1620,
                actor_core_packages::set_current_target(e, word_as(target), 0u32)
            );
        }
    });

    // Ownership.
    if e.vcall(this.addr(), ACTOR_SLOT_218, &args![]).bool() {
        let mut remove_ownership = true;
        let owner = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_7790,
            crate::cell_refs::refr_ownership::owner(e, crate::word_as(refr))
        );
        if owner != 0
            && !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_85e0,
                crate::cell_refs::scene_effects::tes_object_refr_is_an_owner(
                    e,
                    crate::word_as(refr),
                    crate::word_as(this),
                    crate::word_as(1u32)
                )
            ))
            .bool()
        {
            let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this))
                .into_ret()
                .ptr::<()>();
            if typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, acquire)) == 0 {
                let owner = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_7790,
                    crate::cell_refs::refr_ownership::owner(e, crate::word_as(refr))
                );
                typed_call!(
                    FAMILY,
                    0x008b_fa40,
                    actor_p7::steal_alarm(
                        e,
                        this.cast(),
                        refr,
                        word_as(base),
                        word_as(count),
                        0u32,
                        owner
                    )
                );
                if typed_call!(
                    ai_queries::FAMILY,
                    0x0049_3bb0,
                    ai_queries::queries::byte_at_104(e, word_as(this))
                )
                .into_ret()
                .bool()
                    && this != player
                {
                    let extra = extra_data_list_of(e, refr);
                    typed_call!(
                        extra_data::FAMILY,
                        0x0041_aed0,
                        extra_data::setters::remove_ownership(e, word_as(extra))
                    );
                } else {
                    let extra = extra_data_list_of(e, refr);
                    let mut owner_form = typed_call!(
                        extra_data::FAMILY,
                        0x0042_16f0,
                        extra_data::followers::lev_crea_original_base(e, word_as(extra))
                    )
                    .into_ret()
                    .ptr::<()>();
                    if owner_form.is_null() {
                        owner_form = base_form(e, refr);
                    }
                    let extra = extra_data_list_of(e, refr);
                    typed_call!(
                        extra_data::FAMILY,
                        0x0041_9700,
                        extra_data::access::set_ownership(e, word_as(extra), word_as(owner_form))
                    );
                }
                remove_ownership = false;
            }
        }
        if remove_ownership {
            let extra = extra_data_list_of(e, refr);
            typed_call!(
                extra_data::FAMILY,
                0x0041_aed0,
                extra_data::setters::remove_ownership(e, word_as(extra))
            );
        }
    }

    // A drawn weapon is sheathed around the pickup.
    let mut redraw = false;
    let mut weapon_form = Ptr::NULL;
    let picked_base = base_form(e, refr);
    let picked_type = form_type(e, picked_base);
    if picked_type == 0x28 {
        weapon_form = base_form(e, refr);
        let weapon_type = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_6390,
            crate::cell_refs::methods::modelloader_get_current_weapon(
                e,
                crate::word_as(weapon_form)
            )
        );
        if weapon_type == 10 || weapon_type == 11 {
            let process = e.get(this, Actor::pCurrentProcess);
            if e.vcall(process.addr(), PROCESS_SLOT_CURRENT_AMMO, &args![])
                .u32()
                != 0
            {
                let current = e
                    .vcall(process.addr(), PROCESS_SLOT_CURRENT_AMMO, &args![])
                    .ptr::<()>();
                let current_form = entry_form(e, current);
                if weapon_form == current_form
                    && typed_call!(FAMILY, 0x008a_16d0, actor_is_weapon_drawn(e, this))
                        .into_ret()
                        .bool()
                {
                    force_weapon_drawn(e, this, 0);
                    redraw = true;
                }
            }
        }
    } else if picked_type == 0x29 {
        flag = 0;
        let extra = extra_data_list_of(e, refr);
        let stack_count = typed_call!(
            extra_data::FAMILY,
            0x0041_8770,
            extra_data::access::count(e, word_as(extra))
        )
        .into_ret()
        .u16() as i16;
        if stack_count < 1 {
            let base = base_form(e, refr);
            count = u32::from(engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1170,
                crate::dispatch::form_words::byte_at_4(e, crate::word_as(base.byte_add(0x80)))
            ));
        }
    }

    // The pickup itself.
    let mut removed_from_world = false;
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_0250,
        crate::forms::fields::tesdatahandler_test_bit_0_at_8(e, crate::word_as(refr))
    ) || typed_call!(
        forms::FAMILY,
        0x0048_4e60,
        forms::tesform::get_file(e, word_as(refr), word_as(0xffff_ffffu32))
    )
    .into_ret()
    .u32()
        != 0
        || engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_53d0,
            crate::cell_refs::refr_animation::get_ref_persists(e, crate::word_as(refr))
        )
    {
        engine_core::typed_call!(crate::forms::FAMILY, 0x0057_4b30, crate::forms::unplaced_a_005::inventory::ref_pick_up_item(e, crate::word_as(this), crate::word_as(refr), crate::word_as(count), crate::word_as(flag), crate::word_as(0u32)); words this, refr, count, flag, 0u32);
    } else if typed_call!(
        game_update::FAMILY,
        0x0057_2d30,
        game_update::script_blocks::has_action(e, word_as(refr), word_as(2u32))
    )
    .into_ret()
    .bool()
        || e.vcall(refr.addr(), 0x224, &args![]).bool()
    {
        engine_core::typed_call!(crate::forms::FAMILY, 0x0057_4b30, crate::forms::unplaced_a_005::inventory::ref_pick_up_item(e, crate::word_as(this), crate::word_as(refr), crate::word_as(count), crate::word_as(0u32), crate::word_as(0u32)); words this, refr, count, 0u32, 0u32);
    } else {
        engine_core::typed_call!(crate::forms::FAMILY, 0x0057_4b30, crate::forms::unplaced_a_005::inventory::ref_pick_up_item(e, crate::word_as(this), crate::word_as(refr), crate::word_as(count), crate::word_as(0u32), crate::word_as(0u32)); words this, refr, count, 0u32, 0u32);
        removed_from_world = true;
    }

    if redraw {
        e.vcall(
            this.addr(),
            ACTOR_SLOT_3EC,
            &args![weapon_form, 0u32, 0u32, 0u32],
        );
        force_weapon_drawn(e, this, 1);
    }

    // Ammunition regeneration: skipped when the current ammunition item has a
    // successor.
    let process = e.get(this, Actor::pCurrentProcess);
    let mut skip_ammo = false;
    if e.vcall(process.addr(), PROCESS_SLOT_CURRENT_AMMO, &args![])
        .u32()
        != 0
    {
        let ammo_item = e
            .vcall(process.addr(), PROCESS_SLOT_CURRENT_AMMO, &args![])
            .ptr::<()>();
        skip_ammo = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, ammo_item)) != 0;
    }
    if !skip_ammo {
        let weapon = e
            .vcall(process.addr(), PROCESS_SLOT_CURRENT_WEAPON, &args![])
            .u32();
        if weapon != 0 && current_weapon_takes_ammo(e, this, base) {
            requip_weapon_if_no_ammo_regen(e, this);
        }
    }

    // Equip the ammunition entry the actor now holds.
    if !typed_call!(
        ai_queries::FAMILY,
        0x0049_3bb0,
        ai_queries::queries::byte_at_104(e, word_as(this))
    )
    .into_ret()
    .bool()
    {
        let mut entry = Ptr::NULL;
        if base_type == 0x28 {
            entry = e.vcall(this.addr(), ACTOR_SLOT_3BC, &args![6u32]).ptr();
        }
        if !entry.is_null() {
            let form = entry_form(e, entry);
            if typed_call!(
                FAMILY,
                0x008b_c9d0,
                actor_p6b::can_be_commanded(e, this.cast(), form, 1u8)
            ) {
                let form = entry_form(e, entry);
                engine_core::typed_call!(
                    FAMILY,
                    0x0088_c650,
                    super::actor_p2_equip::queue_equip_object(
                        e,
                        crate::word_as(this),
                        crate::word_as(form),
                        crate::word_as(1u32),
                        engine_core::Ptr::new(0),
                        1u8,
                        0u8,
                        1u8
                    )
                );
            }
            delete_entry(e, entry);
        }
    }

    e.vcall(refr.addr(), 0xc4, &args![1u32]);
    let removed = u32::from(removed_from_world);
    if typed_call!(
        FAMILY,
        0x008c_7aa0,
        super::actor_update::thread_is_special(e)
    )
    .into_ret()
    .bool()
    {
        let tes = typed_call!(FAMILY, 0x0045_37b0, super::actor_update::current_object(e))
            .into_ret()
            .ptr::<()>();
        engine_core::typed_call!(
            crate::task_queue::FAMILY,
            0x0087_afa0,
            crate::task_queue::interface::fn_0087afa0(
                e,
                crate::word_as(tes),
                crate::word_as(refr),
                crate::word_as(removed)
            )
        );
    } else {
        typed_call!(
            FAMILY,
            0x0089_2460,
            actor_remove_picked_up_object_from_world(e, refr, u8::from(removed_from_world))
        );
    }
}

/// `BSAnimGroupSequence::GetScaledTime` (takes a `float`, returns one).
const SEQUENCE_GET_SCALED_TIME: u32 = 0x004e_ec60;
/// The `this` of [`MESSAGE_TEXT`].
const MESSAGE_SOURCE: u32 = 0x011d_3264;
/// `007052f0` (cdecl, 6 words): shows a message: text, 0, icon path, 0,
/// duration (`float`), 0.
const SHOW_MESSAGE: u32 = 0x0070_52f0;
/// The path of the sad Vault Boy message icon.
const MESSAGE_ICON_PATH: u32 = 0x0102_08a0;
/// The message duration, `2.0f`.
const MESSAGE_DURATION: u32 = 0x0101_62c0;
/// The setting-like object whose `float` the owner-value check compares.
const OWNER_VALUE_SETTING: u32 = 0x011d_0f78;
/// `TESObjectWEAP::GetFormClipRounds` (takes a flag).
const WEAPON_GET_FORM_CLIP_ROUNDS: u32 = 0x004f_e160;
/// `Actor` virtual slot `0x3c4` (no arguments).
const ACTOR_SLOT_3C4: u32 = 0x3c4;
/// `Actor` virtual slot `0x428` (returns an object that takes `1`).
const ACTOR_SLOT_428: u32 = 0x428;

// Typed from 00892520
pub fn fn_00892520(e: &mut Engine, this: Ptr<Actor>, item: Ptr, extra: Ptr, arg_3: u32) {
    let player = player(e);
    if form_type(e, item) == 0x31 && this == player {
        engine_core::typed_call!(
            FAMILY,
            0x0096_6a70,
            super::playercharacter_p3::player_character_add_note(
                e,
                crate::word_as(player),
                crate::word_as(item),
                1u8
            )
        );
        if !extra.is_null() {
            e.vcall(extra.addr(), 0, &args![1u32]);
        }
        return;
    }

    if !extra.is_null() && this == player {
        let owner = typed_call!(
            extra_data::FAMILY,
            0x0041_8660,
            extra_data::access::ownership(e, word_as(extra))
        )
        .into_ret()
        .u32();
        let player_base = base_form(e, player.cast());
        if owner == player_base.addr() {
            typed_call!(
                extra_data::FAMILY,
                0x0041_aed0,
                extra_data::setters::remove_ownership(e, word_as(extra))
            );
        }
    }

    if !extra.is_null() {
        let refr = typed_call!(
            extra_data::FAMILY,
            0x0041_c8d0,
            extra_data::cell_data::reference_pointer(e, word_as(extra))
        )
        .into_ret()
        .ptr::<()>();
        if !refr.is_null() {
            let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, refr));
            let reference_extra = extra_data_list_of(e, refr);
            typed_call!(
                extra_data::FAMILY,
                0x0041_c7f0,
                extra_data::cell_data::set_reference_pointer(
                    e,
                    word_as(reference_extra),
                    word_as(this)
                )
            );
            e.vcall(refr.addr(), 0x48, &args![0x400u32]);
            let list = e
                .call(
                    PROCESS_LISTS_FIND_ACTORS,
                    &args![PROCESS_LISTS, form_id, this],
                )
                .ptr::<()>();
            visit_found_actors(e, list, |e, target| {
                let has_package_target = !target.is_null()
                    && typed_call!(
                        FAMILY,
                        0x0088_1650,
                        actor_core_packages::current_package_target(e, word_as(target))
                    ) != 0;
                if has_package_target {
                    typed_call!(
                        FAMILY,
                        0x0088_1620,
                        actor_core_packages::set_current_target(e, word_as(target), word_as(this))
                    );
                } else {
                    typed_call!(
                        FAMILY,
                        0x0088_1620,
                        actor_core_packages::set_current_target(e, word_as(target), 0u32)
                    );
                }
            });
        }
    }

    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0057_4fa0,
        crate::forms::unplaced_a_005::inventory::ref_add_item(
            e,
            crate::word_as(this),
            crate::word_as(item),
            crate::word_as(extra),
            crate::word_as(arg_3)
        )
    );

    // A non-player actor equips a weapon it was given.
    if e.vcall(this.addr(), ACTOR_SLOT_218, &args![]).bool()
        && player != this
        && !typed_call!(
            interface::FAMILY,
            0x0070_5020,
            interface::interface_cpp::fn_00705020(e)
        )
        .into_ret()
        .bool()
        && (typed_call!(
            interface::FAMILY,
            0x0070_5040,
            interface::interface_cpp::fn_00705040(e)
        )
        .into_ret()
        .u32()
            == 0
            || typed_call!(
                interface::FAMILY,
                0x0070_5040,
                interface::interface_cpp::fn_00705040(e)
            )
            .into_ret()
            .u32()
                == 3)
    {
        let mut entry = Ptr::NULL;
        if form_type(e, item) == 0x28 {
            entry = e.vcall(this.addr(), ACTOR_SLOT_3BC, &args![6u32]).ptr();
        }
        if !entry.is_null() {
            if !e.vcall(this.addr(), ACTOR_SLOT_22C, &args![0u32]).bool()
                && !typed_call!(
                    ai_queries::FAMILY,
                    0x0049_3bb0,
                    ai_queries::queries::byte_at_104(e, word_as(this))
                )
                .into_ret()
                .bool()
            {
                let form = entry_form(e, entry);
                if typed_call!(
                    interface::FAMILY,
                    0x0070_2360,
                    interface::interface_cpp::interface_is_in_menu_mode(e)
                )
                .into_ret()
                .bool()
                    && typed_call!(
                        FAMILY,
                        0x0056_6950,
                        super::movement::force_next_update(e, word_as(this))
                    )
                    .into_ret()
                    .bool()
                {
                    typed_call!(
                        FAMILY,
                        0x0088_c830,
                        super::actor_p2_equip::equip_object(
                            e,
                            this.cast(),
                            form,
                            1,
                            Ptr::NULL,
                            1,
                            0,
                            1
                        )
                    );
                } else {
                    typed_call!(
                        FAMILY,
                        0x0088_c650,
                        super::actor_p2_equip::queue_equip_object(
                            e,
                            this.cast(),
                            form,
                            1,
                            Ptr::NULL,
                            1,
                            0,
                            1
                        )
                    );
                }
            }
            delete_entry(e, entry);
        }
    }

    // Ammunition regeneration.
    let process = e.get(this, Actor::pCurrentProcess);
    if !process.is_null()
        && e.vcall(process.addr(), PROCESS_SLOT_CURRENT_AMMO, &args![])
            .u32()
            == 0
        && e.vcall(process.addr(), PROCESS_SLOT_CURRENT_WEAPON, &args![])
            .u32()
            != 0
        && current_weapon_takes_ammo(e, this, item)
        && (this == player
            || !typed_call!(
                FAMILY,
                0x0093_3840,
                super::mobile_object::in_dialogue_with_player(e, word_as(this))
            )
            .into_ret()
            .bool())
    {
        requip_weapon_if_no_ammo_regen(e, this);
    }

    let combat_controller = e.vcall(this.addr(), ACTOR_SLOT_428, &args![]).ptr::<()>();
    if !combat_controller.is_null() {
        engine_core::typed_call!(
            FAMILY,
            0x0098_19d0,
            super::lifecycle::combatcontroller_invoke_p_combat_state_5(
                e,
                crate::word_as(combat_controller),
                1u8
            ); words combat_controller, 1u8);
    }
}

// Typed from 008929a0
pub fn fn_008929a0(
    e: &mut Engine,
    this: Ptr<Actor>,
    item: Ptr,
    extra: Ptr,
    count: u32,
    arg_4: u32,
    arg_5: u32,
) -> Ptr {
    let player = player(e);
    let worn = !extra.is_null()
        && typed_call!(
            extra_data::FAMILY,
            0x0041_8ab0,
            extra_data::access::worn(e, word_as(extra), word_as(0u32))
        )
        .into_ret()
        .bool();

    if this == player
        && typed_call!(
            FAMILY,
            0x008a_7570,
            super::actor_steps::anim_action(e, word_as(this))
        )
        .into_ret()
        .i32()
            != -1
        && worn
    {
        let text = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x004c_69f0,
            crate::dispatch::forward::inventorychanges_forward_string_object_to_chars(
                e,
                crate::word_as(MESSAGE_SOURCE)
            )
        );
        let duration: f32 = e.global(MESSAGE_DURATION);
        e.call(
            SHOW_MESSAGE,
            &args![text, 0u32, MESSAGE_ICON_PATH, 0u32, duration, 0u32],
        );
        return Ptr::NULL;
    }

    let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this))
        .into_ret()
        .ptr::<()>();
    if !acquire.is_null() {
        let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this))
            .into_ret()
            .ptr::<()>();
        e.vcall(acquire.addr(), 0x17c, &args![item, extra]);
    }
    let animation = e
        .vcall(this.addr(), ACTOR_SLOT_GET_ANIMATION, &args![])
        .ptr::<()>();

    // A worn weapon: adjust the time range of its animation.
    if worn
        && form_type(e, item) == 0x28
        && !animation.is_null()
        && engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0049_1040,
            crate::animation::anim_object::current_sequence_of_group(
                e,
                crate::word_as(animation),
                4u32
            )
        )
        .addr()
            != 0
    {
        let sequence = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0049_1040,
            crate::animation::anim_object::current_sequence_of_group(
                e,
                crate::word_as(animation),
                4u32
            )
        ))
        .ptr::<()>();
        let animation_time = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_3700,
            crate::cell_refs::tes::fn_00453700(e, crate::word_as(animation))
        );
        let scaled_time = e
            .call(SEQUENCE_GET_SCALED_TIME, &args![sequence, animation_time])
            .f32();
        let float_max: f32 = e.global(FLOAT_MAX);
        if scaled_time as f64 != -(float_max as f64) {
            let animation_time = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_3700,
                crate::cell_refs::tes::fn_00453700(e, crate::word_as(animation))
            ) as f64;
            let start = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0050_8100,
                crate::forms::fields::read_f32_at_30(e, crate::word_as(sequence))
            ) as f64;
            let length = engine_core::typed_call!(
                crate::sky::FAMILY,
                0x0063_9aa0,
                crate::sky::precipitation::float_at_48(e, crate::word_as(sequence))
            ) as f64;
            let end = to_float((start + animation_time) + length);
            let transform = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::animation::FAMILY,
                0x0048_f7f0,
                crate::animation::anim_object::sequence_group(e, crate::word_as(sequence))
            ))
            .ptr::<()>();
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x005f_2b60,
                crate::forms::unplaced_a_005::creature_notes_misc::anim_group_play_notes(
                    e,
                    crate::word_as(transform),
                    crate::word_as(this),
                    crate::word_as(scaled_time),
                    crate::word_as(end),
                    crate::word_as(sequence)
                )
            );
        }
    }

    // Straight into a cell, when the game allows it.
    let cell = typed_call!(
        ai_queries::FAMILY,
        0x008d_6f30,
        ai_queries::queries::word_at_40(e, word_as(this))
    )
    .into_ret()
    .ptr::<()>();
    if engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_43c0,
        crate::interface::interface_ranges::fn_007043c0(e)
    ) && !cell.is_null()
    {
        let mut target = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_1110,
            crate::cell_refs::cell_walks::first_marker_reference(e, crate::word_as(cell))
        ))
        .ptr::<()>();
        if target.is_null() {
            target = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_1180,
                crate::cell_refs::cell_walks::new_marker_reference(
                    e,
                    crate::word_as(cell),
                    crate::word_as(this)
                )
            ))
            .ptr();
        }
        if !target.is_null() {
            e.vcall(
                this.addr(),
                ACTOR_SLOT_ADD_ITEM,
                &args![item, extra, count, 0u32, 0u32, target, 0u32, 0u32, 1u32, 0u32],
            );
            return Ptr::NULL;
        }
    }

    // Ownership.
    let mut fix_ownership = true;
    if !extra.is_null()
        && typed_call!(
            extra_data::FAMILY,
            0x0041_8660,
            extra_data::access::ownership(e, word_as(extra))
        )
        .into_ret()
        .u32()
            != 0
        && (typed_call!(
            extra_data::FAMILY,
            0x0041_8660,
            extra_data::access::ownership(e, word_as(extra))
        )
        .into_ret()
        .u32()
            == 0
            || !e.vcall(this.addr(), ACTOR_SLOT_22C, &args![0u32]).bool())
    {
        fix_ownership = false;
    }
    if fix_ownership {
        if !extra.is_null() && e.vcall(this.addr(), ACTOR_SLOT_22C, &args![0u32]).bool() {
            typed_call!(
                extra_data::FAMILY,
                0x0041_aed0,
                extra_data::setters::remove_ownership(e, word_as(extra))
            );
        }
        let cell = typed_call!(
            ai_queries::FAMILY,
            0x008d_6f30,
            ai_queries::queries::word_at_40(e, word_as(this))
        )
        .into_ret()
        .ptr::<()>();
        if !cell.is_null() {
            let cell = typed_call!(
                ai_queries::FAMILY,
                0x008d_6f30,
                ai_queries::queries::word_at_40(e, word_as(this))
            )
            .into_ret()
            .ptr::<()>();
            if engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_6a40,
                crate::cell_refs::components::tes_object_cell_get_owner(e, crate::word_as(cell))
            ) != 0
            {
                let value = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_e8a0,
                    crate::forms::inventory_updates::tes_value_form_get_form_value(
                        e,
                        crate::word_as(item)
                    )
                ) as f64;
                let threshold_pointer = typed_call!(
                    game_update::FAMILY,
                    0x0040_3e20,
                    game_update::readers::setting_float(e, OWNER_VALUE_SETTING)
                )
                .into_ret()
                .u32();
                let threshold = e.mem.f32(threshold_pointer) as f64;
                if threshold >= value || e.vcall(this.addr(), ACTOR_SLOT_22C, &args![0u32]).bool() {
                    let player_base = base_form(e, player.cast());
                    typed_call!(
                        extra_data::FAMILY,
                        0x0041_9700,
                        extra_data::access::set_ownership(e, word_as(extra), word_as(player_base))
                    );
                }
            }
        }
    }

    let result = e
        .vcall(
            this.addr(),
            ACTOR_SLOT_ADD_ITEM,
            &args![item, extra, count, 0u32, 1u32, 0u32, arg_4, arg_5, 1u32, 0u32],
        )
        .ptr::<()>();

    // A weapon given to an NPC gets its ammunition.
    if !result.is_null() && form_type(e, item) == 0x28 && this != player {
        typed_call!(
            FAMILY,
            0x008a_6840,
            actor_packages::set_weapon_out(e, this.cast(), 0u8)
        );
        let ammo = e
            .call(WEAPON_GET_CURRENT_AMMO, &args![item, this])
            .ptr::<()>();
        if !ammo.is_null() {
            let clip_rounds = e
                .call(WEAPON_GET_FORM_CLIP_ROUNDS, &args![item, 0u32])
                .u32();
            let rounds = engine_core::typed_call!(
                FAMILY,
                0x0094_4460,
                super::operations::playercharacter_query_in_order(
                    e,
                    crate::word_as(0u32),
                    crate::word_as(clip_rounds)
                )
            );
            if rounds > 0 {
                let ammo = e
                    .call(WEAPON_GET_CURRENT_AMMO, &args![item, this])
                    .ptr::<()>();
                let result_extra = extra_data_list_of(e, result);
                typed_call!(
                    extra_data::FAMILY,
                    0x0042_eb60,
                    extra_data::more_setters::set_ammo(
                        e,
                        word_as(result_extra),
                        word_as(ammo),
                        word_as(rounds)
                    )
                );
                e.vcall(result.addr(), 0x48, &args![0x800u32]);
            }
        }
    }

    // A non-player actor equips what it was given.
    let mut entry = Ptr::NULL;
    if this != player
        && e.vcall(this.addr(), ACTOR_SLOT_218, &args![]).bool()
        && !e.vcall(this.addr(), ACTOR_SLOT_22C, &args![0u32]).bool()
    {
        let item_type = form_type(e, item);
        if item_type == 0x18 {
            e.vcall(this.addr(), ACTOR_SLOT_3C4, &args![]);
        } else if item_type == 0x28
            && !typed_call!(
                ai_queries::FAMILY,
                0x0049_3bb0,
                ai_queries::queries::byte_at_104(e, word_as(this))
            )
            .into_ret()
            .bool()
        {
            entry = e.vcall(this.addr(), ACTOR_SLOT_3BC, &args![6u32]).ptr();
        }
    }
    if !entry.is_null() {
        let first = first_extra_data_list(e, entry);
        let form = entry_form(e, entry);
        engine_core::typed_call!(
            FAMILY,
            0x0088_c650,
            super::actor_p2_equip::queue_equip_object(
                e,
                crate::word_as(this),
                crate::word_as(form),
                crate::word_as(1u32),
                crate::word_as(first),
                1u8,
                0u8,
                1u8
            )
        );
        delete_entry(e, entry);
    }

    if !result.is_null() {
        let world = e.vcall(result.addr(), 0x1d0, &args![]).u32();
        typed_call!(
            crate::havok::FAMILY,
            0x00c6_bd00,
            crate::havok::shape_resources::bhk_ni_collision_object_reset_sim(e, Ptr::new(world), 1)
        );
        if !e.vcall(this.addr(), ACTOR_SLOT_22C, &args![0u32]).bool() {
            let result_base = base_form(e, result);
            typed_call!(
                FAMILY,
                0x008a_ded0,
                actor_melee::play_pickup_sound(e, this.cast(), result_base, 0u8, 0u8)
            );
        }
    }
    result
}

// Typed from 00892e90
pub fn fn_00892e90(
    e: &mut Engine,
    this: Ptr<Actor>,
    item: Ptr,
    _unused_2: u32,
    target: Ptr,
    count: u32,
    filter: u32,
) -> bool {
    let player = player(e);
    let extra = extra_data_list_of(e, this.cast());
    let changes = typed_call!(
        extra_data::FAMILY,
        0x0041_8520,
        extra_data::access::container_changes(e, word_as(extra))
    )
    .into_ret()
    .ptr::<()>();
    let mut remaining = count;
    if remaining == 0 {
        remaining = 1;
    }
    if !changes.is_null() {
        while remaining != 0 {
            let entry = e
                .call(GET_INVENTORY_ITEM, &args![changes, item, filter])
                .ptr::<()>();
            if !entry.is_null() {
                let first = first_extra_data_list(e, entry);
                if !first.is_null() {
                    let refr = typed_call!(
                        extra_data::FAMILY,
                        0x0041_c8d0,
                        extra_data::cell_data::reference_pointer(e, word_as(first))
                    )
                    .into_ret()
                    .ptr::<()>();
                    if !refr.is_null() {
                        let refr_extra = extra_data_list_of(e, refr);
                        typed_call!(
                            extra_data::FAMILY,
                            0x0041_c7f0,
                            extra_data::cell_data::set_reference_pointer(
                                e,
                                word_as(refr_extra),
                                word_as(target)
                            )
                        );
                        e.vcall(refr.addr(), 0x48, &args![0x400u32]);
                    }
                }
                e.vcall(
                    this.addr(),
                    ACTOR_SLOT_ADD_ITEM,
                    &args![item, first, remaining, 0u32, 0u32, target, 0u32, 0u32, 1u32, 0u32],
                );
                remaining -= 1;
            } else {
                remaining = 0;
            }
            delete_entry(e, entry);
        }
        if typed_call!(
            extra_data::FAMILY,
            0x0042_cde0,
            extra_data::classes::list_at_is_empty(e, word_as(changes))
        )
        .into_ret()
        .bool()
        {
            let extra = extra_data_list_of(e, this.cast());
            typed_call!(
                extra_data::FAMILY,
                0x0041_aeb0,
                extra_data::setters::remove_container_changes(e, word_as(extra))
            );
        }
    }

    if this == player {
        typed_call!(
            interface::FAMILY,
            0x0070_4af0,
            interface::interface_cpp::fn_00704af0(e)
        );
    } else {
        let entry = e
            .vcall(this.addr(), ACTOR_SLOT_3BC, &args![6u32])
            .ptr::<()>();
        if !entry.is_null()
            && !engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004b_ddd0,
                crate::forms::record_streams::item_change_get_worn(
                    e,
                    crate::word_as(entry),
                    crate::word_as(0u32)
                )
            )
        {
            let first = first_extra_data_list(e, entry);
            let form = entry_form(e, entry);
            engine_core::typed_call!(
                FAMILY,
                0x0088_c650,
                super::actor_p2_equip::queue_equip_object(
                    e,
                    crate::word_as(this),
                    crate::word_as(form),
                    crate::word_as(1u32),
                    crate::word_as(first),
                    1u8,
                    0u8,
                    1u8
                )
            );
            delete_entry(e, entry);
        }
    }

    if this != player {
        let target_base = base_form(e, target);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0060_0900,
            crate::forms::fields::tes_idle_manager_set_used_item(e, crate::word_as(target_base))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0060_0940,
            crate::forms::fields::tes_idle_manager_set_used_item_activate(e, 1u8)
        );
        let eye_level =
            typed_call!(FAMILY, 0x008b_e940, actor_p6b::eye_level(e, this.cast())) as f64;
        let actor_position = e.vcall(this.addr(), ACTOR_SLOT_POSITION, &args![]).u32();
        let actor_top = to_float(e.mem.f32(actor_position + 8) as f64 + eye_level);
        let target_position = e.vcall(target.addr(), ACTOR_SLOT_POSITION, &args![]).u32();
        let target_z = e.mem.f32(target_position + 8);
        let target_is_above =
            e.vcall(target.addr(), ACTOR_SLOT_218, &args![]).bool() || actor_top < target_z;
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0060_0920,
            crate::forms::fields::tes_idle_manager_set_used_item_level(
                e,
                u32::from(target_is_above)
            )
        );
        let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this))
            .into_ret()
            .ptr::<()>();
        e.vcall(
            acquire.addr(),
            0x44,
            &args![this, 0u32, 2u32, 1u32, 0u32, 1u32],
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0060_0900,
            crate::forms::fields::tes_idle_manager_set_used_item(e, 0u32)
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0060_0940,
            crate::forms::fields::tes_idle_manager_set_used_item_activate(e, 0u8)
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0060_0920,
            crate::forms::fields::tes_idle_manager_set_used_item_level(e, 0xffff_ffffu32)
        );
    }
    false
}

/// `Actor` virtual slot `0x234`.
const ACTOR_SLOT_234: u32 = 0x234;
/// `Actor` virtual slot `0x214`.
const ACTOR_SLOT_214: u32 = 0x214;
/// Process virtual slot `0x214`, as the actor slot above.
const PROCESS_SLOT_214: u32 = 0x214;
/// `90.0` (`double`).
const NINETY: u32 = 0x0106_6808;
/// Process virtual slot `0x30c` (a bool).
const PROCESS_SLOT_30C: u32 = 0x30c;
/// Process virtual slot `0x22c` without arguments (the process's current
/// package in `Actor::InitPackageLocations`).
const PROCESS_SLOT_22C: u32 = 0x22c;
/// Process virtual slot `0x1e0` (returns a `float`).
const PROCESS_SLOT_1E0: u32 = 0x1e0;

// Typed from 00893190
pub fn actor_should_talk_to(e: &mut Engine, this: Ptr<Actor>, other: Ptr) -> bool {
    let process_object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this))
        .into_ret()
        .ptr::<()>();
    if process_object.is_null() {
        return false;
    }

    let blocked = e.vcall(this.addr(), 0x234, &args![]).bool()
        || engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_9670,
            crate::cell_refs::methods::tesobjectrefr_get_offset_3(e, crate::word_as(this))
        )
        || engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_7bd0,
            crate::cell_refs::methods::extradataobjects_test_reference_kind(
                e,
                crate::word_as(this)
            )
        );
    if !blocked {
        let process_object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this))
            .into_ret()
            .ptr::<()>();
        if e.vcall(process_object.addr(), PROCESS_SLOT_30C, &args![])
            .bool()
        {
            return false;
        }
    }

    let cell = typed_call!(
        ai_queries::FAMILY,
        0x008d_6f30,
        ai_queries::queries::word_at_40(e, word_as(this))
    )
    .into_ret()
    .ptr::<()>();
    if !cell.is_null() {
        let cell = typed_call!(
            ai_queries::FAMILY,
            0x008d_6f30,
            ai_queries::queries::word_at_40(e, word_as(this))
        )
        .into_ret()
        .ptr::<()>();
        if typed_call!(
            game_update::FAMILY,
            0x0042_5fd0,
            game_update::frame::cell_is_interior(e, word_as(cell))
        )
        .into_ret()
        .bool()
        {
            let this_position = e.vcall(this.addr(), ACTOR_SLOT_POSITION, &args![]).u32();
            let other_position = e.vcall(other.addr(), ACTOR_SLOT_POSITION, &args![]).u32();
            let height_difference = to_float(
                e.mem.f32(this_position + 8) as f64 - e.mem.f32(other_position + 8) as f64,
            );
            let distance = typed_call!(
                pathing::FAMILY,
                0x0040_8840,
                pathing::point::abs(e, height_difference)
            )
            .into_ret()
            .f32() as f64;
            let limit: f64 = e.global(NINETY);
            if distance > limit {
                return false;
            }
        }
    }

    let process_object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this))
        .into_ret()
        .ptr::<()>();
    let flag = e
        .vcall(process_object.addr(), PROCESS_SLOT_22C, &args![])
        .u32();
    if flag != 0
        && typed_call!(
            FAMILY,
            0x008a_78f0,
            actor_ammo::should_skip_fall_out_behavior(e, this.cast(), 1u32)
        )
    {
        return false;
    }

    let state = e.vcall(this.addr(), ACTOR_SLOT_214, &args![]).u32();
    if state != 4 && e.vcall(this.addr(), ACTOR_SLOT_214, &args![]).u32() != 0 {
        return false;
    }

    let package = typed_call!(
        ai_queries::FAMILY,
        0x0093_44a0,
        ai_queries::queries::current_package(e, word_as(this))
    )
    .into_ret()
    .ptr::<()>();
    if !package.is_null() {
        let package = typed_call!(
            ai_queries::FAMILY,
            0x0093_44a0,
            ai_queries::queries::current_package(e, word_as(this))
        )
        .into_ret()
        .ptr::<()>();
        if typed_call!(
            forms::FAMILY,
            0x0067_8610,
            forms::package::is_interrupt_package(e, word_as(package))
        )
        .into_ret()
        .bool()
        {
            return false;
        }
    }

    let process_object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this))
        .into_ret()
        .ptr::<()>();
    let value = e
        .vcall(process_object.addr(), PROCESS_SLOT_1E0, &args![])
        .f32() as f64;
    let zero: f64 = e.global(ZERO_DOUBLE);
    value <= zero
}

/// `Actor` virtual slot `0x2a8` (takes a coordinate pointer).
const ACTOR_SLOT_2A8: u32 = 0x2a8;
/// Process virtual slots used by `Actor::InitPackageLocations`.
const PROCESS_SLOT_28: u32 = 0x28;
const PROCESS_SLOT_14: u32 = 0x14;
const PROCESS_SLOT_24: u32 = 0x24;
/// Accessor on the global at `0x011dea0c`: `*(u8 *)(this + 4)`.
const GLOBAL_11DEA0C: u32 = 0x011d_ea0c;
/// `TESPackage` virtual slot `0x13c` (4 words: the actor, 0, a `float`, 0).
const PACKAGE_SLOT_13C: u32 = 0x13c;
/// `TESObjectREFR::MoveRefToNewSpace` (cdecl: reference, cell, world).
const MOVE_REF_TO_NEW_SPACE: u32 = 0x0057_3800;
/// `-1.0` (`float`).
const MINUS_ONE: u32 = 0x0101_2054;

// Typed from 00893340
pub fn actor_init_package_locations(e: &mut Engine, this: Ptr<Actor>, use_remembered: u8) {
    if typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, this)) {
        return;
    }
    if use_remembered == 0 {
        let process = e.get(this, Actor::pCurrentProcess);
        e.vcall(process.addr(), PROCESS_SLOT_28, &args![]);
        if engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_53d0,
            crate::cell_refs::refr_animation::get_ref_persists(e, crate::word_as(this))
        ) {
            let process = e.get(this, Actor::pCurrentProcess);
            e.vcall(process.addr(), PROCESS_SLOT_14, &args![this, 0u32]);
        }
        let process = e.get(this, Actor::pCurrentProcess);
        e.vcall(process.addr(), PROCESS_SLOT_24, &args![this, 0u32]);
    }
    let process = e.get(this, Actor::pCurrentProcess);
    let mut package = e.vcall(process.addr(), PROCESS_SLOT_22C, &args![]).u32();
    if !typed_call!(
        dispatch::FAMILY,
        0x004f_1540,
        dispatch::refs::extra_kind(e, word_as(e.global::<u32>(GLOBAL_11DEA0C)))
    )
    .into_ret()
    .bool()
        && e.get(this, Actor::pInitialPackage) == 0
    {
        e.set(this, Actor::pInitialPackage, package);
    }
    if use_remembered != 0 {
        package = e.get(this, Actor::pInitialPackage);
    }
    let package = Ptr::<()>::new(package);
    if !package.is_null()
        && typed_call!(
            ai_queries::FAMILY,
            0x0041_ca90,
            ai_queries::queries::package_type(e, word_as(package))
        )
        .into_ret()
        .i32()
            > 2
    {
        let minus_one: f32 = e.global(MINUS_ONE);
        if !e
            .vcall(
                package.addr(),
                PACKAGE_SLOT_13C,
                &args![this, 0u32, minus_one, 0u32],
            )
            .bool()
        {
            let cell = typed_call!(
                forms::FAMILY,
                0x0067_5c20,
                forms::package_place::location_cell(e, word_as(package), word_as(this))
            )
            .into_ret()
            .u32();
            let world = typed_call!(
                forms::FAMILY,
                0x0067_5a50,
                forms::package_place::location_world(e, word_as(package), word_as(this))
            )
            .into_ret()
            .u32();
            let float_max: f32 = e.global(LARGE_FLOAT);
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_5770,
                crate::cell_refs::methods::x_angle(
                    e,
                    crate::word_as(this),
                    crate::word_as(float_max)
                )
            );
            let location = typed_call!(
                ai_queries::FAMILY,
                0x0055_b980,
                ai_queries::queries::word_at_2c(e, word_as(package))
            )
            .into_ret()
            .ptr::<()>();
            let location_is_current = !location.is_null() && {
                let location = typed_call!(
                    ai_queries::FAMILY,
                    0x0055_b980,
                    ai_queries::queries::word_at_2c(e, word_as(package))
                )
                .into_ret()
                .ptr::<()>();
                engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0067_8ca0,
                    crate::forms::records::package_location_get_loc_type(
                        e,
                        crate::word_as(location)
                    )
                ))
                .u32()
                    == 1
            };
            if !location_is_current
                && typed_call!(
                    ai_queries::FAMILY,
                    0x0041_ca90,
                    ai_queries::queries::package_type(e, word_as(package))
                )
                .into_ret()
                .u32()
                    != 0xd
            {
                e.with_stack(0x0c, |e, coordinate| {
                    let found = typed_call!(
                        forms::FAMILY,
                        0x0067_5de0,
                        forms::package_place::location_coord(
                            e,
                            word_as(package),
                            word_as(coordinate),
                            word_as(this)
                        )
                    )
                    .into_ret()
                    .u32();
                    e.vcall(this.addr(), ACTOR_SLOT_2A8, &args![found]);
                });
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_3800,
                    crate::cell_refs::object_refr_p4::tes_object_refr_move_ref_to_new_space(
                        e,
                        crate::word_as(this),
                        crate::word_as(cell),
                        crate::word_as(world)
                    )
                );
            }
        }
    }
    typed_call!(
        FAMILY,
        0x008a_6a40,
        actor_packages::unlock_lock_doors_procedure(e, this.cast())
    );
}
/// `FLT_MAX` (`float`), as the second copy at `0x01016970`.
const LARGE_FLOAT: u32 = 0x0101_6970;

/// `GameSetting`-style global object whose value byte makes non-player
/// actors refuse to queue attacks (`Actor::QueueAttack`).
const NO_AI_ATTACKS_SETTING: u32 = 0x011d_f6c4;
/// `Animation::BlendOut` (slot, flag).
/// Process virtual slots used by `Actor::QueueAttack`.
const PROCESS_SLOT_27C: u32 = 0x27c;
const PROCESS_SLOT_368: u32 = 0x368;
const PROCESS_SLOT_3F8: u32 = 0x3f8;
const PROCESS_SLOT_6DC: u32 = 0x6dc;
/// `004dff00` (cdecl, one `float`): a chance roll, true when it succeeds.
/// Form test used to choose between name sources (`00474cb0`).
const FORM_HAS_EDITOR_NAME: u32 = 0x0047_4cb0;
/// Reference name accessor (`0055d520`).
const REFR_GET_NAME: u32 = 0x0055_d520;
/// Debug message printer (cdecl, format and arguments).
const DEBUG_PRINT: u32 = 0x005b_5e40;
/// Table of animation group descriptions, `0x24` bytes each, the first word
/// being the group's name.
const ANIM_GROUP_TABLE: u32 = 0x0119_77d8;
/// `"ANIM_GROUP_NONE"`.
const ANIM_GROUP_NONE_NAME: u32 = 0x0108_4a74;
/// `"hand-to-hand"`.
const HAND_TO_HAND_NAME: u32 = 0x0108_4a64;
/// `"COMBAT: '%s' is queuing an attack with weapon '%s' with attack '%s' that
/// has non-attack group '%s'..."`.
const QUEUE_NON_ATTACK_FORMAT: u32 = 0x0108_4a00;

/// Name of animation group `group` in the table, or `"ANIM_GROUP_NONE"` for
/// `0xff`.
fn anim_group_name(e: &Engine, group: u32) -> u32 {
    if group == 0xff {
        ANIM_GROUP_NONE_NAME
    } else {
        e.mem
            .u32(ANIM_GROUP_TABLE.wrapping_add(group.wrapping_mul(0x24)))
    }
}

// Typed from 008935f0
pub fn actor_queue_attack(e: &mut Engine, this: Ptr<Actor>, anim_group: u32) -> bool {
    let player = player(e);
    if this != player {
        let setting = typed_call!(
            game_update::FAMILY,
            0x0040_8d60,
            game_update::readers::setting_byte(e, NO_AI_ATTACKS_SETTING)
        )
        .into_ret()
        .u32();
        if e.mem.u8(setting) != 0 {
            return false;
        }
    }

    let process = e.get(this, Actor::pCurrentProcess);
    let weapon_item = e
        .vcall(process.addr(), PROCESS_SLOT_CURRENT_WEAPON, &args![])
        .ptr::<()>();
    let weapon_form = if weapon_item.is_null() {
        Ptr::NULL
    } else {
        let weapon_item = e
            .vcall(process.addr(), PROCESS_SLOT_CURRENT_WEAPON, &args![])
            .ptr::<()>();
        entry_form(e, weapon_item)
    };
    let ammo_item = e
        .vcall(process.addr(), PROCESS_SLOT_CURRENT_AMMO, &args![])
        .ptr::<()>();
    if !weapon_form.is_null() {
        // (the byte is read and not used)
        typed_call!(
            game_update::FAMILY,
            0x0052_4b60,
            game_update::readers::ammo_per_shot(e, word_as(weapon_form))
        );
    }
    let weapon_uses_ammo = !weapon_form.is_null()
        && !e
            .call(WEAPON_GET_CURRENT_AMMO, &args![weapon_form, this])
            .ptr::<()>()
            .is_null();
    if weapon_uses_ammo {
        if ammo_item.is_null() {
            return false;
        }
        if typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, ammo_item)) == 0 {
            return false;
        }
    }

    if typed_call!(
        FAMILY,
        0x008a_7570,
        super::actor_steps::anim_action(e, word_as(this))
    )
    .into_ret()
    .i32()
        == 9
        || typed_call!(
            FAMILY,
            0x008a_7570,
            super::actor_steps::anim_action(e, word_as(this))
        )
        .into_ret()
        .i32()
            == 0x11
    {
        return false;
    }
    if !typed_call!(FAMILY, 0x008a_16d0, actor_is_weapon_drawn(e, this))
        .into_ret()
        .bool()
    {
        return false;
    }
    let process = e.get(this, Actor::pCurrentProcess);
    if !e.vcall(process.addr(), PROCESS_SLOT_3F8, &args![]).bool() {
        return false;
    }

    let animation = e
        .vcall(this.addr(), ACTOR_SLOT_GET_ANIMATION, &args![])
        .ptr::<()>();
    if animation.is_null() {
        return false;
    }
    if engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0049_1040,
        crate::animation::anim_object::current_sequence_of_group(
            e,
            crate::word_as(animation),
            4u32
        )
    )
    .addr()
        != 0
    {
        let sequence = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0049_1040,
            crate::animation::anim_object::current_sequence_of_group(
                e,
                crate::word_as(animation),
                4u32
            )
        ))
        .ptr::<()>();
        let transform = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0048_f7f0,
            crate::animation::anim_object::sequence_group(e, crate::word_as(sequence))
        ))
        .ptr::<()>();
        let group_moves = typed_call!(
            animation::FAMILY,
            0x005f_23a0,
            animation::anim_group::movement(e, transform)
        )
        .into_ret()
        .u32()
            == 1;
        let actor_moves = typed_call!(
            game_update::FAMILY,
            0x0049_97b0,
            game_update::readers::is_walking(e, word_as(this))
        )
        .into_ret()
        .u8()
            != 0;
        if group_moves != actor_moves {
            engine_core::typed_call!(
                crate::animation::FAMILY,
                0x0049_94f0,
                crate::animation::clear::blend_out(
                    e,
                    crate::word_as(animation),
                    crate::word_as(4u32),
                    0u8
                )
            );
            return false;
        }
    }

    // The object the process is acquiring with decides whether the attack may
    // go ahead (type 8 and 0x10 packages stop it).
    let mut package_allows = true;
    let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this))
        .into_ret()
        .ptr::<()>();
    let package = e
        .vcall(acquire.addr(), PROCESS_SLOT_27C, &args![])
        .ptr::<()>();
    if !package.is_null() {
        package_allows = typed_call!(
            ai_queries::FAMILY,
            0x0041_ca90,
            ai_queries::queries::package_type(e, word_as(package))
        )
        .into_ret()
        .i32()
            != 8
            && typed_call!(
                ai_queries::FAMILY,
                0x0041_ca90,
                ai_queries::queries::package_type(e, word_as(package))
            )
            .into_ret()
            .i32()
                != 0x10;
    }

    if package_allows
        && !weapon_form.is_null()
        && !e
            .call(WEAPON_GET_CURRENT_AMMO, &args![weapon_form, this])
            .ptr::<()>()
            .is_null()
    {
        let process = e.get(this, Actor::pCurrentProcess);
        let condition = e
            .vcall(process.addr(), PROCESS_SLOT_368, &args![this])
            .u32();
        if package_allows && !e.vcall(process.addr(), PROCESS_SLOT_6DC, &args![]).bool() {
            let jam_multiplier = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0064_77b0,
                crate::forms::impact_records::combat_formulas_get_weapon_condition_jam_mult(
                    e,
                    crate::word_as(condition)
                )
            ))
            .f32() as f64;
            let zero: f64 = e.global(ZERO_DOUBLE);
            if jam_multiplier > zero {
                let jam_multiplier = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0064_77b0,
                    crate::forms::impact_records::combat_formulas_get_weapon_condition_jam_mult(
                        e,
                        crate::word_as(condition)
                    )
                ))
                .f32();
                if engine_core::typed_call!(
                    crate::scene::FAMILY,
                    0x004d_ff00,
                    crate::scene::unplaced_a_004::random_chance(e, crate::word_as(jam_multiplier))
                ) {
                    let jam_group = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0051_e2a0,
                        crate::forms::fallout_shared::weapon_byte_plus_b1(
                            e,
                            crate::word_as(weapon_form),
                            0u8
                        )
                    ))
                    .u32()
                    .wrapping_add(0x17);
                    let group = typed_call!(
                        FAMILY,
                        0x0089_7910,
                        actor_get_anim_group(e, this, jam_group, 0, 0, Ptr::NULL)
                    )
                    .into_ret()
                    .u16();
                    if typed_call!(
                        animation::FAMILY,
                        0x005f_2440,
                        animation::anim_group::type_of(e, word_as(u32::from(group)))
                    )
                    .into_ret()
                    .u32()
                        == jam_group
                    {
                        e.set(this, Actor::eQueuedattack, jam_group);
                    }
                    return false;
                }
            }
        }
    }

    let group = typed_call!(
        FAMILY,
        0x0089_7910,
        actor_get_anim_group(e, this, anim_group, 0, 0, Ptr::NULL)
    )
    .into_ret()
    .u16();
    if this == player {
        typed_call!(FAMILY, 0x0089_3a40, actor_start_attack(e, this, anim_group))
            .into_ret()
            .bool();
        return true;
    }
    if typed_call!(
        animation::FAMILY,
        0x005f_2540,
        animation::anim_group::is_attack(e, word_as(u32::from(group)))
    )
    .into_ret()
    .bool()
    {
        e.set(this, Actor::eQueuedattack, anim_group);
        return true;
    }

    // Not an attack action: report it.
    report_group_mismatch(
        e,
        this,
        weapon_form,
        group,
        anim_group,
        QUEUE_NON_ATTACK_FORMAT,
    );
    false
}

/// `Actor` virtual slot `0x4b0` (group id, flag).
const ACTOR_SLOT_4B0: u32 = 0x4b0;
/// `009818e0`: combat controller call taking the blocked flag.
/// Animation call (slot): the slot's blend state (`0x0070f490`).
const ANIMATION_SLOT_STATE: u32 = 0x0070_f490;
/// Game setting object whose `float` is the default blend time.
const BLEND_SETTING: u32 = 0x011c_56fc;
/// `30.0` (`double`).
const THIRTY: u32 = 0x0101_db88;
/// Process virtual slot `0x614` (a flag word).
const PROCESS_SLOT_614: u32 = 0x614;

/// Tells the combat controller (`Actor` slot `0x428`), when there is one,
/// whether the actor is blocking: `use_blocked_state` passes
/// `Actor::GetBlocked`, otherwise the `+0xf0` byte.
fn notify_combat_controller(e: &mut Engine, this: Ptr<Actor>, use_blocked_state: bool) {
    if e.vcall(this.addr(), ACTOR_SLOT_428, &args![]).u32() == 0 {
        return;
    }
    let flag = if use_blocked_state {
        u32::from(
            typed_call!(
                FAMILY,
                0x0089_4d60,
                super::actor_steps::is_blocking(e, word_as(this))
            )
            .into_ret()
            .bool(),
        )
    } else {
        u32::from(e.mem.u8(this.addr() + 0xf0))
    };
    let controller = typed_call!(FAMILY, 0x008a_0330, fn_008a0330(e, this))
        .into_ret()
        .ptr::<()>();
    engine_core::typed_call!(
        FAMILY,
        0x0098_18e0,
        super::lifecycle::combatcontroller_invoke_p_combat_state_4(
            e,
            crate::word_as(controller),
            crate::word_as(flag)
        ); words controller, flag);
}

/// Plays `group` in `animation` (`Animation::PlayGroup` with blend -1/-1),
/// sets the action from the sequence of `slot` and tells the actor
/// (`Actor` slot `0x4b0`).
fn play_group_and_set_action(
    e: &mut Engine,
    this: Ptr<Actor>,
    animation: Ptr,
    group: u32,
    slot: u32,
    action: u32,
) {
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0049_4740,
        crate::animation::anim_object::play_group(
            e,
            crate::word_as(animation),
            crate::word_as(group),
            crate::word_as(1u32),
            crate::word_as(0xffff_ffffu32),
            crate::word_as(0xffff_ffffu32)
        )
    );
    let sequence = engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0049_1040,
        crate::animation::anim_object::current_sequence_of_group(
            e,
            crate::word_as(animation),
            crate::word_as(slot)
        )
    )
    .addr();
    engine_core::typed_call!(
        FAMILY,
        0x008a_73e0,
        super::actor_packages::set_anim_action(
            e,
            crate::word_as(this),
            crate::word_as(action),
            crate::word_as(sequence)
        )
    );
    e.vcall(this.addr(), ACTOR_SLOT_4B0, &args![group, 1u32]);
}

// Typed from 00894940
pub fn fn_00894940(e: &mut Engine, this: Ptr<Actor>) {
    let animation = e
        .vcall(this.addr(), ACTOR_SLOT_GET_ANIMATION, &args![])
        .ptr::<()>();
    let block_sequence = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0049_1040,
        crate::animation::anim_object::current_sequence_of_group(
            e,
            crate::word_as(animation),
            2u32
        )
    ))
    .ptr::<()>();
    if !block_sequence.is_null()
        && typed_call!(
            FAMILY,
            0x0080_41a0,
            super::actor_frame::generic_location(e, block_sequence)
        )
        .into_ret()
        .u32()
            != 1
    {
        notify_combat_controller(e, this, true);
        return;
    }

    let mut should_block = e.mem.u8(this.addr() + 0xf0) != 0;
    let action = typed_call!(
        FAMILY,
        0x008a_7570,
        super::actor_steps::anim_action(e, word_as(this))
    )
    .into_ret()
    .i32();
    if action == -1 {
        should_block = true;
    } else if action == 4 {
        let attack_group = typed_call!(
            extra_data::FAMILY,
            0x0043_01b0,
            extra_data::objects::sequence_word(e, word_as(animation), word_as(4u32))
        )
        .into_ret()
        .u16();
        if typed_call!(
            animation::FAMILY,
            0x005f_2540,
            animation::anim_group::is_attack(e, word_as(u32::from(attack_group)))
        )
        .into_ret()
        .bool()
        {
            let attack_group = typed_call!(
                extra_data::FAMILY,
                0x0043_01b0,
                extra_data::objects::sequence_word(e, word_as(animation), word_as(4u32))
            )
            .into_ret()
            .u16();
            if typed_call!(
                animation::FAMILY,
                0x005f_2670,
                animation::anim_group::category_6(e, word_as(u32::from(attack_group)))
            )
            .into_ret()
            .bool()
                || engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x0070_f490,
                    crate::interface::interface_manager::fn_0070f490(
                        e,
                        crate::word_as(animation),
                        crate::word_as(4u32)
                    )
                ))
                .i32()
                    < 3
            {
                should_block = false;
            }
        } else {
            let group = typed_call!(
                extra_data::FAMILY,
                0x0043_01b0,
                extra_data::objects::sequence_word(e, word_as(animation), word_as(2u32))
            )
            .into_ret()
            .u16();
            if typed_call!(
                animation::FAMILY,
                0x005f_2670,
                animation::anim_group::category_6(e, word_as(u32::from(group)))
            )
            .into_ret()
            .bool()
            {
                should_block = false;
            }
        }
    }

    let mut block_group_playing = false;
    if !block_sequence.is_null() {
        let transform = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0048_f7f0,
            crate::animation::anim_object::sequence_group(e, crate::word_as(block_sequence))
        ))
        .ptr::<()>();
        block_group_playing = typed_call!(
            animation::FAMILY,
            0x005f_2420,
            animation::anim_group::kind(e, transform)
        )
        .into_ret()
        .u32()
            == 0xaa;
    }

    if !block_group_playing {
        if e.mem.u8(this.addr() + 0xf0) != 0 && should_block {
            let process = e.get(this, Actor::pCurrentProcess);
            let weapon = e
                .vcall(process.addr(), PROCESS_SLOT_CURRENT_WEAPON, &args![])
                .ptr::<()>();
            let weapon_allows_block = weapon.is_null() || {
                let weapon = e
                    .vcall(process.addr(), PROCESS_SLOT_CURRENT_WEAPON, &args![])
                    .ptr::<()>();
                let weapon_form = entry_form(e, weapon);
                typed_call!(
                    game_update::FAMILY,
                    0x0064_50c0,
                    game_update::readers::is_melee(e, word_as(weapon_form))
                )
                .into_ret()
                .bool()
            };
            if weapon_allows_block {
                let action = typed_call!(
                    FAMILY,
                    0x008a_7570,
                    super::actor_steps::anim_action(e, word_as(this))
                )
                .into_ret()
                .i32();
                if action != -1 && action != 4 {
                    should_block = false;
                }
            }
        }
        if e.mem.u8(this.addr() + 0xf0) != 0 && should_block {
            let group = typed_call!(
                FAMILY,
                0x0089_7910,
                actor_get_anim_group(e, this, 0xaa, 0, 0, Ptr::NULL)
            )
            .into_ret()
            .u16();
            let playing = typed_call!(
                extra_data::FAMILY,
                0x0043_01b0,
                extra_data::objects::sequence_word(e, word_as(animation), word_as(2u32))
            )
            .into_ret()
            .u16();
            if playing == group {
                let sequence = engine_core::typed_call!(
                    crate::animation::FAMILY,
                    0x0049_1040,
                    crate::animation::anim_object::current_sequence_of_group(
                        e,
                        crate::word_as(animation),
                        2u32
                    )
                )
                .addr();
                engine_core::typed_call!(
                    FAMILY,
                    0x008a_73e0,
                    super::actor_packages::set_anim_action(
                        e,
                        crate::word_as(this),
                        crate::word_as(7u32),
                        crate::word_as(sequence)
                    )
                );
            } else {
                play_group_and_set_action(e, this, animation, u32::from(group), 2, 7);
            }
            notify_combat_controller(e, this, false);
        }
        return;
    }

    // The block group is playing: stop it unless the actor still blocks.
    if e.mem.u8(this.addr() + 0xf0) != 0 {
        return;
    }
    let setting_pointer = typed_call!(
        game_update::FAMILY,
        0x0040_3e20,
        game_update::readers::setting_float(e, BLEND_SETTING)
    )
    .into_ret()
    .u32();
    let mut blend_time = e.mem.f32(setting_pointer);
    let mut transform_byte = 0u8;
    if !block_sequence.is_null() {
        let transform = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0048_f7f0,
            crate::animation::anim_object::sequence_group(e, crate::word_as(block_sequence))
        ))
        .ptr::<()>();
        transform_byte = engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0049_54e0,
            crate::animation::anim_object::max_blend_byte_a(e, crate::word_as(transform))
        );
    }
    if transform_byte != 0 {
        let thirty: f64 = e.global(THIRTY);
        blend_time = (x87_step(i32::from(transform_byte) as f64) / thirty).single();
    }
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0049_6080,
        crate::animation::anim_object::clear_group(
            e,
            crate::word_as(animation),
            crate::word_as(2u32),
            crate::word_as(blend_time)
        )
    );
    if this == player(e) {
        let the_player = player(e);
        let player_animation = typed_call!(
            game_update::FAMILY,
            0x0095_0a60,
            game_update::player_steps::animation(e, word_as(the_player), word_as(1u32))
        )
        .into_ret()
        .ptr::<()>();
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0049_6080,
            crate::animation::anim_object::clear_group(
                e,
                crate::word_as(player_animation),
                crate::word_as(2u32),
                crate::word_as(blend_time)
            )
        );
    }
    engine_core::typed_call!(
        FAMILY,
        0x008a_73e0,
        super::actor_packages::set_anim_action(
            e,
            crate::word_as(this),
            crate::word_as(0xffff_ffffu32),
            0u32
        )
    );
    notify_combat_controller(e, this, false);
}

// Typed from 00894d90
pub fn fn_00894d90(e: &mut Engine, this: Ptr<Actor>, _unused_1: u32) {
    if typed_call!(
        FAMILY,
        0x008a_7570,
        super::actor_steps::anim_action(e, word_as(this))
    )
    .into_ret()
    .i32()
        == 10
    {
        return;
    }
    let animation = typed_call!(
        FAMILY,
        0x008b_70d0,
        super::actor_frame::actor_animation(e, word_as(this))
    )
    .into_ret()
    .ptr::<()>();
    let process = e.get(this, Actor::pCurrentProcess);
    if animation.is_null()
        || process.is_null()
        || e.vcall(this.addr(), ACTOR_SLOT_214, &args![]).u32() != 0
    {
        return;
    }
    let mut target_type = 0xabu32;
    let group = typed_call!(
        FAMILY,
        0x0089_7910,
        actor_get_anim_group(e, this, target_type, 0, 0, Ptr::NULL)
    )
    .into_ret()
    .u16();
    if typed_call!(
        animation::FAMILY,
        0x005f_2440,
        animation::anim_group::type_of(e, word_as(u32::from(group)))
    )
    .into_ret()
    .u32()
        != target_type
        && typed_call!(
            animation::FAMILY,
            0x005f_2440,
            animation::anim_group::type_of(e, word_as(u32::from(group)))
        )
        .into_ret()
        .u32()
            == 0xab
    {
        target_type = 0xab;
    }
    if typed_call!(
        animation::FAMILY,
        0x005f_2440,
        animation::anim_group::type_of(e, word_as(u32::from(group)))
    )
    .into_ret()
    .u32()
        == target_type
    {
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0049_4740,
            crate::animation::anim_object::play_group(
                e,
                crate::word_as(animation),
                crate::word_as(u32::from(group)),
                crate::word_as(1u32),
                crate::word_as(0xffff_ffffu32),
                crate::word_as(0xffff_ffffu32)
            )
        );
        let slot = e.mem.u32(ANIM_GROUP_TABLE + 8 + target_type * 0x24);
        let sequence = engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0049_1040,
            crate::animation::anim_object::current_sequence_of_group(
                e,
                crate::word_as(animation),
                crate::word_as(slot)
            )
        )
        .addr();
        engine_core::typed_call!(
            FAMILY,
            0x008a_73e0,
            super::actor_packages::set_anim_action(
                e,
                crate::word_as(this),
                crate::word_as(7u32),
                crate::word_as(sequence)
            )
        );
        e.vcall(this.addr(), ACTOR_SLOT_4B0, &args![u32::from(group), 1u32]);
    }
}

// Typed from 00894e90
pub fn fn_00894e90(e: &mut Engine, this: Ptr<Actor>) {
    if typed_call!(
        FAMILY,
        0x008a_7570,
        super::actor_steps::anim_action(e, word_as(this))
    )
    .into_ret()
    .i32()
        == 10
    {
        return;
    }
    let animation = typed_call!(
        FAMILY,
        0x008b_70d0,
        super::actor_frame::actor_animation(e, word_as(this))
    )
    .into_ret()
    .ptr::<()>();
    let process = e.get(this, Actor::pCurrentProcess);
    if animation.is_null()
        || process.is_null()
        || e.vcall(this.addr(), ACTOR_SLOT_214, &args![]).u32() != 0
    {
        return;
    }
    let group = typed_call!(
        FAMILY,
        0x0089_7910,
        actor_get_anim_group(e, this, 0xac, 0, 0, Ptr::NULL)
    )
    .into_ret()
    .u16();
    if typed_call!(
        animation::FAMILY,
        0x005f_2440,
        animation::anim_group::type_of(e, word_as(u32::from(group)))
    )
    .into_ret()
    .u32()
        == 0xac
    {
        play_group_and_set_action(e, this, animation, u32::from(group), 4, 8);
    } else {
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0049_6080,
            crate::animation::anim_object::clear_group(
                e,
                crate::word_as(animation),
                crate::word_as(4u32),
                0.0f32
            )
        );
        if this == player(e) {
            let the_player = player(e);
            let player_animation = typed_call!(
                game_update::FAMILY,
                0x0095_0a60,
                game_update::player_steps::animation(e, word_as(the_player), word_as(1u32))
            )
            .into_ret()
            .ptr::<()>();
            engine_core::typed_call!(
                crate::animation::FAMILY,
                0x0049_6080,
                crate::animation::anim_object::clear_group(
                    e,
                    crate::word_as(player_animation),
                    crate::word_as(4u32),
                    0.0f32
                )
            );
        }
    }
}

// Typed from 00894f90
pub fn fn_00894f90(e: &mut Engine, this: Ptr<Actor>, directions: u8) -> u32 {
    let animation = typed_call!(
        FAMILY,
        0x008b_70d0,
        super::actor_frame::actor_animation(e, word_as(this))
    )
    .into_ret()
    .ptr::<()>();
    let process = e.get(this, Actor::pCurrentProcess);
    if animation.is_null() || process.is_null() {
        return 0xff;
    }
    let mut wanted = 0xffu32;
    if directions & 1 != 0 {
        wanted = 0xb;
    } else if directions & 2 != 0 {
        wanted = 0xc;
    } else if directions & 4 != 0 {
        wanted = 0xd;
    } else if directions & 8 != 0 {
        wanted = 0xe;
    }
    let group = typed_call!(
        FAMILY,
        0x0089_7910,
        actor_get_anim_group(e, this, wanted, 0, 0, Ptr::NULL)
    )
    .into_ret()
    .u16();
    let group_number = u32::from(group);
    if !(0xb..=0xe).contains(&group_number) {
        return 0xff;
    }
    play_group_and_set_action(e, this, animation, group_number, 1, 0xb);
    let movement_group = u32::from((group & 0xff00) | 3);
    let mut speed_multiplier = 1.0f32;
    let walk_speed = to_float(typed_call!(
        FAMILY,
        0x0088_4dc0,
        actor_p2_speed::walk_speed(e, this.cast())
    ));
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0049_4300,
        crate::animation::anim_object::group_speed_as_int(
            e,
            crate::word_as(animation),
            crate::word_as(movement_group)
        )
    ))
    .u16() as i16
        != 0
    {
        let movement_speed = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0049_4300,
            crate::animation::anim_object::group_speed_as_int(
                e,
                crate::word_as(animation),
                crate::word_as(movement_group)
            )
        ))
        .u16() as i16;
        speed_multiplier =
            to_float((walk_speed as f64 / f64::from(movement_speed)) * speed_multiplier as f64);
    }
    typed_call!(
        FAMILY,
        0x0089_50f0,
        fn_008950f0(e, animation, speed_multiplier)
    );
    wanted
}

// Typed from 008950f0
/// Sets the `float` at `+0x10c` of an animation object (its speed
/// multiplier).
pub fn fn_008950f0(e: &mut Engine, this: Ptr, value: f32) {
    e.mem.set_f32(this.addr() + 0x10c, x87_quiet(value));
}

// Typed from 00897890
/// Whether bit 2 of the dword at `+0x12c` is set.
pub fn fn_00897890(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u32(this.addr() + 0x12c) & 4 != 0
}

// Typed from 008978b0
/// Returns the global word at `0x011c6230`.
pub fn fn_008978b0(e: &mut Engine) -> u32 {
    e.global(0x011c_6230)
}

// Typed from 008978c0
/// Returns the global word at `0x011c6234`.
pub fn fn_008978c0(e: &mut Engine) -> u32 {
    e.global(0x011c_6234)
}

// Typed from 008978d0
/// Whether `00448a60(this, 0x100)` is non-zero.
pub fn fn_008978d0(e: &mut Engine, this: Ptr) -> bool {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_8a60,
        crate::cell_refs::methods::modelloader_get_offset_6(e, crate::word_as(this), 0x100u32)
    ) != 0
}

// Typed from 008978f0
/// Stores `value` in the byte at `this + index * 0x30 + 0x1bd`.
pub fn fn_008978f0(e: &mut Engine, this: Ptr, index: u32, value: u8) {
    let address = this
        .addr()
        .wrapping_add(index.wrapping_mul(0x30))
        .wrapping_add(0x1bd);
    e.mem.set_u8(address, value);
}

// Typed from 00897b30
/// Returns the word at `+0x6a0`.
pub fn fn_00897b30(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 0x6a0)
}

/// `Actor` virtual slot `0x390`.
const ACTOR_SLOT_390: u32 = 0x390;
/// Process virtual slot `0x454` (a bool).
const PROCESS_SLOT_454: u32 = 0x454;
/// `Animation::GetTESAnimGroup` (group).
const ANIMATION_GET_TES_ANIM_GROUP: u32 = 0x0049_6500;
/// Table of the animation selector words per weapon type (indexed by the
/// weapon type byte, 4 bytes each).
const WEAPON_TYPE_ANIM_TABLE: u32 = 0x0118_a838;

// Typed from 00897910
pub fn actor_get_anim_group(
    e: &mut Engine,
    this: Ptr<Actor>,
    group_id: u32,
    weapon_arg: u32,
    flag: u8,
    animation: Ptr,
) -> u16 {
    let mut animation = animation;
    if animation.is_null() {
        animation = e
            .vcall(this.addr(), ACTOR_SLOT_GET_ANIMATION, &args![])
            .ptr();
    }
    if animation.is_null() {
        return 0xff;
    }
    let flags = typed_call!(
        FAMILY,
        0x0088_46e0,
        super::actor_frame::mover_flags(e, word_as(this))
    )
    .into_ret()
    .u16();
    let mut selector_a = 0u32;
    let mut selector_b = 0u32;
    let weapon: Ptr = if weapon_arg == 0xffff_ffff {
        Ptr::NULL
    } else if weapon_arg != 0 {
        Ptr::new(weapon_arg)
    } else {
        let process = e.get(this, Actor::pCurrentProcess);
        e.vcall(process.addr(), PROCESS_SLOT_CURRENT_WEAPON, &args![])
            .ptr()
    };
    if flags & 0x800 != 0 {
        selector_a = 2;
    } else if flags & 0x2000 != 0 {
        selector_a = 3;
    } else if flags & 0x400 != 0 {
        selector_a = 1;
    }

    // Whether the weapon (or the default `1`) decides the second selector.
    let mut uses_weapon_selector = e.vcall(this.addr(), ACTOR_SLOT_390, &args![]).u32() == 0
        && (typed_call!(
            FAMILY,
            0x008a_6970,
            actor_packages::is_weapon_out(e, this.cast())
        ) != 0
            || typed_call!(
                ai_queries::FAMILY,
                0x0049_3bb0,
                ai_queries::queries::byte_at_104(e, word_as(this))
            )
            .into_ret()
            .bool());
    if !uses_weapon_selector {
        let process = e.get(this, Actor::pCurrentProcess);
        uses_weapon_selector = e.vcall(process.addr(), PROCESS_SLOT_454, &args![]).bool()
            || (this == player(e) && {
                let the_player = player(e);
                typed_call!(FAMILY, 0x0089_7b30, fn_00897b30(e, word_as(the_player)))
                    .into_ret()
                    .u32()
                    != 0
            });
        if !uses_weapon_selector {
            if !weapon.is_null() {
                uses_weapon_selector = weapon_arg != 0 || {
                    let process = e.get(this, Actor::pCurrentProcess);
                    e.vcall(process.addr(), PROCESS_SLOT_454, &args![]).bool()
                        || (typed_call!(
                            FAMILY,
                            0x008a_6970,
                            actor_packages::is_weapon_out(e, this.cast())
                        ) != 0
                            && group_id != 0xaa)
                };
            }
            uses_weapon_selector |= flag != 0;
        }
    }
    if uses_weapon_selector {
        if !weapon.is_null() && flag == 0 {
            let weapon_form = entry_form(e, weapon);
            let weapon_type = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_6390,
                crate::cell_refs::methods::modelloader_get_current_weapon(
                    e,
                    crate::word_as(weapon_form)
                )
            ))
            .u32();
            selector_b = e
                .mem
                .u32(WEAPON_TYPE_ANIM_TABLE.wrapping_add(weapon_type.wrapping_mul(4)));
        } else {
            selector_b = 1;
        }
    }

    let in_special_state = typed_call!(
        FAMILY,
        0x008b_a3e0,
        super::actor_step::back_pack_test(e, word_as(this))
    )
    .into_ret()
    .bool()
        || typed_call!(
            FAMILY,
            0x008b_a410,
            super::actor_step::power_armor_test(e, word_as(this))
        )
        .into_ret()
        .bool();
    let composed = typed_call!(
        animation::FAMILY,
        0x005f_2370,
        animation::anim_group::pack(
            e,
            word_as(selector_a),
            word_as(selector_b),
            word_as(group_id),
            word_as(u32::from(in_special_state))
        )
    )
    .into_ret()
    .u16();
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0049_5740,
        crate::animation::anim_object::pick_best_animation(
            e,
            crate::word_as(animation),
            crate::word_as(u32::from(composed)),
            0u8
        )
    )
}

// Typed from 00897b50
pub fn actor_get_anim_group_duration(e: &mut Engine, this: Ptr<Actor>, group: u32) -> f32 {
    let mut duration = 0.0f32;
    let animation = e
        .vcall(this.addr(), ACTOR_SLOT_GET_ANIMATION, &args![])
        .ptr::<()>();
    if !animation.is_null() {
        let picked = typed_call!(
            FAMILY,
            0x0089_7910,
            actor_get_anim_group(e, this, group, 0, 0, animation)
        )
        .into_ret()
        .u16();
        if picked != 0 {
            let tes_group = e
                .call(
                    ANIMATION_GET_TES_ANIM_GROUP,
                    &args![animation, u32::from(picked)],
                )
                .ptr::<()>();
            if !tes_group.is_null() {
                duration = typed_call!(
                    animation::FAMILY,
                    0x005f_3780,
                    animation::anim_group::time_at(e, tes_group, 1u32)
                )
                .into_ret()
                .f32();
            }
        }
    }
    duration
}

/// Process virtual slot `0x28` (no arguments).
const PROCESS_SLOT_SET_28: u32 = 0x28;
/// `Actor` virtual slot `0x2f4` (package, flag, flag): puts a package on the
/// actor.
const ACTOR_SLOT_ADD_PACKAGE: u32 = 0x2f4;

/// Creates a package location for `actor`, hands it to the package and
/// releases it (what the three package starters do).
fn give_package_actor_location(e: &mut Engine, package: Ptr, actor: Ptr<Actor>) {
    let memory = typed_call!(
        crt::FAMILY,
        0x0040_1000,
        crt::crt_a::operator_new(e, 0xcu32)
    )
    .into_ret()
    .ptr::<()>();
    let location = if memory.is_null() {
        Ptr::NULL
    } else {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0067_f030,
            crate::forms::lifecycle::package_location_package_location(e, crate::word_as(memory))
        ))
        .ptr::<()>()
    };
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_f3c0,
        crate::forms::lifecycle::package_location_set_loc_reference(
            e,
            crate::word_as(location),
            crate::word_as(actor)
        )
    );
    typed_call!(
        forms::FAMILY,
        0x0067_1d30,
        forms::package::set_location(e, word_as(package), word_as(location))
    );
    if !location.is_null() {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0067_0b30,
            crate::forms::destroy::package_location_destructor(e, crate::word_as(location), 1u32)
        );
    }
}

/// Allocates and constructs a `PackageTarget` (0x10 bytes).
fn new_package_target(e: &mut Engine) -> Ptr {
    let memory = typed_call!(
        crt::FAMILY,
        0x0040_1000,
        crt::crt_a::operator_new(e, 0x10u32)
    )
    .into_ret()
    .ptr::<()>();
    if memory.is_null() {
        Ptr::NULL
    } else {
        typed_call!(
            forms::FAMILY,
            0x0067_ff70,
            forms::package_target::construct(e, word_as(memory))
        )
        .into_ret()
        .ptr()
    }
}

// Typed from 00897bd0
pub fn fn_00897bd0(e: &mut Engine, this: Ptr<Actor>, _unused_1: u32) {
    let package = typed_call!(
        forms::FAMILY,
        0x0067_0b90,
        forms::package::create_package(e, word_as(0xeu32))
    )
    .into_ret()
    .ptr::<()>();
    typed_call!(
        forms::FAMILY,
        0x0067_0fc0,
        forms::package::set_pack_type(e, word_as(package), word_as(0xeu32))
    );
    engine_core::typed_call!(crate::magic::FAMILY, 0x0082_6b40, crate::magic::components::reanimateeffect_set(e, crate::word_as(package), false); words package, 0u32);
    engine_core::typed_call!(crate::magic::FAMILY, 0x0082_6b90, crate::magic::components::reanimateeffect_set_2(e, crate::word_as(package), false); words package, 0u32);
    give_package_actor_location(e, package, this);

    let target = new_package_target(e);
    typed_call!(
        forms::FAMILY,
        0x0067_2fc0,
        forms::package::set_target(e, word_as(package), word_as(target))
    );
    engine_core::typed_call!(
        FAMILY,
        0x0098_4f60,
        super::fields::write_u32_at_18(e, crate::word_as(package), 0x29u32)
    );
    let package_target = typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, package))
        .into_ret()
        .ptr::<()>();
    typed_call!(
        forms::FAMILY,
        0x0068_00b0,
        forms::package_target::set_targ_type(e, word_as(package_target), word_as(0u32))
    );
    let package_target = typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, package))
        .into_ret()
        .ptr::<()>();
    typed_call!(
        forms::FAMILY,
        0x0068_0110,
        forms::package_target::set_targ_reference(e, word_as(package_target), word_as(this))
    );

    let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this))
        .into_ret()
        .ptr::<()>();
    let current_package = e
        .vcall(acquire.addr(), PROCESS_SLOT_22C, &args![])
        .ptr::<()>();
    if !current_package.is_null() {
        typed_call!(
            forms::FAMILY,
            0x0067_a1b0,
            forms::package_flags::copy_flags_from(e, word_as(package), word_as(current_package))
        );
    }
    let base = typed_call!(
        extra_data::FAMILY,
        0x0041_81e0,
        extra_data::access::save_form(e, word_as(this))
    )
    .into_ret()
    .ptr::<()>();
    let value = typed_call!(
        scene::FAMILY,
        0x0082_5c00,
        scene::frame::word_at_14(e, base.byte_add(0x90))
    )
    .into_ret()
    .u32();
    let package_target = typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, package))
        .into_ret()
        .ptr::<()>();
    typed_call!(
        cell_refs::FAMILY,
        0x0040_3550,
        cell_refs::extra_list::set_next(e, word_as(package_target), word_as(value))
    );

    if !target.is_null() {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007b_3fa0,
            crate::interface::methods::racesexmenu_destruct_2(e, crate::word_as(target), 1u32)
        );
    }
    let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this))
        .into_ret()
        .ptr::<()>();
    e.vcall(acquire.addr(), PROCESS_SLOT_SET_28, &args![]);
    e.vcall(
        this.addr(),
        ACTOR_SLOT_ADD_PACKAGE,
        &args![package, 1u32, 1u32],
    );
}

// Typed from 008982c0
pub fn actor_initiate_avoid_package(e: &mut Engine, this: Ptr<Actor>, target: Ptr, speed: f32) {
    typed_call!(
        FAMILY,
        0x0087_faa0,
        actor_core_values::end_movement(e, this.cast())
    );
    let package = typed_call!(
        forms::FAMILY,
        0x0067_0b90,
        forms::package::create_package(e, word_as(0x1fu32))
    )
    .into_ret()
    .ptr::<()>();
    engine_core::typed_call!(crate::magic::FAMILY, 0x0082_6b40, crate::magic::components::reanimateeffect_set(e, crate::word_as(package), true); words package, 1u32);
    engine_core::typed_call!(crate::magic::FAMILY, 0x0082_6b90, crate::magic::components::reanimateeffect_set_2(e, crate::word_as(package), true); words package, 1u32);
    give_package_actor_location(e, package, this);

    let package_target = new_package_target(e);
    typed_call!(
        forms::FAMILY,
        0x0067_2fc0,
        forms::package::set_target(e, word_as(package), word_as(package_target))
    );
    let stored_target = typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, package))
        .into_ret()
        .ptr::<()>();
    typed_call!(
        forms::FAMILY,
        0x0068_00b0,
        forms::package_target::set_targ_type(e, word_as(stored_target), word_as(0u32))
    );
    let stored_target = typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, package))
        .into_ret()
        .ptr::<()>();
    typed_call!(
        forms::FAMILY,
        0x0068_0110,
        forms::package_target::set_targ_reference(e, word_as(stored_target), word_as(target))
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_4db0,
        crate::cell_refs::refr_lifecycle::set_targeted(e, crate::word_as(target), 1u8)
    );
    if !package_target.is_null() {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007b_3fa0,
            crate::interface::methods::racesexmenu_destruct_2(
                e,
                crate::word_as(package_target),
                1u32
            )
        );
    }
    typed_call!(
        forms::FAMILY,
        0x0067_77b0,
        forms::package_place::calculate_procedure_type(e, word_as(package), word_as(0u32))
    );

    let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this))
        .into_ret()
        .ptr::<()>();
    let current_package = e
        .vcall(acquire.addr(), PROCESS_SLOT_22C, &args![])
        .ptr::<()>();
    if !current_package.is_null() {
        typed_call!(
            forms::FAMILY,
            0x0067_a1b0,
            forms::package_flags::copy_flags_from(e, word_as(package), word_as(current_package))
        );
    }
    let process = e.get(this, Actor::pCurrentProcess);
    e.vcall(process.addr(), PROCESS_SLOT_25C, &args![speed]);
    e.vcall(
        this.addr(),
        ACTOR_SLOT_ADD_PACKAGE,
        &args![package, 1u32, 1u32],
    );
}

// Typed from 008984c0
pub fn actor_initiate_surface_package(e: &mut Engine, this: Ptr<Actor>) {
    typed_call!(
        FAMILY,
        0x008b_3ad0,
        actor_pathing::force_stop_moving(e, this.cast())
    );
    let package = typed_call!(
        forms::FAMILY,
        0x0067_0b90,
        forms::package::create_package(e, word_as(0x1du32))
    )
    .into_ret()
    .ptr::<()>();
    typed_call!(
        forms::FAMILY,
        0x0067_0fc0,
        forms::package::set_pack_type(e, word_as(package), word_as(0x1du32))
    );
    engine_core::typed_call!(crate::magic::FAMILY, 0x0082_6b40, crate::magic::components::reanimateeffect_set(e, crate::word_as(package), true); words package, 1u32);
    engine_core::typed_call!(crate::magic::FAMILY, 0x0082_6b90, crate::magic::components::reanimateeffect_set_2(e, crate::word_as(package), true); words package, 1u32);
    give_package_actor_location(e, package, this);
    typed_call!(
        forms::FAMILY,
        0x0067_77b0,
        forms::package_place::calculate_procedure_type(e, word_as(package), word_as(0u32))
    );
    e.vcall(
        this.addr(),
        ACTOR_SLOT_ADD_PACKAGE,
        &args![package, 1u32, 1u32],
    );
}

/// `TESObjectREFR::SetTargeted`.
/// Process virtual slot `0x25c` (a `float`).
const PROCESS_SLOT_25C: u32 = 0x25c;

/// Process virtual slots used by `fn_00897de0`: `0xe4` returns a `float`,
/// `0xe8` takes one, `0x710` takes the actor.
const PROCESS_SLOT_E4: u32 = 0xe4;
const PROCESS_SLOT_E8: u32 = 0xe8;
const PROCESS_SLOT_710: u32 = 0x710;
/// `20.0` (`float`).
const TWENTY: u32 = 0x0101_7868;
/// `-1.0` (`double`).
const MINUS_ONE_DOUBLE: u32 = 0x0101_a6b0;

/// What `FISTP` with truncation leaves in the low word of the 64-bit result
/// (the indefinite value, whose low word is 0, when out of range).
fn x87_truncate_low_word(value: f32) -> u32 {
    let [b0, b1, b2, b3, ..] = fistp_chop64(f64::from(value)).to_le_bytes();
    u32::from_le_bytes([b0, b1, b2, b3])
}

// Typed from 00897de0
#[allow(clippy::too_many_arguments)]
pub fn fn_00897de0(
    e: &mut Engine,
    this: Ptr<Actor>,
    avoided: Ptr,
    arg_2: u8,
    arg_3: u8,
    arg_4: u8,
    cell: Ptr,
    location_ref: Ptr,
    arg_7: f32,
    arg_8: f32,
) {
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_7bf0,
        crate::cell_refs::methods::extradataobjects_test_reference_kind_2(e, crate::word_as(this))
    ) || engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_7bd0,
        crate::cell_refs::methods::extradataobjects_test_reference_kind(e, crate::word_as(this))
    ) || e.vcall(this.addr(), ACTOR_SLOT_22C, &args![0u32]).bool()
        || e.mem.u8(this.addr() + 0x118) != 0
    {
        return;
    }
    let mut arg_2 = arg_2;
    if e.vcall(this.addr(), ACTOR_SLOT_214, &args![]).u32() != 0 {
        arg_2 = 0;
    }
    let current = typed_call!(
        ai_queries::FAMILY,
        0x0093_44a0,
        ai_queries::queries::current_package(e, word_as(this))
    )
    .into_ret()
    .ptr::<()>();
    let mut flee = Ptr::NULL;
    if !current.is_null()
        && typed_call!(
            ai_queries::FAMILY,
            0x0041_ca90,
            ai_queries::queries::package_type(e, word_as(current))
        )
        .into_ret()
        .i32()
            == 0x16
    {
        flee = current;
    }
    if flee.is_null() {
        let memory = typed_call!(
            crt::FAMILY,
            0x0040_1000,
            crt::crt_a::operator_new(e, 0xacu32)
        )
        .into_ret()
        .ptr::<()>();
        flee = if memory.is_null() {
            Ptr::NULL
        } else {
            engine_core::typed_call!(crate::ai::FAMILY, 0x009f_0e00, crate::ai::combat_coordination::flee_package_flee_package(e, crate::word_as(memory), crate::word_as(avoided), crate::word_as(0u32), crate::word_as(0u32)); registers memory, avoided, 0u32, 0u32)
                .ptr()
        };
    }
    engine_core::typed_call!(
        super::FAMILY,
        0x009f_1310,
        super::combat_groups::flee_package_add_avoided_ref(
            e,
            crate::word_as(flee),
            crate::word_as(avoided)
        )
    );
    let mut target = typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, flee))
        .into_ret()
        .ptr::<()>();
    if target.is_null() {
        target = new_package_target(e);
        typed_call!(
            forms::FAMILY,
            0x0067_2fc0,
            forms::package::set_target(e, word_as(flee), word_as(target))
        );
    }
    typed_call!(
        forms::FAMILY,
        0x0068_0110,
        forms::package_target::set_targ_reference(e, word_as(target), word_as(avoided))
    );
    let zero: f64 = e.global(ZERO_DOUBLE);
    if arg_7 as f64 >= zero {
        let count = typed_call!(
            crt::FAMILY,
            0x00ec_62c0,
            crt::math::ftol2_sse(e, arg_7 as f64)
        )
        .into_ret()
        .u32();
        typed_call!(
            cell_refs::FAMILY,
            0x0040_3550,
            cell_refs::extra_list::set_next(e, word_as(target), word_as(count))
        );
    }

    let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this))
        .into_ret()
        .ptr::<()>();
    e.vcall(acquire.addr(), PROCESS_SLOT_SET_28, &args![]);
    let memory = typed_call!(
        crt::FAMILY,
        0x0040_1000,
        crt::crt_a::operator_new(e, 0xcu32)
    )
    .into_ret()
    .ptr::<()>();
    let location = if memory.is_null() {
        Ptr::NULL
    } else {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0067_f030,
            crate::forms::lifecycle::package_location_package_location(e, crate::word_as(memory))
        ))
        .ptr::<()>()
    };
    if arg_8 as f64 >= zero {
        let radius = x87_truncate_low_word(arg_8);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0067_f1f0,
            crate::forms::methods::packagelocation_clear_i_rad_2(
                e,
                crate::word_as(location),
                crate::word_as(radius)
            )
        );
    }
    if !location_ref.is_null() {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0067_f3c0,
            crate::forms::lifecycle::package_location_set_loc_reference(
                e,
                crate::word_as(location),
                crate::word_as(location_ref)
            )
        );
        engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005d_0b80,
            crate::scripts::fields::tesscriptfunctions_write_u8_at_80(e, crate::word_as(flee), 0u8)
        );
        typed_call!(
            forms::FAMILY,
            0x0067_1d30,
            forms::package::set_location(e, word_as(flee), word_as(location))
        );
        engine_core::typed_call!(
            FAMILY,
            0x0099_4ef0,
            super::fields::write_u32_at_a4(e, crate::word_as(flee), crate::word_as(location_ref))
        );
    } else if !cell.is_null() {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0067_f410,
            crate::forms::lifecycle::package_location_set_loc_cell(
                e,
                crate::word_as(location),
                crate::word_as(cell)
            )
        );
        engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005d_0b80,
            crate::scripts::fields::tesscriptfunctions_write_u8_at_80(e, crate::word_as(flee), 0u8)
        );
        typed_call!(
            forms::FAMILY,
            0x0067_1d30,
            forms::package::set_location(e, word_as(flee), word_as(location))
        );
    } else {
        // (the interior test's result is not used)
        let actor_cell = typed_call!(
            ai_queries::FAMILY,
            0x008d_6f30,
            ai_queries::queries::word_at_40(e, word_as(this))
        )
        .into_ret()
        .ptr::<()>();
        if !actor_cell.is_null() {
            let actor_cell = typed_call!(
                ai_queries::FAMILY,
                0x008d_6f30,
                ai_queries::queries::word_at_40(e, word_as(this))
            )
            .into_ret()
            .ptr::<()>();
            typed_call!(
                game_update::FAMILY,
                0x0042_5fd0,
                game_update::frame::cell_is_interior(e, word_as(actor_cell))
            );
        }
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005e_3fc0,
            crate::forms::run_005e::impact_set_id(e, crate::word_as(flee))
        ) == 0
        {
            let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this))
                .into_ret()
                .ptr::<()>();
            let value = e.vcall(acquire.addr(), PROCESS_SLOT_E4, &args![]).f32() as f64;
            if value <= zero {
                let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this))
                    .into_ret()
                    .ptr::<()>();
                let twenty: f32 = e.global(TWENTY);
                e.vcall(acquire.addr(), PROCESS_SLOT_E8, &args![twenty]);
            }
            engine_core::typed_call!(
                FAMILY,
                0x009f_1140,
                super::operations::flee_package_find_teleport_door(
                    e,
                    crate::word_as(flee),
                    crate::word_as(this),
                    crate::word_as(avoided)
                )
            );
        }
    }
    if !location.is_null() {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0067_0b30,
            crate::forms::destroy::package_location_destructor(e, crate::word_as(location), 1u32)
        );
    }

    if arg_2 == 0 {
        let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this))
            .into_ret()
            .ptr::<()>();
        e.vcall(acquire.addr(), PROCESS_SLOT_710, &args![this]);
    }
    typed_call!(FAMILY, 0x0089_82a0, fn_008982a0(e, flee, arg_3));
    engine_core::typed_call!(
        FAMILY,
        0x0098_4f60,
        super::fields::write_u32_at_18(e, crate::word_as(flee), 0x13u32)
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0081_0530,
        crate::magic::magic_ball_projectile::fn_00810530(e, crate::word_as(flee), 0u8)
    );
    let own_value = typed_call!(
        pathing::FAMILY,
        0x006c_a4e0,
        pathing::builder_accessors::initial_heading(e, word_as(flee))
    )
    .into_ret()
    .f32() as f64;
    let minus_one: f64 = e.global(MINUS_ONE_DOUBLE);
    typed_call!(
        FAMILY,
        0x0089_8250,
        fn_00898250(e, flee, to_float(own_value * minus_one))
    );
    typed_call!(FAMILY, 0x0089_8280, fn_00898280(e, flee, arg_4));
    if arg_4 != 0 {
        typed_call!(
            forms::FAMILY,
            0x0067_a720,
            forms::package_flags::set_pack_flag_4000000(e, word_as(flee), word_as(0u32))
        );
        typed_call!(FAMILY, 0x0089_8200, fn_00898200(e, flee, 0));
    }
    e.vcall(
        this.addr(),
        ACTOR_SLOT_ADD_PACKAGE,
        &args![flee, u32::from(arg_2), 1u32],
    );
}

// Typed from 00898200
/// Sets (`flag` non-zero) or clears bit `0x2000000` of the package flags at
/// `+0x1c`.
pub fn fn_00898200(e: &mut Engine, this: Ptr, flag: u8) {
    let flags = e.mem.u32(this.addr() + 0x1c);
    let flags = if flag != 0 {
        flags | 0x0200_0000
    } else {
        flags & 0xfdff_ffff
    };
    e.mem.set_u32(this.addr() + 0x1c, flags);
}

// Typed from 00898250
/// Adds `value` to the `float` at `+0x90`.
pub fn fn_00898250(e: &mut Engine, this: Ptr, value: f32) {
    let sum = e.mem.f32(this.addr() + 0x90) as f64 + value as f64;
    e.mem.set_f32(this.addr() + 0x90, to_float(sum));
}

// Typed from 00898280
/// Stores `value` in the byte at `+0x81`.
pub fn fn_00898280(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(this.addr() + 0x81, value);
}

// Typed from 008982a0
/// Stores `value` in the byte at `+0xa8`.
pub fn fn_008982a0(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(this.addr() + 0xa8, value);
}

/// Ammo component accessor (`00474a40`, `this` = weapon + 0xa4): the list of
/// ammunition forms, or 0.
const AMMO_COMPONENT_LIST: u32 = 0x0047_4a40;
/// Type descriptor of the cast source (`TESForm`).
const RTTI_TYPE_TES_FORM: u32 = 0x0118_3028;
/// Type descriptor the ammunition cast targets.
const RTTI_TYPE_AMMO_TARGET: u32 = 0x0118_40c4;
/// Type descriptor the idle-form cast targets.
const RTTI_TYPE_IDLE_TARGET: u32 = 0x0118_6a18;
/// `BSSoundHandle::IsValid`.
/// `BSSoundHandle::Play` (flag).
/// Process virtual slot `0x3f4` (a flag).
const PROCESS_SLOT_3F4: u32 = 0x3f4;
/// `BGSEntryPoint::HandleEntryPoint` (cdecl: entry point, actor, weapon,
/// pointer to the value).
const HANDLE_ENTRY_POINT: u32 = 0x005e_58f0;
/// `TESObjectWEAP::GetAttackSpeed` (mod effect flag; `float` in ST0).
const WEAPON_GET_ATTACK_SPEED: u32 = 0x0064_6020;
/// Global object whose word at `+8` says whether a special idle is playing
/// (it is `4` then).
const SPECIAL_IDLE_STATE_OBJECT: u32 = 0x011f_2250;
/// Third word of an animation group table entry (+0xc), indexed by the
/// global transform's group number.
const ANIM_GROUP_TABLE_KIND: u32 = 0x0119_77e4;
/// `100.0f`-style upper bound the random roll uses (`float`).
const RANDOM_ROLL_MAX: u32 = 0x0101_6410;
/// Game settings (objects whose `float` `00403e20` returns a pointer to).
const SETTING_THRESHOLD_A: u32 = 0x011d_1380;
const SETTING_FACTOR_A: u32 = 0x011d_10f8;
const SETTING_THRESHOLD_B: u32 = 0x011d_1500;
const SETTING_FACTOR_B: u32 = 0x011d_0a0c;
/// `TESForm::GetFormByEditorID` (cdecl, name).
const GET_FORM_BY_EDITOR_ID: u32 = 0x0048_3a00;
/// The editor ID the 0xa9 group looks up.
const EDITOR_ID_STRING: u32 = 0x0108_4af0;
/// Process virtual slots used by `Actor::StartAttack`.
const PROCESS_SLOT_1B0: u32 = 0x1b0;
const PROCESS_SLOT_71C: u32 = 0x71c;
/// Format of the message `Actor::StartAttack` prints for a group that is not
/// an attack.
const START_NON_ATTACK_FORMAT: u32 = 0x0108_4a88;
/// `100.0` is not assumed: the roll maximum is read from memory. The actor
/// value owner's virtual slot `8` (int result).
const OWNER_SLOT_8: u32 = 0x08;

/// Prints the debug message for an animation group that is not an attack
/// (`Actor::QueueAttack` / `Actor::StartAttack`): actor name, weapon name,
/// the requested group's name and the picked group's type name.
fn report_group_mismatch(
    e: &mut Engine,
    this: Ptr<Actor>,
    weapon_form: Ptr,
    group: u16,
    requested: u32,
    format: u32,
) {
    let group_type = typed_call!(
        animation::FAMILY,
        0x005f_2440,
        animation::anim_group::type_of(e, word_as(u32::from(group)))
    )
    .into_ret()
    .u32();
    let group_type_name = anim_group_name(e, group_type);
    let requested_name = anim_group_name(e, requested);
    let weapon_name = if weapon_form.is_null() {
        HAND_TO_HAND_NAME
    } else if e.call(FORM_HAS_EDITOR_NAME, &args![weapon_form]).u32() != 0 {
        e.vcall(weapon_form.addr(), 0x130, &args![]).u32()
    } else {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0040_8da0,
            crate::cell_refs::methods::mapmarkerdata_get_offset(
                e,
                crate::word_as(weapon_form.byte_add(0x30))
            )
        )
    };
    let actor_name = if e.call(FORM_HAS_EDITOR_NAME, &args![this]).u32() != 0 {
        e.vcall(this.addr(), 0x130, &args![]).u32()
    } else {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_d520,
            crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(this))
        )
    };
    e.call(
        DEBUG_PRINT,
        &args![
            format,
            actor_name,
            weapon_name,
            requested_name,
            group_type_name
        ],
    );
}

/// Plays the weapon's dry-fire sound on the player (`Actor::StartAttack`):
/// reuses the sound stored in the actor's extra data when it is valid,
/// otherwise looks one up in the weapon's sound set, positions and plays it,
/// and stores it back.
/// In `00893a40`'s frame (`EBP` frame, exception record, `SUB ESP,0xf8`, `ESI`, the cookie: 0x110
/// bytes): the sound handle at +0xc8 (`EBP-0x48`), the looked-up handle at +0x6c
/// (`EBP-0xa4`) for the positioned sound or +0x60 (`EBP-0xb0`) for the other.
fn play_dry_fire_sound(e: &mut Engine, this: Ptr<Actor>, weapon_form: Ptr, player: Ptr<Actor>) {
    e.with_stack(0x110, |e, frame| {
        let frame = frame.addr();
        let sound = Ptr::<()>::new(frame + 0xc8);
        typed_call!(
            extra_data::FAMILY,
            0x0041_a250,
            extra_data::access::sound_handle_init(e, word_as(sound))
        );
        let extra = extra_data_list_of(e, this.cast());
        typed_call!(
            extra_data::FAMILY,
            0x0041_8890,
            extra_data::access::sound(e, word_as(extra), word_as(sound))
        );
        if !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8ce0,
            crate::bs_audio::handle::is_valid(e, crate::word_as(sound))
        ))
        .bool()
        {
            let flags_and_position = (engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0052_4d10,
                crate::forms::fields::tesobjectweap_read_u8_at_64b(e, crate::word_as(player))
            ) != 0);
            let (sound_flags, with_position) = if flags_and_position {
                (0x102u32, true)
            } else {
                (0x20_0101u32, false)
            };
            let temp = Ptr::<()>::new(frame + if with_position { 0x6c } else { 0x60 });
            let sound_set = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0052_24c0,
                crate::forms::unplaced_a_005::weapons::word_at_22c(e, crate::word_as(weapon_form))
            );
            let sound_set_again = engine_core::Ptr::<()>::new(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0052_24c0,
                crate::forms::unplaced_a_005::weapons::word_at_22c(e, crate::word_as(weapon_form))
            ));
            let file_name = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0051_1840,
                crate::dispatch::forward::forward_to_member_get_location_name(
                    e,
                    crate::word_as(sound_set_again)
                )
            );
            let audio = typed_call!(
                game_update::FAMILY,
                0x0045_3a70,
                game_update::readers::audio(e)
            )
            .into_ret()
            .ptr::<()>();
            let found = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::audio::FAMILY,
                0x00ad_7480,
                crate::audio::bsaudio::bs_audio_get_sound_handle_by_filename(
                    e,
                    crate::word_as(audio),
                    crate::word_as(temp),
                    crate::word_as(file_name),
                    crate::word_as(sound_flags),
                    crate::word_as(sound_set)
                )
            ))
            .ptr::<()>();
            typed_call!(
                extra_data::FAMILY,
                0x0041_8900,
                extra_data::access::sound_handle_copy(e, word_as(sound), word_as(found))
            );
            typed_call!(
                dispatch::FAMILY,
                0x0048_3710,
                dispatch::refs::nothing_1(e, word_as(temp))
            );
            if with_position {
                let position = e.vcall(this.addr(), ACTOR_SLOT_POSITION, &args![]).u32();
                engine_core::typed_call!(
                    crate::magic::FAMILY,
                    0x0068_a7d0,
                    crate::magic::methods::bstempeffectparticle_invoke_bs_sound_handle_set_position(
                        e,
                        crate::word_as(sound),
                        crate::word_as(position)
                    )
                );
            }
            engine_core::typed_call!(
                crate::bs_audio::FAMILY,
                0x00ad_8830,
                crate::bs_audio::handle::play(e, crate::word_as(sound), crate::word_as(0u32))
            );
            let extra = extra_data_list_of(e, this.cast());
            typed_call!(
                extra_data::FAMILY,
                0x0041_a800,
                extra_data::setters::set_sound(e, word_as(extra), word_as(sound))
            );
        }
        typed_call!(
            dispatch::FAMILY,
            0x0048_3710,
            dispatch::refs::nothing_1(e, word_as(sound))
        );
    });
}

/// The player's Rock-It Launcher ammunition count in `Actor::StartAttack` (`0x893B44`, `00969040`).
fn rock_it_ammo_or_godmode(e: &mut Engine, player: Ptr<Actor>) -> u32 {
    engine_core::typed_call!(
        FAMILY,
        0x0096_9040,
        super::playercharacter_p4::player_character_get_num_rock_it_ammo(e, crate::word_as(player))
    )
}

// Typed from 00893a40
pub fn actor_start_attack(e: &mut Engine, this: Ptr<Actor>, anim_group: u32) -> bool {
    let mut anim_group = anim_group;
    let player = player(e);
    let process = e.get(this, Actor::pCurrentProcess);
    let weapon_item = e
        .vcall(process.addr(), PROCESS_SLOT_CURRENT_WEAPON, &args![])
        .ptr::<()>();
    let weapon_form = if weapon_item.is_null() {
        Ptr::NULL
    } else {
        let weapon_item = e
            .vcall(process.addr(), PROCESS_SLOT_CURRENT_WEAPON, &args![])
            .ptr::<()>();
        entry_form(e, weapon_item)
    };
    let mut ammo_item = e
        .vcall(process.addr(), PROCESS_SLOT_CURRENT_AMMO, &args![])
        .ptr::<()>();
    let mut shot_count = 0u32;
    if !weapon_form.is_null() {
        shot_count = u32::from(
            typed_call!(
                game_update::FAMILY,
                0x0052_4b60,
                game_update::readers::ammo_per_shot(e, word_as(weapon_form))
            )
            .into_ret()
            .u8(),
        );
    }

    if !weapon_form.is_null() {
        let mut out_of_ammo = false;
        let ammo_component = weapon_form.byte_add(0xa4);
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_4a80,
            crate::forms::bgsammoform::bgs_ammo_form_is_rock_it_launcher(
                e,
                crate::word_as(ammo_component)
            )
        ) {
            out_of_ammo = true;
            if this == player && rock_it_ammo_or_godmode(e, player) != 0 {
                out_of_ammo = false;
            } else {
                engine_core::typed_call!(crate::interface::FAMILY, 0x0070_9470, crate::interface::interface_cpp_p2::interface_queue_menu_create(e, 1u32, 0u32, 0u32, 0u32, 4u32); words 1u32, 0u32, 0u32, 0u32, 4u32; unused 0u32);
            }
        } else if !e
            .call(WEAPON_GET_CURRENT_AMMO, &args![weapon_form, this])
            .ptr::<()>()
            .is_null()
        {
            if ammo_item.is_null()
                || typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, ammo_item))
                    .into_ret()
                    .i32()
                    < shot_count as i32
            {
                out_of_ammo = true;
            }
        } else if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_4a40,
            crate::forms::component_queries::query_argument_2(e, crate::word_as(ammo_component))
        ) != 0
        {
            let list = e
                .call(AMMO_COMPONENT_LIST, &args![ammo_component])
                .ptr::<()>();
            let node = typed_call!(scripts::FAMILY, 0x0050_0940, scripts::run::plus_18(e, list))
                .into_ret()
                .ptr::<()>();
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let form = e.mem.u32(slot);
            let ammo_form = typed_call!(
                crt::FAMILY,
                0x00ec_43fb,
                crt::rtti::rt_dyn_cast(
                    e,
                    form,
                    0u32,
                    RTTI_TYPE_TES_FORM,
                    RTTI_TYPE_AMMO_TARGET,
                    0u32
                )
            )
            .into_ret()
            .ptr::<()>();
            if !ammo_form.is_null() {
                ammo_item = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_6260,
                    crate::cell_refs::components::tes_object_refr_get_inventory_item(
                        e,
                        crate::word_as(this),
                        crate::word_as(ammo_form),
                        0u32
                    )
                ))
                .ptr();
                if ammo_item.is_null()
                    || typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, ammo_item))
                        .into_ret()
                        .i32()
                        < shot_count as i32
                {
                    out_of_ammo = true;
                }
            }
        }
        if out_of_ammo
            && !ammo_item.is_null()
            && typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, ammo_item)) != 0
        {
            out_of_ammo = false;
        }

        if out_of_ammo {
            let object = e.global::<u32>(CONTROLS_HOLDER);
            let sound_object = typed_call!(
                game_update::FAMILY,
                0x0087_7720,
                game_update::readers::controls(e, object)
            )
            .into_ret()
            .u32();
            if engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0052_24c0,
                crate::forms::unplaced_a_005::weapons::word_at_22c(e, crate::word_as(weapon_form))
            ) != 0
            {
                let is_player = this == player;
                if is_player
                    && typed_call!(
                        game_update::FAMILY,
                        0x00a2_4660,
                        game_update::controls::control_state(
                            e,
                            word_as(sound_object),
                            word_as(4u32),
                            word_as(1u32)
                        )
                    )
                    .into_ret()
                    .u32()
                        == 0
                {
                    return false;
                }
                if is_player {
                    play_dry_fire_sound(e, this, weapon_form, player);
                }
            }
            let process = e.get(this, Actor::pCurrentProcess);
            e.vcall(process.addr(), PROCESS_SLOT_3F4, &args![0u32]);
            return false;
        }
    }

    if typed_call!(
        FAMILY,
        0x008a_7570,
        super::actor_steps::anim_action(e, word_as(this))
    )
    .into_ret()
    .i32()
        == 9
        || typed_call!(
            FAMILY,
            0x008a_7570,
            super::actor_steps::anim_action(e, word_as(this))
        )
        .into_ret()
        .i32()
            == 0x11
    {
        return false;
    }
    if !typed_call!(FAMILY, 0x008a_16d0, actor_is_weapon_drawn(e, this))
        .into_ret()
        .bool()
    {
        return false;
    }
    let process = e.get(this, Actor::pCurrentProcess);
    if !e.vcall(process.addr(), PROCESS_SLOT_3F8, &args![]).bool() {
        return false;
    }
    let animation = e
        .vcall(this.addr(), ACTOR_SLOT_GET_ANIMATION, &args![])
        .ptr::<()>();
    if animation.is_null() {
        return false;
    }

    // The package of the process decides whether the weapon may be used
    // (types 8 and 0x10 stop it).
    let mut package_allows = true;
    let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this))
        .into_ret()
        .ptr::<()>();
    let package = e
        .vcall(acquire.addr(), PROCESS_SLOT_27C, &args![])
        .ptr::<()>();
    if !package.is_null() {
        package_allows = typed_call!(
            ai_queries::FAMILY,
            0x0041_ca90,
            ai_queries::queries::package_type(e, word_as(package))
        )
        .into_ret()
        .i32()
            != 8
            && typed_call!(
                ai_queries::FAMILY,
                0x0041_ca90,
                ai_queries::queries::package_type(e, word_as(package))
            )
            .into_ret()
            .i32()
                != 0x10;
    }
    if package_allows
        && !weapon_form.is_null()
        && !e
            .call(WEAPON_GET_CURRENT_AMMO, &args![weapon_form, this])
            .ptr::<()>()
            .is_null()
    {
        let process = e.get(this, Actor::pCurrentProcess);
        let condition = e
            .vcall(process.addr(), PROCESS_SLOT_368, &args![this])
            .u32();
        let is_power_group = (200..=216).contains(&(anim_group as i32));
        let mut take_special_group = is_power_group;
        if !is_power_group {
            let process = e.get(this, Actor::pCurrentProcess);
            if !e.vcall(process.addr(), PROCESS_SLOT_6DC, &args![]).bool() {
                let jam_multiplier = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0064_77b0,
                    crate::forms::impact_records::combat_formulas_get_weapon_condition_jam_mult(
                        e,
                        crate::word_as(condition)
                    )
                ))
                .f32() as f64;
                let zero: f64 = e.global(ZERO_DOUBLE);
                if jam_multiplier > zero {
                    let jam_multiplier = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x0064_77b0, crate::forms::impact_records::combat_formulas_get_weapon_condition_jam_mult(e, crate::word_as(condition)))).f32();
                    if engine_core::typed_call!(
                        crate::scene::FAMILY,
                        0x004d_ff00,
                        crate::scene::unplaced_a_004::random_chance(
                            e,
                            crate::word_as(jam_multiplier)
                        )
                    ) {
                        take_special_group = true;
                    }
                }
            }
        }
        if take_special_group {
            let special_group = if is_power_group {
                anim_group
            } else {
                engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0051_e2a0,
                    crate::forms::fallout_shared::weapon_byte_plus_b1(
                        e,
                        crate::word_as(weapon_form),
                        0u8
                    )
                ))
                .u32()
                .wrapping_add(0x17)
            };
            let group = typed_call!(
                FAMILY,
                0x0089_7910,
                actor_get_anim_group(e, this, special_group, 0, 0, Ptr::NULL)
            )
            .into_ret()
            .u16();
            if typed_call!(
                animation::FAMILY,
                0x005f_2440,
                animation::anim_group::type_of(e, word_as(u32::from(group)))
            )
            .into_ret()
            .u32()
                == special_group
            {
                typed_call!(
                    FAMILY,
                    0x008b_28c0,
                    actor_dialogue::play_anim_group(
                        e,
                        this.cast(),
                        word_as(special_group),
                        animation
                    )
                );
                let sequence = engine_core::typed_call!(
                    crate::animation::FAMILY,
                    0x0049_1040,
                    crate::animation::anim_object::current_sequence_of_group(
                        e,
                        crate::word_as(animation),
                        4u32
                    )
                )
                .addr();
                engine_core::typed_call!(
                    FAMILY,
                    0x008a_73e0,
                    super::actor_packages::set_anim_action(
                        e,
                        crate::word_as(this),
                        crate::word_as(9u32),
                        crate::word_as(sequence)
                    )
                );
                e.vcall(this.addr(), ACTOR_SLOT_4B0, &args![u32::from(group), 1u32]);
            }
            return false;
        }
    }

    // Melee roll: a strong enough actor value may turn the attack into group
    // 0x38 or 0x3e.
    let special_idle = typed_call!(
        leaf::FAMILY,
        0x0044_ddc0,
        leaf::word_at_8(e, SPECIAL_IDLE_STATE_OBJECT)
    ) == 4;
    let moving = typed_call!(
        game_update::FAMILY,
        0x0049_97b0,
        game_update::readers::is_walking(e, word_as(this))
    )
    .into_ret()
    .bool();
    if (!moving || special_idle)
        && (e.vcall(this.addr(), ACTOR_SLOT_218, &args![]).bool() || this == player)
        && (weapon_form.is_null()
            || engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_6390,
                crate::cell_refs::methods::modelloader_get_current_weapon(
                    e,
                    crate::word_as(weapon_form)
                )
            ) == 0)
    {
        let mut is_ranged_skill = false;
        if !weapon_form.is_null() {
            let skill = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0051_f5f0,
                crate::forms::unplaced_a_005::weapons::byte_at_11d(e, crate::word_as(weapon_form))
            );
            if (0x4a..=0x5b).contains(&skill) {
                is_ranged_skill = true;
            }
        }
        let owner_value = e
            .vcall(this.addr() + 0xa4, OWNER_SLOT_8, &args![0x2du32])
            .i32();
        let owner_value = owner_value as f32;
        let mut rolled = false;
        let mut first_chance = 0.0f32;
        let mut second_chance = 0.0f32;
        if !is_ranged_skill {
            let pointer = typed_call!(
                game_update::FAMILY,
                0x0040_3e20,
                game_update::readers::setting_float(e, SETTING_THRESHOLD_A)
            )
            .into_ret()
            .u32();
            let threshold = e.mem.f32(pointer);
            if (threshold as f64) < owner_value as f64 {
                rolled = true;
                let pointer = typed_call!(
                    game_update::FAMILY,
                    0x0040_3e20,
                    game_update::readers::setting_float(e, SETTING_FACTOR_A)
                )
                .into_ret()
                .u32();
                let factor = e.mem.f32(pointer);
                first_chance = to_float(owner_value as f64 * factor as f64);
            }
        }
        if !is_ranged_skill {
            let pointer = typed_call!(
                game_update::FAMILY,
                0x0040_3e20,
                game_update::readers::setting_float(e, SETTING_THRESHOLD_B)
            )
            .into_ret()
            .u32();
            let threshold = e.mem.f32(pointer);
            if (threshold as f64) < owner_value as f64 {
                rolled = true;
                let pointer = typed_call!(
                    game_update::FAMILY,
                    0x0040_3e20,
                    game_update::readers::setting_float(e, SETTING_FACTOR_B)
                )
                .into_ret()
                .u32();
                let factor = e.mem.f32(pointer);
                second_chance = to_float(owner_value as f64 * factor as f64);
            }
        }
        if rolled && !special_idle {
            let roll_max: f32 = e.global(RANDOM_ROLL_MAX);
            let roll = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0047_6b70,
                crate::forms::operations::random_float(e, 0.0f32, crate::word_as(roll_max))
            );
            if first_chance as f64 >= roll as f64 {
                anim_group = 0x38;
            } else if (roll as f64) < x87_add(first_chance as f64, second_chance as f64) {
                anim_group = 0x3e;
            }
        }
    }

    let mut special_idle_ready = false;
    if special_idle
        && crate::forms::unplaced_a_005::read_word_24(e, SPECIAL_IDLE_STATE_OBJECT) != 0
        && engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0049_81f0,
            crate::animation::special::special_idle_loaded(e, crate::word_as(animation))
        )
    {
        special_idle_ready = true;
    }
    let group = typed_call!(
        FAMILY,
        0x0089_7910,
        actor_get_anim_group(e, this, anim_group, 0, 0, Ptr::NULL)
    )
    .into_ret()
    .u16();
    if !typed_call!(
        animation::FAMILY,
        0x005f_2540,
        animation::anim_group::is_attack(e, word_as(u32::from(group)))
    )
    .into_ret()
    .bool()
        && !special_idle_ready
    {
        report_group_mismatch(
            e,
            this,
            weapon_form,
            group,
            anim_group,
            START_NON_ATTACK_FORMAT,
        );
        return false;
    }

    // The attack animation.
    let mut started = true;
    if !weapon_form.is_null() {
        let mut attack_speed = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_4620,
            crate::cell_refs::records::get_tes_water_form_f_noise_wind_speed1(
                e,
                crate::word_as(weapon_form)
            )
        );
        // The attack speed lives at +0x94 (`EBP-0x7c`) of the exe's 0x110-byte frame.
        attack_speed = e.with_stack(0x110, |e, frame| {
            let speed_pointer = frame.addr() + 0x94;
            e.mem.set_f32(speed_pointer, attack_speed);
            e.call(
                HANDLE_ENTRY_POINT,
                &args![0x2bu32, this, weapon_form, speed_pointer],
            );
            e.mem.f32(speed_pointer)
        });
        let process = e.get(this, Actor::pCurrentProcess);
        let current = e
            .vcall(process.addr(), PROCESS_SLOT_CURRENT_WEAPON, &args![])
            .ptr::<()>();
        let has_mod_effect = e
            .call(ITEM_CHANGE_HAS_MOD_EFFECT_ACTIVE, &args![current, 8u32])
            .u8();
        let base_speed = e
            .call(
                WEAPON_GET_ATTACK_SPEED,
                &args![weapon_form, u32::from(has_mod_effect)],
            )
            .f32() as f64;
        let speed = to_float(base_speed * attack_speed as f64);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004c_0c90,
            crate::forms::inventory_updates::inventorychanges_set_animation_minimum_double(
                e,
                crate::word_as(animation),
                crate::word_as(speed)
            )
        );
    } else {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004c_0c90,
            crate::forms::inventory_updates::inventorychanges_set_animation_minimum_double(
                e,
                crate::word_as(animation),
                crate::word_as(1.0f32)
            )
        );
    }

    let sequence = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0049_1040,
        crate::animation::anim_object::current_sequence_of_group(
            e,
            crate::word_as(animation),
            4u32
        )
    ))
    .ptr::<()>();
    if sequence.is_null() {
        return false;
    }
    let transform = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0048_f7f0,
        crate::animation::anim_object::sequence_group(e, crate::word_as(sequence))
    ))
    .ptr::<()>();
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0049_37c0,
        crate::forms::methods::tes_anim_group_is_aim_action(e, crate::word_as(transform))
    ))
    .bool()
    {
        if typed_call!(
            FAMILY,
            0x0080_41a0,
            super::actor_frame::generic_location(e, sequence)
        )
        .into_ret()
        .u32()
            != 1
        {
            return false;
        }
        for slot in [5u32, 6u32] {
            if engine_core::typed_call!(
                crate::animation::FAMILY,
                0x0049_1040,
                crate::animation::anim_object::current_sequence_of_group(
                    e,
                    crate::word_as(animation),
                    crate::word_as(slot)
                )
            )
            .addr()
                != 0
            {
                let other = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::animation::FAMILY,
                    0x0049_1040,
                    crate::animation::anim_object::current_sequence_of_group(
                        e,
                        crate::word_as(animation),
                        crate::word_as(slot)
                    )
                ))
                .ptr::<()>();
                if typed_call!(
                    FAMILY,
                    0x0080_41a0,
                    super::actor_frame::generic_location(e, other)
                )
                .into_ret()
                .u32()
                    != 1
                {
                    return false;
                }
            }
        }
        if this != player && e.vcall(this.addr(), ACTOR_SLOT_218, &args![]).bool() {
            let transform = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::animation::FAMILY,
                0x0048_f7f0,
                crate::animation::anim_object::sequence_group(e, crate::word_as(sequence))
            ))
            .ptr::<()>();
            let moves = typed_call!(
                animation::FAMILY,
                0x005f_23a0,
                animation::anim_group::movement(e, transform)
            )
            .into_ret()
            .u32();
            if moves == 1 {
                if !typed_call!(
                    game_update::FAMILY,
                    0x0049_97b0,
                    game_update::readers::is_walking(e, word_as(this))
                )
                .into_ret()
                .bool()
                {
                    return false;
                }
            } else if typed_call!(
                game_update::FAMILY,
                0x0049_97b0,
                game_update::readers::is_walking(e, word_as(this))
            )
            .into_ret()
            .bool()
            {
                return false;
            }
        }
    } else {
        let transform = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0048_f7f0,
            crate::animation::anim_object::sequence_group(e, crate::word_as(sequence))
        ))
        .ptr::<()>();
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0049_37e0,
            crate::forms::methods::tes_anim_group_is_attack_action(e, crate::word_as(transform))
        ) {
            let transform = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::animation::FAMILY,
                0x0048_f7f0,
                crate::animation::anim_object::sequence_group(e, crate::word_as(sequence))
            ))
            .ptr::<()>();
            let number = typed_call!(
                animation::FAMILY,
                0x005f_2420,
                animation::anim_group::kind(e, transform)
            )
            .into_ret()
            .u32();
            let kind = e
                .mem
                .u32(ANIM_GROUP_TABLE_KIND.wrapping_add(number.wrapping_mul(0x24)));
            match kind {
                1 | 9 => {}
                5 => {
                    let power_with_zero_time = typed_call!(
                        animation::FAMILY,
                        0x005f_2670,
                        animation::anim_group::category_6(e, word_as(u32::from(group)))
                    )
                    .into_ret()
                    .bool()
                        && {
                            let time = engine_core::typed_call!(
                                crate::forms::FAMILY,
                                0x0059_8040,
                                crate::forms::media::level_float(e, crate::word_as(sequence))
                            ) as f64;
                            time == 0.0
                        };
                    if !power_with_zero_time
                        && engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                            crate::interface::FAMILY,
                            0x0070_f490,
                            crate::interface::interface_manager::fn_0070f490(
                                e,
                                crate::word_as(animation),
                                crate::word_as(4u32)
                            )
                        ))
                        .i32()
                            != 3
                    {
                        return false;
                    }
                }
                _ => return false,
            }
        }
    }

    // Play it, unless that very group is already playing in slot 4.
    let playing = typed_call!(
        extra_data::FAMILY,
        0x0043_01b0,
        extra_data::objects::sequence_word(e, word_as(animation), word_as(4u32))
    )
    .into_ret()
    .u16();
    let already_playing =
        playing == group && [0x4a, 0x4d, 0x50, 0x53, 0x56, 0x59].contains(&(anim_group as i32));
    if !already_playing {
        if special_idle_ready && anim_group < 0x61 && anim_group > 0x64 {
            started = u8::from(engine_core::typed_call!(
                crate::animation::FAMILY,
                0x0049_8290,
                crate::animation::special::idle_start(e, crate::word_as(animation))
            )) != 0;
        } else if typed_call!(
            animation::FAMILY,
            0x005f_2670,
            animation::anim_group::category_6(e, word_as(u32::from(group)))
        )
        .into_ret()
        .bool()
        {
            let played = engine_core::typed_call!(
                crate::animation::FAMILY,
                0x0049_4740,
                crate::animation::anim_object::play_group(
                    e,
                    crate::word_as(animation),
                    crate::word_as(u32::from(group)),
                    crate::word_as(1u32),
                    crate::word_as(0xffff_ffffu32),
                    crate::word_as(0xffff_ffffu32)
                )
            );
            started = played != 0;
        } else {
            typed_call!(
                FAMILY,
                0x008b_28c0,
                actor_dialogue::play_anim_group(e, this.cast(), word_as(anim_group), animation)
            );
        }
        let attack_sequence = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0049_1040,
            crate::animation::anim_object::current_sequence_of_group(
                e,
                crate::word_as(animation),
                4u32
            )
        ))
        .ptr::<()>();
        if !attack_sequence.is_null() {
            let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this))
                .into_ret()
                .ptr::<()>();
            let action = if e.vcall(acquire.addr(), PROCESS_SLOT_1B0, &args![]).bool() {
                5u32
            } else {
                2u32
            };
            engine_core::typed_call!(
                FAMILY,
                0x008a_73e0,
                super::actor_packages::set_anim_action(
                    e,
                    crate::word_as(this),
                    crate::word_as(action),
                    crate::word_as(attack_sequence)
                )
            );
            if anim_group != 0xa9 {
                let transform = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::animation::FAMILY,
                    0x0048_f7f0,
                    crate::animation::anim_object::sequence_group(
                        e,
                        crate::word_as(attack_sequence)
                    )
                ))
                .ptr::<()>();
                let value = typed_call!(
                    forms::FAMILY,
                    0x0047_d3b0,
                    forms::actor_base_data::calc_level_max(e, word_as(transform))
                )
                .into_ret()
                .u16();
                e.vcall(this.addr(), ACTOR_SLOT_4B0, &args![u32::from(value), 1u32]);
            } else {
                let form = e
                    .call(GET_FORM_BY_EDITOR_ID, &args![EDITOR_ID_STRING])
                    .u32();
                let idle = typed_call!(
                    crt::FAMILY,
                    0x00ec_43fb,
                    crt::rtti::rt_dyn_cast(
                        e,
                        form,
                        0u32,
                        RTTI_TYPE_TES_FORM,
                        RTTI_TYPE_IDLE_TARGET,
                        0u32
                    )
                )
                .into_ret()
                .u32();
                let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this))
                    .into_ret()
                    .ptr::<()>();
                e.vcall(acquire.addr(), PROCESS_SLOT_71C, &args![idle]);
                let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this))
                    .into_ret()
                    .ptr::<()>();
                e.vcall(acquire.addr(), PROCESS_SLOT_614, &args![0x80u32]);
            }
        }
    }

    if !weapon_form.is_null()
        && engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0052_4b40,
            crate::forms::operations::tesobjectweap_address_of_data(e, crate::word_as(weapon_form))
        )
    {
        let slot_four_group = typed_call!(
            extra_data::FAMILY,
            0x0043_01b0,
            extra_data::objects::sequence_word(e, word_as(animation), word_as(4u32))
        )
        .into_ret()
        .u16();
        let group_type = typed_call!(
            animation::FAMILY,
            0x005f_2440,
            animation::anim_group::type_of(e, word_as(u32::from(slot_four_group)))
        )
        .into_ret()
        .u16();
        if (0x18..=0xa8).contains(&group_type) {
            let sequence = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::animation::FAMILY,
                0x0049_1040,
                crate::animation::anim_object::current_sequence_of_group(
                    e,
                    crate::word_as(animation),
                    4u32
                )
            ))
            .ptr::<()>();
            if typed_call!(
                FAMILY,
                0x0080_41a0,
                super::actor_frame::generic_location(e, sequence)
            )
            .into_ret()
            .u32()
                == 1
            {
                let process = e.get(this, Actor::pCurrentProcess);
                e.vcall(process.addr(), PROCESS_SLOT_614, &args![1u32]);
                let process = e.get(this, Actor::pCurrentProcess);
                e.vcall(process.addr(), PROCESS_SLOT_3F4, &args![0u32]);
            }
        }
    }
    started
}

/// `"AI: Don't call Actor::PickAnimations on the 1st person pc."`.
const FIRST_PERSON_MESSAGE: u32 = 0x0108_4b18;
/// `TESAnimGroup::IsJumpingLoopAnim` (this = the animation; the sequence is
/// the argument; result is a `float` in ST0).
const ANIM_GROUP_IS_JUMPING_LOOP_ANIM: u32 = 0x0049_3800;
/// Process virtual slot `0x190` (`MiddleHighProcess::GetWeaponBone` in the
/// high process vtable; takes the biped).
const PROCESS_SLOT_WEAPON_BONE: u32 = 0x190;
/// Process virtual slots used by `Actor::PickAnimations`.
const PROCESS_SLOT_QUEUED_ACTION: u32 = 0x3e4;
const PROCESS_SLOT_ANIM_SEQUENCE: u32 = 0x3e8;
const PROCESS_SLOT_SIT_SLEEP_STATE: u32 = 0x4bc;
const PROCESS_SLOT_FURNITURE_MARKER: u32 = 0x4d4;
const PROCESS_SLOT_AUTOMATIC_SHOT_DELAY: u32 = 0x444;
const PROCESS_SLOT_WEAPON_DRAWN: u32 = 0x454;
const PROCESS_SLOT_SET_WEAPON_DRAWN: u32 = 0x458;
const PROCESS_SLOT_SHADER_EFFECTS: u32 = 0x580;
const PROCESS_SLOT_WEAPON_ENCHANTMENT_VISUALS: u32 = 0x574;
const PROCESS_SLOT_SAVE_WEAPON_LAST_POSITION: u32 = 0x45c;
/// Actor virtual slot used by `Actor::PickAnimations` (see also `ACTOR_SLOT_234`).
const ACTOR_SLOT_230: u32 = 0x230;
/// Actor virtual slot `0x390` (non-zero while running).
const ACTOR_SLOT_RUNNING: u32 = 0x390;
/// `PlayerCharacter` virtual slot `0x358` (no arguments).
const PLAYER_SLOT_358: u32 = 0x358;
/// `ProcessLists::FindAndCleanupWeaponShaderHitEffect` (actor, effect).
const FIND_AND_CLEANUP_WEAPON_SHADER_HIT_EFFECT: u32 = 0x0097_4db0;
/// `MagicShaderHitEffect::ResetAlphaTimer`.
const RESET_ALPHA_TIMER: u32 = 0x0082_16c0;
/// `"WPNBlade1HandEquipEnchanted"`.
const ENCHANTED_EQUIP_SOUND_NAME: u32 = 0x0108_4afc;
/// The game setting object compared against the fall time.
const FALL_TIME_SETTING: u32 = 0x011d_f72c;
/// `Animation` call without arguments (`004974a0`).
/// Offset of the object `0059bb30` is called on in the char controller.
const CONTROLLER_LAND_SOUND_OFFSET: u32 = 0x410;
/// `ImpactMixer::PlayJumpLand` (cdecl: actor, sound).
const IMPACT_MIXER_PLAY_JUMP_LAND: u32 = 0x0083_91b0;
/// `Animation::SpecialIdleDonePlaying`.
/// `Animation::SpecialIdlePlaying`.
/// `Animation::SpecialIdleFree` (two flags).
/// `Animation::GroupLoaded`.
const ANIMATION_GROUP_LOADED: u32 = 0x0049_4710;
/// Animation accessor (`00498cf0`).
const ANIMATION_CURRENT_BLEND_SEQUENCE: u32 = 0x0049_8cf0;
/// `1.0` (`double`).
const ONE_DOUBLE: u32 = 0x0101_2070;
/// Third entry word of the group table: how the group's sequence is used
/// (`+8`), indexed by group number times `0x24`.
const ANIM_GROUP_TABLE_MODE: u32 = 0x0119_77e0;

/// The "slot mode" word of an animation group number (which animation slot
/// the group plays in).
fn group_mode(e: &Engine, number: u32) -> u32 {
    e.mem
        .u32(ANIM_GROUP_TABLE_MODE.wrapping_add(number.wrapping_mul(0x24)))
}

/// The "kind" word of an animation group number.
fn group_kind(e: &Engine, number: u32) -> u32 {
    e.mem
        .u32(ANIM_GROUP_TABLE_KIND.wrapping_add(number.wrapping_mul(0x24)))
}

/// The animation group number of an animation sequence
/// (`005f2420(Animation::ZeroGlobalTransform(sequence))`).
fn sequence_group_number(e: &mut Engine, sequence: Ptr) -> u32 {
    let transform = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0048_f7f0,
        crate::animation::anim_object::sequence_group(e, crate::word_as(sequence))
    ))
    .ptr::<()>();
    typed_call!(
        animation::FAMILY,
        0x005f_2420,
        animation::anim_group::kind(e, transform)
    )
    .into_ret()
    .u32()
}

/// The sequence the process currently plays (`HighProcess::GetAnimActionAnimSeq`
/// through virtual slot `0x3e8`).
fn process_sequence(e: &mut Engine, this: Ptr<Actor>) -> Ptr {
    let process = e.get(this, Actor::pCurrentProcess);
    e.vcall(process.addr(), PROCESS_SLOT_ANIM_SEQUENCE, &args![])
        .ptr()
}

fn set_anim_action(e: &mut Engine, this: Ptr<Actor>, action: u32, sequence: Ptr) {
    engine_core::typed_call!(
        FAMILY,
        0x008a_73e0,
        super::actor_packages::set_anim_action(
            e,
            crate::word_as(this),
            crate::word_as(action),
            crate::word_as(sequence)
        )
    );
}

/// `true` when either `Actor::Test8BA3E0` or `Actor::Test8BA410` is set.
fn in_special_state(e: &mut Engine, this: Ptr<Actor>) -> bool {
    typed_call!(
        FAMILY,
        0x008b_a3e0,
        super::actor_step::back_pack_test(e, word_as(this))
    )
    .into_ret()
    .bool()
        || typed_call!(
            FAMILY,
            0x008b_a410,
            super::actor_step::power_armor_test(e, word_as(this))
        )
        .into_ret()
        .bool()
}

/// `PickBestAnimation(AnimGroup(selector_a, selector_b, group_type, special), 0)`.
fn compose_group(
    e: &mut Engine,
    animation: Ptr,
    selector_a: u32,
    selector_b: u32,
    group_type: u32,
    special: bool,
) -> u16 {
    let composed = typed_call!(
        animation::FAMILY,
        0x005f_2370,
        animation::anim_group::pack(
            e,
            word_as(selector_a),
            word_as(selector_b),
            word_as(group_type),
            word_as(u32::from(special))
        )
    )
    .into_ret()
    .u16();
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0049_5740,
        crate::animation::anim_object::pick_best_animation(
            e,
            crate::word_as(animation),
            crate::word_as(u32::from(composed)),
            0u8
        )
    )
}

/// Group `(group & 0xff00) | low` (the movement group of another speed).
fn movement_group(group: u16, low: u16) -> u16 {
    (group & 0xff00) | low
}

/// For a running actor, a movement group is mapped to the run (`|7`) or walk
/// (`|3`) variant (tables at `0x897848` / `0x89787c`: types 4, 5, 6 and 11 to
/// 14 walk, 8 to 10 run, 7 unchanged).
fn running_variant(e: &mut Engine, group: u16) -> u16 {
    let group_type = typed_call!(
        animation::FAMILY,
        0x005f_2440,
        animation::anim_group::type_of(e, word_as(u32::from(group)))
    )
    .into_ret()
    .u32();
    match group_type {
        4..=6 | 0xb..=0xe => movement_group(group, 3),
        8..=0xa => movement_group(group, 7),
        _ => group,
    }
}

/// Plays the biped/animation pairs of the actor (and for the player its
/// first-person pair) through process slot `0x1cc`.
fn force_weapon_drawn_pairs(
    e: &mut Engine,
    this: Ptr<Actor>,
    animation: Ptr,
    biped: u32,
    drawn: u32,
) {
    let player = player(e);
    let mut current_animation = animation;
    let mut current_biped = biped;
    let mut count = if this == player { 2 } else { 1 };
    while count != 0 {
        if this == player && count == 1 {
            current_animation = typed_call!(
                game_update::FAMILY,
                0x0095_0a60,
                game_update::player_steps::animation(e, word_as(player), word_as(1u32))
            )
            .into_ret()
            .ptr();
            current_biped = engine_core::typed_call!(FAMILY, 0x0095_0b00, super::methods::player_character_get_biped(e, crate::word_as(player), 1u8); words player, 1u32);
        }
        let process = e.get(this, Actor::pCurrentProcess);
        e.vcall(
            process.addr(),
            PROCESS_SLOT_FORCE_WEAPON_DRAWN,
            &args![drawn, current_biped, current_animation, this],
        );
        count -= 1;
    }
}

fn process_of(e: &Engine, this: Ptr<Actor>) -> Ptr {
    e.get(this, Actor::pCurrentProcess)
}

/// The check `Actor::PickAnimations` makes first on the actor's animation and
/// then, for the player, on the first-person animation: if the animation's
/// attack sequence (slot 4) disagrees with the actor about moving and its
/// group differs from the group `Actor::GetAnimGroup` would pick now, the
/// slot is blended out; or when that sequence plays a group of type `0x4a` or
/// `0x4d` with no automatic shot delay it is blended out.
/// `group_animation` is the animation `GetAnimGroup` gets (null for the
/// actor's own).
///
/// With no sequence in slot 4 the exe still asks about the looping group and, for a group of type
/// `0x4a` or `0x4d` with no shot delay, reads the null sequence's state.
fn blend_out_mismatched_attack(
    e: &mut Engine,
    this: Ptr<Actor>,
    animation: Ptr,
    group_animation: Ptr,
) {
    let sequence = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0049_1040,
        crate::animation::anim_object::current_sequence_of_group(
            e,
            crate::word_as(animation),
            4u32
        )
    ))
    .ptr::<()>();
    let mut check_looping_group = true;
    if !sequence.is_null() {
        let transform = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0048_f7f0,
            crate::animation::anim_object::sequence_group(e, crate::word_as(sequence))
        ))
        .ptr::<()>();
        let group_moves = typed_call!(
            animation::FAMILY,
            0x005f_23a0,
            animation::anim_group::movement(e, transform)
        )
        .into_ret()
        .u32()
            == 1;
        let actor_moves = typed_call!(
            game_update::FAMILY,
            0x0049_97b0,
            game_update::readers::is_walking(e, word_as(this))
        )
        .into_ret()
        .u8();
        if u8::from(group_moves) != actor_moves
            && typed_call!(
                FAMILY,
                0x0080_41a0,
                super::actor_frame::generic_location(e, sequence)
            )
            .into_ret()
            .u32()
                == 1
        {
            let transform = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::animation::FAMILY,
                0x0048_f7f0,
                crate::animation::anim_object::sequence_group(e, crate::word_as(sequence))
            ))
            .ptr::<()>();
            if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0049_37c0,
                crate::forms::methods::tes_anim_group_is_aim_action(e, crate::word_as(transform))
            ))
            .bool()
            {
                let playing = typed_call!(
                    extra_data::FAMILY,
                    0x0043_01b0,
                    extra_data::objects::sequence_word(e, word_as(animation), word_as(4u32))
                )
                .into_ret()
                .u16();
                let number = sequence_group_number(e, sequence);
                let picked = typed_call!(
                    FAMILY,
                    0x0089_7910,
                    actor_get_anim_group(e, this, number, 0, 0, group_animation)
                )
                .into_ret()
                .u16();
                if playing != picked {
                    engine_core::typed_call!(
                        crate::animation::FAMILY,
                        0x0049_94f0,
                        crate::animation::clear::blend_out(
                            e,
                            crate::word_as(animation),
                            crate::word_as(4u32),
                            0u8
                        )
                    );
                }
                check_looping_group = false;
            }
        }
    }
    if check_looping_group {
        let first = typed_call!(
            extra_data::FAMILY,
            0x0043_01b0,
            extra_data::objects::sequence_word(e, word_as(animation), word_as(4u32))
        )
        .into_ret()
        .u16();
        let mut matches = typed_call!(
            animation::FAMILY,
            0x005f_2440,
            animation::anim_group::type_of(e, word_as(u32::from(first)))
        )
        .into_ret()
        .u32()
            == 0x4a;
        if !matches {
            let second = typed_call!(
                extra_data::FAMILY,
                0x0043_01b0,
                extra_data::objects::sequence_word(e, word_as(animation), word_as(4u32))
            )
            .into_ret()
            .u16();
            matches = typed_call!(
                animation::FAMILY,
                0x005f_2440,
                animation::anim_group::type_of(e, word_as(u32::from(second)))
            )
            .into_ret()
            .u32()
                == 0x4d;
        }
        if matches {
            let process = process_of(e, this);
            let shot_delay = e
                .vcall(process.addr(), PROCESS_SLOT_AUTOMATIC_SHOT_DELAY, &args![])
                .f32() as f64;
            if shot_delay == 0.0
                && typed_call!(
                    FAMILY,
                    0x0080_41a0,
                    super::actor_frame::generic_location(e, sequence)
                )
                .into_ret()
                .u32()
                    == 1
            {
                engine_core::typed_call!(
                    crate::animation::FAMILY,
                    0x0049_94f0,
                    crate::animation::clear::blend_out(
                        e,
                        crate::word_as(animation),
                        crate::word_as(4u32),
                        0u8
                    )
                );
            }
        }
    }
}

// Typed from 00895110
pub fn actor_pick_animations(e: &mut Engine, this: Ptr<Actor>, arg_2: f32, arg_3: f32) {
    let player = player(e);
    if e.vcall(this.addr(), ACTOR_SLOT_22C, &args![0u32]).bool() {
        return;
    }
    if e.vcall(this.addr(), ACTOR_SLOT_230, &args![]).bool() {
        return;
    }
    if this == player
        && !typed_call!(
            game_update::FAMILY,
            0x004e_af60,
            game_update::readers::third_person(e, word_as(player))
        )
        .into_ret()
        .bool()
    {
        e.call(DEBUG_PRINT, &args![FIRST_PERSON_MESSAGE]);
        return;
    }
    let animation = e
        .vcall(this.addr(), ACTOR_SLOT_GET_ANIMATION, &args![])
        .ptr::<()>();
    let controller = typed_call!(
        FAMILY,
        0x0093_06d0,
        super::mobile_object::char_controller(e, word_as(this))
    )
    .into_ret()
    .ptr::<()>();
    if animation.is_null() || process_of(e, this).is_null() || controller.is_null() {
        return;
    }
    let process = process_of(e, this);
    if typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process)) == 0 {
        typed_call!(
            dispatch::FAMILY,
            0x0048_3710,
            dispatch::refs::nothing_1(e, word_as(process))
        );
    }

    blend_out_mismatched_attack(e, this, animation, Ptr::NULL);
    if this == player {
        let player_animation = typed_call!(
            game_update::FAMILY,
            0x0095_0a60,
            game_update::player_steps::animation(e, word_as(player), word_as(1u32))
        )
        .into_ret()
        .ptr::<()>();
        blend_out_mismatched_attack(e, this, player_animation, player_animation);
    }

    let mut speed_scale = 1.0f32;
    let mut move_speed = 0.0f32;
    let is_special = typed_call!(
        FAMILY,
        0x008a_6970,
        actor_packages::is_weapon_out(e, this.cast())
    ) != 0;
    let mut group_type = 0u32;
    let mut selector_a = 0u32;
    let mut selector_b = 0u32;
    let mut new_action: i32 = -1;
    let slot1_sequence = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0049_1040,
        crate::animation::anim_object::current_sequence_of_group(
            e,
            crate::word_as(animation),
            1u32
        )
    ))
    .ptr::<()>();
    let biped = e.vcall(this.addr(), ACTOR_SLOT_1E8, &args![]).u32();
    let process = process_of(e, this);
    let weapon_item = e
        .vcall(process.addr(), PROCESS_SLOT_CURRENT_WEAPON, &args![])
        .ptr::<()>();
    let weapon_form = if weapon_item.is_null() {
        Ptr::NULL
    } else {
        entry_form(e, weapon_item)
    };
    let flags = typed_call!(
        FAMILY,
        0x0088_46e0,
        super::actor_frame::mover_flags(e, word_as(this))
    )
    .into_ret()
    .u16();
    let process = process_of(e, this);
    let mut queued_action = e
        .vcall(process.addr(), PROCESS_SLOT_QUEUED_ACTION, &args![])
        .i32();
    let process = process_of(e, this);
    let sit_state = e
        .vcall(process.addr(), PROCESS_SLOT_SIT_SLEEP_STATE, &args![])
        .i32();
    let process = process_of(e, this);
    let furniture = e
        .vcall(process.addr(), PROCESS_SLOT_FURNITURE_MARKER, &args![])
        .ptr::<()>();

    if queued_action != -1 {
        let mut switch_taken = false;
        let process = process_of(e, this);
        if e.vcall(process.addr(), PROCESS_SLOT_ANIM_SEQUENCE, &args![])
            .u32()
            != 0
        {
            let sequence = process_sequence(e, this);
            if typed_call!(
                FAMILY,
                0x0080_41a0,
                super::actor_frame::generic_location(e, sequence)
            )
            .into_ret()
            .u32()
                != 0
            {
                switch_taken = true;
                match queued_action as u32 {
                    0x11 => {
                        let sequence = process_sequence(e, this);
                        let number = sequence_group_number(e, sequence);
                        let process = process_of(e, this);
                        if is_special
                            && !e
                                .vcall(process.addr(), PROCESS_SLOT_WEAPON_DRAWN, &args![])
                                .bool()
                            && !weapon_form.is_null()
                            && !weapon_item.is_null()
                        {
                            let mod_active = e
                                .call(ITEM_CHANGE_HAS_MOD_EFFECT_ACTIVE, &args![weapon_item, 2u32])
                                .u8();
                            e.vcall(
                                this.addr(),
                                ACTOR_SLOT_3EC,
                                &args![weapon_form, 0u32, u32::from(mod_active), 1u32],
                            );
                            new_action = -1;
                            set_anim_action(e, this, 0xffff_ffff, Ptr::NULL);
                        } else if number as i32 <= 0xb0 {
                            let loop_time = e
                                .call(ANIM_GROUP_IS_JUMPING_LOOP_ANIM, &args![animation, sequence])
                                .f32() as f64;
                            let transform =
                                engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                                    crate::animation::FAMILY,
                                    0x0048_f7f0,
                                    crate::animation::anim_object::sequence_group(
                                        e,
                                        crate::word_as(sequence)
                                    )
                                ))
                                .ptr::<()>();
                            let time = typed_call!(
                                animation::FAMILY,
                                0x005f_3780,
                                animation::anim_group::time_at(e, transform, 1u32)
                            )
                            .into_ret()
                            .f32() as f64;
                            if time <= loop_time
                                && (!weapon_form.is_null() || !e.missing_anim_form_guard)
                            {
                                let mod_active = e
                                    .call(
                                        ITEM_CHANGE_HAS_MOD_EFFECT_ACTIVE,
                                        &args![weapon_item, 2u32],
                                    )
                                    .u8();
                                let land_group =
                                    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                                        crate::forms::FAMILY,
                                        0x0051_e2a0,
                                        crate::forms::fallout_shared::weapon_byte_plus_b1(
                                            e,
                                            crate::word_as(weapon_form),
                                            crate::word_as(u32::from(mod_active))
                                        )
                                    ))
                                    .u32();
                                let group = typed_call!(
                                    FAMILY,
                                    0x0089_7910,
                                    actor_get_anim_group(e, this, land_group, 0, 0, Ptr::NULL)
                                )
                                .into_ret()
                                .u16();
                                if typed_call!(
                                    animation::FAMILY,
                                    0x005f_2440,
                                    animation::anim_group::type_of(e, word_as(u32::from(group)))
                                )
                                .into_ret()
                                .u32()
                                    == land_group
                                {
                                    let own_animation = e
                                        .vcall(this.addr(), ACTOR_SLOT_GET_ANIMATION, &args![])
                                        .ptr::<()>();
                                    engine_core::typed_call!(
                                        crate::animation::FAMILY,
                                        0x0049_4740,
                                        crate::animation::anim_object::play_group(
                                            e,
                                            crate::word_as(own_animation),
                                            crate::word_as(u32::from(group)),
                                            crate::word_as(1u32),
                                            crate::word_as(0xffff_ffffu32),
                                            crate::word_as(0xffff_ffffu32)
                                        )
                                    );
                                    if this == player {
                                        e.vcall(
                                            player.addr(),
                                            ACTOR_SLOT_4B0,
                                            &args![u32::from(group), 1u32],
                                        );
                                    }
                                }
                                new_action = 0x11;
                                let attack_sequence =
                                    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                                        crate::animation::FAMILY,
                                        0x0049_1040,
                                        crate::animation::anim_object::current_sequence_of_group(
                                            e,
                                            crate::word_as(animation),
                                            4u32
                                        )
                                    ))
                                    .ptr::<()>();
                                set_anim_action(e, this, 0x11, attack_sequence);
                            }
                        } else if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                            crate::interface::FAMILY,
                            0x0070_f490,
                            crate::interface::interface_manager::fn_0070f490(
                                e,
                                crate::word_as(animation),
                                crate::word_as(4u32)
                            )
                        ))
                        .i32()
                            == 1
                        {
                            let process = process_of(e, this);
                            e.vcall(process.addr(), PROCESS_SLOT_614, &args![0x4_0000u32]);
                        }
                    }
                    5 => {
                        let mut wanted_state = 2;
                        let sequence = process_sequence(e, this);
                        let number = sequence_group_number(e, sequence);
                        let kind = group_kind(e, number);
                        let applies = match kind {
                            7 => true,
                            8 => {
                                wanted_state = 1;
                                true
                            }
                            _ => false,
                        };
                        if applies
                            && engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                                crate::interface::FAMILY,
                                0x0070_f490,
                                crate::interface::interface_manager::fn_0070f490(
                                    e,
                                    crate::word_as(animation),
                                    crate::word_as(4u32)
                                )
                            ))
                            .i32()
                                == wanted_state
                        {
                            if !weapon_form.is_null()
                                && !typed_call!(
                                    game_update::FAMILY,
                                    0x0064_50c0,
                                    game_update::readers::is_melee(e, word_as(weapon_form))
                                )
                                .into_ret()
                                .bool()
                            {
                                let process = process_of(e, this);
                                e.vcall(process.addr(), PROCESS_SLOT_614, &args![1u32]);
                            }
                            if typed_call!(
                                FAMILY,
                                0x0089_4900,
                                super::actor_steps::is_attacking(e, word_as(this))
                            )
                            .into_ret()
                            .bool()
                            {
                                let sequence = process_sequence(e, this);
                                set_anim_action(e, this, 6, sequence);
                            }
                        }
                    }
                    6 => {
                        let mut wanted_state = 3;
                        let sequence = process_sequence(e, this);
                        let number = sequence_group_number(e, sequence);
                        let kind = group_kind(e, number);
                        let applies = match kind {
                            7 => true,
                            8 => {
                                wanted_state = 2;
                                true
                            }
                            _ => false,
                        };
                        if applies
                            && engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                                crate::interface::FAMILY,
                                0x0070_f490,
                                crate::interface::interface_manager::fn_0070f490(
                                    e,
                                    crate::word_as(animation),
                                    crate::word_as(4u32)
                                )
                            ))
                            .i32()
                                == wanted_state
                        {
                            if !weapon_form.is_null()
                                && !typed_call!(
                                    game_update::FAMILY,
                                    0x0064_50c0,
                                    game_update::readers::is_melee(e, word_as(weapon_form))
                                )
                                .into_ret()
                                .bool()
                            {
                                force_weapon_drawn_pairs(e, this, animation, biped, 1);
                            }
                            if typed_call!(
                                FAMILY,
                                0x0089_4900,
                                super::actor_steps::is_attacking(e, word_as(this))
                            )
                            .into_ret()
                            .bool()
                            {
                                let sequence = process_sequence(e, this);
                                set_anim_action(e, this, 4, sequence);
                            }
                        }
                    }
                    2 => {
                        let sequence = process_sequence(e, this);
                        let number = sequence_group_number(e, sequence);
                        let mode = group_mode(e, number);
                        if mode == 2 {
                            if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                                crate::interface::FAMILY,
                                0x0070_f490,
                                crate::interface::interface_manager::fn_0070f490(
                                    e,
                                    crate::word_as(animation),
                                    crate::word_as(2u32)
                                )
                            ))
                            .i32()
                                == 1
                            {
                                let group = typed_call!(
                                    extra_data::FAMILY,
                                    0x0043_01b0,
                                    extra_data::objects::sequence_word(
                                        e,
                                        word_as(animation),
                                        word_as(2u32)
                                    )
                                )
                                .into_ret()
                                .u16();
                                let group_type_of = typed_call!(
                                    animation::FAMILY,
                                    0x005f_2440,
                                    animation::anim_group::type_of(e, word_as(u32::from(group)))
                                )
                                .into_ret()
                                .u32();
                                let kind = group_kind(e, group_type_of) as i32;
                                if (5..=6).contains(&kind) {
                                    release_cast_if_casting(e, this);
                                    let sequence = process_sequence(e, this);
                                    set_anim_action(e, this, 4, sequence);
                                }
                            }
                        } else if mode == 4 {
                            queued_action_2_mode_4(e, this, animation, weapon_form);
                        }
                    }
                    3 => {
                        let sequence = process_sequence(e, this);
                        let number = sequence_group_number(e, sequence);
                        if group_mode(e, number) == 4 && !weapon_form.is_null() {
                            let sequence = process_sequence(e, this);
                            let number = sequence_group_number(e, sequence);
                            if group_kind(e, number) != 1
                                && engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                                    crate::interface::FAMILY,
                                    0x0070_f490,
                                    crate::interface::interface_manager::fn_0070f490(
                                        e,
                                        crate::word_as(animation),
                                        crate::word_as(4u32)
                                    )
                                ))
                                .i32()
                                    == 2
                            {
                                let process = process_of(e, this);
                                e.vcall(process.addr(), PROCESS_SLOT_614, &args![0x2_0000u32]);
                                let sequence = process_sequence(e, this);
                                set_anim_action(e, this, 4, sequence);
                            }
                        }
                    }
                    0 | 1 => {
                        queued_action_draw_or_sheathe(
                            e,
                            this,
                            animation,
                            biped,
                            weapon_form,
                            weapon_item,
                            queued_action,
                        );
                    }
                    0xc => {
                        if sit_state == 0 {
                            let state = engine_core::typed_call!(crate::dispatch::FAMILY, 0x005c_0880, crate::dispatch::forward::tesscriptfunctions_forward_to_member_controller_part_value(e, crate::word_as(controller)));
                            if state == 1 {
                                set_anim_action(e, this, 0xffff_ffff, Ptr::NULL);
                            } else if state == 2 && !slot1_sequence.is_null() {
                                let transform =
                                    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                                        crate::animation::FAMILY,
                                        0x0048_f7f0,
                                        crate::animation::anim_object::sequence_group(
                                            e,
                                            crate::word_as(slot1_sequence)
                                        )
                                    ))
                                    .ptr::<()>();
                                if engine_core::typed_call!(
                                    crate::forms::FAMILY,
                                    0x005f_4d60,
                                    crate::forms::run_005e::challenge_group_1(
                                        e,
                                        crate::word_as(transform)
                                    )
                                ) {
                                    set_anim_action(e, this, 0xffff_ffff, Ptr::NULL);
                                }
                            }
                        }
                    }
                    0xb => {
                        move_speed = to_float(typed_call!(
                            FAMILY,
                            0x0088_4dc0,
                            actor_p2_speed::walk_speed(e, this.cast())
                        ));
                    }
                    _ => {}
                }
            }
        }
        if !switch_taken {
            let slot2 = engine_core::typed_call!(
                crate::animation::FAMILY,
                0x0049_1040,
                crate::animation::anim_object::current_sequence_of_group(
                    e,
                    crate::word_as(animation),
                    2u32
                )
            )
            .addr();
            if slot2 != 0 {
                let group = typed_call!(
                    extra_data::FAMILY,
                    0x0043_01b0,
                    extra_data::objects::sequence_word(e, word_as(animation), word_as(2u32))
                )
                .into_ret()
                .u16();
                if typed_call!(
                    animation::FAMILY,
                    0x005f_2440,
                    animation::anim_group::type_of(e, word_as(u32::from(group)))
                )
                .into_ret()
                .u32()
                    == 0xaa
                {
                    new_action = 7;
                    let sequence = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        crate::animation::FAMILY,
                        0x0049_1040,
                        crate::animation::anim_object::current_sequence_of_group(
                            e,
                            crate::word_as(animation),
                            2u32
                        )
                    ))
                    .ptr::<()>();
                    set_anim_action(e, this, new_action as u32, sequence);
                }
            }
            if !weapon_form.is_null()
                && !typed_call!(FAMILY, 0x0089_7890, fn_00897890(e, weapon_form))
                && queued_action == 9
            {
                let sequence = process_sequence(e, this);
                let number = sequence_group_number(e, sequence);
                if typed_call!(
                    animation::FAMILY,
                    0x005f_2700,
                    animation::anim_group::is_reload_type(e, word_as(number))
                )
                .into_ret()
                .bool()
                {
                    let process = process_of(e, this);
                    let condition = e
                        .vcall(process.addr(), PROCESS_SLOT_368, &args![this])
                        .u32();
                    let chance = { let arg0 = condition; engine_core::typed_call!(crate::forms::FAMILY, 0x0064_77e0, crate::forms::impact_records::jam_multipliers(e, crate::word_as(arg0)); registers arg0) }.f32() as f64;
                    let zero: f64 = e.global(ZERO_DOUBLE);
                    if chance > zero {
                        let chance = { let arg0 = condition; engine_core::typed_call!(crate::forms::FAMILY, 0x0064_77e0, crate::forms::impact_records::jam_multipliers(e, crate::word_as(arg0)); registers arg0) }.f32();
                        if engine_core::typed_call!(
                            crate::scene::FAMILY,
                            0x004d_ff00,
                            crate::scene::unplaced_a_004::random_chance(e, crate::word_as(chance))
                        ) {
                            let attack_group =
                                engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                                    crate::forms::FAMILY,
                                    0x0051_e2a0,
                                    crate::forms::fallout_shared::weapon_byte_plus_b1(
                                        e,
                                        crate::word_as(weapon_form),
                                        0u8
                                    )
                                ))
                                .u32()
                                .wrapping_add(0x17);
                            let group = typed_call!(
                                FAMILY,
                                0x0089_7910,
                                actor_get_anim_group(e, this, attack_group, 0, 0, Ptr::NULL)
                            )
                            .into_ret()
                            .u16();
                            if typed_call!(
                                animation::FAMILY,
                                0x005f_2440,
                                animation::anim_group::type_of(e, word_as(u32::from(group)))
                            )
                            .into_ret()
                            .u32()
                                == attack_group
                            {
                                new_action = 9;
                                typed_call!(
                                    FAMILY,
                                    0x008b_28c0,
                                    actor_dialogue::play_anim_group(
                                        e,
                                        this.cast(),
                                        attack_group,
                                        animation
                                    )
                                );
                                let sequence =
                                    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                                        crate::animation::FAMILY,
                                        0x0049_1040,
                                        crate::animation::anim_object::current_sequence_of_group(
                                            e,
                                            crate::word_as(animation),
                                            4u32
                                        )
                                    ))
                                    .ptr::<()>();
                                set_anim_action(e, this, 9, sequence);
                                e.vcall(
                                    this.addr(),
                                    ACTOR_SLOT_4B0,
                                    &args![u32::from(group), 1u32],
                                );
                            }
                        }
                    }
                }
            }
            if new_action == -1 {
                set_anim_action(e, this, 0xffff_ffff, Ptr::NULL);
            }
        }
    }

    // Nothing was started by the queued action.
    if new_action == -1 {
        if sit_state == 0 {
            if matches!(queued_action, -1 | 2 | 4 | 0xc) {
                let state = engine_core::typed_call!(crate::dispatch::FAMILY, 0x005c_0880, crate::dispatch::forward::tesscriptfunctions_forward_to_member_controller_part_value(e, crate::word_as(controller)));
                if state == 0 {
                    if !slot1_sequence.is_null() {
                        let transform =
                            engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                                crate::animation::FAMILY,
                                0x0048_f7f0,
                                crate::animation::anim_object::sequence_group(
                                    e,
                                    crate::word_as(slot1_sequence)
                                )
                            ))
                            .ptr::<()>();
                        let looping = engine_core::typed_call!(
                            crate::forms::FAMILY,
                            0x005f_4d60,
                            crate::forms::run_005e::challenge_group_1(e, crate::word_as(transform))
                        );
                        let landing = looping || {
                            let transform =
                                engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                                    crate::animation::FAMILY,
                                    0x0048_f7f0,
                                    crate::animation::anim_object::sequence_group(
                                        e,
                                        crate::word_as(slot1_sequence)
                                    )
                                ))
                                .ptr::<()>();
                            typed_call!(
                                animation::FAMILY,
                                0x005f_2420,
                                animation::anim_group::kind(e, transform)
                            )
                            .into_ret()
                            .u32()
                                == 0xe3
                        };
                        if landing {
                            queued_action = -1;
                            new_action = 0xc;
                            group_type = if flags & 1 != 0 {
                                0xf1
                            } else if flags & 2 != 0 {
                                0xf2
                            } else if flags & 4 != 0 {
                                0xf3
                            } else if flags & 8 != 0 {
                                0xf4
                            } else {
                                0xe5
                            };
                            engine_core::typed_call!(
                                crate::animation::FAMILY,
                                0x0049_74a0,
                                crate::animation::idle_save::skip_next_blend(
                                    e,
                                    crate::word_as(animation)
                                )
                            );
                            let landing_sound = crate::forms::unplaced_a_005::read_word_24(
                                e,
                                controller.byte_add(CONTROLLER_LAND_SOUND_OFFSET),
                            );
                            engine_core::typed_call!(
                                crate::audio::FAMILY,
                                0x0083_91b0,
                                crate::audio::impactmixer::impact_mixer_play_jump_land(
                                    e,
                                    crate::word_as(this),
                                    crate::word_as(landing_sound)
                                )
                            );
                        }
                    }
                } else if state == 1 {
                    group_type = 0xe4;
                } else if state == 2 {
                    let fall_time = typed_call!(
                        FAMILY,
                        0x0088_b0f0,
                        super::actor_steps::float_548(e, controller)
                    )
                    .into_ret()
                    .f32() as f64;
                    let pointer = typed_call!(
                        game_update::FAMILY,
                        0x0040_3e20,
                        game_update::readers::setting_float(e, FALL_TIME_SETTING)
                    )
                    .into_ret()
                    .u32();
                    let threshold = e.mem.f32(pointer) as f64;
                    if threshold < fall_time {
                        group_type = 0xe4;
                    } else if !slot1_sequence.is_null() {
                        let transform =
                            engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                                crate::animation::FAMILY,
                                0x0048_f7f0,
                                crate::animation::anim_object::sequence_group(
                                    e,
                                    crate::word_as(slot1_sequence)
                                )
                            ))
                            .ptr::<()>();
                        if engine_core::typed_call!(
                            crate::forms::FAMILY,
                            0x005f_4d60,
                            crate::forms::run_005e::challenge_group_1(e, crate::word_as(transform))
                        ) {
                            group_type = 0xe4;
                        }
                    }
                }
            }
            if is_special {
                let process = process_of(e, this);
                if !e
                    .vcall(process.addr(), PROCESS_SLOT_WEAPON_DRAWN, &args![])
                    .bool()
                    && queued_action == -1
                    && typed_call!(
                        FAMILY,
                        0x0088_43a0,
                        actor_core_packages::can_move(e, this.cast())
                    )
                {
                    if !engine_core::typed_call!(
                        crate::animation::FAMILY,
                        0x0049_85f0,
                        crate::animation::special::special_idle_done_playing(
                            e,
                            crate::word_as(animation)
                        )
                    ) {
                        engine_core::typed_call!(
                            crate::animation::FAMILY,
                            0x0049_8910,
                            crate::animation::special::special_idle_free(
                                e,
                                crate::word_as(animation),
                                1u8,
                                1u8
                            )
                        );
                    }
                    group_type = 0x18;
                    new_action = 0;
                }
            }
        }
        if !is_special {
            let process = process_of(e, this);
            if e.vcall(process.addr(), PROCESS_SLOT_WEAPON_DRAWN, &args![])
                .bool()
                && queued_action == -1
                && !e.vcall(this.addr(), ACTOR_SLOT_234, &args![]).bool()
                && !e.vcall(this.addr(), ACTOR_SLOT_22C, &args![0u32]).bool()
                && !e.vcall(this.addr(), ACTOR_SLOT_230, &args![]).bool()
                && !engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0043_7bf0,
                    crate::cell_refs::methods::extradataobjects_test_reference_kind_2(
                        e,
                        crate::word_as(this)
                    )
                )
                && !engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0043_7bd0,
                    crate::cell_refs::methods::extradataobjects_test_reference_kind(
                        e,
                        crate::word_as(this)
                    )
                )
            {
                group_type = 0x19;
                new_action = 1;
            }
        }
    }

    // The second selector (from the weapon).
    let running = e.vcall(this.addr(), ACTOR_SLOT_RUNNING, &args![]).u32() != 0;
    let process = process_of(e, this);
    let weapon_selector_applies = (!running
        && (is_special
            || typed_call!(
                ai_queries::FAMILY,
                0x0049_3bb0,
                ai_queries::queries::byte_at_104(e, word_as(this))
            )
            .into_ret()
            .bool()))
        || e.vcall(process.addr(), PROCESS_SLOT_WEAPON_DRAWN, &args![])
            .bool()
        || new_action == 0
        || new_action == 1;
    if weapon_selector_applies {
        if weapon_item.is_null() {
            selector_b = 1;
        } else {
            let form = entry_form(e, weapon_item);
            let weapon_type = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_6390,
                crate::cell_refs::methods::modelloader_get_current_weapon(e, crate::word_as(form))
            ))
            .u32();
            selector_b = e
                .mem
                .u32(WEAPON_TYPE_ANIM_TABLE.wrapping_add(weapon_type.wrapping_mul(4)));
        }
    }
    if flags & 0x800 != 0 {
        selector_a = 2;
    } else if flags & 0x2000 != 0 {
        selector_a = 3;
    } else if flags & 0x400 != 0 {
        selector_a = 1;
    }

    if group_type == 0 {
        match sit_state {
            3 | 8 => {
                if engine_core::typed_call!(
                    crate::animation::FAMILY,
                    0x0049_85b0,
                    crate::animation::special::special_idle_playing(e, crate::word_as(animation))
                ) || engine_core::typed_call!(
                    crate::animation::FAMILY,
                    0x0049_85f0,
                    crate::animation::special::special_idle_done_playing(
                        e,
                        crate::word_as(animation)
                    )
                ) {
                    let small = furniture.is_null() || e.mem.u8(furniture.addr() + 0xe) <= 0x14;
                    if small {
                        group_type = 1;
                    }
                }
            }
            4 | 5 | 9 | 10 => {
                let mut skip = false;
                if this == player {
                    let player_animation = typed_call!(
                        game_update::FAMILY,
                        0x0095_0a60,
                        game_update::player_steps::animation(e, word_as(player), word_as(1u32))
                    )
                    .into_ret()
                    .ptr::<()>();
                    let list = player_animation.byte_add(0x128);
                    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, list)) != 0 {
                        skip = true;
                    }
                }
                if !skip {
                    let small = furniture.is_null() || e.mem.u8(furniture.addr() + 0xe) <= 0x14;
                    if small {
                        group_type = 1;
                    }
                }
            }
            _ => {}
        }
        speed_scale = arg_2;
        if flags & 0xf != 0 {
            if flags & 0x200 != 0 {
                if flags & 1 != 0 {
                    group_type = 7;
                } else if flags & 2 != 0 {
                    group_type = 8;
                } else if flags & 4 != 0 {
                    group_type = 9;
                } else if flags & 8 != 0 {
                    group_type = 0xa;
                }
                move_speed = if e.vcall(this.addr(), ACTOR_SLOT_RUNNING, &args![]).u32() == 0 {
                    to_float(typed_call!(
                        FAMILY,
                        0x0088_4dc0,
                        actor_p2_speed::walk_speed(e, this.cast())
                    ))
                } else {
                    to_float(typed_call!(
                        FAMILY,
                        0x0088_4eb0,
                        actor_p2_speed::run_speed(e, this.cast())
                    ))
                };
            } else if flags & 0xff00 != 0 {
                if flags & 1 != 0 {
                    group_type = 3;
                } else if flags & 2 != 0 {
                    group_type = 4;
                } else if flags & 4 != 0 {
                    group_type = 5;
                } else if flags & 8 != 0 {
                    group_type = 6;
                }
                move_speed = to_float(typed_call!(
                    FAMILY,
                    0x0088_4dc0,
                    actor_p2_speed::walk_speed(e, this.cast())
                ));
            }
        } else if flags & 0x10 != 0 {
            group_type = 0xf;
        } else if flags & 0x20 != 0 {
            group_type = 0x10;
        }
    } else if group_type == 0xe4 && flags & 0xf != 0 {
        if flags & 1 != 0 {
            group_type = 0xec;
        } else if flags & 2 != 0 {
            group_type = 0xed;
        } else if flags & 4 != 0 {
            group_type = 0xee;
        } else if flags & 8 != 0 {
            group_type = 0xef;
        }
    }

    if new_action != -1 && queued_action != -1 {
        return;
    }
    let one: f64 = e.global(ONE_DOUBLE);
    if (move_speed as f64) < one
        && (3..=0x10).contains(&(group_type as i32))
        && group_type != 0xf
        && group_type != 0x10
    {
        if this == player {
            e.vcall(player.addr(), PLAYER_SLOT_358, &args![]);
        }
        group_type = 0;
    }

    let special = in_special_state(e, this);
    let mut picked = compose_group(e, animation, selector_a, selector_b, group_type, special);
    let picked_type = typed_call!(
        animation::FAMILY,
        0x005f_2440,
        animation::anim_group::type_of(e, word_as(u32::from(picked)))
    )
    .into_ret()
    .u32();
    if new_action != -1 && group_type != picked_type {
        if new_action == 1 {
            let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this))
                .into_ret()
                .ptr::<()>();
            e.vcall(
                acquire.addr(),
                PROCESS_SLOT_SET_WEAPON_DRAWN,
                &args![this, 0u32],
            );
        }
        new_action = -1;
    }
    group_type = picked_type;

    let process = process_of(e, this);
    if queued_action != -1
        && e.vcall(process.addr(), PROCESS_SLOT_ANIM_SEQUENCE, &args![])
            .u32()
            != 0
    {
        let slot = group_mode(e, group_type);
        let slot_sequence = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0049_1040,
            crate::animation::anim_object::current_sequence_of_group(
                e,
                crate::word_as(animation),
                crate::word_as(slot)
            )
        ))
        .ptr::<()>();
        let current = process_sequence(e, this);
        if slot_sequence == current {
            if queued_action != 0xe {
                return;
            }
            picked = typed_call!(
                extra_data::FAMILY,
                0x0043_01b0,
                extra_data::objects::sequence_word(e, word_as(animation), word_as(1u32))
            )
            .into_ret()
            .u16();
            if e.vcall(this.addr(), ACTOR_SLOT_RUNNING, &args![]).u32() == 0 {
                picked = movement_group(picked, 3);
            } else {
                picked = running_variant(e, picked);
            }
            let picked_kind = typed_call!(
                animation::FAMILY,
                0x005f_2440,
                animation::anim_group::type_of(e, word_as(u32::from(picked)))
            )
            .into_ret()
            .u32();
            match picked_kind {
                3..=6 | 0xb..=0xe => {
                    move_speed = to_float(typed_call!(
                        FAMILY,
                        0x0088_4dc0,
                        actor_p2_speed::walk_speed(e, this.cast())
                    ));
                }
                7..=0xa => {
                    move_speed = to_float(typed_call!(
                        FAMILY,
                        0x0088_4eb0,
                        actor_p2_speed::run_speed(e, this.cast())
                    ));
                }
                0xf | 0x10 => {
                    typed_call!(FAMILY, 0x0089_50f0, fn_008950f0(e, animation, arg_3));
                    return;
                }
                _ => {}
            }
            let group_speed = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::animation::FAMILY,
                0x0049_4300,
                crate::animation::anim_object::group_speed_as_int(
                    e,
                    crate::word_as(animation),
                    crate::word_as(u32::from(picked))
                )
            ))
            .u16() as i16;
            let group_speed = f32::from(group_speed);
            if group_speed != 0.0 {
                speed_scale = ((x87_step(move_speed as f64) / group_speed as f64)
                    * speed_scale as f64)
                    .single();
            }
            typed_call!(FAMILY, 0x0089_50f0, fn_008950f0(e, animation, speed_scale));
            return;
        }
    }

    if picked != 0xff {
        if group_type == 0xf || group_type == 0x10 {
            typed_call!(FAMILY, 0x0089_50f0, fn_008950f0(e, animation, arg_3));
        } else if (3..=0x10).contains(&(group_type as i32)) {
            let speed_group = if e.vcall(this.addr(), ACTOR_SLOT_RUNNING, &args![]).u32() == 0 {
                movement_group(picked, 3)
            } else {
                running_variant(e, picked)
            };
            let group_speed = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::animation::FAMILY,
                0x0049_4300,
                crate::animation::anim_object::group_speed_as_int(
                    e,
                    crate::word_as(animation),
                    crate::word_as(u32::from(speed_group))
                )
            ))
            .u16() as i16;
            let group_speed = f32::from(group_speed);
            if group_speed != 0.0 {
                speed_scale = ((x87_step(move_speed as f64) / group_speed as f64)
                    * speed_scale as f64)
                    .single();
            }
            typed_call!(FAMILY, 0x0089_50f0, fn_008950f0(e, animation, speed_scale));
        } else if (0x18..=0xa8).contains(&(group_type as i32)) {
            if weapon_form.is_null() {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x004c_0c90,
                    crate::forms::inventory_updates::inventorychanges_set_animation_minimum_double(
                        e,
                        crate::word_as(animation),
                        crate::word_as(1.0f32)
                    )
                );
            } else {
                let base_speed = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004e_4620,
                    crate::cell_refs::records::get_tes_water_form_f_noise_wind_speed1(
                        e,
                        crate::word_as(weapon_form)
                    )
                );
                let speed_pointer = e.mem.alloc(4);
                e.mem.set_f32(speed_pointer, base_speed);
                e.call(
                    HANDLE_ENTRY_POINT,
                    &args![0x2bu32, this, weapon_form, speed_pointer],
                );
                let entry_speed = e.mem.f32(speed_pointer);
                e.mem.free(speed_pointer);
                if typed_call!(
                    animation::FAMILY,
                    0x005f_2540,
                    animation::anim_group::is_attack(e, word_as(group_type & 0xffff))
                )
                .into_ret()
                .bool()
                    && !typed_call!(
                        game_update::FAMILY,
                        0x0064_50c0,
                        game_update::readers::is_melee(e, word_as(weapon_form))
                    )
                    .into_ret()
                    .bool()
                {
                    let process = process_of(e, this);
                    let current = e
                        .vcall(process.addr(), PROCESS_SLOT_CURRENT_WEAPON, &args![])
                        .ptr::<()>();
                    let mod_active = e
                        .call(ITEM_CHANGE_HAS_MOD_EFFECT_ACTIVE, &args![current, 8u32])
                        .u8();
                    let attack_speed = e
                        .call(
                            WEAPON_GET_ATTACK_SPEED,
                            &args![weapon_form, u32::from(mod_active)],
                        )
                        .f32() as f64;
                    let speed = to_float(attack_speed * entry_speed as f64);
                    engine_core::typed_call!(crate::forms::FAMILY, 0x004c_0c90, crate::forms::inventory_updates::inventorychanges_set_animation_minimum_double(e, crate::word_as(animation), crate::word_as(speed)));
                } else {
                    engine_core::typed_call!(crate::forms::FAMILY, 0x004c_0c90, crate::forms::inventory_updates::inventorychanges_set_animation_minimum_double(e, crate::word_as(animation), crate::word_as(entry_speed)));
                }
            }
        }
    }

    play_picked_group(
        e, this, animation, picked, group_type, new_action, flags, selector_a, selector_b,
    );

    // The movement slot is blended out when it no longer matches.
    let slot1 = engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0049_1040,
        crate::animation::anim_object::current_sequence_of_group(
            e,
            crate::word_as(animation),
            1u32
        )
    )
    .addr();
    if slot1 != 0 && group_mode(e, group_type) != 1 {
        let mut blend = true;
        if queued_action != -1 {
            let current = process_sequence(e, this);
            let sequence = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::animation::FAMILY,
                0x0049_1040,
                crate::animation::anim_object::current_sequence_of_group(
                    e,
                    crate::word_as(animation),
                    1u32
                )
            ))
            .ptr::<()>();
            if current == sequence {
                blend = false;
            }
        }
        let blend_sequence = e
            .call(ANIMATION_CURRENT_BLEND_SEQUENCE, &args![animation])
            .ptr::<()>();
        let sequence = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0049_1040,
            crate::animation::anim_object::current_sequence_of_group(
                e,
                crate::word_as(animation),
                1u32
            )
        ))
        .ptr::<()>();
        if blend_sequence == sequence {
            blend = false;
        }
        let sequence = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0049_1040,
            crate::animation::anim_object::current_sequence_of_group(
                e,
                crate::word_as(animation),
                1u32
            )
        ))
        .ptr::<()>();
        if typed_call!(
            FAMILY,
            0x0080_41a0,
            super::actor_frame::generic_location(e, sequence)
        )
        .into_ret()
        .u32()
            != 1
        {
            blend = false;
        }
        if blend {
            engine_core::typed_call!(
                crate::animation::FAMILY,
                0x0049_94f0,
                crate::animation::clear::blend_out(
                    e,
                    crate::word_as(animation),
                    crate::word_as(1u32),
                    0u8
                )
            );
            if this == player {
                let player_animation = typed_call!(
                    game_update::FAMILY,
                    0x0095_0a60,
                    game_update::player_steps::animation(e, word_as(player), word_as(1u32))
                )
                .into_ret()
                .ptr::<()>();
                engine_core::typed_call!(
                    crate::animation::FAMILY,
                    0x0049_94f0,
                    crate::animation::clear::blend_out(
                        e,
                        crate::word_as(player_animation),
                        crate::word_as(1u32),
                        0u8
                    )
                );
            }
        }
    }

    // The weapon's position is saved while an attack animation plays.
    if engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0049_1040,
        crate::animation::anim_object::current_sequence_of_group(
            e,
            crate::word_as(animation),
            4u32
        )
    )
    .addr()
        != 0
    {
        let attack_group = typed_call!(
            extra_data::FAMILY,
            0x0043_01b0,
            extra_data::objects::sequence_word(e, word_as(animation), word_as(4u32))
        )
        .into_ret()
        .u16();
        if typed_call!(
            animation::FAMILY,
            0x005f_2540,
            animation::anim_group::is_attack(e, word_as(u32::from(attack_group)))
        )
        .into_ret()
        .bool()
        {
            let mut position = [0u32; 3];
            e.with_stack(12, |e, out| {
                let result = typed_call!(
                    FAMILY,
                    0x008a_5340,
                    actor_alert::weapon_position(e, this.cast(), word_as(out), 0u8)
                )
                .addr();
                for (i, word) in (0u32..).zip(position.iter_mut()) {
                    *word = e.mem.u32(result + 4 * i);
                }
            });
            let process = process_of(e, this);
            e.vcall(
                process.addr(),
                PROCESS_SLOT_SAVE_WEAPON_LAST_POSITION,
                &args![position[0], position[1], position[2]],
            );
        }
    }
}

/// Releases the spell the actor is casting (`MagicCaster::ReleaseCast` on the
/// caster at `+0x88`) when its virtual slot `0x34` says it is casting.
fn release_cast_if_casting(e: &mut Engine, this: Ptr<Actor>) {
    let caster = this.byte_add(0x88);
    if e.vcall(caster.addr(), 0x34, &args![]).u32() != 0 {
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0081_5870,
            crate::magic::magic_caster::magic_caster_release_cast(e, crate::word_as(caster), 0u32)
        );
    }
}

/// Sets the animation action and, for the arm of the `switch` in
/// `Actor::PickAnimations` that handles queued action 2 with slot mode 4
/// (the attack slot): depending on the kind of the group playing in slot 4
/// it releases a cast and queues a post-attack state.
fn queued_action_2_mode_4(e: &mut Engine, this: Ptr<Actor>, animation: Ptr, weapon_form: Ptr) {
    let player = player(e);
    let sequence = process_sequence(e, this);
    let number = sequence_group_number(e, sequence);
    if group_kind(e, number) == 1 {
        return;
    }
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_f490,
        crate::interface::interface_manager::fn_0070f490(
            e,
            crate::word_as(animation),
            crate::word_as(4u32)
        )
    ))
    .i32()
        != 1
    {
        return;
    }
    let slot_group = typed_call!(
        extra_data::FAMILY,
        0x0043_01b0,
        extra_data::objects::sequence_word(e, word_as(animation), word_as(4u32))
    )
    .into_ret()
    .u16();
    let group_type = typed_call!(
        animation::FAMILY,
        0x005f_2440,
        animation::anim_group::type_of(e, word_as(u32::from(slot_group)))
    )
    .into_ret()
    .u32();
    match group_kind(e, group_type) {
        9 => {
            let process = process_of(e, this);
            let delay = e
                .vcall(process.addr(), PROCESS_SLOT_AUTOMATIC_SHOT_DELAY, &args![])
                .f32() as f64;
            if delay == 0.0 {
                let sequence = process_sequence(e, this);
                set_anim_action(e, this, 4, sequence);
            }
        }
        6 => {
            if this == player
                || typed_call!(
                    ai_queries::FAMILY,
                    0x0049_3bb0,
                    ai_queries::queries::byte_at_104(e, word_as(this))
                )
                .into_ret()
                .bool()
            {
                typed_call!(
                    FAMILY,
                    0x0089_9200,
                    fn_00899200(e, word_as(this), word_as(1u32), word_as(1u32))
                );
            } else {
                let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this))
                    .into_ret()
                    .ptr::<()>();
                let package = e
                    .vcall(acquire.addr(), PROCESS_SLOT_27C, &args![])
                    .ptr::<()>();
                let mut threw_special = false;
                if !package.is_null()
                    && (typed_call!(
                        ai_queries::FAMILY,
                        0x0041_ca90,
                        ai_queries::queries::package_type(e, word_as(package))
                    )
                    .into_ret()
                    .i32()
                        == 8
                        || typed_call!(
                            ai_queries::FAMILY,
                            0x0041_ca90,
                            ai_queries::queries::package_type(e, word_as(package))
                        )
                        .into_ret()
                        .i32()
                            == 0x10)
                {
                    let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this))
                        .into_ret()
                        .ptr::<()>();
                    if !e.vcall(acquire.addr(), PROCESS_SLOT_1B0, &args![]).bool() {
                        typed_call!(
                            FAMILY,
                            0x0089_9200,
                            fn_00899200(e, word_as(this), word_as(0u32), word_as(1u32))
                        );
                        threw_special = true;
                    }
                }
                if !threw_special {
                    typed_call!(
                        FAMILY,
                        0x0089_9200,
                        fn_00899200(e, word_as(this), word_as(1u32), word_as(0u32))
                    );
                }
            }
            if typed_call!(
                FAMILY,
                0x0089_4900,
                super::actor_steps::is_attacking(e, word_as(this))
            )
            .into_ret()
            .bool()
            {
                let sequence = process_sequence(e, this);
                set_anim_action(e, this, 4, sequence);
            }
        }
        5 => {
            if e.vcall(this.addr() + 0x88, 0x34, &args![]).u32() != 0 {
                release_cast_if_casting(e, this);
            } else if weapon_form.is_null()
                || !engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0052_4b40,
                    crate::forms::operations::tesobjectweap_address_of_data(
                        e,
                        crate::word_as(weapon_form)
                    )
                )
            {
                if !weapon_form.is_null()
                    && engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x004c_0c30,
                        crate::forms::component_queries::inventorychanges_get_weapon_type(
                            e,
                            crate::word_as(weapon_form)
                        )
                    )
                {
                    let process = process_of(e, this);
                    e.vcall(process.addr(), PROCESS_SLOT_614, &args![1u32]);
                } else if this == player
                    || typed_call!(
                        ai_queries::FAMILY,
                        0x0049_3bb0,
                        ai_queries::queries::byte_at_104(e, word_as(this))
                    )
                    .into_ret()
                    .bool()
                {
                    typed_call!(
                        FAMILY,
                        0x0089_9200,
                        fn_00899200(e, word_as(this), word_as(0u32), word_as(1u32))
                    );
                } else {
                    let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this))
                        .into_ret()
                        .ptr::<()>();
                    let package = e
                        .vcall(acquire.addr(), PROCESS_SLOT_27C, &args![])
                        .ptr::<()>();
                    let special_package = !package.is_null()
                        && (typed_call!(
                            ai_queries::FAMILY,
                            0x0041_ca90,
                            ai_queries::queries::package_type(e, word_as(package))
                        )
                        .into_ret()
                        .i32()
                            == 8
                            || typed_call!(
                                ai_queries::FAMILY,
                                0x0041_ca90,
                                ai_queries::queries::package_type(e, word_as(package))
                            )
                            .into_ret()
                            .i32()
                                == 0x10);
                    let flag = u32::from(special_package);
                    typed_call!(
                        FAMILY,
                        0x0089_9200,
                        fn_00899200(e, word_as(this), word_as(0u32), word_as(flag))
                    );
                }
            }
            if typed_call!(
                FAMILY,
                0x0089_4900,
                super::actor_steps::is_attacking(e, word_as(this))
            )
            .into_ret()
            .bool()
            {
                if !weapon_form.is_null()
                    && !engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0052_4b40,
                        crate::forms::operations::tesobjectweap_address_of_data(
                            e,
                            crate::word_as(weapon_form)
                        )
                    )
                    && !typed_call!(
                        game_update::FAMILY,
                        0x0064_50c0,
                        game_update::readers::is_melee(e, word_as(weapon_form))
                    )
                    .into_ret()
                    .bool()
                {
                    let sequence = process_sequence(e, this);
                    set_anim_action(e, this, 3, sequence);
                } else {
                    let sequence = process_sequence(e, this);
                    set_anim_action(e, this, 4, sequence);
                }
            }
        }
        _ => {}
    }
}

/// The arm of the `switch` in `Actor::PickAnimations` for queued actions 0
/// (sheathe) and 1 (draw): if the weapon is not already in the wanted state
/// and the attack slot is busy, the process is told (`SetWeaponDrawn`), the
/// animation pairs are forced to match (clearing the gun wobble first), iron
/// sights are reset, the player's weapon shader values are set, and the
/// enchantment effect and sound of the weapon are refreshed.
fn queued_action_draw_or_sheathe(
    e: &mut Engine,
    this: Ptr<Actor>,
    animation: Ptr,
    biped: u32,
    weapon_form: Ptr,
    weapon_item: Ptr,
    queued_action: i32,
) {
    let player = player(e);
    let process = process_of(e, this);
    let drawn = e
        .vcall(process.addr(), PROCESS_SLOT_WEAPON_DRAWN, &args![])
        .u8();
    let want_drawn = u32::from(queued_action == 0);
    if u32::from(drawn) == want_drawn {
        return;
    }
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_f490,
        crate::interface::interface_manager::fn_0070f490(
            e,
            crate::word_as(animation),
            crate::word_as(4u32)
        )
    ))
    .i32()
        < 1
    {
        return;
    }
    let mut current_animation = animation;
    let mut current_biped = biped;
    let mut count = if this == player { 2 } else { 1 };
    let process = process_of(e, this);
    e.vcall(
        process.addr(),
        PROCESS_SLOT_SET_WEAPON_DRAWN,
        &args![this, want_drawn],
    );
    while count != 0 {
        if this == player && count == 1 {
            current_animation = typed_call!(
                game_update::FAMILY,
                0x0095_0a60,
                game_update::player_steps::animation(e, word_as(player), word_as(1u32))
            )
            .into_ret()
            .ptr();
            current_biped = engine_core::typed_call!(FAMILY, 0x0095_0b00, super::methods::player_character_get_biped(e, crate::word_as(player), 1u8); words player, 1u32);
        }
        let process = process_of(e, this);
        if !e
            .vcall(process.addr(), PROCESS_SLOT_WEAPON_DRAWN, &args![])
            .bool()
            && !weapon_form.is_null()
            && !current_animation.is_null()
            && typed_call!(
                scene::FAMILY,
                0x0055_85e0,
                scene::frame::held_at_8(e, current_animation)
            )
            .into_ret()
            .u32()
                != 0
        {
            let source = typed_call!(
                scene::FAMILY,
                0x0055_85e0,
                scene::frame::held_at_8(e, current_animation)
            )
            .into_ret()
            .u32();
            let weapon_type = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_6390,
                crate::cell_refs::methods::modelloader_get_current_weapon(
                    e,
                    crate::word_as(weapon_form)
                )
            ))
            .u32();
            let table_value = e
                .mem
                .u32(WEAPON_TYPE_ANIM_TABLE.wrapping_add(weapon_type.wrapping_mul(4)));
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x008d_6a80,
                crate::ai::actor_state::clear_gun_wobble(
                    e,
                    crate::word_as(table_value),
                    crate::word_as(source)
                )
            );
        }
        let process = process_of(e, this);
        e.vcall(
            process.addr(),
            PROCESS_SLOT_FORCE_WEAPON_DRAWN,
            &args![want_drawn, current_biped, current_animation, this],
        );
        count -= 1;
    }
    typed_call!(
        FAMILY,
        0x008b_b650,
        actor_p6::set_iron_sights(e, this.cast(), 0u8, 0u8, 0u8)
    );

    if this == player {
        let holder = e.mem.u32(this.addr() + 0xac);
        if queued_action == 0 {
            let mut first_value = 0u32;
            let mut second_value = 0u32;
            let process = process_of(e, this);
            let bone = e
                .vcall(process.addr(), PROCESS_SLOT_WEAPON_BONE, &args![biped])
                .u32();
            let node = typed_call!(
                multibound::FAMILY,
                0x0045_bc00,
                multibound::getters::node_child(e, word_as(bone), word_as(0u32))
            )
            .into_ret()
            .ptr::<()>();
            if !node.is_null() {
                let name = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0044_8a80,
                    crate::cell_refs::fields::modelloader_read_addon_node_name(e)
                );
                let extra = typed_call!(
                    scene::FAMILY,
                    0x00a5_bdd0,
                    scene::extra::get_extra_data(e, word_as(node), word_as(name))
                )
                .into_ret()
                .ptr::<()>();
                if !extra.is_null()
                    && typed_call!(FAMILY, 0x0089_78d0, fn_008978d0(e, extra))
                        .into_ret()
                        .bool()
                {
                    let first_key = typed_call!(FAMILY, 0x0089_78b0, fn_008978b0(e))
                        .into_ret()
                        .u32();
                    first_value = e.vcall(node.addr(), 0x9c, &args![first_key]).u32();
                    let second_key = typed_call!(FAMILY, 0x0089_78c0, fn_008978c0(e))
                        .into_ret()
                        .u32();
                    second_value = e.vcall(node.addr(), 0x9c, &args![second_key]).u32();
                }
            }
            let holder = e.mem.u32(this.addr() + 0xac);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c7_4890,
                crate::havok::components::set_stride_2(
                    e,
                    crate::word_as(holder),
                    0u32,
                    crate::word_as(first_value)
                )
            );
            let holder = e.mem.u32(this.addr() + 0xac);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c7_4890,
                crate::havok::components::set_stride_2(
                    e,
                    crate::word_as(holder),
                    1u32,
                    crate::word_as(second_value)
                )
            );
        } else {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c7_4890,
                crate::havok::components::set_stride_2(e, crate::word_as(holder), 0u32, 0u32)
            );
            let holder = e.mem.u32(this.addr() + 0xac);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c7_4890,
                crate::havok::components::set_stride_2(e, crate::word_as(holder), 1u32, 0u32)
            );
            let holder = e.mem.u32(this.addr() + 0xac);
            typed_call!(FAMILY, 0x0089_78f0, fn_008978f0(e, Ptr::new(holder), 1, 1));
            let holder = e.mem.u32(this.addr() + 0xac);
            typed_call!(FAMILY, 0x0089_78f0, fn_008978f0(e, Ptr::new(holder), 1, 1));
        }
    }

    let process = process_of(e, this);
    e.vcall(
        process.addr(),
        PROCESS_SLOT_SHADER_EFFECTS,
        &args![1u32, 0u32, 0u32],
    );
    let process = process_of(e, this);
    if e.vcall(process.addr(), PROCESS_SLOT_WEAPON_DRAWN, &args![])
        .bool()
    {
        let process = process_of(e, this);
        if e.vcall(
            process.addr(),
            PROCESS_SLOT_WEAPON_ENCHANTMENT_VISUALS,
            &args![],
        )
        .u32()
            != 0
        {
            let visuals = e
                .vcall(
                    process.addr(),
                    PROCESS_SLOT_WEAPON_ENCHANTMENT_VISUALS,
                    &args![],
                )
                .u32();
            let effect = e
                .call(
                    FIND_AND_CLEANUP_WEAPON_SHADER_HIT_EFFECT,
                    &args![PROCESS_LISTS, this, visuals],
                )
                .ptr::<()>();
            if !effect.is_null() {
                engine_core::typed_call!(
                    crate::magic::FAMILY,
                    0x0082_16c0,
                    crate::magic::shader_hit_effect::magic_shader_hit_effect_reset_alpha_timer(
                        e,
                        crate::word_as(effect)
                    )
                );
            }
            if !weapon_form.is_null() {
                let enchanting = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x004b_e330,
                    crate::forms::methods::tes_enchantable_form_get_form_enchanting(
                        e,
                        crate::word_as(weapon_form)
                    )
                );
                let mut enchantment = if enchanting != 0 {
                    enchanting + 0x18
                } else {
                    0
                };
                if enchantment == 0 {
                    let poison = engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x004b_dcc0,
                        crate::forms::component_queries::item_change_get_poison(
                            e,
                            crate::word_as(weapon_item)
                        )
                    );
                    enchantment = if poison != 0 { poison + 0x30 } else { 0 };
                }
                if enchantment != 0 {
                    let handle = e.mem.alloc(12);
                    typed_call!(
                        FAMILY,
                        0x0093_3270,
                        mobile_object::play_sound_by_editor_name(
                            e,
                            this.cast(),
                            word_as(handle),
                            Ptr::new(ENCHANTED_EQUIP_SOUND_NAME),
                            0u8,
                            0x4000_0102u32,
                            1u32
                        )
                    );
                    typed_call!(
                        dispatch::FAMILY,
                        0x0048_3710,
                        dispatch::refs::nothing_1(e, handle)
                    );
                    e.mem.free(handle);
                }
            }
        }
    }
}

/// The last part of `Actor::PickAnimations`: plays the chosen group `picked`
/// in the slot the group table names unless that very group already plays
/// there (a finished sequence). For the movement slot it first plays the
/// group for the actor's current movement direction when that changed; after
/// the play it sets the action, and replays the landing / movement variants
/// for groups `0xe3` and `0xf1..=0xf4`.
#[allow(clippy::too_many_arguments)]
fn play_picked_group(
    e: &mut Engine,
    this: Ptr<Actor>,
    animation: Ptr,
    picked: u16,
    group_type: u32,
    new_action: i32,
    flags: u16,
    selector_a: u32,
    selector_b: u32,
) {
    let slot = group_mode(e, group_type);
    let current = typed_call!(
        extra_data::FAMILY,
        0x0043_01b0,
        extra_data::objects::sequence_word(e, word_as(animation), word_as(slot))
    )
    .into_ret()
    .u16();
    if u32::from(current) == u32::from(picked)
        && engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0049_1040,
            crate::animation::anim_object::current_sequence_of_group(
                e,
                crate::word_as(animation),
                crate::word_as(slot)
            )
        )
        .addr()
            != 0
    {
        let sequence = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0049_1040,
            crate::animation::anim_object::current_sequence_of_group(
                e,
                crate::word_as(animation),
                crate::word_as(slot)
            )
        ))
        .ptr::<()>();
        if typed_call!(
            FAMILY,
            0x0080_41a0,
            super::actor_frame::generic_location(e, sequence)
        )
        .into_ret()
        .u32()
            != 0
        {
            return;
        }
    }
    if !e
        .call(ANIMATION_GROUP_LOADED, &args![animation, u32::from(picked)])
        .bool()
    {
        return;
    }
    let mut picked = picked;
    if group_mode(e, group_type) == 1
        && engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0049_1040,
            crate::animation::anim_object::current_sequence_of_group(
                e,
                crate::word_as(animation),
                1u32
            )
        )
        .addr()
            != 0
    {
        let slot_one_group = typed_call!(
            extra_data::FAMILY,
            0x0043_01b0,
            extra_data::objects::sequence_word(e, word_as(animation), word_as(1u32))
        )
        .into_ret()
        .u16();
        let movement = typed_call!(
            animation::FAMILY,
            0x005f_23c0,
            animation::anim_group::movement_of(e, word_as(u32::from(slot_one_group)))
        )
        .into_ret()
        .u32();
        if selector_a != movement {
            let special = in_special_state(e, this);
            let other = compose_group(e, animation, selector_a, selector_b, 0, special);
            let slot_zero_group = typed_call!(
                extra_data::FAMILY,
                0x0043_01b0,
                extra_data::objects::sequence_word(e, word_as(animation), word_as(0u32))
            )
            .into_ret()
            .u16();
            if other != slot_zero_group {
                engine_core::typed_call!(
                    crate::animation::FAMILY,
                    0x0049_4740,
                    crate::animation::anim_object::play_group(
                        e,
                        crate::word_as(animation),
                        crate::word_as(u32::from(other)),
                        crate::word_as(1u32),
                        crate::word_as(0xffff_ffffu32),
                        crate::word_as(0xffff_ffffu32)
                    )
                );
                e.vcall(this.addr(), ACTOR_SLOT_4B0, &args![u32::from(other), 1u32]);
            }
        }
    }
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0049_4740,
        crate::animation::anim_object::play_group(
            e,
            crate::word_as(animation),
            crate::word_as(u32::from(picked)),
            crate::word_as(1u32),
            crate::word_as(0xffff_ffffu32),
            crate::word_as(0xffff_ffffu32)
        )
    );
    if new_action != -1
        && !typed_call!(
            animation::FAMILY,
            0x005f_4cc0,
            animation::anim_group::is_idle_type(e, word_as(u32::from(picked)))
        )
        .into_ret()
        .bool()
    {
        let slot = group_mode(e, group_type);
        let sequence = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0049_1040,
            crate::animation::anim_object::current_sequence_of_group(
                e,
                crate::word_as(animation),
                crate::word_as(slot)
            )
        ))
        .ptr::<()>();
        set_anim_action(e, this, new_action as u32, sequence);
    }
    e.vcall(this.addr(), ACTOR_SLOT_4B0, &args![u32::from(picked), 1u32]);

    if group_type == 0xe3 {
        let mut variant = 0xe4;
        if flags & 0xf != 0 {
            if flags & 1 != 0 {
                variant = 0xec;
            } else if flags & 2 != 0 {
                variant = 0xed;
            } else if flags & 4 != 0 {
                variant = 0xee;
            } else if flags & 8 != 0 {
                variant = 0xef;
            }
        }
        let special = in_special_state(e, this);
        picked = compose_group(e, animation, selector_a, selector_b, variant, special);
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0049_4740,
            crate::animation::anim_object::play_group(
                e,
                crate::word_as(animation),
                crate::word_as(u32::from(picked)),
                crate::word_as(0u32),
                crate::word_as(0xffff_ffffu32),
                crate::word_as(0xffff_ffffu32)
            )
        );
        e.vcall(this.addr(), ACTOR_SLOT_4B0, &args![u32::from(picked), 0u32]);
    } else if (0xf1..=0xf4).contains(&(group_type as i32)) && flags & 0xf != 0 {
        let mut variant = 0xffu32;
        if flags & 0x200 != 0 {
            if flags & 1 != 0 {
                variant = 7;
            } else if flags & 2 != 0 {
                variant = 8;
            } else if flags & 4 != 0 {
                variant = 9;
            } else if flags & 8 != 0 {
                variant = 0xa;
            }
        } else if flags & 1 != 0 {
            variant = 3;
        } else if flags & 2 != 0 {
            variant = 4;
        } else if flags & 4 != 0 {
            variant = 5;
        } else if flags & 8 != 0 {
            variant = 6;
        }
        if variant != 0xff {
            let special = in_special_state(e, this);
            picked = compose_group(e, animation, selector_a, selector_b, variant, special);
            engine_core::typed_call!(
                crate::animation::FAMILY,
                0x0049_4740,
                crate::animation::anim_object::play_group(
                    e,
                    crate::word_as(animation),
                    crate::word_as(u32::from(picked)),
                    crate::word_as(0u32),
                    crate::word_as(0xffff_ffffu32),
                    crate::word_as(0xffff_ffffu32)
                )
            );
            e.vcall(this.addr(), ACTOR_SLOT_4B0, &args![u32::from(picked), 0u32]);
        }
    }
}

/// `FollowerBarks::TriggerFollowerBark` (Xbox PDB), cdecl: the actor and the
/// bark number.
const TRIGGER_FOLLOWER_BARK: u32 = 0x008d_5cb0;
/// The cdecl `printf`-style function that prints a debug line (`00703c00`).
const PRINT_DEBUG_LINE: u32 = 0x0070_3c00;
/// `"%.20s blocks %.0f%% of %.20s's blow!"`.
const BLOCKS_BLOW_FORMAT: u32 = 0x0108_4b54;
/// `100.0` (`double`).
const HUNDRED: u32 = 0x0101_7a40;
/// `0.25` (`double`).
const QUARTER: u32 = 0x0102_90b0;
/// `0.5` (`double`).
const HALF: u32 = 0x0101_1588;
/// `Actor` virtual slot `0x360`: a bool predicate (`0047c850` returns 0 in
/// the base class).
const ACTOR_SLOT_360: u32 = 0x360;
/// `Actor` virtual slot `0x380`: the actor's reach as a `float` (`0088b850`
/// is `CombatFormulas::CalcWeaponReach` of a setting).
const ACTOR_SLOT_REACH: u32 = 0x380;
/// `Actor` virtual slot `0x3ac`: changes an actor value (`00881130`: the
/// value number, the amount, the source actor).
const ACTOR_SLOT_MODIFY_ACTOR_VALUE: u32 = 0x3ac;
/// `Actor` virtual slot `0x3cc` (`008929a0`): drops an item: form, extra
/// data list, count, position, rotation; returns the new reference.
const ACTOR_SLOT_DROP_OBJECT: u32 = 0x3cc;
/// Process virtual slot `0x534`: the item the actor has equipped in the
/// other hand (compared with the weapon entry's form).
const PROCESS_SLOT_534: u32 = 0x534;
/// `TESObjectREFR::GetScale` (Xbox PDB): ST0.
/// `009a60e0`: cdecl, takes the actor and a `float` distance.
const ACTOR_REACH_WORKER: u32 = 0x009a_60e0;
/// The setting object the reach is multiplied by for a special idle of kind 4
/// (the address `SETTING_GET_VALUE_POINTER` is called on).
const REACH_MULTIPLIER_SETTING: u32 = 0x011c_e194;
/// The setting object whose value the fatigue is compared with.
const FATIGUE_SETTING: u32 = 0x011c_e118;
/// Process virtual slot `0x72c`: reacts to damage (attacker, amount).
const PROCESS_SLOT_72C: u32 = 0x72c;
/// Process virtual slot `0x580` (shader effects: 1, 0, 0).
const PROCESS_SLOT_580: u32 = 0x580;
/// `ExtraDataList::GetCanNotWear` (Xbox PDB).
const EXTRA_GET_CAN_NOT_WEAR: u32 = 0x0041_8b10;

/// The actor's value owner embedded at `+0xa4` (virtual slot `4`: base value,
/// slot `0xc`: current value, both taking the actor value number).
const ACTOR_VALUE_OWNER_OFFSET: u32 = 0xa4;

/// Reads a `float` constant stored as a `double` at `address`.
fn double_constant(e: &Engine, address: u32) -> f64 {
    e.global::<f64>(address)
}

// Typed from 008985d0
pub fn fn_008985d0(e: &mut Engine, this: Ptr<Actor>) {
    typed_call!(
        FAMILY,
        0x0087_faa0,
        actor_core_values::end_movement(e, this.cast())
    );
    let package = typed_call!(
        forms::FAMILY,
        0x0067_0b90,
        forms::package::create_package(e, word_as(0x24u32))
    )
    .into_ret()
    .ptr::<()>();
    typed_call!(
        forms::FAMILY,
        0x0067_77b0,
        forms::package_place::calculate_procedure_type(e, word_as(package), word_as(0u32))
    );
    let process_type = typed_call!(
        FAMILY,
        0x0093_1850,
        super::mobile_object::current_process_type(e, word_as(this))
    )
    .into_ret()
    .i32();
    if process_type <= 1 {
        e.vcall(
            this.addr(),
            ACTOR_SLOT_ADD_PACKAGE,
            &args![package, 1u32, 1u32],
        );
    } else {
        engine_core::typed_call!(crate::magic::FAMILY, 0x0082_6b90, crate::magic::components::reanimateeffect_set_2(e, crate::word_as(package), true); words package, 1u32);
        e.vcall(
            this.addr(),
            ACTOR_SLOT_ADD_PACKAGE,
            &args![package, 0u32, 0u32],
        );
    }
}

// Typed from 00898650
pub fn fn_00898650(e: &mut Engine, this: Ptr<Actor>, attacker: Ptr<Actor>, damage: f32) {
    let mut attacker = attacker;
    if e.vcall(this.addr(), ACTOR_SLOT_22C, &args![0u32]).bool() {
        return;
    }
    let owner = this.addr() + ACTOR_VALUE_OWNER_OFFSET;
    let current = e.vcall(owner, 0x0c, &args![0x10u32]).f32();
    let base = e.vcall(owner, 0x04, &args![0x10u32]).f32();
    let mut ratio = 1.0f32;
    if base != 0.0 {
        ratio = to_float(current as f64 / base as f64);
    }
    if typed_call!(
        FAMILY,
        0x0056_6950,
        super::movement::force_next_update(e, word_as(this))
    )
    .into_ret()
    .bool()
    {
        let quarter = double_constant(e, QUARTER);
        let half = double_constant(e, HALF);
        if (ratio as f64) < quarter {
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x008d_5cb0,
                crate::ai::followerbarks::follower_barks_trigger_follower_bark(
                    e,
                    crate::word_as(this),
                    crate::word_as(5u32)
                )
            );
        } else if (ratio as f64) < half {
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x008d_5cb0,
                crate::ai::followerbarks::follower_barks_trigger_follower_bark(
                    e,
                    crate::word_as(this),
                    crate::word_as(4u32)
                )
            );
        }
    }
    let controller = e.vcall(this.addr(), ACTOR_SLOT_428, &args![]).u32();
    let player_address = e.global::<u32>(PLAYER_CHARACTER);
    if attacker.addr() == player_address
        && controller != 0
        && !engine_core::typed_call!(
            FAMILY,
            0x0097_fa10,
            super::methods::combat_controller_is_actora_combat_target(
                e,
                crate::word_as(controller),
                crate::word_as(player_address)
            )
        )
    {
        let reaction = e.with_stack(4, |e, out| {
            e.mem.set_u8(out.addr(), 0);
            typed_call!(
                FAMILY,
                0x008b_87a0,
                actor_factions::faction_fight_reaction(
                    e,
                    this.cast(),
                    word_as(player_address),
                    word_as(out)
                )
            )
        });
        if reaction == 2 {
            attacker = Ptr::NULL;
        }
    }
    let one = double_constant(e, ONE_DOUBLE);
    if (current as f64) < one {
        if !typed_call!(
            FAMILY,
            0x008c_7aa0,
            super::actor_update::thread_is_special(e)
        )
        .into_ret()
        .bool()
        {
            typed_call!(FAMILY, 0x0089_d900, actor_kill(e, this, attacker, damage));
        } else {
            let block = typed_call!(crt::FAMILY, 0x0040_1000, crt::crt_a::operator_new(e, 4u32))
                .into_ret()
                .u32();
            e.mem.set_f32(block, damage);
            e.set(this, Actor::pMyKiller, attacker.cast());
            let tes = typed_call!(FAMILY, 0x0045_37b0, super::actor_update::current_object(e))
                .into_ret()
                .u32();
            engine_core::typed_call!(
                crate::task_queue::FAMILY,
                0x0087_aff0,
                crate::task_queue::interface::task_queue_interface_queue_actor_kill(
                    e,
                    crate::word_as(tes),
                    crate::word_as(this),
                    crate::word_as(block),
                    0u32
                )
            );
        }
    }
}

// Typed from 00898fd0
/// Whether bit `0x10` of the dword at `+0x12c` is set.
pub fn fn_00898fd0(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u32(this.addr() + 0x12c) & 0x10 != 0
}

// Typed from 00898ff0
pub fn fn_00898ff0(e: &mut Engine, this: Ptr<Actor>) -> u8 {
    let base = typed_call!(
        extra_data::FAMILY,
        0x0041_81e0,
        extra_data::access::save_form(e, word_as(this))
    )
    .into_ret()
    .u32();
    e.vcall(base + 0x30, 0x18, &args![]).u8()
}

// Typed from 00899030
pub fn fn_00899030(e: &mut Engine, this: Ptr<Actor>) -> u32 {
    let object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
    e.vcall(object, 0x4f0, &args![]).u32()
}

// Typed from 00899060
pub fn fn_00899060(e: &mut Engine, this: Ptr<Actor>, flag: u8) {
    if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this)) != 0 {
        let object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
        e.vcall(object, 0x4f4, &args![flag]);
    }
}

// Typed from 008990a0
pub fn actor_handle_blocked_attack(
    e: &mut Engine,
    this: Ptr<Actor>,
    _unused_0: u32,
    blocked: f32,
    other: Ptr<Actor>,
    _unused_3: u32,
) {
    if (engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005b_6f70,
        crate::scripts::fields::tesscriptfunctions_read_verbose_messages(e)
    ) != 0)
    {
        let this_name = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_d520,
            crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(this))
        );
        let percent = (x87_step(blocked as f64) * double_constant(e, HUNDRED)).value();
        let other_name = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_d520,
            crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(other))
        );
        e.call(
            PRINT_DEBUG_LINE,
            &args![BLOCKS_BLOW_FORMAT, other_name, percent, this_name],
        );
    }
}

// Typed from 008990f0
pub fn fn_008990f0(e: &mut Engine, this: Ptr<Actor>) -> u32 {
    let mut weapon = 0;
    if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this)) != 0 {
        let object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
        weapon = e.vcall(object, PROCESS_SLOT_CURRENT_WEAPON, &args![]).u32();
    }
    let mut weapon_form = 0;
    if weapon != 0 {
        weapon_form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, weapon));
    }
    let reach = if weapon_form != 0 {
        let raw = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0064_47f0,
            crate::forms::fields::combatformulas_read_f32_at_fc(e, crate::word_as(weapon_form))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0064_63e0,
            crate::forms::entry_conditions::combat_formulas_calc_weapon_reach(
                e,
                crate::word_as(raw)
            )
        )
    } else {
        e.vcall(this.addr(), ACTOR_SLOT_REACH, &args![]).f32()
    };
    let scale = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_7400,
        crate::cell_refs::refr_ownership::scale(e, crate::word_as(this))
    );
    let mut result = to_float(scale as f64 * reach as f64);
    if e.vcall(this.addr(), ACTOR_SLOT_360, &args![]).bool()
        && typed_call!(
            leaf::FAMILY,
            0x0044_ddc0,
            leaf::word_at_8(e, SPECIAL_IDLE_STATE_OBJECT)
        ) == 4
    {
        let setting = typed_call!(
            game_update::FAMILY,
            0x0040_3e20,
            game_update::readers::setting_float(e, REACH_MULTIPLIER_SETTING)
        )
        .into_ret()
        .u32();
        let multiplier = e.mem.f32(setting);
        result = to_float(result as f64 * multiplier as f64);
    }
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_60e0,
        crate::ai::run_009a6050::fn_009a60e0(e, crate::word_as(this), crate::word_as(result))
    )
}

// Typed from 0089d5e0
pub fn fn_0089d5e0(e: &mut Engine, this: Ptr) -> bool {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_1580,
        crate::forms::methods::tesdatahandler_get_offset(e, crate::word_as(this), 0x0800_0000u32)
    )
}

// Typed from 0089d600
/// The address of the embedded object at `+0x450`.
pub fn fn_0089d600(_e: &mut Engine, this: Ptr) -> Ptr {
    this.byte_add(0x450)
}

// Typed from 0089d620
/// The dword at `+0x2e4`.
pub fn fn_0089d620(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 0x2e4)
}

// Typed from 0089d640
/// Stores three dwords at `+0xf4`, `+0xf8` and `+0xfc`.
pub fn fn_0089d640(e: &mut Engine, this: Ptr, first: u32, second: u32, third: u32) {
    e.mem.set_u32(this.addr() + 0xf4, first);
    e.mem.set_u32(this.addr() + 0xf8, second);
    e.mem.set_u32(this.addr() + 0xfc, third);
}

// Typed from 0089d670
/// The byte at `+0x28d`.
pub fn fn_0089d670(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr() + 0x28d)
}

// Typed from 0089d690
/// The byte at `+0x28e`.
pub fn fn_0089d690(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr() + 0x28e)
}

// Typed from 0089d6b0
/// The dword at `+0x29c`.
pub fn fn_0089d6b0(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 0x29c)
}

// Typed from 0089d6d0
/// The dword at `+0x298`.
pub fn fn_0089d6d0(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 0x298)
}

// Typed from 0089d6f0
pub fn fn_0089d6f0(
    e: &mut Engine,
    this: Ptr<Actor>,
    health_loss: f32,
    fatigue_loss: f32,
    attacker: Ptr<Actor>,
) -> u32 {
    let protected = e.vcall(this.addr() + 0x94, 0x10, &args![]).u32();
    if protected & 0xff != 0 {
        return protected & 0xffff_ff00;
    }
    let adjusted = typed_call!(
        FAMILY,
        0x0088_08a0,
        actor_core_values::difficulty_adjust_health_modifier(
            e,
            this.cast(),
            word_as(-health_loss),
            word_as(attacker)
        )
    );
    let loss = -adjusted;
    if loss as f64 > double_constant(e, ZERO_DOUBLE) {
        if !attacker.is_null() {
            let controller = e.vcall(attacker.addr(), ACTOR_SLOT_428, &args![]).u32();
            if controller != 0 {
                let controller = e.vcall(attacker.addr(), ACTOR_SLOT_428, &args![]).u32();
                engine_core::typed_call!(
                    FAMILY,
                    0x008d_0600,
                    super::process_lists::print_lists(
                        e,
                        crate::word_as(controller),
                        crate::word_as(this),
                        crate::word_as(loss)
                    )
                );
            }
        }
        if e.vcall(this.addr(), ACTOR_SLOT_428, &args![]).u32() != 0 {
            let controller = typed_call!(FAMILY, 0x008a_0330, fn_008a0330(e, this))
                .into_ret()
                .u32();
            engine_core::typed_call!(
                FAMILY,
                0x0097_f7f0,
                super::methods::combatcontroller_invoke_p_combat_state(
                    e,
                    crate::word_as(controller),
                    crate::word_as(attacker),
                    crate::word_as(loss)
                )
            );
        }
        if !e.vcall(this.addr(), ACTOR_SLOT_360, &args![]).bool()
            && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this)) != 0
            && !engine_core::typed_call!(
                FAMILY,
                0x0087_f3d0,
                super::actor_core_values::get_essential(e, crate::word_as(this))
            )
        {
            let object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
            e.vcall(object, PROCESS_SLOT_72C, &args![attacker, loss]);
        }
        e.vcall(
            this.addr(),
            ACTOR_SLOT_MODIFY_ACTOR_VALUE,
            &args![0x10u32, -loss, attacker],
        );
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0057_9220, crate::cell_refs::operations::tesobjectrefr_invoke_in_order_2(e, crate::word_as(this), crate::word_as(health_loss), 0u8); words this, health_loss, 0u32);
    }
    if fatigue_loss as f64 > double_constant(e, ZERO_DOUBLE) {
        let fatigue = typed_call!(
            FAMILY,
            0x0089_3500,
            super::actor_update::fatigue(e, word_as(this))
        )
        .into_ret()
        .f64();
        let setting = typed_call!(
            game_update::FAMILY,
            0x0040_3e20,
            game_update::readers::setting_float(e, FATIGUE_SETTING)
        )
        .into_ret()
        .u32();
        let threshold = e.mem.f32(setting) as f64;
        if threshold <= fatigue {
            e.vcall(
                this.addr(),
                ACTOR_SLOT_MODIFY_ACTOR_VALUE,
                &args![0x16u32, -fatigue_loss, attacker],
            );
        }
    }
    e.vcall(this.addr(), ACTOR_SLOT_22C, &args![0u32]).u32()
}

// Typed from 0089d8b0
pub fn actor_get_random_worn_armor(e: &mut Engine, this: Ptr<Actor>, flag: u8) -> u32 {
    if flag == 0 {
        typed_call!(
            FAMILY,
            0x0089_1b90,
            actor_p2_items::armor_being_worn(e, this.cast(), 2u32)
        )
    } else {
        let armor = typed_call!(
            FAMILY,
            0x0089_1b90,
            actor_p2_items::armor_being_worn(e, this.cast(), 0u32)
        );
        if armor == 0 {
            typed_call!(
                FAMILY,
                0x0089_1b90,
                actor_p2_items::armor_being_worn(e, this.cast(), 1u32)
            )
        } else {
            armor
        }
    }
}

// Typed from 0089f4e0
/// The dword at `+0x638`.
pub fn fn_0089f4e0(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 0x638)
}

// Typed from 0089f500
/// The byte at `+0xe2d`.
pub fn fn_0089f500(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr() + 0xe2d)
}

// Typed from 0089f520
/// Stores the byte `value` at `+0x18a`.
pub fn fn_0089f520(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(this.addr() + 0x18a, value);
}

// Typed from 0089f540
/// The byte at `+0x18a`.
pub fn fn_0089f540(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr() + 0x18a)
}

// Typed from 0089f560
/// Adds 1 to the dword at `+0x3c`.
pub fn fn_0089f560(e: &mut Engine, this: Ptr) {
    let count = e.mem.u32(this.addr() + 0x3c);
    e.mem.set_u32(this.addr() + 0x3c, count.wrapping_add(1));
}

// Typed from 0089f580
pub fn fn_0089f580(e: &mut Engine, this: Ptr<Actor>) {
    let object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
    let weapon = e.vcall(object, PROCESS_SLOT_CURRENT_WEAPON, &args![]).u32();
    let object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
    let other_hand = e.vcall(object, PROCESS_SLOT_534, &args![]).u32();
    if weapon != 0 {
        let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, weapon));
        if typed_call!(
            FAMILY,
            0x0089_1b70,
            actor_p2_items::flag_8_at_100(e, word_as(form))
        ) {
            return;
        }
        let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, weapon));
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0046_e8c0,
            crate::forms::fields::tesdatahandler_test_bit_5_at_100(e, crate::word_as(form))
        ) {
            return;
        }
        if !typed_call!(FAMILY, 0x008a_16d0, actor_is_weapon_drawn(e, this))
            .into_ret()
            .bool()
        {
            return;
        }
        let lists = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, weapon));
        let lists = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, lists));
        let first = e.mem.u32(lists);
        if e.call(EXTRA_GET_CAN_NOT_WEAR, &args![first]).bool() {
            return;
        }
        if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, weapon)) == other_hand {
            return;
        }
        let mut enchanted = false;
        let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, weapon));
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_e330,
            crate::forms::methods::tes_enchantable_form_get_form_enchanting(
                e,
                crate::word_as(form)
            )
        ) != 0
        {
            enchanted = true;
        }
        let bone_slot = e.vcall(this.addr(), ACTOR_SLOT_1E8, &args![]).u32();
        let process = e.get(this, Actor::pCurrentProcess).addr();
        let node = e
            .vcall(process, PROCESS_SLOT_WEAPON_BONE, &args![bone_slot])
            .u32();
        if node != 0 {
            let translate = typed_call!(
                draw::FAMILY,
                0x0045_bb80,
                draw::packet::world_translate(e, node)
            )
            .into_ret()
            .u32();
            // The exe's frame (`SUB ESP,0x3c` under `EBP`): the position at +0x1c (`EBP-0x20`), the
            // three angles at +0x10 (`EBP-0x2c` ... `EBP-0x24`).
            e.with_stack(0x3c, |e, frame| {
                let position = frame.addr() + 0x1c;
                for word in 0..3 {
                    let value = e.mem.u32(translate + 4 * word);
                    e.mem.set_u32(position + 4 * word, value);
                }
                let angles = frame.addr() + 0x10;
                let rotation = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0046_1130,
                    crate::forms::unplaced_members::member_68(e, crate::word_as(node))
                );
                engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_92c0, crate::nimain::matrix3::to_euler_angles_xyz(e, crate::word_as(rotation), crate::word_as(angles), crate::word_as(angles + 4), crate::word_as(angles + 8)); registers rotation, angles, angles + 4, angles + 8);
                let lists = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, weapon));
                let first = e.mem.u32(lists);
                let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, weapon));
                let dropped = e
                    .vcall(
                        this.addr(),
                        ACTOR_SLOT_DROP_OBJECT,
                        &args![form, first, 1u32, position, angles],
                    )
                    .u32();
                typed_call!(
                    cell_refs::FAMILY,
                    0x0056_acb0,
                    cell_refs::refr_members::add_dropped_item(e, word_as(this), word_as(dropped))
                );
            });
            if enchanted {
                let process = e.get(this, Actor::pCurrentProcess).addr();
                e.vcall(process, PROCESS_SLOT_580, &args![1u32, 0u32, 0u32]);
            }
        }
        if e.vcall(this.addr(), ACTOR_SLOT_428, &args![]).u32() != 0 {
            let controller = typed_call!(FAMILY, 0x008a_0330, fn_008a0330(e, this))
                .into_ret()
                .u32();
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0097_f6d0,
                crate::ai::combat_decisions::reset_attack_deltas(
                    e,
                    crate::word_as(controller),
                    crate::word_as(0u32)
                )
            );
        }
    }
}

// Typed from 008a0250
pub fn fn_008a0250(e: &mut Engine, this: Ptr) {
    e.mem.set_u8(this.addr() + 0xc4, 1);
}

// Typed from 008a0330
pub fn fn_008a0330(e: &mut Engine, this: Ptr<Actor>) -> u32 {
    let process = e.get(this, Actor::pCurrentProcess).addr();
    e.vcall(process, PROCESS_SLOT_22C, &args![]).u32()
}

/// The `CombatManager` singleton pointer.
const COMBAT_MANAGER: u32 = 0x011f_1958;
/// The `TES` singleton pointer (`GET_TES` returns the same object).
const TES_SINGLETON: u32 = 0x011d_ea10;
/// The `ModelLoader` singleton pointer.
const MODEL_LOADER: u32 = 0x011c_3b3c;
/// The `FaderManager` singleton pointer.
const FADER_MANAGER: u32 = 0x011d_8804;
/// The global object `Actor::Resurrect` locks around its work (`0040fbf0`
/// locks it, `0040fba0` unlocks it).
const RESURRECT_LOCK: u32 = 0x011f_11a0;
/// The global object whose do-nothing method `00483710` the combat start
/// calls around the combat controller's start (`0x11df71c`).
const COMBAT_START_GUARD: u32 = 0x011d_f71c;
/// The pointer read as the `this` of `0047c850` (`TESActorBaseData`'s
/// do-nothing predicate that returns 0).
const BASE_DATA_OBJECT: u32 = 0x011d_e45c;
/// `TESNPC::InitDefaultWorn`-style worker (`006047c0`, the 5-word form of
/// the creature one): the actor, `1`, a flag, `0`, `1`.
const NPC_INIT_DEFAULT_WORN: u32 = 0x0060_47c0;
/// `TESCreature::InitDefaultWorn` (Xbox PDB): the actor, `1`, a flag, `1`.
/// `Actor` virtual slot `0x1cc`.
const ACTOR_SLOT_1CC: u32 = 0x1cc;
/// Process virtual slot `0x468`.
const PROCESS_SLOT_468: u32 = 0x468;
/// `Actor` virtual slot `0x418`.
const ACTOR_SLOT_418: u32 = 0x418;
/// `Actor` virtual slot `0x434`: `Actor::StopCombat` (Xbox PDB), takes the
/// target.
const ACTOR_SLOT_STOP_COMBAT: u32 = 0x434;
/// Process virtual slot `0x4d4` (a furniture marker entry, whose byte at
/// `+0xe` is compared with `0x14`).
const PROCESS_SLOT_4D4: u32 = 0x4d4;
/// Process virtual slot `0x52c`.
const PROCESS_SLOT_52C: u32 = 0x52c;
/// Process virtual slot `0x208` (takes the target and the reference
/// `0x52c` gave; the result is a `float`).
const PROCESS_SLOT_208: u32 = 0x208;
/// Process virtual slot `0x2c8` (takes a `float`).
const PROCESS_SLOT_2C8: u32 = 0x2c8;
/// `FaderManager::GetFaderAlpha` (Xbox PDB): thiscall on the manager,
/// taking a fader number; the result is in ST0.
/// `Actor` virtual slot `0x2e8`.
const ACTOR_SLOT_2E8: u32 = 0x2e8;
/// How many combat entries the player's combat list holds for the actor
/// (`008a8230`: the player and the actor).
const PLAYER_COMBAT_LIST_COUNT: u32 = 0x008a_8230;
/// Process virtual slot `0x64c`.
const PROCESS_SLOT_64C: u32 = 0x64c;
/// Process virtual slot `0x630` (takes the target).
const PROCESS_SLOT_630: u32 = 0x630;
/// `Actor` virtual slot `0x1d0` (no arguments).
const ACTOR_SLOT_1D0: u32 = 0x1d0;
/// `Actor` virtual slot `0xc4` (`MobileObject::SetDelete`, Xbox PDB).
const ACTOR_SLOT_SET_DELETE: u32 = 0xc4;
/// `Actor` virtual slot `0x4c` (takes a flag mask).
const ACTOR_SLOT_4C: u32 = 0x4c;
/// `Actor` virtual slot `0x1c4` (`MobileObject::InitHavok`, Xbox PDB).
const ACTOR_SLOT_INIT_HAVOK: u32 = 0x1c4;
/// Process virtual slot `0x290`.
const PROCESS_SLOT_290: u32 = 0x290;
/// Process virtual slot `0x410`.
const PROCESS_SLOT_410: u32 = 0x410;
/// `Actor` virtual slot `0x208` (`fn_0089fb80`).
const ACTOR_SLOT_208: u32 = 0x208;
/// `Actor` virtual slots `0x240`, `0x248` and `0x24c`: the process-level
/// switches (to the high, middle high and middle low level; the names are
/// those the code's `GetDesiredProcessLevel` switch uses, not confirmed).
const ACTOR_SLOT_240: u32 = 0x240;
const ACTOR_SLOT_248: u32 = 0x248;
const ACTOR_SLOT_24C: u32 = 0x24c;
/// `MobileObject::GetDesiredProcessLevel` (Xbox PDB).
const MOBILE_OBJECT_GET_DESIRED_PROCESS_LEVEL: u32 = 0x0093_34b0;
/// Process virtual slot `0x54` (takes the actor and a kind number).
const PROCESS_SLOT_54: u32 = 0x54;

// Typed from 0089f780
pub fn actor_resurrect(
    e: &mut Engine,
    this: Ptr<Actor>,
    reset_process: u8,
    queue_load: u8,
    heal: u8,
) {
    e.vcall(this.addr(), ACTOR_SLOT_SET_DELETE, &args![0u32]);
    let extra = extra_data_list_of(e, this.cast());
    typed_call!(
        extra_data::FAMILY,
        0x0042_2c20,
        extra_data::followers::remove_saved_havok_data(e, word_as(extra))
    );
    let extra = extra_data_list_of(e, this.cast());
    typed_call!(
        extra_data::FAMILY,
        0x0042_e8e0,
        extra_data::more_setters::remove_dismemberment(e, word_as(extra))
    );
    e.vcall(this.addr(), ACTOR_SLOT_4C, &args![0x0002_0000u32]);
    if engine_core::typed_call!(
        FAMILY,
        0x005a_29b0,
        super::fields::middle_high_process_get_last_idle_played(e, crate::word_as(this))
    )
    .addr()
        != 0
    {
        typed_call!(FAMILY, 0x008a_1a40, fn_008a1a40(e, this, 0u32));
    }
    e.mem.set_u8(this.addr() + 0x174, 0);
    typed_call!(
        FAMILY,
        0x0088_4f80,
        actor_p2_speed::clear_cached_speeds(e, this.cast())
    );
    engine_core::typed_call!(
        FAMILY,
        0x0097_2aa0,
        super::process_lists::remove_actor_crimes(
            e,
            crate::word_as(PROCESS_LISTS),
            crate::word_as(this)
        )
    );
    let extra = extra_data_list_of(e, this.cast());
    typed_call!(
        extra_data::FAMILY,
        0x0041_cf30,
        extra_data::packages::remove_player_crime_list(e, word_as(extra), word_as(this))
    );

    if heal != 0 && e.vcall(this.addr(), ACTOR_SLOT_1D0, &args![]).u32() != 0 {
        typed_call!(FAMILY, 0x008a_1800, actor_set_life_state(e, this, 0u32));
        let owner = this.addr() + ACTOR_VALUE_OWNER_OFFSET;
        let current = e.vcall(owner, 0x0c, &args![0x10u32]).f32();
        let base = e.vcall(owner, 0x00, &args![0x10u32]).i32();
        let missing = to_float((base as f32) as f64 - current as f64);
        e.vcall(
            this.addr(),
            ACTOR_SLOT_MODIFY_ACTOR_VALUE,
            &args![0x10u32, missing, 0u32],
        );
        let process = e.get(this, Actor::pCurrentProcess).addr();
        // A `NiPointer` temporary on the stack, built from null and passed
        // by value.
        e.with_stack(4, |e, pointer| {
            typed_call!(
                animation::FAMILY,
                0x0063_3c90,
                animation::queued::pointer_init(e, word_as(pointer), word_as(0u32))
            );
            let value = e.mem.u32(pointer.addr());
            e.vcall(process, PROCESS_SLOT_290, &args![value]);
        });
        e.vcall(this.addr(), ACTOR_SLOT_INIT_HAVOK, &args![]);
        let world = e.vcall(this.addr(), ACTOR_SLOT_1D0, &args![]).u32();
        typed_call!(
            crate::havok::FAMILY,
            0x00c6_a350,
            crate::havok::display_streams::bhk_world_set_motion(
                e,
                crate::word_as(world),
                crate::word_as(1u32),
                crate::word_as(1u32),
                crate::word_as(0u32),
                crate::word_as(1u32)
            )
        );
        if process != 0 {
            e.vcall(process, PROCESS_SLOT_410, &args![3u32]);
        }
        return;
    }

    e.vcall(this.addr(), ACTOR_SLOT_4C, &args![4u32]);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0093_70b0,
        crate::ai::combat_decisions::modifier_list_delete_all_modifiers(
            e,
            crate::word_as(this.byte_add(0xd0))
        )
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0093_70b0,
        crate::ai::combat_decisions::modifier_list_delete_all_modifiers(
            e,
            crate::word_as(this.byte_add(0xe0))
        )
    );
    e.mem.set_u8(this.addr() + 0x118, 0);
    typed_call!(
        dispatch::FAMILY,
        0x0040_fbf0,
        dispatch::refs::lock(e, word_as(RESURRECT_LOCK), word_as(0u32))
    );
    let player_address = e.global::<u32>(PLAYER_CHARACTER);
    if this.addr() != player_address {
        let process = e.get(this, Actor::pCurrentProcess).addr();
        if process != 0 {
            let level = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process));
            engine_core::typed_call!(
                FAMILY,
                0x0096_d470,
                super::process_lists::remove_reference(
                    e,
                    crate::word_as(PROCESS_LISTS),
                    crate::word_as(this),
                    crate::word_as(level)
                )
            );
        }
        let old_process = e.get(this, Actor::pCurrentProcess).addr();
        if old_process != 0 {
            e.vcall(old_process, 0, &args![1u32]);
        }
        let block = typed_call!(
            crt::FAMILY,
            0x0040_1000,
            crt::crt_a::operator_new(e, 0xb4u32)
        )
        .into_ret()
        .u32();
        let new_process = if block != 0 {
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0090_6dc0,
                crate::ai::process_tasks::construct(e, crate::word_as(block))
            )
            .addr()
        } else {
            0
        };
        e.mem.set_u32(this.addr() + 0x68, new_process);
    }
    if reset_process != 0 {
        e.vcall(this.addr(), ACTOR_SLOT_208, &args![0u32]);
    }
    typed_call!(FAMILY, 0x008a_1800, actor_set_life_state(e, this, 0u32));
    if this.addr() != player_address {
        let cell = typed_call!(
            ai_queries::FAMILY,
            0x008d_6f30,
            ai_queries::queries::word_at_40(e, word_as(this))
        )
        .into_ret()
        .u32();
        if cell != 0 {
            let tes = e.global::<u32>(TES_SINGLETON);
            if typed_call!(
                cell_refs::FAMILY,
                0x0045_11e0,
                cell_refs::attach::is_cell_loaded(e, word_as(tes), word_as(cell), word_as(0u32))
            )
            .into_ret()
            .bool()
                && queue_load != 0
            {
                // 0089fa9f: `00458be0` takes two words (RET 8); the third pushed 0 is
                // the last word of `00444850` (RET 0xc).
                let priority = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0045_8be0,
                    crate::cell_refs::tes_p2::tes_get_cell_priority(
                        e,
                        crate::word_as(tes),
                        crate::word_as(cell),
                        crate::word_as(0u32)
                    )
                );
                let loader = e.global::<u32>(MODEL_LOADER);
                typed_call!(
                    cell_refs::FAMILY,
                    0x0044_4850,
                    cell_refs::queue::queue_reference(
                        e,
                        word_as(loader),
                        word_as(this),
                        word_as(priority),
                        word_as(0u32)
                    )
                );
                if typed_call!(
                    game_update::FAMILY,
                    0x0045_0ff0,
                    game_update::cells::cell_is_loaded(e, cell)
                )
                .into_ret()
                .bool()
                {
                    e.vcall(this.addr(), ACTOR_SLOT_240, &args![]);
                } else {
                    e.vcall(this.addr(), ACTOR_SLOT_24C, &args![]);
                }
                typed_call!(
                    dispatch::FAMILY,
                    0x0040_fba0,
                    dispatch::refs::unlock(e, word_as(RESURRECT_LOCK))
                );
                return;
            }
        }
        match e
            .call(MOBILE_OBJECT_GET_DESIRED_PROCESS_LEVEL, &args![this])
            .u32()
        {
            0 => {
                e.vcall(this.addr(), ACTOR_SLOT_240, &args![]);
            }
            1 => {
                e.vcall(this.addr(), ACTOR_SLOT_24C, &args![]);
            }
            2 => {
                e.vcall(this.addr(), ACTOR_SLOT_248, &args![]);
            }
            3 => {
                engine_core::typed_call!(
                    FAMILY,
                    0x0096_d450,
                    super::process_lists::add_reference(
                        e,
                        crate::word_as(PROCESS_LISTS),
                        crate::word_as(this),
                        3u32,
                        0u32,
                        0u32,
                        0u32
                    )
                );
            }
            _ => {}
        }
    }
    typed_call!(
        dispatch::FAMILY,
        0x0040_fba0,
        dispatch::refs::unlock(e, word_as(RESURRECT_LOCK))
    );
}

// Typed from 0089fb80
pub fn fn_0089fb80(e: &mut Engine, this: Ptr<Actor>, flag: u8) {
    let base_data = e.global::<u32>(BASE_DATA_OBJECT);
    if !typed_call!(
        draw::FAMILY,
        0x0047_c850,
        draw::shapes::answers_false(e, base_data)
    )
    .into_ret()
    .bool()
    {
        let mut object = 0;
        if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this)) != 0 {
            let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
            if typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, acquire))
                .into_ret()
                .i32()
                <= 1
            {
                object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
            }
        }
        if object != 0 {
            e.vcall(object, PROCESS_SLOT_468, &args![1u32]);
        } else {
            e.vcall(this.addr(), ACTOR_SLOT_1CC, &args![0u32, 1u32]);
        }
    }
    let extra = extra_data_list_of(e, this.cast());
    let changes = typed_call!(
        extra_data::FAMILY,
        0x0041_8520,
        extra_data::access::container_changes(e, word_as(extra))
    )
    .into_ret()
    .u32();
    let manager = typed_call!(
        forms::FAMILY,
        0x0047_d0b0,
        forms::actor_base_data::path_manager_instance(e)
    )
    .into_ret()
    .u32();
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006e_bd10,
        crate::pathing::path_messages::clear_request_references(
            e,
            crate::word_as(manager),
            crate::word_as(changes)
        )
    );
    engine_core::typed_call!(crate::forms::FAMILY, 0x0057_4920, crate::forms::unplaced_a_005::inventory::ref_reset_inventory(e, crate::word_as(this), crate::word_as(flag)); words this, flag);
    if e.vcall(this.addr(), ACTOR_SLOT_1D0, &args![]).u32() != 0 {
        let form = base_form(e, this.cast());
        let mut npc_form = Ptr::NULL;
        let mut creature_form = Ptr::NULL;
        match form_type(e, form) {
            0x2a => npc_form = form,
            0x2b => creature_form = form,
            _ => {}
        }
        let mut apply = 1u32;
        let package = typed_call!(
            ai_queries::FAMILY,
            0x0093_44a0,
            ai_queries::queries::current_package(e, word_as(this))
        )
        .into_ret()
        .u32();
        if package != 0
            && engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_1b00,
                crate::cell_refs::fields::modelloader_test_bit_21_at_1c(e, crate::word_as(package))
            )
        {
            apply = 0;
        }
        if !npc_form.is_null() {
            e.call(
                NPC_INIT_DEFAULT_WORN,
                &args![npc_form, this, 1u32, apply, 0u32, 1u32],
            );
        } else if !creature_form.is_null() {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x005f_9e00,
                crate::forms::creature::init_default_worn(
                    e,
                    crate::word_as(creature_form),
                    crate::word_as(this),
                    crate::word_as(1u32),
                    crate::word_as(apply),
                    crate::word_as(1u32)
                )
            );
        }
    }
}

// Typed from 0089fcf0
#[allow(clippy::too_many_arguments)]
pub fn fn_0089fcf0(
    e: &mut Engine,
    this: Ptr<Actor>,
    target: Ptr<Actor>,
    group: u32,
    flag_a: u8,
    _unused_3: u32,
    flag_b: u8,
    value: i32,
    _unused_6: u32,
    pretend: u32,
) {
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_7bf0,
        crate::cell_refs::methods::extradataobjects_test_reference_kind_2(e, crate::word_as(this))
    ) || engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_7bd0,
        crate::cell_refs::methods::extradataobjects_test_reference_kind(e, crate::word_as(this))
    ) || target == this
        || e.vcall(this.addr(), ACTOR_SLOT_22C, &args![0u32]).bool()
        || e.mem.u8(this.addr() + 0x118) != 0
    {
        return;
    }
    if flag_a == 0 {
        let kind = e.vcall(this.addr(), ACTOR_SLOT_214, &args![]).i32();
        if kind != 0 && kind != 4 && kind != 9 {
            let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
            if e.vcall(acquire, PROCESS_SLOT_4D4, &args![]).u32() == 0 {
                return;
            }
            let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
            let entry = e.vcall(acquire, PROCESS_SLOT_4D4, &args![]).u32();
            if e.mem.u8(entry + 0xe) <= 0x14 {
                return;
            }
            e.vcall(this.addr(), ACTOR_SLOT_418, &args![]);
        }
    }
    if typed_call!(
        FAMILY,
        0x0087_f9c0,
        actor_core_values::value_15(e, this.cast())
    ) == double_constant(e, ZERO_DOUBLE)
    {
        let distance = engine_core::typed_call!(
            crate::refr_3d::FAMILY,
            0x0057_23b0,
            crate::refr_3d::queries::tes_object_refr_get_distance_from_reference(
                e,
                crate::word_as(this),
                crate::word_as(target),
                0u8,
                0u8
            )
        );
        let quarter_reach = to_float(
            e.vcall(this.addr(), ACTOR_SLOT_REACH, &args![]).f64() * double_constant(e, QUARTER),
        );
        let reach = e.vcall(this.addr(), ACTOR_SLOT_REACH, &args![]).f64();
        if distance as f64 > x87_add(reach, quarter_reach as f64) {
            return;
        }
    }
    let ranked = value > 0;
    let mut combat_value = 0;
    if value == 0 {
        let mut other = this.addr();
        if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this)) != 0 {
            let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
            if e.vcall(acquire, PROCESS_SLOT_52C, &args![]).u32() != 0 {
                let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
                other = e.vcall(acquire, PROCESS_SLOT_52C, &args![]).u32();
            }
        }
        if !target.is_null()
            && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, target)) != 0
        {
            let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, target));
            let result = e
                .vcall(acquire, PROCESS_SLOT_208, &args![target, other])
                .f64();
            combat_value = typed_call!(crt::FAMILY, 0x00ec_62c0, crt::math::ftol2_sse(e, result))
                .into_ret()
                .i32();
        }
    } else {
        combat_value = value;
    }
    let manager = e.global::<u32>(COMBAT_MANAGER);
    if e.vcall(this.addr(), ACTOR_SLOT_428, &args![]).u32() == 0 {
        let process = e.get(this, Actor::pCurrentProcess).addr();
        e.vcall(process, PROCESS_SLOT_2C8, &args![0.0f32]);
        let player_address = e.global::<u32>(PLAYER_CHARACTER);
        if target.addr() == player_address {
            engine_core::typed_call!(
                FAMILY,
                0x0096_7220,
                super::playercharacter_p3::player_character_change_perceived_actor_hostile_status(
                    e,
                    crate::word_as(player_address),
                    crate::word_as(this),
                    1u8
                )
            );
        }
        // The base form's type is read but its result is not used.
        let form = base_form(e, this.cast());
        form_type(e, form);
        if typed_call!(
            interface::FAMILY,
            0x0070_3350,
            interface::interface_cpp::fn_00703350(e)
        )
        .into_ret()
        .u32()
            == this.addr()
        {
            typed_call!(
                interface::FAMILY,
                0x0070_3860,
                interface::interface_cpp::interface_set_crosshair_target_type(e, 0u32)
            );
        }
        let process = e.get(this, Actor::pCurrentProcess).addr();
        let held = e.vcall(process, PROCESS_SLOT_22C, &args![]).u32();
        if held != 0 {
            let held = e.vcall(process, PROCESS_SLOT_22C, &args![]).u32();
            if engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_1b00,
                crate::cell_refs::fields::modelloader_test_bit_21_at_1c(e, crate::word_as(held))
            ) {
                let item = e.vcall(this.addr(), ACTOR_SLOT_3BC, &args![6u32]).u32();
                if item != 0 {
                    // (the compiler also looked at the entry's form type
                    // here, without using it)
                    if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item)) != 0 {
                        let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item))
                            .into_ret()
                            .ptr::<()>();
                        if form_type(e, form) == 0x28 {
                            typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
                        }
                    }
                    let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
                    engine_core::typed_call!(
                        FAMILY,
                        0x0088_c650,
                        super::actor_p2_equip::queue_equip_object(
                            e,
                            crate::word_as(this),
                            crate::word_as(form),
                            crate::word_as(1u32),
                            engine_core::Ptr::new(0),
                            1u8,
                            0u8,
                            1u8
                        )
                    );
                    delete_entry(e, Ptr::new(item));
                }
            }
        }
        typed_call!(
            FAMILY,
            0x0088_1680,
            actor_core_packages::end_interrupt_package(e, this.cast(), false)
        );
        let process = e.get(this, Actor::pCurrentProcess).addr();
        e.vcall(process, PROCESS_SLOT_214, &args![]);
        let kind = e.vcall(this.addr(), ACTOR_SLOT_214, &args![]).i32();
        if kind == 4 || e.vcall(this.addr(), ACTOR_SLOT_214, &args![]).i32() == 9 {
            e.vcall(this.addr(), ACTOR_SLOT_418, &args![]);
        }
        let mut controller = 0;
        if group != 0 {
            controller = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0099_22b0,
                crate::ai::combat_decisions::combat_manager_add_group_member(
                    e,
                    crate::word_as(manager),
                    crate::word_as(this),
                    crate::word_as(group)
                )
            ))
            .u32();
        } else if !target.is_null() {
            controller = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0099_2110,
                crate::ai::combat_decisions::combat_manager_add_combatant(
                    e,
                    crate::word_as(manager),
                    crate::word_as(this),
                    crate::word_as(target),
                    crate::word_as(combat_value),
                    crate::word_as(u32::from(ranked))
                )
            ))
            .u32();
        } else if pretend != 0 {
            controller = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0099_23d0,
                crate::ai::combat_decisions::combat_manager_add_pretend_combatant(
                    e,
                    crate::word_as(manager),
                    crate::word_as(this),
                    crate::word_as(pretend)
                )
            ))
            .u32();
        }
        if flag_b != 0 && controller != 0 {
            engine_core::typed_call!(
                FAMILY,
                0x008d_0600,
                super::process_lists::print_lists(
                    e,
                    crate::word_as(controller),
                    crate::word_as(target),
                    0u32
                )
            );
        }
        if flag_a != 0 && controller != 0 {
            typed_call!(FAMILY, 0x008a_0250, fn_008a0250(e, Ptr::new(controller)));
        }
        let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
        e.vcall(acquire, PROCESS_SLOT_28, &args![]);
        if controller != 0 {
            let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
            e.vcall(acquire, PROCESS_SLOT_710, &args![this]);
            e.vcall(
                this.addr(),
                ACTOR_SLOT_ADD_PACKAGE,
                &args![controller, 0u32, 1u32],
            );
            e.mem.set_u8(this.addr() + 0x104, 1);
        } else {
            e.mem.set_u8(this.addr() + 0x104, 0);
        }
    } else if e.vcall(this.addr(), ACTOR_SLOT_428, &args![]).u32() != 0 {
        if !target.is_null() {
            let controller = typed_call!(FAMILY, 0x008a_0330, fn_008a0330(e, this))
                .into_ret()
                .u32();
            if typed_call!(
                magic::FAMILY,
                0x0040_30b0,
                magic::alchemy_item::addiction_item(e, word_as(controller))
            )
            .into_ret()
            .u32()
                != target.addr()
            {
                let controller = typed_call!(FAMILY, 0x008a_0330, fn_008a0330(e, this))
                    .into_ret()
                    .u32();
                engine_core::typed_call!(
                    FAMILY,
                    0x0097_f930,
                    super::methods::combat_controller_add_target(
                        e,
                        crate::word_as(controller),
                        crate::word_as(target),
                        crate::word_as(combat_value),
                        u32::from(ranked),
                        0.0f32,
                        0.0f32
                    )
                );
                return;
            }
        }
        if group != 0 {
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0099_22b0,
                crate::ai::combat_decisions::combat_manager_add_group_member(
                    e,
                    crate::word_as(manager),
                    crate::word_as(this),
                    crate::word_as(group)
                )
            );
        }
    }
}

// Typed from 008a0270
pub fn fn_008a0270(e: &mut Engine, this: Ptr<Actor>, ignore_searching: u8) -> u8 {
    if this.addr() == e.global::<u32>(PLAYER_CHARACTER) {
        return 0;
    }
    if e.get(this, Actor::pCurrentProcess).is_null() {
        return 0;
    }
    let in_combat = e.mem.u8(this.addr() + 0x104);
    if in_combat != 0 && ignore_searching != 0 && e.mem.u8(this.addr() + 0x127) != 0 {
        return 0;
    }
    in_combat
}

// Typed from 008a0360
/// The target of the actor's combat controller (slot `0x428`), or 0.
pub fn fn_008a0360(e: &mut Engine, this: Ptr<Actor>) -> u32 {
    let controller = e.vcall(this.addr(), ACTOR_SLOT_428, &args![]).u32();
    if controller != 0 {
        typed_call!(
            magic::FAMILY,
            0x0040_30b0,
            magic::alchemy_item::addiction_item(e, word_as(controller))
        )
        .into_ret()
        .u32()
    } else {
        0
    }
}

/// The player's control flag test in [`fn_008a03a0`] (`005a03f0` with flag 1, called at
/// `0x8A04B2`: `+0x680` bit 0). JIP LN NVSE's G126 (`GetControlFlagHook`, JIP's own) replaces
/// the call: the seam is asked with the player and its answer's low byte is the test's result
/// (the call not made). With the word's `INSTALLED` bit clear: one load, then the exe's call.
#[inline]
fn player_controls_test(e: &mut Engine, player: u32) -> bool {
    if e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0 {
        if let Some(answer) = e.site(0x008a_04b2, &[player]) {
            return answer & 0xff != 0;
        }
    }
    typed_call!(
        game_update::FAMILY,
        0x005a_03f0,
        game_update::readers::controls_disabled(e, player, 1u32)
    )
    .into_ret()
    .bool()
}

// Typed from 008a03a0
pub fn fn_008a03a0(e: &mut Engine, this: Ptr<Actor>) {
    let fader = e.global::<u32>(FADER_MANAGER);
    let alpha = engine_core::typed_call!(crate::interface::FAMILY,0x0070_14e0,crate::interface::faders::alpha(e,engine_core::Ptr::new(fader),1i32); registers fader, 1u32).f32();
    if alpha as f64 > double_constant(e, ZERO_DOUBLE) {
        return;
    }
    if typed_call!(leaf::FAMILY, 0x0057_6d30, leaf::form_flag_200000(e, this)) {
        return;
    }
    if !typed_call!(
        ai_queries::FAMILY,
        0x0049_3bb0,
        ai_queries::queries::byte_at_104(e, word_as(this))
    )
    .into_ret()
    .bool()
    {
        return;
    }
    let mut controller = typed_call!(FAMILY, 0x008a_0330, fn_008a0330(e, this))
        .into_ret()
        .u32();
    if controller == 0 {
        return;
    }
    if engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0098_1450,
        crate::ai::process_tasks::combatcontroller_test_b_stop_combat(
            e,
            crate::word_as(controller)
        )
    ) {
        e.vcall(this.addr(), ACTOR_SLOT_STOP_COMBAT, &args![0u32]);
        return;
    }
    let mut target = typed_call!(
        magic::FAMILY,
        0x0040_30b0,
        magic::alchemy_item::addiction_item(e, word_as(controller))
    )
    .into_ret()
    .u32();
    if target != 0
        && !engine_core::typed_call!(
            FAMILY,
            0x0097_fa10,
            super::methods::combat_controller_is_actora_combat_target(
                e,
                crate::word_as(controller),
                crate::word_as(target)
            )
        )
    {
        e.vcall(this.addr(), ACTOR_SLOT_STOP_COMBAT, &args![target]);
        controller = e.vcall(this.addr(), ACTOR_SLOT_428, &args![]).u32();
        if controller == 0 {
            return;
        }
        target = typed_call!(
            magic::FAMILY,
            0x0040_30b0,
            magic::alchemy_item::addiction_item(e, word_as(controller))
        )
        .into_ret()
        .u32();
    }
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_7bf0,
        crate::cell_refs::methods::extradataobjects_test_reference_kind_2(e, crate::word_as(this))
    ) {
        return;
    }
    let player_address = e.global::<u32>(PLAYER_CHARACTER);
    if target == player_address && player_controls_test(e, player_address) {
        return;
    }
    if target != 0 {
        let protected = e.vcall(target, ACTOR_SLOT_22C, &args![0u32]).bool();
        let unsuitable = (protected && !e.vcall(target, ACTOR_SLOT_2E8, &args![]).bool())
            || typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, target))
            || typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, target))
            || engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_7bd0,
                crate::cell_refs::methods::extradataobjects_test_reference_kind(
                    e,
                    crate::word_as(target)
                )
            );
        if unsuitable {
            e.vcall(this.addr(), ACTOR_SLOT_STOP_COMBAT, &args![target]);
            return;
        }
    }
    if target == player_address
        && engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x008a_8230,
            crate::ai::run_008a81e0::fn_008a8230(
                e,
                crate::word_as(player_address),
                crate::word_as(this)
            )
        ))
        .i32()
            > 0
    {
        engine_core::typed_call!(
            FAMILY,
            0x0093_a690,
            super::methods::player_character_add_actor_to_player_combat_list(
                e,
                crate::word_as(player_address),
                crate::word_as(this)
            )
        );
    }
    if engine_core::typed_call!(
        FAMILY,
        0x0098_18b0,
        super::methods::combatcontroller_test_p_combat_state(e, crate::word_as(controller))
    ) {
        let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
        e.vcall(acquire, PROCESS_SLOT_64C, &args![]);
    } else {
        let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
        e.vcall(acquire, PROCESS_SLOT_630, &args![target]);
    }
    typed_call!(
        dispatch::FAMILY,
        0x0048_3710,
        dispatch::refs::nothing_1(e, COMBAT_START_GUARD)
    );
    if typed_call!(
        FAMILY,
        0x0093_1850,
        super::mobile_object::current_process_type(e, word_as(this))
    )
    .into_ret()
    .i32()
        == 0
    {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0097_da50,
            crate::ai::combat_decisions::update_combat_controller(e, crate::word_as(controller))
        );
    } else {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0097_e4b0,
            crate::dispatch::unplaced_b_g2::combat_controller_update(e, crate::word_as(controller))
        );
    }
    typed_call!(
        dispatch::FAMILY,
        0x0048_3710,
        dispatch::refs::nothing_1(e, COMBAT_START_GUARD)
    );
}

// Typed from 008a05f0
pub fn fn_008a05f0(e: &mut Engine, this: Ptr<Actor>) {
    if e.vcall(this.addr(), ACTOR_SLOT_428, &args![]).u32() != 0 {
        typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words this);
        return;
    }
    let process = e.get(this, Actor::pCurrentProcess).addr();
    let kind = match typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process)) {
        1 => 1u32,
        2 => 2,
        _ => 4,
    };
    e.vcall(process, PROCESS_SLOT_54, &args![this, kind]);
}

// Typed from 008a0680
pub fn fn_008a0680(e: &mut Engine, this: Ptr<Actor>, first: u32, second: u32) {
    let controller = e.vcall(this.addr(), ACTOR_SLOT_428, &args![]).u32();
    if controller != 0 {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0097_efe0,
            crate::ai::process_actions::actor_update_clock_value(
                e,
                crate::word_as(controller),
                first,
                second
            )
        );
    }
}

/// `CombatDialogueManager::StartDialogue_ov2` (Xbox PDB): thiscall on the
/// manager with the speaker, the target and four numbers.
/// The `CombatDialogueManager` singleton pointer.
const COMBAT_DIALOGUE_MANAGER: u32 = 0x011f_1708;
/// Returns the object at `this + 0x30` of a base form (`005d8a70` is called
/// with it); the result goes to `008256d0`.
const FORM_SUB_OBJECT_ACCESSOR: u32 = 0x005d_8a70;
/// Process virtual slot `0x504` (target, flag): returns the detection record
/// of the target, or 0.
const PROCESS_SLOT_504: u32 = 0x504;
/// Process virtual slot `0xf0`: creates a detection record (target, level,
/// flag, detection, 0, flag, 1).
const PROCESS_SLOT_F0: u32 = 0xf0;
/// Process virtual slot `0x33c` (13 words).
const PROCESS_SLOT_33C: u32 = 0x33c;
/// `Actor` virtual slot `0x100` (a bool on the target).
const ACTOR_SLOT_100: u32 = 0x100;
/// `Actor` virtual slot `0x48` (takes a flag mask).
const ACTOR_SLOT_48: u32 = 0x48;
/// `Actor` virtual slot `0x304` (bool).
const ACTOR_SLOT_304: u32 = 0x304;
/// `Actor` virtual slot `0x37c`.
const ACTOR_SLOT_37C: u32 = 0x37c;
/// `Actor` virtual slot `0x42c` (returns an actor: the one this actor is
/// attacking or following).
const ACTOR_SLOT_42C: u32 = 0x42c;
/// `Actor` virtual slot `0x21c` (bool).
const ACTOR_SLOT_21C: u32 = 0x21c;
/// `Actor` virtual slot `0x460` (target, float).
const ACTOR_SLOT_460: u32 = 0x460;
/// `Actor` virtual slot `0x474` (flag).
const ACTOR_SLOT_474: u32 = 0x474;
/// Settings read by `fn_008987f0`: detection threshold (`float`), the
/// `float` that is unused afterwards, the friend-hit limits (ints) and the
/// float passed to slot `0x460`.
const DETECTION_THRESHOLD_SETTING: u32 = 0x011c_df10;
const UNUSED_FLOAT_SETTING: u32 = 0x011c_d45c;
const FRIEND_HIT_LIMIT_SETTINGS: [u32; 4] = [0x011c_d204, 0x011c_d5b0, 0x011c_d4b4, 0x011c_d468];
const SLOT_460_FLOAT_SETTING: u32 = 0x011d_13e0;

// Typed from 008987f0
pub fn fn_008987f0(e: &mut Engine, this: Ptr<Actor>, target: Ptr<Actor>, param: u32) {
    // The exe's frame (`SUB ESP,0x80` under `EBP`): the detection bytes at +0x5b and +0x65
    // (`EBP-0x25`, `EBP-0x1b`), the reaction byte at +0x47 (`EBP-0x39`), the fight reaction
    // at +0x24 (`EBP-0x5c`) and its byte at +0x23 (`EBP-0x5d`).
    e.with_stack(0x80, |e, frame| {
        detect_in_frame(e, this, target, param, frame.addr())
    });
}

/// [`fn_008987f0`] in the exe's frame (`frame` is its lowest address).
fn detect_in_frame(e: &mut Engine, this: Ptr<Actor>, target: Ptr<Actor>, param: u32, frame: u32) {
    if e.vcall(this.addr(), ACTOR_SLOT_22C, &args![0u32]).bool() {
        return;
    }
    if typed_call!(
        FAMILY,
        0x008a_ce90,
        actor_life_state::is_ghost(e, this.cast())
    ) != 0
    {
        return;
    }
    if target == this {
        return;
    }
    let package = typed_call!(
        FAMILY,
        0x0088_1510,
        actor_core_packages::package_set_as_current(e, this.cast())
    );
    if typed_call!(
        dispatch::FAMILY,
        0x004f_8960,
        dispatch::refs::word_108(e, word_as(this))
    )
    .into_ret()
    .i32()
        == 4
    {
        let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
        if e.vcall(acquire, PROCESS_SLOT_52C, &args![]).u32() == target.addr() {
            return;
        }
    }
    let mut weapon_flag = 0u8;
    let mut deferred_alarm = false;
    let mut alarmed = false;
    let controller = e.vcall(this.addr(), ACTOR_SLOT_428, &args![]).u32();
    let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
    let process_type = typed_call!(
        FAMILY,
        0x0093_1850,
        super::mobile_object::current_process_type(e, word_as(this))
    )
    .into_ret()
    .i32();
    let weapon = if target.is_null() {
        0
    } else {
        typed_call!(
            FAMILY,
            0x008a_1710,
            super::actor_update::current_weapon(e, word_as(target))
        )
        .into_ret()
        .u32()
    };
    if weapon != 0
        && typed_call!(FAMILY, 0x0089_8fd0, fn_00898fd0(e, Ptr::new(weapon)))
            .into_ret()
            .bool()
    {
        weapon_flag = 1;
    }
    let player_address = e.global::<u32>(PLAYER_CHARACTER);
    let already_target = controller != 0
        && engine_core::typed_call!(
            FAMILY,
            0x0097_fa10,
            super::methods::combat_controller_is_actora_combat_target(
                e,
                crate::word_as(controller),
                crate::word_as(target)
            )
        );
    if !already_target {
        // Two bytes the detection call writes (the second preset to 1).
        let (flags, flags_second) = (frame + 0x5b, frame + 0x65);
        e.mem.set_u8(flags_second, 1);
        let detection = typed_call!(
            FAMILY,
            0x008a_0d10,
            actor_get_detection_level_against_actor(
                e,
                word_as(this),
                word_as(0u32),
                word_as(target),
                word_as(flags),
                word_as(1u32),
                word_as(1u32),
                word_as(1u32),
                word_as(flags_second)
            )
        )
        .into_ret()
        .i32();
        let mut level = 0u32;
        let setting = typed_call!(
            game_update::FAMILY,
            0x0040_3e20,
            game_update::readers::setting_float(e, DETECTION_THRESHOLD_SETTING)
        )
        .into_ret()
        .u32();
        if (e.mem.f32(setting) as f64) < detection as f64 {
            level = 3;
        }
        if process_type == 0 {
            let mut record = e
                .vcall(acquire, PROCESS_SLOT_504, &args![target, 0u32])
                .u32();
            if record == 0 && e.vcall(target.addr(), ACTOR_SLOT_100, &args![]).bool() {
                record = e
                    .vcall(
                        acquire,
                        PROCESS_SLOT_F0,
                        &args![
                            target,
                            level,
                            u32::from(e.mem.u8(flags)),
                            detection,
                            0u32,
                            u32::from(e.mem.u8(flags_second)),
                            1u32
                        ],
                    )
                    .u32();
            }
            e.mem.set_u32(record + 8, detection as u32);
            e.mem.set_u32(record + 4, level);
            let detected_flag = e.mem.u8(flags);
            e.mem.set_u8(record + 0x1e, detected_flag);
            let second_flag = e.mem.u8(flags_second);
            e.mem.set_u8(record + 0x1c, second_flag);
            e.mem.set_u8(record + 0x1d, 1);
        }
        // The value of this setting is read; nothing uses it afterwards.
        typed_call!(
            game_update::FAMILY,
            0x0040_3e20,
            game_update::readers::setting_float(e, UNUSED_FLOAT_SETTING)
        );
        if package != 0 {
            typed_call!(
                forms::FAMILY,
                0x0067_a770,
                forms::package_flags::pack_flag_8000000_clear(e, package)
            );
        }
        if target.addr() == player_address
            && (controller == 0
                || !engine_core::typed_call!(
                    FAMILY,
                    0x0097_fa10,
                    super::methods::combat_controller_is_actora_combat_target(
                        e,
                        crate::word_as(controller),
                        crate::word_as(player_address)
                    )
                ))
        {
            let reaction_flag = frame + 0x47;
            e.mem.set_u8(reaction_flag, 0);
            let reaction = typed_call!(
                FAMILY,
                0x008b_87a0,
                actor_factions::faction_fight_reaction(
                    e,
                    this.cast(),
                    word_as(player_address),
                    word_as(reaction_flag)
                )
            );
            if reaction == 3 || reaction == 2 {
                if engine_core::typed_call!(
                    crate::scripts::FAMILY,
                    0x005a_3790,
                    crate::scripts::conditions_p2::fn_005a3790(e, crate::word_as(this))
                ) {
                    return;
                }
                let setting_address = match (reaction == 3, controller != 0) {
                    (true, true) => FRIEND_HIT_LIMIT_SETTINGS[0],
                    (true, false) => FRIEND_HIT_LIMIT_SETTINGS[1],
                    (false, true) => FRIEND_HIT_LIMIT_SETTINGS[2],
                    (false, false) => FRIEND_HIT_LIMIT_SETTINGS[3],
                };
                let pointer = typed_call!(
                    multibound::FAMILY,
                    0x0043_d4d0,
                    multibound::getters::setting_value(e, word_as(setting_address))
                )
                .into_ret()
                .u32();
                let limit = e.mem.u32(pointer) as i32;
                if limit > 0 {
                    if limit >= 1000 {
                        let extra = extra_data_list_of(e, this.cast());
                        typed_call!(
                            extra_data::FAMILY,
                            0x0042_2670,
                            extra_data::followers::remove_friend_hits(e, word_as(extra))
                        );
                    }
                    let extra = extra_data_list_of(e, this.cast());
                    let hits = typed_call!(
                        extra_data::FAMILY,
                        0x0042_2590,
                        extra_data::followers::add_friend_hit(e, word_as(extra))
                    )
                    .into_ret()
                    .i32();
                    e.vcall(this.addr(), ACTOR_SLOT_48, &args![0x8000_0000u32]);
                    if hits <= limit {
                        if typed_call!(
                            FAMILY,
                            0x008a_67f0,
                            actor_packages::is_talking(e, this.cast())
                        ) {
                            return;
                        }
                        if typed_call!(
                            FAMILY,
                            0x0093_36c0,
                            mobile_object::is_in_dialogue(e, this.cast())
                        ) {
                            return;
                        }
                        if typed_call!(
                            FAMILY,
                            0x008a_78f0,
                            actor_ammo::should_skip_fall_out_behavior(e, this.cast(), 5u32)
                        ) {
                            return;
                        }
                        let manager = e.global::<u32>(COMBAT_DIALOGUE_MANAGER);
                        engine_core::typed_call!(super::FAMILY,0x0098_39b0,super::dialogue::start_line(e,crate::word_as(manager),crate::word_as(this),crate::word_as(target),crate::word_as(2u32),crate::word_as(2u32),crate::word_as(1u32),crate::word_as(0u32)); words manager, this, target, 2u32, 2u32, 1u32, 0u32);
                        return;
                    }
                }
            }
            if engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_7790,
                crate::cell_refs::refr_ownership::owner(e, crate::word_as(this))
            ) != 0
            {
                let owner = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_7790,
                    crate::cell_refs::refr_ownership::owner(e, crate::word_as(this))
                ))
                .ptr::<()>();
                let owner_actor = if form_type(e, owner) == 8 {
                    engine_core::typed_call!(
                        FAMILY,
                        0x0097_0b30,
                        super::process_lists::pick_actor_in_faction(
                            e,
                            crate::word_as(PROCESS_LISTS),
                            crate::word_as(owner),
                            0u8,
                            1u8
                        )
                    )
                } else {
                    engine_core::typed_call!(
                        FAMILY,
                        0x0097_0a20,
                        super::process_lists::get_actor_ref_in_high(
                            e,
                            crate::word_as(PROCESS_LISTS),
                            crate::word_as(owner),
                            0u32
                        )
                    )
                };
                if owner_actor != 0 {
                    typed_call!(
                        FAMILY,
                        0x008c_0460,
                        actor_p7::attack_alarm(
                            e,
                            word_as(owner_actor),
                            target.cast(),
                            word_as(u32::from(weapon_flag)),
                            1u32
                        )
                    );
                }
            }
            typed_call!(
                FAMILY,
                0x008c_0460,
                actor_p7::attack_alarm(
                    e,
                    this.cast(),
                    target.cast(),
                    word_as(u32::from(weapon_flag)),
                    1u32
                )
            );
            alarmed = true;
        }
        if target.addr() != player_address
            && e.vcall(this.addr(), ACTOR_SLOT_304, &args![]).bool()
            && controller == 0
            && e.vcall(target.addr(), ACTOR_SLOT_218, &args![]).bool()
            && e.vcall(target.addr(), ACTOR_SLOT_218, &args![]).bool()
            && e.vcall(target.addr(), ACTOR_SLOT_37C, &args![]).u32() != 0
        {
            if !alarmed {
                typed_call!(
                    FAMILY,
                    0x008c_0460,
                    actor_p7::attack_alarm(
                        e,
                        this.cast(),
                        target.cast(),
                        word_as(u32::from(weapon_flag)),
                        1u32
                    )
                );
            }
            return;
        }
        if typed_call!(
            FAMILY,
            0x008b_0670,
            actor_reactions::should_attack_engaged(e, this.cast(), target.cast())
        ) {
            let related = target.addr() == player_address
                || e.vcall(target.addr(), ACTOR_SLOT_42C, &args![]).u32() == this.addr()
                || (typed_call!(
                    FAMILY,
                    0x008b_0ba0,
                    actor_reactions::process_slot_52c(e, target.cast())
                ) == player_address
                    && e.vcall(target.addr(), ACTOR_SLOT_42C, &args![]).u32() == player_address);
            if related && this.addr() != player_address {
                let mut should_attack = 0u32;
                let (state, state_byte) = (frame + 0x24, frame + 0x23);
                let reaction = (typed_call!(
                    FAMILY,
                    0x008b_87a0,
                    actor_factions::faction_fight_reaction(
                        e,
                        this.cast(),
                        target.cast(),
                        word_as(state_byte)
                    )
                ) as u32);
                e.mem.set_u32(state, reaction);
                if !typed_call!(
                    FAMILY,
                    0x008b_ffc0,
                    actor_p7::is_angry_with_player(e, this.cast())
                ) && e.mem.u8(state_byte) == 0
                    && typed_call!(
                        FAMILY,
                        0x008b_06d0,
                        actor_reactions::should_attack_actor(
                            e,
                            this.cast(),
                            target.cast(),
                            false,
                            Ptr::new(state),
                            false
                        )
                    )
                {
                    should_attack = 1;
                }
                if controller == 0
                    && !e.vcall(target.addr(), ACTOR_SLOT_304, &args![]).bool()
                    && target.addr() == player_address
                {
                    if e.vcall(this.addr(), ACTOR_SLOT_428, &args![]).u32() == 0
                        && !typed_call!(
                            ai_queries::FAMILY,
                            0x008a_6650,
                            ai_queries::queries::is_fleeing(e, word_as(this), word_as(0u32))
                        )
                        .into_ret()
                        .bool()
                        && !alarmed
                    {
                        if e.vcall(this.addr(), ACTOR_SLOT_21C, &args![]).bool() {
                            let extra = extra_data_list_of(e, this.cast());
                            if typed_call!(
                                extra_data::FAMILY,
                                0x0041_8660,
                                extra_data::access::ownership(e, word_as(extra))
                            )
                            .into_ret()
                            .u32()
                                != 0
                            {
                                let extra = extra_data_list_of(e, this.cast());
                                let owner = typed_call!(
                                    extra_data::FAMILY,
                                    0x0041_8660,
                                    extra_data::access::ownership(e, word_as(extra))
                                )
                                .into_ret()
                                .u32();
                                typed_call!(
                                    FAMILY,
                                    0x008b_fa40,
                                    actor_p7::steal_alarm(
                                        e,
                                        word_as(player_address),
                                        this.cast(),
                                        0u32,
                                        1u32,
                                        0u32,
                                        owner
                                    )
                                );
                            }
                        } else {
                            typed_call!(
                                FAMILY,
                                0x008c_0460,
                                actor_p7::attack_alarm(
                                    e,
                                    this.cast(),
                                    target.cast(),
                                    word_as(u32::from(weapon_flag)),
                                    1u32
                                )
                            );
                        }
                    } else {
                        let setting = typed_call!(
                            game_update::FAMILY,
                            0x0040_3e20,
                            game_update::readers::setting_float(e, SLOT_460_FLOAT_SETTING)
                        )
                        .into_ret()
                        .u32();
                        let value = e.mem.f32(setting);
                        e.vcall(this.addr(), ACTOR_SLOT_460, &args![target, value]);
                        deferred_alarm = true;
                    }
                }
                e.vcall(
                    acquire,
                    PROCESS_SLOT_33C,
                    &args![
                        this,
                        target,
                        1u32,
                        1u32,
                        0u32,
                        0u32,
                        0u32,
                        should_attack,
                        0u32,
                        0u32,
                        should_attack,
                        0u32,
                        0u32
                    ],
                );
            }
        }
        if this.addr() != player_address
            || typed_call!(
                ai_queries::FAMILY,
                0x0049_3bb0,
                ai_queries::queries::byte_at_104(e, word_as(target))
            )
            .into_ret()
            .bool()
        {
            e.vcall(this.addr(), ACTOR_SLOT_474, &args![1u32]);
        }
        let mut base = typed_call!(
            extra_data::FAMILY,
            0x0041_81e0,
            extra_data::access::save_form(e, word_as(this))
        )
        .into_ret()
        .u32();
        if base != 0 {
            let part = engine_core::typed_call!(
                engine_core::typed::shared::FAMILY,
                0x005d_8a70,
                engine_core::typed::shared::address_plus_2c(e, crate::word_as(base + 0x30))
            );
            if typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, part)) {
                base = typed_call!(
                    extra_data::FAMILY,
                    0x0041_81e0,
                    extra_data::access::save_form(e, word_as(this))
                )
                .into_ret()
                .u32();
            }
        }
        if target.addr() == player_address {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0047_ead0,
                crate::forms::actor_data_factions::flag_player_factions(
                    e,
                    crate::word_as(base + 0x30),
                    1u32
                )
            );
        }
    }
    if !alarmed
        && deferred_alarm
        && !typed_call!(
            ai_queries::FAMILY,
            0x0049_3bb0,
            ai_queries::queries::byte_at_104(e, word_as(this))
        )
        .into_ret()
        .bool()
    {
        if e.vcall(this.addr(), ACTOR_SLOT_21C, &args![]).bool() {
            let extra = extra_data_list_of(e, this.cast());
            if typed_call!(
                extra_data::FAMILY,
                0x0041_8660,
                extra_data::access::ownership(e, word_as(extra))
            )
            .into_ret()
            .u32()
                != 0
            {
                let extra = extra_data_list_of(e, this.cast());
                let owner = typed_call!(
                    extra_data::FAMILY,
                    0x0041_8660,
                    extra_data::access::ownership(e, word_as(extra))
                )
                .into_ret()
                .u32();
                typed_call!(
                    FAMILY,
                    0x008b_fa40,
                    actor_p7::steal_alarm(
                        e,
                        word_as(player_address),
                        this.cast(),
                        0u32,
                        1u32,
                        0u32,
                        owner
                    )
                );
            }
        } else {
            typed_call!(
                FAMILY,
                0x008c_0460,
                actor_p7::attack_alarm(
                    e,
                    this.cast(),
                    target.cast(),
                    word_as(u32::from(weapon_flag)),
                    1u32
                )
            );
        }
    }
    let controller = e.vcall(this.addr(), ACTOR_SLOT_428, &args![]).u32();
    if controller != 0 {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0097_f580,
            crate::ai::process_actions::combatcontroller_update_get_target(
                e,
                crate::word_as(controller),
                crate::word_as(target),
                crate::word_as(param)
            )
        );
    }
}

/// The `VATS` singleton (the address the code passes as `this` of the
/// `VATS` calls and of the accessor `0044ddc0`; the dword at `+8` is 4 while
/// a VATS action plays).
const VATS_OBJECT: u32 = 0x011f_2250;
/// The pointer to the actor VATS is acting for.
const VATS_ACTOR: u32 = 0x011f_21f0;
/// The RTTI type descriptor of `MagicItem` (the class the default object
/// number 5 is cast to).
const RTTI_TYPE_MAGIC_ITEM: u32 = 0x0118_3140;
/// Offset of the magic caster embedded in an `Actor`.
const ACTOR_MAGIC_CASTER_OFFSET: u32 = 0x88;
/// Magic caster virtual slot `0x40`.
const MAGIC_CASTER_SLOT_40: u32 = 0x40;
/// Magic caster virtual slot `0x48`.
const MAGIC_CASTER_SLOT_48: u32 = 0x48;
const DEBUG_DRAW_SETTING: u32 = 0x011d_f838;
const DEBUG_DRAW_DURATION: u32 = 0x011d_f754;
/// `800.0f` and `0.1f` (the scales applied to the arrow vector).
const ARROW_LENGTH_SCALE: u32 = 0x0102_2454;
const ARROW_WIDTH_SCALE: u32 = 0x0101_e2bc;
/// Process virtual slot `0x460`: returns the address of a vector (the weapon
/// bone offset the debug arrow starts from).
const PROCESS_SLOT_460: u32 = 0x460;
/// Process virtual slot `0x448`.
const PROCESS_SLOT_448: u32 = 0x448;
/// The integer setting passed to `008bc240` when slot `0x21c` is false.
const WORD_SETTING_3B4: u32 = 0x011c_d3b4;
/// Process virtual slot `0x274`.
const PROCESS_SLOT_274: u32 = 0x274;
/// `0097f7d0`: thiscall on the combat controller, taking the target.
/// `BSSoundHandle::SetPosition` (Xbox PDB): the three coordinates.
const SOUND_HANDLE_SET_POSITION_XYZ: u32 = 0x00ad_8b60;
// `BSSoundHandle::SetObjectToFollow` (Xbox PDB).

// Typed from 00899200
pub fn fn_00899200(e: &mut Engine, this: Ptr<Actor>, flag_a: u8, flag_b: u8) {
    if typed_call!(
        FAMILY,
        0x008c_7aa0,
        super::actor_update::thread_is_special(e)
    )
    .into_ret()
    .bool()
    {
        let tes = typed_call!(FAMILY, 0x0045_37b0, super::actor_update::current_object(e))
            .into_ret()
            .u32();
        engine_core::typed_call!(
            crate::task_queue::FAMILY,
            0x0087_b040,
            crate::task_queue::interface::fn_0087b040(
                e,
                crate::word_as(tes),
                crate::word_as(this),
                crate::word_as(flag_a),
                crate::word_as(flag_b)
            )
        );
        return;
    }
    let caster = this.addr() + ACTOR_MAGIC_CASTER_OFFSET;
    if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, VATS_OBJECT)) == 4
        && this.addr() == e.global::<u32>(VATS_ACTOR)
    {
        let process = e.get(this, Actor::pCurrentProcess).addr();
        let weapon_entry = e
            .vcall(process, PROCESS_SLOT_CURRENT_WEAPON, &args![])
            .u32();
        let weapon_form = if weapon_entry != 0 {
            let weapon_entry = e
                .vcall(process, PROCESS_SLOT_CURRENT_WEAPON, &args![])
                .u32();
            typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, weapon_entry))
        } else {
            0
        };
        let action = engine_core::typed_call!(
            FAMILY,
            0x009c_71c0,
            super::components::vats_get_current_action(e, crate::word_as(VATS_OBJECT))
        );
        if action != 0 {
            if weapon_form != 0
                && engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0052_4b40,
                    crate::forms::operations::tesobjectweap_address_of_data(
                        e,
                        crate::word_as(weapon_form)
                    )
                )
            {
                let shots = e.mem.u8(action + 8);
                e.mem.set_u8(action + 8, shots.wrapping_sub(1));
            } else {
                let reference = e.mem.u32(action + 0xc);
                if e.mem.u8(action + 7) != 0
                    && !e.vcall(reference, 0x234, &args![]).bool()
                    && e.vcall(reference, 0x100, &args![]).bool()
                {
                    let object = engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0058_db10,
                        crate::forms::bgs_default_object_manager::get_default_object(e, 5u32)
                    );
                    if object != 0 {
                        let item = typed_call!(
                            crt::FAMILY,
                            0x00ec_43fb,
                            crt::rtti::rt_dyn_cast(
                                e,
                                object,
                                0u32,
                                RTTI_TYPE_TES_FORM,
                                RTTI_TYPE_MAGIC_ITEM,
                                0u32
                            )
                        )
                        .into_ret()
                        .u32();
                        e.vcall(caster, MAGIC_CASTER_SLOT_40, &args![item]);
                        let reference = e.mem.u32(action + 0xc);
                        let source = if reference != 0 { reference + 0x94 } else { 0 };
                        e.vcall(caster, MAGIC_CASTER_SLOT_48, &args![source]);
                        if engine_core::typed_call!(
                            crate::magic::FAMILY,
                            0x0081_5870,
                            crate::magic::magic_caster::magic_caster_release_cast(
                                e,
                                crate::word_as(caster),
                                0u32
                            )
                        ) {
                            engine_core::typed_call!(
                                crate::forms::FAMILY,
                                0x004d_5c60,
                                crate::forms::operations::misc_stat_manager_increment(
                                    e,
                                    crate::word_as(0x15u32)
                                )
                            );
                        }
                    }
                }
            }
        }
    }
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_03f0,
        crate::cell_refs::methods::tes_query_setting_value_address_int(
            e,
            crate::word_as(DEBUG_DRAW_SETTING)
        )
    ))
    .i32()
        > 1
    {
        draw_hit_arrow(e, this);
    }
    let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
    e.vcall(acquire, PROCESS_SLOT_448, &args![1u32]);
    if e.vcall(this.addr(), ACTOR_SLOT_21C, &args![]).bool() {
        let form = base_form(e, this.cast());
        let word = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005f_beb0,
            crate::forms::entry_conditions::tescreature_query_setting_value_address(
                e,
                crate::word_as(form)
            )
        );
        typed_call!(
            FAMILY,
            0x008b_c240,
            actor_p6::set_action_value(e, this.cast(), word)
        );
    } else {
        let setting = typed_call!(
            multibound::FAMILY,
            0x0043_d4d0,
            multibound::getters::setting_value(e, word_as(WORD_SETTING_3B4))
        )
        .into_ret()
        .u32();
        let word = e.mem.u32(setting);
        typed_call!(
            FAMILY,
            0x008b_c240,
            actor_p6::set_action_value(e, this.cast(), word)
        );
    }
    if flag_b == 0 {
        return;
    }

    let mut found = false;
    let mut hit_target = 0u32;
    let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
    if acquire != 0 {
        let holder = e.vcall(acquire, PROCESS_SLOT_27C, &args![]).u32();
        if holder != 0
            && typed_call!(
                FAMILY,
                0x0096_11e0,
                super::actor_frame::word_at_18(e, word_as(holder))
            )
            .into_ret()
            .u32()
                == 0x2c
        {
            let entry = e.vcall(acquire, PROCESS_SLOT_274, &args![]).u32();
            if entry != 0 {
                typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
                let next = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, entry));
                if next != 0 && e.vcall(next, ACTOR_SLOT_100, &args![]).bool() {
                    hit_target = next;
                    found = true;
                }
            }
        }
    }
    if !found {
        hit_target = typed_call!(FAMILY, 0x0089_90f0, fn_008990f0(e, this))
            .into_ret()
            .u32();
    }
    if hit_target == 0
        && e.vcall(this.addr(), ACTOR_SLOT_360, &args![]).bool()
        && typed_call!(
            FAMILY,
            0x008a_e660,
            actor_melee::melee_swing(e, this.cast(), flag_a)
        )
    {
        return;
    }
    if hit_target != 0
        && (typed_call!(
            FAMILY,
            0x008a_ce90,
            actor_life_state::is_ghost(e, word_as(hit_target))
        ) != 0)
    {
        hit_target = 0;
    }
    let weapon_entry = if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this)) != 0 {
        let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
        e.vcall(acquire, PROCESS_SLOT_CURRENT_WEAPON, &args![])
            .u32()
    } else {
        0
    };
    let weapon_form = if weapon_entry != 0 {
        typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, weapon_entry))
    } else {
        0
    };
    if hit_target != 0 {
        let mut kind = 0u32;
        if weapon_form == 0
            || engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_6390,
                crate::cell_refs::methods::modelloader_get_current_weapon(
                    e,
                    crate::word_as(weapon_form)
                )
            ))
            .u32()
                == 0
        {
            let process = e.get(this, Actor::pCurrentProcess).addr();
            let sequence = e.vcall(process, PROCESS_SLOT_ANIM_SEQUENCE, &args![]).u32();
            let transform = engine_core::typed_call!(
                crate::animation::FAMILY,
                0x0048_f7f0,
                crate::animation::anim_object::sequence_group(e, crate::word_as(sequence))
            )
            .addr();
            match typed_call!(
                animation::FAMILY,
                0x005f_2420,
                animation::anim_group::kind(e, word_as(transform))
            )
            .into_ret()
            .u32()
            {
                0x38 | 0x64 | 0x65 => kind = 1,
                0x3e => kind = 2,
                _ => {}
            }
        }
        typed_call!(
            FAMILY,
            0x0089_9cb0,
            actor_combat_hit(
                e,
                word_as(this),
                word_as(hit_target),
                word_as(flag_a),
                word_as(0u32),
                word_as(kind)
            )
        );
    } else {
        let sound_set = if weapon_form != 0 {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0052_24c0,
                crate::forms::unplaced_a_005::weapons::word_at_22c(e, crate::word_as(weapon_form))
            )
        } else {
            0
        };
        if sound_set != 0 {
            play_weapon_sound(e, this, sound_set);
        }
        cast_weapon_spell(e, this, caster);
    }
    let controller = e.vcall(this.addr(), ACTOR_SLOT_428, &args![]).u32();
    if controller != 0 {
        engine_core::typed_call!(
            FAMILY,
            0x0097_f7d0,
            super::lifecycle::combatcontroller_invoke_p_combat_state_2(
                e,
                crate::word_as(controller),
                crate::word_as(hit_target)
            )
        );
    }
}

/// Copies the three words at `from` to `to`.
pub(super) fn copy_vector(e: &mut Engine, from: u32, to: u32) {
    for word in 0..3 {
        let value = e.mem.u32(from + 4 * word);
        e.mem.set_u32(to + 4 * word, value);
    }
}

/// The debug drawing of `fn_00899200`: an arrow from the position of the
/// weapon bone towards the weapon position, in blue for an actor whose slot
/// `0x360` is true and red otherwise, shown for a number of seconds.
/// In `00899200`'s frame (`EBP` frame, exception record, `SUB ESP,0x154`, the cookie: 0x164
/// bytes): the colour at +0x108 (`EBP-0x5c`) and its temporary at +0x88 or +0x78
/// (`EBP-0xdc` for the blue one, `EBP-0xec` for the red one); the two points at +0xf8 and
/// +0x118 (`EBP-0x6c`, `EBP-0x4c`) with their temporaries at +0x6c, +0x60 and +0x54; the
/// direction at +0xe8 (`EBP-0x7c`) from the difference at +0x48; the scaled vectors at +0x124
/// and +0x3c (`EBP-0x40`, `EBP-0x128`).
fn draw_hit_arrow(e: &mut Engine, this: Ptr<Actor>) {
    e.with_stack(0x164, |e, frame| {
        draw_hit_arrow_in_frame(e, this, frame.addr())
    });
}

/// [`draw_hit_arrow`] in the exe's frame.
fn draw_hit_arrow_in_frame(e: &mut Engine, this: Ptr<Actor>, frame: u32) {
    let color = frame + 0x108;
    let first = frame + 0xf8;
    let second = frame + 0x118;
    let bone_temp = frame + 0x6c;
    let weapon_temp = frame + 0x60;
    let transformed_temp = frame + 0x54;
    let difference_temp = frame + 0x48;
    let direction = frame + 0xe8;
    let scaled = frame + 0x124;
    let scaled_again = frame + 0x3c;
    let zero = 0.0f32;
    let one = 1.0f32;
    typed_call!(
        extra_data::FAMILY,
        0x0041_4430,
        extra_data::records::color_new(e, color, zero, zero, zero, zero)
    );
    let made = if e.vcall(this.addr(), ACTOR_SLOT_360, &args![]).bool() {
        typed_call!(
            extra_data::FAMILY,
            0x0041_4430,
            extra_data::records::color_new(e, frame + 0x88, zero, zero, one, one)
        )
        .into_ret()
    } else {
        typed_call!(
            extra_data::FAMILY,
            0x0041_4430,
            extra_data::records::color_new(e, frame + 0x78, one, zero, zero, one)
        )
        .into_ret()
    }
    .u32();
    for word in 0..4 {
        let value = e.mem.u32(made + 4 * word);
        e.mem.set_u32(color + 4 * word, value);
    }
    // `first` and `second` are `NiPoint3` temporaries whose constructor
    // (`006815c0`) does nothing.
    let node = e.vcall(this.addr(), ACTOR_SLOT_1D0, &args![]).u32();
    if node != 0 {
        let process = e.get(this, Actor::pCurrentProcess).addr();
        let bone = e.vcall(process, PROCESS_SLOT_460, &args![]).u32();
        let rotation = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0046_1130,
            crate::forms::unplaced_members::member_68(e, crate::word_as(node))
        );
        let result = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0052_4c40,
            crate::forms::file_records::tesobjectweap_query_matrix_multiply_vector(
                e,
                crate::word_as(rotation),
                crate::word_as(bone_temp),
                crate::word_as(bone)
            )
        )
        .addr();
        copy_vector(e, result, first);
        let position = typed_call!(
            FAMILY,
            0x008a_5340,
            actor_alert::weapon_position(e, this.cast(), word_as(weapon_temp), 0u8)
        )
        .addr();
        let rotation = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0046_1130,
            crate::forms::unplaced_members::member_68(e, crate::word_as(node))
        );
        let result = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0052_4c40,
            crate::forms::file_records::tesobjectweap_query_matrix_multiply_vector(
                e,
                crate::word_as(rotation),
                crate::word_as(transformed_temp),
                crate::word_as(position)
            )
        )
        .addr();
        copy_vector(e, result, second);
    }
    let result = typed_call!(
        pathing::FAMILY,
        0x0043_9ef0,
        pathing::point::subtract(e, word_as(second), word_as(difference_temp), word_as(first))
    )
    .into_ret()
    .u32();
    copy_vector(e, result, direction);
    typed_call!(
        dispatch::FAMILY,
        0x004a_0c10,
        dispatch::math::normalize(e, word_as(direction))
    );
    let length_scale = e.global::<f32>(ARROW_LENGTH_SCALE);
    typed_call!(
        dispatch::FAMILY,
        0x0045_bb20,
        dispatch::math::times(
            e,
            word_as(direction),
            word_as(scaled),
            word_as(length_scale)
        )
    );
    let width_scale = e.global::<f32>(ARROW_WIDTH_SCALE);
    let arrow_vector = typed_call!(
        dispatch::FAMILY,
        0x0045_bb20,
        dispatch::math::times(
            e,
            word_as(scaled),
            word_as(scaled_again),
            word_as(width_scale)
        )
    )
    .into_ret()
    .u32();
    let arrow = engine_core::typed_call!(
        crate::geometry::FAMILY,
        0x00c5_9a50,
        crate::geometry::test_objects::direction_arrow(
            e,
            crate::word_as(arrow_vector),
            crate::word_as(color)
        )
    );
    typed_call!(
        animation::FAMILY,
        0x0044_0460,
        animation::bone::set_translate(e, word_as(arrow), word_as(second))
    );
    let seconds = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_0410,
        crate::cell_refs::methods::tes_query_setting_value_address_float(
            e,
            crate::word_as(DEBUG_DRAW_DURATION)
        )
    );
    let tes = e.global::<u32>(TES_SINGLETON);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_8e20,
        crate::cell_refs::tes_p2::tes_add_temp_debug_object(
            e,
            crate::word_as(tes),
            crate::word_as(arrow),
            crate::word_as(seconds)
        )
    );
}

/// Plays the sound of the weapon's sound set (`sound_set`) at the actor's
/// position, following its node.
/// The sound handle sits at +0xa0 (`EBP-0xc4`) of `00899200`'s 0x164-byte frame.
fn play_weapon_sound(e: &mut Engine, this: Ptr<Actor>, sound_set: u32) {
    e.with_stack(0x164, |e, frame| {
        let handle = frame.addr() + 0xa0;
        let file_name = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0051_1840,
            crate::dispatch::forward::forward_to_member_get_location_name(
                e,
                crate::word_as(sound_set)
            )
        );
        let audio = typed_call!(
            game_update::FAMILY,
            0x0045_3a70,
            game_update::readers::audio(e)
        )
        .into_ret()
        .u32();
        engine_core::typed_call!(
            crate::audio::FAMILY,
            0x00ad_7480,
            crate::audio::bsaudio::bs_audio_get_sound_handle_by_filename(
                e,
                crate::word_as(audio),
                crate::word_as(handle),
                crate::word_as(file_name),
                0x102u32,
                crate::word_as(sound_set)
            )
        );
        let position = e.vcall(this.addr(), ACTOR_SLOT_POSITION, &args![]).u32();
        let x = e.mem.u32(position);
        let y = e.mem.u32(position + 4);
        let z = e.mem.u32(position + 8);
        e.call(SOUND_HANDLE_SET_POSITION_XYZ, &args![handle, x, y, z]);
        let node = e.vcall(this.addr(), ACTOR_SLOT_1D0, &args![]).u32();
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8f20,
            crate::bs_audio::handle::set_object_to_follow(
                e,
                crate::word_as(handle),
                crate::word_as(node)
            )
        );
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8830,
            crate::bs_audio::handle::play(e, crate::word_as(handle), crate::word_as(0u32))
        );
        typed_call!(
            dispatch::FAMILY,
            0x0048_3710,
            dispatch::refs::nothing_1(e, handle)
        );
    });
}

/// Casts the spell of the actor base form's record (`base + 0x70`, its first
/// entry plus `0x18`) when its test passes and the animation the actor plays
/// has the group the record names (or the record names `0xff`).
fn cast_weapon_spell(e: &mut Engine, this: Ptr<Actor>, caster: u32) {
    let base = typed_call!(
        extra_data::FAMILY,
        0x0041_81e0,
        extra_data::access::save_form(e, word_as(this))
    )
    .into_ret()
    .u32();
    let node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, base + 0x70));
    let record = if node != 0 { node + 0x18 } else { 0 };
    if record == 0
        || !typed_call!(
            magic::FAMILY,
            0x0040_6090,
            magic::effect_item_list::has_self_effect(e, word_as(record + 0xc))
        )
        .into_ret()
        .bool()
    {
        return;
    }
    let mut matched = false;
    let base = typed_call!(
        extra_data::FAMILY,
        0x0041_81e0,
        extra_data::access::save_form(e, word_as(this))
    )
    .into_ret()
    .u32();
    let group = u32::from(
        typed_call!(
            forms::FAMILY,
            0x004a_8ae0,
            forms::actor_base_data::fatigue(e, base + 0x70)
        )
        .into_ret()
        .u16(),
    );
    if group == 0xff {
        matched = true;
    } else if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this)) != 0 {
        let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
        if e.vcall(acquire, PROCESS_SLOT_ANIM_SEQUENCE, &args![]).u32() != 0 {
            let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
            let sequence = e.vcall(acquire, PROCESS_SLOT_ANIM_SEQUENCE, &args![]).u32();
            if engine_core::typed_call!(
                crate::animation::FAMILY,
                0x0048_f7f0,
                crate::animation::anim_object::sequence_group(e, crate::word_as(sequence))
            )
            .addr()
                != 0
            {
                let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
                let sequence = e.vcall(acquire, PROCESS_SLOT_ANIM_SEQUENCE, &args![]).u32();
                let transform = engine_core::typed_call!(
                    crate::animation::FAMILY,
                    0x0048_f7f0,
                    crate::animation::anim_object::sequence_group(e, crate::word_as(sequence))
                )
                .addr();
                if typed_call!(
                    animation::FAMILY,
                    0x005f_2420,
                    animation::anim_group::kind(e, word_as(transform))
                )
                .into_ret()
                .u32()
                    == group
                {
                    matched = true;
                }
            }
        }
    }
    if matched {
        e.vcall(caster, MAGIC_CASTER_SLOT_40, &args![record]);
        let source = if this.is_null() {
            0
        } else {
            this.addr() + 0x94
        };
        e.vcall(caster, MAGIC_CASTER_SLOT_48, &args![source]);
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0081_5870,
            crate::magic::magic_caster::magic_caster_release_cast(e, crate::word_as(caster), 0u32)
        );
    }
}
/// `TESObjectWEAP::GetNumProjectiles` (Xbox PDB): thiscall, a byte result.
const WEAPON_GET_NUM_PROJECTILES: u32 = 0x0052_5b20;
/// `ImpactMixer::PlayWeaponBlock` (Xbox PDB), cdecl: the weapon type, the
/// weapon form, two positions of 3 words and a flag.
const IMPACT_MIXER_PLAY_WEAPON_BLOCK: u32 = 0x0083_97f0;
/// The pointer read as the second word of the block sound call when the
/// target holds no weapon.
const IMPACT_BLOCK_DEFAULT_SOUND: u32 = 0x011c_a278;
/// `00476c90`'s companion: `ItemChange` number read (`004bd350`, ST0).
const ITEM_CHANGE_GETTER_4BD350: u32 = 0x004b_d350;
/// `Actor` virtual slot `0x3d8` (weapon entry, target, source reference, out
/// byte): returns a byte.
const ACTOR_SLOT_3D8: u32 = 0x3d8;
/// `Actor` virtual slot `0x3c8` (weapon entry, `float`, flag): returns a
/// byte.
const ACTOR_SLOT_3C8: u32 = 0x3c8;
/// `Actor` virtual slots `0x32c` (getter), `0x328` (setter) and `0x330`.
const ACTOR_SLOT_32C: u32 = 0x32c;
const ACTOR_SLOT_328: u32 = 0x328;
const ACTOR_SLOT_330: u32 = 0x330;
/// `Actor` virtual slot `0x4c0` (hit damage, blocked fraction, target,
/// source reference).
const ACTOR_SLOT_4C0: u32 = 0x4c0;
/// `00444d00` mask used for the critical-hit check.
const REFR_FLAG_NO_CRIT: u32 = 0x0002_0000;
/// `00407e00`'s mask word.
const HIT_DATA_EFFECT_MASK: u32 = 0x3fc;

// `HitData` (Xbox PDB, 0x64 bytes) field offsets used here.
const HIT_SOURCE_REF: u32 = 0x08;
const HIT_HEALTH_DAMAGE: u32 = 0x14;
const HIT_TOTAL_DAMAGE: u32 = 0x18;
const HIT_FATIGUE_DAMAGE: u32 = 0x1c;
const HIT_TARGETED_LIMB_DAMAGE: u32 = 0x20;
const HIT_PERCENT_BLOCKED: u32 = 0x24;
const HIT_ARMOR_DAMAGE: u32 = 0x28;
const HIT_DAMAGE_TO_WEAPON: u32 = 0x2c;
const HIT_LOCATION: u32 = 0x38;
const HIT_DIRECTION: u32 = 0x44;
const HIT_CRITICAL_EFFECT: u32 = 0x50;
const HIT_ATTACK_SKILL: u32 = 0x0c;

/// The `HitData` pointer a holder keeps (through `operator->`, `00559450`).
fn hit_data_of(e: &mut Engine, holder: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder))
}

/// Divides the `float` at `address` by `divisor`.
fn divide_float(e: &mut Engine, address: u32, divisor: u32) {
    let value = (x87_step(e.mem.f32(address) as f64) / divisor as f64).value();
    e.mem.set_f32(address, to_float(value));
}

/// Multiplies the `float` at `address` by `factor`.
fn multiply_float(e: &mut Engine, address: u32, factor: f32) {
    let value = (x87_step(e.mem.f32(address) as f64) * factor as f64).value();
    e.mem.set_f32(address, to_float(value));
}

/// The three words of the position `slot 0x1f4` of `actor` returns.
fn position_words(e: &mut Engine, actor: u32) -> [u32; 3] {
    let position = e.vcall(actor, ACTOR_SLOT_POSITION, &args![]).u32();
    [
        e.mem.u32(position),
        e.mem.u32(position + 4),
        e.mem.u32(position + 8),
    ]
}

// Typed from 00899cb0
pub fn actor_combat_hit(
    e: &mut Engine,
    this: Ptr<Actor>,
    target: Ptr<Actor>,
    flag: u8,
    source_ref: Ptr,
    kind: u8,
) {
    if target.is_null()
        || (typed_call!(
            FAMILY,
            0x008a_ce90,
            actor_life_state::is_ghost(e, target.cast())
        ) != 0)
        || engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_7b90,
            crate::cell_refs::fields::extradataobjects_test_u32_at_8(e, crate::word_as(target))
        )
    {
        return;
    }
    let player_address = e.global::<u32>(PLAYER_CHARACTER);
    let mut not_a_target = false;
    if this.addr() != player_address && e.vcall(this.addr(), ACTOR_SLOT_428, &args![]).u32() != 0 {
        let controller = e.vcall(this.addr(), ACTOR_SLOT_428, &args![]).u32();
        if !engine_core::typed_call!(
            FAMILY,
            0x0097_fa10,
            super::methods::combat_controller_is_actora_combat_target(
                e,
                crate::word_as(controller),
                crate::word_as(target)
            )
        ) {
            not_a_target = true;
        }
    }
    let weapon_entry = if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this)) != 0 {
        let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
        e.vcall(acquire, PROCESS_SLOT_CURRENT_WEAPON, &args![])
            .u32()
    } else {
        0
    };
    let weapon_form = if weapon_entry != 0 {
        typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, weapon_entry))
    } else {
        0
    };
    let weapon_type = if weapon_form != 0 {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_6390,
            crate::cell_refs::methods::modelloader_get_current_weapon(
                e,
                crate::word_as(weapon_form)
            )
        ))
        .u32()
    } else {
        0
    };
    // The exe's frame (`EBP` frame, exception record, `SUB ESP,0x104`, `ESI`, the cookie): 0x118
    // bytes, the output byte at +0xeb (`EBP-0x2d`), the hit data `NiPointer` at +0xf4
    // (`EBP-0x24`) and the fresh hit data at +0x7c (`EBP-0x9c`).
    e.with_stack(0x118, |e, frame| {
        let frame = frame.addr();
        let out_flag = frame + 0xeb;
        let connects = e
            .vcall(
                this.addr(),
                ACTOR_SLOT_3D8,
                &args![weapon_entry, target, source_ref, out_flag],
            )
            .u8();
        if e.mem.u8(out_flag) != 0 && e.vcall(this.addr(), ACTOR_SLOT_360, &args![]).bool() {
            engine_core::typed_call!(
                FAMILY,
                0x0096_27a0,
                super::methods::playercharacter_update_setting_string(
                    e,
                    crate::word_as(player_address)
                )
            );
        }

        let block = typed_call!(
            crt::FAMILY,
            0x0040_1000,
            crt::crt_a::operator_new(e, 0x64u32)
        )
        .into_ret()
        .u32();
        let new_hit_data = if block != 0 {
            engine_core::typed_call!(
                FAMILY,
                0x009b_4d90,
                super::operations::hit_data_constructor(e, crate::word_as(block))
            )
            .addr()
        } else {
            0
        };
        let holder = frame + 0xf4;
        typed_call!(
            FAMILY,
            0x008c_1c30,
            actor_p7::construct_hit_data_pointer(e, word_as(holder), word_as(new_hit_data))
        );

        let action = if e.vcall(this.addr(), ACTOR_SLOT_360, &args![]).bool()
            && typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, VATS_OBJECT)) == 4
        {
            engine_core::typed_call!(
                FAMILY,
                0x009c_71c0,
                super::components::vats_get_current_action(e, crate::word_as(VATS_OBJECT))
            )
        } else {
            0
        };
        if action != 0 {
            let saved = e.mem.u32(action + 0x14);
            let hit_data = hit_data_of(e, holder);
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x009b_4ec0,
                crate::ai::combat_procedures::hit_data_copy(
                    e,
                    crate::word_as(hit_data),
                    crate::word_as(saved)
                )
            );
            let fresh = frame + 0x7c;
            engine_core::typed_call!(
                FAMILY,
                0x009b_4d90,
                super::operations::hit_data_constructor(e, crate::word_as(fresh))
            );
            engine_core::typed_call!(
                FAMILY,
                0x009b_5120,
                super::operations::hit_data_initialize_hit_data_ov2(
                    e,
                    crate::word_as(fresh),
                    crate::word_as(this),
                    crate::word_as(target),
                    crate::word_as(weapon_entry),
                    crate::word_as(flag),
                    crate::word_as(source_ref)
                )
            );
            let hit_data = hit_data_of(e, holder);
            for word in 0..3 {
                let value = e.mem.u32(fresh + HIT_DIRECTION + 4 * word);
                e.mem.set_u32(hit_data + HIT_DIRECTION + 4 * word, value);
            }
            let hit_data = hit_data_of(e, holder);
            for word in 0..3 {
                let value = e.mem.u32(fresh + HIT_LOCATION + 4 * word);
                e.mem.set_u32(hit_data + HIT_LOCATION + 4 * word, value);
            }
            if e.mem.u8(action + 4) == 0 {
                for offset in [
                    HIT_HEALTH_DAMAGE,
                    HIT_TOTAL_DAMAGE,
                    HIT_FATIGUE_DAMAGE,
                    HIT_ARMOR_DAMAGE,
                    HIT_TARGETED_LIMB_DAMAGE,
                ] {
                    let hit_data = hit_data_of(e, holder);
                    let value = e.mem.f32(fresh + offset);
                    e.mem.set_f32(hit_data + offset, value);
                }
            }
            if !source_ref.is_null()
                && engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0044_4d00,
                    crate::cell_refs::methods::modelloader_get_offset_2(
                        e,
                        crate::word_as(source_ref),
                        crate::word_as(REFR_FLAG_NO_CRIT)
                    )
                )
            {
                let hit_data = hit_data_of(e, holder);
                e.mem.set_u32(hit_data + HIT_CRITICAL_EFFECT, 0);
                for offset in [
                    HIT_HEALTH_DAMAGE,
                    HIT_TOTAL_DAMAGE,
                    HIT_FATIGUE_DAMAGE,
                    HIT_DAMAGE_TO_WEAPON,
                    HIT_ARMOR_DAMAGE,
                    HIT_TARGETED_LIMB_DAMAGE,
                ] {
                    let hit_data = hit_data_of(e, holder);
                    e.mem.set_f32(hit_data + offset, 0.0);
                }
                let hit_data = hit_data_of(e, holder);
                typed_call!(
                    magic::FAMILY,
                    0x0040_7e00,
                    magic::effect_setting::set_flags(
                        e,
                        word_as(hit_data),
                        word_as(HIT_DATA_EFFECT_MASK),
                        word_as(0u32)
                    )
                );
            }
            let hit_data = hit_data_of(e, holder);
            if e.mem.u32(hit_data + HIT_SOURCE_REF) == 0 && !source_ref.is_null() {
                let hit_data = hit_data_of(e, holder);
                e.mem.set_u32(hit_data + HIT_SOURCE_REF, source_ref.addr());
            }
            let hit_data = hit_data_of(e, holder);
            if !source_ref.is_null() && e.mem.f32(hit_data + HIT_HEALTH_DAMAGE) as f64 != 0.0 {
                let mut has_effect = 0u32;
                if weapon_entry != 0
                    && e.call(
                        ITEM_CHANGE_HAS_MOD_EFFECT_ACTIVE,
                        &args![weapon_entry, 0xcu32],
                    )
                    .bool()
                {
                    has_effect = 1;
                }
                // 0089a0f6: `00476c90` takes no stack word; the three pushed words
                // belong to `00525b20` (RET 0xc).
                let weapon_object = typed_call!(
                    scene::FAMILY,
                    0x0047_6c90,
                    scene::frame::word_at_f8(e, source_ref)
                )
                .into_ret()
                .u32();
                let projectiles = e
                    .call(
                        WEAPON_GET_NUM_PROJECTILES,
                        &args![weapon_object, has_effect, 0u32, this],
                    )
                    .u8() as u32;
                if projectiles as i32 > 1 {
                    for offset in [
                        HIT_HEALTH_DAMAGE,
                        HIT_TOTAL_DAMAGE,
                        HIT_TARGETED_LIMB_DAMAGE,
                    ] {
                        let hit_data = hit_data_of(e, holder);
                        divide_float(e, hit_data + offset, projectiles);
                    }
                }
                let base = typed_call!(
                    extra_data::FAMILY,
                    0x0041_81e0,
                    extra_data::access::save_form(e, word_as(source_ref))
                )
                .into_ret()
                .u32();
                if engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x004f_d3c0,
                    crate::forms::fields::read_u32_at_84(e, crate::word_as(base))
                ) != 0
                {
                    let hit_data = hit_data_of(e, holder);
                    let reduction = f64::from(typed_call!(
                        FAMILY,
                        0x0088_5d70,
                        actor_p2_speed::float_dc(e, source_ref)
                    ));
                    let numerator =
                        to_float(e.mem.f32(hit_data + HIT_HEALTH_DAMAGE) as f64 - reduction);
                    let hit_data = hit_data_of(e, holder);
                    let ratio = (x87_step(numerator as f64)
                        / e.mem.f32(hit_data + HIT_HEALTH_DAMAGE) as f64)
                        .value();
                    let factor = (x87_step(1.0) - ratio).single();
                    for offset in [
                        HIT_HEALTH_DAMAGE,
                        HIT_TOTAL_DAMAGE,
                        HIT_TARGETED_LIMB_DAMAGE,
                    ] {
                        let hit_data = hit_data_of(e, holder);
                        multiply_float(e, hit_data + offset, factor);
                    }
                }
            }
            hit_data_of(e, holder);
        } else {
            let hit_data = hit_data_of(e, holder);
            engine_core::typed_call!(
                FAMILY,
                0x009b_5120,
                super::operations::hit_data_initialize_hit_data_ov2(
                    e,
                    crate::word_as(hit_data),
                    crate::word_as(this),
                    crate::word_as(target),
                    crate::word_as(weapon_entry),
                    crate::word_as(flag),
                    crate::word_as(source_ref)
                )
            );
        }

        let counter = e.vcall(this.addr(), ACTOR_SLOT_32C, &args![]).u32();
        e.vcall(this.addr(), ACTOR_SLOT_328, &args![counter.wrapping_add(1)]);
        let hit_data = hit_data_of(e, holder);
        let attack_skill = e.mem.u32(hit_data + HIT_ATTACK_SKILL);
        e.vcall(this.addr(), ACTOR_SLOT_330, &args![attack_skill]);

        let hit_data = hit_data_of(e, holder);
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0058_cba0,
            crate::forms::methods::hit_me_get_offset(e, crate::word_as(hit_data), 1u32)
        ) {
            let hit_data = hit_data_of(e, holder);
            let health_damage = e.mem.f32(hit_data + HIT_HEALTH_DAMAGE);
            let hit_data = hit_data_of(e, holder);
            let percent_blocked = e.mem.f32(hit_data + HIT_PERCENT_BLOCKED);
            e.vcall(
                this.addr(),
                ACTOR_SLOT_4C0,
                &args![health_damage, percent_blocked, target, source_ref],
            );
            let hit_data = hit_data_of(e, holder);
            if engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0058_cba0,
                crate::forms::methods::hit_me_get_offset(e, crate::word_as(hit_data), 2u32)
            ) {
                let target_process = e.get(target, Actor::pCurrentProcess).addr();
                let target_weapon = e
                    .vcall(target_process, PROCESS_SLOT_CURRENT_WEAPON, &args![])
                    .u32();
                if target_weapon != 0 {
                    let target_position = position_words(e, target.addr());
                    let this_position = position_words(e, this.addr());
                    let target_process = e.get(target, Actor::pCurrentProcess).addr();
                    let target_weapon = e
                        .vcall(target_process, PROCESS_SLOT_CURRENT_WEAPON, &args![])
                        .u32();
                    let target_form =
                        typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, target_weapon));
                    engine_core::typed_call!(
                        crate::audio::FAMILY,
                        0x0083_97f0,
                        crate::audio::impactmixer::impact_mixer_play_weapon_block(
                            e,
                            crate::word_as(weapon_type),
                            crate::word_as(target_form),
                            crate::word_as(this_position[0]),
                            crate::word_as(this_position[1]),
                            crate::word_as(this_position[2]),
                            crate::word_as(target_position[0]),
                            crate::word_as(target_position[1]),
                            crate::word_as(target_position[2]),
                            crate::word_as(u32::from(connects))
                        )
                    );
                } else {
                    let target_position = position_words(e, target.addr());
                    let this_position = position_words(e, this.addr());
                    let default_sound = e.global::<u32>(IMPACT_BLOCK_DEFAULT_SOUND);
                    engine_core::typed_call!(
                        crate::audio::FAMILY,
                        0x0083_97f0,
                        crate::audio::impactmixer::impact_mixer_play_weapon_block(
                            e,
                            crate::word_as(weapon_type),
                            crate::word_as(default_sound),
                            crate::word_as(this_position[0]),
                            crate::word_as(this_position[1]),
                            crate::word_as(this_position[2]),
                            crate::word_as(target_position[0]),
                            crate::word_as(target_position[1]),
                            crate::word_as(target_position[2]),
                            crate::word_as(u32::from(connects))
                        )
                    );
                }
            } else {
                let target_position = position_words(e, target.addr());
                let this_position = position_words(e, this.addr());
                engine_core::typed_call!(
                    crate::audio::FAMILY,
                    0x0083_97f0,
                    crate::audio::impactmixer::impact_mixer_play_weapon_block(
                        e,
                        crate::word_as(weapon_type),
                        crate::word_as(0u32),
                        crate::word_as(this_position[0]),
                        crate::word_as(this_position[1]),
                        crate::word_as(this_position[2]),
                        crate::word_as(target_position[0]),
                        crate::word_as(target_position[1]),
                        crate::word_as(target_position[2]),
                        crate::word_as(u32::from(connects == 0))
                    )
                );
            }
        } else {
            let hit_type = if weapon_form != 0 {
                engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0044_6390,
                    crate::cell_refs::methods::modelloader_get_current_weapon(
                        e,
                        crate::word_as(weapon_form)
                    )
                ))
                .u32()
            } else {
                0xffff_ffff
            };
            let hit_data = hit_data_of(e, holder);
            let health_damage = e.mem.f32(hit_data + HIT_HEALTH_DAMAGE);
            engine_core::typed_call!(
                crate::main_unit::FAMILY,
                0x0083_7520,
                crate::main_unit::resource_management::enter_and_leave_table_scope(
                    e,
                    crate::word_as(this),
                    crate::word_as(health_damage),
                    crate::word_as(0.0f32),
                    crate::word_as(target),
                    crate::word_as(hit_type),
                    crate::word_as(0xffff_ffffu32),
                    crate::word_as(0xffff_ffffu32),
                    crate::word_as(0u32),
                    crate::word_as(u32::from(connects))
                )
            );
        }

        if weapon_form != 0 && weapon_entry != 0 {
            let mut spell = 0u32;
            if spell == 0 {
                let node = typed_call!(
                    leaf::FAMILY,
                    0x0072_6070,
                    leaf::word_at_4(e, weapon_form + 0x74)
                );
                spell = if node != 0 { node + 0x18 } else { 0 };
            }
            if spell == 0 {
                let poison = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x004b_dcc0,
                    crate::forms::component_queries::item_change_get_poison(
                        e,
                        crate::word_as(weapon_entry)
                    )
                );
                spell = if poison != 0 { poison + 0x30 } else { 0 };
            }
            if spell != 0 && connects != 0 && source_ref.is_null() {
                let threshold = e
                    .call(ITEM_CHANGE_GETTER_4BD350, &args![weapon_entry])
                    .f64();
                let value = e.vcall(spell + 0xc, 8, &args![this]).f64();
                if value > threshold {
                    let process = e.get(this, Actor::pCurrentProcess).addr();
                    e.vcall(process, PROCESS_SLOT_580, &args![1u32, 0u32, 0u32]);
                }
            }
        }
        if weapon_entry != 0
            && weapon_form != 0
            && source_ref.is_null()
            && e.vcall(this.addr(), ACTOR_SLOT_360, &args![]).bool()
            && !engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0046_e8c0,
                crate::forms::fields::tesdatahandler_test_bit_5_at_100(
                    e,
                    crate::word_as(weapon_form)
                )
            )
        {
            let hit_data = hit_data_of(e, holder);
            let damage_to_weapon = e.mem.f32(hit_data + HIT_DAMAGE_TO_WEAPON);
            // The result clears a local that nothing reads afterwards.
            e.vcall(
                this.addr(),
                ACTOR_SLOT_3C8,
                &args![weapon_entry, damage_to_weapon, 0u32],
            );
        }
        let package = typed_call!(
            ai_queries::FAMILY,
            0x0093_44a0,
            ai_queries::queries::current_package(e, word_as(this))
        )
        .into_ret()
        .u32();
        if package != 0 {
            let data = typed_call!(
                forms::FAMILY,
                0x0067_58f0,
                forms::package::use_weapon_data_held(e, package)
            )
            .into_ret()
            .u32();
            if data != 0
                && (engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0052_4cd0,
                    crate::forms::fields::tesobjectweap_read_u8_at_d(e, crate::word_as(data))
                ) != 0)
            {
                let hit_data = hit_data_of(e, holder);
                e.mem.set_f32(hit_data + HIT_HEALTH_DAMAGE, 0.0);
            }
        }
        if !not_a_target {
            let hit_data = hit_data_of(e, holder);
            typed_call!(
                FAMILY,
                0x0089_a760,
                actor_hit_me(e, word_as(target), word_as(hit_data), word_as(kind))
            );
        }
        typed_call!(
            FAMILY,
            0x008c_1c60,
            actor_p7::release_hit_data_pointer(e, word_as(holder))
        );
    });
}
/// `ExtraDataList::GetWeaponAttackSound` (Xbox PDB): thiscall on the extra
/// data list, taking the sound handle to fill.
const EXTRA_GET_WEAPON_ATTACK_SOUND: u32 = 0x0041_8a00;
/// `ExtraDataList::SetWeaponAttackSound` (Xbox PDB).
const EXTRA_SET_WEAPON_ATTACK_SOUND: u32 = 0x0041_a540;
/// `ExtraDataList::GetWeaponIdleSound` (Xbox PDB).
const EXTRA_GET_WEAPON_IDLE_SOUND: u32 = 0x0041_89c0;
/// `ExtraDataList::SetWeaponIdleSound` (Xbox PDB).
const EXTRA_SET_WEAPON_IDLE_SOUND: u32 = 0x0041_a3e0;
/// `ExtraDataList::GetCreatureAwakeSound` (Xbox PDB).
const EXTRA_GET_CREATURE_AWAKE_SOUND: u32 = 0x0041_8940;
/// `ExtraDataList::SetCreatureAwakeSound` (Xbox PDB).
const EXTRA_SET_CREATURE_AWAKE_SOUND: u32 = 0x0041_a090;
/// `BSSoundHandle::IsPlaying` (Xbox PDB).
/// `BSSoundHandle::FadeOutAndRelease` (Xbox PDB): the fade time in
/// milliseconds.
/// `BSSoundHandle::Release` (Xbox PDB).
/// `BSSoundHandle::Stop` (Xbox PDB).
/// `BSAudio::GetSoundHandleByName` (Xbox PDB): the output handle, the name
/// and the flags; returns the handle.
const AUDIO_GET_SOUND_HANDLE_BY_NAME: u32 = 0x00ad_7550;
/// `"MUSDeath"`.
const DEATH_MUSIC_NAME: u32 = 0x0108_4d00;
/// The `bool` setting that, with `GetEssential`, keeps an actor from dying.
const ESSENTIAL_SETTING: u32 = 0x011e_0888;
/// The `float` setting `Kill` multiplies the base health by for the actors
/// of process level 3 and 5.
const LOW_LEVEL_HEALTH_SETTING: u32 = 0x011d_0144;
/// The `float` setting passed to process slot `0xe8` for an essential
/// actor.
const ESSENTIAL_DOWN_TIMER_SETTING: u32 = 0x011d_0700;
/// `TESObjectREFR::SetMarkerUsed` (Xbox PDB): thiscall on the marker with
/// the index and a flag.
const REFR_SET_MARKER_USED: u32 = 0x0056_8020;
/// The CRT's `sprintf` (`00ec623a`), cdecl.
const SPRINTF: u32 = 0x00ec_623a;
/// `"%s %s"`.
const TWO_STRINGS_FORMAT: u32 = 0x0101_2058;
/// The path of the surprised Vault Boy message icon.
const MESSAGE_ICON_SURPRISED: u32 = 0x0104_9638;
/// The setting object whose string follows the actor's name in the message
/// shown for an essential actor that goes down.
const DOWN_MESSAGE_SETTING: u32 = 0x011d_1e24;
/// `TESObjectREFR::IsPartofEvilFaction` (Xbox PDB).
/// `PlayerCharacter::SetIsAMurderer` (Xbox PDB).
/// `PlayerCharacter::RewardKarma` (Xbox PDB): thiscall on the player.
const PLAYER_REWARD_KARMA: u32 = 0x0094_fd30;
/// `float` settings of the karma reward: the default, the one for
/// creatures and the ones per alignment (indexed by the alignment number;
/// entry 1 is the default).
const KARMA_REWARD_SETTING: u32 = 0x011c_df6c;
const KARMA_REWARD_CREATURE_SETTING: u32 = 0x011c_d164;
const KARMA_REWARD_ALIGNMENT_SETTINGS: [u32; 5] = [
    0x011c_d7a4,
    KARMA_REWARD_SETTING,
    0x011c_ded4,
    0x011c_dca4,
    0x011c_d508,
];
/// `00525620`: thiscall on a weapon form, taking two flags.
const WEAPON_FORM_NUMBER: u32 = 0x0052_5620;
/// The integer setting that number is compared with.
const WEAPON_NUMBER_SETTING: u32 = 0x011c_d3b4;
/// `ExperiencePoints::GetExperiencePoints` (Xbox PDB), cdecl: a flag and a
/// 16-bit number; returns an integer.
/// `00406ce0`: cdecl, a `float`; returns a `float`.
/// Player virtual slot `0x488` (takes the amount).
const PLAYER_SLOT_488: u32 = 0x488;
/// `Actor` virtual slot `0x1a0` (takes a flag).
const ACTOR_SLOT_1A0: u32 = 0x1a0;
/// `Actor` virtual slot `0x2a0`.
const ACTOR_SLOT_2A0: u32 = 0x2a0;
/// `Actor::GetHeading` (Xbox PDB), `Actor` virtual slot `0x2bc` (takes a
/// flag; the result is a `float`).
const ACTOR_SLOT_GET_HEADING: u32 = 0x2bc;
/// `Actor` virtual slot `0x38c` (a bool).
const ACTOR_SLOT_38C: u32 = 0x38c;
/// `Actor` virtual slot `0x448` (a bool).
const ACTOR_SLOT_448: u32 = 0x448;
/// Process virtual slots used by `Kill`: `GetIsAggressor` (`0x1c4`),
/// `ClearMuzzleFlash` (`0x6c4`), `RemoveAllQueuedItems` (`0x180`),
/// `SetGreetingFlag` (`0x310`), `GetCurrentFurniture` (`0x4c8`),
/// `GetCurrentFurnitureIndex` (`0x4d0`), `SetBreathTimer` (`0x2fc`),
/// `GetTrackedDamage` (`0x730`), `ClearAllHeadTrackTargets` (`0x660`),
/// `SetDeathTime` (`0x6a0`), `SetGreetingTimer` (`0x4b4`) and
/// `GetKnockState` (`0x40c`) (Xbox PDB names of the `HighProcess` vtable).
const PROCESS_SLOT_1C4: u32 = 0x1c4;
const PROCESS_SLOT_6C4: u32 = 0x6c4;
const PROCESS_SLOT_180: u32 = 0x180;
const PROCESS_SLOT_310: u32 = 0x310;
const PROCESS_SLOT_4C8: u32 = 0x4c8;
const PROCESS_SLOT_4D0: u32 = 0x4d0;
const PROCESS_SLOT_2FC: u32 = 0x2fc;
const PROCESS_SLOT_730: u32 = 0x730;
const PROCESS_SLOT_660: u32 = 0x660;
const PROCESS_SLOT_6A0: u32 = 0x6a0;
const PROCESS_SLOT_4B4: u32 = 0x4b4;
const PROCESS_SLOT_40C: u32 = 0x40c;
/// `VATS::QuitVATSPlayback` (Xbox PDB): thiscall on `VATS`, two flags.
const VATS_QUIT_PLAYBACK: u32 = 0x009c_8950;
/// `SurgeryMenu::Close` (Xbox PDB).
const SURGERY_MENU_CLOSE: u32 = 0x007e_1980;
/// `009ca1f0`: thiscall on `VATS`.
const VATS_WORKER_9CA1F0: u32 = 0x009c_a1f0;
/// `0080ced0`: cdecl, the actor and a number; returns a byte.
const ACTOR_GETTER_80CED0: u32 = 0x0080_ced0;
const TIME_STAMP_OBJECT: u32 = 0x011d_e7b8;
/// The `float` setting passed to process slot `0x4b4`.
const GREETING_TIMER_SETTING: u32 = 0x011c_cf7c;
/// The three `float`s at `0x11f426c`: the default impulse direction.
const DEFAULT_DIRECTION: u32 = 0x011f_426c;
/// `00630b40`: thiscall on a vector, taking an output; returns an object.

/// `004a0c90`: thiscall on a vector, taking a `float`.
const VECTOR_ROTATE_4A0C90: u32 = 0x004a_0c90;
/// A constant vector at `0x11a9478`.
const UNIT_VECTOR: u32 = 0x011a_9478;
/// The scalar setting multiplying the impulse (`0x11cf724`).
const DEATH_IMPULSE_SETTING: u32 = 0x011c_f724;
/// The `float` used as the upward component (`0x101712c`).
const UPWARD_COMPONENT: u32 = 0x0101_712c;
/// Integer settings: the combatant count limit and the drop chance.
const COMBATANT_COUNT_SETTING: u32 = 0x011d_f780;
const DROP_WEAPON_CHANCE_SETTING: u32 = 0x011d_055c;
/// Random number (`00487f50`).
/// `bhkRagdollPenetrationUtil::Clear` (Xbox PDB).
/// `00ca2ad0`: thiscall on the penetration utility, taking the collision
/// object and a value.
/// The `bool` setting that enables the death report.
const DEATH_REPORT_SETTING: u32 = 0x011d_f690;
/// `"'%s' (%08X) was killed by '%s' (%08X)."`.
const KILLED_BY_FORMAT: u32 = 0x0108_4cc8;
/// `"'%s' (%08X) has died with no attacker."`.
const DIED_WITH_NO_ATTACKER_FORMAT: u32 = 0x0108_4ca0;
/// `"%.20s is dead!"`.
const IS_DEAD_FORMAT: u32 = 0x0108_4cf0;
const EXPORT_SETTING: u32 = 0x011e_0a30;
/// `PlayerCharacter::ExportProgressData` (Xbox PDB).
const PLAYER_EXPORT_PROGRESS_DATA: u32 = 0x0094_ed40;
const SLOW_MO_SETTING: u32 = 0x011d_00fc;
/// The pointer that is the `this` of `fn_0089f4e0`.
const MAGIC_SHADER_HOLDER: u32 = 0x011c_3f2c;
/// RTTI type descriptor of `TESActorBase` and of `TESCreature`.
const RTTI_TYPE_TES_ACTOR_BASE: u32 = 0x0118_46e8;
const RTTI_TYPE_TES_CREATURE: u32 = 0x0118_3a00;
/// The `float` setting (distance) that decides whether a dying actor speaks.
const DEATH_VOICE_DISTANCE_SETTING: u32 = 0x011d_0f9c;

/// Fetches one of the actor's remembered sounds from its extra data list
/// into `handle`, stops it (fading it out first while it plays, when
/// `fade_out`; otherwise `Stop` then `Release`) and stores the handle back.
fn forget_actor_sound(
    e: &mut Engine,
    this: Ptr<Actor>,
    handle: u32,
    getter: u32,
    setter: u32,
    fade_out: bool,
) {
    typed_call!(
        extra_data::FAMILY,
        0x0041_a250,
        extra_data::access::sound_handle_init(e, handle)
    );
    let extra = extra_data_list_of(e, this.cast());
    e.call(getter, &args![extra, handle]);
    if fade_out {
        if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8930,
            crate::bs_audio::handle::is_playing(e, crate::word_as(handle))
        ))
        .bool()
        {
            engine_core::typed_call!(
                crate::bs_audio::FAMILY,
                0x00ad_8da0,
                crate::bs_audio::handle::fade_out_and_release(
                    e,
                    crate::word_as(handle),
                    crate::word_as(500u32)
                )
            );
        } else {
            engine_core::typed_call!(
                crate::bs_audio::FAMILY,
                0x00ad_8d10,
                crate::bs_audio::handle::release(e, crate::word_as(handle))
            );
        }
    } else {
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_88f0,
            crate::bs_audio::handle::stop(e, crate::word_as(handle))
        );
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8d10,
            crate::bs_audio::handle::release(e, crate::word_as(handle))
        );
    }
    let extra = extra_data_list_of(e, this.cast());
    e.call(setter, &args![extra, handle]);
}

/// Destroys the three sound handles `actor_kill` keeps (in the order the
/// compiler's cleanup does) and releases their memory.
/// `handles` is the awake handle (`EBP-0x3c` of `0089d900`); the idle and the attack handles
/// follow at +12 and +24 (`EBP-0x30`, `EBP-0x24`).
fn destroy_kill_sound_handles(e: &mut Engine, handles: u32) {
    typed_call!(
        dispatch::FAMILY,
        0x0048_3710,
        dispatch::refs::nothing_1(e, handles)
    );
    typed_call!(
        dispatch::FAMILY,
        0x0048_3710,
        dispatch::refs::nothing_1(e, handles + 12)
    );
    typed_call!(
        dispatch::FAMILY,
        0x0048_3710,
        dispatch::refs::nothing_1(e, handles + 24)
    );
}

/// Calls `TESObjectREFR::SetMarkerUsed` on the furniture the process
/// reports (`GetCurrentFurniture`) with its index, when it reports one.
fn release_furniture_marker(e: &mut Engine, this: Ptr<Actor>) {
    if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this)) != 0 {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
        if e.vcall(process, PROCESS_SLOT_4C8, &args![]).u32() != 0 {
            let index_source = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
            let furniture_source =
                typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
            let index = e.vcall(index_source, PROCESS_SLOT_4D0, &args![]).u32();
            let furniture = e.vcall(furniture_source, PROCESS_SLOT_4C8, &args![]).u32();
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_8020,
                crate::cell_refs::object_refr_p2::tes_object_refr_set_marker_used(
                    e,
                    crate::word_as(furniture),
                    crate::word_as(index),
                    crate::word_as(0u32)
                )
            );
        }
    }
}

/// `*(setting)` as a `float`, for a `float` setting object.
fn float_setting(e: &mut Engine, setting: u32) -> f32 {
    let pointer = typed_call!(
        game_update::FAMILY,
        0x0040_3e20,
        game_update::readers::setting_float(e, setting)
    )
    .into_ret()
    .u32();
    e.mem.f32(pointer)
}

/// `*(setting)` as an integer, for an integer setting object.
fn int_setting(e: &mut Engine, setting: u32) -> u32 {
    let pointer = typed_call!(
        multibound::FAMILY,
        0x0043_d4d0,
        multibound::getters::setting_value(e, word_as(setting))
    )
    .into_ret()
    .u32();
    e.mem.u32(pointer)
}

/// The kill statistics `Actor::Kill` records when the attacker belongs to
/// the player: the entry point `0x15`, and the statistics worker three
/// times with the weapon, the creature type and the weapon's numbers; then
/// the `VATS` counter.
fn record_kill_statistics(e: &mut Engine, this: Ptr<Actor>, attacker: Ptr<Actor>, player: u32) {
    e.call(HANDLE_ENTRY_POINT, &args![0x15u32, player, this, this]);
    let weapon_form = {
        let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, attacker));
        let weapon_entry = e
            .vcall(acquire, PROCESS_SLOT_CURRENT_WEAPON, &args![])
            .u32();
        if weapon_entry != 0 {
            typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, weapon_entry))
        } else {
            0
        }
    };
    let mut base = base_form(e, this.cast()).addr();
    if typed_call!(
        cell_refs::FAMILY,
        0x0056_af40,
        cell_refs::refr_members::leveled_or_templated(e, word_as(this))
    )
    .into_ret()
    .bool()
    {
        let extra = extra_data_list_of(e, this.cast());
        base = typed_call!(
            extra_data::FAMILY,
            0x0042_1720,
            extra_data::followers::leveled_creature_word(e, word_as(extra))
        )
        .into_ret()
        .u32();
    }
    let creature_type = if e.vcall(this.addr(), ACTOR_SLOT_218, &args![]).bool() {
        0u8
    } else {
        let actor_base = typed_call!(
            extra_data::FAMILY,
            0x0041_81e0,
            extra_data::access::save_form(e, word_as(this))
        )
        .into_ret()
        .u32();
        let creature = typed_call!(
            crt::FAMILY,
            0x00ec_43fb,
            crt::rtti::rt_dyn_cast(
                e,
                actor_base,
                0u32,
                RTTI_TYPE_TES_ACTOR_BASE,
                RTTI_TYPE_TES_CREATURE,
                0u32
            )
        )
        .into_ret()
        .u32();
        engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x0059_f3a0,
            crate::scripts::conditions::fn_0059f3a0(e, crate::word_as(creature))
        )
        .wrapping_add(1)
    };
    if !kill_challenge_teammate(e, this) {
        for (first, second) in [(1u32, 1u32), (0, 1)] {
            let number = weapon_number(e, weapon_form);
            let slot = weapon_slot(e, weapon_form);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x005f_5950,
                crate::forms::challenge::count_event(
                    e,
                    crate::word_as(first),
                    crate::word_as(second),
                    crate::word_as(base),
                    crate::word_as(weapon_form),
                    crate::word_as(0u32),
                    crate::word_as(slot),
                    crate::word_as(number)
                )
            );
        }
        let number = weapon_number(e, weapon_form);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005f_5950,
            crate::forms::challenge::count_event(
                e,
                crate::word_as(2u32),
                crate::word_as(1u32),
                crate::word_as(0u32),
                crate::word_as(weapon_form),
                crate::word_as(0u32),
                crate::word_as(u32::from(creature_type as i8 as i16 as u16)),
                crate::word_as(number)
            )
        );
    }
    if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, VATS_OBJECT)) == 4 {
        typed_call!(FAMILY, 0x0089_f560, fn_0089f560(e, Ptr::new(VATS_OBJECT)));
    }
}

/// `(weapon type + 1) & 0xffff` of a weapon form, 1 when there is none.
fn weapon_number(e: &mut Engine, weapon_form: u32) -> u32 {
    if weapon_form != 0 {
        u32::from(
            (engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_6390,
                crate::cell_refs::methods::modelloader_get_current_weapon(
                    e,
                    crate::word_as(weapon_form)
                )
            ))
            .u16())
            .wrapping_add(1),
        )
    } else {
        1
    }
}

/// The 16-bit slot number of a weapon form (`008d85e0`), `0x2d` when none.
fn weapon_slot(e: &mut Engine, weapon_form: u32) -> u32 {
    if weapon_form != 0 {
        u32::from(
            typed_call!(
                FAMILY,
                0x008d_85e0,
                super::actor_steps::word_15c(e, word_as(weapon_form))
            )
            .into_ret()
            .u16(),
        )
    } else {
        0x2d
    }
}

/// The part of `Actor::Kill` for an essential actor (the essential setting
/// is on and `GetEssential` is true): it does not die. At process levels 3
/// and 5 its health is set to the setting's share of the base health;
/// otherwise its crime list, timers and package are reset, it leaves
/// combat, releases its furniture, goes to life state 6 with full health
/// and, at process level 6, shows a message. Returns true when the whole
/// kill ends here (the first case, which also destroys the sound handles).
fn kill_essential_actor(e: &mut Engine, ebp: u32, this: Ptr<Actor>, handles: u32) -> bool {
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_7bd0,
        crate::cell_refs::methods::extradataobjects_test_reference_kind(e, crate::word_as(this))
    ) || engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_7bf0,
        crate::cell_refs::methods::extradataobjects_test_reference_kind_2(e, crate::word_as(this))
    ) {
        let owner = this.addr() + ACTOR_VALUE_OWNER_OFFSET;
        let base_health = e.vcall(owner, 0x00, &args![0x10u32]).i32() as f32;
        let share = float_setting(e, LOW_LEVEL_HEALTH_SETTING);
        let mut amount = to_float(share as f64 * base_health as f64);
        let current = e.vcall(owner, 0x0c, &args![0x10u32]).f32();
        amount = to_float(amount as f64 - current as f64);
        e.vcall(
            this.addr(),
            ACTOR_SLOT_MODIFY_ACTOR_VALUE,
            &args![0x10u32, amount, 0u32],
        );
        destroy_kill_sound_handles(e, handles);
        return true;
    }
    let package = typed_call!(
        FAMILY,
        0x0088_14b0,
        actor_core_packages::current_editor_package(e, this.cast())
    );
    let extra = extra_data_list_of(e, this.cast());
    typed_call!(
        extra_data::FAMILY,
        0x0041_cf30,
        extra_data::packages::remove_player_crime_list(e, word_as(extra), word_as(this))
    );
    let timer = float_setting(e, ESSENTIAL_DOWN_TIMER_SETTING);
    let process = e.get(this, Actor::pCurrentProcess).addr();
    e.vcall(process, PROCESS_SLOT_E8, &args![timer]);
    let twenty: f32 = e.global(TWENTY);
    let process = e.get(this, Actor::pCurrentProcess).addr();
    e.vcall(process, PROCESS_SLOT_2FC, &args![twenty]);
    if package != 0
        && typed_call!(
            ai_queries::FAMILY,
            0x0041_ca90,
            ai_queries::queries::package_type(e, package)
        )
        .into_ret()
        .i32()
            != 0xf
    {
        typed_call!(
            FAMILY,
            0x0088_1680,
            actor_core_packages::end_interrupt_package(e, this.cast(), false)
        );
    }
    typed_call!(
        FAMILY,
        0x008a_08e0,
        actor_clear_in_combat(e, word_as(this), word_as(1u32))
    );
    release_furniture_marker(e, this);
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0081_5b00,
        crate::magic::magic_caster::magic_caster_interrupt_cast(
            e,
            crate::word_as(this.byte_add(0x88))
        )
    );
    typed_call!(FAMILY, 0x008a_1800, actor_set_life_state(e, this, 6u32));
    typed_call!(
        FAMILY,
        0x008a_5eb0,
        actor_alert::set_havok_weapon(e, this.cast())
    );
    typed_call!(
        FAMILY,
        0x008a_0960,
        actor_restore_full_health_and_conditions(e, this)
    );
    if typed_call!(
        dispatch::FAMILY,
        0x004f_8960,
        dispatch::refs::word_108(e, word_as(this))
    )
    .into_ret()
    .i32()
        == 6
    {
        let text = typed_call!(
            game_update::FAMILY,
            0x0040_3df0,
            game_update::readers::setting_string(e, DOWN_MESSAGE_SETTING)
        )
        .into_ret()
        .u32();
        let name = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_d520,
            crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(this))
        );
        let buffer = ebp - 0x170;
        e.call(SPRINTF, &args![buffer, TWO_STRINGS_FORMAT, name, text]);
        let duration: f32 = e.global(MESSAGE_DURATION);
        e.call(
            SHOW_MESSAGE,
            &args![buffer, 0u32, MESSAGE_ICON_SURPRISED, 0u32, duration, 0u32],
        );
    }
    false
}

/// Reports the death through `Error` (which does nothing) with the two
/// actors' names and ids.
fn report_death(e: &mut Engine, this: Ptr<Actor>, attacker: Ptr<Actor>) {
    if !attacker.is_null() {
        let attacker_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, attacker));
        let base = typed_call!(
            extra_data::FAMILY,
            0x0041_81e0,
            extra_data::access::save_form(e, word_as(attacker))
        )
        .into_ret()
        .u32();
        let attacker_name = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0040_8da0,
            crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(base + 0xd0))
        );
        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
        let base = typed_call!(
            extra_data::FAMILY,
            0x0041_81e0,
            extra_data::access::save_form(e, word_as(this))
        )
        .into_ret()
        .u32();
        let name = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0040_8da0,
            crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(base + 0xd0))
        );
        typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words KILLED_BY_FORMAT, name, id, attacker_name, attacker_id);
    } else {
        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
        let base = typed_call!(
            extra_data::FAMILY,
            0x0041_81e0,
            extra_data::access::save_form(e, word_as(this))
        )
        .into_ret()
        .u32();
        let name = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0040_8da0,
            crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(base + 0xd0))
        );
        typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words DIED_WITH_NO_ATTACKER_FORMAT, name, id);
    }
}

/// The part of `Actor::Kill` that updates the combat bookkeeping for the
/// player or a teammate of the player: crime for a combatant that sees the
/// player, and the slow-motion camera when nothing else is fighting.
fn update_kill_counts(
    e: &mut Engine,
    ebp: u32,
    this: Ptr<Actor>,
    attacker: Ptr<Actor>,
    player: u32,
) {
    // 0089f35e: the count word at `EBP-0x34c` (and the result at `EBP-0x350`) start at 0.
    let counter = ebp - 0x34c;
    e.mem.set_u32(counter, 0);
    if attacker.addr() == player
        || (!attacker.is_null()
            && typed_call!(
                FAMILY,
                0x0056_6950,
                super::movement::force_next_update(e, word_as(attacker))
            )
            .into_ret()
            .bool())
    {
        let manager = e.global::<u32>(COMBAT_MANAGER);
        let count = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0099_31c0,
            crate::ai::combat_decisions::combat_manager_get_combatant_count(
                e,
                crate::word_as(manager),
                crate::word_as(player),
                crate::word_as(counter)
            )
        ))
        .u32();
        if count > 0
            && engine_core::typed_call!(
                FAMILY,
                0x0096_7160,
                super::playercharacter_p3::player_character_is_player_detected_by_non_teammates(
                    e,
                    crate::word_as(player),
                    crate::word_as(this)
                )
            )
        {
            typed_call!(
                FAMILY,
                0x008b_7c00,
                actor_factions::add_faction_minor_crime(e, this.cast(), 1u32, 1u8)
            );
        }
        if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, VATS_OBJECT)) == 0
            && count == 0
        {
            let factor = float_setting(e, SLOW_MO_SETTING);
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0093_e530,
                crate::ai::process_actions::player_character_set_slow_mo_camera(
                    e,
                    crate::word_as(player),
                    crate::word_as(this),
                    factor,
                    true,
                    0xffff_ffffu32
                )
            );
        }
    }
}

/// The experience the player gets for the kill: only when the actor was
/// not a teammate's kill (or the attacker is a teammate of the player), is
/// neither a protected nor an unfriendly actor, and the damage tracked on
/// it passes the test against its health.
fn award_experience(e: &mut Engine, this: Ptr<Actor>, attacker: Ptr<Actor>, player: u32) {
    let mut by_player_side = true;
    if typed_call!(
        FAMILY,
        0x0056_6950,
        super::movement::force_next_update(e, word_as(this))
    )
    .into_ret()
    .bool()
    {
        by_player_side =
            !attacker.is_null() && e.vcall(attacker.addr(), ACTOR_SLOT_360, &args![]).bool();
    }
    if e.vcall(this.addr(), ACTOR_SLOT_360, &args![]).bool()
        || e.vcall(this.addr(), ACTOR_SLOT_2E8, &args![]).bool()
        || !by_player_side
    {
        return;
    }
    let first = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
    let tracked = if first != 0 {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
        e.vcall(process, PROCESS_SLOT_730, &args![]).f32()
    } else {
        0.0
    };
    if (tracked as f64) <= 0.0 || tracked.is_nan() {
        return;
    }
    let owner = this.addr() + ACTOR_VALUE_OWNER_OFFSET;
    let base_health = e.vcall(owner, 0x00, &args![0x10u32]).i32() as f32;
    if !engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_0700,
        crate::forms::scales::damage_above_limit(e, tracked, base_health)
    ) {
        return;
    }
    let word = typed_call!(
        FAMILY,
        0x0087_f9f0,
        actor_core_values::base_calculated_level(e, this.cast())
    ) & 0xffff;
    let flag = u32::from(!e.vcall(this.addr(), ACTOR_SLOT_21C, &args![]).bool());
    let points = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x006705b0,
        crate::forms::forms_016::experience_points_get_experience_points(
            e,
            crate::word_as(flag),
            crate::word_as(word)
        )
    ) as f32;
    let multiplier = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005b_e4d0,
        crate::scripts::fields::tesscriptfunctions_read_u32_at_7b8(e, crate::word_as(player))
    );
    let scaled = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0064_8c80,
        crate::forms::entry_conditions::gameplayformulas_query_argument_2(
            e,
            crate::word_as(points),
            crate::word_as(multiplier)
        )
    );
    let rounded = f64::from(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_6ce0,
        crate::crt::game_wrappers::floor_float(e, crate::word_as(scaled))
    ));
    let amount = typed_call!(crt::FAMILY, 0x00ec_62c0, crt::math::ftol2_sse(e, rounded))
        .into_ret()
        .u32();
    e.vcall(player, PLAYER_SLOT_488, &args![amount]);
}

/// Death dialogue or sound: unless the actor is within the hearing
/// distance of the player (and is not a teammate-killed or protected
/// case), a creature plays a creature sound (`PickCreatureSound(8)`) and
/// anything else starts the combat dialogue 6.
fn play_death_voice(e: &mut Engine, ebp: u32, this: Ptr<Actor>, attacker: Ptr<Actor>, player: u32) {
    let mut near = !e.vcall(this.addr(), ACTOR_SLOT_360, &args![]).bool()
        && (engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0052_5420,
            crate::forms::fields::tesobjectweap_read_global_u8(e)
        ) != 0);
    if near {
        let distance = engine_core::typed_call!(
            crate::refr_3d::FAMILY,
            0x0057_23b0,
            crate::refr_3d::queries::tes_object_refr_get_distance_from_reference(
                e,
                crate::word_as(this),
                crate::word_as(player),
                0u8,
                0u8
            )
        );
        let limit = float_setting(e, DEATH_VOICE_DISTANCE_SETTING);
        if limit as f64 >= distance as f64 {
            near = false;
        }
    }
    if near {
        return;
    }
    let manager = e.global::<u32>(COMBAT_DIALOGUE_MANAGER);
    if !e.vcall(this.addr(), ACTOR_SLOT_21C, &args![]).bool() {
        engine_core::typed_call!(super::FAMILY,0x0098_39b0,super::dialogue::start_line(e,crate::word_as(manager),crate::word_as(this),crate::word_as(attacker),crate::word_as(2u32),crate::word_as(6u32),crate::word_as(1u32),crate::word_as(0u32)); words manager, this, attacker, 2u32, 6u32, 1u32, 0u32);
        return;
    }
    let mut creature = 0u32;
    if e.vcall(this.addr(), ACTOR_SLOT_21C, &args![]).bool() {
        creature = base_form(e, this.cast()).addr();
    }
    let sound = if creature != 0 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005f_92d0,
            crate::forms::creature::pick_sound(e, crate::word_as(creature), 8u32)
        )
    } else {
        0
    };
    if sound == 0 {
        engine_core::typed_call!(super::FAMILY,0x0098_39b0,super::dialogue::start_line(e,crate::word_as(manager),crate::word_as(this),crate::word_as(attacker),crate::word_as(2u32),crate::word_as(6u32),crate::word_as(1u32),crate::word_as(0u32)); words manager, this, attacker, 2u32, 6u32, 1u32, 0u32);
        return;
    }
    let handle = ebp - 0x1f8;
    let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, sound));
    let audio = typed_call!(
        game_update::FAMILY,
        0x0045_3a70,
        game_update::readers::audio(e)
    )
    .into_ret()
    .u32();
    engine_core::typed_call!(
        crate::audio::FAMILY,
        0x00ad_73b0,
        crate::audio::bsaudio::bs_audio_get_sound_handle_by_numeric_id(
            e,
            crate::word_as(audio),
            crate::word_as(handle),
            crate::word_as(id),
            0x102u32
        )
    );
    let position = e.vcall(this.addr(), ACTOR_SLOT_POSITION, &args![]).u32();
    let x = e.mem.u32(position);
    let y = e.mem.u32(position + 4);
    let z = e.mem.u32(position + 8);
    e.call(SOUND_HANDLE_SET_POSITION_XYZ, &args![handle, x, y, z]);
    let node = e.vcall(this.addr(), ACTOR_SLOT_1D0, &args![]).u32();
    engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_8f20,
        crate::bs_audio::handle::set_object_to_follow(
            e,
            crate::word_as(handle),
            crate::word_as(node)
        )
    );
    engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_8830,
        crate::bs_audio::handle::play(e, crate::word_as(handle), crate::word_as(0u32))
    );
    typed_call!(
        dispatch::FAMILY,
        0x0048_3710,
        dispatch::refs::nothing_1(e, handle)
    );
}

/// What happens when the player is the one dying: the Pipboy radio is
/// switched off, the death music plays, a VATS playback ends and an open
/// surgery menu closes.
fn player_dies(e: &mut Engine, ebp: u32, this: Ptr<Actor>) {
    engine_core::typed_call!(
        crate::audio::FAMILY,
        0x0083_24e0,
        crate::audio::radio::fallout_radio_pipboy_radio_enable(e, 0u32)
    );
    engine_core::typed_call!(
        crate::audio::FAMILY,
        0x0083_0680,
        crate::audio::media::fn_00830680(e, 0x3e8u32, crate::word_as(0u32))
    );
    let handle = ebp - 0x210;
    let audio = typed_call!(
        game_update::FAMILY,
        0x0045_3a70,
        game_update::readers::audio(e)
    )
    .into_ret()
    .u32();
    let music = e
        .call(
            AUDIO_GET_SOUND_HANDLE_BY_NAME,
            &args![audio, handle, DEATH_MUSIC_NAME, 0x901u32],
        )
        .u32();
    engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_8830,
        crate::bs_audio::handle::play(e, crate::word_as(music), crate::word_as(0u32))
    );
    typed_call!(
        dispatch::FAMILY,
        0x0048_3710,
        dispatch::refs::nothing_1(e, handle)
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009c_8950,
        crate::ai::vats::vats_quit_vats_playback(
            e,
            crate::word_as(VATS_OBJECT),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
    if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this)) != 0 {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
        e.vcall(process, PROCESS_SLOT_3F4, &args![0u32]);
    }
    if typed_call!(
        interface::FAMILY,
        0x0070_2450,
        interface::interface_cpp::interface_is_top_menu_id(e, word_as(0x41eu32))
    )
    .into_ret()
    .bool()
    {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007e_1980,
            crate::interface::surgery_menu::surgery_menu_close(e)
        );
    }
}

/// The last part of the killing: face animation, VATS, process state,
/// `TES` bookkeeping, the ragdoll impulse (with the many vector helpers)
/// and the weapon drop, or `Actor::DoDeathStuff` and the dead flag when
/// there is no process.
fn finish_dying(e: &mut Engine, ebp: u32, this: Ptr<Actor>, attacker: Ptr<Actor>, player: u32) {
    let face = typed_call!(
        FAMILY,
        0x008a_dcb0,
        actor_life_state::face_animation_data(e, this.cast())
    );
    if face != 0 {
        e.vcall(face, 0xd8, &args![1u32, 0u32]);
    }
    if this.addr() == player {
        let vats_acting = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, VATS_OBJECT))
            == 4
            && engine_core::typed_call!(
                FAMILY,
                0x009c_71c0,
                super::components::vats_get_current_action(e, crate::word_as(VATS_OBJECT))
            ) != 0
            && {
                let action = engine_core::typed_call!(
                    FAMILY,
                    0x009c_71c0,
                    super::components::vats_get_current_action(e, crate::word_as(VATS_OBJECT))
                );
                e.mem.u32(action) == 0xf
            };
        if !vats_acting {
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x009c_a1f0,
                crate::ai::vats::fn_009ca1f0(e, crate::word_as(VATS_OBJECT))
            );
        }
    }
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
    if process != 0 && typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process)) == 0 {
        let flag = typed_call!(FAMILY, 0x0089_f540, fn_0089f540(e, Ptr::new(process)))
            .into_ret()
            .u8();
        if flag != 0 {
            let result = e
                .call(ACTOR_GETTER_80CED0, &args![this, u32::from(flag)])
                .u8();
            typed_call!(
                FAMILY,
                0x0089_f520,
                fn_0089f520(e, Ptr::new(process), result)
            );
        }
    }
    if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this)) != 0 {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
        e.vcall(process, PROCESS_SLOT_28, &args![]);
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
        let stamp_object = TIME_STAMP_OBJECT;
        let stamp = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0086_7e30,
            crate::dispatch::misc_018::fn_00867e30(e, crate::word_as(stamp_object))
        );
        e.vcall(process, PROCESS_SLOT_6A0, &args![stamp as f32]);
    }
    let extra = extra_data_list_of(e, this.cast());
    let mut base = typed_call!(
        extra_data::FAMILY,
        0x0042_16f0,
        extra_data::followers::lev_crea_original_base(e, word_as(extra))
    )
    .into_ret()
    .u32();
    if base == 0 {
        base = typed_call!(
            extra_data::FAMILY,
            0x0041_81e0,
            extra_data::access::save_form(e, word_as(this))
        )
        .into_ret()
        .u32();
    }
    let tes = e.global::<u32>(TES_SINGLETON);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_9060,
        crate::cell_refs::tes_p2::fn_00459060(
            e,
            crate::word_as(tes),
            crate::word_as(base),
            crate::word_as(1u32)
        )
    );
    if e.vcall(this.addr(), ACTOR_SLOT_448, &args![]).bool() {
        let extra = extra_data_list_of(e, this.cast());
        typed_call!(
            extra_data::FAMILY,
            0x0041_cda0,
            extra_data::packages::remove_trespass_package(e, word_as(extra))
        );
    }
    let node = typed_call!(
        dispatch::FAMILY,
        0x0043_fcd0,
        dispatch::scene::reference_3d(e, word_as(this))
    )
    .into_ret()
    .u32();
    let velocity = ebp - 0x250;
    let zero = 0.0f32;
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x005532a0, crate::cell_refs::cell_state::create_vector(e, crate::word_as(velocity), crate::word_as(zero), crate::word_as(zero), crate::word_as(zero), crate::word_as(zero)); registers velocity, zero, zero, zero, zero);
    if typed_call!(
        FAMILY,
        0x0093_06d0,
        super::mobile_object::char_controller(e, word_as(this))
    )
    .into_ret()
    .u32()
        != 0
    {
        let linear = ebp - 0x25c;
        let controller = typed_call!(
            FAMILY,
            0x0093_06d0,
            super::mobile_object::char_controller(e, word_as(this))
        )
        .into_ret()
        .u32();
        typed_call!(
            scene::FAMILY,
            0x0066_ca00,
            scene::tree_contacts::character_velocity(e, word_as(controller), word_as(linear))
        );
        typed_call!(
            dispatch::FAMILY,
            0x004a_3e00,
            dispatch::math::havok_vector(e, word_as(velocity), word_as(linear))
        );
    }
    if this.addr() == player {
        typed_call!(
            FAMILY,
            0x0093_1fb0,
            mobile_object::set_chase_bip(e, this.cast(), 1u8)
        );
    } else {
        e.vcall(this.addr(), ACTOR_SLOT_2A0, &args![]);
    }
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
    let alive_body = process != 0
        && typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process)) == 0
        && node != 0;
    if alive_body {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
        let timer = float_setting(e, GREETING_TIMER_SETTING);
        e.vcall(process, PROCESS_SLOT_4B4, &args![timer]);
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
        let mut impulse_branch = e.vcall(process, PROCESS_SLOT_40C, &args![]).u32() == 0;
        if !impulse_branch {
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
            impulse_branch = e.vcall(process, PROCESS_SLOT_40C, &args![]).u32() == 6;
        }
        if impulse_branch {
            apply_death_impulse(e, ebp, this, attacker, player, node, velocity);
        } else if e.vcall(this.addr(), ACTOR_SLOT_234, &args![]).bool() {
            apply_knocked_impulse(e, ebp, this, node);
        }
        let manager = e.global::<u32>(COMBAT_MANAGER);
        let count = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0099_31c0,
            crate::ai::combat_decisions::combat_manager_get_combatant_count(
                e,
                crate::word_as(manager),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        ))
        .u32();
        let too_many = count > int_setting(e, COMBATANT_COUNT_SETTING);
        let skip = too_many && e.vcall(this.addr(), ACTOR_SLOT_38C, &args![]).bool();
        if !skip && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this)) != 0 {
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
            if e.vcall(process, PROCESS_SLOT_52C, &args![]).u32() == 0 {
                let roll = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_7f50,
                    crate::forms::leveled_list::random_number(e)
                ) % 100;
                if roll < int_setting(e, DROP_WEAPON_CHANCE_SETTING)
                    || !e.vcall(this.addr(), ACTOR_SLOT_38C, &args![]).bool()
                {
                    typed_call!(FAMILY, 0x0089_f580, fn_0089f580(e, this));
                }
            }
        }
    } else {
        typed_call!(
            FAMILY,
            0x008b_01c0,
            actor_reactions::do_death_stuff(e, this.cast())
        );
        typed_call!(
            game_update::FAMILY,
            0x0056_5870,
            game_update::scripts::reference_run_script(e, word_as(this))
        );
        e.mem.set_u8(this.addr() + 0x118, 1);
    }
}

/// The impulse a dying actor's body gets when it is not knocked down in a
/// way that already moves it: the direction is the character proxy's
/// velocity direction, the actor's heading when that is zero, or away from
/// the player when the player is the killer.
fn apply_death_impulse(
    e: &mut Engine,
    ebp: u32,
    this: Ptr<Actor>,
    attacker: Ptr<Actor>,
    player: u32,
    node: u32,
    velocity: u32,
) {
    if typed_call!(
        FAMILY,
        0x0087_eeb0,
        super::movement::turret_behavior(e, word_as(this))
    )
    .into_ret()
    .bool()
    {
        return;
    }
    let direction = ebp - 0x274;
    let transformed = ebp - 0x290;
    let rotation = ebp - 0x2b4;
    let rotated = ebp - 0x2c0;
    let player_position = ebp - 0x2cc;
    let own_position = ebp - 0x2d8;
    let difference = ebp - 0x2e4;
    let angular = ebp - 0x2f0;
    copy_vector(e, DEFAULT_DIRECTION, direction);
    let object = engine_core::typed_call!(
        crate::env::FAMILY,
        0x0063_0b40,
        crate::env::water::vector_length(e, velocity, transformed)
    );
    let length = f64::from(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_86d0,
        crate::cell_refs::tes_p2::fn_004586d0(e, crate::word_as(object))
    ));
    if length == 0.0 {
        let heading = e
            .vcall(this.addr(), ACTOR_SLOT_GET_HEADING, &args![0u32])
            .f32();
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_0c90,
            crate::cell_refs::bgsdecalmanager::fn_004a0c90(
                e,
                crate::word_as(rotation),
                crate::word_as(heading)
            )
        );
        let result = typed_call!(
            dispatch::FAMILY,
            0x004b_4500,
            dispatch::math::rotate(e, word_as(rotation), word_as(rotated), word_as(UNIT_VECTOR))
        )
        .into_ret()
        .u32();
        copy_vector(e, result, direction);
    } else {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_8620,
            crate::cell_refs::tes_p2::fn_00458620(
                e,
                crate::word_as(direction),
                crate::word_as(velocity)
            )
        );
        typed_call!(
            dispatch::FAMILY,
            0x004a_0c10,
            dispatch::math::normalize(e, word_as(direction))
        );
    }
    if attacker.addr() == player
        && this.addr() != player
        && typed_call!(
            FAMILY,
            0x0093_06d0,
            super::mobile_object::char_controller(e, word_as(this))
        )
        .into_ret()
        .u32()
            != 0
    {
        copy_vector(e, DEFAULT_DIRECTION, player_position);
        copy_vector(e, DEFAULT_DIRECTION, own_position);
        let controller = typed_call!(
            FAMILY,
            0x0093_06d0,
            super::mobile_object::char_controller(e, word_as(player))
        )
        .into_ret()
        .u32();
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0081_2b00,
            crate::magic::magic_bolt_projectile::bhk_character_controller_get_position(
                e,
                crate::word_as(controller),
                crate::word_as(player_position)
            )
        );
        let controller = typed_call!(
            FAMILY,
            0x0093_06d0,
            super::mobile_object::char_controller(e, word_as(this))
        )
        .into_ret()
        .u32();
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0081_2b00,
            crate::magic::magic_bolt_projectile::bhk_character_controller_get_position(
                e,
                crate::word_as(controller),
                crate::word_as(own_position)
            )
        );
        let result = typed_call!(
            pathing::FAMILY,
            0x0043_9ef0,
            pathing::point::subtract(
                e,
                word_as(own_position),
                word_as(difference),
                word_as(player_position)
            )
        )
        .into_ret()
        .u32();
        copy_vector(e, result, direction);
        typed_call!(
            dispatch::FAMILY,
            0x004a_0c10,
            dispatch::math::normalize(e, word_as(direction))
        );
    }
    typed_call!(
        crate::havok::FAMILY,
        0x00c6_a350,
        crate::havok::display_streams::bhk_world_set_motion(
            e,
            crate::word_as(node),
            crate::word_as(1u32),
            crate::word_as(1u32),
            crate::word_as(1u32),
            crate::word_as(1u32)
        )
    );
    let zero = 0.0f32;
    typed_call!(
        game_update::FAMILY,
        0x0043_d410,
        game_update::frame::update_data_new(
            e,
            word_as(angular),
            word_as(zero),
            word_as(0u32),
            word_as(0u32)
        )
    );
    typed_call!(
        scene::FAMILY,
        0x00a5_9c60,
        scene::walk::update(e, word_as(node), word_as(angular))
    );
    let factor = float_setting(e, DEATH_IMPULSE_SETTING);
    typed_call!(
        pathing::FAMILY,
        0x0043_9180,
        pathing::point::scale_by(e, word_as(direction), word_as(factor))
    );
    engine_core::typed_call!(
        crate::env::FAMILY,
        0x0062_b8d0,
        crate::env::velocity::change_linear(
            e,
            crate::word_as(node),
            crate::word_as(direction),
            false
        )
    );
    e.vcall(this.addr(), ACTOR_SLOT_48, &args![4u32]);
}

/// The push a dying actor gets in the knocked-down state: the body is
/// un-fixed and given an upward velocity along its heading.
fn apply_knocked_impulse(e: &mut Engine, ebp: u32, this: Ptr<Actor>, node: u32) {
    typed_call!(crate::havok::FAMILY, 0x00c8_f210, crate::havok::ragdoll_motion::set_fixed(e, Ptr::new(node), false, 1u32); words node, 0u32, 1u32);
    let rotation = ebp - 0x314;
    let up = ebp - 0x320;
    let rotated = ebp - 0x32c;
    let velocity = ebp - 0x340;
    let heading = e
        .vcall(this.addr(), ACTOR_SLOT_GET_HEADING, &args![0u32])
        .f32();
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_0c90,
        crate::cell_refs::bgsdecalmanager::fn_004a0c90(
            e,
            crate::word_as(rotation),
            crate::word_as(heading)
        )
    );
    let upward: f32 = e.global(UPWARD_COMPONENT);
    typed_call!(
        leaf::FAMILY,
        0x0041_6870,
        leaf::point3_new(e, up, 0.0f32, upward, 0.0f32)
    );
    let result = typed_call!(
        dispatch::FAMILY,
        0x004b_4500,
        dispatch::math::rotate(e, word_as(rotation), word_as(rotated), word_as(up))
    )
    .into_ret()
    .u32();
    copy_vector(e, result, up);
    typed_call!(
        dispatch::FAMILY,
        0x004a_3e00,
        dispatch::math::havok_vector(e, word_as(velocity), word_as(up))
    );
    engine_core::typed_call!(
        crate::env::FAMILY,
        0x0062_b930,
        crate::env::velocity::linear_tree(e, crate::word_as(node), crate::word_as(velocity), false)
    );
}

// Typed from 0089d900
pub fn actor_kill(e: &mut Engine, this: Ptr<Actor>, attacker: Ptr<Actor>, damage: f32) {
    kill(e, this, attacker, damage);
    if e.jg_events() {
        e.site(0x0089_f4a4, &[this.addr()]);
    }
}

/// [`actor_kill`]'s body, up to the epilogue.
fn kill(e: &mut Engine, this: Ptr<Actor>, attacker: Ptr<Actor>, damage: f32) {
    let mut attacker = attacker;
    if e.vcall(this.addr(), ACTOR_SLOT_22C, &args![0u32]).bool() {
        return;
    }
    let player_address = e.global::<u32>(PLAYER_CHARACTER);
    if e.vcall(this.addr(), ACTOR_SLOT_1A0, &args![0u32]).bool() && this.addr() != player_address {
        return;
    }
    // The exe's frame aligns `EBP` to 16 bytes, with 0x364 bytes under it (`SUB ESP,0x34c` under
    // the exception record and `EBX`, then `ESI` and the record link). Three sound handles of
    // 12 bytes (`BSSoundHandle`): attack at `EBP-0x24`, idle at `EBP-0x30`, awake at `EBP-0x3c`.
    e.with_stack(0x364 + 0x10, |e, raw| {
        let ebp = (raw.addr() + 0x364 + 0xf) & !0xf;
        let handles = ebp - 0x3c;
        forget_actor_sound(
            e,
            this,
            handles + 24,
            EXTRA_GET_WEAPON_ATTACK_SOUND,
            EXTRA_SET_WEAPON_ATTACK_SOUND,
            true,
        );
        forget_actor_sound(
            e,
            this,
            handles + 12,
            EXTRA_GET_WEAPON_IDLE_SOUND,
            EXTRA_SET_WEAPON_IDLE_SOUND,
            true,
        );
        forget_actor_sound(
            e,
            this,
            handles,
            EXTRA_GET_CREATURE_AWAKE_SOUND,
            EXTRA_SET_CREATURE_AWAKE_SOUND,
            false,
        );
        if typed_call!(
            FAMILY,
            0x008c_7aa0,
            super::actor_update::thread_is_special(e)
        )
        .into_ret()
        .bool()
        {
            let block = typed_call!(crt::FAMILY, 0x0040_1000, crt::crt_a::operator_new(e, 4u32))
                .into_ret()
                .u32();
            e.mem.set_f32(block, damage);
            e.set(this, Actor::pMyKiller, attacker.cast());
            let tes = typed_call!(FAMILY, 0x0045_37b0, super::actor_update::current_object(e))
                .into_ret()
                .u32();
            engine_core::typed_call!(
                crate::task_queue::FAMILY,
                0x0087_aff0,
                crate::task_queue::interface::task_queue_interface_queue_actor_kill(
                    e,
                    crate::word_as(tes),
                    crate::word_as(this),
                    crate::word_as(block),
                    0u32
                )
            );
            destroy_kill_sound_handles(e, handles);
            return;
        }

        if !attacker.is_null()
            && e.vcall(attacker.addr(), ACTOR_SLOT_360, &args![]).bool()
            && !e.vcall(this.addr(), ACTOR_SLOT_360, &args![]).bool()
        {
            record_kill_statistics(e, this, attacker, player_address);
        }

        e.mem.set_u8(this.addr() + 0xc4, 0);
        let mut was_aggressor = false;
        if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this)) != 0 {
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
            if e.vcall(process, PROCESS_SLOT_1C4, &args![]).bool() {
                was_aggressor = true;
            }
        }
        typed_call!(
            FAMILY,
            0x0093_4250,
            mobile_object_dialogue::stop_current_dialogue(e, this.cast())
        );
        e.vcall(this.addr(), ACTOR_SLOT_STOP_COMBAT, &args![0u32]);
        if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this)) != 0 {
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
            e.vcall(process, PROCESS_SLOT_6C4, &args![]);
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
            e.vcall(process, PROCESS_SLOT_180, &args![]);
        }
        if e.vcall(this.addr(), ACTOR_SLOT_234, &args![]).bool() {
            let collision = e.vcall(this.addr(), ACTOR_SLOT_1D0, &args![]).u32();
            typed_call!(crate::havok::FAMILY, 0x00c8_f210, crate::havok::ragdoll_motion::set_fixed(e, Ptr::new(collision), false, 1u32); words collision, 0u32, 1u32);
        }
        let ragdoll = e.mem.u32(this.addr() + 0xac);
        if ragdoll != 0 {
            typed_call!(crate::havok::FAMILY, 0x00c7_c150, crate::havok::ragdoll_motion::disable_ragdoll_anim(e, Ptr::new(ragdoll), 1u8); words ragdoll, 1u32);
        }

        let setting = typed_call!(
            game_update::FAMILY,
            0x0040_8d60,
            game_update::readers::setting_byte(e, ESSENTIAL_SETTING)
        )
        .into_ret()
        .u32();
        if e.mem.u8(setting) != 0
            && engine_core::typed_call!(
                FAMILY,
                0x0087_f3d0,
                super::actor_core_values::get_essential(e, crate::word_as(this))
            )
        {
            if kill_essential_actor(e, ebp, this, handles) {
                return;
            }
        } else {
            kill_actor(e, ebp, this, &mut attacker, was_aggressor, player_address);
        }

        // The common tail.
        let penetration = e.mem.u32(this.addr() + 0xb0);
        if penetration != 0 {
            engine_core::typed_call!(crate::havok::FAMILY, 0x00ca_20e0, crate::havok::rigid_body_serialization::bhkragdollpenetrationutil_link::bhk_ragdoll_penetration_util_clear(e,crate::word_as(penetration)));
            let output = ebp - 0x348;
            let object = typed_call!(
                FAMILY,
                0x0093_1ed0,
                super::movement::controller_word(e, word_as(this), word_as(output))
            )
            .into_ret()
            .u32();
            let value = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_3a20,
                crate::cell_refs::methods::bgsdecalmanager_get_shift(e, crate::word_as(object))
            );
            let collision = e.vcall(this.addr(), ACTOR_SLOT_1D0, &args![]).u32();
            engine_core::typed_call!(crate::havok::FAMILY, 0x00ca_2ad0, crate::havok::triangle_and_weapon_shapes::support_21_without_nodes_the_attempt_flag_is_raised_and_given_up_after_five_state::without_nodes_the_attempt_flag_is_raised_and_given_up_after_five(e,crate::word_as(penetration),crate::word_as(collision),crate::word_as(value)));
        }
        let report = typed_call!(
            game_update::FAMILY,
            0x0040_8d60,
            game_update::readers::setting_byte(e, DEATH_REPORT_SETTING)
        )
        .into_ret()
        .u32();
        if e.mem.u8(report) != 0 {
            report_death(e, this, attacker);
        }
        let export = (engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_4af0,
            crate::cell_refs::tes::fn_00454af0(e, crate::word_as(EXPORT_SETTING))
        ) != 0);
        if export && this.addr() == player_address {
            e.set(this, Actor::pMyKiller, attacker.cast());
            engine_core::typed_call!(crate::ai::FAMILY, 0x0094_ed40, crate::ai::player_character_p2::player_character_export_progress_data(e, crate::word_as(player_address), crate::word_as(1u32)));
            if !player_killer_patched(e, 0x0089_f351, this) {
                e.set(this, Actor::pMyKiller, Ptr::NULL);
            }
        }
        update_kill_counts(e, ebp, this, attacker, player_address);
        if typed_call!(
            FAMILY,
            0x0089_f500,
            fn_0089f500(e, Ptr::new(player_address))
        )
        .into_ret()
        .u8()
            != 0
        {
            let holder = e.global::<u32>(MAGIC_SHADER_HOLDER);
            let shader = typed_call!(FAMILY, 0x0089_f4e0, fn_0089f4e0(e, Ptr::new(holder)))
                .into_ret()
                .u32();
            if shader != 0 {
                engine_core::typed_call!(
                    FAMILY,
                    0x0097_4a50,
                    super::process_lists::processlists_finish_magic_shader_hit_effect(
                        e,
                        crate::word_as(PROCESS_LISTS),
                        crate::word_as(this),
                        crate::word_as(shader)
                    )
                );
            }
        }
        let beam = e.mem.u32(this.addr() + 0x1a0);
        if beam != 0 {
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x009a_b9a0,
                crate::dispatch::forward::continuous_beam_projectile_set_kill(
                    e,
                    crate::word_as(beam),
                    crate::word_as(this)
                )
            );
        }
        destroy_kill_sound_handles(e, handles);
    });
}
/// Acquire object slot `0x128`: returns the actor it is acquiring from.
const ACQUIRE_OBJECT_SLOT_128: u32 = 0x128;
/// Acquire object slot `0x5c4` (takes `-1` from `StopCombat`).
const ACQUIRE_OBJECT_SLOT_5C4: u32 = 0x5c4;
/// Acquire object slot `0x1c8` (takes `0` from `StopCombat`).
const ACQUIRE_OBJECT_SLOT_1C8: u32 = 0x1c8;
/// `Script::SetActionFlag` (Xbox PDB), cdecl: the actor, its extra data list
/// and the flag.
const SCRIPT_SET_ACTION_FLAG: u32 = 0x005a_c750;
/// `"%.20s stops combat."`.
const STOPS_COMBAT_FORMAT: u32 = 0x0108_4d0c;
/// Process slot `0x620` (takes `1` at the end of `StopCombat`).
const PROCESS_SLOT_620: u32 = 0x620;
/// `1000.0` (`float`), the amount restored to the condition values.
const RESTORE_AMOUNT: u32 = 0x0101_3974;
/// Actor slot `0x30c` (takes a `float`).
const ACTOR_SLOT_30C: u32 = 0x30c;
/// Actor slot `0x310` (returns a `float`; `-1.0` means not yet computed).
const ACTOR_SLOT_310: u32 = 0x310;
/// `InventoryChanges` method `004d1180` (thiscall, takes the actor): returns
/// a `float` in ST0.
const CHANGES_VALUE_4D1180: u32 = 0x004d_1180;

/// The killing part of `Actor::Kill` (the actor is not essential): clears
/// the actor out of the process lists, settles who gets the blame
/// (`attacker` may be replaced by its commanding actor), does the crime,
/// karma and experience bookkeeping for the player, releases furniture,
/// plays the death dialogue or creature sound, sets the life state to 1,
/// handles the player's own death, gives the body a ragdoll impulse and
/// finishes with `Actor::DoDeathStuff` and the debug line.
fn kill_actor(
    e: &mut Engine,
    ebp: u32,
    this: Ptr<Actor>,
    attacker: &mut Ptr<Actor>,
    was_aggressor: bool,
    player: u32,
) {
    engine_core::typed_call!(
        FAMILY,
        0x0096_e2f0,
        super::process_lists::remove_alive_actor(
            e,
            crate::word_as(PROCESS_LISTS),
            crate::word_as(this)
        )
    );
    if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this)) != 0 {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
        e.vcall(process, PROCESS_SLOT_310, &args![0u32]);
    }
    if !attacker.is_null()
        && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, *attacker)) != 0
    {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, *attacker));
        if e.vcall(process, PROCESS_SLOT_52C, &args![]).u32() != 0 {
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, *attacker));
            *attacker = Ptr::new(e.vcall(process, PROCESS_SLOT_52C, &args![]).u32());
        }
    }
    if !attacker.is_null() && e.vcall(attacker.addr(), ACTOR_SLOT_218, &args![]).bool() {
        let mut blamed = true;
        if e.vcall(this.addr(), ACTOR_SLOT_428, &args![]).u32() != 0 {
            let controller = e.vcall(this.addr(), ACTOR_SLOT_428, &args![]).u32();
            blamed = engine_core::typed_call!(
                FAMILY,
                0x0097_fa10,
                super::methods::combat_controller_is_actora_combat_target(
                    e,
                    crate::word_as(controller),
                    crate::word_as(*attacker)
                )
            );
        }
        if blamed {
            e.mem.set_u8(this.addr() + 0xc4, u8::from(!was_aggressor));
            if attacker.addr() == player {
                let flag = ebp - 0x17d;
                e.mem.set_u8(flag, 0);
                let reaction = typed_call!(
                    FAMILY,
                    0x008b_87a0,
                    actor_factions::faction_fight_reaction(
                        e,
                        this.cast(),
                        Ptr::new(player),
                        word_as(flag)
                    )
                );
                if (reaction == 3 || reaction == 2)
                    && engine_core::typed_call!(
                        crate::scripts::FAMILY,
                        0x005a_3790,
                        crate::scripts::conditions_p2::fn_005a3790(e, crate::word_as(this))
                    )
                {
                    e.mem.set_u8(this.addr() + 0xc4, 0);
                }
            }
        }
    }
    if attacker.addr() == player && !e.vcall(this.addr(), ACTOR_SLOT_2E8, &args![]).bool() {
        if e.vcall(this.addr(), ACTOR_SLOT_218, &args![]).bool() {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004d_5c60,
                crate::forms::operations::misc_stat_manager_increment(e, crate::word_as(2u32))
            );
            if !engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_78a0,
                crate::cell_refs::refr_ownership::is_part_of_evil_faction(e, crate::word_as(this))
            ) && e.mem.u8(this.addr() + 0xc4) != 0
            {
                engine_core::typed_call!(
                    FAMILY,
                    0x0095_3f80,
                    super::lifecycle::player_character_set_is_a_murderer(e, crate::word_as(player))
                );
            }
        } else {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004d_5c60,
                crate::forms::operations::misc_stat_manager_increment(e, crate::word_as(3u32))
            );
        }
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004d_5c60,
            crate::forms::operations::misc_stat_manager_increment(e, crate::word_as(0x23u32))
        );
        typed_call!(
            extra_data::FAMILY,
            0x0041_81e0,
            extra_data::access::save_form(e, word_as(this))
        );
        let base = typed_call!(
            extra_data::FAMILY,
            0x0041_81e0,
            extra_data::access::save_form(e, word_as(this))
        )
        .into_ret()
        .u32();
        let karma = e.vcall(base + 0x100, 0x0c, &args![0x17u32]).f32();
        let alignment = typed_call!(
            forms::FAMILY,
            0x0047_e040,
            forms::actor_base_data::alignment_for_karma(e, karma)
        )
        .into_ret()
        .u32();
        if !was_aggressor
            && (typed_call!(
                FAMILY,
                0x008b_8490,
                actor_factions::has_faction_that_cares_about_crime(e, this.cast())
            ) != 0)
        {
            let mut reward = float_setting(e, KARMA_REWARD_SETTING);
            if e.vcall(this.addr(), ACTOR_SLOT_21C, &args![]).bool() {
                reward = float_setting(e, KARMA_REWARD_CREATURE_SETTING);
            }
            if alignment != 1 && alignment <= 4 {
                reward = float_setting(e, KARMA_REWARD_ALIGNMENT_SETTINGS[alignment as usize]);
            }
            if reward as f64 != 0.0 {
                let amount = typed_call!(
                    crt::FAMILY,
                    0x00ec_62c0,
                    crt::math::ftol2_sse(e, reward as f64)
                )
                .into_ret()
                .u32();
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0094_fd30,
                    crate::ai::player_character_p2::player_character_reward_karma(
                        e,
                        crate::word_as(player),
                        crate::word_as(amount)
                    )
                );
            }
        }
    }
    if attacker.addr() == player
        && typed_call!(
            game_update::FAMILY,
            0x0049_97b0,
            game_update::readers::is_walking(e, player)
        )
        .into_ret()
        .bool()
        && !engine_core::typed_call!(
            FAMILY,
            0x0096_7160,
            super::playercharacter_p3::player_character_is_player_detected_by_non_teammates(
                e,
                crate::word_as(player),
                0u32
            )
        )
    {
        let mut weapon_form = 0u32;
        if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, player)) != 0 {
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, player));
            if e.vcall(process, PROCESS_SLOT_CURRENT_WEAPON, &args![])
                .u32()
                != 0
            {
                let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, player));
                let entry = e
                    .vcall(process, PROCESS_SLOT_CURRENT_WEAPON, &args![])
                    .u32();
                weapon_form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
            }
        }
        let mut clear = true;
        if weapon_form != 0
            && !typed_call!(
                game_update::FAMILY,
                0x0064_50c0,
                game_update::readers::is_melee(e, weapon_form)
            )
            .into_ret()
            .bool()
        {
            let number = e
                .call(WEAPON_FORM_NUMBER, &args![weapon_form, 0u32, 0u32])
                .u32();
            if number != int_setting(e, WEAPON_NUMBER_SETTING) {
                let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, player));
                let entry = e
                    .vcall(process, PROCESS_SLOT_CURRENT_WEAPON, &args![])
                    .u32();
                if !e
                    .call(ITEM_CHANGE_HAS_MOD_EFFECT_ACTIVE, &args![entry, 0xbu32])
                    .bool()
                {
                    clear = false;
                }
            }
        }
        if clear {
            e.mem.set_u8(this.addr() + 0xc4, 0);
        }
    }
    award_experience(e, this, *attacker, player);
    release_furniture_marker(e, this);
    if this.addr() != player {
        typed_call!(
            FAMILY,
            0x0087_eef0,
            actor_core::add_default_inventory(e, this.cast())
        );
        e.set(this, Actor::pMyKiller, attacker.cast());
    } else if player_killer_patched(e, 0x0089_e790, this) {
        e.set(this, Actor::pMyKiller, attacker.cast());
    }
    let group = typed_call!(
        FAMILY,
        0x0089_7910,
        actor_get_anim_group(
            e,
            word_as(this),
            word_as(0xe0u32),
            word_as(0u32),
            word_as(0u32),
            word_as(0u32)
        )
    )
    .into_ret()
    .u16();
    if typed_call!(
        animation::FAMILY,
        0x005f_2440,
        animation::anim_group::type_of(e, word_as(u32::from(group)))
    )
    .into_ret()
    .i32()
        == 0xe0
    {
        let process = e.get(this, Actor::pCurrentProcess).addr();
        e.vcall(process, PROCESS_SLOT_614, &args![0x20u32]);
    }
    if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this)) != 0 {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
        e.vcall(process, PROCESS_SLOT_660, &args![]);
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
        if typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process)) == 0 {
            play_death_voice(e, ebp, this, *attacker, player);
        }
    }
    typed_call!(FAMILY, 0x008a_1800, actor_set_life_state(e, this, 1u32));
    typed_call!(
        FAMILY,
        0x008a_5eb0,
        actor_alert::set_havok_weapon(e, this.cast())
    );
    if this.addr() == player {
        player_dies(e, ebp, this);
    }
    finish_dying(e, ebp, this, *attacker, player);
    if (engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005b_6f70,
        crate::scripts::fields::tesscriptfunctions_read_verbose_messages(e)
    ) != 0)
    {
        let name = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_d520,
            crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(this))
        );
        e.call(PRINT_DEBUG_LINE, &args![IS_DEAD_FORMAT, name]);
    }
}

/// The killed actor's teammate test before the kill challenges in [`record_kill_statistics`]
/// (`0056_6950` called at `0x89DC0E` in `Actor::Kill`). JIP LN NVSE's G98 (`KillChallengeFixHook`,
/// a fix, the row `NV_JIP_GAME_PATCHES`) replaces the call: the seam is asked with the actor and
/// its answer's low byte is the test's result. With the word's `FIXES` bit clear: one load, then the
/// exe's call.
#[inline]
fn kill_challenge_teammate(e: &mut Engine, this: Ptr<Actor>) -> bool {
    if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
        if let Some(skip) = e.site(0x0089_dc0e, &[this.addr()]) {
            return skip & 0xff != 0;
        }
    }
    typed_call!(
        FAMILY,
        0x0056_6950,
        super::movement::force_next_update(e, word_as(this))
    )
    .into_ret()
    .bool()
}

// Typed from 008a06c0
pub fn actor_stop_combat(e: &mut Engine, this: Ptr<Actor>, other: Ptr<Actor>) {
    let player_addr = e.global::<u32>(PLAYER_CHARACTER);
    if e.vcall(this.addr(), ACTOR_SLOT_304, &args![]).bool()
        && typed_call!(FAMILY, 0x008a_08c0, fn_008a08c0(e, Ptr::new(player_addr)))
            .into_ret()
            .u8()
            != 0
        && typed_call!(
            ai_queries::FAMILY,
            0x0049_3bb0,
            ai_queries::queries::byte_at_104(e, word_as(this))
        )
        .into_ret()
        .bool()
    {
        let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
        let source = e.vcall(acquire, ACQUIRE_OBJECT_SLOT_128, &args![]).u32();
        if source == player_addr {
            let player_acquire =
                typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, player_addr));
            e.vcall(
                player_acquire,
                ACQUIRE_OBJECT_SLOT_5C4,
                &args![0xffff_ffffu32],
            );
        }
    }
    if other.is_null() || other.addr() == player_addr {
        engine_core::typed_call!(
            FAMILY,
            0x0093_a660,
            super::methods::player_character_remove_actor_from_playercombat_list(
                e,
                crate::word_as(player_addr),
                crate::word_as(this)
            )
        );
    }
    if other.addr() == player_addr {
        engine_core::typed_call!(
            FAMILY,
            0x0096_7220,
            super::playercharacter_p3::player_character_change_perceived_actor_hostile_status(
                e,
                crate::word_as(player_addr),
                crate::word_as(this),
                0u8
            )
        );
    }
    typed_call!(
        FAMILY,
        0x0089_4cc0,
        super::actor_steps::set_block(e, word_as(this), word_as(0u32))
    );
    e.vcall(this.addr(), ACTOR_SLOT_474, &args![0u32]);
    if e.vcall(this.addr(), ACTOR_SLOT_428, &args![]).u32() == 0 {
        typed_call!(FAMILY, 0x008a_08e0, actor_clear_in_combat(e, this, 1));
    } else {
        let controller = typed_call!(FAMILY, 0x008a_0330, fn_008a0330(e, this))
            .into_ret()
            .u32();
        let stopped = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0097_f4d0,
            crate::ai::combat_decisions::combat_controller_stop_combat(
                e,
                crate::word_as(controller),
                crate::word_as(other)
            )
        ))
        .u8();
        let fleeing = e.vcall(this.addr(), ACTOR_SLOT_22C, &args![0u32]).bool();
        if !fleeing && stopped != 0 {
            typed_call!(
                FAMILY,
                0x0088_4f80,
                actor_p2_speed::clear_cached_speeds(e, this.cast())
            );
            // 008a07f7: `005b6f70` is called with nothing pushed (it only
            // reads the byte at `011f158c` and returns).
            if (engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x005b_6f70,
                crate::scripts::fields::tesscriptfunctions_read_verbose_messages(e)
            ) != 0)
            {
                let name = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0055_d520,
                    crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(this))
                );
                e.call(PRINT_DEBUG_LINE, &args![STOPS_COMBAT_FORMAT, name]);
            }
            typed_call!(
                FAMILY,
                0x0088_1680,
                actor_core_packages::end_interrupt_package(e, this.cast(), true)
            );
            typed_call!(FAMILY, 0x008a_08e0, actor_clear_in_combat(e, this, 1));
            let extra = engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x005d_43c0,
                crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                    e,
                    crate::word_as(this)
                )
            );
            e.call(SCRIPT_SET_ACTION_FLAG, &args![this, extra, 0x40u32]);
            e.set(this, Actor::eQueuedattack, 0xff);
            let process = e.get(this, Actor::pCurrentProcess).addr();
            e.vcall(process, PROCESS_SLOT_620, &args![1u32]);
        }
    }
    if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this)) != 0 {
        let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
        e.vcall(acquire, ACQUIRE_OBJECT_SLOT_1C8, &args![0u32]);
        let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
        e.vcall(acquire, PROCESS_SLOT_64C, &args![]);
    }
}

// Typed from 008a08c0
/// The byte at `+0x7c4` (`StopCombat` calls it on the player).
pub fn fn_008a08c0(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr() + 0x7c4)
}

// Typed from 008a08e0
pub fn actor_clear_in_combat(e: &mut Engine, this: Ptr<Actor>, restore: u8) {
    let was_in_combat = e.get(this, Actor::bInCombat);
    e.set(this, Actor::bInCombat, false);
    if !e.vcall(this.addr(), ACTOR_SLOT_360, &args![]).bool()
        && !e.vcall(this.addr(), ACTOR_SLOT_21C, &args![]).bool()
        && restore != 0
        && was_in_combat
        && engine_core::typed_call!(
            FAMILY,
            0x0087_f3d0,
            super::actor_core_values::get_essential(e, crate::word_as(this))
        )
    {
        typed_call!(
            FAMILY,
            0x008a_0960,
            actor_restore_full_health_and_conditions(e, this)
        );
    }
}

// Typed from 008a0960
/// The full-health hook replaces the stack allocation at 008a0963, before the value-owner call.
pub fn actor_restore_full_health_and_conditions(e: &mut Engine, this: Ptr<Actor>) {
    if e.hook_users(engine_core::extend::Hook::NoHealthReset) != 0
        && e.site(0x008a_0963, &[this.addr()]).is_some()
    {
        return;
    }
    for actor_value in [0x10u32, 0x16] {
        let current = e.vcall(this.addr() + 0xa4, 0x14, &args![actor_value]).f32();
        if (current as f64) < e.global::<f64>(ZERO_DOUBLE) {
            let amount = to_float(-(current as f64) + e.global::<f64>(ONE_DOUBLE));
            typed_call!(
                FAMILY,
                0x0088_b740,
                actor_p2_sight::restore_actor_value(e, this.cast(), actor_value, word_as(amount))
            );
        }
    }
    let amount: f32 = e.global(RESTORE_AMOUNT);
    for actor_value in [0x1fu32, 0x1d, 0x1e, 0x1b, 0x1c, 0x1a, 0x19] {
        typed_call!(
            FAMILY,
            0x0088_b740,
            actor_p2_sight::restore_actor_value(e, this.cast(), actor_value, amount)
        );
    }
}

/// The `Actor` an actor-value owner pointer (`Actor + 0xa4`) belongs to, or 0.
fn actor_of_value_owner(owner: u32) -> u32 {
    if owner == 0 {
        0
    } else {
        owner.wrapping_sub(0xa4)
    }
}

// Typed from 008a0a90
pub fn fn_008a0a90(e: &mut Engine, owner: u32) -> f64 {
    let actor = actor_of_value_owner(owner);
    e.vcall(actor, 0x43c, &args![]).f64()
}

// Typed from 008a0ad0
pub fn fn_008a0ad0(e: &mut Engine, owner: u32) -> f64 {
    let actor = actor_of_value_owner(owner);
    e.vcall(actor, 0x440, &args![]).f64()
}

// Typed from 008a0b10
pub fn actor_get_current_speed(e: &mut Engine, this: Ptr<Actor>) -> f32 {
    let process = e.get(this, Actor::pCurrentProcess).addr();
    if process != 0 && typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process)) == 0 {
        let flags = |e: &mut Engine, mask: u32| -> bool {
            typed_call!(
                FAMILY,
                0x0088_46e0,
                super::actor_frame::mover_flags(e, word_as(this))
            )
            .into_ret()
            .u32()
                & mask
                != 0
        };
        if !flags(e, 0x200) {
            if !flags(e, 0x800) {
                if !flags(e, 0x2000) {
                    to_float(typed_call!(
                        FAMILY,
                        0x0088_4dc0,
                        actor_p2_speed::walk_speed(e, this.cast())
                    ))
                } else {
                    typed_call!(
                        FAMILY,
                        0x0088_6010,
                        actor_p2_speed::speed_647fd0(e, this.cast())
                    )
                }
            } else {
                typed_call!(
                    FAMILY,
                    0x0088_5d90,
                    actor_p2_speed::speed_647f50(e, this.cast())
                )
            }
        } else if !flags(e, 0x800) {
            if !flags(e, 0x2000) {
                to_float(typed_call!(
                    FAMILY,
                    0x0088_4eb0,
                    actor_p2_speed::run_speed(e, this.cast())
                ))
            } else {
                typed_call!(
                    FAMILY,
                    0x0088_6010,
                    actor_p2_speed::speed_647fd0(e, this.cast())
                )
            }
        } else {
            typed_call!(
                FAMILY,
                0x0088_5ed0,
                actor_p2_speed::speed_647f90(e, this.cast())
            )
        }
    } else if typed_call!(
        ai_queries::FAMILY,
        0x0049_3bb0,
        ai_queries::queries::byte_at_104(e, word_as(this))
    )
    .into_ret()
    .bool()
        && !(engine_core::typed_call!(
            FAMILY,
            0x008d_8270,
            super::fields::middle_high_process_is_heavy_body_armor_worn(e, crate::word_as(this))
        ) != 0)
    {
        to_float(typed_call!(
            FAMILY,
            0x0088_4eb0,
            actor_p2_speed::run_speed(e, this.cast())
        ))
    } else {
        to_float(typed_call!(
            FAMILY,
            0x0088_4dc0,
            actor_p2_speed::walk_speed(e, this.cast())
        ))
    }
}

// Typed from 008a0c20
pub fn fn_008a0c20(e: &mut Engine, this: Ptr<Actor>) -> f32 {
    let value = e.vcall(this.addr() + 0xa4, 0x0c, &args![0xdu32]).f32();
    e.with_stack(4, |e, slot| {
        e.mem.set_f32(slot.addr(), value);
        e.call(HANDLE_ENTRY_POINT, &args![0x16u32, this, slot]);
        e.mem.f32(slot.addr())
    })
}

// Typed from 008a0c60
pub fn fn_008a0c60(e: &mut Engine, this: Ptr<Actor>) -> f32 {
    let speed = e.vcall(this.addr(), ACTOR_SLOT_310, &args![]).f32();
    if speed as f64 == e.global::<f64>(MINUS_ONE_DOUBLE) {
        let changes = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_f220,
            crate::forms::component_queries::inventory_changes_get_inventory_changes(
                e,
                crate::word_as(this)
            )
        );
        let value = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004d_1180,
            crate::forms::inventorychanges::fn_004d1180(
                e,
                crate::word_as(changes),
                crate::word_as(this)
            )
        );
        e.vcall(this.addr(), ACTOR_SLOT_30C, &args![value]);
    }
    e.vcall(this.addr(), ACTOR_SLOT_310, &args![]).f32()
}

// Typed from 008a0cd0
pub fn fn_008a0cd0(e: &mut Engine, owner: u32) -> f64 {
    let player_addr = e.global::<u32>(PLAYER_CHARACTER);
    let flag = typed_call!(
        game_update::FAMILY,
        0x004d_1360,
        game_update::readers::weight_mode_one(e, player_addr)
    )
    .into_ret()
    .u8();
    let actor = actor_of_value_owner(owner);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0057_7250, crate::cell_refs::reference_updates::tesobjectrefr_query_get_extra_list(e, crate::word_as(actor), crate::word_as(flag)); registers actor, flag).f64()
}
/// `8192.0` (`double`), the distance from the player beyond which nothing is
/// detected.
const DETECTION_MAX_DISTANCE: u32 = 0x0108_4d28;
/// Acquire object slot `0x504`: the detection record of an actor (takes the
/// actor and a flag; `+8` level, `+0x1c` and `+0x1e` bytes).
const ACQUIRE_OBJECT_SLOT_504: u32 = 0x504;
/// Acquire object slot `0x1fc` (takes two actors).
const ACQUIRE_OBJECT_SLOT_1FC: u32 = 0x1fc;
/// Acquire object slot `0x734` (returns a `float`).
const ACQUIRE_OBJECT_SLOT_734: u32 = 0x734;
/// Acquire object slot `0xf0` (takes seven words, see
/// [`detection_level_against_actor`]).
const ACQUIRE_OBJECT_SLOT_F0: u32 = 0xf0;
/// Counter incremented by every line of sight detection check
/// (`0x011dea38`).
const DETECTION_CHECK_COUNTER: u32 = 0x011d_ea38;
/// `float` `2.0` the combined check stores when the package test fails.
const DETECTION_FLOAT_TWO: u32 = 0x0101_62c0;
/// Settings object whose float is the detection scale (`0x011d0f90`).
const SETTING_DETECTION_SCALE: u32 = 0x011d_0f90;
/// Settings object whose float is the view cone angle in degrees
/// (`0x011cd668`).
const SETTING_VIEW_CONE_ANGLE: u32 = 0x011c_d668;
/// Settings object whose integer is added for worn armor of the first kind
/// (`0x011d1554`).
const SETTING_ARMOR_BONUS_A: u32 = 0x011d_1554;
/// Settings object whose integer is added for worn armor of the second kind
/// (`0x011d0538`).
const SETTING_ARMOR_BONUS_B: u32 = 0x011d_0538;
/// Settings object whose float scales the distance when the entry point
/// `0x45` result is positive (`0x011d031c`).
const SETTING_DISTANCE_SCALE: u32 = 0x011d_031c;
/// `0.017453292` (`double`), degrees to radians.
const DEGREES_TO_RADIANS: u32 = 0x0102_3128;
/// `0.875` (`float`) passed to `00885520`.
const FLOAT_0_875: u32 = 0x0108_4d20;
/// `0097fd60`: thiscall on the combat controller, takes the line of sight
/// number.
/// `ActorValueOwner::GetClampedActorFloatValue` (Xbox PDB): thiscall on the
/// owner at `actor + 0xa4`, takes the actor value; returns a `float`.
const GET_CLAMPED_ACTOR_FLOAT_VALUE: u32 = 0x0066_ef50;
/// Actor value number whose clamped value is the detecting actor's
/// perception.
const ACTOR_VALUE_PERCEPTION: u32 = 6;

/// JIP LN NVSE's G33 (JIP's own, `INSTALLED`; `GetKiller` reads it) in `Actor::Kill`: at `0x89E790`
/// the player's killer is stored too (the jump lands on the store, past `0087eef0`), at `0x89F351`
/// it is not cleared after the progress export. True when the seam `site` answers. With the word's
/// `INSTALLED` bit clear: one load, false (the exe's jumps).
#[inline]
fn player_killer_patched(e: &mut Engine, site: u32, this: Ptr<Actor>) -> bool {
    e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0
        && e.site(site, &[this.addr()]).is_some()
}

/// The mark [`actor_set_life_state`] gives a change of state (slot `0x48`, its `push 0x400` at
/// `0x8A19CE`). JIP LN NVSE's G18 (a fix) writes `0x404` (the state saved with the actor): the
/// seam at `0x8A19CF` answers the word. With the word's `FIXES` bit clear: one load, then `0x400`.
#[inline]
fn life_state_mark(e: &mut Engine, this: Ptr<Actor>) -> u32 {
    if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
        if let Some(mark) = e.site(0x008a_19cf, &[this.addr()]) {
            return mark;
        }
    }
    0x400
}

/// The detected actor's teammate test in [`detection_level_against_actor`] (`0056_6950`, the
/// byte `+0x18D`), called at `0x8A0DAB`, `0x8A1291` and `0x8A131D`. JIP LN NVSE's
/// `DetectionTeammateHook` (its patch G53, part of JIP once it answers "installed") replaces the
/// three calls: the seam is asked with the actor and its answer's low byte is the test's result
/// (the call not made). With the word's `INSTALLED` bit clear: one load, then the exe's call.
#[inline]
fn detection_teammate(e: &mut Engine, site: u32, actor: Ptr<Actor>) -> bool {
    if e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0 {
        if let Some(teammate) = e.site(site, &[actor.addr()]) {
            return teammate & 0xff != 0;
        }
    }
    typed_call!(
        FAMILY,
        0x0056_6950,
        super::movement::force_next_update(e, word_as(actor))
    )
    .into_ret()
    .bool()
}

/// The detected actor's level word in [`detection_level_against_actor`]: its actor value owner's
/// (`+0xA4`) virtual `+0x28`, called at `0x8A147C`. JIP LN NVSE's `DetectionGetLevelHook` (G53)
/// replaces that call: the seam is asked with the actor and an answer is the owner the function
/// read from the actor's own table is called on instead (JIP: the player's, for an actor with its
/// detection fix flag). With the word's `INSTALLED` bit clear: one load, then the exe's call.
#[inline]
fn detection_level_source(e: &mut Engine, actor: Ptr<Actor>) -> u32 {
    let owner = actor.addr() + 0xa4;
    if e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0 {
        if let Some(source) = e.site(0x008a_147c, &[actor.addr()]) {
            let vtable = e.mem.u32(owner);
            let function = e.mem.u32(vtable.wrapping_add(0x28));
            return e.call(function, &[source]).u32();
        }
    }
    e.vcall(owner, 0x28, &args![]).u32()
}

// Typed from 008a0d10
/// Slot 0x504 can supply a noticed byte before the target loses its node (008a0e39–008a0e46).
#[allow(clippy::too_many_arguments)]
pub fn actor_get_detection_level_against_actor(
    e: &mut Engine,
    this: Ptr<Actor>,
    use_line: u8,
    other: Ptr<Actor>,
    seen: Ptr,
    report: u8,
    report_always: u8,
    _unused_7: u32,
    seen_line: Ptr,
) -> i32 {
    e.with_stack(0x18, |e, scratch| {
        detection_level_against_actor(
            e,
            this,
            use_line,
            other,
            seen,
            report,
            report_always,
            seen_line,
            scratch.addr(),
        )
    })
}

/// The body of [`actor_get_detection_level_against_actor`]; `scratch` is the
/// block of locals the game keeps on its stack (`+0` the entry point `0x45`
/// result, `+4` the line of sight number, `+8` the entry point `0x1f`
/// result, `+0xc`, `+0x10`, `+0x14` the formula's three out `float`s).
#[allow(clippy::too_many_arguments)]
fn detection_level_against_actor(
    e: &mut Engine,
    this: Ptr<Actor>,
    use_line: u8,
    other: Ptr<Actor>,
    seen: Ptr,
    report: u8,
    report_always: u8,
    seen_line: Ptr,
    scratch: u32,
) -> i32 {
    let player_addr = e.global::<u32>(PLAYER_CHARACTER);
    let zero: f64 = e.global(ZERO_DOUBLE);
    if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this)) == 0 {
        return 0;
    }
    let mut result: i32 = 0x7fff_ffff;
    e.mem.set_u8(seen.addr(), 0);
    e.mem.set_f32(scratch, 0.0);
    e.call(HANDLE_ENTRY_POINT, &args![0x45u32, this, scratch]);
    let limit: f64 = e.global(DETECTION_MAX_DISTANCE);
    // x87 `FCOMP` + `TEST AH,1` treats an unordered result as "below".
    let first = f64::from(engine_core::typed_call!(
        crate::refr_3d::FAMILY,
        0x0057_23b0,
        crate::refr_3d::queries::tes_object_refr_get_distance_from_reference(
            e,
            crate::word_as(this),
            crate::word_as(player_addr),
            0u8,
            0u8
        )
    ));
    if first >= limit {
        return -100;
    }
    let second = f64::from(engine_core::typed_call!(
        crate::refr_3d::FAMILY,
        0x0057_23b0,
        crate::refr_3d::queries::tes_object_refr_get_distance_from_reference(
            e,
            crate::word_as(other),
            crate::word_as(player_addr),
            0u8,
            0u8
        )
    ));
    if second >= limit {
        return -100;
    }
    if detection_teammate(e, 0x008a_0dab, other)
        && !typed_call!(
            ai_queries::FAMILY,
            0x0049_3bb0,
            ai_queries::queries::byte_at_104(e, word_as(other))
        )
        .into_ret()
        .bool()
        && typed_call!(
            game_update::FAMILY,
            0x0049_97b0,
            game_update::readers::is_walking(e, player_addr)
        )
        .into_ret()
        .bool()
        && !typed_call!(
            ai_queries::FAMILY,
            0x0049_3bb0,
            ai_queries::queries::byte_at_104(e, player_addr)
        )
        .into_ret()
        .bool()
    {
        return -100;
    }
    let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
    let record = e
        .vcall(acquire, ACQUIRE_OBJECT_SLOT_504, &args![other, 0u32])
        .u32();
    if record != 0 {
        result = e.mem.i32(record + 8);
        let byte = e.mem.u8(record + 0x1e);
        e.mem.set_u8(seen.addr(), byte);
    }
    if e.vcall(other.addr(), ACTOR_SLOT_1D0, &args![]).u32() == 0 {
        return -100;
    }
    if use_line == 0 {
        if result == 0x7fff_ffff {
            result = -100;
        } else if record != 0 && !seen_line.is_null() {
            let byte = e.mem.u8(record + 0x1c);
            e.mem.set_u8(seen_line.addr(), byte);
        }
        return result;
    }

    let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
    let package_target = e.vcall(acquire, PROCESS_SLOT_22C, &args![]).u32();
    let mut package_bonus: f32 = 0.0;
    if package_target != 0
        && typed_call!(
            ai_queries::FAMILY,
            0x0041_ca90,
            ai_queries::queries::package_type(e, package_target)
        )
        .into_ret()
        .u32()
            == 9
    {
        let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
        package_bonus = if e
            .vcall(acquire, ACQUIRE_OBJECT_SLOT_1FC, &args![this, other])
            .bool()
        {
            1.0
        } else {
            e.global(DETECTION_FLOAT_TWO)
        };
    }
    let mut distance = engine_core::typed_call!(
        crate::refr_3d::FAMILY,
        0x0057_23b0,
        crate::refr_3d::queries::tes_object_refr_get_distance_from_reference(
            e,
            crate::word_as(this),
            crate::word_as(other),
            0u8,
            0u8
        )
    );
    let counter: u32 = e.global(DETECTION_CHECK_COUNTER);
    e.set_global(DETECTION_CHECK_COUNTER, counter.wrapping_add(1));
    let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, other));
    let stealth_float = e.vcall(acquire, ACQUIRE_OBJECT_SLOT_734, &args![]).f64();
    let mut sneak_bonus = typed_call!(
        crt::FAMILY,
        0x00ec_62c0,
        crt::math::ftol2_sse(e, stealth_float)
    )
    .into_ret()
    .i32();
    let value = e.vcall(this.addr() + 0xa4, 0x0c, &args![0x32u32]).f64();
    if value > zero {
        let scale_ptr = typed_call!(
            game_update::FAMILY,
            0x0040_3e20,
            game_update::readers::setting_float(e, SETTING_DETECTION_SCALE)
        )
        .into_ret()
        .u32();
        let scale = e.mem.f32(scale_ptr) as f64;
        let scaled = typed_call!(crt::FAMILY, 0x00ec_62c0, crt::math::ftol2_sse(e, scale))
            .into_ret()
            .i32();
        sneak_bonus = scaled.wrapping_mul(sneak_bonus);
        if sneak_bonus > 100 {
            sneak_bonus = 100;
        }
    }
    // The line of sight call reports through the number at `scratch + 4`.
    e.mem.set_u32(scratch + 4, 3);
    let line_of_sight_flag = 1u32;
    let line = u8::from(typed_call!(
        FAMILY,
        0x0088_b880,
        actor_p2_sight::line_of_sight(
            e,
            this.cast(),
            true,
            other.cast(),
            1u8,
            word_as(scratch + 4),
            word_as(line_of_sight_flag)
        )
    ));
    if e.vcall(this.addr(), ACTOR_SLOT_428, &args![]).u32() != 0 {
        let controller = typed_call!(FAMILY, 0x008a_0330, fn_008a0330(e, this))
            .into_ret()
            .u32();
        if typed_call!(
            magic::FAMILY,
            0x0040_30b0,
            magic::alchemy_item::addiction_item(e, word_as(controller))
        )
        .into_ret()
        .u32()
            == other.addr()
        {
            let line_number = e.mem.u32(scratch + 4);
            let controller = typed_call!(FAMILY, 0x008a_0330, fn_008a0330(e, this))
                .into_ret()
                .u32();
            engine_core::typed_call!(
                FAMILY,
                0x0097_fd60,
                super::lifecycle::combatcontroller_invoke_p_combat_state_3(
                    e,
                    crate::word_as(controller),
                    crate::word_as(line_number)
                )
            );
        }
    }
    // The flag passed to the line of sight call is always 1, so the result
    // always goes to the second output (`seen_line`), which the callers of
    // this mode supply.
    e.mem.set_u8(seen_line.addr(), line);
    if line != 0 {
        let angle_ptr = typed_call!(
            game_update::FAMILY,
            0x0040_3e20,
            game_update::readers::setting_float(e, SETTING_VIEW_CONE_ANGLE)
        )
        .into_ret()
        .u32();
        let radians: f64 = e.global(DEGREES_TO_RADIANS);
        let angle = to_float(e.mem.f32(angle_ptr) as f64 * radians);
        let point = typed_call!(
            dispatch::FAMILY,
            0x0043_6aa0,
            dispatch::refs::position(e, word_as(other))
        )
        .into_ret()
        .u32();
        let in_cone = typed_call!(
            FAMILY,
            0x0088_c570,
            actor_p2_sight::is_point_in_view_cone(e, this.cast(), Ptr::new(point), word_as(angle))
        );
        e.mem.set_u8(seen.addr(), in_cone as u8);
    } else {
        e.mem.set_u8(seen.addr(), 0);
    }

    // Worn armor of the detected actor.
    let armor = typed_call!(
        FAMILY,
        0x0089_1b90,
        actor_p2_items::armor_being_worn(e, other.cast(), 2u32)
    );
    let armor_value = typed_call!(
        FAMILY,
        0x0089_1be0,
        actor_p2_items::item_weight(e, other.cast(), Ptr::new(armor))
    );
    let mut armor_bonus: i32 = 0;
    let armor_form = if armor != 0 {
        typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, armor))
    } else {
        0
    };
    if armor != 0 {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_59e0,
            crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_12(
                e,
                crate::word_as(armor),
                1u32
            )
        );
    }
    if armor_form != 0 {
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004c_0bd0,
            crate::forms::fields::inventorychanges_test_bit_7_at_8(
                e,
                crate::word_as(armor_form + 0x70)
            )
        ) {
            let bonus = typed_call!(
                multibound::FAMILY,
                0x0043_d4d0,
                multibound::getters::setting_value(e, word_as(SETTING_ARMOR_BONUS_A))
            )
            .into_ret()
            .u32();
            armor_bonus = armor_bonus.wrapping_add(e.mem.i32(bonus));
        } else if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0051_4450,
            crate::forms::fields::test_bit_3_at_8(e, crate::word_as(armor_form + 0x70))
        ) {
            let bonus = typed_call!(
                multibound::FAMILY,
                0x0043_d4d0,
                multibound::getters::setting_value(e, word_as(SETTING_ARMOR_BONUS_B))
            )
            .into_ret()
            .u32();
            armor_bonus = armor_bonus.wrapping_add(e.mem.i32(bonus));
        }
    }

    let this_in_combat = typed_call!(
        ai_queries::FAMILY,
        0x0049_3bb0,
        ai_queries::queries::byte_at_104(e, word_as(this))
    )
    .into_ret()
    .u8();
    let word_472380 = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_2380,
        crate::forms::fields::tesfile_read_u32_at_150(e, crate::word_as(other))
    );
    let seen_now = (e.mem.u8(seen.addr()) != 0) as u32;
    let mut byte_4938e0 = typed_call!(
        game_update::FAMILY,
        0x0049_38e0,
        game_update::readers::is_moving(e, word_as(other))
    )
    .into_ret()
    .u8();
    let mut other_running = 0u8;
    if typed_call!(
        FAMILY,
        0x0088_46e0,
        super::actor_frame::mover_flags(e, word_as(other))
    )
    .into_ret()
    .u32()
        & 0x200
        != 0
    {
        other_running = 1;
    }
    e.mem.set_f32(scratch + 8, 0.0);
    e.call(HANDLE_ENTRY_POINT, &args![0x1fu32, other, scratch + 8]);
    if e.mem.f32(scratch + 8) as f64 != zero {
        other_running = 0;
    }
    let mut other_moving = typed_call!(
        game_update::FAMILY,
        0x0049_97b0,
        game_update::readers::is_walking(e, word_as(other))
    )
    .into_ret()
    .u8();
    let cell = typed_call!(
        ai_queries::FAMILY,
        0x008d_6f30,
        ai_queries::queries::word_at_40(e, word_as(this))
    )
    .into_ret()
    .u32();
    let position = e.vcall(this.addr(), ACTOR_SLOT_POSITION, &args![]).u32();
    let float_0_875: f32 = e.global(FLOAT_0_875);
    typed_call!(
        FAMILY,
        0x0088_5520,
        super::actor_steps::is_under_water(
            e,
            word_as(this),
            word_as(position),
            word_as(cell),
            word_as(float_0_875)
        )
    );
    let this_flag_1ac = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0057_9670, crate::cell_refs::methods::tesobjectrefr_get_offset_3(e, crate::word_as(this)); registers this).u8();
    // The code tests the other actor's cell flag (`00425fd0`) and keeps the
    // result in a local it never reads.
    if typed_call!(
        ai_queries::FAMILY,
        0x008d_6f30,
        ai_queries::queries::word_at_40(e, word_as(other))
    )
    .into_ret()
    .u32()
        != 0
    {
        let cell = typed_call!(
            ai_queries::FAMILY,
            0x008d_6f30,
            ai_queries::queries::word_at_40(e, word_as(other))
        )
        .into_ret()
        .u32();
        typed_call!(
            game_update::FAMILY,
            0x0042_5fd0,
            game_update::frame::cell_is_interior(e, cell)
        );
    }
    let own_perception = e
        .call(
            GET_CLAMPED_ACTOR_FLOAT_VALUE,
            &args![this.addr() + 0xa4, ACTOR_VALUE_PERCEPTION],
        )
        .f64();
    let own_perception = typed_call!(
        crt::FAMILY,
        0x00ec_62c0,
        crt::math::ftol2_sse(e, own_perception)
    )
    .into_ret()
    .i32();
    let other_stealth = e
        .call(
            GET_CLAMPED_ACTOR_FLOAT_VALUE,
            &args![other.addr() + 0xa4, 0x2au32],
        )
        .f64();
    let mut other_stealth = typed_call!(
        crt::FAMILY,
        0x00ec_62c0,
        crt::math::ftol2_sse(e, other_stealth)
    )
    .into_ret()
    .i32();
    if detection_teammate(e, 0x008a_1291, other) {
        let player_stealth = e
            .call(
                GET_CLAMPED_ACTOR_FLOAT_VALUE,
                &args![player_addr + 0xa4, 0x2au32],
            )
            .f64();
        let player_stealth = typed_call!(
            crt::FAMILY,
            0x00ec_62c0,
            crt::math::ftol2_sse(e, player_stealth)
        )
        .into_ret()
        .i32();
        if other_stealth < player_stealth {
            other_stealth = player_stealth;
        }
    }
    let mut stealth_flag = 0u8;
    let value = e.vcall(other.addr() + 0xa4, 0x0c, &args![0x30u32]).f64();
    if value > zero || e.vcall(other.addr() + 0xa4, 0x08, &args![0x31u32]).i32() > 0 {
        stealth_flag = 1;
    }
    if detection_teammate(e, 0x008a_131d, other) {
        let value = e.vcall(player_addr + 0xa4, 0x0c, &args![0x30u32]).f64();
        if value > zero || e.vcall(player_addr + 0xa4, 0x08, &args![0x31u32]).i32() > 0 {
            stealth_flag = 1;
        }
    }
    let height = typed_call!(
        FAMILY,
        0x0088_53a0,
        super::actor_update::height(e, word_as(this))
    )
    .into_ret()
    .f32();
    let height_class = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0064_2e80,
        crate::forms::unplaced_a_009::divide_above_threshold(e, height)
    ) as u32;
    e.mem.set_f32(scratch + 0x0c, 0.0);
    e.mem.set_f32(scratch + 0x10, 0.0);
    e.mem.set_f32(scratch + 0x14, 0.0);
    let mut cell_flag_clear = 1u8;
    if typed_call!(
        ai_queries::FAMILY,
        0x008d_6f30,
        ai_queries::queries::word_at_40(e, word_as(this))
    )
    .into_ret()
    .u32()
        != 0
    {
        let cell = typed_call!(
            ai_queries::FAMILY,
            0x008d_6f30,
            ai_queries::queries::word_at_40(e, word_as(this))
        )
        .into_ret()
        .u32();
        if typed_call!(
            game_update::FAMILY,
            0x0042_5fd0,
            game_update::frame::cell_is_interior(e, cell)
        )
        .into_ret()
        .bool()
        {
            cell_flag_clear = 0;
        }
    }
    let mut group_member_other = 0u8;
    if !(engine_core::typed_call!(
        FAMILY,
        0x008d_8270,
        super::fields::middle_high_process_is_heavy_body_armor_worn(e, crate::word_as(this))
    ) != 0)
        && typed_call!(FAMILY, 0x008a_16b0, fn_008a16b0(e, this))
            .into_ret()
            .u32()
            != 0
        && other.addr()
            != typed_call!(FAMILY, 0x008a_16b0, fn_008a16b0(e, this))
                .into_ret()
                .u32()
    {
        group_member_other = 1;
    }
    e.mem.set_f32(scratch + 8, 0.0);
    e.call(HANDLE_ENTRY_POINT, &args![0x1fu32, other, scratch + 8]);
    if e.mem.f32(scratch + 8) as f64 != zero && other_moving != 0 {
        byte_4938e0 = 0;
    }
    let this_word = e.vcall(this.addr() + 0xa4, 0x28, &args![]).u32() & 0xffff;
    let other_word = detection_level_source(e, other) & 0xffff;
    let entry_result = e.mem.f32(scratch);
    let mut line_flag = line;
    if (entry_result as f64) > zero {
        line_flag = 1;
        let scale_ptr = typed_call!(
            game_update::FAMILY,
            0x0040_3e20,
            game_update::readers::setting_float(e, SETTING_DISTANCE_SCALE)
        )
        .into_ret()
        .u32();
        distance = to_float(distance as f64 * e.mem.f32(scale_ptr) as f64);
        stealth_flag = 0;
        other_moving = 0;
    }
    let package_int = typed_call!(
        crt::FAMILY,
        0x00ec_62c0,
        crt::math::ftol2_sse(e, package_bonus as f64)
    )
    .into_ret()
    .u32();
    // The seam at the formula's call (`0x8A152D`, ADR-0016): JIP LN NVSE's GetDetectionValue
    // hook, asked with `other`; an answer is JIP's forced value for it: bit 16 set adds its low
    // half (signed) to the formula's result, clear replaces the result (the formula is not
    // called). While the hook has no user: one load.
    let forced = if e.hook_users(engine_core::extend::Hook::GetDetectionValue) != 0 {
        e.site(0x008a_152d, &[other.addr()])
    } else {
        None
    };
    let formula = |e: &mut Engine| {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0064_2ed0,
            crate::forms::unplaced_a_009::calculate_detection_level(
                e,
                crate::word_as(own_perception as u32),
                crate::word_as(other_stealth as u32),
                crate::word_as(line_flag as u32),
                crate::word_as(seen_now),
                distance,
                crate::word_as(sneak_bonus as u32),
                0,
                crate::word_as(stealth_flag as u32),
                crate::word_as(armor_value),
                crate::word_as(byte_4938e0 as u32),
                crate::word_as(other_moving as u32),
                crate::word_as(other_running as u32),
                crate::word_as(this_flag_1ac as u32),
                crate::word_as(this_in_combat as u32),
                crate::word_as(word_472380),
                crate::word_as(height_class),
                crate::word_as(cell_flag_clear as u32),
                crate::word_as(group_member_other as u32),
                crate::word_as(package_int),
                crate::word_as(scratch + 0x0c),
                crate::word_as(scratch + 0x10),
                crate::word_as(scratch + 0x14),
                crate::word_as(this_word),
                crate::word_as(other_word),
                crate::word_as(armor_bonus as u32),
            );
            words
                own_perception as u32,
                other_stealth as u32,
                line_flag as u32,
                seen_now,
                distance,
                sneak_bonus as u32,
                0u32,
                stealth_flag as u32,
                armor_value,
                byte_4938e0 as u32,
                other_moving as u32,
                other_running as u32,
                this_flag_1ac as u32,
                this_in_combat as u32,
                word_472380,
                height_class,
                cell_flag_clear as u32,
                group_member_other as u32,
                package_int,
                scratch + 0x0c,
                scratch + 0x10,
                scratch + 0x14,
                this_word,
                other_word,
                armor_bonus as u32
        )
    };
    result = match forced {
        None => formula(e),
        Some(raw) => {
            let [low, high, ..] = raw.to_le_bytes();
            let value = i32::from(i16::from_le_bytes([low, high]));
            if raw & 0x1_0000 != 0 {
                formula(e).wrapping_add(value)
            } else {
                value
            }
        }
    };

    if use_line == 0 || report_always != 0 || this.addr() == player_addr {
        let mut level = 0u32;
        if result > 0 {
            level = 3;
        }
        if e.vcall(other.addr(), ACTOR_SLOT_100, &args![]).bool() {
            let seen_value = if seen_line.is_null() {
                e.mem.u8(seen.addr())
            } else {
                e.mem.u8(seen_line.addr())
            };
            let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
            let seen_byte = e.mem.u8(seen.addr());
            e.vcall(
                acquire,
                ACQUIRE_OBJECT_SLOT_F0,
                &args![
                    other,
                    level,
                    seen_byte as u32,
                    result,
                    0u32,
                    seen_value as u32,
                    report as u32
                ],
            );
            if result > 0 {
                let seen_value = if seen_line.is_null() {
                    e.mem.u8(seen.addr())
                } else {
                    e.mem.u8(seen_line.addr())
                };
                let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, other));
                let seen_byte = e.mem.u8(seen.addr());
                e.vcall(
                    acquire,
                    ACQUIRE_OBJECT_SLOT_F0,
                    &args![
                        this,
                        level,
                        seen_byte as u32,
                        result,
                        1u32,
                        seen_value as u32,
                        report as u32
                    ],
                );
            }
        }
    }
    result
}
/// Table of `u32` indexed by the weapon type (`0x0118a838`), read by
/// `fn_008a1760`.
const WEAPON_TYPE_TABLE: u32 = 0x0118_a838;
/// The setting object read through [`SETTING_GET_BOOL_POINTER`].
const SETTING_ESSENTIAL_PROTECTION: u32 = 0x011e_0888;
/// Face animation data slot `0xd8` (takes `1, 1`).
const FACE_ANIMATION_SLOT_D8: u32 = 0xd8;
/// Process slot `0x610` (a state number; 3 and 4 fade the actor in).
const PROCESS_SLOT_610: u32 = 0x610;
/// Actor slot `0x130` (returns the actor's name for debug output).
const ACTOR_SLOT_130: u32 = 0x130;
/// `005b5e40`: cdecl debug print: format, stage, name, form id.
const PRINT_ERROR_LINE: u32 = 0x005b_5e40;
/// `"Applying critical stage %i to actor '%s' (%08X) who is not dead"`.
const CRITICAL_STAGE_NOT_DEAD_FORMAT: u32 = 0x0108_4d30;
/// `bhkUtilFunctions::ReplaceConstraints` (Xbox PDB), cdecl: the body and a
/// constraint kind.
/// `bhkUtilFunctions::DampBodiesVelocity` (Xbox PDB), cdecl: the body and a
/// `float` damping.
/// `TESObjectREFR::RemoveFromAllWater` (Xbox PDB): takes a flag.
/// Actor slot `0x1c0`.
const ACTOR_SLOT_1C0: u32 = 0x1c0;

// Typed from 008a16b0
pub fn fn_008a16b0(e: &mut Engine, this: Ptr<Actor>) -> u32 {
    e.mem.u32(this.addr() + 0x128)
}

// Typed from 008a16d0
/// The process at +0x68 can be absent. Its slot 0x454 supplies the byte when present.
pub fn actor_is_weapon_drawn(e: &mut Engine, this: Ptr<Actor>) -> u8 {
    let process = e.get(this, Actor::pCurrentProcess).addr();
    if process == 0 {
        return 0;
    }
    e.vcall(process, PROCESS_SLOT_454, &args![]).u8()
}

// Typed from 008a1760
pub fn fn_008a1760(e: &mut Engine, this: Ptr<Actor>) -> u32 {
    if e.vcall(this.addr(), ACTOR_SLOT_22C, &args![0u32]).bool() {
        return 0;
    }
    if this.addr() == e.global::<u32>(PLAYER_CHARACTER) {
        return 0xc;
    }
    if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this)) != 0 {
        let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
        let level = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, acquire))
            .into_ret()
            .i32();
        if (0..=1).contains(&level) {
            let weapon = typed_call!(
                FAMILY,
                0x008a_1710,
                super::actor_update::current_weapon(e, word_as(this))
            )
            .into_ret()
            .u32();
            if weapon != 0 {
                let weapon_type = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0044_6390,
                    crate::cell_refs::methods::modelloader_get_current_weapon(
                        e,
                        crate::word_as(weapon)
                    )
                ))
                .u32();
                return e
                    .mem
                    .u32(WEAPON_TYPE_TABLE.wrapping_add(weapon_type.wrapping_mul(4)));
            }
            return 1;
        }
    }
    0
}

// Typed from 008a1800
pub fn actor_set_life_state(e: &mut Engine, this: Ptr<Actor>, state: u32) {
    let mut state = state;
    let flag = typed_call!(
        game_update::FAMILY,
        0x0040_8d60,
        game_update::readers::setting_byte(e, SETTING_ESSENTIAL_PROTECTION)
    )
    .into_ret()
    .u32();
    if e.mem.u8(flag) != 0
        && engine_core::typed_call!(
            FAMILY,
            0x0087_f3d0,
            super::actor_core_values::get_essential(e, crate::word_as(this))
        )
        && (state == 2 || state == 1)
    {
        state = 6;
    }
    if state == 6
        && !typed_call!(
            FAMILY,
            0x0088_45a0,
            super::actor_frame::can_knock_down(e, word_as(this))
        )
        .into_ret()
        .bool()
    {
        state = 0;
    }
    if e.get(this, Actor::eLifeState) == 0 && (state == 1 || state == 2 || state == 6) {
        typed_call!(
            FAMILY,
            0x008b_3ab0,
            actor_pathing::stop_moving(e, this.cast())
        );
    }
    if state == 2 {
        let face = typed_call!(
            FAMILY,
            0x008a_dcb0,
            actor_life_state::face_animation_data(e, this.cast())
        );
        if face != 0 {
            e.vcall(face, FACE_ANIMATION_SLOT_D8, &args![1u32, 1u32]);
        }
        let extra = engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(this)
            )
        );
        let changes = typed_call!(
            extra_data::FAMILY,
            0x0041_8520,
            extra_data::access::container_changes(e, extra)
        )
        .into_ret()
        .u32();
        if changes != 0 {
            typed_call!(
                dispatch::FAMILY,
                0x0045_34f0,
                dispatch::refs::nothing_2(e, word_as(changes), word_as(this))
            );
        }
        e.with_stack(12, |e, handle| {
            typed_call!(
                extra_data::FAMILY,
                0x0041_a250,
                extra_data::access::sound_handle_init(e, word_as(handle))
            );
            let extra = engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x005d_43c0,
                crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                    e,
                    crate::word_as(this)
                )
            );
            typed_call!(
                extra_data::FAMILY,
                0x0041_8940,
                extra_data::access::creature_awake_sound(e, word_as(extra), word_as(handle))
            );
            engine_core::typed_call!(
                crate::bs_audio::FAMILY,
                0x00ad_88f0,
                crate::bs_audio::handle::stop(e, crate::word_as(handle))
            );
            engine_core::typed_call!(
                crate::bs_audio::FAMILY,
                0x00ad_8d10,
                crate::bs_audio::handle::release(e, crate::word_as(handle))
            );
            let extra = engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x005d_43c0,
                crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                    e,
                    crate::word_as(this)
                )
            );
            typed_call!(
                extra_data::FAMILY,
                0x0041_a090,
                extra_data::access::set_creature_awake_sound(e, word_as(extra), word_as(handle))
            );
            let source = typed_call!(
                dispatch::FAMILY,
                0x0043_fcd0,
                dispatch::scene::reference_3d(e, word_as(this))
            )
            .into_ret()
            .u32();
            let audio = typed_call!(
                game_update::FAMILY,
                0x0045_3a70,
                game_update::readers::audio(e)
            )
            .into_ret()
            .u32();
            engine_core::typed_call!(
                crate::audio::FAMILY,
                0x00ad_8570,
                crate::audio::bsaudio::bs_audio_stop_moving_sounds(
                    e,
                    crate::word_as(audio),
                    crate::word_as(source),
                    0.0f32,
                    0u32
                )
            );
            typed_call!(
                dispatch::FAMILY,
                0x0048_3710,
                dispatch::refs::nothing_1(e, word_as(handle))
            );
        });
    }
    let process = e.get(this, Actor::pCurrentProcess).addr();
    if state != 0
        && process != 0
        && typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process)) == 0
        && (e.vcall(process, PROCESS_SLOT_610, &args![]).u32() == 3
            || e.vcall(process, PROCESS_SLOT_610, &args![]).u32() == 4)
    {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x008f_e8f0,
            crate::ai::process_actions::high_process_fade_in(
                e,
                crate::word_as(process),
                crate::word_as(this),
                0u8
            )
        );
    }
    if e.get(this, Actor::eLifeState) != state {
        let mark = life_state_mark(e, this);
        e.vcall(this.addr(), ACTOR_SLOT_48, &args![mark]);
    }
    let old = e.get(this, Actor::eLifeState);
    e.set(this, Actor::eLifeState, state);
    let new = e.get(this, Actor::eLifeState);
    if old != new && ((old == 2 && new != 1) || new == 2) {
        typed_call!(
            FAMILY,
            0x0088_7d00,
            actor_p2_frame::reset_loaded_animations(e, this.cast())
        );
    }
}

// Typed from 008a1a40
/// Stores the critical stage (`eCriticalStage`, Xbox PDB) and applies it.
pub fn fn_008a1a40(e: &mut Engine, this: Ptr<Actor>, stage: u32) {
    e.set(this, Actor::eCriticalStage, stage);
    typed_call!(FAMILY, 0x008a_1a70, actor_apply_critical_stage(e, this));
}

// Typed from 008a1a70
pub fn actor_apply_critical_stage(e: &mut Engine, this: Ptr<Actor>) {
    let body = e.vcall(this.addr(), ACTOR_SLOT_1D0, &args![]).u32();
    if body == 0 {
        return;
    }
    if typed_call!(
        FAMILY,
        0x008c_7aa0,
        super::actor_update::thread_is_special(e)
    )
    .into_ret()
    .bool()
    {
        let queue = typed_call!(FAMILY, 0x0045_37b0, super::actor_update::current_object(e))
            .into_ret()
            .u32();
        engine_core::typed_call!(
            crate::task_queue::FAMILY,
            0x0087_b810,
            crate::task_queue::interface::task_queue_interface_queue_actor_apply_critical_stage(
                e,
                crate::word_as(queue),
                crate::word_as(this)
            )
        );
        return;
    }
    let stage = e.get(this, Actor::eCriticalStage);
    if !e.vcall(this.addr(), ACTOR_SLOT_22C, &args![0u32]).bool() && stage != 0 {
        let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
        let name = e.vcall(this.addr(), ACTOR_SLOT_130, &args![]).u32();
        e.call(
            PRINT_ERROR_LINE,
            &args![CRITICAL_STAGE_NOT_DEAD_FORMAT, stage, name, form_id],
        );
    }
    match e.get(this, Actor::eCriticalStage) {
        1 => {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c8_0ce0,
                crate::havok::world_queries::bhk_util_functions_replace_constraints(
                    e,
                    crate::word_as(body),
                    crate::word_as(8u32)
                )
            );
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c8_03a0,
                crate::havok::world_queries::bhk_util_functions_damp_bodies_velocity(
                    e,
                    crate::word_as(body),
                    crate::word_as(0.0f32)
                )
            );
        }
        2 | 4 => {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_b520,
                crate::cell_refs::scene_effects::tes_object_refr_remove_from_all_water(
                    e,
                    crate::word_as(this),
                    crate::word_as(0u32)
                )
            );
            typed_call!(
                scene::FAMILY,
                0x0045_0f90,
                scene::trees::set_app_culled(e, word_as(body), word_as(1u32))
            );
            e.vcall(this.addr(), ACTOR_SLOT_1C0, &args![]);
            count_player_disintegration(e, this);
        }
        _ => {}
    }
}

/// The statistic step of [`actor_apply_critical_stage`] (`0x8A1B78`): when the actor is not the
/// player (slot `0x360`) and its killer (`pMyKiller`) is, the statistic `0x1d` goes up by one.
fn count_player_disintegration(e: &mut Engine, this: Ptr<Actor>) {
    if !e.vcall(this.addr(), ACTOR_SLOT_360, &args![]).bool() {
        let killer = e.get(this, Actor::pMyKiller).addr();
        if killer != 0 && e.vcall(killer, ACTOR_SLOT_360, &args![]).bool() {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004d_5c60,
                crate::forms::operations::misc_stat_manager_increment(e, crate::word_as(0x1du32))
            );
        }
    }
}
/// `TESTopicInfo::AddTopicList` (Xbox PDB).
/// `TESTopicInfo::RunResult` (Xbox PDB): thiscall on the info, taking a flag
/// and the speaker.
const TOPIC_INFO_RUN_RESULT: u32 = 0x0061_f170;
/// `DialogueItem::GetCurrentResponse` (Xbox PDB).
const DIALOGUE_ITEM_GET_CURRENT_RESPONSE: u32 = 0x0083_c820;
/// The completion callback the manager is given (`00935cc0`).
const SAY_TO_COMPLETION_CALLBACK: u32 = 0x0093_5cc0;
/// `00406d30`: cdecl string copy (destination, size, source).
/// `BSSoundHandle::SetStaticAttenuation` (Xbox PDB): takes an integer.
/// `BSSoundHandle::SetCompletionCallback` (Xbox PDB): the callback and a
/// word.
/// `MobileObject::SayToCallBack` (Xbox PDB), cdecl: a form id and a flag.
const SAY_TO_CALLBACK: u32 = 0x0093_6a20;
/// `BSSoundHandle::GetDuration` (Xbox PDB).
/// Setting whose byte forces the subtitles on (`0x011d8928`).
const SETTING_SHOW_SUBTITLES: u32 = 0x011d_8928;
/// Setting whose `float` scales the static attenuation (`0x011e060c`).
const SETTING_STATIC_ATTENUATION: u32 = 0x011e_060c;
/// Process slot `0x490` (takes a flag and a sound handle by value).
const PROCESS_SLOT_490: u32 = 0x490;

/// A copy of the sound handle at `handle` made by the assignment function
/// (`00418900`) into a fresh 12-byte block, as the code builds the by-value
/// argument on its stack; returns the three words.
fn sound_handle_words(e: &mut Engine, handle: u32) -> [u32; 3] {
    e.with_stack(12, |e, copy| {
        typed_call!(
            extra_data::FAMILY,
            0x0041_8900,
            extra_data::access::sound_handle_copy(e, word_as(copy), word_as(handle))
        );
        [
            e.mem.u32(copy.addr()),
            e.mem.u32(copy.addr() + 4),
            e.mem.u32(copy.addr() + 8),
        ]
    })
}

// Typed from 008a1bd0
#[allow(clippy::too_many_arguments)]
pub fn fn_008a1bd0(
    e: &mut Engine,
    this: Ptr<Actor>,
    result: Ptr,
    topic: Ptr,
    speaker_arg: u32,
    static_sound: u8,
    no_subtitle: u8,
    _unused_6: u32,
    notify_when_done: u8,
) -> u32 {
    e.with_stack(12, |e, sound| {
        let sound = sound.addr();
        typed_call!(
            extra_data::FAMILY,
            0x0041_a250,
            extra_data::access::sound_handle_init(e, sound)
        );
        let item = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x0061_b320, crate::forms::record_values::tes_topic_create_dialogue_item(e, crate::word_as(topic), crate::word_as(this), crate::word_as(speaker_arg), crate::word_as(0u32), crate::word_as(0u32), crate::word_as(0u32)); words topic, this, speaker_arg, 0u32, 0u32, 0u32)).u32();
        typed_call!(
            FAMILY,
            0x0093_4250,
            mobile_object_dialogue::stop_current_dialogue(e, this.cast())
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_ad20,
            crate::cell_refs::components::tesobjectrefr_set_say_to_topic(
                e,
                crate::word_as(this),
                crate::word_as(topic)
            )
        );
        if item != 0 {
            say_item(
                e,
                this,
                item,
                sound,
                speaker_arg,
                static_sound,
                no_subtitle,
                notify_when_done,
            );
            engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x005c_90d0,
                crate::scripts::dialogue::dialogue_item_scalar_deleting_destructor(
                    e,
                    crate::word_as(item),
                    1u32
                )
            );
        }
        typed_call!(
            extra_data::FAMILY,
            0x0041_8900,
            extra_data::access::sound_handle_copy(e, word_as(result), word_as(sound))
        );
        typed_call!(
            dispatch::FAMILY,
            0x0048_3710,
            dispatch::refs::nothing_1(e, sound)
        );
        result.addr()
    })
}

/// The part of [`fn_008a1bd0`] that runs when the dialogue item exists.
#[allow(clippy::too_many_arguments)]
fn say_item(
    e: &mut Engine,
    this: Ptr<Actor>,
    item: u32,
    sound: u32,
    speaker_arg: u32,
    static_sound: u8,
    no_subtitle: u8,
    notify_when_done: u8,
) {
    let info = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, item));
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ace0,
        crate::cell_refs::components::tesobjectrefr_set_say_to_topic_info(
            e,
            crate::word_as(this),
            crate::word_as(info)
        )
    );
    if info != 0 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0061_f150,
            crate::forms::lifecycle::tes_topic_info_add_topic_list(e, crate::word_as(info))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0061_f170,
            crate::forms::topic_info::run_result(
                e,
                crate::word_as(info),
                crate::word_as(0u32),
                crate::word_as(this)
            )
        );
    }
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0083_c7b0,
        crate::interface::dialogue_item::dialogue_item_first_response(e, crate::word_as(item))
    );
    let response = e
        .call(DIALOGUE_ITEM_GET_CURRENT_RESPONSE, &args![item])
        .u32();
    if response == 0 {
        return;
    }
    let mut speaking = true;
    let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, response));
    if form != 0 && e.mem.u8(this.addr() + 0x7f) != 0 {
        let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, response));
        let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
        e.with_stack(12, |e, filled| {
            typed_call!(
                FAMILY,
                0x0093_3150,
                mobile_object::play_sound_id(
                    e,
                    this.cast(),
                    word_as(filled),
                    word_as(form_id),
                    0u8,
                    0x4000_0102u32,
                    1u32
                )
            );
            let audio = engine_core::typed_call!(
                crate::audio::FAMILY,
                0x00ad_9060,
                crate::audio::bsaudiomanager::bs_audio_manager_q_instance(e)
            )
            .addr();
            let this_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
            let first = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, filled));
            engine_core::typed_call!(
                crate::audio::FAMILY,
                0x00ad_bfd0,
                crate::audio::bsaudiomanager::bs_audio_manager_set_completion_callback(
                    e,
                    crate::word_as(audio),
                    crate::word_as(first),
                    crate::word_as(SAY_TO_COMPLETION_CALLBACK),
                    crate::word_as(this_id)
                )
            );
            e.mem.set_u8(this.addr() + 0x7f, 0);
            speaking = false;
            typed_call!(
                dispatch::FAMILY,
                0x0048_3710,
                dispatch::refs::nothing_1(e, word_as(filled))
            );
        });
    }
    if speaking && e.mem.u8(this.addr() + 0x7f) != 0 {
        let holder = typed_call!(
            dispatch::FAMILY,
            0x0046_0140,
            dispatch::refs::at_10(e, word_as(response))
        )
        .into_ret()
        .u32();
        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder)) == 0 {
            if info != 0 && notify_when_done != 0 {
                let this_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
                typed_call!(
                    FAMILY,
                    0x0093_6a20,
                    mobile_object_dialogue::say_to_call_back(e, word_as(this_id), 1u8)
                );
            }
        } else {
            let holder = typed_call!(
                dispatch::FAMILY,
                0x0046_0140,
                dispatch::refs::at_10(e, word_as(response))
            )
            .into_ret()
            .u32();
            let file_name = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
            e.with_stack(0x200 + 12, |e, block| {
                let buffer = block.addr() + 12;
                let found_handle = block.addr();
                engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x0040_6d30,
                    crate::crt::game_wrappers::strcpy_s(
                        e,
                        crate::word_as(buffer),
                        0x200u32,
                        crate::word_as(file_name)
                    )
                );
                let audio = typed_call!(
                    game_update::FAMILY,
                    0x0045_3a70,
                    game_update::readers::audio(e)
                )
                .into_ret()
                .u32();
                let flags = if static_sound != 0 { 0x105u32 } else { 0x106 };
                let found = engine_core::typed_call!(
                    crate::audio::FAMILY,
                    0x00ad_7480,
                    crate::audio::bsaudio::bs_audio_get_sound_handle_by_filename(
                        e,
                        crate::word_as(audio),
                        crate::word_as(found_handle),
                        crate::word_as(buffer),
                        crate::word_as(flags),
                        0u32
                    )
                )
                .addr();
                typed_call!(
                    extra_data::FAMILY,
                    0x0041_8900,
                    extra_data::access::sound_handle_copy(e, sound, found)
                );
                typed_call!(
                    dispatch::FAMILY,
                    0x0048_3710,
                    dispatch::refs::nothing_1(e, found_handle)
                );
            });
            if static_sound == 0 {
                let position = e.vcall(this.addr(), ACTOR_SLOT_POSITION, &args![]).u32();
                let x = e.mem.u32(position);
                let y = e.mem.u32(position + 4);
                let z = e.mem.u32(position + 8);
                e.call(SOUND_HANDLE_SET_POSITION_XYZ, &args![sound, x, y, z]);
                let node = e.vcall(this.addr(), ACTOR_SLOT_1D0, &args![]).u32();
                engine_core::typed_call!(
                    crate::bs_audio::FAMILY,
                    0x00ad_8f20,
                    crate::bs_audio::handle::set_object_to_follow(
                        e,
                        crate::word_as(sound),
                        crate::word_as(node)
                    )
                );
            } else {
                let scale_ptr = typed_call!(
                    game_update::FAMILY,
                    0x0040_3e20,
                    game_update::readers::setting_float(e, SETTING_STATIC_ATTENUATION)
                )
                .into_ret()
                .u32();
                let hundred: f64 = e.global(HUNDRED);
                let value = x87_mul(e.mem.f32(scale_ptr) as f64, hundred);
                let attenuation =
                    typed_call!(crt::FAMILY, 0x00ec_62c0, crt::math::ftol2_sse(e, value))
                        .into_ret()
                        .u32();
                engine_core::typed_call!(
                    crate::bs_audio::FAMILY,
                    0x00ad_89b0,
                    crate::bs_audio::handle::set_static_attenuation(
                        e,
                        crate::word_as(sound),
                        crate::word_as(attenuation)
                    )
                );
            }
            engine_core::typed_call!(
                crate::bs_audio::FAMILY,
                0x00ad_8830,
                crate::bs_audio::handle::play(e, crate::word_as(sound), crate::word_as(0u32))
            );
            if notify_when_done != 0 {
                let this_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
                engine_core::typed_call!(
                    crate::bs_audio::FAMILY,
                    0x00ad_8e60,
                    crate::bs_audio::handle::set_completion_callback(
                        e,
                        crate::word_as(sound),
                        crate::word_as(SAY_TO_CALLBACK),
                        crate::word_as(this_id)
                    )
                );
            }
            e.mem.set_u8(this.addr() + 0x80, 0);
            let words = sound_handle_words(e, sound);
            let process = e.get(this, Actor::pCurrentProcess).addr();
            e.vcall(
                process,
                PROCESS_SLOT_490,
                &args![0u32, words[0], words[1], words[2]],
            );
            // The duration is converted to a `float` local the code never
            // reads again.
            engine_core::typed_call!(
                crate::bs_audio::FAMILY,
                0x00ad_8b30,
                crate::bs_audio::handle::get_duration(e, crate::word_as(sound))
            );
        }
    }
    let always = typed_call!(
        game_update::FAMILY,
        0x0040_8d60,
        game_update::readers::setting_byte(e, SETTING_SHOW_SUBTITLES)
    )
    .into_ret()
    .u32();
    if (e.mem.u8(always) != 0
        || typed_call!(
            FAMILY,
            0x008c_1bc0,
            actor_p7::always_show_subtitles(e, this.cast())
        ))
        && no_subtitle == 0
    {
        let position = e.vcall(this.addr(), ACTOR_SLOT_POSITION, &args![]).u32();
        let at = [
            e.mem.u32(position),
            e.mem.u32(position + 4),
            e.mem.u32(position + 8),
        ];
        let words = sound_handle_words(e, sound);
        let text_holder = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, response));
        let text = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, text_holder));
        typed_call!(
            interface::FAMILY,
            0x0070_5210,
            interface::interface_cpp::interface_show_subtitle(
                e,
                word_as(text),
                word_as(words[0]),
                word_as(words[1]),
                word_as(words[2]),
                word_as(at[0]),
                word_as(at[1]),
                word_as(at[2]),
                word_as(speaker_arg),
                word_as(1u32)
            )
        );
    }
}
/// Actor slot `0x1e8`: returns the node the head node is searched under.
const ACTOR_SLOT_1E8_NODE: u32 = 0x1e8;
/// `1000.0` (`double`).
const THOUSAND_DOUBLE: u32 = 0x0101_7b70;
/// `0.5` (`double`).
const HALF_DOUBLE: u32 = 0x0101_1588;
/// Settings object whose `float` is subtracted from 1000 in the head track
/// score (`0x011cd114`).
const SETTING_11CD114: u32 = 0x011c_d114;
/// Settings object whose `float` is compared with the distance to the
/// target (`0x011cd750`).
const SETTING_11CD750: u32 = 0x011c_d750;
/// Process slot `0x68c` (an actor the process remembers).
const PROCESS_SLOT_68C: u32 = 0x68c;
/// `pi` (`double`).
const PI_DOUBLE: u32 = 0x0101_ff40;
/// `2 * pi` (`double`).
const TWO_PI_DOUBLE: u32 = 0x0101_ff48;
/// `-pi` (`double`).
const MINUS_PI_DOUBLE: u32 = 0x0101_ff58;
/// `pi` (`float`), the turn limit towards the actor the process targets.
const PI_FLOAT: u32 = 0x0102_b3c8;
/// `2 * pi / 3` (`float`), the turn limit towards other actors.
const TURN_LIMIT_FLOAT: u32 = 0x0108_4d88;
/// Settings object whose `float` `fn_008a2d20` returns (`0x011d5788`).
const SETTING_11D5788: u32 = 0x011d_5788;
/// Process slot `0x278`: the entry of the object the process is working on.
const PROCESS_SLOT_278: u32 = 0x278;
/// `InventoryChanges::GetObjectbyPackObjType` (Xbox PDB): thiscall on the
/// changes, takes the object type result and a pointer to a word.
const INVENTORY_CHANGES_GET_OBJECT_BY_PACK_OBJ_TYPE: u32 = 0x004c_6a10;
/// Reference slot `0xe4` (a test on the target object).
const REFERENCE_SLOT_E4: u32 = 0xe4;
/// The pointer `fn_008a2ed0` tests (`0x011de45c`).
const SINGLETON_11DE45C: u32 = 0x011d_e45c;
/// Acquire object slot `0x678`: the actor it targets.
const ACQUIRE_OBJECT_SLOT_678: u32 = 0x678;
/// Settings object whose `float` is the head tracking distance
/// (`0x011cd938`).
const SETTING_11CD938: u32 = 0x011c_d938;
/// The controller type descriptor `fn_008a2fa0` asks for (`0x011f36ac`).
const CONTROLLER_TYPE_11F36AC: u32 = 0x011f_36ac;
/// Slot `0x8c` of that object (takes the value of `fn_008a30f0`).
const CONTROLLER_OWNER_SLOT_8C: u32 = 0x8c;
/// `bhkRagdollController::GetEyeOffset` (Xbox PDB): thiscall on the
/// controller, fills the 12-byte vector at the pointer; returns a byte.
/// Global words the eye position starts from (`0x011f426c`, three
/// `float`s).
const EYE_POSITION_DEFAULT: u32 = 0x011f_426c;
/// `0.9` (`double`), the share of the height the eye sits at.
const EYE_HEIGHT_SHARE: u32 = 0x0106_b9e8;
/// Value `fn_008a30f0` returns (`0x011c61ac`).
const GLOBAL_11C61AC: u32 = 0x011c_61ac;
/// Settings object whose `float` is the head tracking range (`0x011cd2f4`).
const SETTING_11CD2F4: u32 = 0x011c_d2f4;
/// Process slot `0x264` (returns a `float`).
const PROCESS_SLOT_264: u32 = 0x264;
/// Process slot `0x268` (takes a `float`).
const PROCESS_SLOT_268: u32 = 0x268;
/// Process slot `0x2d8` (a test).
const PROCESS_SLOT_2D8: u32 = 0x2d8;
/// Process slot `0x30c` (a test).
const PROCESS_SLOT_30C_TEST: u32 = 0x30c;
/// Process slot `0x668` (a test).
const PROCESS_SLOT_668: u32 = 0x668;
/// Process slot `0x624` (takes the new target).
const PROCESS_SLOT_624: u32 = 0x624;
/// Counter of head tracking updates (`0x011df674`).
const HEAD_TRACK_UPDATE_COUNTER: u32 = 0x011d_f674;
/// Settings object whose integer is the updates per frame limit
/// (`0x011df848`).
const SETTING_INT_11DF848: u32 = 0x011d_f848;
/// Settings objects for the random target timer (`0x011df828` upper,
/// `0x011df810` lower).
const SETTING_11DF828: u32 = 0x011d_f828;
/// See [`SETTING_11DF828`].
const SETTING_11DF810: u32 = 0x011d_f810;
/// Settings object whose `float` the process timer is set to after a new
/// target (`0x011cdbb8`).
const SETTING_11CDBB8: u32 = 0x011c_dbb8;
/// Settings objects for the random head track timer (`0x011df78c` upper,
/// `0x011df700` lower).
const SETTING_11DF78C: u32 = 0x011d_f78c;
/// See [`SETTING_11DF78C`].
const SETTING_11DF700: u32 = 0x011d_f700;
/// `0.8` (`double`).
const HEAD_TURN_SHARE: u32 = 0x0102_17d8;
/// Settings object whose integer is the head turn limit in degrees
/// (`0x011cd480`).
const SETTING_INT_11CD480: u32 = 0x011c_d480;
/// Settings object whose integer is the head turn limit in degrees while the
/// animation flags `0x30` are set (`0x011cda1c`).
const SETTING_INT_11CDA1C: u32 = 0x011c_da1c;
/// `004b15e0`, cdecl: the heading, the angle and a pointer to a `float`;
/// returns a `float` angle difference.
const ANGLE_DIFFERENCE: u32 = 0x004b_15e0;
/// Settings object whose byte forces the head tracking on (`0x011df6d0`).
const SETTING_BOOL_11DF6D0: u32 = 0x011d_f6d0;
/// The controller type descriptor the head tracking asks for (`0x011f3e6c`).
const CONTROLLER_TYPE_11F3E6C: u32 = 0x011f_3e6c;
/// Controller slot `0xc4` (takes `0`).
const CONTROLLER_SLOT_C4: u32 = 0xc4;
/// The descriptor passed to [`CONTROLLER_MATCH_45BAD0`] (`0x011f3e58`).
const CONTROLLER_DESCRIPTOR_11F3E58: u32 = 0x011f_3e58;
/// Actor slot `0x194` (the eye position; see [`fn_008a2fa0`]).
const ACTOR_SLOT_194: u32 = 0x194;
/// Actor slot `0xfc` (a test on the tracked actor).
const ACTOR_SLOT_FC: u32 = 0xfc;
/// Form type byte the head tracking leaves alone (`0x1c`; its name is not
/// confirmed).
const FORM_TYPE_NUMBER_1C: u32 = 0x1c;
/// `00717e50`: the process lists' process array getter (no stack
/// arguments).
const PROCESS_LISTS_GET_ARRAY: u32 = 0x0071_7e50;
/// Face animation data slot `0xb4`.
const FACE_ANIMATION_SLOT_B4: u32 = 0xb4;
/// Face animation data slot `0x114` (takes a number and a `float`).
const FACE_ANIMATION_SLOT_114: u32 = 0x114;
/// Face animation data slot `0x11c` (takes a value).
const FACE_ANIMATION_SLOT_11C: u32 = 0x11c;
/// Process slot `0x48c` (fills a sound handle).
const PROCESS_SLOT_48C: u32 = 0x48c;
/// Process slot `0x2e8` (a test).
const PROCESS_SLOT_2E8: u32 = 0x2e8;
/// `BSSoundHandle::IsValid` (Xbox PDB).
/// `1.0` as a `float` word.
const FLOAT_ONE_BITS: u32 = 0x3f80_0000;
/// Distance setting for the player's head tracking (`0x01013d84`, `float`).
const PLAYER_TRACK_DISTANCE: u32 = 0x0101_3d84;
/// Distance for other actors' head tracking (`0x01016410`, `float`).
const OTHER_TRACK_DISTANCE: u32 = 0x0101_6410;
/// Process slot `0x674` (takes a number).
const PROCESS_SLOT_674: u32 = 0x674;
/// A form pointer the packages compare locations with (`0x011ca248`).
const FORM_POINTER_11CA248: u32 = 0x011c_a248;
/// `009f4300`: thiscall on that object, takes the actor and a flag.
const OBJECT_TEST_9F4300: u32 = 0x009f_4300;
/// Actor slot `0x21c` (a test).
const ACTOR_SLOT_21C_TEST: u32 = 0x21c;
/// Actor slot `0x1e4` (the animation).
const ACTOR_SLOT_1E4: u32 = 0x1e4;

/// Whether the head tracking controller of the actor's 3D object blocks the
/// tracking: the actor's node (slot `0x1e8`, or for slot `0x21c` actors the
/// node found by `004ade00`) has a controller of the type `0x011f3e6c` whose
/// value matches `0x011f3e58` and whose time is at least `90.0`.
fn head_tracking_controller_blocks(e: &mut Engine, this: Ptr<Actor>) -> bool {
    let mut node = 0u32;
    if e.vcall(this.addr(), ACTOR_SLOT_1E8_NODE, &args![]).u32() != 0 {
        let owner = e.vcall(this.addr(), ACTOR_SLOT_1E8_NODE, &args![]).u32();
        node = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_b230,
            crate::cell_refs::reference_lifecycle::bipedanim_address_of_bones_offset(
                e,
                crate::word_as(owner),
                crate::word_as(0u32)
            )
        )
        .addr();
    } else if e.vcall(this.addr(), ACTOR_SLOT_21C_TEST, &args![]).bool() {
        let key = typed_call!(FAMILY, 0x008a_30f0, fn_008a30f0(e))
            .into_ret()
            .u32();
        let body = e.vcall(this.addr(), ACTOR_SLOT_1D0, &args![]).u32();
        node = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x004a_de00,
            crate::dispatch::forward::ni_fixed_string_forward_get_object_by_name(
                e,
                crate::word_as(body),
                crate::word_as(key)
            )
        )
        .addr();
    }
    if node == 0 {
        return false;
    }
    let controller = typed_call!(
        scene::FAMILY,
        0x00a5_c570,
        scene::passes::get_controller(e, word_as(node), word_as(CONTROLLER_TYPE_11F3E6C))
    )
    .into_ret()
    .u32();
    if controller == 0 {
        return false;
    }
    let value = e.vcall(controller, CONTROLLER_SLOT_C4, &args![0u32]).u32();
    if !typed_call!(
        multibound::FAMILY,
        0x0045_bad0,
        multibound::getters::is_exactly(e, word_as(CONTROLLER_DESCRIPTOR_11F3E58), word_as(value))
    )
    .into_ret()
    .bool()
    {
        return false;
    }
    let time = f64::from(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_8100,
        crate::forms::fields::read_f32_at_30(e, crate::word_as(value))
    ));
    time >= e.global::<f64>(NINETY)
}

// Typed from 008a2d20
/// The `float` of the setting at `0x011d5788`.
pub fn fn_008a2d20(e: &mut Engine) -> f32 {
    float_setting(e, SETTING_11D5788)
}

// Typed from 008a2d40
pub fn fn_008a2d40(e: &mut Engine, this: Ptr<Actor>) -> u32 {
    let mut item_form = 0u32;
    let mut target_object = 0u32;
    let process = e.get(this, Actor::pCurrentProcess).addr();
    if process != 0 && e.vcall(process, PROCESS_SLOT_22C, &args![]).u32() != 0 {
        let package = e.vcall(process, PROCESS_SLOT_22C, &args![]).u32();
        let target = typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, package));
        if target != 0 {
            match typed_call!(
                forms::FAMILY,
                0x0051_9b00,
                forms::package_target::targ_type(e, target)
            )
            .into_ret()
            .u32()
            {
                0 | 3 => {
                    let entry = e.vcall(process, PROCESS_SLOT_278, &args![]).u32();
                    item_form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
                }
                1 => {
                    if typed_call!(
                        forms::FAMILY,
                        0x0068_0050,
                        forms::package_target::targ_object(e, target)
                    )
                    .into_ret()
                    .u32()
                        != 0
                    {
                        let object = typed_call!(
                            forms::FAMILY,
                            0x0068_0050,
                            forms::package_target::targ_object(e, target)
                        )
                        .into_ret()
                        .u32();
                        if e.vcall(object, REFERENCE_SLOT_E4, &args![]).bool() {
                            target_object = typed_call!(
                                forms::FAMILY,
                                0x0068_0050,
                                forms::package_target::targ_object(e, target)
                            )
                            .into_ret()
                            .u32();
                        }
                    }
                }
                2 => {
                    let extra = engine_core::typed_call!(
                        crate::scripts::FAMILY,
                        0x005d_43c0,
                        crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                            e,
                            crate::word_as(this)
                        )
                    );
                    if typed_call!(
                        extra_data::FAMILY,
                        0x0041_8520,
                        extra_data::access::container_changes(e, extra)
                    )
                    .into_ret()
                    .u32()
                        != 0
                    {
                        e.with_stack(4, |e, word| {
                            let object_type = typed_call!(
                                forms::FAMILY,
                                0x0068_0080,
                                forms::package_target::targ_object_type(e, target)
                            )
                            .into_ret()
                            .u32();
                            let extra = engine_core::typed_call!(
                                crate::scripts::FAMILY,
                                0x005d_43c0,
                                crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                                    e,
                                    crate::word_as(this)
                                )
                            );
                            let changes = typed_call!(
                                extra_data::FAMILY,
                                0x0041_8520,
                                extra_data::access::container_changes(e, extra)
                            )
                            .into_ret()
                            .u32();
                            target_object = e
                                .call(
                                    INVENTORY_CHANGES_GET_OBJECT_BY_PACK_OBJ_TYPE,
                                    &args![changes, object_type, word],
                                )
                                .u32();
                        });
                    }
                }
                _ => {}
            }
        }
    }
    if item_form != 0 {
        let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, item_form));
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, item_form));
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_6260,
            crate::cell_refs::components::tes_object_refr_get_inventory_item(
                e,
                crate::word_as(this),
                crate::word_as(base),
                crate::word_as(form_id)
            )
        )
    } else if target_object != 0 {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_6260,
            crate::cell_refs::components::tes_object_refr_get_inventory_item(
                e,
                crate::word_as(this),
                crate::word_as(target_object),
                0u32
            )
        )
    } else {
        0
    }
}

// Typed from 008a2ed0
pub fn fn_008a2ed0(e: &mut Engine, this: Ptr<Actor>) -> u32 {
    let singleton = e.global::<u32>(SINGLETON_11DE45C);
    if typed_call!(
        draw::FAMILY,
        0x0047_c850,
        draw::shapes::answers_false(e, singleton)
    )
    .into_ret()
    .bool()
    {
        return 0;
    }
    if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this)) != 0 {
        let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
        let targeted = e.vcall(acquire, ACQUIRE_OBJECT_SLOT_678, &args![]).u32();
        if targeted != 0 {
            return targeted;
        }
        if typed_call!(
            ai_queries::FAMILY,
            0x0093_44a0,
            ai_queries::queries::current_package(e, word_as(this))
        )
        .into_ret()
        .u32()
            != 0
            && this.addr() != e.global::<u32>(PLAYER_CHARACTER)
        {
            let package_target = typed_call!(
                FAMILY,
                0x0088_1650,
                actor_core_packages::current_package_target(e, this.cast())
            );
            if package_target != 0 {
                // The distance is compared with the setting, but the
                // result of the comparison is not used.
                let _distance = f64::from(engine_core::typed_call!(
                    crate::refr_3d::FAMILY,
                    0x0057_23b0,
                    crate::refr_3d::queries::tes_object_refr_get_distance_from_reference(
                        e,
                        crate::word_as(package_target),
                        crate::word_as(this),
                        0u8,
                        0u8
                    )
                ));
                let _limit = float_setting(e, SETTING_11CD938);
            }
        }
    }
    0
}

// Typed from 008a2fa0
pub fn fn_008a2fa0(e: &mut Engine, this: Ptr<Actor>, out: Ptr) -> u32 {
    e.with_stack(0x20, |e, block| {
        let position = block.addr();
        let eye_offset = block.addr() + 0x10;
        for i in 0..3 {
            let word = e.mem.u32(EYE_POSITION_DEFAULT + 4 * i);
            e.mem.set_u32(position + 4 * i, word);
        }
        let owner = e.vcall(this.addr(), ACTOR_SLOT_1E8_NODE, &args![]).u32();
        let mut head = 0u32;
        if owner != 0 {
            head = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_b230,
                crate::cell_refs::reference_lifecycle::bipedanim_address_of_bones_offset(
                    e,
                    crate::word_as(owner),
                    crate::word_as(0u32)
                )
            )
            .addr();
        }
        if head == 0 {
            let node = e.vcall(this.addr(), ACTOR_SLOT_1D0, &args![]).u32();
            if node != 0 {
                let controller = typed_call!(
                    scene::FAMILY,
                    0x00a5_c570,
                    scene::passes::get_controller(
                        e,
                        word_as(node),
                        word_as(CONTROLLER_TYPE_11F36AC)
                    )
                )
                .into_ret()
                .u32();
                if controller != 0 {
                    let finder = engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0053_7bd0,
                        crate::cell_refs::tesland::fn_00537bd0(e, crate::word_as(controller))
                    );
                    if finder != 0 {
                        let key = typed_call!(FAMILY, 0x008a_30f0, fn_008a30f0(e))
                            .into_ret()
                            .u32();
                        head = e.vcall(finder, CONTROLLER_OWNER_SLOT_8C, &args![key]).u32();
                    }
                }
            }
        }
        if head != 0 {
            let translation = typed_call!(
                draw::FAMILY,
                0x0045_bb80,
                draw::packet::world_translate(e, head)
            )
            .into_ret()
            .u32();
            typed_call!(
                pathing::FAMILY,
                0x0063_c8a0,
                pathing::point::add_to(e, word_as(position), word_as(translation))
            );
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, eye_offset));
            let ragdoll = e.get(this, Actor::pRagdollController).addr();
            if ragdoll != 0
                && engine_core::typed_call!(crate::havok::FAMILY, 0x00c7_57b0, crate::havok::ragdoll_controller_ops::bhkragdollcontroller_sdk::bhk_ragdoll_controller_get_eye_offset(e,crate::word_as(ragdoll),crate::word_as(eye_offset)))
            {
                let z = e.mem.u32(eye_offset + 8);
                e.mem.set_u32(position + 8, z);
            }
        } else {
            let height = typed_call!(
                FAMILY,
                0x0088_53a0,
                super::actor_update::height(e, word_as(this))
            )
            .into_ret()
            .f64();
            let share: f64 = e.global(EYE_HEIGHT_SHARE);
            let z = e.mem.f32(position + 8) as f64;
            e.mem.set_f32(position + 8, to_float(height * share + z));
            let actor_position = e.vcall(this.addr(), ACTOR_SLOT_POSITION, &args![]).u32();
            typed_call!(
                pathing::FAMILY,
                0x0063_c8a0,
                pathing::point::add_to(e, word_as(position), word_as(actor_position))
            );
        }
        for i in 0..3 {
            let word = e.mem.u32(position + 4 * i);
            e.mem.set_u32(out.addr() + 4 * i, word);
        }
        out.addr()
    })
}

// Typed from 008a30f0
/// The word at `0x011c61ac`.
pub fn fn_008a30f0(e: &mut Engine) -> u32 {
    e.global(GLOBAL_11C61AC)
}

// Typed from 008a3100
pub fn fn_008a3100(e: &mut Engine, this: Ptr<Actor>, dt: f32) {
    let player_addr = e.global::<u32>(PLAYER_CHARACTER);
    let process = e.get(this, Actor::pCurrentProcess).addr();
    if this.addr() == player_addr || process == 0 {
        return;
    }
    let ragdoll = e.get(this, Actor::pRagdollController);
    let package = e.vcall(process, PROCESS_SLOT_27C, &args![]).u32();
    if package != 0
        && typed_call!(
            forms::FAMILY,
            0x0067_a690,
            forms::package_flags::pack_flag_100000(e, package)
        )
        .into_ret()
        .bool()
    {
        if !ragdoll.is_null()
            && (typed_call!(
                FAMILY,
                0x0088_8a50,
                actor_p2_frame::ragdoll_byte_b3(e, word_as(ragdoll))
            ) != 0)
            && typed_call!(FAMILY, 0x008a_3bd0, fn_008a3bd0(e, ragdoll))
                .into_ret()
                .u8()
                == 0
        {
            typed_call!(FAMILY, 0x008a_3bf0, fn_008a3bf0(e, ragdoll, 1));
        }
        return;
    }
    let zero: f64 = e.global(ZERO_DOUBLE);
    let controller = typed_call!(
        FAMILY,
        0x0093_06d0,
        super::mobile_object::char_controller(e, word_as(this))
    )
    .into_ret()
    .u32();
    if controller != 0 {
        let value = typed_call!(FAMILY, 0x008a_3b50, fn_008a3b50(e, Ptr::new(controller)))
            .into_ret()
            .f32() as f64;
        if value < zero {
            return;
        }
        let value = typed_call!(FAMILY, 0x008a_3b50, fn_008a3b50(e, Ptr::new(controller)))
            .into_ret()
            .f32() as f64;
        if (float_setting(e, SETTING_11CD2F4) as f64) < value {
            return;
        }
    }
    let update_timer = e.mem.f32(this.addr() + 0x74);
    e.mem.set_f32(
        this.addr() + 0x74,
        to_float(update_timer as f64 - dt as f64),
    );
    let process_timer = e.vcall(process, PROCESS_SLOT_264, &args![]).f64();
    let reduced = to_float(process_timer - dt as f64);
    e.vcall(process, PROCESS_SLOT_268, &args![reduced]);
    let process_target = e.vcall(process, ACQUIRE_OBJECT_SLOT_678, &args![]).u32();
    let package = e.vcall(process, PROCESS_SLOT_27C, &args![]).u32();
    let package_is_type_2 = package != 0 && {
        let package = e.vcall(process, PROCESS_SLOT_27C, &args![]).u32();
        typed_call!(
            ai_queries::FAMILY,
            0x0041_ca90,
            ai_queries::queries::package_type(e, package)
        )
        .into_ret()
        .u32()
            == 2
    };
    if process_target == player_addr {
        let record = e
            .vcall(process, PROCESS_SLOT_504, &args![player_addr, 0u32])
            .u32();
        if record != 0
            && e.mem.i32(record + 8) <= 0
            && !e.vcall(process, PROCESS_SLOT_2D8, &args![]).bool()
            && !package_is_type_2
            && !e.vcall(process, PROCESS_SLOT_30C_TEST, &args![]).bool()
        {
            e.vcall(process, PROCESS_SLOT_660, &args![]);
        }
    }
    let allowed = typed_call!(
        multibound::FAMILY,
        0x0043_d4d0,
        multibound::getters::setting_value(e, word_as(SETTING_INT_11DF848))
    )
    .into_ret()
    .u32();
    let allowed = e.mem.i32(allowed);
    if (e.global::<u32>(HEAD_TRACK_UPDATE_COUNTER) as i32) > allowed {
        return;
    }
    let mut acquire = 0u32;
    if typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process)) == 0 {
        acquire = e.get(this, Actor::pCurrentProcess).addr();
    }
    if acquire == 0 {
        return;
    }
    if typed_call!(
        dispatch::FAMILY,
        0x0043_fcd0,
        dispatch::scene::reference_3d(e, word_as(this))
    )
    .into_ret()
    .u32()
        == 0
    {
        return;
    }
    if e.mem.u8(this.addr() + 0x15c) == 0 {
        e.mem.set_u8(this.addr() + 0x15c, 1);
    }
    if !typed_call!(
        FAMILY,
        0x008b_0190,
        actor_reactions::is_visible(e, this.cast(), 7u32)
    ) {
        e.mem.set_u8(this.addr() + 0x15c, 0);
    }
    let face = typed_call!(
        FAMILY,
        0x008a_dcb0,
        actor_life_state::face_animation_data(e, this.cast())
    );
    if face != 0 {
        let distance = f64::from(engine_core::typed_call!(
            crate::refr_3d::FAMILY,
            0x0057_23b0,
            crate::refr_3d::queries::tes_object_refr_get_distance_from_reference(
                e,
                crate::word_as(player_addr),
                crate::word_as(this),
                0u8,
                0u8
            )
        ));
        if (float_setting(e, SETTING_11CD2F4) as f64) < distance {
            return;
        }
    }
    let mut target = e.vcall(process, ACQUIRE_OBJECT_SLOT_678, &args![]).u32();
    if target != 0
        && e.vcall(target, ACTOR_SLOT_FC, &args![]).bool()
        && e.vcall(target, ACTOR_SLOT_1D0, &args![]).u32() == 0
    {
        e.vcall(process, PROCESS_SLOT_660, &args![]);
        target = 0;
    }
    let head_timer = e.mem.f32(this.addr() + 0x158);
    e.mem
        .set_f32(this.addr() + 0x158, to_float(head_timer as f64 - dt as f64));
    if e.mem.f32(this.addr() + 0x74) as f64 <= zero {
        let counter: u32 = e.global(HEAD_TRACK_UPDATE_COUNTER);
        e.set_global(HEAD_TRACK_UPDATE_COUNTER, counter.wrapping_add(1));
        let upper = float_setting(e, SETTING_11DF828);
        let lower = float_setting(e, SETTING_11DF810);
        let random = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_6b70,
            crate::forms::operations::random_float(e, crate::word_as(lower), crate::word_as(upper))
        );
        e.mem.set_f32(this.addr() + 0x74, random);
        if e.vcall(process, PROCESS_SLOT_668, &args![]).bool() {
            if (e.mem.f32(this.addr() + 0x158) as f64) < zero {
                e.mem.set_f32(this.addr() + 0x158, 0.0);
            }
            let chosen = typed_call!(FAMILY, 0x008a_3ed0, fn_008a3ed0(e, this))
                .into_ret()
                .u32();
            if chosen != target {
                target = chosen;
                e.vcall(process, PROCESS_SLOT_624, &args![chosen]);
                let timer = float_setting(e, SETTING_11CDBB8);
                e.vcall(process, PROCESS_SLOT_268, &args![timer]);
                let upper = float_setting(e, SETTING_11DF78C);
                let lower = float_setting(e, SETTING_11DF700);
                let random = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0047_6b70,
                    crate::forms::operations::random_float(
                        e,
                        crate::word_as(lower),
                        crate::word_as(upper)
                    )
                );
                e.mem.set_f32(this.addr() + 0x158, random);
            }
        }
    }
    e.with_stack(0x50, |e, block| {
        let position = block.addr();
        let difference = block.addr() + 0x10;
        let heading_out = block.addr() + 0x20;
        let offset = block.addr() + 0x30;
        let eye_buffer = block.addr() + 0x40;
        let look_at = if target != 0 {
            e.vcall(target, ACTOR_SLOT_POSITION, &args![]).u32()
        } else {
            EYE_POSITION_DEFAULT
        };
        for i in 0..3 {
            let word = e.mem.u32(look_at + 4 * i);
            e.mem.set_u32(position + 4 * i, word);
        }
        if target != 0 {
            if e.mem.u8(this.addr() + 0x15d) != 0
                && (typed_call!(
                    FAMILY,
                    0x008b_3bb0,
                    actor_pathing::is_pathing_complete(e, this.cast())
                ) & 0xff
                    != 0)
            {
                let actor_position = e.vcall(this.addr(), ACTOR_SLOT_POSITION, &args![]).u32();
                typed_call!(
                    pathing::FAMILY,
                    0x0043_9ef0,
                    pathing::point::subtract(
                        e,
                        word_as(position),
                        word_as(difference),
                        word_as(actor_position)
                    )
                );
                let angle = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x004b_13c0,
                    crate::forms::operations::get_z_angle_from_vector(
                        e,
                        crate::word_as(difference)
                    )
                );
                e.mem.set_f32(heading_out, 0.0);
                let heading = e
                    .vcall(this.addr(), ACTOR_SLOT_GET_HEADING, &args![0u32])
                    .f32();
                let turned = e
                    .call(ANGLE_DIFFERENCE, &args![heading, angle, heading_out])
                    .f32();
                let degrees = typed_call!(
                    multibound::FAMILY,
                    0x0043_d4d0,
                    multibound::getters::setting_value(e, word_as(SETTING_INT_11CD480))
                )
                .into_ret()
                .u32();
                let radians: f64 = e.global(DEGREES_TO_RADIANS);
                let share: f64 = e.global(HEAD_TURN_SHARE);
                let mut limit = to_float(e.mem.i32(degrees) as f64 * radians * share);
                if typed_call!(FAMILY, 0x008a_3b30, fn_008a3b30(e, this))
                    .into_ret()
                    .u8()
                    != 0
                {
                    let degrees = typed_call!(
                        multibound::FAMILY,
                        0x0043_d4d0,
                        multibound::getters::setting_value(e, word_as(SETTING_INT_11CDA1C))
                    )
                    .into_ret()
                    .u32();
                    limit = to_float(e.mem.i32(degrees) as f64 * radians * share);
                }
                let magnitude =
                    typed_call!(pathing::FAMILY, 0x0040_8840, pathing::point::abs(e, turned))
                        .into_ret()
                        .f64();
                if (limit as f64) < magnitude {
                    let words = [
                        e.mem.u32(position),
                        e.mem.u32(position + 4),
                        e.mem.u32(position + 8),
                    ];
                    typed_call!(
                        FAMILY,
                        0x008b_b520,
                        actor_p6::rotate_towards(
                            e,
                            this.cast(),
                            word_as(words[0]),
                            word_as(words[1]),
                            word_as(words[2]),
                            0u8
                        )
                    );
                }
            }
            // The distance from the player to the target is compared with a
            // setting; the result is not used afterwards.
            engine_core::typed_call!(
                crate::refr_3d::FAMILY,
                0x0057_23b0,
                crate::refr_3d::queries::tes_object_refr_get_distance_from_reference(
                    e,
                    crate::word_as(player_addr),
                    crate::word_as(target),
                    0u8,
                    1u8
                )
            );
            float_setting(e, SETTING_11CD750);
        }
        let mut busy = false;
        if typed_call!(
            dispatch::FAMILY,
            0x004f_8960,
            dispatch::refs::word_108(e, word_as(this))
        )
        .into_ret()
        .u32()
            != 0
            && typed_call!(
                dispatch::FAMILY,
                0x004f_8960,
                dispatch::refs::word_108(e, word_as(this))
            )
            .into_ret()
            .u32()
                != 5
        {
            busy = true;
        }
        let forced = typed_call!(
            game_update::FAMILY,
            0x0040_8d60,
            game_update::readers::setting_byte(e, SETTING_BOOL_11DF6D0)
        )
        .into_ret()
        .u32();
        if e.mem.u8(forced) != 0 {
            busy = true;
        }
        let process_now = e.get(this, Actor::pCurrentProcess).addr();
        if process_now != 0 && !package_is_type_2 {
            let animation = typed_call!(
                FAMILY,
                0x008b_70d0,
                super::actor_frame::actor_animation(e, word_as(this))
            )
            .into_ret()
            .u32();
            let group = typed_call!(
                extra_data::FAMILY,
                0x0043_01b0,
                extra_data::objects::sequence_word(e, word_as(animation), word_as(4u32))
            )
            .into_ret()
            .u16();
            if typed_call!(
                animation::FAMILY,
                0x005f_2540,
                animation::anim_group::is_attack(e, word_as(group as u32))
            )
            .into_ret()
            .bool()
                || head_tracking_controller_blocks(e, this)
            {
                busy = true;
            }
        }
        let form = if target != 0 {
            typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, target))
        } else {
            0
        };
        let form_is_skipped = form != 0
            && u32::from(engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1170,
                crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
            )) == FORM_TYPE_NUMBER_1C;
        if !ragdoll.is_null() && !busy && target != 0 && target != this.addr() && !form_is_skipped {
            let actor_position = e.vcall(this.addr(), ACTOR_SLOT_POSITION, &args![]).u32();
            typed_call!(
                pathing::FAMILY,
                0x0043_9ef0,
                pathing::point::subtract(
                    e,
                    word_as(actor_position),
                    word_as(offset),
                    word_as(position)
                )
            );
            let length = typed_call!(
                pathing::FAMILY,
                0x0045_7990,
                pathing::point::length(e, word_as(offset))
            )
            .into_ret()
            .f32() as f64;
            let near = typed_call!(FAMILY, 0x008a_3c10, fn_008a3c10(e))
                .into_ret()
                .f32() as f64;
            if length <= near {
                let far = typed_call!(FAMILY, 0x008a_3c30, fn_008a3c30(e))
                    .into_ret()
                    .f32() as f64;
                if far < length {
                    typed_call!(FAMILY, 0x008a_3bf0, fn_008a3bf0(e, ragdoll, 0));
                    typed_call!(crate::havok::FAMILY, 0x00c7_5580, crate::havok::ragdoll_motion::enable_target(e, crate::word_as(ragdoll), 1u8); words ragdoll, 1u32);
                    let eye = e.vcall(target, ACTOR_SLOT_194, &args![eye_buffer]).u32();
                    typed_call!(FAMILY, 0x008a_3b70, fn_008a3b70(e, ragdoll, eye, 1));
                }
            }
            return;
        }
        if !ragdoll.is_null()
            && (typed_call!(
                FAMILY,
                0x0088_8a50,
                actor_p2_frame::ragdoll_byte_b3(e, word_as(ragdoll))
            ) != 0)
            && typed_call!(FAMILY, 0x008a_3bd0, fn_008a3bd0(e, ragdoll))
                .into_ret()
                .u8()
                == 0
        {
            typed_call!(FAMILY, 0x008a_3bf0, fn_008a3bf0(e, ragdoll, 1));
        }
    });
}

// Typed from 008a3b30
/// Whether any of the animation flags `0x30` of the actor is set.
pub fn fn_008a3b30(e: &mut Engine, this: Ptr<Actor>) -> u8 {
    (typed_call!(
        FAMILY,
        0x0088_46e0,
        super::actor_frame::mover_flags(e, word_as(this))
    )
    .into_ret()
    .u32()
        & 0x30
        != 0) as u8
}

// Typed from 008a3b50
/// The `float` at `+0x5fc` (on the character controller).
pub fn fn_008a3b50(e: &mut Engine, this: Ptr) -> f32 {
    e.mem.f32(this.addr() + 0x5fc)
}

// Typed from 008a3b70
pub fn fn_008a3b70(e: &mut Engine, this: Ptr, source: u32, reset: u8) {
    typed_call!(
        dispatch::FAMILY,
        0x004a_3e00,
        dispatch::math::havok_vector(e, word_as(this.addr() + 0xd0), word_as(source))
    );
    let slot = typed_call!(
        dispatch::FAMILY,
        0x0056_0d30,
        dispatch::math::lane(e, word_as(this.addr() + 0xd0), word_as(3u32))
    )
    .into_ret()
    .u32();
    e.mem.set_f32(slot, 0.0);
    if reset != 0 {
        typed_call!(crate::havok::FAMILY, 0x00c7_5580, crate::havok::ragdoll_motion::enable_target(e, crate::word_as(this), 1u8); words this, 1u32);
        e.mem.set_u8(this.addr() + 0xb2, 0);
        e.mem.set_u8(this.addr() + 0x43, 0);
    }
}

// Typed from 008a3bd0
/// The byte at `+0xb2`.
pub fn fn_008a3bd0(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr() + 0xb2)
}

// Typed from 008a3bf0
/// Sets the byte at `+0xb2`.
pub fn fn_008a3bf0(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(this.addr() + 0xb2, value);
}

// Typed from 008a3c10
/// The `float` of the setting at `0x01267d08`.
pub fn fn_008a3c10(e: &mut Engine) -> f32 {
    float_setting(e, 0x0126_7d08)
}

// Typed from 008a3c30
/// The `float` of the setting at `0x01267d14`.
pub fn fn_008a3c30(e: &mut Engine) -> f32 {
    float_setting(e, 0x0126_7d14)
}

// Typed from 008a3c50
pub fn fn_008a3c50(e: &mut Engine, this: Ptr<Actor>, _unused_1: u32) {
    if typed_call!(
        FAMILY,
        0x0093_1850,
        super::mobile_object::current_process_type(e, word_as(this))
    )
    .into_ret()
    .u32()
        != 0
    {
        return;
    }
    let zero: f64 = e.global(ZERO_DOUBLE);
    let controller = typed_call!(
        FAMILY,
        0x0093_06d0,
        super::mobile_object::char_controller(e, word_as(this))
    )
    .into_ret()
    .u32();
    if controller != 0 {
        let value = typed_call!(FAMILY, 0x008a_3b50, fn_008a3b50(e, Ptr::new(controller)))
            .into_ret()
            .f32() as f64;
        if value < zero {
            return;
        }
        let value = typed_call!(FAMILY, 0x008a_3b50, fn_008a3b50(e, Ptr::new(controller)))
            .into_ret()
            .f32() as f64;
        if (float_setting(e, SETTING_11CD2F4) as f64) < value {
            return;
        }
    }
    let face = typed_call!(
        FAMILY,
        0x008a_dcb0,
        actor_life_state::face_animation_data(e, this.cast())
    );
    if face != 0 {
        let player_addr = e.global::<u32>(PLAYER_CHARACTER);
        let distance = f64::from(engine_core::typed_call!(
            crate::refr_3d::FAMILY,
            0x0057_23b0,
            crate::refr_3d::queries::tes_object_refr_get_distance_from_reference(
                e,
                crate::word_as(player_addr),
                crate::word_as(this),
                0u8,
                0u8
            )
        ));
        if (float_setting(e, SETTING_11CD2F4) as f64) < distance {
            return;
        }
    }
    if face == 0 {
        return;
    }
    if !(engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005b_7470,
        crate::scripts::fields::tesscriptfunctions_read_emotions_flag(e)
    ) != 0)
    {
        e.vcall(
            face,
            FACE_ANIMATION_SLOT_B4,
            &args![0.0f32, 1u32, 0u32, 0u32, 0u32, 0u32],
        );
        return;
    }
    if typed_call!(
        ai_queries::FAMILY,
        0x008a_6650,
        ai_queries::queries::is_fleeing(e, word_as(this), word_as(0u32))
    )
    .into_ret()
    .bool()
    {
        e.vcall(face, FACE_ANIMATION_SLOT_114, &args![1u32, FLOAT_ONE_BITS]);
    } else if typed_call!(
        ai_queries::FAMILY,
        0x0049_3bb0,
        ai_queries::queries::byte_at_104(e, word_as(this))
    )
    .into_ret()
    .bool()
    {
        e.vcall(
            face,
            FACE_ANIMATION_SLOT_114,
            &args![0xeu32, FLOAT_ONE_BITS],
        );
    } else {
        let process = e.get(this, Actor::pCurrentProcess).addr();
        let set_value = if process == 0 {
            true
        } else {
            e.with_stack(12, |e, handle| {
                let found = e
                    .vcall(process, PROCESS_SLOT_48C, &args![handle, 0u32])
                    .u32();
                let valid = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::bs_audio::FAMILY,
                    0x00ad_8ce0,
                    crate::bs_audio::handle::is_valid(e, crate::word_as(found))
                ))
                .bool();
                let idle = !valid && e.vcall(process, PROCESS_SLOT_2E8, &args![]).u32() == 0;
                typed_call!(
                    dispatch::FAMILY,
                    0x0048_3710,
                    dispatch::refs::nothing_1(e, word_as(handle))
                );
                idle
            })
        };
        if set_value {
            // 008a3e4f / 008a3e7d: the actor-value owner's +0x8 takes one word (RET 4);
            // the 0 pushed first is the last word of the face data's +0x11c (RET 8).
            let value = e.vcall(this.addr() + 0xa4, 0x08, &args![4u32]).u32();
            e.vcall(face, FACE_ANIMATION_SLOT_11C, &args![value, 0u32]);
        }
    }
}

// Typed from 008a3ed0
pub fn fn_008a3ed0(e: &mut Engine, this: Ptr<Actor>) -> u32 {
    let package = typed_call!(
        ai_queries::FAMILY,
        0x0093_44a0,
        ai_queries::queries::current_package(e, word_as(this))
    )
    .into_ret()
    .u32();
    let player_addr = e.global::<u32>(PLAYER_CHARACTER);
    if package != 0
        && (typed_call!(
            ai_queries::FAMILY,
            0x0041_ca90,
            ai_queries::queries::package_type(e, package)
        )
        .into_ret()
        .u32()
            == 6
            || typed_call!(
                ai_queries::FAMILY,
                0x0041_ca90,
                ai_queries::queries::package_type(e, package)
            )
            .into_ret()
            .u32()
                == 9)
        && typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, package)) != 0
    {
        let process = e.get(this, Actor::pCurrentProcess).addr();
        let entry = e.vcall(process, PROCESS_SLOT_278, &args![]).u32();
        let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
        if form != 0 {
            let limit = if form == player_addr {
                e.global::<f32>(PLAYER_TRACK_DISTANCE)
            } else {
                e.global::<f32>(OTHER_TRACK_DISTANCE)
            };
            let distance = f64::from(engine_core::typed_call!(
                crate::refr_3d::FAMILY,
                0x0057_23b0,
                crate::refr_3d::queries::tes_object_refr_get_distance_from_reference(
                    e,
                    crate::word_as(this),
                    crate::word_as(form),
                    0u8,
                    1u8
                )
            ));
            // The form is returned when the distance is below the limit.
            if distance < limit as f64 {
                return form;
            }
        }
    }
    e.with_stack(8, |e, list| {
        engine_core::typed_call!(
            FAMILY,
            0x0096_a2d0,
            super::playercharacter_p4::fn_0096a2d0(e, crate::word_as(list))
        );
        let mut index = 0u32;
        loop {
            let array = engine_core::typed_call!(
                engine_core::typed::shared::FAMILY,
                0x0071_7e50,
                engine_core::typed::shared::address_plus_4(e, crate::word_as(PROCESS_LISTS))
            );
            let count = typed_call!(
                process::FAMILY,
                0x005b_e5c0,
                process::array::level_tail(e, word_as(array), word_as(0u32))
            )
            .into_ret()
            .u32();
            if index >= count {
                break;
            }
            let array = engine_core::typed_call!(
                engine_core::typed::shared::FAMILY,
                0x0071_7e50,
                engine_core::typed::shared::address_plus_4(e, crate::word_as(PROCESS_LISTS))
            );
            let candidate = typed_call!(
                dispatch::FAMILY,
                0x0096_8670,
                dispatch::refs::array_item(e, word_as(array), word_as(index))
            )
            .into_ret()
            .u32();
            if typed_call!(
                FAMILY,
                0x008a_4810,
                actor_can_head_track(e, this, Ptr::new(candidate), 1)
            )
            .into_ret()
            .u8()
                != 0
            {
                e.with_stack(4, |e, holder| {
                    e.mem.set_u32(holder.addr(), candidate);
                    crate::forms::unplaced_a_005::prepend(e, list, holder);
                });
            }
            index = index.wrapping_add(1);
        }
        if typed_call!(
            FAMILY,
            0x008a_4810,
            actor_can_head_track(e, this, Ptr::new(player_addr), 1)
        )
        .into_ret()
        .u8()
            != 0
        {
            e.with_stack(4, |e, holder| {
                e.mem.set_u32(holder.addr(), player_addr);
                crate::forms::unplaced_a_005::prepend(e, list, holder);
            });
        }
        let mut best_score = 0.0f32;
        let mut best = 0u32;
        let mut node = list.addr();
        while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let candidate = e.mem.u32(slot);
            let score = typed_call!(
                FAMILY,
                0x008a_46c0,
                fn_008a46c0(e, this, Ptr::new(candidate))
            )
            .into_ret()
            .f32();
            if (best_score as f64) < score as f64 {
                best = candidate;
                best_score = score;
            }
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0047_0470,
            crate::scene::containers::list_clear(e, crate::word_as(list))
        );
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0046_ffb0,
            crate::scene::containers::list_destruct(e, crate::word_as(list))
        );
        best
    })
}

// Typed from 008a40e0
pub fn fn_008a40e0(e: &mut Engine, this: Ptr<Actor>, other: u32) -> u8 {
    let mut other = other;
    let player_addr = e.global::<u32>(PLAYER_CHARACTER);
    if this.addr() == player_addr {
        return 0;
    }
    if e.vcall(this.addr(), ACTOR_SLOT_1D0, &args![]).u32() == 0 {
        return 0;
    }
    let base = typed_call!(
        extra_data::FAMILY,
        0x0041_81e0,
        extra_data::access::save_form(e, word_as(this))
    )
    .into_ret()
    .u32();
    if base != 0
        && typed_call!(FAMILY, 0x008a_46a0, fn_008a46a0(e, Ptr::new(base + 0x30)))
            .into_ret()
            .u8()
            != 0
    {
        return 0;
    }
    if other == 0 {
        let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
        other = e.vcall(acquire, ACQUIRE_OBJECT_SLOT_678, &args![]).u32();
    }
    if e.vcall(this.addr(), ACTOR_SLOT_214, &args![]).u32() != 0 {
        return 0;
    }
    let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
    if e.vcall(acquire, ACQUIRE_OBJECT_SLOT_678, &args![]).u32() == 0 {
        return 0;
    }
    let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
    if e.vcall(acquire, ACQUIRE_OBJECT_SLOT_678, &args![]).u32() == this.addr() {
        return 0;
    }
    if !(typed_call!(
        FAMILY,
        0x008b_3bb0,
        actor_pathing::is_pathing_complete(e, this.cast())
    ) & 0xff
        != 0)
    {
        return 0;
    }
    if typed_call!(
        ai_queries::FAMILY,
        0x0049_3bb0,
        ai_queries::queries::byte_at_104(e, word_as(this))
    )
    .into_ret()
    .bool()
    {
        return 0;
    }
    let animation = typed_call!(
        FAMILY,
        0x008b_70d0,
        super::actor_frame::actor_animation(e, word_as(this))
    )
    .into_ret()
    .u32();
    if animation != 0 {
        let animation = typed_call!(
            FAMILY,
            0x008b_70d0,
            super::actor_frame::actor_animation(e, word_as(this))
        )
        .into_ret()
        .u32();
        let group = typed_call!(
            extra_data::FAMILY,
            0x0043_01b0,
            extra_data::objects::sequence_word(e, word_as(animation), word_as(4u32))
        )
        .into_ret()
        .u16();
        if typed_call!(
            animation::FAMILY,
            0x005f_2540,
            animation::anim_group::is_attack(e, word_as(group as u32))
        )
        .into_ret()
        .bool()
        {
            return 0;
        }
    }
    if head_tracking_controller_blocks(e, this) {
        return 0;
    }
    if typed_call!(
        game_update::FAMILY,
        0x0049_97b0,
        game_update::readers::is_walking(e, player_addr)
    )
    .into_ret()
    .bool()
        && other == player_addr
    {
        let mut lvl = 0i32;
        e.with_stack(4, |e, flag| {
            e.mem.set_u8(flag.addr(), 1);
            let in_combat = typed_call!(
                FAMILY,
                0x0095_3c50,
                super::actor_steps::player_in_combat(e, word_as(player_addr), word_as(0u32))
            )
            .into_ret()
            .u8();
            lvl = typed_call!(
                FAMILY,
                0x008a_0d10,
                actor_get_detection_level_against_actor(
                    e,
                    this,
                    0,
                    Ptr::new(player_addr),
                    flag,
                    in_combat,
                    0,
                    0,
                    Ptr::new(0),
                )
            );
        });
        if lvl <= 0 {
            return 0;
        }
    }
    let process = e.get(this, Actor::pCurrentProcess).addr();
    let package = e.vcall(process, PROCESS_SLOT_22C, &args![]).u32();
    if package != 0 {
        let package_type = typed_call!(
            ai_queries::FAMILY,
            0x0041_ca90,
            ai_queries::queries::package_type(e, package)
        )
        .into_ret()
        .u32();
        // The compiler's switch on the package type: the case (handler) of each type; the types
        // past `0x1c` take the last case.
        let handler = match package_type {
            0 | 2 => 0,
            5 => 1,
            6 | 13..=14 => 2,
            8 | 15..=16 | 20 | 28 => 3,
            12 => 4,
            _ => 5,
        };
        match handler {
            0 => {
                if e.get(this, Actor::pCurrentProcess).addr() != 0
                    && typed_call!(
                        FAMILY,
                        0x0088_46e0,
                        super::actor_frame::mover_flags(e, word_as(this))
                    )
                    .into_ret()
                    .u32()
                        & 0xf
                        != 0
                {
                    return 0;
                }
            }
            1 => {
                if e.get(this, Actor::pCurrentProcess).addr() != 0
                    && typed_call!(
                        FAMILY,
                        0x0088_46e0,
                        super::actor_frame::mover_flags(e, word_as(this))
                    )
                    .into_ret()
                    .u32()
                        & 0xf
                        != 0
                {
                    return 0;
                }
                let animation = e.vcall(this.addr(), ACTOR_SLOT_1E4, &args![]).u32();
                if animation != 0
                    && !engine_core::typed_call!(
                        crate::animation::FAMILY,
                        0x0049_85f0,
                        crate::animation::special::special_idle_done_playing(
                            e,
                            crate::word_as(animation)
                        )
                    )
                {
                    return 0;
                }
            }
            2 => {
                let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
                if e.vcall(acquire, PROCESS_SLOT_674, &args![5u32]).u32() != 0 {
                    return 1;
                }
                let mut location_ref = 0u32;
                if typed_call!(
                    ai_queries::FAMILY,
                    0x0055_b980,
                    ai_queries::queries::word_at_2c(e, package)
                )
                .into_ret()
                .u32()
                    != 0
                {
                    let location = typed_call!(
                        ai_queries::FAMILY,
                        0x0055_b980,
                        ai_queries::queries::word_at_2c(e, package)
                    )
                    .into_ret()
                    .u32();
                    location_ref = typed_call!(
                        ai_queries::FAMILY,
                        0x0067_f390,
                        ai_queries::queries::location_reference(e, location)
                    )
                    .into_ret()
                    .u32();
                }
                if location_ref == 0
                    && typed_call!(
                        forms::FAMILY,
                        0x0067_2dd0,
                        forms::package::second_location(e, package)
                    )
                    .into_ret()
                    .u32()
                        != 0
                {
                    let location = typed_call!(
                        forms::FAMILY,
                        0x0067_2dd0,
                        forms::package::second_location(e, package)
                    )
                    .into_ret()
                    .u32();
                    location_ref = typed_call!(
                        ai_queries::FAMILY,
                        0x0067_f390,
                        ai_queries::queries::location_reference(e, location)
                    )
                    .into_ret()
                    .u32();
                }
                if location_ref != 0 {
                    let form =
                        typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, location_ref));
                    if form == e.global::<u32>(FORM_POINTER_11CA248) {
                        return 0;
                    }
                    let other_base =
                        typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, other));
                    if u32::from(engine_core::typed_call!(
                        crate::dispatch::FAMILY,
                        0x0040_1170,
                        crate::dispatch::form_words::byte_at_4(e, crate::word_as(other_base))
                    )) == 0x30
                    {
                        let animation = typed_call!(
                            FAMILY,
                            0x008b_70d0,
                            super::actor_frame::actor_animation(e, word_as(this))
                        )
                        .into_ret()
                        .u32();
                        if animation != 0
                            && !engine_core::typed_call!(
                                crate::animation::FAMILY,
                                0x0049_85f0,
                                crate::animation::special::special_idle_done_playing(
                                    e,
                                    crate::word_as(animation)
                                )
                            )
                        {
                            return 0;
                        }
                    }
                    if typed_call!(
                        ai_queries::FAMILY,
                        0x0055_b980,
                        ai_queries::queries::word_at_2c(e, package)
                    )
                    .into_ret()
                    .u32()
                        != 0
                    {
                        let location = typed_call!(
                            ai_queries::FAMILY,
                            0x0055_b980,
                            ai_queries::queries::word_at_2c(e, package)
                        )
                        .into_ret()
                        .u32();
                        if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                            crate::forms::FAMILY,
                            0x0067_8ca0,
                            crate::forms::records::package_location_get_loc_type(
                                e,
                                crate::word_as(location)
                            )
                        ))
                        .u32()
                            == 3
                        {
                            return 0;
                        }
                    }
                    if engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0056_8680,
                        crate::cell_refs::methods::tes_object_refr_is_furniture(
                            e,
                            crate::word_as(other)
                        )
                    ) {
                        return 0;
                    }
                    let mover = e.mem.u32(this.addr() + 0x190);
                    if typed_call!(
                        FAMILY,
                        0x009d_cb30,
                        actor_mover::handler_slot_3c(e, Ptr::new(mover))
                    ) {
                        return 0;
                    }
                }
            }
            3 => return 0,
            4 => {
                if e.get(this, Actor::pCurrentProcess).addr() != 0
                    && typed_call!(
                        FAMILY,
                        0x0088_46e0,
                        super::actor_frame::mover_flags(e, word_as(this))
                    )
                    .into_ret()
                    .u32()
                        & 0xf
                        != 0
                {
                    return 0;
                }
                let process = e.get(this, Actor::pCurrentProcess).addr();
                let object = typed_call!(
                    FAMILY,
                    0x008d_0430,
                    super::base_process::running_package_word(e, word_as(process))
                )
                .into_ret()
                .u32();
                if object == 0
                    || !e
                        .call(OBJECT_TEST_9F4300, &args![object, this, 1u32])
                        .bool()
                {
                    return 0;
                }
                let reference = engine_core::typed_call!(
                    crate::sky::FAMILY,
                    0x0063_9b40,
                    crate::sky::precipitation::word_at_3c(e, crate::word_as(object))
                );
                if reference != 0 {
                    if engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0056_8680,
                        crate::cell_refs::methods::tes_object_refr_is_furniture(
                            e,
                            crate::word_as(reference)
                        )
                    ) {
                        return 0;
                    }
                    let form =
                        typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
                    if form != 0 {
                        if form == e.global::<u32>(FORM_POINTER_11CA248) {
                            return 0;
                        }
                        if u32::from(engine_core::typed_call!(
                            crate::dispatch::FAMILY,
                            0x0040_1170,
                            crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
                        )) == 0x30
                        {
                            return 0;
                        }
                    }
                }
                let animation = e.vcall(this.addr(), ACTOR_SLOT_1E4, &args![]).u32();
                if animation != 0
                    && !engine_core::typed_call!(
                        crate::animation::FAMILY,
                        0x0049_85f0,
                        crate::animation::special::special_idle_done_playing(
                            e,
                            crate::word_as(animation)
                        )
                    )
                    && typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, object)) == 3
                {
                    return 0;
                }
            }
            _ => {}
        }
    }
    1
}

// Typed from 008a46a0
/// Tests the flag `0x40000000` of the object (`00461580`).
pub fn fn_008a46a0(e: &mut Engine, this: Ptr) -> u8 {
    engine_core::typed_call!(crate::forms::FAMILY, 0x0046_1580, crate::forms::methods::tesdatahandler_get_offset(e, crate::word_as(this), 0x4000_0000u32); registers this, 0x4000_0000u32)
        .u8()
}

// Typed from 008a46c0
pub fn fn_008a46c0(e: &mut Engine, this: Ptr<Actor>, other: Ptr<Actor>) -> f32 {
    let mut acquire = 0u32;
    if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this)) != 0 {
        let candidate = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
        if typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, candidate)) == 0 {
            acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
        }
    }
    if acquire == 0 {
        return 0.0;
    }
    let mut tracked = 0u32;
    if e.vcall(other.addr(), ACTOR_SLOT_100, &args![]).bool() {
        tracked = other.addr();
    }
    let distance = engine_core::typed_call!(
        crate::refr_3d::FAMILY,
        0x0057_23b0,
        crate::refr_3d::queries::tes_object_refr_get_distance_from_reference(
            e,
            crate::word_as(other),
            crate::word_as(this),
            0u8,
            0u8
        )
    );
    let mut line_of_sight = 1u8;
    if tracked != 0 {
        line_of_sight = u8::from(typed_call!(
            FAMILY,
            0x0088_b880,
            actor_p2_sight::line_of_sight(
                e,
                this.cast(),
                false,
                word_as(tracked),
                1u8,
                Ptr::NULL,
                0u8
            )
        ));
    }
    let thousand: f64 = e.global(THOUSAND_DOUBLE);
    let numerator = x87_sub(thousand, distance as f64);
    let setting = float_setting(e, SETTING_11CD114) as f64;
    let mut score = to_float(x87_div(numerator, x87_sub(thousand, setting)));
    let half: f64 = e.global(HALF_DOUBLE);
    if line_of_sight == 0 {
        score = to_float(score as f64 * half);
    }
    let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
    let targeted = e.vcall(acquire, ACQUIRE_OBJECT_SLOT_678, &args![]).u32();
    if other.addr() == targeted {
        let head_timer = e.mem.f32(this.addr() + 0x158);
        score = to_float(x87_add(head_timer as f64, 1.0) * score as f64);
    }
    if e.vcall(other.addr(), ACTOR_SLOT_22C, &args![0u32]).bool() {
        score = to_float(score as f64 * half);
    }
    score
}

// Typed from 008a4810
pub fn actor_can_head_track(
    e: &mut Engine,
    this: Ptr<Actor>,
    other: Ptr<Actor>,
    check_detection: u8,
) -> u8 {
    let player_addr = e.global::<u32>(PLAYER_CHARACTER);
    if this.addr() == other.addr()
        || !e.vcall(other.addr(), ACTOR_SLOT_100, &args![]).bool()
        || typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, other))
        || e.vcall(other.addr(), ACTOR_SLOT_1D0, &args![]).u32() == 0
    {
        return 0;
    }
    e.with_stack(0x10, |e, difference| {
        let this_point = typed_call!(
            dispatch::FAMILY,
            0x0043_6aa0,
            dispatch::refs::position(e, word_as(this))
        )
        .into_ret()
        .u32();
        let other_point = typed_call!(
            dispatch::FAMILY,
            0x0043_6aa0,
            dispatch::refs::position(e, word_as(other))
        )
        .into_ret()
        .u32();
        typed_call!(
            pathing::FAMILY,
            0x0043_9ef0,
            pathing::point::subtract(
                e,
                word_as(other_point),
                word_as(difference),
                word_as(this_point)
            )
        );
        let distance = engine_core::typed_call!(
            crate::refr_3d::FAMILY,
            0x0057_23b0,
            crate::refr_3d::queries::tes_object_refr_get_distance_from_reference(
                e,
                crate::word_as(other),
                crate::word_as(this),
                0u8,
                1u8
            )
        );
        let process = e.get(this, Actor::pCurrentProcess).addr();
        // Both branches of the code read the same setting.
        let _targeted = e.vcall(process, ACQUIRE_OBJECT_SLOT_678, &args![]).u32();
        let limit = float_setting(e, SETTING_11CD938);
        if (limit as f64) < distance as f64 {
            return 0;
        }
        let hundred: f64 = e.global(HUNDRED);
        if !((distance as f64) >= hundred || distance.is_nan())
            && other.addr() != player_addr
            && e.vcall(process, PROCESS_SLOT_68C, &args![]).u32() != other.addr()
        {
            return 0;
        }
        let angle = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_13c0,
            crate::forms::operations::get_z_angle_from_vector(e, crate::word_as(difference))
        );
        let rotation = typed_call!(
            extra_data::FAMILY,
            0x0043_0830,
            extra_data::objects::angles_of(e, word_as(this))
        )
        .into_ret()
        .u32();
        let facing = e.mem.f32(rotation + 8);
        let mut turn = to_float(angle as f64 - facing as f64);
        let pi: f64 = e.global(PI_DOUBLE);
        let two_pi: f64 = e.global(TWO_PI_DOUBLE);
        let minus_pi: f64 = e.global(MINUS_PI_DOUBLE);
        if turn as f64 > pi {
            turn = to_float(turn as f64 - two_pi);
        }
        if (turn as f64) < minus_pi {
            turn = to_float(turn as f64 + two_pi);
        }
        let targeted = e.vcall(process, ACQUIRE_OBJECT_SLOT_678, &args![]).u32();
        let turn_limit: f32 = if other.addr() == targeted {
            e.global(PI_FLOAT)
        } else {
            e.global(TURN_LIMIT_FLOAT)
        };
        let magnitude = typed_call!(
            animation::FAMILY,
            0x0040_8820,
            animation::bone::abs_of(e, turn)
        )
        .into_ret()
        .f64();
        if (turn_limit as f64) < magnitude {
            return 0;
        }
        if this.addr() != player_addr
            && other.addr() != player_addr
            && e.vcall(this.addr(), ACTOR_SLOT_214, &args![]).u32() != 0
            && e.vcall(other.addr(), ACTOR_SLOT_214, &args![]).u32() != 0
        {
            return 0;
        }
        if check_detection != 0 {
            let level = e.with_stack(4, |e, flags| {
                // `+0` the "seen" byte (starts as 1), `+1` the second output
                // (starts 0), `+2` the player combat output.
                e.mem.set_u8(flags.addr(), 1);
                e.mem.set_u8(flags.addr() + 1, 0);
                e.mem.set_u8(flags.addr() + 2, 0);
                let in_combat = if other.addr() == player_addr {
                    typed_call!(
                        FAMILY,
                        0x0095_3c50,
                        super::actor_steps::player_in_combat(
                            e,
                            word_as(player_addr),
                            word_as(flags.addr() + 2)
                        )
                    )
                    .into_ret()
                    .u8()
                } else {
                    typed_call!(
                        ai_queries::FAMILY,
                        0x0049_3bb0,
                        ai_queries::queries::byte_at_104(e, word_as(other))
                    )
                    .into_ret()
                    .u8()
                };
                let level = typed_call!(
                    FAMILY,
                    0x008a_0d10,
                    actor_get_detection_level_against_actor(
                        e,
                        this,
                        0,
                        other,
                        flags,
                        in_combat,
                        0,
                        in_combat as u32,
                        Ptr::new(flags.addr() + 1),
                    )
                );
                (level, e.mem.u8(flags.addr()), e.mem.u8(flags.addr() + 1))
            });
            let (level, seen, second) = level;
            if level <= 0 {
                return 0;
            }
            if other.addr() == player_addr
                && e.vcall(process, ACQUIRE_OBJECT_SLOT_678, &args![]).u32() == other.addr()
                && second == 0
            {
                return 0;
            }
            if typed_call!(
                game_update::FAMILY,
                0x0049_38e0,
                game_update::readers::is_moving(e, word_as(this))
            )
            .into_ret()
            .bool()
                && seen == 0
            {
                return 0;
            }
        }
        1
    })
}
/// `String` constructor from a character pointer (`0040c0e0`): thiscall on a
/// 4-byte string object.
/// The string object's destructor (`004037d0`).
/// Lock entry function used with [`SAY_LOCK`] (`004538a0`): thiscall on the
/// lock, takes a flag.
/// Lock exit function used with [`SAY_LOCK`] (`004538c0`): thiscall on the
/// lock.
/// The critical section `fn_008a20d0` holds while it works (`0x011df7e0`).
const SAY_LOCK: u32 = 0x011d_f7e0;
/// Setting object whose integer limits the distance at which the face is
/// animated (`0x011cd378`).
const SETTING_INT_11CD378: u32 = 0x011c_d378;
/// Acquire object slot `0x37c`: the actor's lip sync animation.
const ACQUIRE_OBJECT_SLOT_37C: u32 = 0x37c;
/// Acquire object slot `0x378` (a test).
const ACQUIRE_OBJECT_SLOT_378: u32 = 0x378;
/// Acquire object slot `0x370` (takes a flag).
const ACQUIRE_OBJECT_SLOT_370: u32 = 0x370;
/// Acquire object slot `0x154` (takes a flag).
const ACQUIRE_OBJECT_SLOT_154: u32 = 0x154;
/// Acquire object slot `0x374` (takes a flag).
const ACQUIRE_OBJECT_SLOT_374: u32 = 0x374;
/// Acquire object slot `0x2ec` (takes a word).
const ACQUIRE_OBJECT_SLOT_2EC: u32 = 0x2ec;
/// Acquire object slot `0x74c` (takes the duration in milliseconds).
const ACQUIRE_OBJECT_SLOT_74C: u32 = 0x74c;
/// Acquire object slot `0x744` (takes the lip sync animation).
const ACQUIRE_OBJECT_SLOT_744: u32 = 0x744;
/// Acquire object slot `0x748` (returns the lip sync animation).
const ACQUIRE_OBJECT_SLOT_748: u32 = 0x748;
/// Acquire object slot `0x380` (takes a flag).
const ACQUIRE_OBJECT_SLOT_380: u32 = 0x380;
/// Acquire object slot `0x44` (takes the actor, a word, a number, two
/// flags and a flag).
const ACQUIRE_OBJECT_SLOT_44: u32 = 0x44;
/// Process slot `0x1d4` (returns an object handed to `00600900`).
const PROCESS_SLOT_1D4: u32 = 0x1d4;
/// Actor slot `0x2d4` (takes a word).
const ACTOR_SLOT_2D4: u32 = 0x2d4;
/// Actor slot `0x2dc` (takes a word).
const ACTOR_SLOT_2DC: u32 = 0x2dc;
/// Setting object whose byte switches the early return of the line on
/// (`0x011e05ec`).
const SETTING_BOOL_11E05EC: u32 = 0x011e_05ec;
/// Manager singleton the early return reports to (`0x011f11e0`).
const SAY_REPORT_MANAGER: u32 = 0x011f_11e0;
/// `00935f00`: cdecl, a form id and a word: when the reference is an actor
/// (virtual `+0xfc`), `004bc4a0(3)`. It is also the voice's played callback
/// (`008a29ba` pushes it for `00adc050`, message 0x3b), which runs when the
/// sound starts (`00ae9af0` from `00aed080`).
const SAY_CANCEL_FN: u32 = 0x0093_5f00;
/// Global `float` the cancel of a missing lip sync stores
/// (`0x011d951c`).
const SAY_COUNTDOWN: u32 = 0x011d_951c;
/// Settings object whose `float` is stored there (`0x011d32c4`).
const SETTING_11D32C4: u32 = 0x011d_32c4;
/// Face animation data slot `0x124` (takes the text at `0x01084d70`).
const FACE_ANIMATION_SLOT_124: u32 = 0x124;
/// String passed to face animation slot `0x124` (`0x01084d70`).
const FACE_ANIMATION_STRING_1084D70: u32 = 0x0108_4d70;
/// `0.2` (`float`) passed to the lip sync animation's start (`004d5930`).
const LIP_SYNC_START_FLOAT: u32 = 0x0101_df44;
/// `30.0` (`double`), the lip sync frame rate.
const LIP_SYNC_FRAME_RATE: u32 = 0x0101_db88;
/// `BSSoundHandle::SetPriority` (Xbox PDB).
/// `BSSoundHandle::SetMinMax` (Xbox PDB): the two distances.
/// `200.0` (`double`), added to the height of the sound position.
const SOUND_HEIGHT_OFFSET: u32 = 0x0101_79e0;
/// `LipSynchAnim` method `004d5a90`: the animation's length (`float`).
const LIP_SYNC_LENGTH: u32 = 0x004d_5a90;
/// `BSSoundHandle::PlayAfter` (Xbox PDB): thiscall on the handle, takes a
/// delay in milliseconds and a flag.
/// Settings object whose `float` is the seconds per unit of the line
/// (`0x011cd0bc`).
const SETTING_11CD0BC: u32 = 0x011c_d0bc;
/// `LipSynchAnim::~LipSynchAnim` (Xbox PDB): takes the delete flag.
/// Bytes of the actor: `+0x7c` and `+0x7d`.
const ACTOR_BYTE_7C: u32 = 0x7c;

// Typed from 008a20d0
#[allow(clippy::too_many_arguments)]
pub fn fn_008a20d0(
    e: &mut Engine,
    this: Ptr<Actor>,
    name: u32,
    out_sound: Ptr,
    arg_10: u32,
    arg_14: u32,
    arg_18: i32,
    arg_1c: u32,
    arg_20: u32,
    arg_24: Ptr<Actor>,
    flag_28: u8,
    flag_2c: u8,
    flag_30: u8,
    flag_34: u8,
    flag_38: u8,
) -> f32 {
    e.with_stack(8, |e, string_object| {
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_c0e0,
            crate::magic::lifecycle::construct(
                e,
                crate::word_as(string_object),
                crate::word_as(name)
            )
        );
        let result = e.with_stack(0x200, |e, buffer| {
            say_line(
                e,
                this,
                name,
                out_sound,
                [arg_10, arg_14, arg_1c, arg_20],
                arg_18,
                arg_24,
                [flag_28, flag_2c, flag_30, flag_34, flag_38],
                string_object.addr(),
                buffer.addr(),
            )
        });
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_37d0,
            crate::magic::lifecycle::destruct(e, crate::word_as(string_object))
        );
        result
    })
}

/// The body of [`fn_008a20d0`]; `string_object` is the string object built
/// from the name and `buffer` the 512-byte copy of the name.
#[allow(clippy::too_many_arguments)]
fn say_line(
    e: &mut Engine,
    this: Ptr<Actor>,
    name: u32,
    out_sound: Ptr,
    words: [u32; 4],
    arg_18: i32,
    other_actor: Ptr<Actor>,
    flags: [u8; 5],
    string_object: u32,
    buffer: u32,
) -> f32 {
    let [arg_10, arg_14, arg_1c, arg_20] = words;
    let [flag_28, flag_2c, flag_30, flag_34, flag_38] = flags;
    let player_addr = e.global::<u32>(PLAYER_CHARACTER);
    let zero: f64 = e.global(ZERO_DOUBLE);
    e.vcall(this.addr(), ACTOR_SLOT_2D4, &args![arg_10]);
    e.vcall(this.addr(), ACTOR_SLOT_2DC, &args![arg_14]);
    if name == 0
        || engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_3090,
            crate::cell_refs::components::tes_object_refr_get_dismembered(
                e,
                crate::word_as(this),
                1u32
            )
        )
        || engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_3090,
            crate::cell_refs::components::tes_object_refr_get_dismembered(
                e,
                crate::word_as(this),
                2u32
            )
        )
    {
        let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
        if typed_call!(
            FAMILY,
            0x0093_36c0,
            mobile_object::is_in_dialogue(e, this.cast())
        ) {
            typed_call!(
                FAMILY,
                0x0093_6ac0,
                mobile_object_dialogue::dialogue_done_callback(e, word_as(form_id), 1u8)
            );
        } else {
            typed_call!(
                FAMILY,
                0x0093_6a20,
                mobile_object_dialogue::say_to_call_back(e, word_as(form_id), 1u8)
            );
        }
        return 0.0;
    }
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_6d30,
        crate::crt::game_wrappers::strcpy_s(
            e,
            crate::word_as(buffer),
            0x200u32,
            crate::word_as(name)
        )
    );
    if this.is_null() || e.vcall(this.addr(), ACTOR_SLOT_1D0, &args![]).u32() == 0 {
        return 0.0;
    }
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_38a0,
        crate::game_update::tes_helpers::enter_lock(e, crate::word_as(SAY_LOCK), 0u32)
    );
    let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
    let mut lip_sync = e.vcall(acquire, ACQUIRE_OBJECT_SLOT_37C, &args![]).u32();
    typed_call!(
        FAMILY,
        0x0093_4250,
        mobile_object_dialogue::stop_current_dialogue(e, this.cast())
    );
    let is_flagged = e.vcall(this.addr(), ACTOR_SLOT_360, &args![]).u8();
    let mut lip_length = 0.0f32;
    let static_sound: u8 = if is_flagged != 0 { 1 } else { flag_2c };
    let mut face = 0u32;
    let near_player = if typed_call!(
        FAMILY,
        0x0093_3840,
        super::mobile_object::in_dialogue_with_player(e, word_as(this))
    )
    .into_ret()
    .bool()
    {
        true
    } else {
        let distance = f64::from(engine_core::typed_call!(
            crate::refr_3d::FAMILY,
            0x0057_23b0,
            crate::refr_3d::queries::tes_object_refr_get_distance_from_reference(
                e,
                crate::word_as(this),
                crate::word_as(player_addr),
                0u8,
                0u8
            )
        ));
        let limit = typed_call!(
            multibound::FAMILY,
            0x0043_d4d0,
            multibound::getters::setting_value(e, word_as(SETTING_INT_11CD378))
        )
        .into_ret()
        .u32();
        (e.mem.i32(limit) as f64) > distance
    };
    if near_player
        && (is_flagged == 0
            || typed_call!(
                game_update::FAMILY,
                0x004e_af60,
                game_update::readers::third_person(e, player_addr)
            )
            .into_ret()
            .bool())
    {
        face = typed_call!(
            FAMILY,
            0x008a_dcb0,
            actor_life_state::face_animation_data(e, this.cast())
        );
    }
    if lip_sync == 0 && this.addr() != player_addr {
        let mut other_branch = flag_34 == 0;
        if !other_branch {
            let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
            other_branch = e.vcall(acquire, ACQUIRE_OBJECT_SLOT_378, &args![]).bool();
        }
        if !other_branch {
            if engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x004d_5ad0,
                crate::cell_refs::reference_updates::test_string_copy_into(
                    e,
                    crate::word_as(string_object)
                )
            ) {
                let forced = flag_30 != 0 && {
                    let pointer = typed_call!(
                        game_update::FAMILY,
                        0x0040_8d60,
                        game_update::readers::setting_byte(e, SETTING_BOOL_11E05EC)
                    )
                    .into_ret()
                    .u32();
                    e.mem.u8(pointer) != 0
                };
                if forced {
                    let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
                    e.vcall(acquire, ACQUIRE_OBJECT_SLOT_370, &args![1u32]);
                    let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
                    e.vcall(acquire, ACQUIRE_OBJECT_SLOT_154, &args![1u32]);
                    let text =
                        typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, string_object));
                    engine_core::typed_call!(
                        crate::ai::FAMILY,
                        0x0090_5f30,
                        crate::ai::process_tasks::ni_pointer_invoke_scope_guard_begin(
                            e,
                            crate::word_as(SAY_REPORT_MANAGER),
                            crate::word_as(this),
                            crate::word_as(text)
                        )
                    );
                    engine_core::typed_call!(
                        crate::game_update::FAMILY,
                        0x0045_38c0,
                        crate::game_update::tes_helpers::leave_lock(e, crate::word_as(SAY_LOCK))
                    );
                    return 0.0;
                }
                lip_sync = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004d_52d0,
                    crate::cell_refs::methods::lip_synch_anim_load_from_file(
                        e,
                        crate::word_as(string_object)
                    )
                );
                if lip_sync == 0 {
                    let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
                    typed_call!(
                        FAMILY,
                        0x0093_5f00,
                        mobile_object_dialogue::say_cancel_callback(e, word_as(form_id), 0u32)
                    );
                    let countdown = float_setting(e, SETTING_11D32C4);
                    e.set_global(SAY_COUNTDOWN, countdown);
                }
                let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
                e.vcall(acquire, ACQUIRE_OBJECT_SLOT_370, &args![0u32]);
            }
        } else {
            let own_face = typed_call!(
                FAMILY,
                0x008a_dcb0,
                actor_life_state::face_animation_data(e, this.cast())
            );
            if own_face != 0 {
                e.vcall(
                    own_face,
                    FACE_ANIMATION_SLOT_124,
                    &args![FACE_ANIMATION_STRING_1084D70],
                );
            }
            let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
            if e.vcall(acquire, ACQUIRE_OBJECT_SLOT_378, &args![]).bool() {
                let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
                typed_call!(
                    FAMILY,
                    0x0093_5f00,
                    mobile_object_dialogue::say_cancel_callback(e, word_as(form_id), 0u32)
                );
                let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
                e.vcall(acquire, ACQUIRE_OBJECT_SLOT_374, &args![0u32]);
            }
        }
    }
    let animation = e.vcall(this.addr(), ACTOR_SLOT_1E4, &args![]).u32();
    if animation != 0 {
        if arg_1c != 0 || flag_38 != 0 {
            let mut flag_b = 1u32;
            if typed_call!(
                ai_queries::FAMILY,
                0x0049_3bb0,
                ai_queries::queries::byte_at_104(e, word_as(this))
            )
            .into_ret()
            .bool()
            {
                flag_b = 0;
            }
            let process = e.get(this, Actor::pCurrentProcess).addr();
            let held = e.vcall(process, PROCESS_SLOT_1D4, &args![]).u32();
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0060_0900,
                crate::forms::fields::tes_idle_manager_set_used_item(e, crate::word_as(held))
            );
            e.vcall(
                process,
                ACQUIRE_OBJECT_SLOT_44,
                &args![this, arg_1c, (arg_1c != 0) as u32 + 2, 0u32, flag_b, 1u32],
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0060_0900,
                crate::forms::fields::tes_idle_manager_set_used_item(e, 0u32)
            );
        }
        if !other_actor.is_null() && other_actor.addr() != this.addr() {
            let other = other_actor.addr();
            if e.vcall(other, ACTOR_SLOT_FC, &args![]).bool()
                || e.vcall(other, ACTOR_SLOT_100, &args![]).bool()
            {
                let mut flag_a = 1u32;
                if e.vcall(other, ACTOR_SLOT_100, &args![]).bool()
                    && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, other)) != 0
                {
                    let package = typed_call!(
                        ai_queries::FAMILY,
                        0x0093_44a0,
                        ai_queries::queries::current_package(e, other)
                    )
                    .into_ret()
                    .u32();
                    if package != 0
                        && typed_call!(
                            FAMILY,
                            0x005f_36f0,
                            super::movement::word_at_34(e, word_as(package))
                        )
                        .into_ret()
                        .u32()
                            != 0
                    {
                        flag_a = 0;
                    }
                    if arg_20 != 0 || flag_a != 0 {
                        let acquire =
                            typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, other));
                        e.vcall(
                            acquire,
                            ACQUIRE_OBJECT_SLOT_44,
                            &args![other, arg_20, (arg_20 != 0) as u32 + 2, 0u32, 1u32, 1u32],
                        );
                    }
                }
            }
        }
    }
    if lip_sync != 0 {
        let first = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, lip_sync));
        lip_length = to_float(x87_div(first as f64, e.global::<f64>(LIP_SYNC_FRAME_RATE)));
        let start: f32 = e.global(LIP_SYNC_START_FLOAT);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_5930,
            crate::cell_refs::reference_queries::test_combine(
                e,
                crate::word_as(lip_sync),
                crate::word_as(face),
                crate::word_as(start)
            )
        );
    }
    if flag_28 != 0 && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this)) != 0 {
        let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
        e.vcall(acquire, ACQUIRE_OBJECT_SLOT_2EC, &args![arg_10]);
    }
    let mut sound_flags = 0x104u32;
    if is_flagged == 0
        && (typed_call!(
            FAMILY,
            0x0088_0910,
            actor_core_values::container_changes_test(e, this.cast())
        ) != 0)
    {
        sound_flags |= 0x8_0000;
    }
    if static_sound == 0 {
        sound_flags |= 2;
    } else {
        sound_flags |= 1;
    }
    e.with_stack(12, |e, found_handle| {
        let audio = typed_call!(
            game_update::FAMILY,
            0x0045_3a70,
            game_update::readers::audio(e)
        )
        .into_ret()
        .u32();
        let found = engine_core::typed_call!(
            crate::audio::FAMILY,
            0x00ad_7480,
            crate::audio::bsaudio::bs_audio_get_sound_handle_by_filename(
                e,
                crate::word_as(audio),
                crate::word_as(found_handle),
                crate::word_as(buffer),
                crate::word_as(sound_flags),
                0u32
            )
        )
        .addr();
        typed_call!(
            extra_data::FAMILY,
            0x0041_8900,
            extra_data::access::sound_handle_copy(e, word_as(out_sound), word_as(found))
        );
        typed_call!(
            dispatch::FAMILY,
            0x0048_3710,
            dispatch::refs::nothing_1(e, word_as(found_handle))
        );
    });
    engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_9030,
        crate::bs_audio::handle::set_priority(
            e,
            crate::word_as(out_sound),
            crate::word_as(0x40u32)
        )
    );
    if static_sound == 0 {
        let position = e.vcall(this.addr(), ACTOR_SLOT_POSITION, &args![]).u32();
        let x = e.mem.u32(position);
        let y = e.mem.u32(position + 4);
        let z = e.mem.f32(position + 8);
        let maximum = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_90d0,
            crate::cell_refs::methods::tesobjectrefr_query_object_sound_range_max(e)
        );
        let minimum = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_90b0,
            crate::cell_refs::methods::tesobjectrefr_query_object_sound_range_min(e)
        );
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8be0,
            crate::bs_audio::handle::set_min_max(
                e,
                crate::word_as(out_sound),
                crate::word_as(minimum),
                crate::word_as(maximum)
            )
        );
        let raised = to_float(x87_add(z as f64, e.global::<f64>(SOUND_HEIGHT_OFFSET)));
        e.call(
            SOUND_HANDLE_SET_POSITION_XYZ,
            &args![out_sound, x, y, raised],
        );
        let node = e.vcall(this.addr(), ACTOR_SLOT_1D0, &args![]).u32();
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8f20,
            crate::bs_audio::handle::set_object_to_follow(
                e,
                crate::word_as(out_sound),
                crate::word_as(node)
            )
        );
    } else {
        let scale = float_setting(e, SETTING_STATIC_ATTENUATION) as f64;
        let value = x87_mul(scale, e.global::<f64>(HUNDRED));
        let attenuation = typed_call!(crt::FAMILY, 0x00ec_62c0, crt::math::ftol2_sse(e, value))
            .into_ret()
            .u32();
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_89b0,
            crate::bs_audio::handle::set_static_attenuation(
                e,
                crate::word_as(out_sound),
                crate::word_as(attenuation)
            )
        );
    }
    let manager = engine_core::typed_call!(
        crate::audio::FAMILY,
        0x00ad_9060,
        crate::audio::bsaudiomanager::bs_audio_manager_q_instance(e)
    )
    .addr();
    let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
    let first = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, out_sound));
    // 008a29ae..008a29cb: the form id, `PUSH 0x935f00`, the sound id. Not
    // `SayToCallBack` (`00936a20`): as the played callback it would end the
    // line the moment its voice starts.
    engine_core::typed_call!(
        crate::audio::FAMILY,
        0x00ad_c050,
        crate::audio::bsaudiomanager::fn_00adc050(
            e,
            crate::word_as(manager),
            crate::word_as(first),
            crate::word_as(SAY_CANCEL_FN),
            crate::word_as(form_id)
        )
    );
    let result: f32;
    if lip_sync != 0 {
        let length = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_5a90,
            crate::cell_refs::run_004d5930::fn_004d5a90(e, crate::word_as(lip_sync))
        ))
        .f64();
        let base = typed_call!(FAMILY, 0x008a_2d20, fn_008a2d20(e))
            .into_ret()
            .f32() as f64;
        let milliseconds = to_float(x87_mul(
            x87_add(base, length),
            e.global::<f64>(THOUSAND_DOUBLE),
        ));
        let delay = typed_call!(
            crt::FAMILY,
            0x00ec_62c0,
            crt::math::ftol2_sse(e, milliseconds as f64)
        )
        .into_ret()
        .u32();
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8870,
            crate::bs_audio::handle::play_after(
                e,
                crate::word_as(out_sound),
                crate::word_as(delay),
                crate::word_as(0u32)
            )
        );
        let length = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_5a90,
            crate::cell_refs::run_004d5930::fn_004d5a90(e, crate::word_as(lip_sync))
        ))
        .f64();
        let mut total = to_float(x87_add(
            typed_call!(FAMILY, 0x008a_2d20, fn_008a2d20(e))
                .into_ret()
                .f32() as f64,
            length,
        ));
        if lip_length as f64 > zero {
            total = to_float(x87_add(total as f64, lip_length as f64));
        } else if engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ad_8b30, crate::bs_audio::handle::get_duration(e,crate::word_as(out_sound)); registers out_sound).u32() != 0 {
            let duration = engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ad_8b30, crate::bs_audio::handle::get_duration(e,crate::word_as(out_sound)); registers out_sound).u32() as i32;
            total = to_float(x87_add(
                x87_div(duration as f64, e.global::<f64>(THOUSAND_DOUBLE)),
                total as f64,
            ));
        } else {
            let per_unit = float_setting(e, SETTING_11CD0BC) as f64;
            total = to_float(x87_add(x87_mul(per_unit, arg_18 as f64), total as f64));
        }
        result = total;
        if e.vcall(this.addr(), ACTOR_SLOT_21C_TEST, &args![]).bool() {
            let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
            let animation_time = f64::from(engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_3700,
                crate::cell_refs::tes::fn_00453700(e, crate::word_as(animation))
            ));
            let value = x87_add(
                x87_mul(animation_time, e.global::<f64>(THOUSAND_DOUBLE)),
                milliseconds as f64,
            );
            let [b0, b1, b2, b3, ..] = fistp_chop64(value).to_le_bytes();
            let word = u32::from_le_bytes([b0, b1, b2, b3]);
            e.vcall(acquire, ACQUIRE_OBJECT_SLOT_74C, &args![word]);
            let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
            e.vcall(acquire, ACQUIRE_OBJECT_SLOT_744, &args![lip_sync]);
        }
    } else {
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8870,
            crate::bs_audio::handle::play_after(
                e,
                crate::word_as(out_sound),
                crate::word_as(1u32),
                crate::word_as(0u32)
            )
        );
        let per_unit = float_setting(e, SETTING_11CD0BC) as f64;
        result = to_float(x87_mul(per_unit, arg_18 as f64));
    }
    if e.mem.u8(this.addr() + 0x7d) != 0 {
        e.mem.set_u8(this.addr() + ACTOR_BYTE_7C, 0);
    }
    let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
    let handle_words = sound_handle_words(e, out_sound.addr());
    e.vcall(
        acquire,
        PROCESS_SLOT_490,
        &args![0u32, handle_words[0], handle_words[1], handle_words[2]],
    );
    if lip_sync != 0 {
        let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
        if lip_sync != e.vcall(acquire, ACQUIRE_OBJECT_SLOT_748, &args![]).u32() {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x004d_5850,
                crate::cell_refs::destroy::lip_synch_anim_scalar_deleting_destructor(
                    e,
                    crate::word_as(lip_sync),
                    1u32
                )
            );
        }
        let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
        e.vcall(acquire, ACQUIRE_OBJECT_SLOT_380, &args![0u32]);
        let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
        e.vcall(acquire, ACQUIRE_OBJECT_SLOT_370, &args![0u32]);
    }
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_38c0,
        crate::game_update::tes_helpers::leave_lock(e, crate::word_as(SAY_LOCK))
    );
    result
}
layout! {
    /// `HitData` (Xbox PDB), `0x64` bytes in the PDB (the PC allocation size has
    /// not been checked). Only the fields `Actor::HitMe` uses are listed; the
    /// offsets are the PDB's, which the PC code agrees with. `kHitLocation`
    /// (`+0x38`) and `kHitDirection` (`+0x44`) are vectors of three `float`s
    /// read by address.
    pub struct HitData: 0x64 {
        0x00 pAggressor: Ptr,
        0x04 pTarget: Ptr,
        0x08 pSourceRef: Ptr,
        0x0C eAttackSkill: u32,
        0x10 eDamageLimb: i32,
        0x14 fHealthDamage: f32,
        0x18 fTotalDamage: f32,
        0x1C fFatigueDamage: f32,
        0x20 fTargetedLimbDamage: f32,
        0x24 fPercentBlocked: f32,
        0x28 fArmorDamage: f32,
        0x30 pWeapon: Ptr,
        0x50 pCriticalEffect: Ptr,
        0x54 pVATSCommand: Ptr,
        0x58 uiFlags: u32,
    }
}

/// Size of the stack frame `Actor::HitMe` keeps its structure locals in; the
/// translation lays them out at the offsets the code uses (`HIT_ME_FRAME_EBP`
/// stands for `EBP`).
const HIT_ME_FRAME_SIZE: u32 = 0x700;
/// Offset of `EBP` in the emulated frame of `Actor::HitMe`.
const HIT_ME_FRAME_EBP: u32 = 0x640;

/// The locals of `Actor::HitMe` that live across its sections. The names
/// say what the code does with them; the comments give the offsets below
/// `EBP` the code keeps them at.
struct HitMe {
    this: Ptr<Actor>,
    hit: Ptr<HitData>,
    kind: i32,
    player: u32,
    ebp: u32,
    moved: bool,
    flag_1a: bool,
    arrows: u32,
    weapon_type: u16,
    crippled: bool,
    kind_one: bool,
    flag_63: bool,
    flag_64: bool,
    health: f32,
    fatigue: f32,
    total: f32,
    blocked: f32,
    not_fleeing: bool,
    dead: bool,
    limb: i32,
    cripple_roll: bool,
    torso_hit: bool,
}

impl HitMe {
    fn aggressor(&self, e: &Engine) -> u32 {
        e.get(self.hit, HitData::pAggressor).addr()
    }
    fn weapon(&self, e: &Engine) -> u32 {
        e.get(self.hit, HitData::pWeapon).addr()
    }
    fn source(&self, e: &Engine) -> u32 {
        e.get(self.hit, HitData::pSourceRef).addr()
    }
    fn flags(&self, e: &Engine) -> u32 {
        e.get(self.hit, HitData::uiFlags)
    }
    /// The address of the local at `EBP + offset`.
    fn local(&self, offset: i32) -> u32 {
        self.ebp.wrapping_add(offset as u32)
    }
}

/// Process slot `0x4c4` (`MiddleHighProcess::GetFurnitureMarkerID`, Xbox PDB).
const PROCESS_SLOT_4C4: u32 = 0x4c4;
/// Process slot `0x20c`: what the actor is sitting on (a package).
const PROCESS_SLOT_20C: u32 = 0x20c;
/// `MiddleHighProcess::KnockExplosion` (Xbox PDB), process slot `0x418`:
/// the actor, a position (three words) and a speed.
const PROCESS_SLOT_KNOCK_EXPLOSION: u32 = 0x418;
/// `HighProcess::GetWeaponLastPos` (Xbox PDB), process slot `0x460`.
const PROCESS_SLOT_WEAPON_LAST_POS: u32 = 0x460;
/// `MiddleHighProcess::GetSitSleepState` (Xbox PDB), process slot `0x4bc`.
const PROCESS_SLOT_4BC: u32 = 0x4bc;
/// `MiddleHighProcess::ShouldCheckFlare` (Xbox PDB), process slot `0x5c8`:
/// two words.
const PROCESS_SLOT_5C8: u32 = 0x5c8;
/// `HighProcess::SetCurrentProcessIdle` (Xbox PDB), process slot `0x71c`.
const PROCESS_SLOT_SET_IDLE: u32 = 0x71c;
/// `HighProcess::GetAnimActionAnimSeq` (Xbox PDB), process slot `0x3e8`.
const PROCESS_SLOT_3E8: u32 = 0x3e8;
/// `MiddleHighProcess::GetCharController` (Xbox PDB), process slot `0x28c`.
const PROCESS_SLOT_CHAR_CONTROLLER: u32 = 0x28c;
/// Table of `u16` per limb number (`0x01196dac`, stride 4).
const LIMB_WORD_TABLE: u32 = 0x0119_6dac;
/// Global pointer to the default weapon form (`0x011ca278`).
const DEFAULT_WEAPON_FORM: u32 = 0x011c_a278;
/// `"%s %s"` (`0x01012058`).
const HIT_MESSAGE_FORMAT: u32 = 0x0101_2058;
/// The string the hit message uses as its icon text (`0x01011584`).
const HIT_MESSAGE_TEXT: u32 = 0x0101_1584;
/// The sound path of the hit message (`0x0103a830`).
const HIT_MESSAGE_SOUND: u32 = 0x0103_a830;
/// Setting holding the first hit message word (`0x011d3240`).
const SETTING_HIT_MESSAGE_A: u32 = 0x011d_3240;
/// Setting holding the second hit message word (`0x011d502c`).
const SETTING_HIT_MESSAGE_B: u32 = 0x011d_502c;
/// `00406d00`: cdecl `snprintf`-style formatter: the buffer, its size, the
/// format and the arguments.
const FORMAT_STRING_406D00: u32 = 0x0040_6d00;
/// The debug line format for the health and fatigue damage (`0x01084c68`).
const HIT_DEBUG_FORMAT: u32 = 0x0108_4c68;
/// The error line printed when the player has no animation (`0x01084bb8`).
const NO_ANIMATION_FORMAT: u32 = 0x0108_4bb8;
/// Offset of the magic caster sub-object in an actor.
const MAGIC_CASTER_OFFSET: u32 = 0x88;
/// Magic caster slot `0x40`: sets the spell's magic item.
const MAGIC_CASTER_SLOT_SET_SPELL: u32 = 0x40;
/// Actor slot `0x338`: applies the health and fatigue damage and returns
/// whether it kills (`fn_0089d6f0`).
const ACTOR_SLOT_APPLY_DAMAGE: u32 = 0x338;
/// Actor slot `0x3ac`: damages a limb.
const ACTOR_SLOT_DAMAGE_LIMB: u32 = 0x3ac;
/// `Actor::DamageEquipment` (Xbox PDB), actor slot `0x3c8`.
const ACTOR_SLOT_DAMAGE_EQUIPMENT: u32 = 0x3c8;
/// `Actor::HitMe_ov2` (Xbox PDB), actor slot `0x478`.
const ACTOR_SLOT_HIT_ME_OV2: u32 = 0x478;
/// Actor slot `0x4bc` (`fn_008987f0`): the actor and a number.
const ACTOR_SLOT_HIT_NOTICE: u32 = 0x4bc;
/// Reference slot `0x220`.
const REFERENCE_SLOT_220: u32 = 0x220;
/// Reference slot `0x224`.
const REFERENCE_SLOT_224: u32 = 0x224;
/// Reference slot `0x168`.
const REFERENCE_SLOT_168: u32 = 0x168;
/// The id of the form `Actor::HitMe` looks up (`0x1768d7`).
const FORM_ID_1768D7: u32 = 0x0017_68d7;
/// Setting byte that suppresses the critical effect cast (`0x011df7f8`).
const SETTING_SKIP_CRITICAL_EFFECT: u32 = 0x011d_f7f8;
/// `009ac9c0`: cdecl, creates a reference (sixteen words).
const CREATE_REFERENCE_AT: u32 = 0x009a_c9c0;
/// Setting (`0x011d0334`) multiplying the targeted limb damage when the kind
/// is 2.
const SETTING_KIND_TWO_SCALE: u32 = 0x011d_0334;
/// Setting integer (`0x011cf308`): percent chance of a torso hit crippling.
const SETTING_LIMB_CHANCE_A: u32 = 0x011c_f308;
/// Setting integer (`0x011ce0fc`): percent chance of dropping the weapon.
const SETTING_TORSO_CHANCE: u32 = 0x011c_e0fc;
/// `BGSBodyPartData::GetBodyPart` (Xbox PDB): thiscall on the data, takes a
/// number.
const BODY_PART_DATA_GET_BODY_PART: u32 = 0x005e_50f0;
/// `0.01` (`double`).
const ONE_HUNDREDTH: u32 = 0x0101_6408;
/// Actor base form slot `0x180`: the body part data.
const BASE_FORM_SLOT_BODY_PART_DATA: u32 = 0x180;
/// `00646cb0`: thiscall test on a form.
const EQUIPMENT_TEST_646CB0: u32 = 0x0064_6cb0;
/// Setting byte (`0x011df760`) that enables the crippled-limb idle.
const SETTING_CRIPPLE_IDLE: u32 = 0x011d_f760;
/// The idle manager pointer (`0x011cb6a0`).
const IDLE_MANAGER: u32 = 0x011c_b6a0;
/// `TESIdleManager::GetIdleToPlay` (Xbox PDB): thiscall on the manager, takes
/// the actor and a reference.
const IDLE_MANAGER_GET_IDLE_TO_PLAY: u32 = 0x0060_0950;
/// `Animation::SpecialIdleWorking` (Xbox PDB): takes the idle.
const ANIMATION_SPECIAL_IDLE_WORKING: u32 = 0x0049_8d30;
/// `00497f20`: thiscall on the animation, starts an idle (the idle, the
/// actor, the section and a number).
/// The VATS singleton (`0x011f2250`).
const VATS_SINGLETON: u32 = 0x011f_2250;
/// Setting (`0x011cf5a0`): the health ratio above which a hit staggers.
const SETTING_STAGGER_RATIO: u32 = 0x011c_f5a0;
/// Setting (`0x011cee30`): the chance of a stagger.
const SETTING_STAGGER_CHANCE: u32 = 0x011c_ee30;
/// `009a6ae0`: cdecl, takes the actor, the aggressor and a flag.
/// The debug line for a stunning hit (`0x01084b7c`).
const STUN_DEBUG_FORMAT: u32 = 0x0108_4b7c;
/// The global the rumble object is read from (`0x011dea0c`).
const CONTROLS_HOLDER: u32 = 0x011d_ea0c;
/// `Controls::Rumble` (Xbox PDB): thiscall with seven words.
/// `TESImageSpaceModifier::GetGetHit` (Xbox PDB), no arguments.
const IMAGE_SPACE_GET_HIT: u32 = 0x005d_2860;
/// `ImageSpaceModifierInstanceForm::Trigger` (Xbox PDB), cdecl: the modifier,
/// the strength and a node.
/// Setting (`0x011cf834`): the strength of the hit screen effect.
const SETTING_BLOCK_SCREEN_EFFECT: u32 = 0x011c_f834;
/// Rumble time setting for a blocked hit on the player (`0x011cfeac`).
const SETTING_BLOCKED_RUMBLE_TIME: u32 = 0x011c_feac;
/// Rumble pulse setting for a blocked hit on the player (`0x011d0078`).
const SETTING_BLOCKED_RUMBLE_PULSE: u32 = 0x011d_0078;
/// Rumble time setting for a blocked hit by the player (`0x011d0988`).
const SETTING_BLOCK_RUMBLE_TIME_OUT: u32 = 0x011d_0988;
/// Rumble pulse setting for a blocked hit by the player (`0x011d1008`).
const SETTING_BLOCK_RUMBLE_PULSE_OUT: u32 = 0x011d_1008;
/// Rumble time setting for a hit on the player (`0x011d0acc`).
const SETTING_HIT_RUMBLE_TIME: u32 = 0x011d_0acc;
/// Rumble pulse setting for a hit on the player (`0x011d1374`).
const SETTING_HIT_RUMBLE_PULSE: u32 = 0x011d_1374;
/// Rumble time setting for a hit by the player (`0x011d067c`).
const SETTING_HIT_OUT_RUMBLE_TIME: u32 = 0x011d_067c;
/// Rumble pulse setting for a hit by the player (`0x011d0b30`).
const SETTING_HIT_OUT_RUMBLE_PULSE: u32 = 0x011d_0b30;
/// `0088e8d0`: thiscall on the hit actor, takes the damage and the hit data.
/// Setting (`0x011cf5ac`): the largest knockback speed.
const SETTING_KNOCKBACK_CAP: u32 = 0x011c_f5ac;
/// Setting (`0x011cfbd8`): the velocity modifier of the knockback.
const SETTING_VELOCITY_MODIFIER: u32 = 0x011c_fbd8;
/// `bhkCharacterController::SetVelocityModifier` (Xbox PDB): a vector and a
/// `float`.
const CHARACTER_SET_VELOCITY_MODIFIER: u32 = 0x00c6_d4d0;
/// `004a3c20`: thiscall, constructs a structure.
const OBJECT_CONSTRUCT_4A3C20: u32 = 0x004a_3c20;
/// Slot `0xc8` of the ragdoll controller's pick object.
const PICK_SLOT_C8: u32 = 0xc8;
/// `bhkPickData::GethkRigidBody` (Xbox PDB).
/// `0062aea0`: thiscall, constructs a structure.
/// `GetTickCount` (the import slot).
const IMPORT_GET_TICK_COUNT: u32 = 0x00fd_f060;
/// Deadline (a tick count) before which the combat dialogue is not started
/// again (`0x011df684`).
const HIT_BARK_DEADLINE: u32 = 0x011d_f684;
/// Setting (`0x011df70c`): the upper delay in seconds.
const SETTING_BARK_DELAY_UPPER: u32 = 0x011d_f70c;
/// Setting (`0x011df73c`): the lower delay in seconds.
const SETTING_BARK_DELAY_LOWER: u32 = 0x011d_f73c;

// Typed from 0089a760
pub fn actor_hit_me(e: &mut Engine, this: Ptr<Actor>, hit: Ptr<HitData>, kind: u8) {
    e.with_stack(HIT_ME_FRAME_SIZE, |e, frame| {
        let mut s = HitMe {
            this,
            hit,
            kind: kind as i8 as i32,
            player: e.global(PLAYER_CHARACTER),
            ebp: frame.addr() + HIT_ME_FRAME_EBP,
            moved: false,
            flag_1a: false,
            arrows: 0,
            weapon_type: 1,
            crippled: false,
            kind_one: false,
            flag_63: false,
            flag_64: false,
            health: 0.0,
            fatigue: 0.0,
            total: 0.0,
            blocked: 0.0,
            not_fleeing: false,
            dead: false,
            limb: -1,
            cripple_roll: false,
            torso_hit: false,
        };
        hit_me_body(e, &mut s);
    });
}

/// The sections of `Actor::HitMe` in order; every `return` of a section that
/// returns `false` is a jump to the end of the function (`0089d4fa`).
fn hit_me_body(e: &mut Engine, s: &mut HitMe) {
    if !hit_me_start(e, s) {
        return;
    }
    hit_me_report_attack(e, s);
    hit_me_damage_values(e, s);
    hit_me_damage(e, s);
    hit_me_reactions(e, s);
    hit_me_finish(e, s);
}

/// `0089a7a1`..`0089aafb`: the guards, the arrows, the weapon type and the
/// first statistics call. Returns `false` when the function ends here.
fn hit_me_start(e: &mut Engine, s: &mut HitMe) -> bool {
    let this = s.this;
    let hit = s.hit;
    if e.get(this, Actor::pCurrentProcess).addr() == 0 {
        return false;
    }
    typed_call!(
        FAMILY,
        0x008a_5300,
        actor_alert::process_slot_778(e, word_as(this))
    );
    if hit.is_null() {
        return false;
    }
    if typed_call!(
        FAMILY,
        0x008c_7aa0,
        super::actor_update::thread_is_special(e)
    )
    .into_ret()
    .bool()
    {
        let queue = typed_call!(FAMILY, 0x0045_37b0, super::actor_update::current_object(e))
            .into_ret()
            .u32();
        engine_core::typed_call!(
            crate::task_queue::FAMILY,
            0x0087_ae10,
            crate::task_queue::interface::fn_0087ae10(
                e,
                crate::word_as(queue),
                crate::word_as(this),
                crate::word_as(hit)
            )
        );
        return false;
    }
    if e.vcall(this.addr(), ACTOR_SLOT_360, &args![]).bool()
        && e.get(hit, HitData::eDamageLimb) == 0xe
    {
        return false;
    }
    if e.vcall(this.addr(), ACTOR_SLOT_360, &args![]).bool() {
        // The names of the aggressor and the weapon are looked up, but the
        // code never uses them.
        let aggressor = s.aggressor(e);
        if aggressor != 0 {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_d520,
                crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(aggressor))
            );
        }
        let weapon = s.weapon(e);
        if weapon != 0 {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0040_8da0,
                crate::cell_refs::methods::mapmarkerdata_get_offset(
                    e,
                    crate::word_as(weapon + 0x30)
                )
            );
        }
    }
    s.arrows = e.vcall(this.addr(), ACTOR_SLOT_214, &args![]).u32();
    if e.vcall(this.addr(), ACTOR_SLOT_214, &args![]).u32() != 0 {
        let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
        if e.vcall(acquire, PROCESS_SLOT_4C4, &args![]).u32() > 0x14 {
            let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
            let sitting_on = e.vcall(acquire, PROCESS_SLOT_20C, &args![]).u32();
            if sitting_on == 0
                || typed_call!(
                    ai_queries::FAMILY,
                    0x0041_ca90,
                    ai_queries::queries::package_type(e, sitting_on)
                )
                .into_ret()
                .u32()
                    != 0x1a
            {
                if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this)) != 0 {
                    let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
                    if e.vcall(acquire, PROCESS_SLOT_4C8, &args![]).u32() != 0 {
                        let first =
                            typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
                        let second =
                            typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
                        let index = e.vcall(first, PROCESS_SLOT_4D0, &args![]).u32();
                        let furniture = e.vcall(second, PROCESS_SLOT_4C8, &args![]).u32();
                        engine_core::typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0056_8020,
                            crate::cell_refs::object_refr_p2::tes_object_refr_set_marker_used(
                                e,
                                crate::word_as(furniture),
                                crate::word_as(index),
                                crate::word_as(0u32)
                            )
                        );
                    }
                }
                typed_call!(
                    FAMILY,
                    0x0093_1fb0,
                    mobile_object::set_chase_bip(e, word_as(this), 0u8)
                );
                typed_call!(
                    FAMILY,
                    0x0088_d640,
                    actor_p2_equip::get_out_of_furniture_quick(e, word_as(this))
                );
                let mut who = this.addr();
                if s.aggressor(e) != 0 {
                    who = s.aggressor(e);
                }
                let position = e.vcall(who, ACTOR_SLOT_POSITION, &args![]).u32();
                let [x, y, z] = read_words3(e, position);
                let process = e.get(this, Actor::pCurrentProcess).addr();
                e.vcall(
                    process,
                    PROCESS_SLOT_KNOCK_EXPLOSION,
                    &args![this, x, y, z, 1.0f32],
                );
                s.moved = true;
            }
        }
    }
    let aggressor = s.aggressor(e);
    if aggressor != 0 {
        typed_call!(
            FAMILY,
            0x008a_5230,
            actor_alert::process_slot_784(e, word_as(aggressor))
        );
        typed_call!(
            FAMILY,
            0x008a_51f0,
            actor_alert::process_slot_780(e, word_as(aggressor), word_as(hit))
        );
    }
    typed_call!(
        FAMILY,
        0x008a_52c0,
        actor_alert::process_slot_774(e, word_as(this), word_as(hit))
    );
    s.weapon_type = 1;
    let weapon = s.weapon(e);
    if weapon != 0 {
        s.weapon_type = (engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_6390,
            crate::cell_refs::methods::modelloader_get_current_weapon(e, crate::word_as(weapon))
        ))
        .u16())
        .wrapping_add(1);
        if typed_call!(
            FAMILY,
            0x008d_85e0,
            super::actor_steps::word_15c(e, word_as(weapon))
        )
        .into_ret()
        .u32()
            == 0x2d
        {
            s.flag_1a = true;
        }
    } else if s.flags(e) & 0x2000 == 0 {
        s.flag_1a = true;
    }
    let flagged = s.flags(e) & 4 != 0;
    if s.aggressor(e) == s.player
        && !e.vcall(this.addr(), ACTOR_SLOT_22C, &args![0u32]).bool()
        && flagged
        && !typed_call!(
            FAMILY,
            0x0056_6950,
            super::movement::force_next_update(e, word_as(this))
        )
        .into_ret()
        .bool()
    {
        let mut base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
        if typed_call!(
            cell_refs::FAMILY,
            0x0056_af40,
            cell_refs::refr_members::leveled_or_templated(e, word_as(this))
        )
        .into_ret()
        .bool()
        {
            let extra = engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x005d_43c0,
                crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                    e,
                    crate::word_as(this)
                )
            );
            base = typed_call!(
                extra_data::FAMILY,
                0x0042_1720,
                extra_data::followers::leveled_creature_word(e, extra)
            )
            .into_ret()
            .u32();
        }
        let limb_word = limb_word(e, hit);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005f_5950,
            crate::forms::challenge::count_event(
                e,
                crate::word_as(3u32),
                crate::word_as(1u32),
                crate::word_as(base),
                crate::word_as(weapon),
                crate::word_as(limb_word),
                crate::word_as(1u32),
                crate::word_as(u32::from(s.weapon_type))
            )
        );
    }
    true
}

/// Reads three words at `address`.
fn read_words3(e: &Engine, address: u32) -> [u32; 3] {
    [
        e.mem.u32(address),
        e.mem.u32(address + 4),
        e.mem.u32(address + 8),
    ]
}

/// The `u16` of the limb table for the hit's damage limb.
fn limb_word(e: &Engine, hit: Ptr<HitData>) -> u32 {
    let limb = e.get(hit, HitData::eDamageLimb);
    u32::from(
        e.mem
            .u16(LIMB_WORD_TABLE.wrapping_add((limb as u32).wrapping_mul(4))),
    )
}

/// The ammo's script effect in [`hit_me_report_attack`] (`0x89ABDC` to `0x89AC5B`: the weapon's
/// current ammo, its script, `005ac340`). JIP LN NVSE's G119 (`RunAmmoImpactScriptHook`, a fix)
/// replaces that span: the seam is asked with the hit and the actor hit, and an answer means it
/// ran JIP's (the projectile's own ammo's script). With the word's `FIXES` bit clear: one load,
/// false (the exe's calls).
#[inline]
fn ammo_impact_script_seam(e: &mut Engine, hit: Ptr<HitData>, this: Ptr<Actor>) -> bool {
    e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0
        && e.site(0x0089_abdc, &[hit.addr(), this.addr()]).is_some()
}

/// The worn armour's damage in [`actor_hit_me`] (`0x89D2FF` to `0x89D362`: the actor's virtual
/// `0x3C8` with the item and the hit's armour damage, then the item's entry deleted). JIP LN
/// NVSE's G99 (`DoHitArmorDamageHook`, JIP's own) replaces that span: the seam is asked with the
/// actor, the item and the hit, and an answer means JIP's ran (the damage capped by
/// `SetDamageToArmorMaxPercent`, the entry deleted). With the word's `INSTALLED` bit clear: one
/// load, false (the exe's calls).
#[inline]
fn armor_damage_seam(e: &mut Engine, this: Ptr<Actor>, item: u32, hit: Ptr<HitData>) -> bool {
    e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0
        && e.site(0x0089_d2ff, &[this.addr(), item, hit.addr()])
            .is_some()
}

/// `0089d26f`..`0089d362`: the worn armour's damage. For an actor not protected (virtual `0x22C`
/// with 0) whose hit does armour damage (more than 0) and that passes virtual `0x360`, a random
/// worn armour (the head's first for limbs 1 and 2) takes the hit's armour damage (virtual
/// `0x3C8`) and its entry is deleted; [`armor_damage_seam`] may do that part instead.
fn hit_me_armor_damage(e: &mut Engine, this: Ptr<Actor>, hit: Ptr<HitData>, zero: f64) {
    if !e.vcall(this.addr(), ACTOR_SLOT_22C, &args![0u32]).bool()
        && e.get(hit, HitData::fArmorDamage) as f64 > zero
        && e.vcall(this.addr(), ACTOR_SLOT_360, &args![]).bool()
    {
        let limb = e.get(hit, HitData::eDamageLimb);
        let prefer_head = limb == 1 || limb == 2;
        let item = typed_call!(
            FAMILY,
            0x0089_d8b0,
            actor_get_random_worn_armor(e, this, u8::from(prefer_head))
        )
        .into_ret()
        .u32();
        damage_worn_armor(e, this, item, hit);
    }
}

/// `0089d2f6`..`0089d362`: with an armour entry, it takes the hit's armour damage (virtual
/// `0x3C8`) and the entry is deleted, unless [`armor_damage_seam`] did that (JIP's G99).
fn damage_worn_armor(e: &mut Engine, this: Ptr<Actor>, item: u32, hit: Ptr<HitData>) {
    if item != 0 && !armor_damage_seam(e, this, item, hit) {
        let damage = e.get(hit, HitData::fArmorDamage);
        e.vcall(
            this.addr(),
            ACTOR_SLOT_DAMAGE_EQUIPMENT,
            &args![item, damage, 0u32],
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_59e0,
            crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_12(
                e,
                crate::word_as(item),
                1u32
            )
        );
    }
}

/// `0089aafe`..`0089ac5b`: the script action flags of the aggressor and the
/// weapon, and the script effect of the ammo.
fn hit_me_report_attack(e: &mut Engine, s: &mut HitMe) {
    let this = s.this;
    let hit = s.hit;
    let aggressor = s.aggressor(e);
    let extra = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(this))
    );
    e.call(SCRIPT_SET_ACTION_FLAG, &args![aggressor, extra, 0x80u32]);
    let weapon = s.weapon(e);
    if weapon != 0 {
        let extra = engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(this)
            )
        );
        e.call(SCRIPT_SET_ACTION_FLAG, &args![weapon, extra, 0x100u32]);
        if aggressor != 0
            && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, aggressor)) != 0
            && typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, weapon + 0x68)) != 0
        {
            let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, aggressor));
            let entry = e
                .vcall(acquire, PROCESS_SLOT_CURRENT_WEAPON, &args![])
                .u32();
            if entry != 0 && typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, entry)) != 0
            {
                let first = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, entry));
                let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, first));
                if e.mem.u32(slot) != 0 {
                    let first = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, entry));
                    let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, first));
                    let value = e.mem.u32(slot);
                    let target = e.get(hit, HitData::pTarget).addr();
                    e.call(SCRIPT_SET_ACTION_FLAG, &args![target, value, 0x80u32]);
                }
            }
        }
        let ammo = if ammo_impact_script_seam(e, hit, this) {
            0
        } else {
            e.call(WEAPON_GET_CURRENT_AMMO, &args![weapon, aggressor])
                .u32()
        };
        if ammo != 0 {
            let ammo = e
                .call(WEAPON_GET_CURRENT_AMMO, &args![weapon, aggressor])
                .u32();
            let effect = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, ammo + 0x9c));
            if effect != 0 {
                let ammo = e
                    .call(WEAPON_GET_CURRENT_AMMO, &args![weapon, aggressor])
                    .u32();
                let effect =
                    typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, ammo + 0x9c));
                typed_call!(
                    scripts::FAMILY,
                    0x005a_c340,
                    scripts::run::run_effect_start(
                        e,
                        word_as(effect),
                        word_as(this),
                        word_as(0u32)
                    )
                );
            }
        }
    } else {
        let extra = engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(this)
            )
        );
        let default_weapon = e.global::<u32>(DEFAULT_WEAPON_FORM);
        e.call(
            SCRIPT_SET_ACTION_FLAG,
            &args![default_weapon, extra, 0x100u32],
        );
    }
}

/// `0089ac5b`..`0089ae19`: reads the damage values from the hit and prints the
/// player's hit message.
fn hit_me_damage_values(e: &mut Engine, s: &mut HitMe) {
    let this = s.this;
    let hit = s.hit;
    s.crippled = false;
    e.mem.set_u8(this.addr() + 0x1b1, 0);
    s.kind_one = false;
    s.flag_63 = false;
    s.flag_64 = false;
    s.health = e.get(hit, HitData::fHealthDamage);
    s.fatigue = e.get(hit, HitData::fFatigueDamage);
    s.total = e.get(hit, HitData::fTotalDamage);
    s.blocked = e.get(hit, HitData::fPercentBlocked);
    let aggressor = s.aggressor(e);
    if aggressor != 0
        && e.vcall(aggressor, ACTOR_SLOT_360, &args![]).bool()
        && engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0058_cba0,
            crate::forms::methods::hit_me_get_offset(e, crate::word_as(hit), 4u32)
        )
        && !e.vcall(this.addr(), ACTOR_SLOT_22C, &args![0u32]).bool()
        && !e.vcall(this.addr(), ACTOR_SLOT_360, &args![]).bool()
    {
        let word = if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0058_cba0,
            crate::forms::methods::hit_me_get_offset(e, crate::word_as(hit), 0x400u32)
        ) {
            typed_call!(
                game_update::FAMILY,
                0x0040_3df0,
                game_update::readers::setting_string(e, SETTING_HIT_MESSAGE_A)
            )
            .into_ret()
            .u32()
        } else {
            typed_call!(
                game_update::FAMILY,
                0x0040_3df0,
                game_update::readers::setting_string(e, SETTING_HIT_MESSAGE_B)
            )
            .into_ret()
            .u32()
        };
        let name = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_d520,
            crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(this))
        );
        e.with_stack(0x1f4, |e, text| {
            e.call(
                FORMAT_STRING_406D00,
                &args![text, 0x1f4u32, HIT_MESSAGE_FORMAT, word, name],
            );
            // A `BSString` local (8 bytes: the text, its length and capacity, `0040c0e0`).
            e.with_stack(8, |e, message| {
                engine_core::typed_call!(
                    crate::magic::FAMILY,
                    0x0040_c0e0,
                    crate::magic::lifecycle::construct(
                        e,
                        crate::word_as(message),
                        crate::word_as(HIT_MESSAGE_TEXT)
                    )
                );
                let characters =
                    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, message));
                let two: f32 = e.global(DETECTION_FLOAT_TWO);
                e.call(
                    SHOW_MESSAGE,
                    &args![text, 1u32, HIT_MESSAGE_SOUND, characters, two, 0u32],
                );
                engine_core::typed_call!(
                    crate::magic::FAMILY,
                    0x0040_37d0,
                    crate::magic::lifecycle::destruct(e, crate::word_as(message))
                );
            });
        });
    }
    s.not_fleeing = !e.vcall(this.addr(), ACTOR_SLOT_22C, &args![0u32]).bool();
}

/// The effect the hit casts on the actor: interrupts the actor's magic
/// caster (`+0x88`), sets the spell (`spell` is read after the interrupt and
/// again after the targets were found, as the code does), finds the targets
/// and tells `Actor + 0x94`.
fn hit_me_cast_effect(e: &mut Engine, this: Ptr<Actor>, mut spell: impl FnMut(&mut Engine) -> u32) {
    let caster = this.addr() + MAGIC_CASTER_OFFSET;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0081_5b00,
        crate::magic::magic_caster::magic_caster_interrupt_cast(e, crate::word_as(caster))
    );
    let first = spell(e);
    let item = if first != 0 { first + 0x18 } else { 0 };
    e.vcall(caster, MAGIC_CASTER_SLOT_SET_SPELL, &args![item]);
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0081_5d00,
        crate::magic::magic_caster_targets::magic_caster_find_targets(
            e,
            crate::word_as(caster),
            1.0f32,
            0u32,
            0u8,
            1.0f32,
            0u8
        )
    );
    let second = spell(e);
    let item = if second != 0 { second + 0x18 } else { 0 };
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0082_4110,
        crate::dispatch::unplaced_b_g1::vats_camera::magic_target_update_effects_of_kind(
            e,
            Ptr::new(this.addr() + 0x94),
            item
        )
    );
}

/// `0089ae19`..`0089c5be`: the damage section, run when the hit does health,
/// fatigue or limb damage.
fn hit_me_damage(e: &mut Engine, s: &mut HitMe) {
    let zero: f64 = e.global(ZERO_DOUBLE);
    let hit = s.hit;
    let limb_damage = e.get(hit, HitData::fTargetedLimbDamage);
    if !((s.health as f64) > zero || (s.fatigue as f64) > zero || limb_damage as f64 != zero) {
        return;
    }
    hit_me_debug_lines(e, s);
    let this = s.this;
    let aggressor = s.aggressor(e);
    if aggressor == s.player {
        typed_call!(
            interface::FAMILY,
            0x0070_38b0,
            interface::interface_cpp::interface_set_enemy_actor(e, word_as(this))
        );
    }
    if aggressor == s.player {
        hit_me_player_statistics(e, s);
        if s.flag_1a {
            hit_me_player_spell(e, s);
        }
    }
    s.dead = e
        .vcall(
            this.addr(),
            ACTOR_SLOT_APPLY_DAMAGE,
            &args![s.health, s.fatigue, aggressor],
        )
        .bool();
    if s.not_fleeing {
        hit_me_critical_effect(e, s);
        hit_me_kill_effect(e, s);
    }
    hit_me_vats_effect(e, s);
    hit_me_knockback(e, s);
    hit_me_limb_damage(e, s);
    hit_me_death(e, s);
}

/// `0089ae19`..`0089aefd`: the debug lines about the health and fatigue
/// damage.
fn hit_me_debug_lines(e: &mut Engine, s: &mut HitMe) {
    let this = s.this;
    let aggressor = s.aggressor(e);
    let zero: f64 = e.global(ZERO_DOUBLE);
    if !(engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005b_6f70,
        crate::scripts::fields::tesscriptfunctions_read_verbose_messages(e)
    ) != 0)
        || aggressor == 0
    {
        return;
    }
    for (damage, actor_value) in [(s.health, 0x10u32), (s.fatigue, 0x16)] {
        if (damage as f64) > zero {
            let value_name = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0066_e950,
                crate::forms::actorvalue::actor_value_get_actor_value_name(
                    e,
                    crate::word_as(actor_value)
                )
            );
            let current = e.vcall(this.addr() + 0xa4, 0x0c, &args![actor_value]).f64();
            let this_name = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_d520,
                crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(this))
            );
            let aggressor_name = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_d520,
                crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(aggressor))
            );
            e.call(
                PRINT_DEBUG_LINE,
                &args![
                    HIT_DEBUG_FORMAT,
                    aggressor_name,
                    this_name,
                    damage as f64,
                    current,
                    value_name
                ],
            );
        }
    }
}

/// `0089af16`..`0089b051`: when the player hits a living actor, reports the
/// hit to the statistics.
fn hit_me_player_statistics(e: &mut Engine, s: &mut HitMe) {
    let this = s.this;
    let hit = s.hit;
    if !s.not_fleeing
        || typed_call!(
            FAMILY,
            0x0056_6950,
            super::movement::force_next_update(e, word_as(this))
        )
        .into_ret()
        .bool()
    {
        return;
    }
    let mut default_kind = 0x2du32;
    if s.weapon(e) == 0 && s.flags(e) & 0x2000 != 0 {
        default_kind = 0x23;
    }
    let mut base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
    if typed_call!(
        cell_refs::FAMILY,
        0x0056_af40,
        cell_refs::refr_members::leveled_or_templated(e, word_as(this))
    )
    .into_ret()
    .bool()
    {
        let extra = engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(this)
            )
        );
        base = typed_call!(
            extra_data::FAMILY,
            0x0042_1720,
            extra_data::followers::leveled_creature_word(e, extra)
        )
        .into_ret()
        .u32();
    }
    if this.addr() != s.player {
        let weapon = s.weapon(e);
        let selected = if weapon != 0 {
            typed_call!(
                FAMILY,
                0x008d_85e0,
                super::actor_steps::word_15c(e, word_as(weapon))
            )
            .into_ret()
            .u32()
        } else {
            default_kind
        };
        let damage = typed_call!(
            crt::FAMILY,
            0x00ec_62c0,
            crt::math::ftol2_sse(e, s.health as f64)
        )
        .into_ret()
        .u32();
        let value = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0064_7b70,
            crate::forms::methods::object_get_3(e, crate::word_as(damage), crate::word_as(1u32))
        ))
        .u32();
        let limb = limb_word(e, hit);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005f_5950,
            crate::forms::challenge::count_event(
                e,
                crate::word_as(8u32),
                crate::word_as(value),
                crate::word_as(base),
                crate::word_as(s.weapon(e)),
                crate::word_as(limb),
                crate::word_as(selected & 0xffff),
                crate::word_as(u32::from(s.weapon_type))
            )
        );
    }
    let limb = limb_word(e, hit);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_5950,
        crate::forms::challenge::count_event(
            e,
            crate::word_as(3u32),
            crate::word_as(1u32),
            crate::word_as(base),
            crate::word_as(s.weapon(e)),
            crate::word_as(limb),
            crate::word_as(0u32),
            crate::word_as(u32::from(s.weapon_type))
        )
    );
}

/// `0089b051`..`0089b26b`: the player's current spell effect is released with
/// the default object chosen by the animation's group number.
fn hit_me_player_spell(e: &mut Engine, s: &mut HitMe) {
    let this = s.this;
    let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, s.player));
    let sequence = e.vcall(acquire, PROCESS_SLOT_3E8, &args![]).u32();
    if sequence == 0 {
        e.call(PRINT_ERROR_LINE, &args![NO_ANIMATION_FORMAT]);
        return;
    }
    let transform = engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0048_f7f0,
        crate::animation::anim_object::sequence_group(e, crate::word_as(sequence))
    )
    .addr();
    let group = typed_call!(
        animation::FAMILY,
        0x005f_2420,
        animation::anim_group::kind(e, word_as(transform))
    )
    .into_ret()
    .i32();
    if !((0x61..=0x65).contains(&group) || group == 0xa8) {
        return;
    }
    let object_number = match group {
        0x61 => Some(0x19u32),
        0x62 => Some(0x1a),
        0x63 => Some(0x1d),
        0x64 => Some(0x1b),
        0x65 => Some(0x1c),
        0xa8 => Some(0x1e),
        _ => None,
    };
    let mut chosen = 0u32;
    if let Some(number) = object_number {
        chosen = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0058_db10,
            crate::forms::bgs_default_object_manager::get_default_object(e, crate::word_as(number))
        );
    }
    let spell = chosen;
    if spell == 0 {
        return;
    }
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0081_5b00,
        crate::magic::magic_caster::magic_caster_interrupt_cast(
            e,
            crate::word_as(this.addr() + 0x88)
        )
    );
    let item = spell + 0x18;
    e.vcall(
        this.addr() + 0x88,
        MAGIC_CASTER_SLOT_SET_SPELL,
        &args![item],
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0081_5d00,
        crate::magic::magic_caster_targets::magic_caster_find_targets(
            e,
            crate::word_as(this.addr() + 0x88),
            1.0f32,
            0u32,
            0u8,
            1.0f32,
            0u8
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0082_4110,
        crate::dispatch::unplaced_b_g1::vats_camera::magic_target_update_effects_of_kind(
            e,
            Ptr::new(this.addr() + 0x94),
            item
        )
    );
}

/// `0089b295`..`0089b43f`: the critical effect of the hit.
fn hit_me_critical_effect(e: &mut Engine, s: &mut HitMe) {
    let this = s.this;
    let hit = s.hit;
    if !engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0058_cba0,
        crate::forms::methods::hit_me_get_offset(e, crate::word_as(hit), 4u32)
    ) || e.get(hit, HitData::pCriticalEffect).addr() == 0
    {
        return;
    }
    let essential = engine_core::typed_call!(
        FAMILY,
        0x0087_f3d0,
        super::actor_core_values::get_essential(e, crate::word_as(this))
    );
    if (essential || !s.dead)
        && engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0058_cba0,
            crate::forms::methods::hit_me_get_offset(e, crate::word_as(hit), 8u32)
        )
    {
        return;
    }
    let mut effect_found = false;
    if s.arrows != 0 {
        let form = typed_call!(
            forms::FAMILY,
            0x0048_39c0,
            forms::tesform::form_by_id(e, FORM_ID_1768D7)
        )
        .into_ret()
        .u32();
        let critical = e.get(hit, HitData::pCriticalEffect).addr();
        if critical != 0 && form != 0 {
            e.with_stack(4, |e, holder| {
                e.mem.set_u32(holder.addr(), critical);
                // 0089b333: the pushed holder is the word of `005f65d0` (RET 4).
                let list = typed_call!(
                    scripts::FAMILY,
                    0x0050_0940,
                    scripts::run::plus_18(e, word_as(form))
                )
                .into_ret()
                .u32();
                if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x005f_65d0,
                    crate::forms::record_values::get_offset(
                        e,
                        crate::word_as(list),
                        crate::word_as(holder)
                    )
                ))
                .bool()
                {
                    effect_found = true;
                }
            });
        }
    }
    let skip = typed_call!(
        game_update::FAMILY,
        0x0040_8d60,
        game_update::readers::setting_byte(e, SETTING_SKIP_CRITICAL_EFFECT)
    )
    .into_ret()
    .u32();
    if e.mem.u8(skip) == 0 && !effect_found {
        hit_me_cast_effect(e, this, |e| e.get(hit, HitData::pCriticalEffect).addr());
    }
}

/// `0089b43f`..`0089b6d0`: a kill of the player's bound weapon 0x22 can
/// fire a projectile-like reference back at the target (the attacker's
/// weapon with JIP LN's `uNPCPerks`, seam `0x89B455`).
#[allow(clippy::neg_cmp_op_on_partial_ord)] // NaN-aware as the translation: unordered takes the early return.
fn hit_me_kill_effect(e: &mut Engine, s: &mut HitMe) {
    let this = s.this;
    let aggressor = s.aggressor(e);
    if aggressor == 0 {
        return;
    }
    // JIP LN's O18 (`uNPCPerks`: `SAFE_WRITE_BUF(0x89B455, ...)`, 32 bytes): the answer is the
    // attacker's current weapon in place of the player's. Words: the attacker.
    let jip_weapon = if e.jip_patches() & engine_core::extend::jip_patches::NPC_PERKS != 0 {
        e.site(0x0089_b455, &[aggressor])
    } else {
        None
    };
    let mut entry_form = jip_weapon.unwrap_or(0);
    if jip_weapon.is_none() && s.player != 0 {
        let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, s.player));
        if acquire != 0 {
            let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, s.player));
            if e.vcall(acquire, PROCESS_SLOT_CURRENT_WEAPON, &args![])
                .u32()
                != 0
            {
                let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, s.player));
                let entry = e
                    .vcall(acquire, PROCESS_SLOT_CURRENT_WEAPON, &args![])
                    .u32();
                entry_form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
            }
        }
    }
    if entry_form == 0
        || typed_call!(
            FAMILY,
            0x008d_85e0,
            super::actor_steps::word_15c(e, word_as(entry_form))
        )
        .into_ret()
        .u32()
            != 0x22
        || !s.dead
    {
        return;
    }
    let chance = e.with_stack(4, |e, out| {
        e.mem.set_f32(out.addr(), 0.0);
        e.call(HANDLE_ENTRY_POINT, &args![0x2eu32, aggressor, out]);
        e.mem.f32(out.addr())
    });
    if !((chance as f64) > e.global::<f64>(ZERO_DOUBLE)) {
        return;
    }
    if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this)) == 0 {
        return;
    }
    let object = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0058_db10,
        crate::forms::bgs_default_object_manager::get_default_object(e, 0x18u32)
    );
    if object == 0 {
        return;
    }
    let node = e.vcall(this.addr(), ACTOR_SLOT_1D0, &args![]).u32();
    let rotation = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_1130,
        crate::forms::unplaced_members::member_68(e, crate::word_as(node))
    );
    let rotation_words: Vec<u32> = (0..9).map(|i| e.mem.u32(rotation + 4 * i)).collect();
    let node = e.vcall(this.addr(), ACTOR_SLOT_1D0, &args![]).u32();
    let translation = typed_call!(
        draw::FAMILY,
        0x0045_bb80,
        draw::packet::world_translate(e, node)
    )
    .into_ret()
    .u32();
    let [tx, ty, tz] = read_words3(e, translation);
    let cell = typed_call!(
        ai_queries::FAMILY,
        0x008d_6f30,
        ai_queries::queries::word_at_40(e, word_as(this))
    )
    .into_ret()
    .u32();
    let mut words = vec![object, aggressor, 0u32, cell, tx, ty, tz];
    words.extend(rotation_words);
    let reference = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_c9c0,
        crate::ai::explosion::fn_009ac9c0(
            e,
            crate::word_as(words[0]),
            crate::word_as(words[1]),
            crate::word_as(words[2]),
            crate::word_as(words[3]),
            crate::word_as(words[4]),
            crate::word_as(words[5]),
            crate::word_as(words[6]),
            crate::word_as(words[7]),
            crate::word_as(words[8]),
            crate::word_as(words[9]),
            crate::word_as(words[10]),
            crate::word_as(words[11]),
            crate::word_as(words[12]),
            crate::word_as(words[13]),
            crate::word_as(words[14]),
            crate::word_as(words[15])
        )
    )
    .addr();
    if reference == 0 {
        return;
    }
    let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
    let controller = e
        .vcall(acquire, PROCESS_SLOT_CHAR_CONTROLLER, &args![])
        .u32();
    let offset = typed_call!(FAMILY, 0x0089_d600, fn_0089d600(e, Ptr::new(controller))).addr();
    let copy = s.local(-0x300);
    typed_call!(
        dispatch::FAMILY,
        0x004a_3c90,
        dispatch::math::copy_16(e, word_as(copy), word_as(offset))
    );
    let vector = s.local(-0x30c);
    let built = typed_call!(
        leaf::FAMILY,
        0x0041_6870,
        leaf::point3_new(e, vector, 0.0f32, 0.0f32, 1.0f32)
    );
    let [x, y, z] = read_words3(e, built);
    typed_call!(
        FAMILY,
        0x0089_d640,
        fn_0089d640(e, Ptr::new(reference), x, y, z)
    );
    let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, aggressor));
    if e.vcall(acquire, PROCESS_SLOT_CURRENT_WEAPON, &args![])
        .u32()
        != 0
    {
        let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, aggressor));
        let entry = e
            .vcall(acquire, PROCESS_SLOT_CURRENT_WEAPON, &args![])
            .u32();
        let weapon = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_6c70,
            crate::forms::fields::bgsdestructibleobjectform_write_u32_at_e0(
                e,
                crate::word_as(reference),
                crate::word_as(weapon)
            )
        );
    }
}

/// `0089b6d0`..`0089b7e2`: a VATS command of kind `0x10` or `0x11` casts the
/// effect of the weapon's dialog target.
fn hit_me_vats_effect(e: &mut Engine, s: &mut HitMe) {
    let this = s.this;
    let hit = s.hit;
    let command = e.get(hit, HitData::pVATSCommand).addr();
    if command == 0 {
        return;
    }
    let kind = e.mem.u32(command);
    let weapon = s.weapon(e);
    if (kind != 0x10 && kind != 0x11)
        || weapon == 0
        || engine_core::typed_call!(
            FAMILY,
            0x0051_f510,
            super::fields::high_process_get_dialog_target(e, crate::word_as(weapon))
        )
        .addr()
            == 0
    {
        return;
    }
    hit_me_cast_effect(e, this, |e| {
        engine_core::typed_call!(
            FAMILY,
            0x0051_f510,
            super::fields::high_process_get_dialog_target(e, crate::word_as(weapon))
        )
        .addr()
    });
}

/// `0089b7e2`..`0089b970`: a chance, from the aggressor's entry points, of
/// knocking the actor back.
#[allow(clippy::neg_cmp_op_on_partial_ord)] // NaN-aware as the translation: unordered takes the early return.
fn hit_me_knockback(e: &mut Engine, s: &mut HitMe) {
    let this = s.this;
    let aggressor = s.aggressor(e);
    if aggressor == 0 {
        return;
    }
    let chance = e.with_stack(4, |e, out| {
        e.mem.set_f32(out.addr(), 0.0);
        let weapon = s.weapon(e);
        e.call(HANDLE_ENTRY_POINT, &args![0x34u32, aggressor, weapon, out]);
        e.mem.f32(out.addr())
    });
    if !((chance as f64) > e.global::<f64>(ZERO_DOUBLE)) {
        return;
    }
    let roll = engine_core::typed_call!(crate::forms::FAMILY, 0x0047_6b70, crate::forms::operations::random_float(e, 0.0f32, 1.0f32); registers 0.0f32, 1.0f32).f64();
    if !(chance as f64 >= roll) {
        return;
    }
    let owner = this.addr() + 0xa4;
    let speed = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0064_6580,
        crate::forms::entry_conditions::combat_formulas_get_knockback_speed(
            e,
            crate::word_as(owner),
            crate::word_as(5u32)
        )
    );
    let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
    if acquire == 0 || typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, acquire)) != 0 {
        return;
    }
    s.moved = true;
    let source = s.source(e);
    let from = if source != 0 { source } else { aggressor };
    let position = e.vcall(from, ACTOR_SLOT_POSITION, &args![]).u32();
    let [x, y, z] = read_words3(e, position);
    e.vcall(
        acquire,
        PROCESS_SLOT_KNOCK_EXPLOSION,
        &args![this, x, y, z, speed],
    );
}

/// `0089b970`..`0089bfaf`: the damage to a limb. With a source reference that
/// passes `0x220`, each body part named in the list of the source damages its
/// limb in proportion to the health damage; otherwise the limb the hit
/// names is damaged by the targeted limb damage.
fn hit_me_limb_damage(e: &mut Engine, s: &mut HitMe) {
    let this = s.this;
    let hit = s.hit;
    s.limb = -1;
    s.cripple_roll = false;
    s.torso_hit = false;
    let source = s.source(e);
    if source != 0 && e.vcall(source, REFERENCE_SLOT_220, &args![]).bool() {
        let base = typed_call!(
            extra_data::FAMILY,
            0x0041_81e0,
            extra_data::access::save_form(e, word_as(this))
        )
        .into_ret()
        .u32();
        let body_parts = e.vcall(base, BASE_FORM_SLOT_BODY_PART_DATA, &args![]).u32();
        if body_parts == 0 {
            return;
        }
        let mut node = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009b_1720,
            crate::ai::combat_behavior::explosion_get_step(
                e,
                crate::word_as(source),
                crate::word_as(this)
            )
        ))
        .u32();
        while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let item = e.mem.u32(slot);
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
            let number = e.mem.u32(item);
            let part = e
                .call(BODY_PART_DATA_GET_BODY_PART, &args![body_parts, number])
                .u32();
            if part != 0 {
                s.limb = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x005e_5190,
                    crate::forms::bgsbodypartdata::fn_005e5190(e, crate::word_as(part))
                ) as i8 as i32;
                if s.limb >= 0 && s.limb < 0x4d {
                    let percent = engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0064_7ac0,
                        crate::forms::fields::run_read_u8_at_62(e, crate::word_as(part))
                    );
                    let share =
                        (x87_step(f64::from(percent)) * e.global::<f64>(ONE_HUNDREDTH)).value();
                    let maximum = e.vcall(this.addr() + 0xa4, 0x00, &args![0x10u32]).i32();
                    let damage = (x87_step(s.health as f64) / (x87_step(maximum as f64) * share)
                        * e.global::<f64>(HUNDRED))
                    .single();
                    let weapon = s.weapon(e);
                    let selected = if weapon != 0 {
                        weapon
                    } else {
                        e.global::<u32>(DEFAULT_WEAPON_FORM)
                    };
                    let aggressor = s.aggressor(e);
                    e.with_stack(4, |e, out| {
                        e.mem.set_f32(out.addr(), damage);
                        e.call(
                            HANDLE_ENTRY_POINT,
                            &args![6u32, this, aggressor, selected, out],
                        );
                        let scaled = e.mem.f32(out.addr());
                        e.vcall(
                            this.addr(),
                            ACTOR_SLOT_DAMAGE_LIMB,
                            &args![s.limb as u32, -scaled, aggressor],
                        );
                    });
                }
                s.limb = -1;
            }
        }
        return;
    }
    // The limb the hit names.
    e.vcall(this.addr(), ACTOR_SLOT_360, &args![]);
    let named = e.get(hit, HitData::eDamageLimb);
    if named == -1 {
        return;
    }
    if named == 0 {
        s.torso_hit = true;
    } else if named != 0xe {
        // The general limb path below.
    } else {
        // The head-mounted equipment of limb 0xe takes the damage.
        let limb_damage = e.get(hit, HitData::fTargetedLimbDamage);
        let process = e.get(this, Actor::pCurrentProcess).addr();
        let entry = e
            .vcall(process, PROCESS_SLOT_CURRENT_WEAPON, &args![])
            .u32();
        e.vcall(
            this.addr(),
            ACTOR_SLOT_DAMAGE_EQUIPMENT,
            &args![entry, limb_damage, 0u32],
        );
        if !e.vcall(this.addr(), ACTOR_SLOT_360, &args![]).bool()
            && !engine_core::typed_call!(
                FAMILY,
                0x0087_f3d0,
                super::actor_core_values::get_essential(e, crate::word_as(this))
            )
            && engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0058_cba0,
                crate::forms::methods::hit_me_get_offset(e, crate::word_as(hit), 4u32)
            )
        {
            let roll = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_7f50,
                crate::forms::leveled_list::random_number(e)
            ) % 100;
            let chance = typed_call!(
                multibound::FAMILY,
                0x0043_d4d0,
                multibound::getters::setting_value(e, word_as(SETTING_TORSO_CHANCE))
            )
            .into_ret()
            .u32();
            if roll < e.mem.u32(chance) {
                typed_call!(FAMILY, 0x0089_f580, fn_0089f580(e, this));
            }
        }
        return;
    }
    let base = typed_call!(
        extra_data::FAMILY,
        0x0041_81e0,
        extra_data::access::save_form(e, word_as(this))
    )
    .into_ret()
    .u32();
    let body_parts = e.vcall(base, BASE_FORM_SLOT_BODY_PART_DATA, &args![]).u32();
    if body_parts == 0 {
        return;
    }
    let part = e
        .call(
            BODY_PART_DATA_GET_BODY_PART,
            &args![body_parts, named as u32],
        )
        .u32();
    if part == 0 {
        return;
    }
    s.limb = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_5190,
        crate::forms::bgsbodypartdata::fn_005e5190(e, crate::word_as(part))
    ) as i8 as i32;
    if !(s.limb >= 0 && s.limb < 0x4d) {
        return;
    }
    let zero: f64 = e.global(ZERO_DOUBLE);
    let limb_health = e
        .vcall(this.addr() + 0xa4, 0x0c, &args![s.limb as u32])
        .f32();
    let mut damage = e.get(hit, HitData::fTargetedLimbDamage);
    if s.kind == 2 {
        let scale = typed_call!(
            game_update::FAMILY,
            0x0040_3e20,
            game_update::readers::setting_float(e, SETTING_KIND_TWO_SCALE)
        )
        .into_ret()
        .u32();
        damage = to_float(damage as f64 * e.mem.f32(scale) as f64);
    }
    let weapon = s.weapon(e);
    let selected = if weapon != 0 {
        weapon
    } else {
        e.global::<u32>(DEFAULT_WEAPON_FORM)
    };
    let aggressor = s.aggressor(e);
    e.with_stack(4, |e, out| {
        e.mem.set_f32(out.addr(), damage);
        e.call(
            HANDLE_ENTRY_POINT,
            &args![6u32, this, aggressor, selected, out],
        );
        damage = e.mem.f32(out.addr());
    });
    e.vcall(
        this.addr(),
        ACTOR_SLOT_DAMAGE_LIMB,
        &args![s.limb as u32, -damage, aggressor],
    );
    s.crippled = limb_health as f64 > zero
        && e.vcall(this.addr() + 0xa4, 0x0c, &args![s.limb as u32])
            .f64()
            <= zero;
    if s.torso_hit && !s.crippled {
        let current = e
            .vcall(this.addr() + 0xa4, 0x0c, &args![s.limb as u32])
            .f64();
        if current <= zero {
            let roll = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_7f50,
                crate::forms::leveled_list::random_number(e)
            ) % 100;
            let chance = typed_call!(
                multibound::FAMILY,
                0x0043_d4d0,
                multibound::getters::setting_value(e, word_as(SETTING_LIMB_CHANCE_A))
            )
            .into_ret()
            .u32();
            if roll <= e.mem.u32(chance) {
                s.cripple_roll = true;
            }
        }
    } else if s.crippled {
        s.cripple_roll = true;
    }
    if e.vcall(this.addr() + 0xa4, 0x08, &args![0x48u32]).u32() != 0 {
        s.cripple_roll = false;
    }
    if s.kind == 1 {
        s.cripple_roll = true;
        e.mem.set_u8(this.addr() + 0x1b1, 1);
    }
    let process = e.get(this, Actor::pCurrentProcess).addr();
    let entry = e
        .vcall(process, PROCESS_SLOT_CURRENT_WEAPON, &args![])
        .u32();
    let worn = if entry != 0 {
        typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry))
    } else {
        0
    };
    if s.cripple_roll
        && worn != 0
        && !e.vcall(this.addr(), ACTOR_SLOT_360, &args![]).bool()
        && !engine_core::typed_call!(
            FAMILY,
            0x0087_f3d0,
            super::actor_core_values::get_essential(e, crate::word_as(this))
        )
    {
        let named = e.get(hit, HitData::eDamageLimb);
        let drop_weapon = if named == 5 || named == 6 {
            true
        } else if !engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0064_6cb0,
            crate::forms::combat_formulas::two_handed(e, crate::word_as(worn))
        ) {
            false
        } else {
            named == 3 || named == 4
        };
        if drop_weapon {
            typed_call!(FAMILY, 0x0089_f580, fn_0089f580(e, this));
        }
    }
}

/// The death-category number for the form type `form_type` of the source
/// reference (`0089c0ba`..`0089c13b`; the table is the one at `0x0089d598`).
fn hit_me_death_category(form_type: u32) -> u32 {
    match form_type {
        0x28 => 2,
        0x2f => 5,
        0x33 | 0x3d | 0x3f | 0x40 | 0x69 => 1,
        0x3e | 0x51 => 0,
        0x52 => 4,
        _ => 3,
    }
}

/// `0089bfaf`..`0089c5be`: for an actor with a 3D object in a loaded cell,
/// the death handling (`008b43a0`), the aggressor's kill notice, the idle that
/// reacts to a crippled limb and the stun.
fn hit_me_death(e: &mut Engine, s: &mut HitMe) {
    let this = s.this;
    let hit = s.hit;
    if e.vcall(this.addr(), ACTOR_SLOT_1D0, &args![]).u32() == 0
        || typed_call!(
            ai_queries::FAMILY,
            0x008d_6f30,
            ai_queries::queries::word_at_40(e, word_as(this))
        )
        .into_ret()
        .u32()
            == 0
    {
        return;
    }
    let cell = typed_call!(
        ai_queries::FAMILY,
        0x008d_6f30,
        ai_queries::queries::word_at_40(e, word_as(this))
    )
    .into_ret()
    .u32();
    if !typed_call!(
        game_update::FAMILY,
        0x0045_0ff0,
        game_update::cells::cell_is_loaded(e, cell)
    )
    .into_ret()
    .bool()
    {
        return;
    }
    let source = s.source(e);
    let mut attacker_base = 0u32;
    if source != 0 {
        if e.vcall(source, ACTOR_SLOT_100, &args![]).bool() {
            let extra = engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x005d_43c0,
                crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                    e,
                    crate::word_as(source)
                )
            );
            attacker_base = typed_call!(
                extra_data::FAMILY,
                0x0042_16f0,
                extra_data::followers::lev_crea_original_base(e, extra)
            )
            .into_ret()
            .u32();
        }
        if attacker_base == 0 {
            attacker_base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, source));
        }
    }
    let source_flag = source != 0 && e.vcall(source, REFERENCE_SLOT_220, &args![]).bool();
    let aggressor = s.aggressor(e);
    let zero: f64 = e.global(ZERO_DOUBLE);
    if s.dead
        && typed_call!(
            dispatch::FAMILY,
            0x004f_8960,
            dispatch::refs::word_108(e, word_as(this))
        )
        .into_ret()
        .u32()
            != 6
    {
        let mut category = 3u32;
        if source != 0 {
            let form_type = u32::from(engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1170,
                crate::dispatch::form_words::byte_at_4(e, crate::word_as(source))
            ));
            category = hit_me_death_category(form_type);
        }
        if source_flag {
            category = 0;
        }
        let announce = if s.limb == -1 {
            true
        } else {
            e.vcall(this.addr() + 0xa4, 0x0c, &args![s.limb as u32])
                .f64()
                <= zero
        };
        if announce {
            typed_call!(
                FAMILY,
                0x008b_43a0,
                actor_dismember::dismember_for_hit(
                    e,
                    word_as(this),
                    word_as(hit),
                    word_as(attacker_base),
                    word_as(category)
                )
            );
            if aggressor == s.player
                && s.not_fleeing
                && !typed_call!(
                    FAMILY,
                    0x0056_6950,
                    super::movement::force_next_update(e, word_as(this))
                )
                .into_ret()
                .bool()
            {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x004d_5c60,
                    crate::forms::operations::misc_stat_manager_increment(
                        e,
                        crate::word_as(0x24u32)
                    )
                );
            }
        }
    }
    if s.not_fleeing && s.dead {
        if typed_call!(
            FAMILY,
            0x0087_f9c0,
            actor_core_values::value_15(e, word_as(this))
        ) > zero
            && aggressor != 0
        {
            typed_call!(
                FAMILY,
                0x008a_e000,
                actor_melee::explosion_push(e, word_as(aggressor), word_as(hit))
            );
        }
    } else if !e.vcall(this.addr(), ACTOR_SLOT_230, &args![]).bool() {
        let enabled = typed_call!(
            game_update::FAMILY,
            0x0040_8d60,
            game_update::readers::setting_byte(e, SETTING_CRIPPLE_IDLE)
        )
        .into_ret()
        .u32();
        if e.mem.u8(enabled) != 0
            && e.get(hit, HitData::eDamageLimb) != -1
            && s.cripple_roll
            && e.vcall(this.addr() + 0xa4, 0x08, &args![0x48u32]).i32() <= 0
        {
            let manager = e.global::<u32>(IDLE_MANAGER);
            let idle = e
                .call(IDLE_MANAGER_GET_IDLE_TO_PLAY, &args![manager, this, source])
                .u32();
            let animation = e.vcall(this.addr(), ACTOR_SLOT_1E4, &args![]).u32();
            if idle != 0
                && animation != 0
                && !e
                    .call(ANIMATION_SPECIAL_IDLE_WORKING, &args![animation, idle])
                    .bool()
            {
                if this.addr() == s.player {
                    let section = engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x005f_f160,
                        crate::forms::methods::tes_idle_form_get_idle_anim_group_section(
                            e,
                            crate::word_as(idle)
                        )
                    );
                    engine_core::typed_call!(
                        crate::animation::FAMILY,
                        0x0049_7f20,
                        crate::animation::special::idle_queue_for_process(
                            e,
                            crate::word_as(animation),
                            crate::word_as(idle),
                            crate::word_as(this),
                            crate::word_as(section),
                            2u32
                        )
                    );
                    engine_core::typed_call!(
                        crate::ai::FAMILY,
                        0x009c_8950,
                        crate::ai::vats::vats_quit_vats_playback(
                            e,
                            crate::word_as(VATS_SINGLETON),
                            crate::word_as(0u32),
                            crate::word_as(0u32)
                        )
                    );
                } else {
                    let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
                    e.vcall(acquire, PROCESS_SLOT_SET_IDLE, &args![idle]);
                    e.vcall(acquire, PROCESS_SLOT_614, &args![0x10u32]);
                }
            }
        }
    }
    e.mem.set_u8(this.addr() + 0x1b1, 0);
    if s.dead {
        return;
    }
    let mut stunned = false;
    if (s.fatigue as f64) > zero {
        let value = e.vcall(this.addr() + 0xa4, 0x08, &args![0x16u32]).i32();
        if (value as f64) <= zero {
            stunned = true;
        }
    }
    if s.kind == 1 {
        s.kind_one = true;
    }
    let maximum = e.vcall(this.addr() + 0xa4, 0x08, &args![0x10u32]).i32();
    let ratio = to_float(s.health as f64 / maximum as f64);
    if aggressor != 0 {
        let skill = e.get(hit, HitData::eAttackSkill);
        typed_call!(
            FAMILY,
            0x008d_0300,
            super::base_process::false_2(e, word_as(aggressor), word_as(this), word_as(skill))
        );
    }
    let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
    if !typed_call!(
        FAMILY,
        0x008a_67f0,
        actor_packages::is_talking(e, word_as(this))
    ) && !typed_call!(
        FAMILY,
        0x0093_36c0,
        mobile_object::is_in_dialogue(e, word_as(this))
    ) && !e.vcall(acquire, PROCESS_SLOT_30C, &args![]).bool()
    {
        if stunned {
            s.flag_64 = true;
        } else {
            let limit = typed_call!(
                game_update::FAMILY,
                0x0040_3e20,
                game_update::readers::setting_float(e, SETTING_STAGGER_RATIO)
            )
            .into_ret()
            .u32();
            let limit = e.mem.f32(limit);
            if (limit as f64) < ratio as f64 {
                s.flag_64 = true;
            } else {
                let chance = typed_call!(
                    game_update::FAMILY,
                    0x0040_3e20,
                    game_update::readers::setting_float(e, SETTING_STAGGER_CHANCE)
                )
                .into_ret()
                .u32();
                let chance = e.mem.f32(chance);
                if engine_core::typed_call!(
                    crate::scene::FAMILY,
                    0x004d_ff00,
                    crate::scene::unplaced_a_004::random_chance(e, crate::word_as(chance))
                ) {
                    s.flag_64 = true;
                }
            }
        }
    }
    if stunned && !e.vcall(this.addr(), ACTOR_SLOT_230, &args![]).bool() && aggressor != 0 {
        if engine_core::typed_call!(
            FAMILY,
            0x009a_6ae0,
            super::combat_utilities::facing::is_target_in_hit_cone(
                e,
                crate::word_as(this),
                crate::word_as(aggressor),
                engine_core::Ptr::new(0)
            )
        ) {
            s.flag_63 = true;
        }
        if (engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005b_6f70,
            crate::scripts::fields::tesscriptfunctions_read_verbose_messages(e)
        ) != 0)
        {
            let aggressor_name = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_d520,
                crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(aggressor))
            );
            let this_name = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_d520,
                crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(this))
            );
            e.call(
                PRINT_DEBUG_LINE,
                &args![STUN_DEBUG_FORMAT, this_name, aggressor_name, s.total as f64],
            );
        }
    }
}

/// The controller rumble of the hit (`Controls::Rumble`): the time is the
/// setting `time_setting` (times `scale`, or times 1000.0 without one) and
/// both pulse strengths are the setting `pulse_setting`.
fn hit_me_rumble(e: &mut Engine, time_setting: u32, pulse_setting: u32, scale: Option<f64>) {
    let holder = e.global::<u32>(CONTROLS_HOLDER);
    let controls = typed_call!(
        game_update::FAMILY,
        0x0087_7720,
        game_update::readers::controls(e, holder)
    )
    .into_ret()
    .u32();
    let time = float_setting(e, time_setting) as f64;
    let milliseconds = match scale {
        Some(multiplier) => x87_mul(time, multiplier),
        None => x87_mul(time, e.global::<f64>(THOUSAND_DOUBLE)),
    };
    let milliseconds = typed_call!(
        crt::FAMILY,
        0x00ec_62c0,
        crt::math::ftol2_sse(e, milliseconds)
    )
    .into_ret()
    .u32();
    let first = float_setting(e, pulse_setting);
    let second = float_setting(e, pulse_setting);
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00a2_55b0,
        crate::bs_core::xcontrols::controls_rumble(
            e,
            crate::word_as(controls),
            crate::word_as(second),
            crate::word_as(first),
            crate::word_as(milliseconds),
            crate::word_as(0u32),
            crate::word_as(0u32),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
}

/// `0089c5be`..`0089d0af`: the reactions of the hit actor that need a 3D
/// object in a loaded cell: the blocked hit, the knockback and ragdoll
/// impulse, the damage hooks and the player's screen and controller feedback.
fn hit_me_reactions(e: &mut Engine, s: &mut HitMe) {
    let this = s.this;
    if e.vcall(this.addr(), ACTOR_SLOT_1D0, &args![]).u32() == 0
        || typed_call!(
            ai_queries::FAMILY,
            0x008d_6f30,
            ai_queries::queries::word_at_40(e, word_as(this))
        )
        .into_ret()
        .u32()
            == 0
    {
        return;
    }
    let cell = typed_call!(
        ai_queries::FAMILY,
        0x008d_6f30,
        ai_queries::queries::word_at_40(e, word_as(this))
    )
    .into_ret()
    .u32();
    if !typed_call!(
        game_update::FAMILY,
        0x0045_0ff0,
        game_update::cells::cell_is_loaded(e, cell)
    )
    .into_ret()
    .bool()
    {
        return;
    }
    let zero: f64 = e.global(ZERO_DOUBLE);
    if (s.blocked as f64) > zero {
        hit_me_blocked_reaction(e, s);
    } else {
        hit_me_unblocked_reaction(e, s);
    }
    if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this)) != 0 {
        let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
        let value = e.vcall(this.addr() + 0x94, 0x08, &args![]).u32();
        if e.vcall(acquire, PROCESS_SLOT_5C8, &args![value, 8u32])
            .bool()
        {
            engine_core::typed_call!(
                FAMILY,
                0x0097_4e90,
                super::process_lists::fn_00974e90(
                    e,
                    crate::word_as(PROCESS_LISTS),
                    crate::word_as(this),
                    8u32
                )
            );
        }
    }
}

/// The start point of the knockback in `HitMe` (`0x89C8E0`): the aggressor's position (slot
/// `0x1f4`).
fn knockback_start(e: &mut Engine, _source: u32, aggressor: u32) -> u32 {
    e.vcall(aggressor, ACTOR_SLOT_POSITION, &args![]).u32()
}

/// `0089c614`..`0089c7b7`: the hit was (partly) blocked: the block idle for
/// the actor and the player's feedback.
fn hit_me_blocked_reaction(e: &mut Engine, s: &mut HitMe) {
    let this = s.this;
    let source = s.source(e);
    let aggressor = s.aggressor(e);
    let flag = if source != 0 {
        false
    } else {
        typed_call!(
            draw::FAMILY,
            0x0047_c850,
            draw::shapes::answers_false(e, word_as(this))
        )
        .into_ret()
        .bool()
    };
    typed_call!(FAMILY, 0x0089_4d90, fn_00894d90(e, this, u32::from(flag)));
    if !flag {
        let result = typed_call!(
            FAMILY,
            0x008d_0370,
            super::base_process::false_1(e, word_as(this), word_as(aggressor))
        )
        .into_ret()
        .bool();
        if source == 0 || result {
            typed_call!(FAMILY, 0x0089_4e90, fn_00894e90(e, Ptr::new(aggressor)));
        }
    }
    if this.addr() == s.player {
        if typed_call!(
            leaf::FAMILY,
            0x0044_ddc0,
            leaf::word_at_8(e, VATS_SINGLETON)
        ) == 0
        {
            let strength = float_setting(e, SETTING_BLOCK_SCREEN_EFFECT);
            let modifier = e.call(IMAGE_SPACE_GET_HIT, &args![]).u32();
            engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0052_99a0,
                crate::cell_refs::scene_effects::form_trigger(
                    e,
                    crate::word_as(modifier),
                    crate::word_as(strength),
                    crate::word_as(0u32)
                )
            ));
        }
        if !typed_call!(
            interface::FAMILY,
            0x0070_2360,
            interface::interface_cpp::interface_is_in_menu_mode(e)
        )
        .into_ret()
        .bool()
        {
            hit_me_rumble(
                e,
                SETTING_BLOCKED_RUMBLE_TIME,
                SETTING_BLOCKED_RUMBLE_PULSE,
                None,
            );
        }
    } else if aggressor == s.player
        && source == 0
        && !typed_call!(
            interface::FAMILY,
            0x0070_2360,
            interface::interface_cpp::interface_is_in_menu_mode(e)
        )
        .into_ret()
        .bool()
    {
        hit_me_rumble(
            e,
            SETTING_BLOCK_RUMBLE_TIME_OUT,
            SETTING_BLOCK_RUMBLE_PULSE_OUT,
            None,
        );
    }
}

/// `0089c7b7`..`0089d0af`: the hit was not blocked.
fn hit_me_unblocked_reaction(e: &mut Engine, s: &mut HitMe) {
    let this = s.this;
    let hit = s.hit;
    let aggressor = s.aggressor(e);
    let zero: f64 = e.global(ZERO_DOUBLE);
    if !s.flag_63 && aggressor != 0 {
        if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, aggressor)) != 0 {
            let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, aggressor));
            let weapon_buffer = s.local(-0x3fc);
            let position = typed_call!(
                FAMILY,
                0x008a_5340,
                actor_alert::weapon_position(e, word_as(aggressor), word_as(weapon_buffer), 0u8)
            )
            .addr();
            let last = e
                .vcall(acquire, PROCESS_SLOT_WEAPON_LAST_POS, &args![])
                .u32();
            e.vcall(
                this.addr(),
                ACTOR_SLOT_HIT_ME_OV2,
                &args![aggressor, s.health, s.blocked, last, position],
            );
        }
        let positive = typed_call!(
            FAMILY,
            0x0087_f9c0,
            actor_core_values::value_15(e, word_as(this))
        ) > zero;
        let base = if positive {
            typed_call!(
                extra_data::FAMILY,
                0x0041_81e0,
                extra_data::access::save_form(e, word_as(this))
            )
            .into_ret()
            .u32()
        } else {
            0
        };
        if positive
            && !typed_call!(FAMILY, 0x0089_d5e0, fn_0089d5e0(e, Ptr::new(base + 0x30)))
            && !(s.source(e) != 0 && e.vcall(s.source(e), REFERENCE_SLOT_224, &args![]).bool())
        {
            let owner = this.addr() + 0xa4;
            let amount = typed_call!(
                crt::FAMILY,
                0x00ec_62c0,
                crt::math::ftol2_sse(e, s.total as f64)
            )
            .into_ret()
            .u32();
            let mut speed = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0064_6580,
                crate::forms::entry_conditions::combat_formulas_get_knockback_speed(
                    e,
                    crate::word_as(owner),
                    crate::word_as(amount)
                )
            );
            let aggressor_position = knockback_start(e, s.source(e), aggressor);
            let this_position = e.vcall(this.addr(), ACTOR_SLOT_POSITION, &args![]).u32();
            let difference = s.local(-0x410);
            let scaled = s.local(-0x428);
            let result_words = s.local(-0x41c);
            typed_call!(
                pathing::FAMILY,
                0x0043_9ef0,
                pathing::point::subtract(
                    e,
                    word_as(this_position),
                    word_as(difference),
                    word_as(aggressor_position)
                )
            );
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, result_words));
            let cap = float_setting(e, SETTING_KNOCKBACK_CAP);
            if (cap as f64) < speed as f64 {
                speed = cap;
            }
            typed_call!(
                dispatch::FAMILY,
                0x004a_0c10,
                dispatch::math::normalize(e, word_as(difference))
            );
            let scaled_vector = typed_call!(
                dispatch::FAMILY,
                0x0045_bb20,
                dispatch::math::times(e, word_as(difference), word_as(scaled), word_as(speed))
            )
            .into_ret()
            .u32();
            let words = read_words3(e, scaled_vector);
            for (i, word) in (0u32..).zip(words.iter()) {
                e.mem.set_u32(result_words + 4 * i, *word);
            }
            let controller = typed_call!(
                FAMILY,
                0x0093_06d0,
                super::mobile_object::char_controller(e, word_as(this))
            )
            .into_ret()
            .u32();
            if controller != 0 {
                let modifier = float_setting(e, SETTING_VELOCITY_MODIFIER);
                e.call(
                    CHARACTER_SET_VELOCITY_MODIFIER,
                    &args![controller, result_words, modifier],
                );
            }
        }
    }
    typed_call!(
        FAMILY,
        0x0088_e1e0,
        actor_p2_hit::impact_sounds(e, word_as(this), word_as(hit))
    );
    // Whether the actor's process has a ragdoll body to push.
    let mut ragdoll_ready = false;
    let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
    if acquire != 0 && typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, acquire)) == 0 {
        let kind = typed_call!(FAMILY, 0x0089_d620, fn_0089d620(e, Ptr::new(acquire)))
            .into_ret()
            .u32();
        if kind != 0
            && typed_call!(
                FAMILY,
                0x005f_36f0,
                super::movement::word_at_34(e, word_as(kind))
            )
            .into_ret()
            .i32()
                <= 1
        {
            ragdoll_ready = true;
        }
    }
    if !e.vcall(this.addr(), ACTOR_SLOT_22C, &args![0u32]).bool() {
        hit_me_ragdoll_impulse(e, s, ragdoll_ready);
    }
    if !typed_call!(
        FAMILY,
        0x008c_7aa0,
        super::actor_update::thread_is_special(e)
    )
    .into_ret()
    .bool()
    {
        engine_core::typed_call!(
            FAMILY,
            0x0088_e8d0,
            super::actor_p2_hit::hit_effects(
                e,
                crate::word_as(this),
                crate::word_as(s.health),
                crate::word_as(hit)
            )
        );
        if aggressor != 0 {
            typed_call!(
                FAMILY,
                0x0088_fb00,
                actor_p2_trap::weapon_hit_effects(
                    e,
                    word_as(aggressor),
                    word_as(s.health),
                    word_as(hit),
                    word_as(this)
                )
            );
        }
    } else {
        let queue = typed_call!(FAMILY, 0x0045_37b0, super::actor_update::current_object(e))
            .into_ret()
            .u32();
        engine_core::typed_call!(
            crate::task_queue::FAMILY,
            0x0087_ada0,
            crate::task_queue::interface::fn_0087ada0(
                e,
                crate::word_as(queue),
                crate::word_as(this),
                crate::word_as(hit)
            )
        );
    }
    hit_me_player_feedback(e, s);
}

/// `0089ca53`..`0089ce0a`: pushes the ragdoll body the hit location names with
/// an impulse along the hit direction.
fn hit_me_ragdoll_impulse(e: &mut Engine, s: &mut HitMe, ready: bool) {
    let this = s.this;
    let hit = s.hit;
    if !ready
        || engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_7bd0,
            crate::cell_refs::methods::extradataobjects_test_reference_kind(
                e,
                crate::word_as(this)
            )
        )
    {
        return;
    }
    let ragdoll = e.get(this, Actor::pRagdollController).addr();
    if ragdoll == 0
        || !(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_2490,
            crate::cell_refs::fields::tesobjectcell_read_u8_at_41(e, crate::word_as(ragdoll))
        ) != 0)
        || typed_call!(FAMILY, 0x0089_d670, fn_0089d670(e, Ptr::new(ragdoll)))
            .into_ret()
            .u8()
            == 0
    {
        return;
    }
    let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
    if e.vcall(acquire, PROCESS_SLOT_4BC, &args![]).u32() != 0 {
        return;
    }
    typed_call!(crate::havok::FAMILY, 0x00c7_b6a0, crate::havok::ragdoll_motion::set_ragdoll_feedback_active(e, crate::word_as(ragdoll), 1u8); words ragdoll, 1u32);
    if typed_call!(FAMILY, 0x0089_d690, fn_0089d690(e, Ptr::new(ragdoll)))
        .into_ret()
        .u8()
        == 0
    {
        return;
    }
    let mut body = 0u32;
    let transform = s.local(-0x500);
    let location = s.local(-0x510);
    let direction = s.local(-0x520);
    let cross = s.local(-0x530);
    let flags_holder = s.local(-0x538);
    let strength = s.local(-0x570);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3c20,
        crate::cell_refs::decal_picks::fn_004a3c20(e, crate::word_as(transform))
    );
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, location));
    typed_call!(
        dispatch::FAMILY,
        0x004a_3e00,
        dispatch::math::havok_vector(e, word_as(location), word_as(hit.addr() + 0x38))
    );
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, direction));
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_3fc0,
        crate::cell_refs::reference_lifecycle::tesobjectcell_initialize(
            e,
            crate::word_as(direction),
            crate::word_as(hit.addr() + 0x44)
        )
    );
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, cross));
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_8880,
        crate::cell_refs::tes_p2::fn_00458880(
            e,
            crate::word_as(cross),
            crate::word_as(direction),
            crate::word_as(location)
        )
    );
    let pick = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c7_6320,
        crate::havok::methods::bhkragdollcontroller_get_offset(e, crate::word_as(ragdoll))
    );
    if s.kind_one {
        body = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c7_62f0,
            crate::havok::components::bhkragdollcontroller_get_offset_2(e, crate::word_as(ragdoll))
        );
    } else {
        typed_call!(
            dispatch::FAMILY,
            0x008c_71b0,
            dispatch::refs::store_word(e, word_as(flags_holder), word_as(0u32))
        );
        engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x0059_ce80,
            crate::scripts::conditions::fn_0059ce80(e, crate::word_as(flags_holder), 0u32)
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_39f0,
            crate::cell_refs::methods::bgsdecalmanager_set_mask(
                e,
                crate::word_as(flags_holder),
                8u32
            )
        );
        let flags = e.mem.u32(flags_holder);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3f70,
            crate::cell_refs::reference_lifecycle::initialize_frame_bytes(
                e,
                crate::word_as(transform),
                crate::word_as(flags)
            )
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_8a10,
            crate::cell_refs::tes_p2::fn_00458a10(
                e,
                crate::word_as(location),
                crate::word_as(location),
                crate::word_as(direction)
            )
        );
        typed_call!(
            cell_refs::FAMILY,
            0x0056_d340,
            cell_refs::havok_members::copy_vector4(e, word_as(transform), word_as(location))
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3f40,
            crate::cell_refs::operations::hk_length_call_member_default_length_vector(
                e,
                crate::word_as(transform),
                crate::word_as(cross)
            )
        );
        if pick != 0 && e.vcall(pick, PICK_SLOT_C8, &args![transform]).bool() {
            body = engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c6_6fd0,
                crate::havok::world_queries::bhk_pick_data_get_hk_rigid_body(
                    e,
                    crate::word_as(transform)
                )
            )
            .addr();
        }
    }
    if body == 0 {
        return;
    }
    let reference = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_5a20,
        crate::forms::operations::cast_collision_property(e, crate::word_as(body))
    );
    let form = if reference != 0 {
        typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, reference))
    } else {
        0
    };
    let found = if form != 0 {
        typed_call!(
            scene::FAMILY,
            0x0056_f930,
            scene::helpers::reference_for_3d(e, form)
        )
        .into_ret()
        .u32()
    } else {
        0
    };
    if found != 0 && e.vcall(found, REFERENCE_SLOT_224, &args![]).bool() {
        return;
    }
    engine_core::typed_call!(
        crate::env::FAMILY,
        0x0062_aea0,
        crate::env::vector::normalize(e, crate::word_as(direction))
    );
    let mut impulse = typed_call!(FAMILY, 0x0089_d6b0, fn_0089d6b0(e, Ptr::new(ragdoll)))
        .into_ret()
        .u32();
    let weapon = s.weapon(e);
    if s.kind_one
        || (weapon != 0
            && typed_call!(
                game_update::FAMILY,
                0x0064_50c0,
                game_update::readers::is_melee(e, weapon)
            )
            .into_ret()
            .bool())
    {
        impulse = typed_call!(FAMILY, 0x0089_d6d0, fn_0089d6d0(e, Ptr::new(ragdoll)))
            .into_ret()
            .u32();
    }
    typed_call!(
        crate::scripts::FAMILY,
        0x005d_bf20,
        crate::scripts::command_queries::axis_vector(e, crate::word_as(strength), impulse as f32)
    );
    typed_call!(
        havok::FAMILY,
        0x0062_7920,
        havok::area_bound::scale_by(e, word_as(direction), word_as(strength))
    );
    let handle = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_1c80,
        crate::cell_refs::operations::tesobjectcell_query(e, crate::word_as(pick))
    );
    typed_call!(
        dispatch::FAMILY,
        0x0048_3710,
        dispatch::refs::nothing_1(e, handle)
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0081_82d0,
        crate::magic::magic_caster::hkp_rigid_body_apply_linear_impulse(
            e,
            crate::word_as(body),
            crate::word_as(direction)
        )
    );
    let handle = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_1c80,
        crate::cell_refs::operations::tesobjectcell_query(e, crate::word_as(pick))
    );
    typed_call!(
        dispatch::FAMILY,
        0x0048_3710,
        dispatch::refs::nothing_1(e, handle)
    );
}

/// `0089ce60`..`0089d0af`: the player's controller rumble and screen effect
/// for a hit that is not blocked.
fn hit_me_player_feedback(e: &mut Engine, s: &mut HitMe) {
    let this = s.this;
    let aggressor = s.aggressor(e);
    let source = s.source(e);
    if this.addr() == s.player {
        if aggressor != 0
            && typed_call!(
                leaf::FAMILY,
                0x0044_ddc0,
                leaf::word_at_8(e, VATS_SINGLETON)
            ) == 0
        {
            let node = e.vcall(aggressor, ACTOR_SLOT_1D0, &args![]).u32();
            let strength = float_setting(e, SETTING_BLOCK_SCREEN_EFFECT);
            let modifier = e.call(IMAGE_SPACE_GET_HIT, &args![]).u32();
            engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0052_99a0,
                crate::cell_refs::scene_effects::form_trigger(
                    e,
                    crate::word_as(modifier),
                    crate::word_as(strength),
                    crate::word_as(node)
                )
            ));
        }
        if !typed_call!(
            interface::FAMILY,
            0x0070_2360,
            interface::interface_cpp::interface_is_in_menu_mode(e)
        )
        .into_ret()
        .bool()
            && !typed_call!(
                game_update::FAMILY,
                0x0052_5430,
                game_update::readers::word_8_set(e, VATS_SINGLETON)
            )
            .into_ret()
            .bool()
        {
            hit_me_rumble(e, SETTING_HIT_RUMBLE_TIME, SETTING_HIT_RUMBLE_PULSE, None);
        }
    } else if aggressor == s.player
        && source == 0
        && !typed_call!(
            interface::FAMILY,
            0x0070_2360,
            interface::interface_cpp::interface_is_in_menu_mode(e)
        )
        .into_ret()
        .bool()
    {
        if !typed_call!(
            game_update::FAMILY,
            0x0052_5430,
            game_update::readers::word_8_set(e, VATS_SINGLETON)
        )
        .into_ret()
        .bool()
        {
            hit_me_rumble(
                e,
                SETTING_HIT_OUT_RUMBLE_TIME,
                SETTING_HIT_OUT_RUMBLE_PULSE,
                None,
            );
        } else if (engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007a_9280,
            crate::interface::records::get_message_menu_entry_b_is_modal(
                e,
                crate::word_as(VATS_SINGLETON)
            )
        ) != 0)
        {
            let scale = x87_mul(
                f64::from(engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x0071_6440,
                    crate::interface::fields::interfacemanager_read_timer_rate(e)
                )),
                e.global::<f64>(THOUSAND_DOUBLE),
            );
            hit_me_rumble(
                e,
                SETTING_HIT_OUT_RUMBLE_TIME,
                SETTING_HIT_OUT_RUMBLE_PULSE,
                Some(scale),
            );
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_10d0,
                crate::cell_refs::queue::set_byte_38(e, crate::word_as(VATS_SINGLETON), 0u8)
            );
        } else {
            let scale = x87_mul(
                f64::from(engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x0071_6440,
                    crate::interface::fields::interfacemanager_read_timer_rate(e)
                )),
                e.global::<f64>(THOUSAND_DOUBLE),
            );
            hit_me_rumble(
                e,
                SETTING_HIT_OUT_RUMBLE_TIME,
                SETTING_HIT_OUT_RUMBLE_PULSE,
                Some(scale),
            );
        }
    }
}

/// `0089d110`..`0089d4f2`: the follower barks, the statistics for the
/// crippled and moved actor, the armor damage and the notices to the combat
/// controller and the combat dialogue manager.
fn hit_me_finish(e: &mut Engine, s: &mut HitMe) {
    let this = s.this;
    let hit = s.hit;
    let aggressor = s.aggressor(e);
    let zero: f64 = e.global(ZERO_DOUBLE);
    if !e.vcall(this.addr(), ACTOR_SLOT_22C, &args![0u32]).bool() {
        if typed_call!(
            FAMILY,
            0x0056_6950,
            super::movement::force_next_update(e, word_as(this))
        )
        .into_ret()
        .bool()
        {
            if s.moved {
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x008d_5cb0,
                    crate::ai::followerbarks::follower_barks_trigger_follower_bark(
                        e,
                        crate::word_as(this),
                        crate::word_as(1u32)
                    )
                );
            } else if s.crippled {
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x008d_5cb0,
                    crate::ai::followerbarks::follower_barks_trigger_follower_bark(
                        e,
                        crate::word_as(this),
                        crate::word_as(2u32)
                    )
                );
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x008d_5cb0,
                    crate::ai::followerbarks::follower_barks_trigger_follower_bark(
                        e,
                        crate::word_as(this),
                        crate::word_as(6u32)
                    )
                );
            }
        }
        let mut base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
        if typed_call!(
            cell_refs::FAMILY,
            0x0056_af40,
            cell_refs::refr_members::leveled_or_templated(e, word_as(this))
        )
        .into_ret()
        .bool()
        {
            let extra = engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x005d_43c0,
                crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                    e,
                    crate::word_as(this)
                )
            );
            base = typed_call!(
                extra_data::FAMILY,
                0x0042_1720,
                extra_data::followers::leveled_creature_word(e, extra)
            )
            .into_ret()
            .u32();
        }
        if aggressor == s.player
            && !typed_call!(
                FAMILY,
                0x0056_6950,
                super::movement::force_next_update(e, word_as(this))
            )
            .into_ret()
            .bool()
        {
            let weapon = s.weapon(e);
            if s.crippled {
                let limb = limb_word(e, hit);
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x005f_5950,
                    crate::forms::challenge::count_event(
                        e,
                        crate::word_as(3u32),
                        crate::word_as(1u32),
                        crate::word_as(base),
                        crate::word_as(weapon),
                        crate::word_as(limb),
                        crate::word_as(3u32),
                        crate::word_as(u32::from(s.weapon_type))
                    )
                );
            }
            if s.moved {
                let limb = limb_word(e, hit);
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x005f_5950,
                    crate::forms::challenge::count_event(
                        e,
                        crate::word_as(3u32),
                        crate::word_as(1u32),
                        crate::word_as(base),
                        crate::word_as(weapon),
                        crate::word_as(limb),
                        crate::word_as(2u32),
                        crate::word_as(u32::from(s.weapon_type))
                    )
                );
            }
        }
    } else if s.not_fleeing
        && typed_call!(
            FAMILY,
            0x0056_6950,
            super::movement::force_next_update(e, word_as(this))
        )
        .into_ret()
        .bool()
        && !engine_core::typed_call!(
            FAMILY,
            0x0087_f3d0,
            super::actor_core_values::get_essential(e, crate::word_as(this))
        )
    {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x008d_5cb0,
            crate::ai::followerbarks::follower_barks_trigger_follower_bark(
                e,
                crate::word_as(this),
                crate::word_as(3u32)
            )
        );
    }
    hit_me_armor_damage(e, this, hit, zero);
    let mut target = aggressor;
    let source = s.source(e);
    if target == 0 && source != 0 {
        let owner = e.vcall(source, REFERENCE_SLOT_168, &args![]).u32();
        if owner != 0
            && engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x005c_a4f0,
                crate::scripts::commands::a::fn_005ca4f0(e, crate::word_as(owner))
            )
        {
            target = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, owner));
        }
    }
    let mut controller = e.vcall(this.addr(), ACTOR_SLOT_428, &args![]).u32();
    if target != 0 {
        e.vcall(this.addr(), ACTOR_SLOT_HIT_NOTICE, &args![target, 0u32]);
    }
    if typed_call!(
        FAMILY,
        0x008a_67f0,
        actor_packages::is_talking(e, word_as(this))
    ) || typed_call!(
        FAMILY,
        0x0093_36c0,
        mobile_object::is_in_dialogue(e, word_as(this))
    ) {
        s.flag_64 = false;
    }
    let now = e.call(IMPORT_GET_TICK_COUNT, &args![]).u32();
    if hit_bark_cooling_down(e, now) {
        s.flag_64 = false;
    }
    let now = e.call(IMPORT_GET_TICK_COUNT, &args![]).u32();
    if e.global::<u32>(HIT_BARK_DEADLINE) < now {
        let start = e.call(IMPORT_GET_TICK_COUNT, &args![]).u32();
        let upper = x87_mul(
            float_setting(e, SETTING_BARK_DELAY_UPPER) as f64,
            e.global::<f64>(THOUSAND_DOUBLE),
        );
        let upper = typed_call!(crt::FAMILY, 0x00ec_62c0, crt::math::ftol2_sse(e, upper))
            .into_ret()
            .u32();
        let lower = x87_mul(
            float_setting(e, SETTING_BARK_DELAY_LOWER) as f64,
            e.global::<f64>(THOUSAND_DOUBLE),
        );
        let lower = typed_call!(crt::FAMILY, 0x00ec_62c0, crt::math::ftol2_sse(e, lower))
            .into_ret()
            .u32();
        let delay = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            FAMILY,
            0x0094_4460,
            super::operations::playercharacter_query_in_order(
                e,
                crate::word_as(lower),
                crate::word_as(upper)
            )
        ))
        .u32();
        e.set_global(HIT_BARK_DEADLINE, start.wrapping_add(delay));
    }
    if controller == 0 {
        controller = e.vcall(this.addr(), ACTOR_SLOT_428, &args![]).u32();
        if controller != 0 {
            engine_core::typed_call!(
                FAMILY,
                0x0097_f7f0,
                super::methods::combatcontroller_invoke_p_combat_state(
                    e,
                    crate::word_as(controller),
                    crate::word_as(target),
                    crate::word_as(s.health)
                )
            );
        }
    }
    if s.flag_64 {
        start_hit_line(e, this.addr(), aggressor, controller);
    }
    typed_call!(
        FAMILY,
        0x008a_5300,
        actor_alert::process_slot_778(e, word_as(this))
    );
}

/// `HitMe`'s combat line (`0x89D4ED`): `CombatDialogueManager::StartDialogue` (`009839b0`) on the
/// manager (`011f1708`) with the hit actor, the aggressor, type 2, subtype 2, flag 1 and the
/// controller.
fn start_hit_line(e: &mut Engine, this: u32, aggressor: u32, controller: u32) {
    let manager = e.global::<u32>(COMBAT_DIALOGUE_MANAGER);
    let _said = engine_core::typed_call!(super::FAMILY,0x0098_39b0,super::dialogue::start_line(e,crate::word_as(manager),crate::word_as(this),crate::word_as(aggressor),crate::word_as(2u32),crate::word_as(2u32),crate::word_as(1u32),crate::word_as(controller)); words manager, this, aggressor, 2u32, 2u32, 1u32, controller);
}

/// `HitMe`'s cooldown test of the hit's combat line (`0x89D425`): the deadline (`011df684`) is
/// after `now`.
fn hit_bark_cooling_down(e: &mut Engine, now: u32) -> bool {
    e.global::<u32>(HIT_BARK_DEADLINE) > now
}

/// The `this` of [`MESSAGE_TEXT`] for the first lookup of `fn_008a4af0`.
const HIT_NAME_SOURCE_FIRST: u32 = 0x011c_c83c;
/// The `this` of [`MESSAGE_TEXT`] for the fall-back lookup.
const HIT_NAME_SOURCE_FALLBACK: u32 = 0x011c_c8cc;
/// The `float` settings `fn_008a4af0` reads through `00450410` (the `this`
/// of each call): the pair behind the first amount ...
const HIT_SETTING_FIRST_A: u32 = 0x011c_c77c;
const HIT_SETTING_FIRST_B: u32 = 0x011c_c86c;
/// ... and the pair behind the second amount.
const HIT_SETTING_SECOND_A: u32 = 0x011c_c860;
const HIT_SETTING_SECOND_B: u32 = 0x011c_c7dc;
/// `100.0` as a `double`: the limit of the first percentage.
const HIT_LIMIT_DOUBLE: u32 = 0x0101_7a40;
/// `100.0f`: what the first percentage becomes above the limit.
const HIT_LIMIT_FLOAT: u32 = 0x0101_6410;
/// `0.01` as a `double`.
const HIT_PERCENT_SCALE: u32 = 0x0101_6408;
/// `75.0` as a `double`: a second amount above it clears the first.
const HIT_SECOND_CUTOFF: u32 = 0x0107_31a8;
/// `0.0` as a `double`.
const HIT_ZERO_DOUBLE: u32 = 0x0101_2060;
/// `1.0` as a `double`.
const HIT_ONE_DOUBLE: u32 = 0x0101_2070;
/// `30.0f`: handed to `008a50d0`.
const HIT_REACH: u32 = 0x0101_8f5c;
/// `00571530`: thiscall on the actor, takes what `0043fcd0` returned and a
/// word; returns a word.
const HIT_ACTOR_WORKER_571530: u32 = 0x0057_1530;
/// `00cb9320`: cdecl, takes the first object `004aae30` found, a vector and
/// a word.
/// `"Hit At %s\r\n"`.
const HIT_AT_FORMAT: u32 = 0x0108_4d8c;

// Typed from 008a4af0
pub fn actor_hit_me_ov2(
    e: &mut Engine,
    this: Ptr<Actor>,
    source: Ptr<Actor>,
    percent: f32,
    second_amount: f32,
    offset_a: u32,
    offset_b: u32,
) {
    // The exe aligns `EBP` to 16 bytes, with `SUB ESP,0x150` under it.
    e.with_stack(0x150 + 0x10, |e, raw| {
        let ebp = (raw.addr() + 0x150 + 0xf) & !0xf;
        hit_me_ov2_body(
            e,
            this,
            source,
            (percent, second_amount),
            (offset_a, offset_b),
            ebp,
        );
    });
}

/// `fn_008a4af0` proper; `locals` is zeroed memory for the vectors and
/// objects the exe keeps on its stack.
fn hit_me_ov2_body(
    e: &mut Engine,
    this: Ptr<Actor>,
    source: Ptr<Actor>,
    (mut percent, second_amount): (f32, f32),
    (offset_a, offset_b): (u32, u32),
    ebp: u32,
) {
    // The locals at their offsets under the exe's aligned `EBP`.
    let first_point = ebp - 0x1c;
    let second_point = ebp - 0x28;
    let direction = ebp - 0x50;
    let temp_a = ebp - 0x38;
    let temp_b = ebp - 0x44;
    let subtract_temp = ebp - 0x5c;
    let scaled = ebp - 0xa8;
    let color = ebp - 0xb8;
    let small_temp = ebp - 0xe4;
    let copy_a = ebp - 0x100;
    let ray = ebp - 0x110;
    let ray_vector = ebp - 0x120;
    let scaled_second = ebp - 0x138;
    let copy_b = ebp - 0x150;
    let collision = typed_call!(
        dispatch::FAMILY,
        0x0043_fcd0,
        dispatch::scene::reference_3d(e, word_as(this))
    )
    .into_ret()
    .u32();
    if typed_call!(
        FAMILY,
        0x008a_ce90,
        actor_life_state::is_ghost(e, this.cast())
    ) != 0
    {
        return;
    }
    let first_name = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004c_69f0,
        crate::dispatch::forward::inventorychanges_forward_string_object_to_chars(
            e,
            crate::word_as(HIT_NAME_SOURCE_FIRST)
        )
    );
    let found = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004a_ae30,
        crate::dispatch::forward::bipedanim_forward_find_object_by_name(
            e,
            crate::word_as(collision),
            crate::word_as(first_name)
        )
    )
    .addr();
    let node = e.vcall(source.addr(), ACTOR_SLOT_1D0, &args![]).u32();
    if node != 0 {
        let rotation = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0046_1130,
            crate::forms::unplaced_members::member_68(e, crate::word_as(node))
        );
        let result = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0052_4c40,
            crate::forms::file_records::tesobjectweap_query_matrix_multiply_vector(
                e,
                crate::word_as(rotation),
                crate::word_as(temp_a),
                crate::word_as(offset_a)
            )
        )
        .addr();
        copy_vector(e, result, first_point);
        let rotation = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0046_1130,
            crate::forms::unplaced_members::member_68(e, crate::word_as(node))
        );
        let result = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0052_4c40,
            crate::forms::file_records::tesobjectweap_query_matrix_multiply_vector(
                e,
                crate::word_as(rotation),
                crate::word_as(temp_b),
                crate::word_as(offset_b)
            )
        )
        .addr();
        copy_vector(e, result, second_point);
    }
    let result = typed_call!(
        pathing::FAMILY,
        0x0043_9ef0,
        pathing::point::subtract(
            e,
            word_as(second_point),
            word_as(subtract_temp),
            word_as(first_point)
        )
    )
    .into_ret()
    .u32();
    copy_vector(e, result, direction);
    typed_call!(
        dispatch::FAMILY,
        0x004a_0c10,
        dispatch::math::normalize(e, word_as(direction))
    );
    if found == 0 {
        return;
    }
    if percent as f64 > e.global::<f64>(HIT_LIMIT_DOUBLE) {
        percent = e.global::<f32>(HIT_LIMIT_FLOAT);
    }
    let high = hit_setting(e, HIT_SETTING_FIRST_A);
    let low = hit_setting(e, HIT_SETTING_FIRST_B);
    let span = to_float(high as f64 - low as f64);
    let step = span as f64 * percent as f64 * e.global::<f64>(HIT_PERCENT_SCALE);
    let low = hit_setting(e, HIT_SETTING_FIRST_B);
    let mut first = to_float(low as f64 + step);
    let high = hit_setting(e, HIT_SETTING_SECOND_A);
    let low = hit_setting(e, HIT_SETTING_SECOND_B);
    let span = to_float(high as f64 - low as f64);
    let step = span as f64 * second_amount as f64;
    let low = hit_setting(e, HIT_SETTING_SECOND_B);
    let second = to_float(low as f64 + step);
    if second_amount as f64 > e.global::<f64>(HIT_SECOND_CUTOFF) {
        first = 0.0;
    }
    let zero = e.global::<f64>(HIT_ZERO_DOUBLE);
    if first as f64 == zero && second as f64 == zero {
        return;
    }
    let mut full_hit = true;
    if this.addr() == e.global::<u32>(PLAYER_CHARACTER) {
        full_hit = typed_call!(
            game_update::FAMILY,
            0x004e_af60,
            game_update::readers::third_person(e, word_as(this))
        )
        .into_ret()
        .bool();
    }
    if !e.vcall(this.addr(), ACTOR_SLOT_230, &args![]).bool() && full_hit {
        let mut limb = 0u32;
        let controller = typed_call!(
            FAMILY,
            0x0093_06d0,
            super::mobile_object::char_controller(e, word_as(this))
        )
        .into_ret()
        .u32();
        if controller != 0 {
            limb = typed_call!(
                FAMILY,
                0x008a_5170,
                super::actor_update::flag_bit_0(e, word_as(controller + 0x410))
            )
            .into_ret()
            .u32()
                & 0xff;
        }
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_b250,
            crate::havok::blend_controller::bhk_blend_controller_do_hit(
                e,
                crate::word_as(found),
                0.0f32,
                crate::word_as(limb)
            )
        );
    }
    if first as f64 != zero {
        typed_call!(
            dispatch::FAMILY,
            0x0045_bb20,
            dispatch::math::times(e, word_as(direction), word_as(scaled), word_as(first))
        );
        if engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_03f0,
            crate::cell_refs::methods::tes_query_setting_value_address_int(
                e,
                crate::word_as(DEBUG_DRAW_SETTING)
            )
        ) as i32
            > 0
        {
            let zero_f = 0.0f32;
            let one_f = 1.0f32;
            typed_call!(
                extra_data::FAMILY,
                0x0041_4430,
                extra_data::records::color_new(e, color, zero_f, zero_f, zero_f, zero_f)
            );
            let made = if e.vcall(source.addr(), ACTOR_SLOT_360, &args![]).bool() {
                typed_call!(
                    extra_data::FAMILY,
                    0x0041_4430,
                    extra_data::records::color_new(e, ebp - 0xc8, zero_f, zero_f, one_f, one_f)
                )
                .into_ret()
            } else {
                typed_call!(
                    extra_data::FAMILY,
                    0x0041_4430,
                    extra_data::records::color_new(e, ebp - 0xd8, one_f, zero_f, zero_f, one_f)
                )
                .into_ret()
            }
            .u32();
            for word in 0..4 {
                let value = e.mem.u32(made + 4 * word);
                e.mem.set_u32(color + 4 * word, value);
            }
            let width = e.global::<f32>(ARROW_WIDTH_SCALE);
            let arrow_vector = typed_call!(
                dispatch::FAMILY,
                0x0045_bb20,
                dispatch::math::times(e, word_as(scaled), word_as(small_temp), word_as(width))
            )
            .into_ret()
            .u32();
            let arrow = engine_core::typed_call!(
                crate::geometry::FAMILY,
                0x00c5_9a50,
                crate::geometry::test_objects::direction_arrow(
                    e,
                    crate::word_as(arrow_vector),
                    crate::word_as(color)
                )
            );
            typed_call!(
                animation::FAMILY,
                0x0044_0460,
                animation::bone::set_translate(e, word_as(arrow), word_as(second_point))
            );
            let seconds = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_0410,
                crate::cell_refs::methods::tes_query_setting_value_address_float(
                    e,
                    crate::word_as(DEBUG_DRAW_DURATION)
                )
            );
            let tes = e.global::<u32>(TES_SINGLETON);
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_8e20,
                crate::cell_refs::tes_p2::tes_add_temp_debug_object(
                    e,
                    crate::word_as(tes),
                    crate::word_as(arrow),
                    crate::word_as(seconds)
                )
            );
        }
        if full_hit {
            // The exe constructs `copy_a`, `ray` and `ray_vector` with
            // constructors (`006815c0`, `006240d0`) that do nothing.
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_3fc0,
                crate::cell_refs::reference_lifecycle::tesobjectcell_initialize(
                    e,
                    crate::word_as(copy_a),
                    crate::word_as(scaled)
                )
            );
            typed_call!(
                dispatch::FAMILY,
                0x004a_3e00,
                dispatch::math::havok_vector(e, word_as(ray_vector), word_as(second_point))
            );
            typed_call!(
                FAMILY,
                0x008a_50f0,
                actor_alert::copy_xyz_from(e, word_as(ray), word_as(ray_vector))
            );
            let reach = e.global::<f32>(HIT_REACH);
            typed_call!(
                FAMILY,
                0x008a_50d0,
                actor_alert::set_lane_3(e, word_as(ray), word_as(reach))
            );
            let mut picked = 0u32;
            let result = engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c8_06b0,
                crate::havok::entity_simulation::bhkutilfunctions_update_frame_bytes(
                    e,
                    crate::word_as(collision),
                    crate::word_as(ray),
                    crate::word_as(0u32)
                )
            );
            if result != 0 {
                let proxy = typed_call!(
                    dispatch::FAMILY,
                    0x004a_e750,
                    dispatch::scene::character_proxy(e, word_as(result))
                )
                .into_ret()
                .u32();
                let body = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x004b_5a20,
                    crate::forms::operations::cast_collision_property(e, crate::word_as(proxy))
                );
                if body != 0 {
                    picked = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, body));
                }
            }
            if picked == 0 {
                let name = engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x004c_69f0,
                    crate::dispatch::forward::inventorychanges_forward_string_object_to_chars(
                        e,
                        crate::word_as(HIT_NAME_SOURCE_FALLBACK)
                    )
                );
                picked = engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x004a_ae30,
                    crate::dispatch::forward::bipedanim_forward_find_object_by_name(
                        e,
                        crate::word_as(collision),
                        crate::word_as(name)
                    )
                )
                .addr();
            }
            if picked != 0 {
                let object = typed_call!(
                    extra_data::FAMILY,
                    0x0041_3f40,
                    extra_data::records::plane_center(e, picked)
                )
                .into_ret()
                .u32();
                let text = engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x0043_b1b0,
                    crate::dispatch::forward::modelloader_forward(e, crate::word_as(object))
                );
                typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words HIT_AT_FORMAT, text);
            }
            engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_9320, crate::havok::constraints_and_entities::bhkforcecontroller_agent::first_add_force_creates_a_controller_and_stores_the_scaled_vector(e,crate::word_as(found),crate::word_as(copy_a),crate::word_as(picked)));
        }
    }
    if second as f64 != zero && full_hit {
        let one = e.global::<f64>(HIT_ONE_DOUBLE);
        let x = to_float(e.mem.f32(direction) as f64 + one);
        e.mem.set_f32(direction, x);
        let y = to_float(e.mem.f32(direction + 4) as f64 + one);
        e.mem.set_f32(direction + 4, y);
        typed_call!(
            dispatch::FAMILY,
            0x004a_0c10,
            dispatch::math::normalize(e, word_as(direction))
        );
        typed_call!(
            dispatch::FAMILY,
            0x0045_bb20,
            dispatch::math::times(
                e,
                word_as(direction),
                word_as(scaled_second),
                word_as(first)
            )
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_3fc0,
            crate::cell_refs::reference_lifecycle::tesobjectcell_initialize(
                e,
                crate::word_as(copy_b),
                crate::word_as(scaled_second)
            )
        );
        let word = typed_call!(FAMILY, 0x008a_5190, actor_alert::global_11c6254(e));
        let picked = e
            .call(HIT_ACTOR_WORKER_571530, &args![this, collision, word])
            .u32();
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_9320, crate::havok::constraints_and_entities::bhkforcecontroller_agent::first_add_force_creates_a_controller_and_stores_the_scaled_vector(e,crate::word_as(found),crate::word_as(copy_b),crate::word_as(picked)));
    }
}

/// Reads the `float` setting whose object is at `setting` (`00450410`).
fn hit_setting(e: &mut Engine, setting: u32) -> f32 {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_0410,
        crate::cell_refs::methods::tes_query_setting_value_address_float(
            e,
            crate::word_as(setting)
        )
    )
}
