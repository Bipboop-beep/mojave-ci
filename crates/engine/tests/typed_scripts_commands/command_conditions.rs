//! Isolate parsing, forwarding and result handling from the condition tested
//! in the condition suites. The address double can return either value of AL.
use super::*;
use engine_typed::scripts::{command_conditions, script_args::ScriptArgs};

#[test]
fn command_from_005b4b20() {
    Diff::new(entry!(0x005b_4b20, command_conditions::command_get_distance(ScriptArgs) -> bool))
        .condition(0x0059_bfa0)
        .run()
        .assert_same();
    Diff::new(entry!(0x005b_4b80, command_conditions::command_get_in_zone(ScriptArgs) -> bool))
        .condition(0x0059_c010)
        .run()
        .assert_same();
    Diff::new(entry!(0x005b_d880, command_conditions::command_has_loaded3_d(ScriptArgs) -> bool))
        .condition(0x0059_c4c0)
        .run()
        .assert_same();
    Diff::new(entry!(0x005b_d8a0, command_conditions::command_get_actor_value(ScriptArgs) -> bool))
        .condition(0x0059_c4f0)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x005b_d900, command_conditions::command_get_permanent_actor_value(ScriptArgs) -> bool),
    )
    .condition(0x0059_c680)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x005b_e6a0, command_conditions::command_get_fatigue_percentage(ScriptArgs) -> bool),
    )
    .condition(0x0059_c760)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x005b_e6c0, command_conditions::command_get_health_percentage(ScriptArgs) -> bool),
    )
    .condition(0x0059_c7e0)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x005b_e6e0, command_conditions::command_get_base_actor_value(ScriptArgs) -> bool),
    )
    .condition(0x0059_c5d0)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x005b_e740, command_conditions::command_get_causeof_death(ScriptArgs) -> bool),
    )
    .condition(0x005a_3d30)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x005b_e830, command_conditions::command_get_killing_blow_limb(ScriptArgs) -> bool),
    )
    .condition(0x005a_3e10)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x005b_e850, command_conditions::command_has_friend_disposition(ScriptArgs) -> bool),
    )
    .condition(0x005a_3e90)
    .run()
    .assert_same();
    Diff::new(entry!(0x005c_1b60, command_conditions::command_get_scale(ScriptArgs) -> bool))
        .condition(0x0059_c930)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x005c_1ce0, command_conditions::command_get_line_of_sight(ScriptArgs) -> bool),
    )
    .condition(0x0059_c990)
    .run()
    .assert_same();
    Diff::new(entry!(0x005c_48c0, command_conditions::command_get_disabled(ScriptArgs) -> bool))
        .condition(0x0059_cf50)
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_48e0, command_conditions::command_get_locked(ScriptArgs) -> bool))
        .condition(0x0059_d010)
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_4900, command_conditions::command_get_lock_level(ScriptArgs) -> bool))
        .condition(0x0059_d100)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x005c_4920, command_conditions::command_get_is_lock_broken(ScriptArgs) -> bool),
    )
    .condition(0x0059_d1d0)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x005c_4a10, command_conditions::command_get_is_voice_type(ScriptArgs) -> bool),
    )
    .condition(0x0059_f450)
    .run()
    .assert_same();
    Diff::new(entry!(0x005c_6800, command_conditions::command_get_vampire(ScriptArgs) -> bool))
        .condition(0x0059_d2a0)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x005c_6820, command_conditions::command_get_clothing_value(ScriptArgs) -> bool),
    )
    .condition(0x0059_d320)
    .run()
    .assert_same();
    Diff::new(entry!(0x005c_6840, command_conditions::command_same_faction(ScriptArgs) -> bool))
        .condition(0x0059_d400)
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_68a0, command_conditions::command_same_race(ScriptArgs) -> bool))
        .condition(0x0059_d540)
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_6900, command_conditions::command_same_sex(ScriptArgs) -> bool))
        .condition(0x0059_d610)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x005c_6960, command_conditions::command_same_faction_as_pc(ScriptArgs) -> bool),
    )
    .condition(0x0059_d400)
    .run()
    .assert_same();
}

#[test]
fn command_from_005c6990() {
    Diff::new(entry!(0x005c_6990, command_conditions::command_same_race_as_pc(ScriptArgs) -> bool))
        .condition(0x0059_d540)
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_69c0, command_conditions::command_same_sex_as_pc(ScriptArgs) -> bool))
        .condition(0x0059_d610)
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_69f0, command_conditions::command_get_detected(ScriptArgs) -> bool))
        .condition(0x0059_d6e0)
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_6a50, command_conditions::command_get_dead(ScriptArgs) -> bool))
        .condition(0x0059_d840)
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_6a70, command_conditions::command_get_item_count(ScriptArgs) -> bool))
        .condition(0x0059_d8e0)
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_6d90, command_conditions::command_get_equipped(ScriptArgs) -> bool))
        .condition(0x0059_da90)
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_6df0, command_conditions::command_get_gold(ScriptArgs) -> bool))
        .condition(0x0059_dbe0)
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_6e10, command_conditions::command_get_sleeping(ScriptArgs) -> bool))
        .condition(0x0059_dc90)
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_6e30, command_conditions::command_get_sitting(ScriptArgs) -> bool))
        .condition(0x0059_dd90)
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_6e50, command_conditions::command_get_furniture_marker_id(ScriptArgs) -> bool)).condition(0x0059_de90).run().assert_same();
    Diff::new(entry!(0x005c_6e70, command_conditions::command_is_current_furniture_ref(ScriptArgs) -> bool)).condition(0x0059_df40).run().assert_same();
    Diff::new(entry!(0x005c_6ed0, command_conditions::command_is_current_furniture_obj(ScriptArgs) -> bool)).condition(0x0059_dfe0).run().assert_same();
    Diff::new(
        entry!(0x005c_6f30, command_conditions::command_get_talked_to_pc(ScriptArgs) -> bool),
    )
    .condition(0x0059_e0f0)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x005c_6fb0, command_conditions::command_get_quest_running(ScriptArgs) -> bool),
    )
    .condition(0x0059_e320)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x005c_7010, command_conditions::command_get_quest_completed(ScriptArgs) -> bool),
    )
    .condition(0x0059_e390)
    .run()
    .assert_same();
    Diff::new(entry!(0x005c_7070, command_conditions::command_get_stage(ScriptArgs) -> bool))
        .condition(0x0059_e420)
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_7350, command_conditions::command_get_alarmed(ScriptArgs) -> bool))
        .condition(0x0059_e650)
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_7370, command_conditions::command_is_pleasant(ScriptArgs) -> bool))
        .condition(0x0059_e700)
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_7390, command_conditions::command_is_cloudy(ScriptArgs) -> bool))
        .condition(0x0059_e7f0)
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_73b0, command_conditions::command_is_raining(ScriptArgs) -> bool))
        .condition(0x0059_e8e0)
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_73d0, command_conditions::command_is_snowing(ScriptArgs) -> bool))
        .condition(0x0059_ea10)
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_73f0, command_conditions::command_get_wind_speed(ScriptArgs) -> bool))
        .condition(0x005a_1880)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x005c_7410, command_conditions::command_get_current_weather_percent(ScriptArgs) -> bool),
    )
    .condition(0x0059_eb60)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x005c_7430, command_conditions::command_get_is_current_weather(ScriptArgs) -> bool),
    )
    .condition(0x0059_ebb0)
    .run()
    .assert_same();
}

#[test]
fn command_from_005c7490() {
    Diff::new(entry!(0x005c_7490, command_conditions::command_get_attacked(ScriptArgs) -> bool))
        .condition(0x0059_ec30)
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_74b0, command_conditions::command_get_is_creature(ScriptArgs) -> bool))
        .condition(0x0059_ecc0)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x005c_74d0, command_conditions::command_get_should_attack(ScriptArgs) -> bool),
    )
    .condition(0x0059_ed30)
    .run()
    .assert_same();
    Diff::new(entry!(0x005c_7530, command_conditions::command_get_in_cell(ScriptArgs) -> bool))
        .condition(0x0059_ef60)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x005c_7590, command_conditions::command_get_in_cell_param(ScriptArgs) -> bool),
    )
    .condition(0x0059_ef60)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x005c_7600, command_conditions::command_get_in_worldspace(ScriptArgs) -> bool),
    )
    .condition(0x0059_f0c0)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x005c_76d0, command_conditions::command_get_in_same_cell(ScriptArgs) -> bool),
    )
    .condition(0x0059_ee80)
    .run()
    .assert_same();
    Diff::new(entry!(0x005c_7730, command_conditions::command_get_is_class(ScriptArgs) -> bool))
        .condition(0x0059_f180)
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_7890, command_conditions::command_get_is_race(ScriptArgs) -> bool))
        .condition(0x0059_f240)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x005c_78f0, command_conditions::command_get_is_creature_type(ScriptArgs) -> bool),
    )
    .condition(0x0059_f300)
    .run()
    .assert_same();
    Diff::new(entry!(0x005c_7950, command_conditions::command_get_is_sex(ScriptArgs) -> bool))
        .condition(0x0059_f3c0)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x005c_79b0, command_conditions::command_get_is_playable_race(ScriptArgs) -> bool),
    )
    .condition(0x0059_f540)
    .run()
    .assert_same();
    Diff::new(entry!(0x005c_79d0, command_conditions::command_get_in_faction(ScriptArgs) -> bool))
        .condition(0x0059_f630)
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_7a30, command_conditions::command_get_pc_is_class(ScriptArgs) -> bool))
        .condition(0x0059_f180)
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_7a90, command_conditions::command_get_pc_is_race(ScriptArgs) -> bool))
        .condition(0x0059_f240)
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_7af0, command_conditions::command_get_pc_is_sex(ScriptArgs) -> bool))
        .condition(0x0059_f3c0)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x005c_7b50, command_conditions::command_get_pc_in_faction(ScriptArgs) -> bool),
    )
    .condition(0x0059_f630)
    .run()
    .assert_same();
    Diff::new(entry!(0x005c_7bb0, command_conditions::command_get_is_id(ScriptArgs) -> bool))
        .condition(0x0059_f7b0)
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_7c10, command_conditions::command_is_in_list(ScriptArgs) -> bool))
        .condition(0x0059_f890)
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_7c70, command_conditions::command_is_child(ScriptArgs) -> bool))
        .condition(0x0059_f940)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x005c_7ca0, command_conditions::command_get_is_used_item(ScriptArgs) -> bool),
    )
    .condition(0x0059_f9b0)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x005c_7d60, command_conditions::command_get_used_item_level(ScriptArgs) -> bool),
    )
    .condition(0x0059_fb00)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x005c_7d80, command_conditions::command_get_used_item_activate(ScriptArgs) -> bool),
    )
    .condition(0x0059_fb50)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x005c_7da0, command_conditions::command_get_is_reference(ScriptArgs) -> bool),
    )
    .condition(0x0059_fbb0)
    .run()
    .assert_same();
}

#[test]
fn command_from_005c7e00() {
    Diff::new(
        entry!(0x005c_7e00, command_conditions::command_get_faction_rank(ScriptArgs) -> bool),
    )
    .condition(0x0059_fc50)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x005c_83d0, command_conditions::command_get_xp_for_next_level(ScriptArgs) -> bool),
    )
    .condition(0x005a_58c0)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x005c_83f0, command_conditions::command_get_global_value(ScriptArgs) -> bool),
    )
    .condition(0x0059_fd30)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x005c_d990, command_conditions::command_get_detection_level(ScriptArgs) -> bool),
    )
    .condition(0x005a_1ee0)
    .run()
    .assert_same();
    Diff::new(entry!(0x005c_d9f0, command_conditions::command_is_swimming(ScriptArgs) -> bool))
        .condition(0x005a_1fa0)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x005c_dea0, command_conditions::command_get_amount_sold_stolen(ScriptArgs) -> bool),
    )
    .condition(0x005a_2050)
    .run()
    .assert_same();
    Diff::new(entry!(0x005c_df50, command_conditions::command_get_pc_expelled(ScriptArgs) -> bool))
        .condition(0x005a_20d0)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x005c_e060, command_conditions::command_get_pc_faction_murder(ScriptArgs) -> bool),
    )
    .condition(0x005a_2150)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x005c_e130, command_conditions::command_get_pc_enemyof_faction(ScriptArgs) -> bool),
    )
    .condition(0x005a_21f0)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x005c_e200, command_conditions::command_get_pc_faction_attack(ScriptArgs) -> bool),
    )
    .condition(0x005a_2290)
    .run()
    .assert_same();
    Diff::new(entry!(0x005c_e2d0, command_conditions::command_get_destroyed(ScriptArgs) -> bool))
        .condition(0x005a_2330)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x005c_ea30, command_conditions::command_has_magic_effect(ScriptArgs) -> bool),
    )
    .condition(0x005a_2390)
    .run()
    .assert_same();
    Diff::new(entry!(0x005c_ea90, command_conditions::command_is_spell_target(ScriptArgs) -> bool))
        .condition(0x005a_2440)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x005c_eaf0, command_conditions::command_get_spell_usage_num(ScriptArgs) -> bool),
    )
    .condition(0x005a_24f0)
    .run()
    .assert_same();
    Diff::new(entry!(0x005c_eb50, command_conditions::command_get_vats_mode(ScriptArgs) -> bool))
        .condition(0x005a_2590)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x005c_eb70, command_conditions::command_get_vats_target_height(ScriptArgs) -> bool),
    )
    .condition(0x005a_25f0)
    .run()
    .assert_same();
    Diff::new(entry!(0x005c_fd70, command_conditions::command_get_total_persuasion_number(ScriptArgs) -> bool)).condition(0x005a_2a50).run().assert_same();
    Diff::new(entry!(0x005c_fd90, command_conditions::command_get_sandman(ScriptArgs) -> bool))
        .condition(0x005a_2810)
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_fdb0, command_conditions::command_get_cannibal(ScriptArgs) -> bool))
        .condition(0x005a_2890)
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_fdd0, command_conditions::command_has_been_eaten(ScriptArgs) -> bool))
        .condition(0x005a_29d0)
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_ff90, command_conditions::command_get_is_ghost(ScriptArgs) -> bool))
        .condition(0x005a_2a60)
        .run()
        .assert_same();
    Diff::new(entry!(0x005d_0900, command_conditions::command_get_unconscious(ScriptArgs) -> bool))
        .condition(0x0059_fee0)
        .run()
        .assert_same();
    Diff::new(entry!(0x005d_09c0, command_conditions::command_get_restrained(ScriptArgs) -> bool))
        .condition(0x0059_ff90)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x005d_0c70, command_conditions::command_get_offers_services_now(ScriptArgs) -> bool),
    )
    .condition(0x005a_2af0)
    .run()
    .assert_same();
}

#[test]
fn command_from_005d0e10() {
    Diff::new(entry!(0x005d_0e10, command_conditions::command_get_barter_gold(ScriptArgs) -> bool))
        .condition(0x005a_2ba0)
        .run()
        .assert_same();
    Diff::new(entry!(0x005d_1110, command_conditions::command_is_x_box(ScriptArgs) -> bool))
        .condition(0x005a_37b0)
        .run()
        .assert_same();
    Diff::new(entry!(0x005d_1130, command_conditions::command_is_ps3(ScriptArgs) -> bool))
        .condition(0x005a_3820)
        .run()
        .assert_same();
    Diff::new(entry!(0x005d_1150, command_conditions::command_is_win32(ScriptArgs) -> bool))
        .condition(0x005a_3870)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x005d_1170, command_conditions::command_is_actor_using_a_torch(ScriptArgs) -> bool),
    )
    .condition(0x005a_2c30)
    .run()
    .assert_same();
    Diff::new(entry!(0x005d_1190, command_conditions::command_is_time_passing(ScriptArgs) -> bool))
        .condition(0x005a_2c70)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x005d_15b0, command_conditions::command_get_armor_rating_upper_body(ScriptArgs) -> bool),
    )
    .condition(0x005a_2ce0)
    .run()
    .assert_same();
    Diff::new(entry!(0x005d_1870, command_conditions::command_get_player_has_last_ridden_horse(ScriptArgs) -> bool)).condition(0x005a_2a50).run().assert_same();
    Diff::new(entry!(0x005d_1a30, command_conditions::command_is_sneaking(ScriptArgs) -> bool))
        .condition(0x005a_2f60)
        .run()
        .assert_same();
    Diff::new(entry!(0x005d_1a50, command_conditions::command_is_running(ScriptArgs) -> bool))
        .condition(0x005a_3010)
        .run()
        .assert_same();
    Diff::new(entry!(0x005d_1a70, command_conditions::command_get_friend_hit(ScriptArgs) -> bool))
        .condition(0x005a_30c0)
        .run()
        .assert_same();
    Diff::new(entry!(0x005d_1a90, command_conditions::command_is_in_combat(ScriptArgs) -> bool))
        .condition(0x005a_3180)
        .run()
        .assert_same();
    Diff::new(entry!(0x005d_4b40, command_conditions::command_get_time_dead(ScriptArgs) -> bool))
        .condition(0x005a_3a30)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x005d_4c40, command_conditions::command_get_last_player_action(ScriptArgs) -> bool),
    )
    .condition(0x005a_3af0)
    .run()
    .assert_same();
    Diff::new(entry!(0x005d_4c60, command_conditions::command_is_player_action_active(ScriptArgs) -> bool)).condition(0x005a_3b20).run().assert_same();
    Diff::new(
        entry!(0x005d_4d30, command_conditions::command_is_talking_activator_actor(ScriptArgs) -> bool),
    )
    .condition(0x005a_3b90)
    .run()
    .assert_same();
    Diff::new(entry!(0x005d_5330, command_conditions::command_get_has_note(ScriptArgs) -> bool))
        .condition(0x005a_3bf0)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x005d_5630, command_conditions::command_get_hit_location(ScriptArgs) -> bool),
    )
    .condition(0x005a_3c30)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x005d_5680, command_conditions::command_get_last_hit_critical(ScriptArgs) -> bool),
    )
    .condition(0x005a_3c90)
    .run()
    .assert_same();
    Diff::new(entry!(0x005d_56d0, command_conditions::command_is_pc1st_person(ScriptArgs) -> bool))
        .condition(0x005a_3d00)
        .run()
        .assert_same();
    Diff::new(entry!(0x005d_74e0, command_conditions::command_is_killer(ScriptArgs) -> bool))
        .condition(0x005a_3f00)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x005d_7540, command_conditions::command_is_killer_object(ScriptArgs) -> bool),
    )
    .condition(0x005a_3fa0)
    .run()
    .assert_same();
    Diff::new(entry!(0x005d_7940, command_conditions::command_is_moving(ScriptArgs) -> bool))
        .condition(0x005a_40d0)
        .run()
        .assert_same();
    Diff::new(entry!(0x005d_7990, command_conditions::command_is_turning(ScriptArgs) -> bool))
        .condition(0x005a_4160)
        .run()
        .assert_same();
}

#[test]
fn command_from_005d79e0() {
    Diff::new(entry!(0x005d_79e0, command_conditions::command_get_anim_action(ScriptArgs) -> bool))
        .condition(0x005a_41c0)
        .run()
        .assert_same();
    Diff::new(entry!(0x005d_7b80, command_conditions::command_exists(ScriptArgs) -> bool))
        .condition(0x005a_4210)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x005d_7be0, command_conditions::command_get_group_member_count(ScriptArgs) -> bool),
    )
    .condition(0x005a_4240)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x005d_7c00, command_conditions::command_get_group_target_count(ScriptArgs) -> bool),
    )
    .condition(0x005a_42b0)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x005d_8300, command_conditions::command_is_actor_talking_through_activator(ScriptArgs) -> bool),
    )
    .condition(0x005a_43b0)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x005d_85a0, command_conditions::command_get_is_object_type(ScriptArgs) -> bool),
    )
    .condition(0x005a_4410)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x005d_8600, command_conditions::command_get_dialogue_emotion(ScriptArgs) -> bool),
    )
    .condition(0x005a_4480)
    .run()
    .assert_same();
    Diff::new(entry!(0x005d_8620, command_conditions::command_get_dialogue_emotion_value(ScriptArgs) -> bool)).condition(0x005a_4540).run().assert_same();
    Diff::new(entry!(0x005d_8640, command_conditions::command_is_water_object(ScriptArgs) -> bool))
        .condition(0x005a_45c0)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x005d_9270, command_conditions::command_get_faction_relation(ScriptArgs) -> bool),
    )
    .condition(0x005a_46d0)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x005d_92e0, command_conditions::command_is_last_idle_played(ScriptArgs) -> bool),
    )
    .condition(0x005a_4780)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x005d_93f0, command_conditions::command_get_player_teammate(ScriptArgs) -> bool),
    )
    .condition(0x005a_4820)
    .run()
    .assert_same();
    Diff::new(entry!(0x005d_9410, command_conditions::command_get_player_teammate_count(ScriptArgs) -> bool)).condition(0x005a_48a0).run().assert_same();
    Diff::new(
        entry!(0x005d_94c0, command_conditions::command_get_minor_crime_count(ScriptArgs) -> bool),
    )
    .condition(0x005a_4aa0)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x005d_94e0, command_conditions::command_get_major_crime_count(ScriptArgs) -> bool),
    )
    .condition(0x005a_4b60)
    .run()
    .assert_same();
    Diff::new(entry!(0x005d_9590, command_conditions::command_get_actor_crime_player_enemy(ScriptArgs) -> bool)).condition(0x005a_4930).run().assert_same();
    Diff::new(entry!(0x005d_95b0, command_conditions::command_get_actor_faction_player_enemy(ScriptArgs) -> bool)).condition(0x005a_49f0).run().assert_same();
    Diff::new(
        entry!(0x005d_97b0, command_conditions::command_is_player_grabbed_ref(ScriptArgs) -> bool),
    )
    .condition(0x005a_4c20)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x005d_9aa0, command_conditions::command_get_destruction_stage(ScriptArgs) -> bool),
    )
    .condition(0x005a_4c60)
    .run()
    .assert_same();
    Diff::new(entry!(0x005d_a060, command_conditions::command_get_is_used_item_equip_type(ScriptArgs) -> bool)).condition(0x005a_4ea0).run().assert_same();
    Diff::new(
        entry!(0x005d_a0c0, command_conditions::command_get_threat_ratio(ScriptArgs) -> bool),
    )
    .condition(0x005a_4cd0)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x005d_a120, command_conditions::command_get_is_alignment(ScriptArgs) -> bool),
    )
    .condition(0x005a_4dd0)
    .run()
    .assert_same();
    Diff::new(entry!(0x005d_a280, command_conditions::command_get_actor_aggro_radius_violated(ScriptArgs) -> bool)).condition(0x005a_4f30).run().assert_same();
    Diff::new(entry!(0x005d_aa40, command_conditions::command_get_concussed(ScriptArgs) -> bool))
        .condition(0x005a_5020)
        .run()
        .assert_same();
}

#[test]
fn command_from_005daaa0() {
    Diff::new(
        entry!(0x005d_aaa0, command_conditions::command_get_radiation_level(ScriptArgs) -> bool),
    )
    .condition(0x005a_50f0)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x005d_aac0, command_conditions::command_get_map_marker_visible(ScriptArgs) -> bool),
    )
    .condition(0x005a_51e0)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x005d_adf0, command_conditions::command_get_weapon_health_perc(ScriptArgs) -> bool),
    )
    .condition(0x005a_5270)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x005d_b3b0, command_conditions::command_is_greeting_player(ScriptArgs) -> bool),
    )
    .condition(0x005a_5330)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x005d_b3d0, command_conditions::command_get_ignore_crime(ScriptArgs) -> bool),
    )
    .condition(0x005a_59a0)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x005d_b4e0, command_conditions::command_is_combat_target(ScriptArgs) -> bool),
    )
    .condition(0x005a_53e0)
    .run()
    .assert_same();
    Diff::new(entry!(0x005d_b540, command_conditions::command_get_vats_right_area_free(ScriptArgs) -> bool)).condition(0x005a_5460).run().assert_same();
    Diff::new(entry!(0x005d_b5a0, command_conditions::command_get_vats_left_area_free(ScriptArgs) -> bool)).condition(0x005a_54f0).run().assert_same();
    Diff::new(entry!(0x005d_b600, command_conditions::command_get_vats_back_area_free(ScriptArgs) -> bool)).condition(0x005a_5580).run().assert_same();
    Diff::new(entry!(0x005d_b660, command_conditions::command_get_vats_front_area_free(ScriptArgs) -> bool)).condition(0x005a_5610).run().assert_same();
    Diff::new(entry!(0x005d_b6f0, command_conditions::command_get_vats_right_target_visible(ScriptArgs) -> bool)).condition(0x005a_5690).run().assert_same();
    Diff::new(entry!(0x005d_b750, command_conditions::command_get_vats_left_target_visible(ScriptArgs) -> bool)).condition(0x005a_5720).run().assert_same();
    Diff::new(entry!(0x005d_b7b0, command_conditions::command_get_vats_back_target_visible(ScriptArgs) -> bool)).condition(0x005a_57b0).run().assert_same();
    Diff::new(entry!(0x005d_b810, command_conditions::command_get_vats_front_target_visible(ScriptArgs) -> bool)).condition(0x005a_5840).run().assert_same();
    Diff::new(
        entry!(0x005d_c090, command_conditions::command_is_in_critical_stage(ScriptArgs) -> bool),
    )
    .condition(0x005a_2910)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x005d_c5a0, command_conditions::command_is_gore_disabled(ScriptArgs) -> bool),
    )
    .condition(0x005a_5a50)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x005d_c5c0, command_conditions::command_get_actors_in_high(ScriptArgs) -> bool),
    )
    .condition(0x005a_5ab0)
    .run()
    .assert_same();
    Diff::new(entry!(0x005d_e900, command_conditions::command_is_hardcore(ScriptArgs) -> bool))
        .condition(0x005a_5f90)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x005d_ea80, command_conditions::command_is_always_hardcore(ScriptArgs) -> bool),
    )
    .condition(0x005a_5ff0)
    .run()
    .assert_same();
}

#[test]
fn condition_echo_quiets_only_the_console_copy() {
    // At 005d4b40 the x87 load/store copies the result to the varargs stack.
    const SIGNALING: u64 = 0xfff0_0000_0000_1234;
    Diff::new(entry!(0x005d_4b40, command_conditions::command_get_time_dead(ScriptArgs) -> bool))
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            world(e);
            let result = e.mem.alloc(8);
            answer(e, 0, result);
            let tls = e.tls();
            e.mem.set_u8(tls + 0x268, 1);
            e.mem.set_f64(CONDITION_VALUE, f64::from_bits(SIGNALING));
            e.mem.set_u32(CONDITION_AL, c.word(0));
            e.register(0x005a_3a30, condition);
            e.register(CONSOLE_PRINT, |e, words| {
                assert_eq!(words, &[0x0103_c590, 0x1234, 0xfff8_0000]);
                assert_eq!(e.mem.f64(answered(e, 0)).to_bits(), SIGNALING);
                ret(0)
            });
            script_words(0x0040_0000, result)
        })
        .run()
        .assert_same();
}
