use super::FieldDiff;
use engine_core::typed::diff::Diff;
use engine_core::{entry, Ptr};
use engine_typed::ai::{fields, AI};

#[test]
fn values_from_00401290() {
    Diff::new(entry!(0x0040_1290, fields::detailedactorpathhandler_return_true(u32, u32) -> bool))
        .family(&AI)
        .with_values(2, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_2b00, fields::missileprojectile_return_constant_1(Ptr) -> u32))
        .family(&AI)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0046_0ff0, fields::middle_high_process_get_furniture_marker(Ptr) -> u32))
        .family(&AI)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0047_1840, fields::explosion_return_constant(Ptr) -> u32))
        .family(&AI)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0081_b6c0, fields::combatprocedureevade_return_constant(Ptr) -> u32))
        .family(&AI)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_d690, fields::return_constant_2(Ptr) -> u32))
        .family(&AI)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x008d_1610, fields::bs_player_distance_check_controller_get_rtti(Ptr) -> u32),
    )
    .family(&AI)
    .with_values(1, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x008d_8d60, fields::high_process_get_weapon_last_pos(Ptr) -> Ptr))
        .family(&AI)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x008d_93b0, fields::high_process_get_aggro_radius_actor_list(Ptr) -> Ptr))
        .family(&AI)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x008d_93d0, fields::high_process_get_avoid_actor_list(Ptr) -> Ptr))
        .family(&AI)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x008e_3e90, fields::highprocess_return_false_1() -> bool))
        .family(&AI)
        .with_values(0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0090_0000, fields::highprocess_return_false_2(Ptr, u32, u32, u32) -> bool))
        .family(&AI)
        .with_values(4, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0093_96c0, fields::playercharacter_return_false(Ptr, u32, u32, u32, u32, u32, u32, u32) -> bool)).family(&AI).with_values(8, false).run().assert_same();
    Diff::new(entry!(0x0096_04f0, fields::playercharacter_member_address_at_ac(Ptr) -> Ptr))
        .family(&AI)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_8f30, fields::return_1(Ptr) -> u32))
        .family(&AI)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0098_4230, fields::run_member_address_at_b0(Ptr) -> Ptr))
        .family(&AI)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0098_4250, fields::run_member_address_at_b8(Ptr) -> Ptr))
        .family(&AI)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0099_5db0, fields::combatplanner_member_address_at_205c(Ptr) -> u32))
        .family(&AI)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009b_a4d0, fields::missileprojectile_return_constant_2(Ptr) -> u32))
        .family(&AI)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009b_a510, fields::missileprojectile_return_constant_3(Ptr) -> u32))
        .family(&AI)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009d_2510, fields::combatprocedurebeincover_return_constant(Ptr) -> u32))
        .family(&AI)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009d_60e0, fields::get_type(Ptr) -> u32))
        .family(&AI)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009d_6b60, fields::combatproceduremove_get_type(Ptr) -> u32))
        .family(&AI)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009d_8c00, fields::combat_procedure_search_return_constant(Ptr) -> u32))
        .family(&AI)
        .with_values(1, false)
        .run()
        .assert_same();
}

#[test]
fn values_from_009da760() {
    Diff::new(entry!(0x009d_a760, fields::combatprocedureswitchweapon_return_constant(Ptr) -> u32))
        .family(&AI)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009d_aa50, fields::combat_procedure_use_combat_item_get_type(Ptr) -> u32))
        .family(&AI)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009d_fdf0, fields::actor_path_handler_no_path_update(Ptr, u32) -> u32))
        .family(&AI)
        .with_values(2, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_27f0, fields::guard_actor_package_data_get_package_type(Ptr) -> u32))
        .family(&AI)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_2a30, fields::return_constant_3(Ptr) -> u32))
        .family(&AI)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_3a30, fields::return_constant_4(Ptr) -> u32))
        .family(&AI)
        .with_values(1, false)
        .run()
        .assert_same();
}

#[test]
fn object_from_00407800() {
    Diff::new(entry!(
        0x0040_7800,
        fields::middle_high_process_set_saved_acquire_object(Ptr, Ptr)
    ))
    .family(&AI)
    .with_object(2, 0, 0x68, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0050_5e50,
        fields::middle_high_process_set_last_idle_played(Ptr, Ptr)
    ))
    .family(&AI)
    .with_object(2, 0, 0x10c, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0050_75f0,
        fields::low_process_set_death_time(Ptr, f32)
    ))
    .family(&AI)
    .with_object(2, 0, 0xa8, true)
    .run()
    .assert_same();
    Diff::new(entry!(0x0051_f510, fields::high_process_get_dialog_target(Ptr) -> Ptr))
        .family(&AI)
        .with_object(1, 0, 0x370, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0051_f530,
        fields::highprocess_write_u32_at_370(Ptr, Ptr)
    ))
    .family(&AI)
    .with_object(2, 0, 0x370, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0051_f550, fields::middle_high_process_get_head_node(Ptr) -> Ptr))
        .family(&AI)
        .with_object(1, 0, 0x218, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0052_1630, fields::middle_high_process_get_last_hit_data(Ptr) -> Ptr))
        .family(&AI)
        .with_object(1, 0, 0x240, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0052_1650,
        fields::highprocess_write_u32_at_228(Ptr, u32)
    ))
    .family(&AI)
    .with_object(2, 0, 0x228, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0052_1670,
        fields::highprocess_write_u32_at_22c(Ptr, u32)
    ))
    .family(&AI)
    .with_object(2, 0, 0x22c, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0052_1690,
        fields::highprocess_write_u32_at_230(Ptr, Ptr)
    ))
    .family(&AI)
    .with_object(2, 0, 0x230, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0052_16b0,
        fields::highprocess_write_u32_at_234(Ptr, u32)
    ))
    .family(&AI)
    .with_object(2, 0, 0x234, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0052_16d0,
        fields::highprocess_write_u32_at_238(Ptr, u32)
    ))
    .family(&AI)
    .with_object(2, 0, 0x238, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0052_16f0,
        fields::highprocess_write_u32_at_23c(Ptr, u32)
    ))
    .family(&AI)
    .with_object(2, 0, 0x23c, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0052_1710,
        fields::middle_high_process_set_head_anims(Ptr, Ptr)
    ))
    .family(&AI)
    .with_object(2, 0, 0x250, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0052_24a0, fields::middle_high_process_get_face_node(Ptr) -> Ptr))
        .family(&AI)
        .with_object(1, 0, 0x248, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005a_29b0, fields::middle_high_process_get_last_idle_played(Ptr) -> Ptr))
        .family(&AI)
        .with_object(1, 0, 0x10c, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x005c_8a30,
        fields::middle_high_process_set_bs_bound(Ptr, Ptr)
    ))
    .family(&AI)
    .with_object(2, 0, 0x224, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x005f_7590, fields::middle_high_process_get_current_ammo(Ptr) -> Ptr))
        .family(&AI)
        .with_object(1, 0, 0x118, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x005f_8bd0,
        fields::middle_high_process_set_commanding_actor(Ptr, Ptr)
    ))
    .family(&AI)
    .with_object(2, 0, 0x158, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x005f_9b50, fields::middle_high_process_get_commanding_actor(Ptr) -> Ptr))
        .family(&AI)
        .with_object(1, 0, 0x158, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0062_14b0, fields::high_process_get_current_process_idle(Ptr) -> Ptr))
        .family(&AI)
        .with_object(1, 0, 0x350, false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0064_5c40, fields::middle_high_process_get_script_refraction_power(Ptr) -> f32),
    )
    .family(&AI)
    .with_object(1, 0, 0x174, true)
    .run()
    .assert_same();
    Diff::new(entry!(0x0064_9b80, fields::middle_high_process_get_is_summoned_creature(Ptr) -> u8))
        .family(&AI)
        .with_object(1, 0, 0x18b, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0065_46c0,
        fields::middle_high_process_set_idle_done_once(Ptr, u8)
    ))
    .family(&AI)
    .with_object(2, 0, 0xe0, false)
    .run()
    .assert_same();
}

#[test]
fn object_from_00673400() {
    Diff::new(entry!(
        0x0067_3400,
        fields::low_process_set_second_generic_location(Ptr, Ptr)
    ))
    .family(&AI)
    .with_object(2, 0, 0x48, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x006e_cd40,
        fields::combatprocedureattackmelee_write_u32_at_4(Ptr, u32)
    ))
    .family(&AI)
    .with_object(2, 0, 4, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007a_c9d0,
        fields::middle_high_process_set_weapon_enchantment_visuals(Ptr, Ptr)
    ))
    .family(&AI)
    .with_object(2, 0, 0x16c, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0081_2870, fields::low_process_get_essential_down_timer(Ptr) -> f32))
        .family(&AI)
        .with_object(1, 0, 0xa4, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_d630, fields::write_u8_at_144(Ptr, u8)))
        .family(&AI)
        .with_object(2, 0, 0x144, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_d650, fields::read_u8_at_144(Ptr) -> u8))
        .family(&AI)
        .with_object(1, 0, 0x144, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_d7f0, fields::read_u32_at_1a8(Ptr) -> u32))
        .family(&AI)
        .with_object(1, 0, 0x1a8, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_d810, fields::write_u32_at_1a8(Ptr, u32)))
        .family(&AI)
        .with_object(2, 0, 0x1a8, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008c_8bb0,
        fields::aitaskmanager_write_u8_at_5f8(Ptr, u8)
    ))
    .family(&AI)
    .with_object(2, 0, 0x5f8, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008c_a3c0,
        fields::ai_task_message_pool_base_destructor(Ptr)
    ))
    .family(&AI)
    .with_object(1, 0, 0, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008c_a520,
        fields::message_queue_base_destructor(Ptr)
    ))
    .family(&AI)
    .with_object(1, 0, 0, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x008c_a7a0, fields::message_queue_base_constructor(Ptr) -> Ptr))
        .family(&AI)
        .with_object(1, 0, 0, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008d_4490,
        fields::creature_write_u8_at_1b4(Ptr, u8)
    ))
    .family(&AI)
    .with_object(2, 0, 0x1b4, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x008d_44b0, fields::creature_read_u8_at_1b4(Ptr) -> u8))
        .family(&AI)
        .with_object(1, 0, 0x1b4, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008d_81c0,
        fields::middle_high_process_set_should_check_magic_node(Ptr, u8)
    ))
    .family(&AI)
    .with_object(2, 0, 0x168, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x008d_8200, fields::middle_high_process_is_current_weapon_thrown(Ptr) -> u8))
        .family(&AI)
        .with_object(1, 0, 0x126, false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x008d_8220, fields::middle_high_process_is_current_weapon_grenade(Ptr) -> u8),
    )
    .family(&AI)
    .with_object(1, 0, 0x124, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x008d_8270, fields::middle_high_process_is_heavy_body_armor_worn(Ptr) -> u8))
        .family(&AI)
        .with_object(1, 0, 0x127, false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x008d_82b0, fields::middle_high_process_is_power_armor_helmet_worn(Ptr) -> u8),
    )
    .family(&AI)
    .with_object(1, 0, 0x129, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x008d_8330, fields::middle_high_process_get_aim_looking(Ptr) -> f32))
        .family(&AI)
        .with_object(1, 0, 0x1d0, true)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008d_8380,
        fields::middle_high_process_set_shots_to_fire(Ptr, u8)
    ))
    .family(&AI)
    .with_object(2, 0, 0x1d8, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x008d_83a0, fields::middle_high_process_get_shots_to_fire(Ptr) -> u8))
        .family(&AI)
        .with_object(1, 0, 0x1d8, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008d_8500,
        fields::middle_high_process_set_acquire_object(Ptr, Ptr)
    ))
    .family(&AI)
    .with_object(2, 0, 0x64, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008d_8560,
        fields::middle_high_process_set_knock_state(Ptr, u8)
    ))
    .family(&AI)
    .with_object(2, 0, 0x13c, false)
    .run()
    .assert_same();
}

#[test]
fn object_from_008d8580() {
    Diff::new(
        entry!(0x008d_8580, fields::middle_high_process_get_current_package_spell(Ptr) -> Ptr),
    )
    .family(&AI)
    .with_object(1, 0, 0x164, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008d_85a0,
        fields::middle_high_process_set_current_package_spell(Ptr, Ptr)
    ))
    .family(&AI)
    .with_object(2, 0, 0x164, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008d_85c0,
        fields::middle_high_process_set_last_bound_weapon(Ptr, Ptr)
    ))
    .family(&AI)
    .with_object(2, 0, 0x15c, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x008d_8600, fields::middle_high_process_get_should_refresh_magic_shaders_effects(Ptr) -> u8)).family(&AI).with_object(1, 0,0x17c, false).run().assert_same();
    Diff::new(entry!(
        0x008d_8620,
        fields::middle_high_process_set_alpha_mult(Ptr, f32)
    ))
    .family(&AI)
    .with_object(2, 0, 0x170, true)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008d_8640,
        fields::middle_high_process_set_script_refraction_power(Ptr, f32)
    ))
    .family(&AI)
    .with_object(2, 0, 0x174, true)
    .run()
    .assert_same();
    Diff::new(entry!(0x008d_8660, fields::middle_high_process_get_idle_done_once(Ptr) -> u8))
        .family(&AI)
        .with_object(1, 0, 0xe0, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008d_8680,
        fields::middle_high_process_clear_face_animation_data(Ptr)
    ))
    .family(&AI)
    .with_object(1, 0, 0x178, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008d_86a0,
        fields::middle_high_process_set_refresh_flare_flags(Ptr)
    ))
    .family(&AI)
    .with_object(1, 0, 0x180, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x008d_86c0, fields::middle_high_process_get_pickpocketed(Ptr) -> u8))
        .family(&AI)
        .with_object(1, 0, 0x188, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008d_86e0,
        fields::middle_high_process_set_pickpocketed(Ptr, u8)
    ))
    .family(&AI)
    .with_object(2, 0, 0x188, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008d_8700,
        fields::middle_high_process_set_force_next_update(Ptr, u8)
    ))
    .family(&AI)
    .with_object(2, 0, 0x18d, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008d_8720,
        fields::middle_high_process_set_is_summoned_creature(Ptr, u8)
    ))
    .family(&AI)
    .with_object(2, 0, 0x18b, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008d_8820,
        fields::middle_high_process_set_iron_sights(Ptr, u8)
    ))
    .family(&AI)
    .with_object(2, 0, 0x228, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x008d_8840, fields::middle_high_process_get_iron_sights(Ptr) -> u8))
        .family(&AI)
        .with_object(1, 0, 0x228, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x008d_8860, fields::middle_high_process_is_sustained_fire(Ptr) -> u8))
        .family(&AI)
        .with_object(1, 0, 0x1d9, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008d_8880,
        fields::middle_high_process_set_sustained_fire(Ptr, u8)
    ))
    .family(&AI)
    .with_object(2, 0, 0x1d9, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008d_88a0,
        fields::middle_high_process_set_begin_idles_played(Ptr, u8)
    ))
    .family(&AI)
    .with_object(2, 0, 0x19c, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x008d_88c0, fields::middle_high_process_get_begin_idles_played(Ptr) -> u8))
        .family(&AI)
        .with_object(1, 0, 0x19c, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008d_88e0,
        fields::middle_high_process_set_end_idles_played(Ptr, u8)
    ))
    .family(&AI)
    .with_object(2, 0, 0x19d, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x008d_8900, fields::middle_high_process_get_end_idles_played(Ptr) -> u8))
        .family(&AI)
        .with_object(1, 0, 0x19d, false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x008d_89c0, fields::middle_high_process_get_radiation_magic_delta(Ptr) -> f32),
    )
    .family(&AI)
    .with_object(1, 0, 0x238, true)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008d_89e0,
        fields::middle_high_process_set_radiation_water_delta(Ptr, f32)
    ))
    .family(&AI)
    .with_object(2, 0, 0x23c, true)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x008d_8a00, fields::middle_high_process_get_radiation_water_delta(Ptr) -> f32),
    )
    .family(&AI)
    .with_object(1, 0, 0x23c, true)
    .run()
    .assert_same();
}

#[test]
fn object_from_008d8a20() {
    Diff::new(entry!(
        0x008d_8a20,
        fields::middle_high_process_set_radiation_delta(Ptr, f32)
    ))
    .family(&AI)
    .with_object(2, 0, 0x234, true)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x008d_8a40, fields::middle_high_process_get_last_attack_hit_data(Ptr) -> Ptr),
    )
    .family(&AI)
    .with_object(1, 0, 0x254, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008d_8aa0,
        fields::middle_high_process_set_face_node(Ptr, Ptr)
    ))
    .family(&AI)
    .with_object(2, 0, 0x248, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x008d_8ac0, fields::middle_high_process_get_face_skinned_node(Ptr) -> Ptr))
        .family(&AI)
        .with_object(1, 0, 0x24c, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008d_8ae0,
        fields::middle_high_process_set_face_skinned_node(Ptr, Ptr)
    ))
    .family(&AI)
    .with_object(2, 0, 0x24c, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x008d_8b00, fields::middle_high_process_get_head_anims(Ptr) -> Ptr))
        .family(&AI)
        .with_object(1, 0, 0x250, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x008d_8b80, fields::middle_high_process_get_current_furniture(Ptr) -> Ptr))
        .family(&AI)
        .with_object(1, 0, 0x140, false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x008d_8be0, fields::middle_high_process_get_current_furniture_index(Ptr) -> u8),
    )
    .family(&AI)
    .with_object(1, 0, 0x144, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x008d_8c20, fields::middle_high_process_get_torso_node(Ptr) -> Ptr))
        .family(&AI)
        .with_object(1, 0, 0x21c, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x008d_8da0, fields::high_process_is_doing_say_to(Ptr) -> u8))
        .family(&AI)
        .with_object(1, 0, 0x459, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008d_8dc0,
        fields::high_process_set_doing_say_to(Ptr, u8)
    ))
    .family(&AI)
    .with_object(2, 0, 0x459, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x008d_8de0, fields::high_process_get_last_speaking_emotion(Ptr) -> u32))
        .family(&AI)
        .with_object(1, 0, 0x36c, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008d_8e00,
        fields::high_process_set_last_speaking_emotion(Ptr, u32)
    ))
    .family(&AI)
    .with_object(2, 0, 0x36c, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x008d_8e20, fields::high_process_get_last_greeted(Ptr) -> Ptr))
        .family(&AI)
        .with_object(1, 0, 0x30c, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008d_8e40,
        fields::high_process_set_last_greeted(Ptr, Ptr)
    ))
    .family(&AI)
    .with_object(2, 0, 0x30c, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x008d_8f10, fields::high_process_get_greeting_flag(Ptr) -> u8))
        .family(&AI)
        .with_object(1, 0, 0x32c, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008d_8f30,
        fields::high_process_set_greeting_flag(Ptr, u8)
    ))
    .family(&AI)
    .with_object(2, 0, 0x32c, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x008d_8f50, fields::high_process_get_sound_delay(Ptr) -> f32))
        .family(&AI)
        .with_object(1, 0, 0x310, true)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008d_8f70,
        fields::high_process_set_sound_delay(Ptr, f32)
    ))
    .family(&AI)
    .with_object(2, 0, 0x310, true)
    .run()
    .assert_same();
    Diff::new(entry!(0x008d_8f90, fields::high_process_get_greeting_timer(Ptr) -> f32))
        .family(&AI)
        .with_object(1, 0, 0x330, true)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008d_8fb0,
        fields::high_process_set_greeting_timer(Ptr, f32)
    ))
    .family(&AI)
    .with_object(2, 0, 0x330, true)
    .run()
    .assert_same();
    Diff::new(entry!(0x008d_8fd0, fields::high_process_get_detect_alert(Ptr) -> u8))
        .family(&AI)
        .with_object(1, 0, 0x349, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008d_8ff0,
        fields::high_process_set_detect_alert(Ptr, u8)
    ))
    .family(&AI)
    .with_object(2, 0, 0x349, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x008d_9010, fields::high_process_get_idle_timer(Ptr) -> f32))
        .family(&AI)
        .with_object(1, 0, 0x334, true)
        .run()
        .assert_same();
}

#[test]
fn object_from_008d9030() {
    Diff::new(entry!(
        0x008d_9030,
        fields::high_process_set_idle_timer(Ptr, f32)
    ))
    .family(&AI)
    .with_object(2, 0, 0x334, true)
    .run()
    .assert_same();
    Diff::new(entry!(0x008d_9050, fields::high_process_continuing_packagefor_pc(Ptr) -> u8))
        .family(&AI)
        .with_object(1, 0, 0x374, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008d_9070,
        fields::high_process_set_continuing_package(Ptr, u8)
    ))
    .family(&AI)
    .with_object(2, 0, 0x374, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x008d_9090, fields::high_process_get_aware_player_timer(Ptr) -> f32))
        .family(&AI)
        .with_object(1, 0, 0x34c, true)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008d_90e0,
        fields::high_process_set_breath_timer(Ptr, f32)
    ))
    .family(&AI)
    .with_object(2, 0, 0x33c, true)
    .run()
    .assert_same();
    Diff::new(entry!(0x008d_9100, fields::high_process_get_breath_timer(Ptr) -> f32))
        .family(&AI)
        .with_object(1, 0, 0x33c, true)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008d_9120,
        fields::high_process_set_package_end_timer_value(Ptr, f32)
    ))
    .family(&AI)
    .with_object(2, 0, 0x378, true)
    .run()
    .assert_same();
    Diff::new(entry!(0x008d_9140, fields::high_process_get_package_end_timer_value(Ptr) -> f32))
        .family(&AI)
        .with_object(1, 0, 0x378, true)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008d_9160,
        fields::high_process_set_animation_active_flag(Ptr, u8)
    ))
    .family(&AI)
    .with_object(2, 0, 0x375, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x008d_9180, fields::high_process_get_movement_stoped(Ptr) -> u8))
        .family(&AI)
        .with_object(1, 0, 0x3a0, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008d_91a0,
        fields::high_process_clear_movement_stoped(Ptr)
    ))
    .family(&AI)
    .with_object(1, 0, 0x3a0, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008d_91c0,
        fields::high_process_set_currently_reanimating(Ptr, u8)
    ))
    .family(&AI)
    .with_object(2, 0, 0x3b9, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x008d_9200, fields::high_process_get_waitingfor_lip_file(Ptr) -> u8))
        .family(&AI)
        .with_object(1, 0, 0x3d0, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008d_9220,
        fields::high_process_set_waitingfor_lip_file(Ptr, u8)
    ))
    .family(&AI)
    .with_object(2, 0, 0x3d0, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x008d_9240, fields::high_process_get_lip_anim(Ptr) -> Ptr))
        .family(&AI)
        .with_object(1, 0, 0x3cc, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008d_9260,
        fields::high_process_set_lip_anim(Ptr, u32)
    ))
    .family(&AI)
    .with_object(2, 0, 0x3cc, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008d_9280,
        fields::high_process_set_lip_file_failed(Ptr, u8)
    ))
    .family(&AI)
    .with_object(2, 0, 0x3d1, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x008d_92a0, fields::high_process_get_lip_file_failed(Ptr) -> u8))
        .family(&AI)
        .with_object(1, 0, 0x3d1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x008d_92c0, fields::high_process_get_lip_quequed(Ptr) -> u8))
        .family(&AI)
        .with_object(1, 0, 0x348, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008d_92e0,
        fields::high_process_set_lip_quequed(Ptr, u8)
    ))
    .family(&AI)
    .with_object(2, 0, 0x348, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x008d_9320, fields::high_process_get_social_talk_timer(Ptr) -> f32))
        .family(&AI)
        .with_object(1, 0, 0x2c8, true)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008d_9340,
        fields::high_process_set_social_talk_timer(Ptr, f32)
    ))
    .family(&AI)
    .with_object(2, 0, 0x2c8, true)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x008d_9390, fields::high_process_get_actors_detection_event(Ptr, u32) -> Ptr),
    )
    .family(&AI)
    .with_object(2, 0, 0x3dc, false)
    .run()
    .assert_same();
}

#[test]
fn object_from_008d93f0() {
    Diff::new(entry!(0x008d_93f0, fields::high_process_get_detection_timer(Ptr) -> f32))
        .family(&AI)
        .with_object(1, 0, 0x2f8, true)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008d_9410,
        fields::high_process_set_current_process_idle(Ptr, u32)
    ))
    .family(&AI)
    .with_object(2, 0, 0x350, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x008d_9430, fields::high_process_get_finishing_combat_package(Ptr) -> u8))
        .family(&AI)
        .with_object(1, 0, 0x3e0, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008d_9450,
        fields::high_process_set_finishing_combat_package(Ptr, u8)
    ))
    .family(&AI)
    .with_object(2, 0, 0x3e0, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008d_9490,
        fields::high_process_set_detection_timer(Ptr, f32)
    ))
    .family(&AI)
    .with_object(2, 0, 0x2f8, true)
    .run()
    .assert_same();
    Diff::new(entry!(0x008d_94b0, fields::high_process_get_actor_light_level(Ptr) -> f32))
        .family(&AI)
        .with_object(1, 0, 0x3c4, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x008d_9530, fields::high_process_get_talkingto_pc(Ptr) -> u8))
        .family(&AI)
        .with_object(1, 0, 0x364, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008d_9550,
        fields::high_process_set_talkingto_pc(Ptr, u8)
    ))
    .family(&AI)
    .with_object(2, 0, 0x364, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x008d_9590, fields::high_process_get_detection_modifier(Ptr) -> f32))
        .family(&AI)
        .with_object(1, 0, 0x3bc, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x008d_95b0, fields::high_process_get_detection_modifier_timer(Ptr) -> f32))
        .family(&AI)
        .with_object(1, 0, 0x3c0, true)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008d_9630,
        fields::high_process_set_need_talk_player(Ptr, u8)
    ))
    .family(&AI)
    .with_object(2, 0, 0x445, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x008d_9650, fields::high_process_get_need_talk_player(Ptr) -> u8))
        .family(&AI)
        .with_object(1, 0, 0x445, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x008d_9670, fields::high_process_get_subtitle_item(Ptr) -> Ptr))
        .family(&AI)
        .with_object(1, 0, 0x454, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008d_9690,
        fields::high_process_set_subtitle_item(Ptr, u32)
    ))
    .family(&AI)
    .with_object(2, 0, 0x454, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008d_9700,
        fields::high_process_set_planted_explosive(Ptr, u8)
    ))
    .family(&AI)
    .with_object(2, 0, 0x444, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x008d_9720, fields::high_process_get_planted_explosive(Ptr) -> u8))
        .family(&AI)
        .with_object(1, 0, 0x444, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x008d_9740, fields::high_process_get_head_track_change_timer(Ptr) -> f32))
        .family(&AI)
        .with_object(1, 0, 0x418, true)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008d_9760,
        fields::high_process_set_head_track_change_timer(Ptr, f32)
    ))
    .family(&AI)
    .with_object(2, 0, 0x418, true)
    .run()
    .assert_same();
    Diff::new(entry!(0x008d_ade0, fields::highprocess_test_bit_24_at_1c(Ptr) -> bool))
        .family(&AI)
        .with_object(1, 0, 0x1c, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008d_bd80,
        fields::highprocess_write_f32_at_d8(Ptr, f32)
    ))
    .family(&AI)
    .with_object(2, 0, 0xd8, true)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008d_d880,
        fields::player_character_write_u8_at_6cc(Ptr)
    ))
    .family(&AI)
    .with_object(1, 0, 0x6cc, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x008d_efe0, fields::highprocess_read_u8_at_6cc(Ptr) -> u8))
        .family(&AI)
        .with_object(1, 0, 0x6cc, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x008d_f020, fields::highprocess_read_u8_at_94(Ptr) -> u8))
        .family(&AI)
        .with_object(1, 0, 0x94, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x008d_f040, fields::highprocess_read_u8_at_80(Ptr) -> u8))
        .family(&AI)
        .with_object(1, 0, 0x80, false)
        .run()
        .assert_same();
}

#[test]
fn object_from_008df1c0() {
    Diff::new(entry!(
        0x008d_f1c0,
        fields::highprocess_write_u8_at_a1(Ptr, u8)
    ))
    .family(&AI)
    .with_object(2, 0, 0xa1, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008e_0ab0,
        fields::highprocess_write_u8_at_9f(Ptr, u8)
    ))
    .family(&AI)
    .with_object(2, 0, 0x9f, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x008e_30e0, fields::highprocess_test_bit_8_at_24(Ptr) -> bool))
        .family(&AI)
        .with_object(1, 0, 0x24, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x008e_3100, fields::highprocess_test_bit_9_at_24(Ptr) -> bool))
        .family(&AI)
        .with_object(1, 0, 0x24, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x008e_3120, fields::highprocess_test_bit_10_at_24(Ptr) -> bool))
        .family(&AI)
        .with_object(1, 0, 0x24, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008e_7c50,
        fields::pathing_request_write_u8_at_9c(Ptr, u8)
    ))
    .family(&AI)
    .with_object(2, 0, 0x9c, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x008e_95a0, fields::highprocess_read_u8_at_bd(Ptr) -> u8))
        .family(&AI)
        .with_object(1, 0, 0xbd, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x008e_95c0, fields::highprocess_read_u8_at_bf(Ptr) -> u8))
        .family(&AI)
        .with_object(1, 0, 0xbf, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x008e_95e0, fields::highprocess_read_u8_at_c0(Ptr) -> u8))
        .family(&AI)
        .with_object(1, 0, 0xc0, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008e_9600,
        fields::highprocess_write_u8_at_c2(Ptr, u8)
    ))
    .family(&AI)
    .with_object(2, 0, 0xc2, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x008e_9620, fields::highprocess_read_u8_at_c2(Ptr) -> u8))
        .family(&AI)
        .with_object(1, 0, 0xc2, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x008e_ea80, fields::highprocess_test_bit_0_at_24(Ptr) -> bool))
        .family(&AI)
        .with_object(1, 0, 0x24, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x008f_21d0, fields::highprocess_read_u16_at_12(Ptr) -> u16))
        .family(&AI)
        .with_object(1, 0, 0x12, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008f_6630,
        fields::highprocess_write_u8_at_c5(Ptr, u8)
    ))
    .family(&AI)
    .with_object(2, 0, 0xc5, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x008f_7710, fields::middle_high_process_get_alpha_mult(Ptr) -> f32))
        .family(&AI)
        .with_object(1, 0, 0x170, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x008f_9100, fields::tes_package_read_u8_at_e(Ptr) -> u8))
        .family(&AI)
        .with_object(1, 0, 0xe, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x008f_9120, fields::highprocess_read_u8_at_f(Ptr) -> u8))
        .family(&AI)
        .with_object(1, 0, 0xf, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x008f_9140, fields::highprocess_read_u16_at_14(Ptr) -> u16))
        .family(&AI)
        .with_object(1, 0, 0x14, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x008f_9160, fields::highprocess_read_u16_at_16(Ptr) -> u16))
        .family(&AI)
        .with_object(1, 0, 0x16, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0090_0e40,
        fields::high_process_set_has_healing_spells(Ptr, u32)
    ))
    .family(&AI)
    .with_object(2, 0, 0x3ac, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0090_0e60, fields::high_process_get_has_healing_spells(Ptr) -> u32))
        .family(&AI)
        .with_object(1, 0, 0x3ac, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0090_0e80,
        fields::high_process_set_has_healing_potions(Ptr, u32)
    ))
    .family(&AI)
    .with_object(2, 0, 0x3b0, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0090_0ea0, fields::high_process_get_has_healing_potions(Ptr) -> u32))
        .family(&AI)
        .with_object(1, 0, 0x3b0, false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0090_14a0, fields::high_process_can_set_combat_head_track_target(Ptr) -> bool),
    )
    .family(&AI)
    .with_object(1, 0, 0x414, false)
    .run()
    .assert_same();
}

#[test]
fn object_from_00901c50() {
    Diff::new(entry!(0x0090_1c50, fields::highprocess_test_bit_2_at_24(Ptr) -> bool))
        .family(&AI)
        .with_object(1, 0, 0x24, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0090_26a0, fields::highprocess_write_u32_at_c(Ptr)))
        .family(&AI)
        .with_object(1, 0, 0xc, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0090_5230, fields::highprocess_read_i32_at_1fc(Ptr) -> i32))
        .family(&AI)
        .with_object(1, 0, 0x1fc, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0090_5670, fields::highprocess_write_queue_base_vtable_1(Ptr) -> Ptr))
        .family(&AI)
        .with_object(1, 0, 0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0090_59f0, fields::highprocess_write_queue_base_vtable_2(Ptr) -> Ptr))
        .family(&AI)
        .with_object(1, 0, 0, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0090_6110,
        fields::lipsyncbackgroundmanager_write_lip_task_map_iterator_vtable(Ptr)
    ))
    .family(&AI)
    .with_object(1, 0, 0, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0091_5d20,
        fields::middle_high_process_set_want_weapon_drawn(Ptr, u8)
    ))
    .family(&AI)
    .with_object(2, 0, 0x134, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0092_0fb0,
        fields::middlehighprocess_write_u32_at_1ac(u32, u32)
    ))
    .family(&AI)
    .with_object(2, 0, 0x1ac, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0092_2b40, fields::middle_high_process_has_been_attacked(Ptr) -> u8))
        .family(&AI)
        .with_object(1, 0, 0x1da, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0092_2b60,
        fields::middle_high_process_set_been_attacked(Ptr, u8)
    ))
    .family(&AI)
    .with_object(2, 0, 0x1da, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0092_9220,
        fields::middlehighprocess_write_u32_at_6a4(u32, u32)
    ))
    .family(&AI)
    .with_object(2, 0, 0x6a4, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0092_9240,
        fields::middlehighprocess_write_f32_at_34(u32, f32)
    ))
    .family(&AI)
    .with_object(2, 0, 0x34, true)
    .run()
    .assert_same();
    Diff::new(entry!(0x0092_9d20, fields::middlehighprocess_test_bit_2_at_4(u32) -> bool))
        .family(&AI)
        .with_object(1, 0, 4, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0093_9860,
        fields::playercharacter_write_u32_at_604(Ptr, u32)
    ))
    .family(&AI)
    .with_object(2, 0, 0x604, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0093_c1e0, fields::playercharacter_test_bit_1_at_66d(Ptr) -> bool))
        .family(&AI)
        .with_object(1, 0, 0x66d, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0093_db40, fields::playercharacter_test_bit_0_at_66d(Ptr) -> bool))
        .family(&AI)
        .with_object(1, 0, 0x66d, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0093_e4f0, fields::playercharacter_read_u32_at_634(Ptr) -> u32))
        .family(&AI)
        .with_object(1, 0, 0x634, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0094_42c0, fields::playercharacter_test_bit_12_at_12c(Ptr) -> bool))
        .family(&AI)
        .with_object(1, 0, 0x12c, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0094_db80,
        fields::playercharacter_write_u8_at_1a(Ptr, u8)
    ))
    .family(&AI)
    .with_object(2, 0, 0x1a, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0095_3f60, fields::playercharacter_read_u8_at_6d8(Ptr) -> bool))
        .family(&AI)
        .with_object(1, 0, 0x6d8, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0095_3fb0, fields::playercharacter_read_u8_at_6e8(Ptr) -> u8))
        .family(&AI)
        .with_object(1, 0, 0x6e8, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0095_3fd0,
        fields::playercharacter_write_u8_at_6e8(Ptr, u8)
    ))
    .family(&AI)
    .with_object(2, 0, 0x6e8, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0095_90d0,
        fields::playercharacter_write_u8_at_e39(Ptr, u8)
    ))
    .family(&AI)
    .with_object(2, 0, 0xe39, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0096_1260, fields::playercharacter_read_u32_at_608(Ptr) -> u32))
        .family(&AI)
        .with_object(1, 0, 0x608, false)
        .run()
        .assert_same();
}

#[test]
fn object_from_00961f30() {
    Diff::new(entry!(
        0x0096_1f30,
        fields::playercharacter_write_u8_at_54(Ptr, u8)
    ))
    .family(&AI)
    .with_object(2, 0, 0x54, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0096_1f50,
        fields::playercharacter_write_u8_at_7(Ptr, u8)
    ))
    .family(&AI)
    .with_object(2, 0, 7, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0096_1f70,
        fields::playercharacter_write_u8_at_6(Ptr, u8)
    ))
    .family(&AI)
    .with_object(2, 0, 6, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0097_9260, fields::read_f32_at_d4(Ptr) -> f32))
        .family(&AI)
        .with_object(1, 0, 0xd4, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_ae90, fields::combatactions_read_u32_at_bc(Ptr) -> u32))
        .family(&AI)
        .with_object(1, 0, 0xbc, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_b050, fields::combatactions_read_u32_at_e4(Ptr) -> u32))
        .family(&AI)
        .with_object(1, 0, 0xe4, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_b960, fields::combatactions_read_u8_at_76(Ptr) -> u8))
        .family(&AI)
        .with_object(1, 0, 0x76, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0097_cd10,
        fields::combatactions_write_u8_at_72(Ptr, u8)
    ))
    .family(&AI)
    .with_object(2, 0, 0x72, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0097_f2f0, fields::read_u8_at_70(Ptr) -> u8))
        .family(&AI)
        .with_object(1, 0, 0x70, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0097_f450,
        fields::combatcontroller_write_u8_at_77(Ptr, u8)
    ))
    .family(&AI)
    .with_object(2, 0, 0x77, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0097_fb20, fields::combatcontroller_read_u8_at_71(Ptr) -> u8))
        .family(&AI)
        .with_object(1, 0, 0x71, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_fb60, fields::combatcontroller_read_u32_at_e8(Ptr) -> u32))
        .family(&AI)
        .with_object(1, 0, 0xe8, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0098_0070, fields::combatcontroller_read_u32_at_f4(Ptr) -> u32))
        .family(&AI)
        .with_object(1, 0, 0xf4, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0098_1300, fields::combatcontroller_test_bit_25_at_1c(Ptr) -> bool))
        .family(&AI)
        .with_object(1, 0, 0x1c, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0098_1320, fields::combatcontroller_test_bit_2_at_24(Ptr) -> bool))
        .family(&AI)
        .with_object(1, 0, 0x24, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0098_2bc0, fields::read_u8_at_15(Ptr) -> u8))
        .family(&AI)
        .with_object(1, 0, 0x15, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0098_3400,
        fields::combatcovermap_write_u8_at_16(Ptr, u8)
    ))
    .family(&AI)
    .with_object(2, 0, 0x16, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0098_4270, fields::combatdialoguemanager_read_u8_at_608(Ptr) -> u8))
        .family(&AI)
        .with_object(1, 0, 0x608, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0098_4f60, fields::write_u32_at_18(u32, u32)))
        .family(&AI)
        .with_object(2, 0, 0x18, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0098_adb0,
        fields::combatgroup_write_f32_at_48(Ptr, f32)
    ))
    .family(&AI)
    .with_object(2, 0, 0x48, true)
    .run()
    .assert_same();
    Diff::new(entry!(0x0099_4ef0, fields::write_u32_at_a4(Ptr, u32)))
        .family(&AI)
        .with_object(2, 0, 0xa4, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0099_5760, fields::combatplanner_install_vtable(Ptr) -> Ptr))
        .family(&AI)
        .with_object(1, 0, 0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0099_62d0, fields::combatplanner_read_u32_at_2050(Ptr) -> u32))
        .family(&AI)
        .with_object(1, 0, 0x2050, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0099_89f0, fields::combatstate_read_u8_at_c7(u32) -> u8))
        .family(&AI)
        .with_object(1, 0, 0xc7, false)
        .run()
        .assert_same();
}

#[test]
fn object_from_00998a10() {
    Diff::new(entry!(0x0099_8a10, fields::combatstate_read_u8_at_c5(u32) -> u8))
        .family(&AI)
        .with_object(1, 0, 0xc5, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0099_8a30, fields::combatstate_read_u8_at_d4(u32) -> u8))
        .family(&AI)
        .with_object(1, 0, 0xd4, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0099_c1f0, fields::combatstate_read_u8_at_4c(u32) -> u8))
        .family(&AI)
        .with_object(1, 0, 0x4c, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0099_e040, fields::combatstate_read_f32_at_bc(Ptr) -> f32))
        .family(&AI)
        .with_object(1, 0, 0xbc, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x009a_1260, fields::combatstate_read_f32_at_c8(Ptr) -> f32))
        .family(&AI)
        .with_object(1, 0, 0xc8, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x009a_ad40, fields::combatworldstate_read_u8_at_73(Ptr) -> bool))
        .family(&AI)
        .with_object(1, 0, 0x73, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009a_cce0, fields::explosion_read_u32_at_c8(Ptr) -> Ptr))
        .family(&AI)
        .with_object(1, 0, 0xc8, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009b_0900, fields::explosion_read_u32_at_e0(Ptr) -> Ptr))
        .family(&AI)
        .with_object(1, 0, 0xe0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009b_0bd0, fields::explosion_read_f32_at_74(Ptr) -> f32))
        .family(&AI)
        .with_object(1, 0, 0x74, true)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x009b_6600, fields::middle_high_process_get_weapon_enchantment_visuals(Ptr) -> Ptr),
    )
    .family(&AI)
    .with_object(1, 0, 0x16c, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x009b_73b0, fields::hitdata_read_u8_at_1c8(Ptr) -> u8))
        .family(&AI)
        .with_object(1, 0, 0x1c8, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009b_88a0, fields::low_process_get_death_time(Ptr) -> f32))
        .family(&AI)
        .with_object(1, 0, 0xa8, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x009b_88c0, fields::low_process_get_tracked_damage(Ptr) -> f32))
        .family(&AI)
        .with_object(1, 0, 0xac, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x009c_8600, fields::vats_test_bit_3_at_44(Ptr) -> bool))
        .family(&AI)
        .with_object(1, 0, 0x44, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009c_8620, fields::vats_test_bit_4_at_44(Ptr) -> bool))
        .family(&AI)
        .with_object(1, 0, 0x44, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009c_9900, fields::vats_write_u8_at_76(Ptr, u8)))
        .family(&AI)
        .with_object(2, 0, 0x76, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x009c_a6c0,
        fields::combat_procedure_write_procedure_vtable(Ptr)
    ))
    .family(&AI)
    .with_object(1, 0, 0, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009c_aae0,
        fields::combatprocedureactivateobject_write_u32_at_8(Ptr)
    ))
    .family(&AI)
    .with_object(1, 0, 8, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009c_b440,
        fields::combatprocedureattackgrenade_write_u8_at_73(Ptr, u8)
    ))
    .family(&AI)
    .with_object(2, 0, 0x73, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x009c_dac0, fields::combatprocedureattackmelee_read_f32_at_60(Ptr) -> f32))
        .family(&AI)
        .with_object(1, 0, 0x60, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x009c_dae0, fields::combatprocedureattackmelee_read_f32_at_64(Ptr) -> f32))
        .family(&AI)
        .with_object(1, 0, 0x64, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x009c_efb0, fields::combatprocedureattackmelee_read_u8_at_f9(u32) -> bool))
        .family(&AI)
        .with_object(1, 0, 0xf9, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x009d_09f0,
        fields::combatprocedureattackranged_write_u8_at_c6(u32, u8)
    ))
    .family(&AI)
    .with_object(2, 0, 0xc6, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009d_0a10,
        fields::combatprocedureattackranged_write_u8_at_142(u32, u8)
    ))
    .family(&AI)
    .with_object(2, 0, 0x142, false)
    .run()
    .assert_same();
}

#[test]
fn object_from_009d4f30() {
    Diff::new(entry!(
        0x009d_4f30,
        fields::combatprocedureengagetarget_write_u8_at_188(u32)
    ))
    .family(&AI)
    .with_object(1, 0, 0x188, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x009d_7c60, fields::read_u8_at_e1(Ptr) -> u8))
        .family(&AI)
        .with_object(1, 0, 0xe1, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x009d_8d00,
        fields::combatproceduresearch_write_u32_at_ec(Ptr, u32)
    ))
    .family(&AI)
    .with_object(2, 0, 0xec, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x009d_8d20, fields::combatproceduresearch_read_u32_at_ec(Ptr) -> u32))
        .family(&AI)
        .with_object(1, 0, 0xec, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x009e_16c0,
        fields::detailedactorpathhandler_write_u8_at_a0(Ptr)
    ))
    .family(&AI)
    .with_object(1, 0, 0xa0, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x009e_20a0, fields::detailedactorpathhandler_read_u8_at_9f(Ptr) -> u8))
        .family(&AI)
        .with_object(1, 0, 0x9f, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009e_32d0, fields::detailedactorpathhandler_read_u32_at_38(Ptr) -> u32))
        .family(&AI)
        .with_object(1, 0, 0x38, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009e_8670, fields::detailedactorpathhandler_read_u8_at_9c(Ptr) -> u8))
        .family(&AI)
        .with_object(1, 0, 0x9c, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009e_e020, fields::middle_high_process_get_bs_bound(Ptr) -> Ptr))
        .family(&AI)
        .with_object(1, 0, 0x224, false)
        .run()
        .assert_same();
}

#[test]
fn global_from_008d4ca0() {
    Diff::new(entry!(0x008d_4ca0, fields::creature_read_global_u32_1() -> u32))
        .family(&AI)
        .with_global(0, 0x011c_6250, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x008d_4cb0, fields::creature_read_global_u32_2() -> u32))
        .family(&AI)
        .with_global(0, 0x011c_6258, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x008f_21c0, fields::highprocess_read_global_u8() -> u8))
        .family(&AI)
        .with_global(0, 0x011d_c034, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0092_0b60, fields::middlehighprocess_read_knock_node_name_first() -> u32))
        .family(&AI)
        .with_global(0, 0x011c_61b0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0092_0b70, fields::middlehighprocess_read_knock_node_name_second() -> u32))
        .family(&AI)
        .with_global(0, 0x011c_61b8, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0093_ccd0, fields::playercharacter_read_global_u32_1() -> u32))
        .family(&AI)
        .with_global(0, 0x011c_358c, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0094_43f0, fields::playercharacter_read_global_f32() -> f32))
        .family(&AI)
        .with_global(0, 0x011a_c3a4, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x0094_dba0, fields::playercharacter_read_skip_water_height_flag() -> u8))
        .family(&AI)
        .with_global(0, 0x011c_7a5a, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0094_eac0, fields::playercharacter_read_node_name_eac0() -> u32))
        .family(&AI)
        .with_global(0, 0x011c_61a8, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0094_ead0, fields::playercharacter_read_node_name_ead0() -> u32))
        .family(&AI)
        .with_global(0, 0x011c_6264, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0094_eae0, fields::playercharacter_read_node_name_eae0() -> u32))
        .family(&AI)
        .with_global(0, 0x011c_626c, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0094_eb30, fields::playercharacter_read_node_name_eb30() -> u32))
        .family(&AI)
        .with_global(0, 0x011c_6270, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0095_0090, fields::playercharacter_read_vanity_active(Ptr) -> u8))
        .family(&AI)
        .with_global(1, 0x011e_07b8, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0095_1900, fields::playercharacter_read_inventory_clone_flag() -> u8))
        .family(&AI)
        .with_global(0, 0x011f_a00c, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0095_1910,
        fields::playercharacter_write_inventory_clone_flag(u8)
    ))
    .family(&AI)
    .with_global(1, 0x011f_a00c, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0095_1920, fields::playercharacter_read_node_name_1() -> u32))
        .family(&AI)
        .with_global(0, 0x011c_623c, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0095_1930, fields::playercharacter_read_node_name_2() -> u32))
        .family(&AI)
        .with_global(0, 0x011c_6274, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0095_26a0,
        fields::player_character_set_god_mode(u8)
    ))
    .family(&AI)
    .with_global(1, 0x011e_07ba, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0095_26e0,
        fields::player_character_set_demigod_mode(u8)
    ))
    .family(&AI)
    .with_global(1, 0x011e_07bb, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0096_0510, fields::playercharacter_read_global_u32_2() -> u32))
        .family(&AI)
        .with_global(0, 0x011c_c5ec, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009c_7190, fields::vats_write_mode_two_flag(u8)))
        .family(&AI)
        .with_global(1, 0x011f_9424, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x009c_86a0,
        fields::vats_write_playing_back_flag(u8)
    ))
    .family(&AI)
    .with_global(1, 0x0126_77cc, false)
    .run()
    .assert_same();
}
