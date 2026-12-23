use super::{
    commands::{self, ScriptArgs},
    conditions,
};
use engine_core::typed::leaf;
use engine_core::x87::x87_step;
use engine_core::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};
const ACTOR_BASE_DATA: u32 = 0x30;
const APPLY_AMOUNT: u32 = 0x31c;
const APPLY_HEALTH: u32 = 0x3c8;
const CHANGE_AMOUNT_SLOT: u32 = 0x48;
const CHANGE_DURATION: u32 = 0x538;
const CHANGE_FLAGS_STRING: u32 = 4;
const CHANGE_SLOT: u32 = 0xc;
const ENGINE_OPTION: u32 = 0x011d_f678;
const EVENT_CODE_116C: u32 = 0x116c;
const FORM_STRING_OFFSET: u32 = 0x18;
const FORM_TYPE_WATER: u32 = 0x4e;
const GET_ACTOR_TARGET: u32 = 0x428;
const GET_ANIMATION: u32 = 0x1e4;
const GET_NAME: u32 = 0x130;
const GET_PROCESS_ITEM: u32 = 0x148;
const GET_PROPERTY: u32 = 0x1d0;
const GET_TARGET: u32 = 0x19c;
const IS_ACTOR: u32 = 0x100;
const KNOB_STEP: u32 = 0x0107_80a4;
const MAIN_SINGLETON: u32 = 0x011d_ea0c;
const PLAYER_SUBOBJECT_A4: u32 = 0xa4;
const PRECACHE_FLAGS: u32 = 0x2000_0121;
const REFERENCE_TEST: u32 = 0xc8;
const REMOVE_ITEM: u32 = 0x17c;
const RESET_REFERENCE: u32 = 0x208;
const RESET_XP: u32 = 0x3a4;
const RESET_XP_INDEX: u32 = 0x18;
const SCRIPT_OPTION: u32 = 0x011f_122d;
const SIMULATION_OPTION: u32 = 0x0126_82f8;
const TES: u32 = 0x011d_ea10;
const THOUSAND: u32 = 0x0101_7b70;
const TIMER: u32 = 0x011f_6394;

fn inventory_changes(e: &mut Engine, reference: u32) -> u32 {
    let list = |e: &mut Engine| {
        typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, reference)
        )
    };
    if reference == 0 || list(e) == 0 {
        return 0;
    }
    let list = list(e);
    typed_call!(
        crate::extra_data::FAMILY,
        0x0041_8520,
        crate::extra_data::access::container_changes(e, list)
    )
}

// Typed from 005b5500
pub fn script_duplicate_all_items(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([target, _unused]) = a.parse_into(e, [0, 0]) else {
        return false;
    };
    let changes = inventory_changes(e, a.this_obj.addr());
    if changes != 0 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004c_d9c0,
            crate::forms::inventory_stacks::inventory_changes_duplicate_all_items(
                e,
                crate::word_as(changes),
                crate::word_as(a.this_obj),
                crate::word_as(target)
            )
        );
    }
    true
}

// Typed from 005b55a0
pub fn script_change_inventory_slot(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([item, flag, option, slot, extra]) = a.parse_into(e, [0, 0, 0, 0xffff_ffff, 0]) else {
        return false;
    };
    let changes = inventory_changes(e, a.this_obj.addr());
    if changes != 0 {
        typed_call!(crate::forms::FAMILY, 0x004c_e340,
            crate::forms::components::inventorychanges_query(
                e, Ptr::new(changes), crate::word_as(a.this_obj), item, 0u8, crate::word_as(flag != 0),
                0u8, crate::word_as(option != 0), crate::word_as(slot), crate::word_as(extra)
            ); words changes, a.this_obj, item, 0u32, flag != 0, 0u32, option != 0, slot, extra);
        let player = commands::player(e);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0095_2c30,
            crate::ai::player_character_p2::player_character_check_for_quest_target_update(
                e,
                crate::word_as(player),
                crate::word_as(a.this_obj)
            )
        );
    }
    true
}

// Typed from 005b5690
pub fn script_change_inventory_item(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([item, flag, option]) = a.parse_into(e, [0, 0, 0]) else {
        return false;
    };
    let changes = inventory_changes(e, a.this_obj.addr());
    if changes != 0 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004c_e380,
            crate::forms::inventorychanges::fn_004ce380(
                e,
                crate::word_as(changes),
                crate::word_as(a.this_obj),
                crate::word_as(item),
                crate::word_as(0u32),
                crate::word_as(flag != 0),
                crate::word_as(0u32),
                crate::word_as(option != 0),
                crate::word_as(u32::MAX),
                crate::word_as(0u32)
            )
        );
        let player = commands::player(e);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0095_2c30,
            crate::ai::player_character_p2::player_character_check_for_quest_target_update(
                e,
                crate::word_as(player),
                crate::word_as(a.this_obj)
            )
        );
    }
    true
}

// Typed from 005b5860
pub fn script_remove_contained_reference(e: &mut Engine, a: ScriptArgs) -> bool {
    if a.this_obj.is_null() || a.containing_obj.is_null() {
        return true;
    }
    let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, a.this_obj));
    e.vcall(
        a.containing_obj.addr(),
        REMOVE_ITEM,
        &args![base, 0u32, 1u32, 0u32, 1u32, 0u32, 0u32, 0u32, 1u32, 0u32],
    );
    let player = commands::player(e);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0095_2c30,
        crate::ai::player_character_p2::player_character_check_for_quest_target_update(
            e,
            crate::word_as(player),
            crate::word_as(a.this_obj)
        )
    );
    if typed_call!(
        crate::interface::FAMILY,
        0x0070_2360,
        crate::interface::interface_cpp::interface_is_in_menu_mode(e)
    ) {
        typed_call!(
            crate::interface::FAMILY,
            0x0070_4af0,
            crate::interface::interface_cpp::fn_00704af0(e)
        );
    }
    false
}

// Typed from 005b58d0
pub fn script_remove_counted_items(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([form, count]) = a.parse_into(e, [0, 0]) else {
        return false;
    };
    if !a.this_obj.is_null() {
        e.vcall(
            a.this_obj.addr(),
            REMOVE_ITEM,
            &args![form, 0u32, count, 0u32, 1u32, 0u32, 0u32, 0u32, 1u32, 0u32],
        );
    }
    true
}

// Typed from 005b5d40
pub fn script_set_script_option(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([value]) = a.parse_into(e, [0]) else {
        return false;
    };
    e.set_global(SCRIPT_OPTION, u8::from(value != 0));
    true
}

// Typed from 005b71b0
pub fn script_test_all_cells(e: &mut Engine, a: ScriptArgs) -> bool {
    const MSG_TEST_ALL_CELLS: u32 = 0x0103_9874;
    let Some([mut count]) = a.parse_into(e, [0]) else {
        return false;
    };
    if count == 0 {
        count = u32::MAX;
    }
    let tes = e.global::<u32>(TES);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_56d0,
        crate::cell_refs::tes::tes_test_all_cells(e, crate::word_as(tes), crate::word_as(count))
    );
    let tes = e.global::<u32>(TES);
    let state = if typed_call!(
        crate::game_update::FAMILY,
        0x0045_1530,
        crate::game_update::frame::tes_running_cell_tests(e, crate::word_as(tes))
    ) {
        0x0103_988c
    } else {
        0x0103_9884
    };
    commands::console_print(e, &args![MSG_TEST_ALL_CELLS, state]);
    true
}

// Typed from 005b7820
pub fn script_set_image_space_override(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([object]) = a.parse_into(e, [0]) else {
        return false;
    };
    let value = if object != 0 {
        typed_call!(
            crate::scripts::FAMILY,
            0x0050_0940,
            crate::scripts::run::plus_18(e, crate::word_as(object))
        )
    } else {
        0
    };
    let manager = typed_call!(
        crate::game_update::FAMILY,
        0x004e_3270,
        crate::game_update::image_space::image_space_manager(e)
    );
    typed_call!(
        crate::shader::FAMILY,
        0x00b8_cb00,
        crate::shader::image_space::set_image_override(e, Ptr::new(manager), value)
    );
    let manager = typed_call!(
        crate::game_update::FAMILY,
        0x004e_3270,
        crate::game_update::image_space::image_space_manager(e)
    );
    typed_call!(
        crate::game_update::FAMILY,
        0x00b8_b500,
        crate::game_update::image_space::manager_start_frame(e, crate::word_as(manager))
    );
    true
}

// Typed from 005b9fa0
pub fn script_toggle_motion_blur(e: &mut Engine, a: ScriptArgs) -> bool {
    if !a.this_obj.is_null() {
        let property = e.vcall(a.this_obj.addr(), GET_PROPERTY, &args![]).u32();
        if property != 0 {
            engine_core::typed_call!(
                crate::shader::FAMILY,
                0x00ba_90a0,
                crate::shader::base_property::toggle_motion(e, property)
            );
        }
    }
    true
}

// Typed from 005bb800
pub fn script_move_pipboy_knob(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([knob, amount]) = a.parse_into(e, [0, 0]) else {
        return false;
    };
    let step = e.global::<u32>(KNOB_STEP);
    let pipboy = typed_call!(
        crate::interface::FAMILY,
        0x0070_5990,
        crate::interface::interface_cpp::interface_get_pipboy(e)
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007f_8610,
        crate::interface::pipboy::move_knob(
            e,
            crate::word_as(pipboy),
            knob,
            crate::word_as(amount),
            crate::word_as(step),
            1u8
        )
    );
    true
}

// Typed from 005bc1a0
pub fn script_set_engine_option(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([value]) = a.parse_into(e, [0]) else {
        return false;
    };
    e.set_global(ENGINE_OPTION, u8::from(value != 0));
    true
}

// Typed from 005bc200
pub fn script_set_simulation_option(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([value]) = a.parse_into(e, [0]) else {
        return false;
    };
    e.set_global(SIMULATION_OPTION, u8::from(value != 0));
    true
}

// Typed from 005bc310
pub fn script_show_head_track_target(e: &mut Engine, a: ScriptArgs) -> bool {
    const MSG_LOOKING_AT: u32 = 0x0103_9fcc;
    const MSG_NOT_LOOKING_AT_ANYONE: u32 = 0x0103_9fac;
    let actor = commands::cast_to_actor(e, a.this_obj);
    if actor != 0 {
        let list = typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(actor)
            )
        );
        let target = typed_call!(
            crate::dispatch::FAMILY,
            0x0041_9ea0,
            crate::dispatch::extra::head_track_target(e, crate::word_as(list))
        );
        if commands::echo_enabled(e) {
            if target != 0 {
                let target_name = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0055_d520,
                    crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(target))
                );
                let name = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0055_d520,
                    crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(actor))
                );
                commands::console_print(e, &args![MSG_LOOKING_AT, name, target_name]);
            } else {
                let name = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0055_d520,
                    crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(actor))
                );
                commands::console_print(e, &args![MSG_NOT_LOOKING_AT_ANYONE, name]);
            }
        }
    }
    true
}

// Typed from 005c11f0
pub fn script_loop_group(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([group, first, second]) = a.parse_into(e, [0, 0, 0]) else {
        return false;
    };
    if !a.this_obj.is_null() {
        let this = a.this_obj.addr();
        if e.vcall(this, GET_ANIMATION, &args![]).u32() != 0 {
            let animation = e.vcall(this, GET_ANIMATION, &args![]).u32();
            let group: u16 = crate::word_as(group);
            typed_call!(crate::animation::FAMILY, 0x0049_4740,
                crate::animation::anim_object::play_group(
                    e, crate::word_as(animation), group, crate::word_as(second),
                    crate::word_as(first), crate::word_as(u32::MAX)
                ); words animation, group, second, first, u32::MAX);
            e.vcall(this, REFERENCE_TEST, &args![1u32]);
        }
    }
    true
}

// Typed from 005c1710
pub fn script_skip_animation_update(e: &mut Engine, a: ScriptArgs) -> bool {
    if !a.this_obj.is_null() {
        let this = a.this_obj.addr();
        if e.vcall(this, GET_ANIMATION, &args![]).u32() != 0 {
            let animation = e.vcall(this, GET_ANIMATION, &args![]).u32();
            typed_call!(crate::animation::FAMILY, 0x008e_eaa0, crate::animation::bs_group::animation_skip_update(e, crate::word_as(animation), crate::word_as(0x14u32)); words animation, 0x14u32);
        }
    }
    true
}

// Typed from 005c1a50
pub fn script_remove_player_crime_list(e: &mut Engine, a: ScriptArgs) -> bool {
    if a.this_obj.is_null() {
        return true;
    }
    let this = a.this_obj.addr();
    if !e.vcall(this, IS_ACTOR, &args![]).bool() {
        return true;
    }
    if (typed_call!(
        crate::ai_queries::FAMILY,
        0x0049_3bb0,
        crate::ai_queries::queries::byte_at_104(e, crate::word_as(a.this_obj))
    ) != 0)
        && e.vcall(this, GET_ACTOR_TARGET, &args![]).u32() != 0
    {
        let object = e.vcall(this, GET_ACTOR_TARGET, &args![]).u32();
        typed_call!(
            crate::scripts::FAMILY,
            0x005c_1ae0,
            crate::scripts::fields::tesscriptfunctions_write_u8_at_125_1(
                e,
                crate::word_as(Ptr::<()>::new(object))
            )
        );
    }
    if typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(
            e,
            crate::word_as(a.this_obj)
        )
    ) != 0
    {
        let list = typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(a.this_obj)
            )
        );
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_cf30,
            crate::extra_data::packages::remove_player_crime_list(
                e,
                crate::word_as(list),
                crate::word_as(a.this_obj)
            )
        );
    }
    true
}

// Typed from 005c7e60
pub fn script_set_faction_rank(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([faction, rank]) = commands::parse_into(e, a, [0, 0]) else {
        return false;
    };
    conditions::set_result(e, a.result, 0.0);
    let actor = commands::cast_to_actor(e, a.this_obj);
    if actor == 0 {
        return true;
    }
    typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(actor))
    );
    if faction != 0 {
        typed_call!(crate::ai::FAMILY, 0x008b_8580, crate::ai::actor_factions::set_faction_rank(e, crate::word_as(actor), crate::word_as(faction), crate::word_as(rank & 0xff)); words actor, faction, rank & 0xff);
    }
    true
}

// Typed from 005c7f10
pub fn script_change_faction_rank(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([faction, change]) = commands::parse_into(e, a, [0, 0]) else {
        return false;
    };
    conditions::set_result(e, a.result, 0.0);
    let actor = commands::cast_to_actor(e, a.this_obj);
    if actor == 0 {
        return true;
    }
    typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(actor))
    );
    if faction != 0 {
        let is_player = actor == commands::player(e).addr();
        typed_call!(crate::ai::FAMILY, 0x008b_86e0, crate::ai::actor_factions::change_faction_rank(e, crate::word_as(actor), crate::word_as(faction), crate::word_as(change & 0xff), crate::word_as(u32::from(is_player))); words actor, faction, change & 0xff, u32::from(is_player));
    }
    true
}

// Typed from 005c7fd0
pub fn script_get_faction_reaction(e: &mut Engine, a: ScriptArgs) -> bool {
    const MSG_FACTION_REACTION: u32 = 0x0103_b2ec;
    conditions::set_result(e, a.result, 0.0);
    let Some([first, second]) = commands::parse_into(e, a, [0, 0]) else {
        return false;
    };
    if first != 0 && second != 0 {
        let reaction = typed_call!(
            crate::dispatch::FAMILY,
            0x005f_d3b0,
            crate::dispatch::forward::tesfaction_forward_to_member(
                e,
                crate::word_as(first),
                crate::word_as(second)
            )
        ) as i32;
        conditions::set_result(e, a.result, f64::from(reaction));
    }
    if commands::echo_enabled(e) {
        let second_name = typed_call!(
            crate::cell_refs::FAMILY,
            0x0040_8da0,
            crate::cell_refs::methods::mapmarkerdata_get_offset(
                e,
                crate::word_as(second + FORM_STRING_OFFSET)
            )
        );
        let first_name = typed_call!(
            crate::cell_refs::FAMILY,
            0x0040_8da0,
            crate::cell_refs::methods::mapmarkerdata_get_offset(
                e,
                crate::word_as(first + FORM_STRING_OFFSET)
            )
        );
        let value = e.mem.f64(a.result.addr());
        commands::console_print(
            e,
            &args![MSG_FACTION_REACTION, first_name, second_name, value],
        );
    }
    true
}

// Typed from 005ced30
pub fn script_set_open_state(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([open]) = a.parse_into(e, [0]) else {
        return false;
    };
    if !a.this_obj.is_null() {
        let reference = a.this_obj.addr();
        let state = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_b250,
            crate::forms::file_records::bgs_open_close_form_get_open_state(
                e,
                crate::word_as(reference)
            )
        ) as i32;
        let (activate, sequence) = if open != 0 {
            (state > 2, 0x0101_1f30)
        } else {
            (state < 3, 0x0101_abac)
        };
        if activate {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_3170,
                crate::cell_refs::object_refr_p4::tes_object_refr_activate(
                    e,
                    crate::word_as(reference),
                    crate::word_as(0u32),
                    crate::word_as(0u32),
                    crate::word_as(0u32),
                    crate::word_as(1u32)
                )
            );
        }
        typed_call!(
            crate::game_update::FAMILY,
            0x0057_8a30,
            crate::game_update::cell_frame::reference_set_last_finished_sequence(
                e,
                crate::word_as(reference),
                crate::word_as(sequence)
            )
        );
        let list = typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(reference)
            )
        );
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_2aa0,
            crate::extra_data::followers::remove_saved_animation(e, crate::word_as(list))
        );
    }
    true
}

// Typed from 005d06a0
pub fn script_refresh_npc_base_values(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([value]) = a.parse_into(e, [0]) else {
        return false;
    };
    if !a.this_obj.is_null() {
        let actor = commands::cast_to_actor(e, a.this_obj);
        if actor != 0 && value != 0 {
            let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, actor));
            let npc = typed_call!(
                crate::crt::FAMILY,
                0x00ec_43fb,
                crate::crt::rtti::rt_dyn_cast(
                    e,
                    crate::word_as(base),
                    0u32,
                    crate::word_as(0x0118_3108),
                    crate::word_as(0x0118_3a1c),
                    0u32
                )
            );
            if npc != 0 {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0060_1c70,
                    crate::forms::methods::add_change_set_p_cl(
                        e,
                        crate::word_as(npc),
                        crate::word_as(value)
                    )
                );
                engine_core::typed_call!(crate::forms::FAMILY, 0x0060_3be0, crate::forms::actor_inventory::tesnpc_init_values(e, crate::word_as(npc), crate::word_as(0u32)); registers npc, 0u32);
            }
        }
    }
    true
}

// Typed from 005d0ba0
pub fn script_forward_actor_target_pair(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([first, second]) = a.parse_into(e, [0, 0]) else {
        return false;
    };
    if a.this_obj.addr() == commands::player(e).addr() {
        return true;
    }
    if !a.this_obj.is_null() {
        let actor = commands::cast_to_actor(e, a.this_obj);
        if actor != 0 && commands::saved_acquire_object(e, actor) != 0 {
            let target = e.vcall(actor, GET_ACTOR_TARGET, &args![]).u32();
            if target != 0 {
                typed_call!(
                    crate::ai::FAMILY,
                    0x008d_0600,
                    crate::ai::process_lists::print_lists(
                        e,
                        crate::word_as(target),
                        crate::word_as(first),
                        crate::word_as((second as i32) as f32)
                    )
                );
            }
        }
    }
    true
}

// Typed from 005d0d30
pub fn script_set_barter_gold(e: &mut Engine, a: ScriptArgs) -> bool {
    const MSG_BASE_BARTER_GOLD: u32 = 0x0103_bb90;
    let actor = commands::cast_to_actor(e, a.this_obj);
    if actor == 0 {
        return true;
    }
    let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, actor));
    let npc = typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(base),
            0u32,
            crate::word_as(0x0118_3108),
            crate::word_as(0x0118_3a1c),
            0u32
        )
    );
    if npc != 0 {
        let Some([gold]) = a.parse_into(e, [0]) else {
            return false;
        };
        let gold: u16 = crate::word_as(gold);
        typed_call!(crate::forms::FAMILY, 0x0047_e240, crate::forms::actor_base_data::set_bartergold(e, npc + ACTOR_BASE_DATA, gold); words npc + ACTOR_BASE_DATA, gold);
    }
    if commands::echo_enabled(e) {
        let gold = typed_call!(
            crate::forms::FAMILY,
            0x0047_d3f0,
            crate::forms::actor_base_data::bartergold(e, crate::word_as(npc + ACTOR_BASE_DATA))
        );
        commands::console_print(e, &args![MSG_BASE_BARTER_GOLD, u32::from(gold)]);
    }
    true
}

// Typed from 005d1290
pub fn script_set_equipped_item_health(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([bits]) = a.parse_into(e, [0]) else {
        return false;
    };
    let actor = commands::cast_to_actor(e, a.this_obj);
    if actor == 0 {
        return false;
    }
    let process = commands::saved_acquire_object(e, actor);
    let item = e.vcall(process, GET_PROCESS_ITEM, &args![]).u32();
    if item != 0 {
        e.vcall(
            actor,
            APPLY_HEALTH,
            &args![item, f32::from_bits(bits), 1u32],
        );
    }
    true
}

// Typed from 005d1340
pub fn script_get_weapon_health(e: &mut Engine, a: ScriptArgs) -> bool {
    const MSG_NO_WEAPON: u32 = 0x0103_bbb4;
    const MSG_WEAPON_HEALTH: u32 = 0x0103_bbd0;
    let actor = commands::cast_to_actor(e, a.this_obj);
    if actor == 0 {
        return false;
    }
    let process = commands::saved_acquire_object(e, actor);
    let item = e.vcall(process, GET_PROCESS_ITEM, &args![]).u32();
    if item != 0 {
        let health = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x004b_cdb0, crate::forms::component_queries::item_change_get_item_health(e, crate::word_as(item), crate::word_as(0u32)); words item, 0u32)).f64();
        commands::console_print(e, &args![MSG_WEAPON_HEALTH, health]);
    } else {
        let name = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_d520,
            crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(actor))
        );
        commands::console_print(e, &args![MSG_NO_WEAPON, name]);
    }
    true
}

// Typed from 005d1890
pub fn script_copy_form_string(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([target, source]) = a.parse_into(e, [0, 0]) else {
        return false;
    };
    if target != 0 && source != 0 {
        let text = typed_call!(
            crate::cell_refs::FAMILY,
            0x0040_8da0,
            crate::cell_refs::methods::mapmarkerdata_get_offset(
                e,
                crate::word_as(source + FORM_STRING_OFFSET)
            )
        );
        typed_call!(
            crate::forms::FAMILY,
            0x0048_9100,
            crate::forms::lifecycle::tessoundfile_set_sound_file(
                e,
                crate::word_as(target + FORM_STRING_OFFSET),
                crate::word_as(text)
            )
        );
        e.vcall(target, CHANGE_AMOUNT_SLOT, &args![CHANGE_FLAGS_STRING]);
    }
    true
}

// Typed from 005d1ab0
pub fn script_set_package_duration(e: &mut Engine, a: ScriptArgs) -> bool {
    const MSG_PACKAGE_DURATION: u32 = 0x0103_bbdc;
    let actor = commands::cast_to_actor(e, a.this_obj);
    let Some([bits]) = a.parse_into(e, [0]) else {
        return false;
    };
    if actor != 0 {
        let value = f32::from_bits(bits);
        if commands::saved_acquire_object(e, actor) != 0 {
            let process = commands::saved_acquire_object(e, actor);
            e.vcall(process, CHANGE_DURATION, &args![value]);
        }
        if commands::echo_enabled(e) {
            commands::console_print(e, &args![MSG_PACKAGE_DURATION, f64::from(value)]);
        }
    }
    true
}

// Typed from 005d4b90
pub fn script_dispatch_reference_event(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([value]) = a.parse_into(e, [0]) else {
        return false;
    };
    if a.this_obj.is_null() {
        return false;
    }
    let value = f32::from_bits(value);
    let setting = typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(0x011c_3ea4))
    );
    if e.mem.i32(setting) > 1 {
        let owner = typed_call!(
            crate::ai::FAMILY,
            0x0045_37b0,
            crate::ai::actor_update::current_object(e)
        );
        e.call(
            0x0087_a8b0,
            &args![owner, EVENT_CODE_116C, a.this_obj, f64::from(value)],
        );
    } else {
        typed_call!(
            crate::dispatch::FAMILY,
            0x005d_4c20,
            crate::dispatch::forward::tesscriptfunctions_call_slot_144(
                e,
                crate::word_as(a.this_obj),
                crate::word_as(value)
            )
        );
    }
    true
}

// Typed from 005d5560
pub fn script_set_global_time_multiplier(e: &mut Engine, a: ScriptArgs) -> bool {
    const MSG_GLOBAL_TIME_MULTIPLIER: u32 = 0x0103_c628;
    let Some([multiplier, flag]) = a.parse_into(e, [1.0f32.to_bits(), 0]) else {
        return false;
    };
    let multiplier = f32::from_bits(multiplier);
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_4db0,
        crate::bs_core::bstimer::bs_timer_set_global_time_multiplier(
            e,
            crate::word_as(TIMER),
            crate::word_as(multiplier),
            crate::word_as(1u32)
        )
    );
    let audio_manager = typed_call!(
        crate::audio::FAMILY,
        0x00ad_9060,
        crate::audio::bsaudiomanager::bs_audio_manager_q_instance(e)
    )
    .addr();
    typed_call!(crate::scripts::FAMILY, 0x005d_5610, crate::scripts::fields::tesscriptfunctions_write_u8_at_184(e, crate::word_as(audio_manager), crate::word_as(u8::from(flag != 0))); words audio_manager, u8::from(flag != 0));
    if commands::echo_enabled(e) {
        commands::console_print(e, &args![MSG_GLOBAL_TIME_MULTIPLIER, f64::from(multiplier)]);
    }
    true
}

// Typed from 005d6d10
pub fn script_clear_reference_ownership(e: &mut Engine, a: ScriptArgs) -> bool {
    if !a.this_obj.is_null() {
        let list = typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, a.this_obj.addr())
        );
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_aed0,
            crate::extra_data::setters::remove_ownership(e, crate::word_as(list))
        );
        e.vcall(a.this_obj.addr(), CHANGE_AMOUNT_SLOT, &args![0x40u32]);
    }
    true
}

// Typed from 005d75a0
pub fn script_evaluate_pair_condition(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([first, second]) = a.parse_into(e, [0, 0]) else {
        return false;
    };
    typed_call!(
        crate::scripts::FAMILY,
        0x005a_4090,
        crate::scripts::conditions_p2::fn_005a4090(
            e,
            crate::word_as(a.this_obj),
            crate::word_as(first),
            crate::word_as(second),
            crate::word_as(a.result)
        )
    )
}

// Typed from 005d7b50
pub fn script_apply_magic_to_target(e: &mut Engine, a: ScriptArgs) -> bool {
    let target = e.vcall(a.this_obj.addr(), GET_TARGET, &args![]).u32();
    if target != 0 {
        typed_call!(
            crate::magic::FAMILY,
            0x0082_55a0,
            crate::magic::magic_target_base::evaluate_effect_conditions(e, crate::word_as(target))
        );
    }
    true
}

// Typed from 005d8100
pub fn script_set_npc_radio(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([mode, value]) = a.parse_into(e, [0, 0]) else {
        return false;
    };
    if a.this_obj.is_null() || !e.vcall(a.this_obj.addr(), IS_ACTOR, &args![]).bool() || value == 0
    {
        return false;
    }
    if mode == 1 {
        typed_call!(
            crate::audio::FAMILY,
            0x0083_5810,
            crate::audio::radio::fallout_radio_enable_npc_radio(
                e,
                crate::word_as(a.this_obj),
                crate::word_as(value)
            )
        );
    } else if mode == 0 {
        typed_call!(
            crate::audio::FAMILY,
            0x0083_5980,
            crate::audio::radio::fallout_radio_disable_npc_radio(e, crate::word_as(a.this_obj))
        );
    }
    true
}

// Typed from 005d8220
pub fn script_set_reference_radio_state(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([value]) = a.parse_into(e, [0]) else {
        return false;
    };
    typed_call!(
        crate::audio::FAMILY,
        0x0083_59e0,
        crate::audio::radio::fn_008359e0(
            e,
            crate::word_as(a.this_obj),
            ((value as i32) > 0) as u32
        )
    );
    true
}

// Typed from 005d8320
pub fn script_set_audio_multithreading(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([enable]) = a.parse_into(e, [0]) else {
        return false;
    };
    if enable != 0 {
        let audio = typed_call!(
            crate::game_update::FAMILY,
            0x0045_3a70,
            crate::game_update::readers::audio(e)
        );
        if !(typed_call!(
            crate::scripts::FAMILY,
            0x005b_b4d0,
            crate::scripts::fields::tesscriptfunctions_read_u8_at_6(e, crate::word_as(audio))
        ) != 0)
        {
            let audio = typed_call!(
                crate::game_update::FAMILY,
                0x0045_3a70,
                crate::game_update::readers::audio(e)
            );
            typed_call!(crate::audio::FAMILY, 0x00ad_7230, crate::audio::bsaudio::bs_audio_set_multi_threaded(e, crate::word_as(audio), 1u8); words audio, 1u32);
            return true;
        }
    }
    if enable == 0 {
        let audio = typed_call!(
            crate::game_update::FAMILY,
            0x0045_3a70,
            crate::game_update::readers::audio(e)
        );
        if (typed_call!(
            crate::scripts::FAMILY,
            0x005b_b4d0,
            crate::scripts::fields::tesscriptfunctions_read_u8_at_6(e, crate::word_as(audio))
        ) != 0)
        {
            let audio = typed_call!(
                crate::game_update::FAMILY,
                0x0045_3a70,
                crate::game_update::readers::audio(e)
            );
            typed_call!(crate::audio::FAMILY, 0x00ad_7230, crate::audio::bsaudio::bs_audio_set_multi_threaded(e, crate::word_as(audio), 0u8); words audio, 0u32);
        }
    }
    true
}

// Typed from 005d8730
pub fn script_invoke_with_zero_float(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([value]) = a.parse_into(e, [0]) else {
        return false;
    };
    engine_core::typed_call!(crate::scene::FAMILY, 0x004e_0330, crate::scene::unplaced_a_004::splatter_add(e, crate::word_as(value), crate::word_as(0.0f32)); words value, 0.0f32; unused 0u32);
    true
}

// Typed from 005d8830
pub fn script_apply_float_and_byte_flag(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([value, flag]) = a.parse_into(e, [0, 0]) else {
        return false;
    };
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004d_ef00,
        crate::scene::unplaced_a_004::splatter_set_fade_time(
            e,
            crate::word_as(value),
            crate::word_as(((flag & 0xff) != 0) as u32)
        )
    );
    true
}

// Typed from 005da1e0
pub fn script_change_form_amount(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([object, amount]) = a.parse_into(e, [0, 0.0f32.to_bits()]) else {
        return false;
    };
    if object != 0 {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_4020,
            crate::cell_refs::methods::modelloader_set_mf_overridden_visual_distance(
                e,
                crate::word_as(object),
                crate::word_as(amount)
            )
        );
        e.vcall(object, CHANGE_AMOUNT_SLOT, &args![4u32]);
    }
    true
}

// Typed from 005da570
pub fn script_fire_weapon(e: &mut Engine, a: ScriptArgs) -> bool {
    const MSG_FIRE_WEAPON_NON_WEAPON: u32 = 0x0103_cfd0;
    let Some([weapon]) = a.parse_into(e, [0]) else {
        return false;
    };
    if !a.this_obj.is_null() {
        if weapon != 0 && typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(weapon)); registers weapon).u32() == 0x28 { if typed_call!(crate::ai::FAMILY, 0x008c_7aa0, crate::ai::actor_update::thread_is_special(e)) { let queue = typed_call!(crate::ai::FAMILY, 0x0045_37b0, crate::ai::actor_update::current_object(e)); typed_call!(crate::task_queue::FAMILY, 0x0087_aa40, crate::task_queue::interface::task_queue_interface_queue_weapon_fire(e, crate::word_as(queue), crate::word_as(weapon), crate::word_as(a.this_obj))); } else { engine_core::typed_call!(crate::forms::FAMILY, 0x0052_3150, crate::forms::weapon::fn_00523150(e, crate::word_as(weapon), crate::word_as(a.this_obj))); } } else { let name = e.vcall(a.script_obj.addr(), GET_NAME, &args![]).u32(); e.call(0x005b_5e40, &args![MSG_FIRE_WEAPON_NON_WEAPON, name]); }
    }
    true
}

// Typed from 005daae0
pub fn script_update_destructible_flag(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([flag]) = a.parse_into(e, [0]) else {
        return false;
    };
    let this_obj = a.this_obj.addr();
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_2370,
        crate::cell_refs::fields::tes_test_bit_24_at_8(e, crate::word_as(this_obj))
    ) {
        let wanted = u8::from(flag != 0);
        let mut current = 0u8;
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this_obj));
        let destruction = { let arg0 = base; engine_core::typed_call!(crate::forms::FAMILY, 0x0047_5400, crate::forms::impact_records::bgs_destructible_object_form_get_destruction_form(e, crate::word_as(arg0)); registers arg0) }.u32();
        if destruction != 0 {
            current = typed_call!(crate::cell_refs::FAMILY, 0x0057_6100, crate::cell_refs::methods::tesobjectrefr_get_offset_2(e, crate::word_as(destruction)); registers destruction).u8();
        }
        typed_call!(crate::forms::FAMILY, 0x0048_46e0, crate::forms::tesform::set_flag_4000000(e, crate::word_as(this_obj), crate::word_as(u32::from(current != wanted))); words this_obj, u32::from(current != wanted));
    }
    true
}

// Typed from 005dac60
pub fn script_reset_reference_state(e: &mut Engine, a: ScriptArgs) -> bool {
    if !a.this_obj.is_null() {
        e.vcall(a.this_obj.addr(), RESET_REFERENCE, &args![0u32]);
    }
    true
}

// Typed from 005db110
pub fn script_set_rumble(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([left, right, seconds]) = a.parse_into(e, [0.0f32.to_bits(); 3]) else {
        return false;
    };
    let main = e.global::<u32>(MAIN_SINGLETON);
    let controls = typed_call!(
        crate::game_update::FAMILY,
        0x0087_7720,
        crate::game_update::readers::controls(e, crate::word_as(main))
    );
    if controls != 0 {
        use crate::native::{Main24, Real};
        let thousand = e.global::<f64>(THOUSAND);
        let milliseconds = if crate::native::float_precision() {
            (Main24::load(seconds) * Main24::narrow(thousand)).wide()
        } else {
            (x87_step(f64::load(seconds)) * thousand).value()
        };
        let duration = engine_core::abi::RetVal::into_ret(typed_call!(
            crate::crt::FAMILY,
            0x00ec_62c0,
            crate::crt::math::ftol2_sse(e, milliseconds)
        ))
        .u32();
        engine_core::typed_call!(
            crate::bs_core::FAMILY,
            0x00a2_55b0,
            crate::bs_core::xcontrols::controls_rumble(
                e,
                crate::word_as(controls),
                crate::word_as(left),
                crate::word_as(right),
                crate::word_as(duration),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(1u32)
            )
        );
    }
    true
}

// Typed from 005db1b0
pub fn script_precache_sound(e: &mut Engine, a: ScriptArgs) -> bool {
    if let Some([form]) = a.parse_into(e, [0]) {
        if form != 0 {
            for _ in 0..3 {
                let path = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0051_1840,
                    crate::dispatch::forward::forward_to_member_get_location_name(
                        e,
                        crate::word_as(form)
                    )
                );
                let audio = typed_call!(
                    crate::game_update::FAMILY,
                    0x0045_3a70,
                    crate::game_update::readers::audio(e)
                );
                typed_call!(
                    crate::audio::FAMILY,
                    0x00ad_8100,
                    crate::audio::bsaudio::bs_audio_precache_ov3(
                        e,
                        crate::word_as(audio),
                        crate::word_as(path),
                        crate::word_as(PRECACHE_FLAGS),
                        crate::word_as(form)
                    )
                );
            }
            typed_call!(
                crate::scripts::FAMILY,
                0x005d_b260,
                crate::scripts::fields::tesscriptfunctions_write_word_at_11dcfa8_1(
                    e,
                    crate::word_as(form)
                )
            );
        }
    }
    true
}

// Typed from 005db3f0
pub fn script_toggle_actor_amount(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([amount]) = a.parse_into(e, [0]) else {
        return false;
    };
    let this_obj = a.this_obj.addr();
    if this_obj != 0 && e.vcall(this_obj, IS_ACTOR, &args![]).bool() {
        e.vcall(
            this_obj,
            APPLY_AMOUNT,
            &args![u32::from((amount as i32) > 0)],
        );
    }
    true
}

// Typed from 005de840
pub fn script_remap_water_type(e: &mut Engine, a: ScriptArgs) -> bool {
    const MSG_WATER_REMAP_TO_INVALID: u32 = 0x0103_d18c;
    const MSG_WATER_TO_REMAP_INVALID: u32 = 0x0103_d1b8;
    conditions::set_result(e, a.result, 0.0);
    let Some([mut to_remap, mut remap_to]) = a.parse_into(e, [0, 0]) else {
        return false;
    };
    if to_remap == 0 || typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(to_remap)); registers to_remap).u32() != FORM_TYPE_WATER { e.call(0x005b_5e40, &args![MSG_WATER_TO_REMAP_INVALID]); to_remap = 0; }
    if remap_to == 0 || typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(remap_to)); registers remap_to).u32() != FORM_TYPE_WATER { e.call(0x005b_5e40, &args![MSG_WATER_REMAP_TO_INVALID]); remap_to = 0; }
    if to_remap != 0 && remap_to != 0 {
        typed_call!(
            crate::forms::FAMILY,
            0x0058_0680,
            crate::forms::methods::initialize_offset_4(
                e,
                crate::word_as(to_remap),
                crate::word_as(remap_to)
            )
        );
    }
    true
}

// Typed from 005de9f0
pub fn script_reset_xp(e: &mut Engine, a: ScriptArgs) -> bool {
    const MSG_RESET_XP_INVALID: u32 = 0x0103_d21c;
    a.parse(e, &[]);
    let player = commands::player(e).addr();
    if player == 0 {
        e.call(0x005b_5e40, &args![MSG_RESET_XP_INVALID]);
        return false;
    }
    let value = e
        .vcall(
            player + PLAYER_SUBOBJECT_A4,
            CHANGE_SLOT,
            &args![RESET_XP_INDEX],
        )
        .f32();
    e.vcall(player, RESET_XP, &args![RESET_XP_INDEX, -value, 0u32]);
    true
}

// Typed from 005dfba0
pub fn script_change_list_owner_flag(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([value]) = a.parse_into(e, [0]) else {
        conditions::set_result(e, a.result, 0.0);
        return false;
    };
    let owner = e.global::<u32>(TES);
    let flag = u32::from((value as i32) > 0);
    typed_call!(crate::cell_refs::FAMILY, 0x0045_7d70, crate::cell_refs::tes_p2::fn_00457d70(e, crate::word_as(owner), crate::word_as(flag), engine_core::Ptr::new(0), 1u8); words owner, flag, 0u32, 1u32);
    true
}

// Typed from 005dfc10
pub fn script_is_loading_menu_enabled(e: &mut Engine, a: ScriptArgs) -> bool {
    const MSG_LOADING_MENU_ENABLED: u32 = 0x0103_d2b0;
    let open = typed_call!(
        crate::interface::FAMILY,
        0x0070_5ea0,
        crate::interface::interface_cpp_p2::interface_is_in_game_loading_menu_open(e)
    );
    conditions::set_result(e, a.result, f64::from(i32::from(open)));
    if commands::echo_enabled(e) {
        let value = e.mem.f64(a.result.addr());
        commands::console_print(e, &args![MSG_LOADING_MENU_ENABLED, value]);
    }
    true
}

// Typed from 005dfe30
pub fn script_enable_shared_action(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([value]) = a.parse_into(e, [0]) else {
        return false;
    };
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_6110,
        crate::forms::challenge::count_form(e, value, 1u32)
    );
    true
}

// Typed from 005e0100
pub fn script_get_container_inventory_count(e: &mut Engine, a: ScriptArgs) -> bool {
    const MSG_CONTAINER_COUNT: u32 = 0x0103_d3c0;
    if a.this_obj.is_null() {
        return true;
    }
    let count = engine_core::typed_call!(crate::forms::FAMILY, 0x0057_5590, crate::forms::unplaced_a_005::inventory::ref_visible_stack_count_minus_one(e, crate::word_as(a.this_obj), crate::word_as(0u32), crate::word_as(1u32)); words a.this_obj, 0u32, 1u32);
    conditions::set_result(e, a.result, f64::from(count));
    if commands::echo_enabled(e) {
        let value = e.mem.f64(a.result.addr());
        let truncated = engine_core::abi::RetVal::into_ret(typed_call!(
            crate::crt::FAMILY,
            0x00ec_62c0,
            crate::crt::math::ftol2_sse(e, value)
        ))
        .u32();
        commands::console_print(e, &args![MSG_CONTAINER_COUNT, truncated]);
    }
    true
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x005b_5500, script_duplicate_all_items(ScriptArgs) -> bool),
        entry!(0x005b_55a0, script_change_inventory_slot(ScriptArgs) -> bool),
        entry!(0x005b_5690, script_change_inventory_item(ScriptArgs) -> bool),
        entry!(0x005b_5860, script_remove_contained_reference(ScriptArgs) -> bool),
        entry!(0x005b_58d0, script_remove_counted_items(ScriptArgs) -> bool),
        entry!(0x005b_5d40, script_set_script_option(ScriptArgs) -> bool),
        entry!(0x005b_71b0, script_test_all_cells(ScriptArgs) -> bool),
        entry!(0x005b_7820, script_set_image_space_override(ScriptArgs) -> bool),
        entry!(0x005b_9fa0, script_toggle_motion_blur(ScriptArgs) -> bool),
        entry!(0x005b_b800, script_move_pipboy_knob(ScriptArgs) -> bool),
        entry!(0x005b_c1a0, script_set_engine_option(ScriptArgs) -> bool),
        entry!(0x005b_c200, script_set_simulation_option(ScriptArgs) -> bool),
        entry!(0x005b_c310, script_show_head_track_target(ScriptArgs) -> bool),
        entry!(0x005c_11f0, script_loop_group(ScriptArgs) -> bool),
        entry!(0x005c_1710, script_skip_animation_update(ScriptArgs) -> bool),
        entry!(0x005c_1a50, script_remove_player_crime_list(ScriptArgs) -> bool),
        entry!(0x005c_7e60, script_set_faction_rank(ScriptArgs) -> bool),
        entry!(0x005c_7f10, script_change_faction_rank(ScriptArgs) -> bool),
        entry!(0x005c_7fd0, script_get_faction_reaction(ScriptArgs) -> bool),
        entry!(0x005c_ed30, script_set_open_state(ScriptArgs) -> bool),
        entry!(0x005d_06a0, script_refresh_npc_base_values(ScriptArgs) -> bool),
        entry!(0x005d_0ba0, script_forward_actor_target_pair(ScriptArgs) -> bool),
        entry!(0x005d_0d30, script_set_barter_gold(ScriptArgs) -> bool),
        entry!(0x005d_1290, script_set_equipped_item_health(ScriptArgs) -> bool),
        entry!(0x005d_1340, script_get_weapon_health(ScriptArgs) -> bool),
        entry!(0x005d_1890, script_copy_form_string(ScriptArgs) -> bool),
        entry!(0x005d_1ab0, script_set_package_duration(ScriptArgs) -> bool),
        entry!(0x005d_4b90, script_dispatch_reference_event(ScriptArgs) -> bool),
        entry!(0x005d_5560, script_set_global_time_multiplier(ScriptArgs) -> bool),
        entry!(0x005d_6d10, script_clear_reference_ownership(ScriptArgs) -> bool),
        entry!(0x005d_75a0, script_evaluate_pair_condition(ScriptArgs) -> bool),
        entry!(0x005d_7b50, script_apply_magic_to_target(ScriptArgs) -> bool),
        entry!(0x005d_8100, script_set_npc_radio(ScriptArgs) -> bool),
        entry!(0x005d_8220, script_set_reference_radio_state(ScriptArgs) -> bool),
        entry!(0x005d_8320, script_set_audio_multithreading(ScriptArgs) -> bool),
        entry!(0x005d_8730, script_invoke_with_zero_float(ScriptArgs) -> bool),
        entry!(0x005d_8830, script_apply_float_and_byte_flag(ScriptArgs) -> bool),
        entry!(0x005d_a1e0, script_change_form_amount(ScriptArgs) -> bool),
        entry!(0x005d_a570, script_fire_weapon(ScriptArgs) -> bool),
        entry!(0x005d_aae0, script_update_destructible_flag(ScriptArgs) -> bool),
        entry!(0x005d_ac60, script_reset_reference_state(ScriptArgs) -> bool),
        entry!(0x005d_b110, script_set_rumble(ScriptArgs) -> bool),
        entry!(0x005d_b1b0, script_precache_sound(ScriptArgs) -> bool),
        entry!(0x005d_b3f0, script_toggle_actor_amount(ScriptArgs) -> bool),
        entry!(0x005d_e840, script_remap_water_type(ScriptArgs) -> bool),
        entry!(0x005d_e9f0, script_reset_xp(ScriptArgs) -> bool),
        entry!(0x005d_fba0, script_change_list_owner_flag(ScriptArgs) -> bool),
        entry!(0x005d_fc10, script_is_loading_menu_enabled(ScriptArgs) -> bool),
        entry!(0x005d_fe30, script_enable_shared_action(ScriptArgs) -> bool),
        entry!(0x005e_0100, script_get_container_inventory_count(ScriptArgs) -> bool),
    ]
}
