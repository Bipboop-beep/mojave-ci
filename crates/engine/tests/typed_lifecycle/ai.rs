use super::*;
use engine_typed::ai::{lifecycle, AI};

#[test]
fn callbacks_from_0044b730() {
    Diff::new(entry!(
        0x0044_b730,
        lifecycle::lock_free_map_decrement_count(Ptr)
    ))
    .family(&AI)
    .with_method(&[Object(0x1c)], &[], &[0x0040_19a0], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0044_bb90, lifecycle::lipsyncbackgroundmanager_test_in_order(Ptr, u32, u32) -> bool)).family(&AI).with_method(&[Word, Word, Word], &[], &[0x0044_9f80, 0x0044_c8e0], false).run().assert_same();
    Diff::new(entry!(
        0x0044_bbc0,
        lifecycle::lock_free_map_increment_count(Ptr)
    ))
    .family(&AI)
    .with_method(&[Object(0x1c)], &[], &[0x0040_b460], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x006c_f4a0,
        lifecycle::bs_scrap_array_combat_plan_node_deallocate(Ptr, u32)
    ))
    .family(&AI)
    .with_method(&[Object(0x14), Word], &[], &[0x00aa_5610], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x006f_25b0,
        lifecycle::bs_simple_array_destruct(Ptr)
    ))
    .family(&AI)
    .with_method(&[Object(4)], &[], &[0x0084_54f0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x006f_26d0,
        lifecycle::bs_simple_array_destruct_2(Ptr)
    ))
    .family(&AI)
    .with_method(&[Object(4)], &[], &[0x0084_54f0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x006f_27f0,
        lifecycle::bs_simple_array_destruct_3(Ptr)
    ))
    .family(&AI)
    .with_method(&[Object(4)], &[], &[0x0084_54f0], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x008c_1cb0, lifecycle::destruct(Ptr) -> u32))
        .family(&AI)
        .with_method(&[Object(4)], &[], &[0x0084_54f0], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008c_70c0,
        lifecycle::ailineartaskthread_invoke_store_word(Ptr, u32, u32)
    ))
    .family(&AI)
    .with_method(
        &[Object(0xc), Word, Word],
        &[],
        &[0x0053_7e90, 0x005e_0b50],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008c_83a0,
        lifecycle::bs_xenon_tasklet_data_destruct(Ptr)
    ))
    .with_method(&[Object(0x20)], &[], &[0x008c_a480, 0x00b0_0ec0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008c_8450,
        lifecycle::detection_task_data_handle_count_message(Ptr, u32)
    ))
    .family(&AI)
    .with_method(&[Object(0x40), Word], &[], &[0x0045_38a0], true)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008c_88b0,
        lifecycle::animation_task_data_handle_count_message(Ptr, u32)
    ))
    .family(&AI)
    .with_method(&[Word, Word], &[], &[0x0045_38a0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008c_88e0,
        lifecycle::animation_task_data_handle_end_message(Ptr, u32)
    ))
    .family(&AI)
    .with_method(&[Word, Word], &[], &[0x0045_38c0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008c_8a20,
        lifecycle::actor_update_task_data_handle_count_message(Ptr, u32)
    ))
    .family(&AI)
    .with_method(&[Object(0x3c), Word], &[], &[0x0045_38a0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008c_8ff0,
        lifecycle::package_update_task_data_handle_end_message(Ptr, u32)
    ))
    .with_method(
        &[Word, Word],
        &[],
        &[0x0084_d030, 0x0097_7130, 0x0045_38c0],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008c_90a0,
        lifecycle::actors_script_task_data_handle_count_message(Ptr, u32)
    ))
    .family(&AI)
    .with_method(&[Object(0x40), Word], &[], &[0x0045_38a0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008c_90e0,
        lifecycle::actors_script_task_data_handle_end_message(Ptr, u32)
    ))
    .family(&AI)
    .with_method(&[Word, Word], &[], &[0x0045_38c0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008c_91f0,
        lifecycle::movement_task_data_handle_count_message(Ptr, u32)
    ))
    .family(&AI)
    .with_method(&[Object(0x3c), Word], &[], &[0x0045_38a0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008c_9300,
        lifecycle::movement_task_data_handle_end_message(Ptr, u32)
    ))
    .family(&AI)
    .with_method(&[Word, Word], &[], &[0x0045_38c0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008c_9ef0,
        lifecycle::thread_context_destructor(Ptr)
    ))
    .family(&AI)
    .with_method(
        &[Object(0x54)],
        &[],
        &[0x0052_d240, 0x0055_a2d0, 0x00aa_63c0],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn callbacks_from_008ca350() {
    Diff::new(entry!(
        0x008c_a350,
        lifecycle::ai_task_message_pool_destructor(Ptr)
    ))
    .with_method(&[Object(0x10)], &[], &[0x00ec_5fce, 0x008c_a3c0], false)
    .goes_by_address(&[0x00a6_cfe0, 0x00a6_d290])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008c_a500,
        lifecycle::message_queue_destructor(Ptr)
    ))
    .with_method(&[Object(4)], &[], &[0x008c_a520], false)
    .goes_by_address(&[0x00a6_cfe0, 0x00a6_d290])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008d_1650,
        lifecycle::bsplayerdistancecheckcontroller_destruct(Ptr)
    ))
    .family(&AI)
    .with_method(&[Object(4)], &[], &[0x00a6_d290], false)
    .goes_by_address(&[0x00a6_cfe0, 0x00a6_d290])
    .run()
    .assert_same();
    Diff::new(entry!(0x008d_1720, lifecycle::bs_player_distance_check_controller_target_is_required_type(Ptr) -> bool)).family(&AI).with_method(&[Object(0x30)], &[], &[0x0043_b300], false).goes_by_address(&[0x00a6_cfe0, 0x00a6_d290]).run().assert_same();
    Diff::new(entry!(
        0x008d_17d0,
        lifecycle::bsplayerdistancecheckcontroller_invoke_get_callback(Ptr, Ptr, u32)
    ))
    .with_method(
        &[Word, Word, Word],
        &[],
        &[
            0x009e_32d0,
            0x0040_e500,
            0x0050_8120,
            0x0092_9240,
            0x00a6_cfe0,
        ],
        true,
    )
    .goes_by_address(&[0x00a6_cfe0, 0x00a6_d290])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008d_48a0,
        lifecycle::creature_invoke_in_order(Ptr, u32, u32)
    ))
    .with_method(&[Word, Word, Word], &[], &[0x008d_4a80, 0x0088_06d0], false)
    .goes_by_address(&[0x00a6_cfe0, 0x00a6_d290])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008d_4900,
        lifecycle::creature_invoke_in_order_2(Ptr, u32, u32, u32)
    ))
    .with_method(
        &[Word, Word, Word, Word],
        &[],
        &[0x008d_4a80, 0x0088_0950],
        false,
    )
    .goes_by_address(&[0x00a6_cfe0, 0x00a6_d290])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008d_4960,
        lifecycle::creature_invoke_in_order_3(Ptr, u32, u32, u32)
    ))
    .with_method(
        &[Word, Word, Word, Word],
        &[],
        &[0x008d_4a80, 0x0088_0c70],
        false,
    )
    .goes_by_address(&[0x00a6_cfe0, 0x00a6_d290])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008d_49c0,
        lifecycle::creature_invoke_in_order_4(Ptr, u32, u32, u32)
    ))
    .with_method(
        &[Word, Word, Word, Word],
        &[],
        &[0x008d_4a80, 0x0088_0fb0],
        false,
    )
    .goes_by_address(&[0x00a6_cfe0, 0x00a6_d290])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008d_4a20,
        lifecycle::creature_invoke_in_order_5(Ptr, u32, u32)
    ))
    .with_method(&[Word, Word, Word], &[], &[0x008d_4a80, 0x0088_1330], false)
    .goes_by_address(&[0x00a6_cfe0, 0x00a6_d290])
    .run()
    .assert_same();
    Diff::new(entry!(0x008d_55b0, lifecycle::clear(u32)))
        .family(&AI)
        .with_method(&[Object(0xc)], &[], &[0x0064_8b50], false)
        .goes_by_address(&[0x00a6_cfe0, 0x00a6_d290])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008d_56c0,
        lifecycle::invoke_buffer_write(u32, u32)
    ))
    .family(&AI)
    .with_method(&[Object(8), Word], &[], &[0x0086_5e50], false)
    .goes_by_address(&[0x00a6_cfe0, 0x00a6_d290])
    .run()
    .assert_same();
    Diff::new(entry!(0x008d_56f0, lifecycle::invoke_buffer_read(u32, u32)))
        .family(&AI)
        .with_method(&[Object(8), Word], &[], &[0x0086_4980], false)
        .goes_by_address(&[0x00a6_cfe0, 0x00a6_d290])
        .run()
        .assert_same();
    Diff::new(entry!(0x008d_5720, lifecycle::clear_2(u32, u32)))
        .family(&AI)
        .with_method(&[Object(8), Word], &[], &[0x0064_8b50], false)
        .goes_by_address(&[0x00a6_cfe0, 0x00a6_d290])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008d_7270,
        lifecycle::detection_event_save_game(Ptr, Ptr)
    ))
    .with_method(
        &[Object(0x1c), Word],
        &[],
        &[0x0086_5e50, 0x009a_5f90, 0x0086_5df0],
        false,
    )
    .goes_by_address(&[0x00a6_cfe0, 0x00a6_d290])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008d_72e0,
        lifecycle::highprocess_invoke_load_bytes(Ptr, Ptr)
    ))
    .with_method(
        &[Object(0x1c), Word],
        &[],
        &[0x0086_4980, 0x009a_5ff0, 0x0086_48e0],
        false,
    )
    .goes_by_address(&[0x00a6_cfe0, 0x00a6_d290])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008d_73b0,
        lifecycle::highprocess_invoke_base_save(Ptr, Ptr)
    ))
    .family(&AI)
    .with_method(
        &[Object(0x34), Word],
        &[],
        &[0x006d_c890, 0x0086_5e50, 0x0086_5df0],
        false,
    )
    .goes_by_address(&[0x00a6_cfe0, 0x00a6_d290])
    .run()
    .assert_same();
    Diff::new(entry!(0x008d_d860, lifecycle::query_plus_44(Ptr) -> u32))
        .family(&AI)
        .with_method(&[Word], &[], &[0x005d_43c0, 0x0042_eef0], false)
        .goes_by_address(&[0x00a6_cfe0, 0x00a6_d290])
        .run()
        .assert_same();
    Diff::new(entry!(0x008d_f9b0, lifecycle::ni_ref_object_destruct(Ptr)))
        .with_method(&[Object(0x18)], &[], &[0x0049_6910, 0x0090_55c0], false)
        .goes_by_address(&[0x00a6_cfe0, 0x00a6_d290])
        .run()
        .assert_same();
    Diff::new(entry!(0x008f_3fe0, lifecycle::highprocess_test(Ptr, u32, u32) -> bool))
        .with_method(&[Word, Word, Word], &[], &[0x0090_8f70], false)
        .goes_by_address(&[0x00a6_cfe0, 0x00a6_d290])
        .run()
        .assert_same();
}

#[test]
fn callbacks_from_008f4000() {
    Diff::new(entry!(0x008f_4000, lifecycle::highprocess_test_2(Ptr, u32, u32) -> bool))
        .with_method(&[Word, Word, Word], &[], &[0x0091_21e0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0090_5910, lifecycle::highprocess_destruct_3(Ptr)))
        .family(&AI)
        .with_method(&[Object(4)], &[], &[0x0084_54f0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0090_5e30, lifecycle::lipsyncbackgroundmanager_construct(Ptr) -> Ptr))
        .family(&AI)
        .with_method(&[Word], &[], &[0x0090_6160], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0091_4ae0,
        lifecycle::middlehighprocess_deferred_hide_limb(Ptr)
    ))
    .family(&AI)
    .with_method(&[Object(0x10)], &[], &[0x0045_cec0], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0093_6fd0, lifecycle::copy_construct(u32, u32) -> u32))
        .family(&AI)
        .with_method(
            &[Object(1), Object(1)],
            &[],
            &[0x006b_9130, 0x004f_5d90],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0093_7030, lifecycle::destruct_2(Ptr)))
        .with_method(&[Word], &[], &[0x0093_70b0, 0x0046_ffb0], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0093_e510,
        lifecycle::playercharacter_invoke_field_1c(Ptr)
    ))
    .family(&AI)
    .with_method(&[Object(0x20)], &[], &[0x0052_72b0], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0095_0610, lifecycle::playercharacter_update_f_fov(Ptr, f32) -> f32))
        .family(&AI)
        .with_method(
            &[Object(0x660), Float],
            &[],
            &[0x0045_c670, 0x00c5_2020, 0x00b5_4000],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0095_3f80,
        lifecycle::player_character_set_is_a_murderer(Ptr)
    ))
    .with_method(&[Object(0x6dc)], &[], &[0x008b_ff70], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0095_d090,
        lifecycle::player_character_cast_eat_drink_items(Ptr)
    ))
    .family(&AI)
    .with_method(&[Object(0x23c)], &[], &[0x0047_0470], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0096_a750, lifecycle::destruct_3(Ptr)))
        .family(&AI)
        .with_method(&[Object(8)], &[], &[0x004e_de70], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0096_ad00, lifecycle::destruct_4(Ptr)))
        .family(&AI)
        .with_method(&[Object(8)], &[], &[0x004e_de70], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0097_8f70,
        lifecycle::beam_projectile_destruct(Ptr)
    ))
    .with_method(&[Object(0x154)], &[], &[0x0045_cec0, 0x009b_c470], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0097_9f70,
        lifecycle::combataction_invoke_store_word(Ptr, u32)
    ))
    .family(&AI)
    .with_method(&[Object(8), Word], &[], &[0x0053_7e90], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0097_d370,
        lifecycle::combat_action_hide_get_debug_text(Ptr, u32, u32, u32)
    ))
    .with_method(
        &[Word, Word, Word, Word],
        &[],
        &[0x0097_9e20, 0x0040_6d00],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0097_e3e0, lifecycle::combat_planner_destruct(Ptr)))
        .with_method(
            &[Object(0x20cc)],
            &[],
            &[0x0099_5830, 0x0099_5910, 0x00aa_5460, 0x0098_2530],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_f2d0, lifecycle::query_field_9c(Ptr) -> u8))
        .with_method(&[Object(0xa0)], &[], &[0x0097_f2f0], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0097_f7a0,
        lifecycle::combatcontroller_invoke_p_combat_state(Ptr, u32, u8)
    ))
    .with_method(&[Object(0xa0), Word, Word], &[], &[0x0099_a650], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0097_f7d0,
        lifecycle::combatcontroller_invoke_p_combat_state_2(Ptr, u32)
    ))
    .with_method(&[Object(0xa0), Word], &[], &[0x0099_a680], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0097_fd60,
        lifecycle::combatcontroller_invoke_p_combat_state_3(Ptr, u32)
    ))
    .family(&AI)
    .with_method(&[Object(0xa0), Word], &[], &[0x004f_ebd0], false)
    .run()
    .assert_same();
}

#[test]
fn callbacks_from_00980770() {
    Diff::new(entry!(
        0x0098_0770,
        lifecycle::combatcontroller_reserve_cover_location(Ptr)
    ))
    .with_method(&[Object(0xe8)], &[], &[0x009a_0510], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0098_07b0,
        lifecycle::combatcontroller_unreserve_cover_location(Ptr)
    ))
    .with_method(&[Object(0xe8)], &[], &[0x009a_05b0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0098_07d0,
        lifecycle::combat_controller_start_calmed(Ptr)
    ))
    .with_method(&[Object(0xc0)], &[], &[0x008b_3ab0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0098_18e0,
        lifecycle::combatcontroller_invoke_p_combat_state_4(Ptr, u8)
    ))
    .family(&AI)
    .with_method(&[Object(0xa0), Word], &[], &[0x0054_07b0], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0098_1900, lifecycle::combatcontroller_query_p_combat_state(Ptr) -> u8))
        .with_method(&[Object(0xa0)], &[], &[0x0093_73f0], false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0098_1920, lifecycle::combat_controller_get_target_segment_in_view(Ptr) -> u32),
    )
    .family(&AI)
    .with_method(&[Object(0xa0)], &[], &[0x0040_7840], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0098_19d0,
        lifecycle::combatcontroller_invoke_p_combat_state_5(Ptr, u8)
    ))
    .with_method(&[Object(0xa0), Word], &[], &[0x0097_f450], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0098_2460,
        lifecycle::combatcontroller_destruct(Ptr)
    ))
    .family(&AI)
    .with_method(&[Object(4)], &[], &[0x0084_54f0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0098_2530,
        lifecycle::combatcontroller_destruct_2(Ptr)
    ))
    .family(&AI)
    .with_method(&[Object(0x1ff8)], &[], &[0x0048_3710, 0x0098_2610], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0098_3700,
        lifecycle::bs_simple_array_destruct_4(Ptr)
    ))
    .family(&AI)
    .with_method(&[Object(4)], &[], &[0x0084_54f0], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0098_3880, lifecycle::combatcovermap_destruct(Ptr)))
        .family(&AI)
        .with_method(&[Object(0xc)], &[], &[0x0043_8af0, 0x00aa_10f0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0098_4ba0, lifecycle::combat_goal_construct(u32, u32) -> u32))
        .family(&AI)
        .with_method(&[Object(0x1c), Word], &[], &[0x0068_0890], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0098_5ae0,
        lifecycle::combatgroup_call_member_save_bytes(Ptr, Ptr, u32)
    ))
    .family(&AI)
    .with_method(&[Object(0x14), Word, Word], &[], &[0x0086_5e50], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0098_5b10,
        lifecycle::combatgroup_call_member_load_bytes(Ptr, Ptr, u32)
    ))
    .family(&AI)
    .with_method(&[Object(0x14), Word, Word], &[], &[0x0086_4980], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0098_63b0, lifecycle::combatgroup_destruct(Ptr)))
        .with_method(&[Object(0x2c)], &[], &[0x0098_f560], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0098_dc20, lifecycle::combatgroup_construct_2(Ptr) -> Ptr))
        .family(&AI)
        .with_method(&[Object(8)], &[], &[0x0097_ede0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0098_ed60, lifecycle::combatgroup_destruct_2(Ptr)))
        .family(&AI)
        .with_method(&[Object(4)], &[], &[0x0084_54f0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0098_f020, lifecycle::combatgroup_destruct_3(Ptr)))
        .family(&AI)
        .with_method(&[Object(4)], &[], &[0x0084_54f0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0098_f2d0, lifecycle::combatgroup_destruct_4(Ptr)))
        .family(&AI)
        .with_method(&[Object(4)], &[], &[0x0084_54f0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0098_f4f0, lifecycle::combatgroup_destruct_5(Ptr)))
        .family(&AI)
        .with_method(&[Object(4)], &[], &[0x0084_54f0], false)
        .run()
        .assert_same();
}

#[test]
fn callbacks_from_0098f540() {
    Diff::new(entry!(0x0098_f540, lifecycle::combatgroup_destruct_6(Ptr)))
        .family(&AI)
        .with_method(&[Object(4)], &[], &[0x0084_54f0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0098_f560, lifecycle::combatgroup_destruct_7(Ptr)))
        .family(&AI)
        .with_method(&[Object(4)], &[], &[0x0084_54f0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0098_fda0, lifecycle::construct_5(Ptr) -> Ptr))
        .family(&AI)
        .with_method(&[Object(0x14)], &[], &[0x0097_ede0, 0x0043_00a0], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0099_2a30,
        lifecycle::combatmanager_invoke_field_10(Ptr, Ptr)
    ))
    .with_method(&[Object(0x14), Word], &[], &[0x0040_5430], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0099_3800,
        lifecycle::combatmanager_invoke_in_order(Ptr, u32)
    ))
    .with_method(&[Word, Word], &[], &[0x0099_1310, 0x0099_11c0], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0099_3880, lifecycle::combatmanager_destruct(Ptr)))
        .family(&AI)
        .with_method(&[Object(8)], &[], &[0x004e_de70], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0099_3bc0,
        lifecycle::combatmanager_destruct_2(Ptr)
    ))
    .family(&AI)
    .with_method(&[Object(0xc)], &[], &[0x0043_8af0, 0x00aa_10f0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0099_3c10,
        lifecycle::ni_t_map_actor_int64_delete_item(Ptr, Ptr)
    ))
    .family(&AI)
    .with_method(&[Object(0x10), Object(0x10)], &[], &[0x006b_8310], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0099_3cd0, lifecycle::combatmanager_query_operator_new(Ptr) -> u32))
        .family(&AI)
        .with_method(&[Word], &[], &[0x0040_1000], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0099_6540,
        lifecycle::bs_simple_array_destruct_5(Ptr)
    ))
    .family(&AI)
    .with_method(&[Object(4)], &[], &[0x0084_54f0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0099_6640,
        lifecycle::bs_simple_array_destruct_6(Ptr)
    ))
    .family(&AI)
    .with_method(&[Object(4)], &[], &[0x0084_54f0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0099_66f0,
        lifecycle::bs_simple_array_destruct_7(Ptr)
    ))
    .family(&AI)
    .with_method(&[Object(4)], &[], &[0x0084_54f0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0099_b8b0,
        lifecycle::combatstate_set_location(Ptr, u32, u32)
    ))
    .with_method(&[Object(0x14), Word, Word], &[], &[0x0098_9010], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009a_0680,
        lifecycle::combatstate_update_operator_delete(Ptr)
    ))
    .family(&AI)
    .with_method(&[Object(0x190)], &[], &[0x0040_1030], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009a_0a40,
        lifecycle::combatstate_update_operator_delete_2(Ptr)
    ))
    .family(&AI)
    .with_method(&[Object(0xc8)], &[], &[0x0040_1030], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009a_2d20,
        lifecycle::combatstate_invoke_save_data(Ptr, u32)
    ))
    .with_method(&[Object(8), Word], &[], &[0x0086_5e50, 0x009a_5f90], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009a_2d50,
        lifecycle::combatstate_invoke_load_data(Ptr, u32)
    ))
    .with_method(&[Object(8), Word], &[], &[0x0086_4980, 0x009a_5ff0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009a_2d80,
        lifecycle::combatstate_invoke_world_location_save(Ptr, u32)
    ))
    .with_method(
        &[Object(0x14), Word],
        &[],
        &[0x0052_7b70, 0x009a_5f90],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009a_2db0,
        lifecycle::combatstate_invoke_world_location_load(Ptr, u32)
    ))
    .with_method(
        &[Object(0x14), Word],
        &[],
        &[0x0052_7ba0, 0x009a_5ff0],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009a_3130,
        lifecycle::combatstate_invoke_save_data_2(Ptr, u32)
    ))
    .family(&AI)
    .with_method(
        &[Object(0x20), Word],
        &[],
        &[0x0086_5e50, 0x0086_5df0, 0x0052_7b70],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn callbacks_from_009a31b0() {
    Diff::new(entry!(
        0x009a_31b0,
        lifecycle::combatstate_invoke_load_data_2(Ptr, u32)
    ))
    .family(&AI)
    .with_method(
        &[Object(0x20), Word],
        &[],
        &[0x0086_4980, 0x0086_48e0, 0x0052_7ba0],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009a_3410,
        lifecycle::bs_simple_array_destruct_8(Ptr)
    ))
    .family(&AI)
    .with_method(&[Object(4)], &[], &[0x0084_54f0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009a_3460,
        lifecycle::bs_simple_array_destruct_9(Ptr)
    ))
    .family(&AI)
    .with_method(&[Object(4)], &[], &[0x0084_54f0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009a_35f0,
        lifecycle::bs_simple_array_destruct_10(Ptr)
    ))
    .family(&AI)
    .with_method(&[Object(4)], &[], &[0x0084_54f0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009a_3810,
        lifecycle::bs_simple_array_destruct_11(Ptr)
    ))
    .family(&AI)
    .with_method(&[Object(4)], &[], &[0x0084_54f0], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x009a_3d90, lifecycle::query_clear_float(Ptr) -> Ptr))
        .family(&AI)
        .with_method(&[Object(8)], &[], &[0x0043_00a0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009a_4420, lifecycle::ni_t_map_base_destruct(Ptr)))
        .with_method(&[Object(4)], &[], &[0x0043_8af0, 0x009a_4480], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009a_4480, lifecycle::destruct_5(Ptr)))
        .family(&AI)
        .with_method(&[Object(0xc)], &[], &[0x0043_8af0, 0x00aa_10f0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009a_a490, lifecycle::query_copy_from(Ptr, u32) -> Ptr))
        .with_method(&[Word, Word], &[], &[0x009a_ad80], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009a_a4b0, lifecycle::invoke_fill_bytes(Ptr)))
        .family(&AI)
        .with_method(&[Object(0x54)], &[], &[0x0040_3d30], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x009a_ad80,
        lifecycle::combatworldstate_invoke_memcpy(Ptr, Ptr)
    ))
    .family(&AI)
    .with_method(&[Object(0x54), Object(0x54)], &[], &[0x0040_1460], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009a_c940,
        lifecycle::explosion_invoke_field_8(Ptr)
    ))
    .family(&AI)
    .with_method(&[Object(0xc)], &[], &[0x0047_0470, 0x0046_ffb0], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x009a_fed0, lifecycle::explosion_query_in_order(Ptr) -> Ptr))
        .family(&AI)
        .with_method(&[Word], &[], &[0x004a_e750, 0x0062_d2f0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009b_2e30, lifecycle::explosion_query_field_c(Ptr, u32) -> Ptr))
        .family(&AI)
        .family(&engine_typed::env::ENV)
        .family(&engine_typed::forms::FORMS)
        .with_method(&[Object(0x10), Word], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x009b_7970,
        lifecycle::bs_simple_array_destruct_12(Ptr)
    ))
    .family(&AI)
    .with_method(&[Object(4)], &[], &[0x0084_54f0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009c_a740,
        lifecycle::combatprocedureactivateobject_destruct(Ptr)
    ))
    .with_method(&[Object(4)], &[], &[0x009c_a6c0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009c_acb0,
        lifecycle::combat_procedure_activate_object_save_game(Ptr, Ptr)
    ))
    .family(&AI)
    .with_method(
        &[Object(0x1c), Word],
        &[],
        &[0x0099_6ed0, 0x0086_5df0, 0x0086_5e50],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009c_ad00,
        lifecycle::combat_procedure_activate_object_load_game(Ptr, Ptr)
    ))
    .family(&AI)
    .with_method(
        &[Object(0x1c), Word],
        &[],
        &[
            0x0099_6ef0,
            0x0086_48e0,
            0x0086_48a0,
            0x0048_39c0,
            0x00ec_43fb,
            0x0086_4980,
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009c_afa0,
        lifecycle::combatprocedureattackgrenade_destruct(Ptr)
    ))
    .with_method(&[Object(4)], &[], &[0x009c_a6c0], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x009c_bfd0, lifecycle::save_game(Ptr, u32)))
        .family(&AI)
        .with_method(
            &[Object(0x20), Word],
            &[],
            &[0x0099_6ed0, 0x0086_5e50, 0x0086_5df0],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn callbacks_from_009cc040() {
    Diff::new(entry!(0x009c_c040, lifecycle::load_game(Ptr, u32)))
        .family(&AI)
        .with_method(
            &[Object(0x20), Word],
            &[],
            &[
                0x0099_6ef0,
                0x0086_4980,
                0x0086_48a0,
                0x0048_39c0,
                0x00ec_43fb,
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009c_c4d0, lifecycle::shutdown(Ptr)))
        .with_method(
            &[Word],
            &[],
            &[0x0099_6de0, 0x0099_6ea0, 0x008b_3ab0, 0x0089_4cc0],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x009d_3b30,
        lifecycle::combatprocedureengagetarget_destruct(Ptr)
    ))
    .with_method(&[Object(4)], &[], &[0x009c_a6c0], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x009d_3b50, lifecycle::shutdown_2(Ptr)))
        .with_method(
            &[Word],
            &[],
            &[0x0099_6e40, 0x0099_6de0, 0x008b_3ab0, 0x0099_6ea0],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009d_5b40, lifecycle::destruct_6(Ptr)))
        .with_method(&[Object(4)], &[], &[0x009c_a6c0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009d_5b60, lifecycle::shutdown_3(Ptr)))
        .with_method(
            &[Word],
            &[],
            &[0x0099_6de0, 0x008b_3ab0, 0x0099_6e40],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009d_5fb0, lifecycle::save_game_2(Ptr, u32)))
        .family(&AI)
        .with_method(
            &[Object(0x18), Word],
            &[],
            &[0x0099_6ed0, 0x0086_5e50],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009d_5ff0, lifecycle::load_game_2(Ptr, u32)))
        .family(&AI)
        .with_method(
            &[Object(0x18), Word],
            &[],
            &[0x0099_6ef0, 0x0086_4980],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x009d_6120,
        lifecycle::combatprocedurehidefromtarget_destruct(Ptr)
    ))
    .with_method(&[Object(4)], &[], &[0x009c_a6c0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009d_6ba0,
        lifecycle::combatproceduremove_destruct(Ptr)
    ))
    .with_method(&[Object(0x5c)], &[], &[0x0045_cec0, 0x009c_a6c0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009d_6c80,
        lifecycle::combat_state_unreserve_cover_location(Ptr)
    ))
    .with_method(&[Object(0xec)], &[], &[0x009a_05b0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009d_7c20,
        lifecycle::combat_state_reserve_cover_location(Ptr)
    ))
    .with_method(&[Object(0xec)], &[], &[0x009a_0510], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x009d_7c40, lifecycle::combat_state_query_state_check_location(u32) -> u32))
        .with_method(&[Object(0xec)], &[], &[0x009a_0560], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x009d_8c40,
        lifecycle::combatproceduresearch_destruct(Ptr)
    ))
    .with_method(&[Object(4)], &[], &[0x009c_a6c0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009d_a5c0,
        lifecycle::combat_procedure_search_save_game(Ptr, u32)
    ))
    .with_method(
        &[Object(0x40), Word],
        &[],
        &[
            0x0099_6ed0,
            0x0086_5e50,
            0x0052_7b70,
            0x009a_5eb0,
            0x0086_5df0,
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009d_a640,
        lifecycle::combat_procedure_search_load_game(Ptr, u32)
    ))
    .with_method(
        &[Object(0x40), Word],
        &[],
        &[
            0x0099_6ef0,
            0x0086_4980,
            0x0052_7ba0,
            0x009a_5f20,
            0x0086_48e0,
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009d_a7a0,
        lifecycle::combatprocedureswitchweapon_destruct(Ptr)
    ))
    .with_method(&[Object(4)], &[], &[0x009c_a6c0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009d_a970,
        lifecycle::combat_procedure_use_combat_item_save_game(Ptr, u32)
    ))
    .family(&AI)
    .with_method(
        &[Object(0x18), Word],
        &[],
        &[0x0099_6ed0, 0x0086_5df0, 0x0086_5e50],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009d_a9b0,
        lifecycle::combat_procedure_switch_weapon_load_game(Ptr, u32)
    ))
    .family(&AI)
    .with_method(
        &[Object(0x18), Word],
        &[],
        &[
            0x0099_6ef0,
            0x0086_48a0,
            0x0048_39c0,
            0x00ec_43fb,
            0x0086_4980,
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009d_aa90,
        lifecycle::combatprocedureusecombatitem_destruct(Ptr)
    ))
    .with_method(&[Object(4)], &[], &[0x009c_a6c0], false)
    .run()
    .assert_same();
}

#[test]
fn callbacks_from_009dac80() {
    Diff::new(entry!(
        0x009d_ac80,
        lifecycle::combat_procedure_use_combat_item_load_game(Ptr, u32)
    ))
    .family(&AI)
    .with_method(
        &[Object(0x18), Word],
        &[],
        &[
            0x0099_6ef0,
            0x0086_48a0,
            0x0048_39c0,
            0x00ec_43fb,
            0x0086_4980,
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009d_ace0,
        lifecycle::combat_procedure_use_combat_item_init_load_game(Ptr, u32)
    ))
    .family(&AI)
    .with_method(&[Word, Word], &[], &[0x0045_34f0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009d_fed0,
        lifecycle::actor_path_handler_destruct(Ptr)
    ))
    .family(&AI)
    .with_method(&[Object(0x14)], &[], &[0x0045_cec0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009e_9980,
        lifecycle::detailedactorpathhandler_destruct(Ptr)
    ))
    .family(&AI)
    .with_method(&[Object(4)], &[], &[0x0084_54f0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009e_9c30,
        lifecycle::ni_t_array_actor_destructor(Ptr)
    ))
    .family(&AI)
    .with_method(&[Object(8)], &[], &[0x004e_de70], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x009e_9e30, lifecycle::player_mover_destruct(Ptr)))
        .with_method(&[Object(4)], &[], &[0x009d_aef0], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x009e_b040,
        lifecycle::virtual_actor_path_handler_clear_movement(Ptr)
    ))
    .family(&AI)
    .with_method(&[Object(0x18)], &[], &[0x0066_b0d0], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x009e_c700, lifecycle::tes_package_destruct(Ptr)))
        .family(&AI)
        .with_method(
            &[Object(0x84)],
            &[],
            &[0x0047_0470, 0x0046_ffb0, 0x0067_08b0],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009e_d330, lifecycle::destruct_7(Ptr)))
        .family(&AI)
        .with_method(&[Object(4)], &[], &[0x0067_08b0], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x009e_db60,
        lifecycle::tes_package_save_game(Ptr, u32)
    ))
    .family(&AI)
    .with_method(
        &[Object(0x84), Word],
        &[],
        &[0x0067_97c0, 0x0086_5e50],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009e_db90,
        lifecycle::tes_package_load_game(Ptr, u32)
    ))
    .family(&AI)
    .with_method(
        &[Object(0x84), Word],
        &[],
        &[0x0067_98c0, 0x0086_4980],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009e_e060,
        lifecycle::dialoguepackage_invoke_rt_cast(Ptr, u32)
    ))
    .family(&AI)
    .with_method(&[Word, Word], &[], &[0x0067_3290, 0x00ec_43fb], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x009f_2830, lifecycle::guardpackage_destruct(Ptr)))
        .family(&AI)
        .with_method(&[Object(4)], &[], &[0x0067_d970], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x009f_2850,
        lifecycle::guard_actor_package_data_save_game(Ptr, u32)
    ))
    .family(&AI)
    .with_method(
        &[Object(0x14), Word],
        &[],
        &[0x0086_5e50, 0x0086_5df0],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009f_28b0,
        lifecycle::guard_actor_package_data_load_game(Ptr, u32)
    ))
    .family(&AI)
    .with_method(
        &[Object(0x14), Word],
        &[],
        &[0x0086_4980, 0x0086_48e0],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009f_2970,
        lifecycle::tes_object_refr_update_set_targeted(Ptr, u32)
    ))
    .family(&AI)
    .with_method(&[Object(0xc), Word], &[], &[0x0056_4db0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009f_61e0,
        lifecycle::bs_simple_array_destruct_13(Ptr)
    ))
    .family(&AI)
    .with_method(&[Object(4)], &[], &[0x0084_54f0], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x009f_67b0, lifecycle::search_package_destruct(Ptr)))
        .family(&AI)
        .with_method(
            &[Object(0x198)],
            &[],
            &[0x006d_ae90, 0x006d_ad70, 0x0067_08b0],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x009f_8730,
        lifecycle::tes_package_invoke_package_save(Ptr)
    ))
    .family(&AI)
    .with_method(&[Object(0x8c)], &[], &[0x0067_9120, 0x0048_4ce0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009f_8770,
        lifecycle::spectatorpackage_load_game(Ptr)
    ))
    .family(&AI)
    .with_method(&[Object(0x8c)], &[], &[0x0067_9340, 0x0048_4d00], false)
    .run()
    .assert_same();
}

#[test]
fn callbacks_from_009f8b10() {
    Diff::new(entry!(
        0x009f_8b10,
        lifecycle::bs_simple_array_destruct_14(Ptr)
    ))
    .with_method(&[Object(4)], &[], &[0x009f_8d00], false)
    .run()
    .assert_same();
}

#[test]
fn fields_from_004a9950() {
    Diff::new(entry!(
        0x004a_9950,
        lifecycle::ni_tmap_base_set_value(Ptr, Ptr, u32, u8)
    ))
    .family(&AI)
    .with_method(&[Word, Object(0xc), Word, Word], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0050_2c90,
        lifecycle::middle_low_process_set_package_evaluate_hour(Ptr, i32)
    ))
    .family(&AI)
    .with_method(&[Object(0xb8), Word], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005a_8060,
        lifecycle::low_process_set_number_of_items_activated(Ptr, i32)
    ))
    .family(&AI)
    .with_method(&[Object(0x5c), Word], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x008d_81a0, lifecycle::middle_high_process_get_should_check_magic_node(Ptr) -> u8),
    )
    .family(&AI)
    .with_method(&[Object(0x16c)], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008d_8a80,
        lifecycle::middle_high_process_set_weapon_condition_stage(Ptr, i32)
    ))
    .family(&AI)
    .with_method(&[Object(0x248), Word], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008d_8c40,
        lifecycle::middle_high_process_set_anim_action_success(Ptr, i16)
    ))
    .family(&AI)
    .with_method(&[Object(0x22e), Word], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008d_8cd0,
        lifecycle::high_process_set_number_guards_arresting(Ptr, i32)
    ))
    .family(&AI)
    .with_method(&[Object(0x3a0), Word], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008d_8d30,
        lifecycle::high_process_save_weapon_last_pos(Ptr, f32, f32, f32)
    ))
    .family(&AI)
    .with_method(&[Object(0x30c), Float, Float, Float], &[], &[], true)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008d_8d80,
        lifecycle::high_process_reset_search_chatter_timer(Ptr)
    ))
    .family(&AI)
    .with_method(&[Object(0x29c)], &[], &[], true)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008d_9470,
        lifecycle::high_process_reset_search_timer(Ptr)
    ))
    .family(&AI)
    .with_method(&[Object(0x2e4)], &[], &[], true)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008d_a270,
        lifecycle::high_process_set_anim_action(Ptr, i16, Ptr)
    ))
    .family(&AI)
    .with_method(&[Object(0x2f4), Word, Word], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0090_2680,
        lifecycle::highprocess_clear_field_10(Ptr)
    ))
    .family(&AI)
    .with_method(&[Object(0x14)], &[], &[], true)
    .run()
    .assert_same();
    Diff::new(entry!(0x0090_2c60, lifecycle::highprocess_set_field_c(Ptr)))
        .family(&AI)
        .with_method(&[Object(0x10)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0093_a5d0, lifecycle::playercharacter_get_b_ai_controlled_to_pos(Ptr) -> u8),
    )
    .family(&AI)
    .with_method(&[Object(0x79c)], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0093_a640, lifecycle::playercharacter_get_b_ai_controlled_from_pos(Ptr) -> u8),
    )
    .family(&AI)
    .with_method(&[Object(0x79d)], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0094_4340, lifecycle::playercharacter_get_b_block_activate(Ptr) -> u8))
        .family(&AI)
        .with_method(&[Object(0x685)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0094_4360, lifecycle::playercharacter_get_b_can_wait(Ptr) -> u8))
        .family(&AI)
        .with_method(&[Object(0x672)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0098_2f10,
        lifecycle::initialize_field_14(Ptr, Ptr)
    ))
    .family(&AI)
    .with_method(&[Object(0x19), Object(5)], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0098_5980,
        lifecycle::combatgroup_initialize_f_damage_per_second(Ptr, Ptr)
    ))
    .family(&AI)
    .with_method(&[Object(0x14), Object(0x14)], &[], &[], true)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0099_3b30,
        lifecycle::ni_t_map_base_actor_int64_set_value(Ptr, Ptr, u32, u32, u32)
    ))
    .family(&AI)
    .with_method(&[Word, Object(0x10), Word, Word, Word], &[], &[], false)
    .run()
    .assert_same();
}

#[test]
fn fields_from_009ae240() {
    Diff::new(entry!(0x009a_e240, lifecycle::explosion_get_ptr(Ptr) -> Ptr))
        .family(&AI)
        .with_method(&[Word], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x009c_aac0,
        lifecycle::combatprocedureactivateobject_initialize_field_c(Ptr, u32)
    ))
    .family(&AI)
    .with_method(&[Object(0x10), Word], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009c_f6d0,
        lifecycle::combatprocedureattackmelee_initialize_e_combat_state(Ptr, u32)
    ))
    .family(&AI)
    .with_method(&[Object(0x1c), Word], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x009d_1b70, lifecycle::combatprocedureattackranged_get_field_a4(u32, u32) -> u32),
    )
    .family(&AI)
    .with_method(&[Object(0xa8), Object(4)], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x009d_6730, lifecycle::combatprocedurehidefromtarget_get_field_a0(u32, u32) -> u32),
    )
    .family(&AI)
    .with_method(&[Object(0xa4), Object(4)], &[], &[], false)
    .run()
    .assert_same();
}

#[test]
fn construction_from_00844560() {
    Diff::new(entry!(0x0084_4560, lifecycle::construct(Ptr, u32) -> Ptr))
        .family(&AI)
        .with_method(&[Object(8), Word], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x008c_8190, lifecycle::aitaskmanager_initialize(Ptr) -> Ptr))
        .family(&AI)
        .with_method(&[Object(0xc)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x008c_82e0, lifecycle::bs_xenon_tasklet_data_construct(Ptr, u32) -> Ptr))
        .with_method(
            &[Object(0x38), Word],
            &[],
            &[0x006c_7850, 0x008c_a440],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x008c_9a20, lifecycle::task_queue_item_new(Ptr, u32) -> Ptr))
        .family(&AI)
        .with_method(&[Object(0xc), Word], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x008c_9a50, lifecycle::task_queue_item_existing(Ptr, u32) -> Ptr))
        .family(&AI)
        .with_method(&[Object(0xc), Word], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x008c_9bd0, lifecycle::ai_task_thread_constructor(Ptr, u32) -> Ptr))
        .family(&AI)
        .with_method(
            &[Object(0x54), Word],
            &[],
            &[0x00aa_6360, 0x0086_c6a0, 0x00c8_5770],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x008c_a440, lifecycle::common_message_queue_constructor(Ptr, Ptr) -> Ptr))
        .with_method(&[Object(0x14), Word], &[], &[0x008c_a740], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x008c_a740, lifecycle::message_queue_constructor(Ptr) -> Ptr))
        .with_method(&[Object(8)], &[], &[0x008c_a7a0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x008c_a800, lifecycle::message_pool_base_constructor(Ptr) -> Ptr))
        .family(&AI)
        .with_method(&[Object(0xc)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x008d_43a0, lifecycle::creature_constructor(Ptr) -> Ptr))
        .with_method(
            &[Object(0x1c0)],
            &[0x0101_2054],
            &[0x0087_d4a0, 0x004f_15a0],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x008d_f900, lifecycle::ni_ref_object_construct(Ptr) -> Ptr))
        .with_method(&[Object(0x18)], &[], &[0x0090_5580, 0x0049_68b0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x008f_db90, lifecycle::highprocess_construct(Ptr) -> Ptr))
        .family(&AI)
        .with_method(&[Object(0x34)], &[0x0101_6970], &[0x0069_2710], true)
        .run()
        .assert_same();
    Diff::new(entry!(0x0090_5650, lifecycle::highprocess_destruct(Ptr) -> Ptr))
        .with_method(&[Object(4)], &[], &[0x0090_5670], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0090_58e0, lifecycle::highprocess_destruct_2(Ptr, u32) -> Ptr))
        .family(&AI)
        .with_method(&[Object(4), Word], &[], &[0x006b_3eb0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0090_5990, lifecycle::highprocess_construct_2(Ptr) -> Ptr))
        .with_method(&[Object(8)], &[], &[0x0090_59f0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0090_5ba0, lifecycle::lip_task_construct(Ptr, u32, u32, u32) -> Ptr))
        .family(&AI)
        .with_method(
            &[Object(0x3c), Word, Word, Word],
            &[],
            &[0x00c3_ce60, 0x00c3_cee0, 0x00c3_cf60],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0090_6690, lifecycle::lipsyncbackgroundmanager_construct_2(Ptr) -> Ptr))
        .family(&AI)
        .with_method(&[Object(0x10)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0090_6f60, lifecycle::construct_2(Ptr) -> Ptr))
        .family(&AI)
        .with_method(&[Object(8)], &[], &[], true)
        .run()
        .assert_same();
    Diff::new(entry!(0x0091_39b0, lifecycle::middlehighprocess_construct(Ptr) -> Ptr))
        .family(&AI)
        .with_method(&[Object(0x18)], &[], &[0x0052_8cb0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0092_c950, lifecycle::construct_3(Ptr) -> Ptr))
        .with_method(
            &[Object(0xbc)],
            &[],
            &[0x0090_6dc0, 0x0093_7000, 0x0061_cc40],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn construction_from_00937000() {
    Diff::new(entry!(0x0093_7000, lifecycle::construct_4(Ptr) -> Ptr))
        .with_method(&[Object(0x10)], &[], &[0x0096_a2d0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0093_9880, lifecycle::playercharacter_construct(Ptr) -> Ptr))
        .family(&AI)
        .with_method(&[Object(0x19c)], &[], &[], true)
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_aeb0, lifecycle::combatactions_construct(Ptr, u32) -> Ptr))
        .with_method(
            &[Object(4), Word],
            &[],
            &[0x0097_9bd0, 0x0097_ade0, 0x0098_4390, 0x0097_adc0],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_b0b0, lifecycle::combatactions_construct_2(Ptr, u32) -> Ptr))
        .with_method(
            &[Object(4), Word],
            &[],
            &[0x0097_9bd0, 0x0097_ade0, 0x0098_4390, 0x0097_adc0],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_b280, lifecycle::combatactions_construct_3(Ptr, u32) -> Ptr))
        .with_method(
            &[Object(4), Word],
            &[],
            &[0x0097_9bd0, 0x0097_ade0, 0x0098_4390, 0x0097_adc0],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_b350, lifecycle::combatactions_construct_4(Ptr, u32) -> Ptr))
        .with_method(
            &[Object(4), Word],
            &[],
            &[0x0097_9bd0, 0x0097_ade0, 0x0098_4390, 0x0097_adc0],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_b4e0, lifecycle::combatactions_construct_5(Ptr, u32) -> Ptr))
        .with_method(
            &[Object(4), Word],
            &[],
            &[0x0097_9bd0, 0x0097_ade0, 0x0098_4390, 0x0097_adc0],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_b620, lifecycle::combatactions_construct_6(Ptr, u32) -> Ptr))
        .with_method(
            &[Object(4), Word],
            &[],
            &[0x0097_9bd0, 0x0097_ade0, 0x0098_4390, 0x0097_adc0],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_b7a0, lifecycle::combatactions_construct_7(Ptr, u32) -> Ptr))
        .with_method(
            &[Object(4), Word],
            &[],
            &[0x0097_9bd0, 0x0097_ade0, 0x0098_4390, 0x0097_adc0],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_b9e0, lifecycle::combatactions_construct_8(Ptr, u32) -> Ptr))
        .with_method(
            &[Object(4), Word],
            &[],
            &[0x0097_9bd0, 0x0097_ade0, 0x0098_4390, 0x0097_adc0],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_c700, lifecycle::combatactions_construct_9(Ptr, u32) -> Ptr))
        .with_method(
            &[Object(4), Word],
            &[],
            &[0x0097_9bd0, 0x0097_ade0, 0x0097_adc0],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_c850, lifecycle::combatactions_construct_10(Ptr, u32) -> Ptr))
        .with_method(
            &[Object(4), Word],
            &[],
            &[0x0097_9bd0, 0x0097_ade0, 0x0097_adc0],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_c9d0, lifecycle::combatactions_construct_11(Ptr, u32) -> Ptr))
        .with_method(
            &[Object(4), Word],
            &[],
            &[0x0097_9bd0, 0x0097_ade0, 0x0098_4390, 0x0097_adc0],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_ca60, lifecycle::combatactions_construct_12(Ptr, u32) -> Ptr))
        .with_method(
            &[Object(4), Word],
            &[],
            &[0x0097_9bd0, 0x0097_ade0, 0x0098_4390, 0x0097_adc0],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_cb70, lifecycle::combatactions_construct_13(Ptr, u32) -> Ptr))
        .with_method(
            &[Object(4), Word],
            &[],
            &[0x0097_9bd0, 0x0098_4390, 0x0097_adc0],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_cc00, lifecycle::combatactions_construct_14(Ptr, u32) -> Ptr))
        .with_method(
            &[Object(4), Word],
            &[],
            &[0x0097_9bd0, 0x0098_4390, 0x0097_adc0],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_cc80, lifecycle::combatactions_construct_15(Ptr, u32) -> Ptr))
        .with_method(&[Object(4), Word], &[], &[0x0097_9bd0, 0x0097_adc0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_cd30, lifecycle::combatactions_construct_16(Ptr, u32) -> Ptr))
        .with_method(
            &[Object(4), Word],
            &[],
            &[0x0097_9bd0, 0x0098_4390, 0x0097_adc0],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_cfe0, lifecycle::combatactions_construct_17(Ptr, u32) -> Ptr))
        .with_method(
            &[Object(4), Word],
            &[],
            &[0x0097_9bd0, 0x0098_4390, 0x0097_adc0],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_d130, lifecycle::combatactions_construct_18(Ptr, u32) -> Ptr))
        .with_method(
            &[Object(4), Word],
            &[],
            &[0x0097_9bd0, 0x0097_ade0, 0x0098_4390, 0x0097_adc0],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn construction_from_0097d1c0() {
    Diff::new(entry!(0x0097_d1c0, lifecycle::combatactions_construct_19(Ptr, u32) -> Ptr))
        .with_method(
            &[Object(4), Word],
            &[],
            &[0x0097_9bd0, 0x0097_ade0, 0x0098_4390, 0x0097_adc0],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_d250, lifecycle::combatactions_construct_20(Ptr, u32) -> Ptr))
        .with_method(
            &[Object(4), Word],
            &[],
            &[0x0097_9bd0, 0x0098_4390, 0x0097_adc0],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_e330, lifecycle::combat_planner_construct(Ptr) -> Ptr))
        .with_method(
            &[Object(0x20cc)],
            &[],
            &[
                0x0098_2480,
                0x009a_a470,
                0x00aa_53f0,
                0x0099_58b0,
                0x0053_7e90,
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0097_fae0, lifecycle::combatcontroller_initialize_field_94(Ptr, Ptr) -> Ptr),
    )
    .family(&AI)
    .with_method(&[Object(0x98), Object(4)], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0097_fb00, lifecycle::combatcontroller_initialize_field_98(Ptr, Ptr) -> Ptr),
    )
    .family(&AI)
    .with_method(&[Object(0x9c), Object(4)], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0097_fb40, lifecycle::combatcontroller_initialize_field_9c(Ptr, Ptr) -> Ptr),
    )
    .family(&AI)
    .with_method(&[Object(0xa0), Object(4)], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0098_2430, lifecycle::combatcontroller_construct(Ptr) -> Ptr))
        .family(&AI)
        .with_method(&[Object(4)], &[], &[0x006b_3eb0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0098_2480, lifecycle::combatcontroller_construct_2(Ptr) -> Ptr))
        .family(&AI)
        .with_method(
            &[Object(0x2058)],
            &[],
            &[0x006b_9400, 0x006b_3de0, 0x006b_9470],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0098_3080, lifecycle::combat_cover_map_construct(Ptr) -> Ptr))
        .with_method(
            &[Object(0x18)],
            &[],
            &[0x0098_3670, 0x0063_3c90, 0x00aa_5fc0],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0098_36d0, lifecycle::combatcovermap_construct(Ptr) -> Ptr))
        .family(&AI)
        .with_method(&[Object(4)], &[], &[0x006d_c440], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0098_4b20, lifecycle::combatgoal_construct(Ptr, u32) -> Ptr))
        .with_method(
            &[Object(4), Word],
            &[],
            &[0x0098_4ba0, 0x0097_ade0, 0x0098_4390],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0098_4c20, lifecycle::combatgoal_construct_2(Ptr, u32) -> Ptr))
        .with_method(
            &[Object(4), Word],
            &[],
            &[0x0098_4ba0, 0x0097_ade0, 0x0098_4390],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0098_4cb0, lifecycle::combatgoal_construct_3(Ptr, u32) -> Ptr))
        .with_method(
            &[Object(4), Word],
            &[],
            &[0x0098_4ba0, 0x0097_ade0, 0x0098_4390],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0098_4d40, lifecycle::combatgoal_construct_4(Ptr, u32) -> Ptr))
        .with_method(
            &[Object(4), Word],
            &[],
            &[0x0098_4ba0, 0x0097_ade0, 0x0098_4390],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0098_4dd0, lifecycle::combatgoal_construct_5(Ptr, u32) -> Ptr))
        .with_method(
            &[Object(4), Word],
            &[],
            &[0x0098_4ba0, 0x0097_ade0, 0x0098_4390],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0098_4e60, lifecycle::combatgoal_construct_6(Ptr, u32) -> Ptr))
        .with_method(
            &[Object(4), Word],
            &[],
            &[0x0098_4ba0, 0x0097_ade0, 0x0098_4390],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0098_4ee0, lifecycle::combatgoal_construct_7(Ptr, u32) -> Ptr))
        .with_method(
            &[Object(4), Word],
            &[],
            &[0x0098_4ba0, 0x0097_ade0, 0x0098_4390, 0x0098_4f60],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0098_4f80, lifecycle::combatgoal_construct_8(Ptr, u32) -> Ptr))
        .with_method(
            &[Object(4), Word],
            &[],
            &[0x0098_4ba0, 0x0097_ade0, 0x0098_4390, 0x0098_4f60],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0098_5000, lifecycle::combatgoal_construct_9(Ptr, u32) -> Ptr))
        .with_method(
            &[Object(4), Word],
            &[],
            &[0x0098_4ba0, 0x0097_ade0, 0x0098_4390, 0x0098_4f60],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0098_5080, lifecycle::combatgoal_construct_10(Ptr, u32) -> Ptr))
        .with_method(
            &[Object(4), Word],
            &[],
            &[0x0098_4ba0, 0x0097_ade0, 0x0098_4390],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn construction_from_00985100() {
    Diff::new(entry!(0x0098_5100, lifecycle::combatgoal_construct_11(Ptr, u32) -> Ptr))
        .with_method(
            &[Object(4), Word],
            &[],
            &[0x0098_4ba0, 0x0097_ade0, 0x0098_4390, 0x0098_4f60],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0098_5180, lifecycle::combatgoal_construct_12(Ptr, u32) -> Ptr))
        .with_method(
            &[Object(4), Word],
            &[],
            &[0x0098_4ba0, 0x0097_ade0, 0x0098_4390],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0098_5200, lifecycle::combatgoal_construct_13(Ptr, u32) -> Ptr))
        .with_method(
            &[Object(4), Word],
            &[],
            &[0x0098_4ba0, 0x0097_ade0, 0x0098_4390],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0098_5280, lifecycle::combatgoal_construct_14(Ptr, u32) -> Ptr))
        .with_method(
            &[Object(4), Word],
            &[],
            &[0x0098_4ba0, 0x0097_ade0, 0x0098_4390],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0098_5300, lifecycle::combatgoal_construct_15(Ptr, u32) -> Ptr))
        .with_method(
            &[Object(4), Word],
            &[],
            &[0x0098_4ba0, 0x0097_ade0, 0x0098_4390],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0098_5390, lifecycle::combatgoal_construct_16(Ptr, u32) -> Ptr))
        .with_method(
            &[Object(4), Word],
            &[],
            &[0x0098_4ba0, 0x0097_ade0, 0x0098_4390],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0098_dc00, lifecycle::combatgroup_construct(Ptr) -> Ptr))
        .family(&AI)
        .with_method(&[Object(0x14)], &[], &[0x0097_ede0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0098_f4c0, lifecycle::combatgroup_construct_3(Ptr) -> Ptr))
        .family(&AI)
        .with_method(&[Object(4)], &[], &[0x006b_3f40], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0098_f510, lifecycle::combatgroup_construct_4(Ptr) -> Ptr))
        .family(&AI)
        .with_method(&[Object(4)], &[], &[0x006b_3eb0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0098_ffb0, lifecycle::combatgroupstrategy_construct(Ptr, u32) -> Ptr))
        .family(&AI)
        .with_method(&[Object(8), Word], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0099_0ef0, lifecycle::combatgroupstrategy_construct_2(Ptr) -> Ptr))
        .family(&AI)
        .with_method(&[Object(4)], &[], &[0x006d_c440], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0099_3d60, lifecycle::clear_field_4(Ptr, u32) -> Ptr))
        .family(&AI)
        .with_method(&[Object(0x18), Word], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0099_4e60, lifecycle::initialize(Ptr, u32) -> Ptr))
        .with_method(&[Object(0xe4), Word], &[], &[0x009a_a490], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0099_5780, lifecycle::combatplanner_construct(Ptr, u32, u32, u32) -> Ptr))
        .with_method(
            &[Object(0x10), Word, Word, Word],
            &[],
            &[0x0099_5760],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0099_66c0, lifecycle::combatplanner_construct_2(Ptr, u32, u32) -> Ptr))
        .family(&AI)
        .with_method(&[Object(4), Word, Word], &[], &[0x006b_3eb0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0099_6ba0, lifecycle::combatplanner_construct_3(Ptr) -> Ptr))
        .family(&AI)
        .with_method(&[Object(4)], &[], &[0x006b_3eb0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0099_6bd0, lifecycle::combatplanner_construct_4(Ptr) -> Ptr))
        .family(&AI)
        .with_method(&[Object(4)], &[], &[0x006b_3eb0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0099_6db0, lifecycle::combatplanner_construct_5(Ptr) -> Ptr))
        .family(&AI)
        .with_method(&[Object(4)], &[], &[0x006b_3eb0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009a_08d0, lifecycle::combat_location_target_construct(Ptr) -> Ptr))
        .family(&AI)
        .with_method(&[Object(0x20)], &[], &[0x0097_ede0], true)
        .run()
        .assert_same();
    Diff::new(entry!(0x009a_33e0, lifecycle::bs_simple_array_construct(Ptr) -> Ptr))
        .family(&AI)
        .with_method(&[Object(4)], &[], &[0x006b_3eb0], false)
        .run()
        .assert_same();
}

#[test]
fn construction_from_009a3750() {
    Diff::new(entry!(0x009a_3750, lifecycle::bs_simple_array_construct_2(Ptr, u32, u32) -> Ptr))
        .family(&AI)
        .with_method(&[Object(4), Word, Word], &[], &[0x006b_3eb0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009a_37e0, lifecycle::bs_simple_array_construct_3(Ptr, u32, u32) -> Ptr))
        .with_method(&[Object(4), Word, Word], &[], &[0x009a_3d00], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009a_3e90, lifecycle::combat_target_map_construct(Ptr) -> Ptr))
        .with_method(&[Object(4)], &[], &[0x009a_4290], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009a_42f0, lifecycle::bs_simple_array_construct_4(Ptr, u32, u32) -> Ptr))
        .family(&AI)
        .with_method(&[Object(4), Word, Word], &[], &[0x006b_3eb0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009b_7940, lifecycle::hitdata_construct(Ptr) -> Ptr))
        .family(&AI)
        .with_method(&[Object(4)], &[], &[0x006b_3eb0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009c_a680, lifecycle::combat_procedure_construct(Ptr) -> Ptr))
        .family(&AI)
        .with_method(&[Object(0x10)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009d_5ad0, lifecycle::construct_6(Ptr, u32) -> Ptr))
        .with_method(&[Object(0x18), Word], &[], &[0x009c_a680], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009d_8b60, lifecycle::combat_procedure_search_construct(Ptr) -> Ptr))
        .with_method(
            &[Object(0x40)],
            &[],
            &[0x009c_a680, 0x0090_6f60, 0x0097_ede0],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x009d_a550, lifecycle::combatproceduresearch_initialize_field_e8(Ptr, Ptr) -> Ptr),
    )
    .family(&AI)
    .with_method(&[Object(0xec), Object(4)], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x009d_a720, lifecycle::combat_procedure_switch_weapon_construct(Ptr, u32) -> Ptr),
    )
    .with_method(&[Object(0x18), Word], &[], &[0x009c_a680], false)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x009d_aa10, lifecycle::combat_procedure_use_combat_item_construct(Ptr, u32) -> Ptr),
    )
    .with_method(&[Object(0x18), Word], &[], &[0x009c_a680], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x009d_fd70, lifecycle::actor_path_handler_construct(Ptr, u32, u32) -> Ptr))
        .family(&AI)
        .with_method(&[Object(0x14), Word, Word], &[], &[0x0063_3c90], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009d_fe40, lifecycle::actor_path_handler_construct_2(Ptr, u32, u32, u32, u32) -> Ptr)).family(&AI).with_method(&[Object(0x14), Word, Word, Word, Word], &[], &[0x0055_9a40, 0x0063_3c90], false).run().assert_same();
    Diff::new(entry!(0x009e_2690, lifecycle::detailedactorpathhandler_construct(Ptr, u32) -> Ptr))
        .family(&AI)
        .with_method(&[Object(0xe), Word], &[], &[0x006c_d650], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009e_9bb0, lifecycle::construct_7(Ptr, u32, u32) -> Ptr))
        .with_method(&[Object(4), Word, Word], &[], &[0x009e_9c90], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009e_a770, lifecycle::virtual_actor_path_handler_construct(Ptr, u32, u32, u32, u32) -> Ptr)).with_method(&[Object(0x20), Word, Word, Word, Word], &[], &[0x009d_fe40], true).run().assert_same();
    Diff::new(entry!(0x009e_c5d0, lifecycle::tes_package_construct(Ptr) -> Ptr))
        .with_method(&[Object(0x84)], &[], &[0x0067_07c0, 0x0096_a2d0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_0900, lifecycle::construct_8(Ptr) -> Ptr))
        .with_method(&[Object(0x14)], &[], &[0x0067_d920, 0x0096_a2d0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_27a0, lifecycle::guard_actor_package_data_construct(Ptr) -> Ptr))
        .family(&AI)
        .with_method(&[Object(0x14)], &[], &[0x0067_d920], true)
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_29a0, lifecycle::patrol_actor_package_data_construct(Ptr) -> Ptr))
        .family(&AI)
        .with_method(&[Object(0x20)], &[], &[0x0067_d920, 0x005e_04c0], false)
        .run()
        .assert_same();
}

#[test]
fn construction_from_009f6500() {
    Diff::new(entry!(0x009f_6500, lifecycle::construct_9(Ptr) -> Ptr))
        .family(&AI)
        .with_method(&[Object(0x10)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00dc_b0c0, lifecycle::combatworldstate_initialize_field_4(u32, Ptr, u32) -> Ptr),
    )
    .family(&AI)
    .with_method(&[Word, Object(8), Word], &[], &[], false)
    .run()
    .assert_same();
}

#[test]
fn globals_from_0095ee70() {
    Diff::new(entry!(0x0095_ee70, lifecycle::playercharacter_read_global() -> u32))
        .family(&AI)
        .with_method(&[], &[0x011d_ea0c], &[0x007d_0b90], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0098_3940, lifecycle::initialize_globals()))
        .family(&AI)
        .with_method(&[], &[0x011f_1708], &[0x0040_1030], false)
        .run()
        .assert_same();
}

const SIGNALING_NAN: u32 = 0xff80_1234;
const QUIET_BIT: u32 = 1 << 22;

#[test]
fn copying_combat_ratings_quiets_nan_and_retains_payload() {
    const DAMAGE_PER_SECOND: u32 = 8;
    const STRENGTH: u32 = DAMAGE_PER_SECOND + WORD;
    const CLUSTER: u32 = STRENGTH + WORD;
    const SIZE: u32 = CLUSTER + WORD;
    let mut e = Engine::new();
    let source = e.mem.alloc(SIZE);
    let dest = e.mem.alloc(SIZE);
    e.mem.set_u32(source + DAMAGE_PER_SECOND, SIGNALING_NAN);
    e.mem.set_u32(source + STRENGTH, SIGNALING_NAN);
    e.mem.set_u32(source + CLUSTER, SIGNALING_NAN);
    lifecycle::combatgroup_initialize_f_damage_per_second(&mut e, Ptr::new(dest), Ptr::new(source));
    assert_eq!(
        e.mem.u32(dest + DAMAGE_PER_SECOND),
        SIGNALING_NAN | QUIET_BIT
    );
    assert_eq!(e.mem.u32(dest + STRENGTH), SIGNALING_NAN | QUIET_BIT);
    assert_eq!(e.mem.u32(dest + CLUSTER), SIGNALING_NAN);
}

#[test]
fn position_is_copied_with_integer_moves() {
    const POSITION: u32 = 0x300;
    const COORDINATES: u32 = 3;
    const SIZE: u32 = POSITION + COORDINATES * WORD;
    let mut e = Engine::new();
    let process = e.mem.alloc(SIZE);
    let bits = [SIGNALING_NAN, (-0.0f32).to_bits(), 1];
    let [x, y, z] = bits.map(f32::from_bits);
    lifecycle::high_process_save_weapon_last_pos(&mut e, Ptr::new(process), x, y, z);
    for (offset, expected) in (POSITION..SIZE).step_by(WORD as usize).zip(bits) {
        assert_eq!(e.mem.u32(process + offset), expected);
    }
}
