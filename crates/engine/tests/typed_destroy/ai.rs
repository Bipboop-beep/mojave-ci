use super::check_destroy;
use engine_core::typed::diff::Diff;
use engine_core::{entry, Ptr};
use engine_typed::ai::{destroy, AI};

#[test]
fn destroy_from_0063fa90() {
    check_destroy(
        Diff::new(
            entry!(0x0063_fa90, destroy::lip_task_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        )
        .family(&AI),
        0x0090_5c30,
    );
    check_destroy(
        Diff::new(entry!(0x008c_8370, destroy::destroy_008c8370(Ptr, u32) -> Ptr)).family(&AI),
        0x008c_83a0,
    );
    check_destroy(Diff::new(entry!(0x008c_8400, destroy::detection_task_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&AI), 0x008c_8430);
    check_destroy(Diff::new(entry!(0x008c_8860, destroy::animation_task_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&AI), 0x008c_8890);
    check_destroy(Diff::new(entry!(0x008c_89d0, destroy::actor_update_task_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&AI), 0x008c_8a00);
    check_destroy(Diff::new(entry!(0x008c_8b20, destroy::package_update_task_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&AI), 0x008c_8b50);
    check_destroy(Diff::new(entry!(0x008c_9050, destroy::actors_script_task_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&AI), 0x008c_9080);
    check_destroy(Diff::new(entry!(0x008c_91a0, destroy::movement_task_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&AI), 0x008c_91d0);
    check_destroy(Diff::new(entry!(0x008c_9ec0, destroy::thread_context_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&AI), 0x008c_9ef0);
    check_destroy(Diff::new(entry!(0x008c_a410, destroy::ai_task_message_pool_array_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&AI), 0x008c_a350);
    check_destroy(
        Diff::new(
            entry!(0x008c_a540, destroy::message_queue_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        )
        .family(&AI),
        0x008c_a500,
    );
    check_destroy(Diff::new(entry!(0x008c_a710, destroy::common_message_queue_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&AI), 0x008c_a480);
    check_destroy(Diff::new(entry!(0x008d_1620, destroy::bs_player_distance_check_controller_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&AI), 0x008d_1650);
    check_destroy(
        Diff::new(entry!(0x008d_44d0, destroy::destroy_008d44d0(Ptr, u32) -> Ptr)).family(&AI),
        0x008d_45f0,
    );
    check_destroy(
        Diff::new(
            entry!(0x008d_9890, destroy::high_process_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        )
        .family(&AI),
        0x008d_98e0,
    );
    check_destroy(
        Diff::new(
            entry!(0x008d_9f70, destroy::muzzle_flash_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        )
        .family(&AI),
        0x009b_adc0,
    );
    check_destroy(
        Diff::new(entry!(0x008d_f980, destroy::destroy_008df980(Ptr, u32) -> Ptr)).family(&AI),
        0x008d_f9b0,
    );
    check_destroy(
        Diff::new(entry!(0x008f_25e0, destroy::destroy_008f25e0(Ptr, u32) -> Ptr)).family(&AI),
        0x009e_b660,
    );
    check_destroy(
        Diff::new(entry!(0x0090_5690, destroy::destroy_00905690(Ptr, u32) -> Ptr)).family(&AI),
        0x0090_5650,
    );
    check_destroy(Diff::new(entry!(0x0090_5930, destroy::bst_common_ll_message_queue_actor_pathing_message_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&AI), 0x0090_55c0);
    check_destroy(Diff::new(entry!(0x0090_5960, destroy::bs_simple_array_tes_idle_form_p_1024_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&AI), 0x0090_5910);
    check_destroy(Diff::new(entry!(0x0091_45e0, destroy::middle_high_process_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&AI), 0x0091_4610);
    check_destroy(
        Diff::new(entry!(0x0091_4ab0, destroy::destroy_00914ab0(Ptr, u32) -> Ptr)).family(&AI),
        0x0091_4ae0,
    );
    check_destroy(
        Diff::new(entry!(0x0091_5790, destroy::destroy_00915790(Ptr, u32) -> Ptr)).family(&AI),
        0x0091_57c0,
    );
}

#[test]
fn destroy_from_00937130() {
    check_destroy(
        Diff::new(entry!(0x0093_7130, destroy::destroy_00937130(Ptr, u32) -> Ptr)).family(&AI),
        0x0093_7f40,
    );
    check_destroy(Diff::new(entry!(0x0093_98a0, destroy::player_character_vector_deleting_destructor(Ptr, u32) -> Ptr)).family(&AI), 0x0093_98d0);
    check_destroy(
        Diff::new(entry!(0x0096_a700, destroy::destroy_0096a700(Ptr, u32) -> Ptr)).family(&AI),
        0x0096_a730,
    );
    check_destroy(
        Diff::new(entry!(0x0096_a780, destroy::destroy_0096a780(Ptr, u32) -> Ptr)).family(&AI),
        0x0096_a750,
    );
    check_destroy(
        Diff::new(entry!(0x0096_af60, destroy::destroy_0096af60(Ptr, u32) -> Ptr)).family(&AI),
        0x0096_ad00,
    );
    check_destroy(
        Diff::new(entry!(0x0096_af90, destroy::destroy_0096af90(Ptr, u32) -> Ptr)).family(&AI),
        0x0096_a930,
    );
    check_destroy(
        Diff::new(entry!(0x0097_8f40, destroy::destroy_00978f40(Ptr, u32) -> Ptr)).family(&AI),
        0x0097_8f70,
    );
    check_destroy(
        Diff::new(entry!(0x0097_ab00, destroy::destroy_0097ab00(Ptr, u32) -> Ptr)).family(&AI),
        0x0097_9c80,
    );
    check_destroy(
        Diff::new(entry!(0x0097_d740, destroy::destroy_0097d740(Ptr, u32) -> Ptr)).family(&AI),
        0x0097_d770,
    );
    check_destroy(
        Diff::new(entry!(0x0097_d960, destroy::destroy_0097d960(Ptr, u32) -> Ptr)).family(&AI),
        0x0099_7aa0,
    );
    check_destroy(Diff::new(entry!(0x0097_e460, destroy::combat_planner_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&AI), 0x0097_e3e0);
    check_destroy(
        Diff::new(entry!(0x0097_fc40, destroy::destroy_0097fc40(Ptr, u32) -> Ptr)).family(&AI),
        0x0099_3f70,
    );
    check_destroy(Diff::new(entry!(0x0098_25b0, destroy::bs_simple_array_combat_procedure_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&AI), 0x0098_2460);
    check_destroy(Diff::new(entry!(0x0098_25e0, destroy::a_star_search_combat_plan_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&AI), 0x0098_2530);
    check_destroy(Diff::new(entry!(0x0098_3100, destroy::combat_cover_map_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&AI), 0x0098_3130);
    check_destroy(
        Diff::new(entry!(0x0098_3250, destroy::destroy_00983250(Ptr, u32) -> Ptr)).family(&AI),
        0x0098_2d10,
    );
    check_destroy(
        Diff::new(
            entry!(0x0098_36a0, destroy::ni_t_map_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        )
        .family(&AI),
        0x0098_3820,
    );
    check_destroy(Diff::new(entry!(0x0098_38b0, destroy::bs_simple_array_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&AI), 0x0098_3700);
    check_destroy(
        Diff::new(
            entry!(0x0098_38e0, destroy::ni_t_map_base_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        )
        .family(&AI),
        0x0098_3880,
    );
    check_destroy(
        Diff::new(entry!(0x0098_4af0, destroy::destroy_00984af0(Ptr, u32) -> Ptr)).family(&AI),
        0x0098_4290,
    );
    check_destroy(
        Diff::new(entry!(0x0099_1050, destroy::destroy_00991050(Ptr, u32) -> Ptr)).family(&AI),
        0x0099_1150,
    );
    check_destroy(
        Diff::new(entry!(0x0099_14d0, destroy::destroy_009914d0(Ptr, u32) -> Ptr)).family(&AI),
        0x0098_5f90,
    );
    check_destroy(Diff::new(entry!(0x0099_3850, destroy::ni_t_map_actor_int64_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&AI), 0x0099_3b60);
    check_destroy(
        Diff::new(entry!(0x0099_3c40, destroy::destroy_00993c40(Ptr, u32) -> Ptr)).family(&AI),
        0x0099_3880,
    );
}

#[test]
fn destroy_from_00993c70() {
    check_destroy(
        Diff::new(entry!(0x0099_3c70, destroy::destroy_00993c70(Ptr, u32) -> Ptr)).family(&AI),
        0x0099_1130,
    );
    check_destroy(Diff::new(entry!(0x0099_3ca0, destroy::ni_t_map_base_actor_int64_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&AI), 0x0099_3bc0);
    check_destroy(Diff::new(entry!(0x009a_3ec0, destroy::combat_target_map_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&AI), 0x009a_3ef0);
    check_destroy(
        Diff::new(entry!(0x009a_3fb0, destroy::destroy_009a3fb0(Ptr, u32) -> Ptr)).family(&AI),
        0x009a_3db0,
    );
    check_destroy(Diff::new(entry!(0x009a_42c0, destroy::ni_tmap_actor_combat_target_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&AI), 0x009a_4420);
    check_destroy(Diff::new(entry!(0x009a_44b0, destroy::ni_tmap_base_actor_combat_target_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&AI), 0x009a_4480);
    check_destroy(
        Diff::new(entry!(0x009a_c1d0, destroy::destroy_009ac1d0(Ptr, u32) -> Ptr)).family(&AI),
        0x009a_c5a0,
    );
    check_destroy(
        Diff::new(entry!(0x009a_c910, destroy::destroy_009ac910(Ptr, u32) -> Ptr)).family(&AI),
        0x009a_c940,
    );
    check_destroy(
        Diff::new(entry!(0x009a_e250, destroy::destroy_009ae250(Ptr, u32) -> Ptr)).family(&AI),
        0x00cb_c920,
    );
    check_destroy(Diff::new(entry!(0x009b_79f0, destroy::bs_simple_array_body_part_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&AI), 0x009b_7970);
    check_destroy(Diff::new(entry!(0x009b_a520, destroy::bhk_hinge_constraint_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&AI), 0x00cb_d970);
    check_destroy(
        Diff::new(entry!(0x009c_a710, destroy::destroy_009ca710(Ptr, u32) -> Ptr)).family(&AI),
        0x009c_a740,
    );
    check_destroy(
        Diff::new(entry!(0x009c_aeb0, destroy::destroy_009caeb0(Ptr, u32) -> Ptr)).family(&AI),
        0x009c_afa0,
    );
    check_destroy(
        Diff::new(entry!(0x009d_5b10, destroy::destroy_009d5b10(Ptr, u32) -> Ptr)).family(&AI),
        0x009d_5b40,
    );
    check_destroy(
        Diff::new(entry!(0x009d_8c10, destroy::destroy_009d8c10(Ptr, u32) -> Ptr)).family(&AI),
        0x009d_8c40,
    );
    check_destroy(
        Diff::new(entry!(0x009d_a770, destroy::destroy_009da770(Ptr, u32) -> Ptr)).family(&AI),
        0x009d_a7a0,
    );
    check_destroy(
        Diff::new(entry!(0x009d_aa60, destroy::destroy_009daa60(Ptr, u32) -> Ptr)).family(&AI),
        0x009d_aa90,
    );
    check_destroy(Diff::new(entry!(0x009d_fe10, destroy::actor_path_handler_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&AI), 0x009d_fed0);
    check_destroy(Diff::new(entry!(0x009e_0160, destroy::detailed_actor_path_handler_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&AI), 0x009e_03e0);
    check_destroy(
        Diff::new(entry!(0x009e_9be0, destroy::destroy_009e9be0(Ptr, u32) -> Ptr)).family(&AI),
        0x009e_9c10,
    );
    check_destroy(
        Diff::new(entry!(0x009e_9c60, destroy::destroy_009e9c60(Ptr, u32) -> Ptr)).family(&AI),
        0x009e_9c30,
    );
    check_destroy(
        Diff::new(
            entry!(0x009e_9e00, destroy::player_mover_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        )
        .family(&AI),
        0x009e_9e30,
    );
    check_destroy(Diff::new(entry!(0x009e_a740, destroy::virtual_actor_path_handler_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&AI), 0x009e_a7c0);
    check_destroy(
        Diff::new(entry!(0x009e_c640, destroy::destroy_009ec640(Ptr, u32) -> Ptr)).family(&AI),
        0x009e_c700,
    );
}

#[test]
fn destroy_from_009ed0a0() {
    check_destroy(
        Diff::new(entry!(0x009e_d0a0, destroy::destroy_009ed0a0(Ptr, u32) -> Ptr)).family(&AI),
        0x009e_d330,
    );
    check_destroy(
        Diff::new(entry!(0x009e_dd50, destroy::destroy_009edd50(Ptr, u32) -> Ptr)).family(&AI),
        0x009e_df40,
    );
    check_destroy(Diff::new(entry!(0x009f_0980, destroy::escort_actor_package_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&AI), 0x009f_09b0);
    check_destroy(
        Diff::new(entry!(0x009f_1090, destroy::destroy_009f1090(Ptr, u32) -> Ptr)).family(&AI),
        0x009f_10c0,
    );
    check_destroy(Diff::new(entry!(0x009f_2800, destroy::guard_actor_package_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&AI), 0x009f_2830);
    check_destroy(Diff::new(entry!(0x009f_2a40, destroy::patrol_actor_package_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&AI), 0x009f_2a70);
    check_destroy(Diff::new(entry!(0x009f_3a40, destroy::sand_box_actor_package_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&AI), 0x009f_3a70);
    check_destroy(Diff::new(entry!(0x009f_6430, destroy::bs_simple_array_sand_box_choice_list_item_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&AI), 0x009f_61e0);
    check_destroy(
        Diff::new(entry!(0x009f_6680, destroy::destroy_009f6680(Ptr, u32) -> Ptr)).family(&AI),
        0x009f_67b0,
    );
    check_destroy(
        Diff::new(entry!(0x009f_73e0, destroy::destroy_009f73e0(Ptr, u32) -> Ptr)).family(&AI),
        0x009f_7410,
    );
    check_destroy(Diff::new(entry!(0x009f_8db0, destroy::bs_simple_array_spectator_threat_info_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&AI), 0x009f_8b10);
    check_destroy(
        Diff::new(entry!(0x009f_9180, destroy::destroy_009f9180(Ptr, u32) -> Ptr)).family(&AI),
        0x009f_6c90,
    );
    check_destroy(
        Diff::new(entry!(0x009f_9220, destroy::destroy_009f9220(Ptr, u32) -> Ptr)).family(&AI),
        0x009f_9450,
    );
}
