//! `TESObjectREFR` inventory and container helper methods (`00574900` to `00575590`).
//!
//! Preserves all xNVSE and JIP LN NVSE hook points (`e.site(0x0057_515a, ...)` and
//! `e.mark_caller_word(Hook::MarkScriptEvent, ...)`). No floating-point operations are present.

use super::super::{
    actor_inventory, bgsammoform, component_queries, fields, inventory_stacks, operations, tesform,
    FAMILY,
};
use crate::{
    ai, ai_queries, cell_refs, crt, dispatch, draw, extra_data, interface, refr_3d, scene, scripts,
    sky,
};
use engine_core::extend::Hook;
use engine_core::typed::leaf;
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

/// Global pointer addresses.
const PLAYER_GLOBAL: u32 = 0x011d_ea3c;
const BGS_SAVE_LOAD_GAME: u32 = 0x011d_df38;
const DATA_HANDLER_GLOBAL: u32 = 0x011c_3f2c;
const SAVE_LOAD_GAME_GLOBAL: u32 = 0x011d_e45c;

/// Overridable and non-native callees kept as `e.call`.
const START_FAST_ITER: u32 = 0x004c_a200;
const WEAPON_GET_AMMO: u32 = 0x0052_5980;
const WEAPON_GET_AMMO_PART: u32 = 0x0052_5a90;
const CELL_ADD_ACTIVE_REF: u32 = 0x0054_5560;
const CELL_REMOVE_ACTIVE_REF: u32 = 0x0054_5590;
const SCRIPT_RUN: u32 = 0x005a_c1e0;
const SCRIPT_SET_ACTION_FLAG: u32 = 0x005a_c750;
const PLAYER_NOTIFY: u32 = 0x005f_5950;

/// Virtual slot `0x100` (`IsActor` / mobile check).
const SLOT_IS_ACTOR: u32 = 0x100;

/// Helper for `TESObjectREFR::HasContainer` (`0055d310`).
#[inline]
fn has_container(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(
        cell_refs::FAMILY,
        0x0055_d310,
        cell_refs::script::has_container(e, this.addr())
    )
}

/// Helper for `InventoryChanges::GetInventoryChanges` (`004bf220`).
#[inline]
fn get_inventory_changes(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(
        FAMILY,
        0x004b_f220,
        component_queries::inventory_changes_get_inventory_changes(e, this.addr())
    )
}

/// Helper for reading `this + 0x44` (`ExtraDataList` address via `005d43c0`).
#[inline]
fn extra_data_list(e: &mut Engine, object: u32) -> u32 {
    typed_call!(
        scripts::FAMILY,
        0x005d_43c0,
        scripts::fields::tesscriptfunctions_member_address_at_44(e, object)
    )
}

/// Shared cell-notification preamble for `00574b30` and `00574fa0`.
fn notify_cell_if_needed(
    e: &mut Engine,
    this: Ptr,
    item_predicate: impl FnOnce(&mut Engine) -> bool,
) {
    let reference = this.addr();
    if e.vcall(reference, SLOT_IS_ACTOR, &[]).bool()
        && !typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, this))
    {
        return;
    }
    if typed_call!(
        ai_queries::FAMILY,
        0x008d_6f30,
        ai_queries::queries::word_at_40(e, reference)
    ) == 0
    {
        return;
    }
    if !item_predicate(e) {
        return;
    }
    if typed_call!(
        cell_refs::FAMILY,
        0x0056_56d0,
        cell_refs::refr_animation::has_script_or_inventory(e, reference)
    ) != 0
    {
        return;
    }
    let cell = typed_call!(
        ai_queries::FAMILY,
        0x008d_6f30,
        ai_queries::queries::word_at_40(e, reference)
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_5560,
        crate::cell_refs::cell_object::fn_00545560(e, crate::word_as(cell), crate::word_as(this))
    );
}

// Typed from 00574900
/// Reads the byte at `this + 0x81`.
pub fn ref_byte_at_81(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr().wrapping_add(0x81))
}

// Typed from 00574920
/// Resets a reference's inventory changes and cleans up its dropped-item list.
pub fn ref_reset_inventory(e: &mut Engine, this: Ptr, mut keep_extras: u8) {
    let reference = this.addr();
    let holder = e.mem.u32(BGS_SAVE_LOAD_GAME);
    if !typed_call!(
        extra_data::FAMILY,
        0x0042_ce10,
        extra_data::classes::flag_2_of_244(e, holder)
    ) && typed_call!(
        cell_refs::FAMILY,
        0x0057_7de0,
        cell_refs::methods::tesobjectrefr_test_in_order(e, this)
    ) {
        keep_extras = 1;
    }
    if has_container(e, this) == 0 {
        return;
    }
    let changes = if keep_extras != 0 {
        let changes = get_inventory_changes(e, this);
        typed_call!(
            FAMILY,
            0x004d_17a0,
            inventory_stacks::collect_leveled_extras(e, crate::word_as(changes))
        );
        changes
    } else {
        let list = extra_data_list(e, reference);
        typed_call!(
            extra_data::FAMILY,
            0x0041_aeb0,
            extra_data::setters::remove_container_changes(e, list)
        );
        get_inventory_changes(e, this)
    };
    if e.vcall(reference, SLOT_IS_ACTOR, &[]).bool() {
        typed_call!(
            ai::FAMILY,
            0x008a_dc50,
            ai::actor_life_state::process_slots_160_168(e, this)
        );
    }
    typed_call!(
        FAMILY,
        0x004d_1440,
        inventory_stacks::collect_leveled_objects(e, crate::word_as(changes))
    );
    if keep_extras == 0 {
        typed_call!(
            FAMILY,
            0x004d_1610,
            inventory_stacks::convert_container_objects(e, crate::word_as(changes))
        );
    }
    typed_call!(
        FAMILY,
        0x004d_1960,
        inventory_stacks::collect_scripted_stacks(e, crate::word_as(changes))
    );
    if typed_call!(
        extra_data::FAMILY,
        0x0042_cde0,
        extra_data::classes::list_at_is_empty(e, changes)
    ) {
        let list = extra_data_list(e, reference);
        typed_call!(
            extra_data::FAMILY,
            0x0041_aeb0,
            extra_data::setters::remove_container_changes(e, list)
        );
    }
    let list = extra_data_list(e, reference);
    let dropped = typed_call!(
        extra_data::FAMILY,
        0x0041_df90,
        extra_data::links::dropped_item_list(e, list)
    );
    if dropped == 0 {
        return;
    }
    loop {
        if typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, dropped)) {
            break;
        }
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, dropped));
        let item = e.mem.u32(slot);
        let item_list = extra_data_list(e, item);
        typed_call!(
            extra_data::FAMILY,
            0x0041_de40,
            extra_data::links::add_dropped_item(e, item_list, 0)
        );
        if !e.vcall(item, 0x160, &[]).bool() {
            typed_call!(
                refr_3d::FAMILY,
                0x0057_2270,
                refr_3d::queries::tes_object_refr_mark_as_deleted(e, Ptr::new(item))
            );
        }
        typed_call!(
            sky::FAMILY,
            0x0063_f7b0,
            sky::runs::pop_first_node(e, Ptr::new(dropped))
        );
    }
}

// Typed from 00574a80
/// Equips an item on `this` through its inventory changes (`004bffe0`), notifying the player HUD
/// and marking script action flag `1` when container data exists.
pub fn ref_equip_item(
    e: &mut Engine,
    this: Ptr,
    item: u32,
    count: u32,
    extra: u32,
    _unused: u32,
) -> bool {
    if has_container(e, this) == 0 {
        return false;
    }
    let changes = get_inventory_changes(e, this);
    if this.addr() == e.global::<u32>(PLAYER_GLOBAL) {
        for kind in [10u32, 6] {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x005f_5950,
                crate::forms::challenge::count_event(
                    e,
                    crate::word_as(kind),
                    crate::word_as(count),
                    crate::word_as(item),
                    crate::word_as(0u32),
                    crate::word_as(0u32),
                    crate::word_as(0u32),
                    crate::word_as(0u32)
                )
            );
        }
    }
    {
        let _caller = e.mark_caller_word(Hook::MarkScriptEvent, item);
        e.call(SCRIPT_SET_ACTION_FLAG, &args![this, extra, 1u32]);
    }
    typed_call!(
        FAMILY,
        0x004b_ffe0,
        actor_inventory::equip_item(
            e,
            crate::word_as(changes),
            item,
            count as i32,
            this.addr(),
            extra,
            0u8,
            0u8
        )
    );
    true
}

// Typed from 00574b30
/// Picks up or adds a world item reference into `this`'s container, handling embedded item-change
/// merges, projectile/weapon ammo extraction (including scripted ammo setup), plain reference add,
/// and persistence marking.
pub fn ref_pick_up_item(
    e: &mut Engine,
    this: Ptr,
    item: Ptr,
    count: u32,
    first_flag: u8,
    second_flag: u8,
) {
    let reference = this.addr();
    if has_container(e, this) == 0 {
        return;
    }
    notify_cell_if_needed(e, this, |e| {
        typed_call!(
            cell_refs::FAMILY,
            0x0056_56d0,
            cell_refs::refr_animation::has_script_or_inventory(e, item.addr())
        ) != 0
    });
    if reference == e.mem.u32(PLAYER_GLOBAL) {
        let base_form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, item));
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005f_5950,
            crate::forms::challenge::count_event(
                e,
                crate::word_as(10u32),
                crate::word_as(count),
                crate::word_as(base_form),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );
        let base_form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, item));
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005f_5950,
            crate::forms::challenge::count_event(
                e,
                crate::word_as(6u32),
                crate::word_as(count),
                crate::word_as(base_form),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );
    }
    let item_list = extra_data_list(e, item.addr());
    {
        let _caller = e.mark_caller_word(Hook::MarkScriptEvent, item.addr());
        e.call(SCRIPT_SET_ACTION_FLAG, &args![this, item_list, 1u32]);
    }
    let changes = get_inventory_changes(e, this);
    let mut use_plain = true;
    if e.vcall(item.addr(), 0x224, &[]).bool() {
        use_plain = false;
        if typed_call!(
            dispatch::FAMILY,
            0x009d_9f00,
            dispatch::lifecycle::get_field_144(e, item)
        ) != 0
        {
            let block = typed_call!(crt::FAMILY, 0x0040_1000, crt::crt_a::operator_new(e, 0xc));
            let change = if !block.is_null() {
                let source = typed_call!(
                    dispatch::FAMILY,
                    0x009d_9f00,
                    dispatch::lifecycle::get_field_144(e, item)
                );
                typed_call!(
                    FAMILY,
                    0x004b_c650,
                    inventory_stacks::copy_item_change(
                        e,
                        crate::word_as(block),
                        crate::word_as(source)
                    )
                )
                .addr()
            } else {
                0
            };
            if change != 0
                && typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, change)) != 0
            {
                let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, change));
                let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                if e.mem.u32(slot) != 0 {
                    let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, change));
                    let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                    let first = e.mem.u32(slot);
                    {
                        let _caller = e.mark_caller_word(Hook::MarkScriptEvent, item.addr());
                        e.call(SCRIPT_SET_ACTION_FLAG, &args![this, first, 1u32]);
                    }
                }
            }
            typed_call!(
                FAMILY,
                0x004c_3380,
                actor_inventory::merge_changes(e, crate::word_as(changes), change, 1u8)
            );
        } else if typed_call!(
            scene::FAMILY,
            0x0047_6c90,
            scene::frame::word_at_f8(e, item)
        ) != 0
        {
            let mut weapon = typed_call!(
                scene::FAMILY,
                0x0047_6c90,
                scene::frame::word_at_f8(e, item)
            );
            if e.call(WEAPON_GET_AMMO_PART, &args![weapon, 0u32]).u32() != 0 {
                let part = e.call(WEAPON_GET_AMMO_PART, &args![weapon, 0u32]).u32();
                if typed_call!(
                    FAMILY,
                    0x004f_d400,
                    fields::read_u32_at_a0(e, Ptr::new(part))
                ) != 0
                {
                    let part = e.call(WEAPON_GET_AMMO_PART, &args![weapon, 0u32]).u32();
                    weapon = typed_call!(
                        FAMILY,
                        0x004f_d400,
                        fields::read_u32_at_a0(e, Ptr::new(part))
                    );
                }
            }
            let ammo = if typed_call!(
                FAMILY,
                0x004c_0bf0,
                operations::inventorychanges_test_in_order(e, Ptr::new(weapon))
            ) {
                weapon
            } else {
                let owner = if e.vcall(reference, SLOT_IS_ACTOR, &[]).bool() {
                    reference
                } else {
                    0
                };
                e.call(WEAPON_GET_AMMO, &args![weapon, owner]).u32()
            };
            if ammo != 0 {
                let script = typed_call!(
                    cell_refs::FAMILY,
                    0x0048_26d0,
                    cell_refs::script::form_script(e, ammo)
                );
                if script != 0 {
                    let block =
                        typed_call!(crt::FAMILY, 0x0040_1000, crt::crt_a::operator_new(e, 0x20));
                    let list = if !block.is_null() {
                        typed_call!(
                            cell_refs::FAMILY,
                            0x0041_0360,
                            cell_refs::extra_list::data_list_new(e, block.addr())
                        )
                    } else {
                        0
                    };
                    typed_call!(
                        extra_data::FAMILY,
                        0x0041_9ad0,
                        extra_data::access::set_count(e, list, 1u16)
                    );
                    if list != 0
                        && typed_call!(
                            extra_data::FAMILY,
                            0x0041_8800,
                            extra_data::access::script(e, list)
                        ) == 0
                    {
                        typed_call!(
                            extra_data::FAMILY,
                            0x0041_9ed0,
                            extra_data::access::set_script(e, list, script)
                        );
                        let locals_init = typed_call!(
                            scripts::FAMILY,
                            0x005a_bf60,
                            scripts::tesscript::fn_005abf60(e, crate::word_as(script))
                        );
                        typed_call!(
                            extra_data::FAMILY,
                            0x0041_9f80,
                            extra_data::access::set_script_locals(e, list, locals_init.addr())
                        );
                        let temp_block = typed_call!(
                            crt::FAMILY,
                            0x0040_1000,
                            crt::crt_a::operator_new(e, 0x68)
                        );
                        let temporary = if !temp_block.is_null() {
                            typed_call!(
                                cell_refs::FAMILY,
                                0x0055_a2f0,
                                cell_refs::operations::tes_object_refr_tes_object_refr(
                                    e, temp_block
                                )
                            )
                            .addr()
                        } else {
                            0
                        };
                        typed_call!(FAMILY, 0x0048_4490, tesform::set_temporary(e, temporary));
                        let locals = typed_call!(
                            extra_data::FAMILY,
                            0x0041_8830,
                            extra_data::access::script_locals(e, list)
                        );
                        e.call(SCRIPT_RUN, &args![script, temporary, locals, 0u32, 0u32]);
                        if temporary != 0 {
                            e.vcall(temporary, 0x10, &args![1u32]);
                        }
                    }
                    {
                        let _caller = e.mark_caller_word(Hook::MarkScriptEvent, item.addr());
                        e.call(SCRIPT_SET_ACTION_FLAG, &args![this, list, 1u32]);
                    }
                    typed_call!(
                        FAMILY,
                        0x004c_29a0,
                        actor_inventory::add_object(e, crate::word_as(changes), ammo, list, 1i32)
                    );
                } else {
                    typed_call!(
                        FAMILY,
                        0x004c_29a0,
                        actor_inventory::add_object(e, crate::word_as(changes), ammo, 0u32, 1i32)
                    );
                }
            }
        }
    }
    if use_plain {
        typed_call!(
            FAMILY,
            0x004c_1c90,
            actor_inventory::add_reference(
                e,
                crate::word_as(changes),
                item.addr(),
                count as i32,
                u32::from(first_flag),
                second_flag
            )
        );
    }
    if typed_call!(
        cell_refs::FAMILY,
        0x0056_53d0,
        cell_refs::refr_animation::get_ref_persists(e, item.addr())
    ) {
        let list = extra_data_list(e, item.addr());
        typed_call!(
            extra_data::FAMILY,
            0x0041_c7f0,
            extra_data::cell_data::set_reference_pointer(e, list, reference)
        );
        e.vcall(item.addr(), 0x48, &args![0x400u32]);
    }
}

// Typed from 00574fa0
/// Adds `count` copies of `item` (with `extra_list`) to `this`'s container, notifying cell/player
/// and marking script action flag `1`.
pub fn ref_add_item(e: &mut Engine, this: Ptr, item: Ptr, extra_list: u32, count: u32) {
    let reference = this.addr();
    if has_container(e, this) == 0 {
        return;
    }
    notify_cell_if_needed(e, this, |e| {
        typed_call!(
            cell_refs::FAMILY,
            0x0048_26d0,
            cell_refs::script::form_script(e, item.addr())
        ) != 0
    });
    if reference == e.mem.u32(PLAYER_GLOBAL) {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005f_5950,
            crate::forms::challenge::count_event(
                e,
                crate::word_as(10u32),
                crate::word_as(count),
                crate::word_as(item),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005f_5950,
            crate::forms::challenge::count_event(
                e,
                crate::word_as(6u32),
                crate::word_as(count),
                crate::word_as(item),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );
    }
    {
        let _caller = e.mark_caller_word(Hook::MarkScriptEvent, item.addr());
        e.call(SCRIPT_SET_ACTION_FLAG, &args![this, extra_list, 1u32]);
    }
    let changes = get_inventory_changes(e, this);
    typed_call!(
        FAMILY,
        0x004c_29a0,
        actor_inventory::add_object(
            e,
            crate::word_as(changes),
            item.addr(),
            extra_list,
            count as i32
        )
    );
}

// Typed from 005750a0
/// Removes items from `this`'s container (`004c37d0`), invokes the `0x0057515a` drop-hook seam,
/// handles Rock-It Launcher ammo return and NPC weapon re-equip, and updates cell active-ref state.
#[allow(clippy::too_many_arguments)]
pub fn ref_remove_item(
    e: &mut Engine,
    this: Ptr,
    item: Ptr,
    extra_list: u32,
    count: u32,
    keep_ownership: u8,
    drop_flag: u8,
    target_container: u32,
    drop_pos: u32,
    drop_rot: u32,
    arg_28: u8,
    arg_2c: u8,
) -> u32 {
    let reference = this.addr();
    if item.is_null() {
        return 0;
    }
    if has_container(e, this) == 0 {
        return 0;
    }
    let mut had_script_or_inv = 0u8;
    if !e.vcall(reference, SLOT_IS_ACTOR, &[]).bool()
        && typed_call!(
            ai_queries::FAMILY,
            0x008d_6f30,
            ai_queries::queries::word_at_40(e, reference)
        ) != 0
    {
        had_script_or_inv = typed_call!(
            cell_refs::FAMILY,
            0x0056_56d0,
            cell_refs::refr_animation::has_script_or_inventory(e, reference)
        );
    }
    {
        let _caller = e.mark_caller_word(Hook::MarkScriptEvent, item.addr());
        e.call(SCRIPT_SET_ACTION_FLAG, &args![this, extra_list, 4u32]);
    }
    let changes = get_inventory_changes(e, this);
    let result = typed_call!(
        FAMILY,
        0x004c_37d0,
        actor_inventory::remove_items(
            e,
            crate::word_as(changes),
            reference,
            item.addr(),
            keep_ownership,
            count as i32,
            extra_list,
            drop_flag,
            target_container,
            drop_pos,
            drop_rot,
            arg_28,
            arg_2c,
            0u32
        )
    );
    // Preserve xNVSE's DroppedItemHook seam (`0x0057515a`).
    e.site(0x0057_515a, &[reference, item.addr(), result]);
    if e.vcall(reference, SLOT_IS_ACTOR, &[]).bool() {
        let actor = reference;
        if actor != 0
            && e.vcall(actor, 0x360, &[]).bool()
            && typed_call!(
                dispatch::FAMILY,
                0x0040_1170,
                dispatch::form_words::byte_at_4(e, item)
            ) == 0x28
            && typed_call!(
                FAMILY,
                0x0047_4a80,
                bgsammoform::bgs_ammo_form_is_rock_it_launcher(
                    e,
                    Ptr::new(item.addr().wrapping_add(0xa4))
                )
            )
            && typed_call!(
                ai::FAMILY,
                0x0057_5610,
                ai::actor_core::item_count_in_container(e, Ptr::new(actor), item.addr())
            ) == 0
        {
            let player = e.mem.u32(PLAYER_GLOBAL);
            typed_call!(
                ai::FAMILY,
                0x0096_91d0,
                ai::playercharacter_p4::player_character_return_rock_it_ammo(
                    e,
                    crate::word_as(player)
                )
            );
        }
        if actor != 0
            && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) != 0
            && !e.vcall(actor, 0x22c, &args![0u32]).bool()
            && reference != e.mem.u32(PLAYER_GLOBAL)
            && !typed_call!(
                interface::FAMILY,
                0x0070_5020,
                interface::interface_cpp::fn_00705020(e)
            )
            && !typed_call!(
                interface::FAMILY,
                0x0070_5000,
                interface::interface_cpp::fn_00705000(e)
            )
        {
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
            e.vcall(process, 0x17c, &args![item, extra_list]);
            if typed_call!(
                dispatch::FAMILY,
                0x0040_1170,
                dispatch::form_words::byte_at_4(e, item)
            ) == 0x28
                && typed_call!(
                    ai_queries::FAMILY,
                    0x0049_3bb0,
                    ai_queries::queries::byte_at_104(e, actor)
                ) == 0
            {
                let entry = e.vcall(actor, 0x3bc, &args![6u32]).u32();
                if entry != 0 {
                    let immediate = typed_call!(
                        interface::FAMILY,
                        0x0070_2360,
                        interface::interface_cpp::interface_is_in_menu_mode(e)
                    ) && typed_call!(
                        ai::FAMILY,
                        0x0056_6950,
                        ai::movement::force_next_update(e, Ptr::new(actor))
                    ) != 0;
                    let object = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
                    if immediate {
                        typed_call!(
                            ai::FAMILY,
                            0x0088_c830,
                            ai::actor_p2_equip::equip_object(
                                e,
                                Ptr::new(actor),
                                Ptr::new(object),
                                1i32,
                                Ptr::new(0),
                                1u8,
                                0u8,
                                1u8
                            )
                        );
                    } else {
                        typed_call!(
                            ai::FAMILY,
                            0x0088_c650,
                            ai::actor_p2_equip::queue_equip_object(
                                e,
                                Ptr::new(actor),
                                Ptr::new(object),
                                1i32,
                                Ptr::new(0),
                                1u8,
                                0u8,
                                1u8
                            )
                        );
                    }
                }
            }
        }
    }
    if had_script_or_inv != 0
        && typed_call!(
            cell_refs::FAMILY,
            0x0056_56d0,
            cell_refs::refr_animation::has_script_or_inventory(e, reference)
        ) == 0
    {
        let cell = typed_call!(
            ai_queries::FAMILY,
            0x008d_6f30,
            ai_queries::queries::word_at_40(e, reference)
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_5590,
            crate::cell_refs::cell_object::fn_00545590(
                e,
                crate::word_as(cell),
                crate::word_as(this)
            )
        );
    }
    result
}

// Typed from 00575330
/// Removes items of a given form type from `this`'s inventory changes (`004c6d40`).
pub fn ref_remove_item_by_type(e: &mut Engine, this: Ptr, form_type: u32, flag: u8, count: u32) {
    if has_container(e, this) == 0 {
        return;
    }
    let changes = get_inventory_changes(e, this);
    typed_call!(
        FAMILY,
        0x004c_6d40,
        inventory_stacks::remove_form_type(
            e,
            crate::word_as(changes),
            form_type,
            flag,
            count as i32
        )
    );
}

// Typed from 00575380
/// Unequips an item via `004c0cf0`, setting script action flag `8` unless `0047c850` returns true,
/// and returns the resulting status byte (defaulting to `1` without container data).
pub fn ref_unequip_item(e: &mut Engine, this: Ptr, item: u32, count: u32, extra: u32) -> u8 {
    let container = has_container(e, this);
    e.with_stack(4, |e, result| {
        e.mem.set_u8(result.addr(), 1);
        if container != 0 {
            let changes = get_inventory_changes(e, this);
            let game: u32 = e.global(SAVE_LOAD_GAME_GLOBAL);
            if !typed_call!(
                draw::FAMILY,
                0x0047_c850,
                draw::shapes::answers_false(e, game)
            ) {
                let _caller = e.mark_caller_word(Hook::MarkScriptEvent, item);
                e.call(SCRIPT_SET_ACTION_FLAG, &args![this, extra, 8u32]);
            }
            typed_call!(
                FAMILY,
                0x004c_0cf0,
                actor_inventory::unequip_item(
                    e,
                    crate::word_as(changes),
                    result.addr(),
                    item,
                    count as i32,
                    this.addr(),
                    extra,
                    0u8,
                    0u32,
                    0u32,
                    0u32
                )
            );
        }
        e.mem.u8(result.addr())
    })
}

// Typed from 00575400
/// Returns whether `this` has container data and is currently wearing `item` (`004bfda0`).
pub fn ref_is_wearing_object(e: &mut Engine, this: Ptr, item: Ptr) -> bool {
    let mut wearing = false;
    if has_container(e, this) != 0 {
        let changes = get_inventory_changes(e, this);
        if typed_call!(
            FAMILY,
            0x004b_fda0,
            inventory_stacks::inventory_changes_wearing_object(
                e,
                crate::word_as(changes),
                item.addr(),
                0u8
            )
        ) != 0
        {
            wearing = true;
        }
    }
    wearing
}

// Typed from 00575450
/// Returns `1` if `this` has container data and contains `item` (`004cfe20`), else `0`.
pub fn ref_has_item_by_form_id(e: &mut Engine, this: Ptr, item: u32) -> u8 {
    if has_container(e, this) == 0 {
        return 0;
    }
    let changes = get_inventory_changes(e, this);
    u8::from(typed_call!(
        FAMILY,
        0x004c_fe20,
        inventory_stacks::lookup_by_form_id(e, crate::word_as(changes), item)
    ))
}

// Typed from 005754a0
/// Returns the inventory stack entry for index `index` (`004c94f0`), querying the data handler's
/// changes (`00740960`) when `use_handler` is nonzero, or `0` without container data.
pub fn ref_get_inventory_stack(e: &mut Engine, this: Ptr, index: u32, use_handler: u8) -> u32 {
    if has_container(e, this) == 0 {
        return 0;
    }
    let changes = if use_handler != 0 {
        let data_handler: u32 = e.global(DATA_HANDLER_GLOBAL);
        typed_call!(
            interface::FAMILY,
            0x0074_0960,
            interface::caravan_menu::fn_00740960(e, Ptr::new(data_handler))
        )
    } else {
        get_inventory_changes(e, this)
    };
    typed_call!(
        FAMILY,
        0x004c_94f0,
        actor_inventory::stack_by_index(e, crate::word_as(changes), index as i32)
    )
}

// Typed from 00575510
/// Zeroes `*changes_out` and `*iter_out`; if `this` has container data, populates `*changes_out`
/// and initializes `*iter_out` via `StartOEIFastInventoryIteration` (`004ca200`).
pub fn ref_start_fast_inventory_iter(
    e: &mut Engine,
    this: Ptr,
    use_handler: u8,
    iter_out: Ptr,
    changes_out: Ptr,
) {
    let container = has_container(e, this);
    e.mem.set_u32(changes_out.addr(), 0);
    e.mem.set_u32(iter_out.addr(), 0);
    if container == 0 {
        return;
    }
    let changes = if use_handler != 0 {
        let data_handler = e.mem.u32(DATA_HANDLER_GLOBAL);
        typed_call!(
            interface::FAMILY,
            0x0074_0960,
            interface::caravan_menu::fn_00740960(e, Ptr::new(data_handler))
        )
    } else {
        get_inventory_changes(e, this)
    };
    e.mem.set_u32(changes_out.addr(), changes);
    let current = e.mem.u32(changes_out.addr());
    let first = e.call(START_FAST_ITER, &args![current]).u32();
    e.mem.set_u32(iter_out.addr(), first);
}

// Typed from 00575590
/// Returns `visible_stack_count(changes, filter) - 1`, or `-2` if `this` has no container data.
pub fn ref_visible_stack_count_minus_one(
    e: &mut Engine,
    this: Ptr,
    use_handler: u8,
    filter: u8,
) -> i32 {
    let mut count = u32::MAX;
    if has_container(e, this) != 0 {
        let changes = if use_handler != 0 {
            let data_handler = e.mem.u32(DATA_HANDLER_GLOBAL);
            typed_call!(
                interface::FAMILY,
                0x0074_0960,
                interface::caravan_menu::fn_00740960(e, Ptr::new(data_handler))
            )
        } else {
            get_inventory_changes(e, this)
        };
        count = typed_call!(
            FAMILY,
            0x004c_8fd0,
            actor_inventory::visible_stack_count(e, crate::word_as(changes), filter)
        ) as u32;
    }
    count.wrapping_sub(1) as i32
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0057_4900, ref_byte_at_81(Ptr) -> u8),
        entry!(0x0057_4920, ref_reset_inventory(Ptr, u8)),
        entry!(0x0057_4a80, ref_equip_item(Ptr, u32, u32, u32, u32) -> bool),
        entry!(0x0057_4b30, ref_pick_up_item(Ptr, Ptr, u32, u8, u8)),
        entry!(0x0057_4fa0, ref_add_item(Ptr, Ptr, u32, u32)),
        entry!(
            0x0057_50a0,
            ref_remove_item(Ptr, Ptr, u32, u32, u8, u8, u32, u32, u32, u8, u8) -> u32
        ),
        entry!(0x0057_5330, ref_remove_item_by_type(Ptr, u32, u8, u32)),
        entry!(0x0057_5380, ref_unequip_item(Ptr, u32, u32, u32) -> u8),
        entry!(0x0057_5400, ref_is_wearing_object(Ptr, Ptr) -> bool),
        entry!(0x0057_5450, ref_has_item_by_form_id(Ptr, u32) -> u8),
        entry!(0x0057_54a0, ref_get_inventory_stack(Ptr, u32, u8) -> u32),
        entry!(
            0x0057_5510,
            ref_start_fast_inventory_iter(Ptr, u8, Ptr, Ptr)
        ),
        entry!(0x0057_5590, ref_visible_stack_count_minus_one(Ptr, u8, u8) -> i32),
    ]
}
