use super::{
    commands::{self, ScriptArgs},
    conditions,
};
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, entry, AbiFn, Engine};

fn open_character_menu(e: &mut Engine, a: ScriptArgs, alternate: bool, option: bool) -> bool {
    let Some([value]) = a.parse_into(e, [0]) else {
        return false;
    };
    engine_core::typed_call!(crate::interface::FAMILY, 0x0070_62a0, crate::interface::interface_cpp_p2::fn_007062a0(e, u32::from(alternate), crate::word_as(value), crate::word_as(u32::from(option)), 1u8); words u32::from(alternate), value, u32::from(option), 1u32);
    true
}

// Typed from 005b7660
pub fn script_force_weather(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([weather, flag]) = a.parse_into(e, [0, 0]) else {
        return false;
    };
    let sky = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0046_dd00,
        crate::game_update::cell_frame::sky_instance(e)
    );
    engine_core::typed_call!(
        crate::sky::FAMILY,
        0x0063_d0e0,
        crate::sky::state::force_weather(e, sky, weather, flag != 0)
    );
    true
}

// Typed from 005b76f0
pub fn script_apply_image_space_modifier(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([form, strength]) = a.parse_into(e, [0, 1.0f32.to_bits()]) else {
        return false;
    };
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0052_99a0,
        crate::cell_refs::scene_effects::form_trigger(
            e,
            crate::word_as(form),
            crate::word_as(x87_quiet_bits(strength)),
            crate::word_as(0u32)
        )
    ));
    true
}

// Typed from 005b7760
pub fn script_remove_image_space_modifier(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([form, _strength]) = a.parse_into(e, [0, 1.0f32.to_bits()]) else {
        return false;
    };
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0052_9c90,
        crate::cell_refs::scene_effects::form_stop(e, crate::word_as(form))
    );
    true
}

// Typed from 005b77c0
pub fn script_set_cell_extra_form(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([first, second]) = a.parse_into(e, [0, 0]) else {
        return false;
    };
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_7750,
        crate::cell_refs::components::tesobjectcell_invoke_extra_list_set_cell_form(
            e,
            crate::word_as(first),
            crate::word_as(second)
        )
    );
    true
}

// Typed from 005bb4f0
pub fn script_place_skin(e: &mut Engine, a: ScriptArgs) -> bool {
    let defaults = [0.0f32.to_bits(), 0.0f32.to_bits(), 1.0f32.to_bits(), 0];
    let Some([first, second, third, _]) = a.parse_into(e, defaults) else {
        return false;
    };
    let [first, second, third] = [first, second, third].map(x87_quiet_bits);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007e_4fe0,
        crate::interface::control::surgerymenu_invoke_fixed_string_construct_2(
            e,
            f32::from_bits(first),
            f32::from_bits(second),
            f32::from_bits(third)
        )
    );
    true
}

// Typed from 005bc150
pub fn script_parse_optional_word(e: &mut Engine, a: ScriptArgs) -> bool {
    a.parse_into(e, [0]).is_some()
}

// Typed from 005c0db0
pub fn script_get_current_time(e: &mut Engine, a: ScriptArgs) -> bool {
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x0059_c8e0,
        crate::scripts::conditions::script_get_current_time_condition_function(
            e,
            engine_core::Ptr::new(0),
            0u32,
            0u32,
            crate::word_as(a.result)
        )
    )
}

// Typed from 005c0dd0
pub fn script_get_seconds_passed(e: &mut Engine, a: ScriptArgs) -> bool {
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x0059_c430,
        crate::scripts::conditions::script_get_seconds_passed_condition_function(
            e,
            engine_core::Ptr::new(0),
            crate::word_as(a.script_obj),
            0u32,
            crate::word_as(a.result)
        )
    )
}

// Typed from 005c24b0
pub fn script_update_audio_media(e: &mut Engine, a: ScriptArgs) -> bool {
    if let Some([number]) = a.parse_into(e, [0]) {
        engine_core::typed_call!(
            crate::audio::FAMILY,
            0x0083_0010,
            crate::audio::media::fn_00830010(e, crate::word_as(number))
        );
        engine_core::typed_call!(
            crate::audio::FAMILY,
            0x0083_04c0,
            crate::audio::media::fn_008304c0(e)
        );
        engine_core::typed_call!(
            crate::audio::FAMILY,
            0x0082_fb70,
            crate::audio::media::fn_0082fb70(e)
        );
    }
    true
}

// Typed from 005c3c90
pub fn script_show(e: &mut Engine, a: ScriptArgs) -> bool {
    const MSG_SHOW_VALUE: u32 = 0x0103_ac30;
    let Some([value]) = a.parse_into(e, [0]) else {
        return false;
    };
    commands::console_print(e, &args![MSG_SHOW_VALUE, f64::from(f32::from_bits(value))]);
    true
}

// Typed from 005c6f50
pub fn script_get_talked_to_pc_param(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([argument]) = commands::parse_into(e, a, [0]) else {
        return false;
    };
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x0059_e0f0,
        crate::scripts::conditions::script_get_talked_to_pc_condition_function(
            e,
            engine_core::Ptr::new(0),
            crate::word_as(argument),
            0u32,
            crate::word_as(a.result)
        )
    )
}

// Typed from 005c70d0
pub fn script_get_stage_done(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([first, second]) = commands::parse_into(e, a, [0, 0]) else {
        return false;
    };
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x0059_e490,
        crate::scripts::conditions::script_get_stage_done_condition_function(
            e,
            crate::word_as(a.this_obj),
            crate::word_as(first),
            crate::word_as(second),
            crate::word_as(a.result)
        )
    )
}

// Typed from 005c7140
pub fn script_set_stage(e: &mut Engine, a: ScriptArgs) -> bool {
    conditions::set_result(e, a.result, 0.0);
    let Some([quest, stage]) = commands::parse_into(e, a, [0, 0]) else {
        return false;
    };
    if quest != 0
        && engine_core::typed_call!(crate::scripts::FAMILY, 0x0060_d510, crate::scripts::quest_state::tes_quest_set_stage_done(e, crate::word_as(quest), crate::word_as(stage & u32::from(u8::MAX))); words quest, stage & u32::from(u8::MAX))
    {
        conditions::set_result(e, a.result, 1.0);
    }
    true
}

// Typed from 005c71c0
pub fn script_start_quest(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([quest]) = commands::parse_into(e, a, [0]) else {
        return false;
    };
    if quest != 0 {
        engine_core::typed_call!(crate::scripts::FAMILY, 0x0060_c9c0, crate::scripts::quest::fn_0060c9c0(e, crate::word_as(quest), 1u8); words quest, 1u32);
    }
    true
}

// Typed from 005c7220
pub fn script_stop_quest(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([quest]) = commands::parse_into(e, a, [0]) else {
        return false;
    };
    if quest != 0 {
        engine_core::typed_call!(crate::scripts::FAMILY, 0x0060_c9c0, crate::scripts::quest::fn_0060c9c0(e, crate::word_as(quest), 0u8); words quest, 0u32);
    }
    true
}

// Typed from 005c7280
pub fn script_complete_quest(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([quest]) = commands::parse_into(e, a, [0]) else {
        return false;
    };
    if quest != 0 {
        engine_core::typed_call!(crate::scripts::FAMILY, 0x0060_ca30, crate::scripts::quest::fn_0060ca30(e, crate::word_as(quest), 1u8); words quest, 1u32);
    }
    true
}

// Typed from 005c72e0
pub fn script_get_faction_rank_difference(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([first, second]) = commands::parse_into(e, a, [0, 0]) else {
        return false;
    };
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x0059_e510,
        crate::scripts::conditions::script_get_faction_rank_difference_condition_function(
            e,
            crate::word_as(a.this_obj),
            crate::word_as(first),
            crate::word_as(second),
            crate::word_as(a.result)
        )
    )
}

// Typed from 005c7660
pub fn script_set_cell_flag_20(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([cell, number]) = commands::parse_into(e, a, [0, 0]) else {
        return false;
    };
    if cell != 0 {
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_4340, crate::cell_refs::methods::tesobjectcell_clear_c_cell_flags(e, crate::word_as(cell), crate::word_as(u32::from((number as i32) > 0))); words cell, u32::from((number as i32) > 0));
    }
    true
}

// Typed from 005c7d00
pub fn script_get_is_used_item_type(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([kind]) = commands::parse_into(e, a, [0]) else {
        return false;
    };
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x0059_fa90,
        crate::scripts::conditions::script_get_is_used_item_type_condition_function(
            e,
            crate::word_as(a.this_obj),
            crate::word_as(kind & u32::from(u8::MAX)),
            0u32,
            crate::word_as(a.result)
        )
    )
}

// Typed from 005c80a0
pub fn script_set_faction_reaction(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([first, second, value]) = commands::parse_into(e, a, [0, 0, 0]) else {
        return false;
    };
    conditions::set_result(e, a.result, 0.0);
    if second != 0 && first != 0 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005f_d3d0,
            crate::forms::methods::tesfaction_invoke_reaction(
                e,
                crate::word_as(first),
                crate::word_as(second),
                crate::word_as(value)
            )
        );
    }
    true
}

// Typed from 005c82c0
pub fn script_modify_faction_reaction(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([first, second, value]) = commands::parse_into(e, a, [0, 0, 0]) else {
        return false;
    };
    conditions::set_result(e, a.result, 0.0);
    if second != 0 && first != 0 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005f_d400,
            crate::forms::methods::tesfaction_invoke_reaction_2(
                e,
                crate::word_as(first),
                crate::word_as(second),
                crate::word_as(value)
            )
        );
    }
    true
}

// Typed from 005ce2f0
pub fn script_set_reference_flag_800000(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([flag]) = a.parse_into(e, [0]) else {
        return false;
    };
    if !a.this_obj.is_null() {
        engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4650, crate::forms::tesform::set_flag_800000(e, crate::word_as(a.this_obj), crate::word_as(u32::from(flag != 0))); words a.this_obj, u32::from(flag != 0));
    }
    true
}

// Typed from 005d4fa0
pub fn script_has_perk(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([perk, rank]) = a.parse_into(e, [0, 0]) else {
        return false;
    };
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005a_4630,
        crate::scripts::conditions_p2b::script_has_perk_condition_function(
            e,
            crate::word_as(a.this_obj),
            crate::word_as(perk),
            crate::word_as(rank),
            crate::word_as(a.result)
        )
    )
}

// Typed from 005d51a0
pub fn script_reward_karma(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([amount]) = a.parse_into(e, [0]) else {
        return false;
    };
    let player = commands::player(e);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0094_fd30,
        crate::ai::player_character_p2::player_character_reward_karma(
            e,
            crate::word_as(player),
            crate::word_as(amount)
        )
    );
    true
}

// Typed from 005d7290
pub fn script_open_chargen_menu(e: &mut Engine, a: ScriptArgs) -> bool {
    open_character_menu(e, a, false, false)
}

// Typed from 005d72f0
pub fn script_open_chargen_menu_with_option(e: &mut Engine, a: ScriptArgs) -> bool {
    open_character_menu(e, a, false, true)
}

// Typed from 005d7350
pub fn script_open_alternate_chargen_menu(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([value, mode]) = a.parse_into(e, [0, 1]) else {
        return false;
    };
    engine_core::typed_call!(crate::interface::FAMILY, 0x0070_62a0, crate::interface::interface_cpp_p2::fn_007062a0(e, 1u32, crate::word_as(value), 0u8, crate::word_as(u32::from(mode == 1))); words 1u32, value, 0u32, u32::from(mode == 1));
    true
}

// Typed from 005d73d0
pub fn script_open_alternate_chargen_menu_with_option(e: &mut Engine, a: ScriptArgs) -> bool {
    open_character_menu(e, a, true, true)
}

// Typed from 005d78c0
pub fn script_set_switch_flag(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([value]) = a.parse_into(e, [u32::MAX]) else {
        return false;
    };
    if value <= 1 {
        engine_core::typed_call!(crate::scripts::FAMILY, 0x005d_7930, crate::scripts::fields::tesscriptfunctions_write_switch_flag(e, crate::word_as(u8::from(value != 0))); words u8::from(value != 0));
    }
    true
}

// Typed from 005d82a0
pub fn script_start_radio_conversation(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([value]) = a.parse_into(e, [0]) else {
        return false;
    };
    engine_core::typed_call!(
        crate::audio::FAMILY,
        0x0083_5be0,
        crate::audio::radio::fallout_radio_start_radio_conversation(
            e,
            crate::word_as(a.this_obj),
            crate::word_as(value)
        )
    );
    true
}

// Typed from 005d83b0
pub fn script_clear_merchant_container(e: &mut Engine, a: ScriptArgs) -> bool {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_a9b0,
        crate::cell_refs::refr_members::set_merchant_container(e, crate::word_as(a.this_obj), 0u32)
    );
    true
}

// Typed from 005d83d0
pub fn script_set_merchant_container(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([value]) = a.parse_into(e, [0]) else {
        return false;
    };
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_a9b0,
        crate::cell_refs::refr_members::set_merchant_container(
            e,
            crate::word_as(a.this_obj),
            crate::word_as(value)
        )
    );
    true
}

// Typed from 005d87a0
pub fn script_add_screen_splatter(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([integer, first, second, third]) = a.parse_into(e, [0, 0, 0, 0]) else {
        return false;
    };
    let [first, second, third] = [first, second, third].map(x87_quiet_bits);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004d_e8e0,
        crate::forms::run_004de420::fn_004de8e0(
            e,
            crate::word_as(integer),
            crate::word_as(first),
            crate::word_as(0u32),
            crate::word_as(second),
            crate::word_as(third)
        )
    );
    true
}

// Typed from 005d9500
pub fn script_clear_faction_flag_10(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([value]) = a.parse_into(e, [0]) else {
        return false;
    };
    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_eb90, crate::forms::actor_data_factions::set_flag_10(e, crate::word_as(value), 0u8); words value, 0u32);
    true
}

// Typed from 005d9ac0
pub fn script_force_active_quest(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([quest]) = a.parse_into(e, [0]) else {
        return false;
    };
    if quest != 0 {
        let player = commands::player(e);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0095_29d0,
            crate::ai::methods::player_character_set_active_quest(
                e,
                crate::word_as(player),
                crate::word_as(quest)
            )
        );
    }
    true
}

// Typed from 005da180
pub fn script_reset_quest(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([form]) = a.parse_into(e, [0]) else {
        return false;
    };
    if form != 0 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0060_d720,
            crate::forms::quest_log::reset_quest(e, crate::word_as(form))
        );
    }
    true
}

// Typed from 005da260
pub fn script_refresh_damaged_reference(e: &mut Engine, a: ScriptArgs) -> bool {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_7d10,
        crate::forms::component_queries::bgsdestructibleobjectform_invoke_get_extra_list(
            e,
            crate::word_as(a.this_obj)
        )
    );
    true
}

// Typed from 005da980
pub fn script_set_player_young(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([flag]) = a.parse_into(e, [0]) else {
        return false;
    };
    let player = commands::player(e);
    engine_core::typed_call!(crate::ai::FAMILY, 0x0096_9820, crate::ai::playercharacter_p4::fn_00969820(e, crate::word_as(player), crate::word_as(u32::from(flag != 0))); words player, u32::from(flag != 0));
    true
}

// Typed from 005da9e0
pub fn script_set_player_toddler(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([flag]) = a.parse_into(e, [0]) else {
        return false;
    };
    let player = commands::player(e);
    engine_core::typed_call!(crate::ai::FAMILY, 0x0096_97c0, crate::ai::playercharacter_p4::fn_009697c0(e, crate::word_as(player), crate::word_as(u32::from(flag != 0))); words player, u32::from(flag != 0));
    true
}

// Typed from 005dc350
pub fn script_square_root(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([value_bits]) = a.parse_into(e, [0.0f32.to_bits()]) else {
        return false;
    };
    let result = engine_core::typed_call!(crate::pathing::FAMILY, 0x0040_19b0, crate::pathing::point::root(e, crate::word_as(f32::from_bits(value_bits))); registers f32::from_bits(value_bits)).f64();
    conditions::set_result(e, a.result, result);
    true
}

// Typed from 005dc480
pub fn script_absolute_value(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([value_bits]) = a.parse_into(e, [0.0f32.to_bits()]) else {
        return false;
    };
    let result = engine_core::typed_call!(crate::pathing::FAMILY, 0x0040_8840, crate::pathing::point::abs(e, crate::word_as(f32::from_bits(value_bits))); registers f32::from_bits(value_bits)).f64();
    conditions::set_result(e, a.result, result);
    true
}

// Typed from 005ddc90
pub fn script_reputation_title_index(e: &mut Engine, a: ScriptArgs) -> bool {
    const LAST_TITLE_CATEGORY: u32 = 2;
    let Some([object, index]) = a.parse_into(e, [0, 0]) else {
        return false;
    };
    if index > LAST_TITLE_CATEGORY {
        return false;
    }
    let value = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0061_6a90,
        crate::forms::reputation::title_index(e, crate::word_as(object), crate::word_as(index))
    ) as i8;
    conditions::set_result(e, a.result, f64::from(value));
    true
}

// Typed from 005de1d0
pub fn script_set_first_short_setting(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([value]) = a.parse_into(e, [0]) else {
        return false;
    };
    let Ok(value) = u16::try_from(value) else {
        return false;
    };
    engine_core::typed_call!(crate::scripts::FAMILY, 0x005d_e240, crate::scripts::fields::tesscriptfunctions_write_global_u16_1(e, crate::word_as(value)); words value);
    true
}

// Typed from 005de250
pub fn script_set_second_short_setting(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([value]) = a.parse_into(e, [0]) else {
        return false;
    };
    let Ok(value) = u16::try_from(value) else {
        return false;
    };
    engine_core::typed_call!(crate::scripts::FAMILY, 0x005d_e2c0, crate::scripts::fields::tesscriptfunctions_write_global_u16_2(e, crate::word_as(value)); words value);
    true
}

// Typed from 005de3a0
pub fn script_set_task_thread_sleep(e: &mut Engine, a: ScriptArgs) -> bool {
    const MSG_PAUSE_SLEEP: u32 = 0x0103_d0fc;
    let Some([value]) = a.parse_into(e, [0]) else {
        return false;
    };
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_e410,
        crate::scripts::fields::tesscriptfunctions_write_task_thread_pause_sleep(
            e,
            crate::word_as(value)
        )
    );
    commands::console_print(e, &args![MSG_PAUSE_SLEEP, value]);
    true
}

// Typed from 005de420
pub fn script_set_task_thread_update_sleep(e: &mut Engine, a: ScriptArgs) -> bool {
    const MSG_UPDATE_SLEEP: u32 = 0x0103_d128;
    let Some([value]) = a.parse_into(e, [0]) else {
        return false;
    };
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_e490,
        crate::scripts::fields::tesscriptfunctions_write_task_thread_update_sleep(
            e,
            crate::word_as(value)
        )
    );
    commands::console_print(e, &args![MSG_UPDATE_SLEEP, value]);
    true
}

// Typed from 005de600
pub fn script_add_to_form_list(e: &mut Engine, a: ScriptArgs) -> bool {
    conditions::set_result(e, a.result, 0.0);
    let Some([first, second]) = a.parse_into(e, [0, 0]) else {
        return false;
    };
    if second != 0 && first != 0 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0059_0010,
            crate::forms::actor_forms::update_form_list_2(
                e,
                crate::word_as(first),
                crate::word_as(second)
            )
        );
    }
    true
}

// Typed from 005de670
pub fn script_add_to_container(e: &mut Engine, a: ScriptArgs) -> bool {
    const CONTAINER_ITEMS: u32 = 0x30;
    conditions::set_result(e, a.result, 0.0);
    let Some([container, item, number]) = a.parse_into(e, [0, 0, 0]) else {
        return false;
    };
    if container != 0 && item != 0 {
        engine_core::typed_call!(crate::forms::FAMILY, 0x0048_7a00, crate::forms::leveled_list::add_script_object(e, crate::word_as(container.wrapping_add(CONTAINER_ITEMS)), crate::word_as(container), crate::word_as(number & u32::from(u16::MAX)), crate::word_as(1u32), crate::word_as(item), 0u32); words container.wrapping_add(CONTAINER_ITEMS), container, number & u32::from(u16::MAX), 1u32, item, 0u32);
    }
    true
}

// Typed from 005e0020
pub fn script_set_flag_if_one(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([value]) = a.parse_into(e, [0]) else {
        return false;
    };
    engine_core::typed_call!(crate::scripts::FAMILY, 0x005e_0080, crate::scripts::fields::tesscriptfunctions_write_stored_flag(e, crate::word_as(u8::from(value == 1))); words u8::from(value == 1));
    true
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x005b_7660, script_force_weather(ScriptArgs) -> bool),
        entry!(0x005b_76f0, script_apply_image_space_modifier(ScriptArgs) -> bool),
        entry!(0x005b_7760, script_remove_image_space_modifier(ScriptArgs) -> bool),
        entry!(0x005b_77c0, script_set_cell_extra_form(ScriptArgs) -> bool),
        entry!(0x005b_b4f0, script_place_skin(ScriptArgs) -> bool),
        entry!(0x005b_c150, script_parse_optional_word(ScriptArgs) -> bool),
        entry!(0x005c_0db0, script_get_current_time(ScriptArgs) -> bool),
        entry!(0x005c_0dd0, script_get_seconds_passed(ScriptArgs) -> bool),
        entry!(0x005c_24b0, script_update_audio_media(ScriptArgs) -> bool),
        entry!(0x005c_3c90, script_show(ScriptArgs) -> bool),
        entry!(0x005c_6f50, script_get_talked_to_pc_param(ScriptArgs) -> bool),
        entry!(0x005c_70d0, script_get_stage_done(ScriptArgs) -> bool),
        entry!(0x005c_7140, script_set_stage(ScriptArgs) -> bool),
        entry!(0x005c_71c0, script_start_quest(ScriptArgs) -> bool),
        entry!(0x005c_7220, script_stop_quest(ScriptArgs) -> bool),
        entry!(0x005c_7280, script_complete_quest(ScriptArgs) -> bool),
        entry!(0x005c_72e0, script_get_faction_rank_difference(ScriptArgs) -> bool),
        entry!(0x005c_7660, script_set_cell_flag_20(ScriptArgs) -> bool),
        entry!(0x005c_7d00, script_get_is_used_item_type(ScriptArgs) -> bool),
        entry!(0x005c_80a0, script_set_faction_reaction(ScriptArgs) -> bool),
        entry!(0x005c_82c0, script_modify_faction_reaction(ScriptArgs) -> bool),
        entry!(0x005c_e2f0, script_set_reference_flag_800000(ScriptArgs) -> bool),
        entry!(0x005d_4fa0, script_has_perk(ScriptArgs) -> bool),
        entry!(0x005d_51a0, script_reward_karma(ScriptArgs) -> bool),
        entry!(0x005d_7290, script_open_chargen_menu(ScriptArgs) -> bool),
        entry!(0x005d_72f0, script_open_chargen_menu_with_option(ScriptArgs) -> bool),
        entry!(0x005d_7350, script_open_alternate_chargen_menu(ScriptArgs) -> bool),
        entry!(0x005d_73d0, script_open_alternate_chargen_menu_with_option(ScriptArgs) -> bool),
        entry!(0x005d_78c0, script_set_switch_flag(ScriptArgs) -> bool),
        entry!(0x005d_82a0, script_start_radio_conversation(ScriptArgs) -> bool),
        entry!(0x005d_83b0, script_clear_merchant_container(ScriptArgs) -> bool),
        entry!(0x005d_83d0, script_set_merchant_container(ScriptArgs) -> bool),
        entry!(0x005d_87a0, script_add_screen_splatter(ScriptArgs) -> bool),
        entry!(0x005d_9500, script_clear_faction_flag_10(ScriptArgs) -> bool),
        entry!(0x005d_9ac0, script_force_active_quest(ScriptArgs) -> bool),
        entry!(0x005d_a180, script_reset_quest(ScriptArgs) -> bool),
        entry!(0x005d_a260, script_refresh_damaged_reference(ScriptArgs) -> bool),
        entry!(0x005d_a980, script_set_player_young(ScriptArgs) -> bool),
        entry!(0x005d_a9e0, script_set_player_toddler(ScriptArgs) -> bool),
        entry!(0x005d_c350, script_square_root(ScriptArgs) -> bool),
        entry!(0x005d_c480, script_absolute_value(ScriptArgs) -> bool),
        entry!(0x005d_dc90, script_reputation_title_index(ScriptArgs) -> bool),
        entry!(0x005d_e1d0, script_set_first_short_setting(ScriptArgs) -> bool),
        entry!(0x005d_e250, script_set_second_short_setting(ScriptArgs) -> bool),
        entry!(0x005d_e3a0, script_set_task_thread_sleep(ScriptArgs) -> bool),
        entry!(0x005d_e420, script_set_task_thread_update_sleep(ScriptArgs) -> bool),
        entry!(0x005d_e600, script_add_to_form_list(ScriptArgs) -> bool),
        entry!(0x005d_e670, script_add_to_container(ScriptArgs) -> bool),
        entry!(0x005e_0020, script_set_flag_if_one(ScriptArgs) -> bool),
    ]
}
