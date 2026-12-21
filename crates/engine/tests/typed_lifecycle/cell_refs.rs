use super::*;
use engine_typed::cell_refs::{lifecycle, CELL_REFS};

#[test]
fn callbacks_from_004354a0() {
    Diff::new(entry!(
        0x0043_54a0,
        lifecycle::extradataobjects_destruct(Ptr)
    ))
    .with_method(&[Object(4)], &[], &[0x0040_ecb0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0043_55f0,
        lifecycle::extradataobjects_destruct_2(Ptr)
    ))
    .with_method(&[Object(0x10)], &[], &[0x0040_1030, 0x0040_ecb0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0043_5b20,
        lifecycle::extradataobjects_release(Ptr)
    ))
    .family(&CELL_REFS)
    .with_method(&[Object(4)], &[], &[0x0040_1030], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0043_5ef0,
        lifecycle::extradataobjects_destruct_3(Ptr)
    ))
    .with_method(&[Object(0x10)], &[], &[0x0040_ecb0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0043_5f80,
        lifecycle::extradataobjects_destruct_4(Ptr)
    ))
    .with_method(&[Object(4)], &[], &[0x0040_ecb0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0043_6bb0,
        lifecycle::extradataobjects_destruct_5(Ptr)
    ))
    .with_method(&[Object(4)], &[], &[0x0040_ecb0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0043_77f0,
        lifecycle::extradataobjects_destruct_6(Ptr)
    ))
    .with_method(&[Object(0x10)], &[], &[0x0043_8720, 0x0040_ecb0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0043_7a90,
        lifecycle::extradataobjects_destruct_7(Ptr)
    ))
    .with_method(&[Object(4)], &[], &[0x0040_ecb0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0043_8230,
        lifecycle::extradataobjects_update_ni_pointer_assign(Ptr, u32)
    ))
    .family(&CELL_REFS)
    .with_method(&[Object(0x64), Word], &[], &[0x0066_b0d0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0043_9fd0,
        lifecycle::ni_property_pointer_list_add_head(Ptr, Ptr)
    ))
    .family(&CELL_REFS)
    .with_values(
        &[Word, Word],
        &[],
        &[0x0049_fa80, 0x006e_5cc0, 0x0049_fa20],
        false,
        ADDRESSES,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0043_aa40,
        lifecycle::door_teleport_data_save_game_ov2(Ptr, Ptr)
    ))
    .family(&CELL_REFS)
    .with_method(
        &[Object(0x20), Word],
        &[],
        &[0x0086_5e50, 0x0086_5df0],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0043_aaa0,
        lifecycle::door_teleport_data_load_game_ov2(Ptr, Ptr)
    ))
    .family(&CELL_REFS)
    .with_method(
        &[Object(0x20), Word],
        &[],
        &[0x0086_4980, 0x0086_48e0],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0043_c3d0, lifecycle::modelloader_test_test_flag_bit_2(Ptr) -> bool))
        .with_method(&[Object(0x38)], &[], &[0x0044_ae50], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_c630, lifecycle::modelloader_test_test_flag_bit_4(Ptr) -> bool))
        .with_method(&[Object(0x38)], &[], &[0x0044_ae90], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_caf0, lifecycle::modelloader_test_test_flag_bit_4_2(Ptr) -> bool))
        .with_method(&[Object(0x40)], &[], &[0x0044_ae90], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_cf40, lifecycle::modelloader_test_test_flag_bit_1(Ptr) -> bool))
        .with_method(&[Object(0x40)], &[], &[0x0044_ae10], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_cf90, lifecycle::modelloader_test_test_flag_bit_10(Ptr) -> bool))
        .with_method(&[Object(0x40)], &[], &[0x0044_af60], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_cfb0, lifecycle::modelloader_test_test_flag_bit_20(Ptr) -> bool))
        .with_method(&[Object(0x40)], &[], &[0x0044_afa0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_d490, lifecycle::modelloader_test_test_flag_bit_2_2(Ptr) -> bool))
        .with_method(&[Object(0x40)], &[], &[0x0044_ae50], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_d4b0, lifecycle::modelloader_test_test_flag_bit_8(Ptr) -> bool))
        .with_method(&[Object(0x40)], &[], &[0x0044_af20], false)
        .run()
        .assert_same();
}

#[test]
fn callbacks_from_0043dc10() {
    Diff::new(entry!(0x0043_dc10, lifecycle::modelloader_query_interlocked_increment(Ptr) -> u32))
        .family(&CELL_REFS)
        .with_method(&[Word], &[], &[0x0040_b460], false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0043_dc30, lifecycle::modelloader_query_interlocked_increment_2(Ptr) -> u32),
    )
    .family(&CELL_REFS)
    .with_method(&[Word], &[], &[0x0040_b460], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0043_e530, lifecycle::modelloader_test_test_flag_bit_1_2(Ptr) -> bool))
        .with_method(&[Object(0x38)], &[], &[0x0044_ae10], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_eed0, lifecycle::queued_head_get_description(Ptr, u32, u32) -> bool))
        .with_method(
            &[Object(0x2c), Word, Word],
            &[],
            &[0x0040_8da0, 0x0040_6d00],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_fab0, lifecycle::modelloader_test_test_flag_bit_1_3(Ptr) -> bool))
        .with_method(&[Object(0x124)], &[], &[0x0044_ae10], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_fc10, lifecycle::queued_helmet_get_description(Ptr, u32, u32) -> bool))
        .family(&CELL_REFS)
        .with_method(&[Object(0x2c), Word, Word], &[], &[0x0040_6d00], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_0660, lifecycle::io_task_requeue(Ptr, u32)))
        .family(&CELL_REFS)
        .with_method(&[Word, Word], &[0x0120_2d98], &[0x00c3_df40], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0044_08d0,
        lifecycle::modelloader_invoke_background_clone_queue_add(Ptr, Ptr)
    ))
    .with_method(&[Object(0x2c), Word], &[], &[0x0044_2580], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0044_6f70,
        lifecycle::modelloader_invoke_clone_thread_call_first(Ptr)
    ))
    .with_method(&[Word], &[], &[0x0044_2600, 0x0044_2510], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0044_6ff0,
        lifecycle::modelloader_invoke_clone_thread_call_first_2(Ptr)
    ))
    .with_method(&[Word], &[], &[0x0044_2600, 0x0044_2530], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0044_adf0,
        lifecycle::ni_stream_save_binary_u32(Ptr, Ptr)
    ))
    .family(&CELL_REFS)
    .with_method(&[Word, Word], &[], &[0x008d_8b00, 0x0044_e0f0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0044_b010,
        lifecycle::modelloader_call_member_interlocked_increment(Ptr)
    ))
    .family(&CELL_REFS)
    .with_method(&[Object(0x10)], &[], &[0x0040_b460], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0044_b050,
        lifecycle::modelloader_call_member_interlocked_decrement(Ptr)
    ))
    .family(&CELL_REFS)
    .with_method(&[Object(0x10)], &[], &[0x0040_19a0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0044_b2a0,
        lifecycle::modelloader_call_member_interlocked_increment_2(Ptr)
    ))
    .family(&CELL_REFS)
    .with_method(&[Object(0x24)], &[], &[0x0040_b460], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0044_b2e0,
        lifecycle::modelloader_call_member_interlocked_decrement_2(Ptr)
    ))
    .family(&CELL_REFS)
    .with_method(&[Object(0x24)], &[], &[0x0040_19a0], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0044_f650, lifecycle::modelloader_destruct(Ptr)))
        .family(&CELL_REFS)
        .with_method(
            &[Object(0x110)],
            &[],
            &[0x0047_0470, 0x0046_ffb0, 0x0040_4c80],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0045_0b60,
        lifecycle::tes_invoke_listof_beds_and_chairs(Ptr)
    ))
    .family(&CELL_REFS)
    .with_method(&[Object(0x98)], &[], &[0x0047_0470], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0049_ed70,
        lifecycle::ni_stencil_property_destroy(Ptr)
    ))
    .family(&CELL_REFS)
    .with_method(&[Object(4)], &[], &[0x0043_92c0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0049_f560,
        lifecycle::bgsautowater_invoke_field_4(Ptr, u32)
    ))
    .family(&CELL_REFS)
    .with_method(&[Object(0xc), Word], &[], &[0x00ec_6f20], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0049_f670, lifecycle::bgsautowater_destruct(Ptr)))
        .family(&CELL_REFS)
        .with_method(&[Object(4)], &[], &[0x0049_faf0], false)
        .run()
        .assert_same();
}

#[test]
fn callbacks_from_004a2cf0() {
    Diff::new(entry!(
        0x004a_2cf0,
        lifecycle::bgsdecalmanager_destruct(Ptr)
    ))
    .family(&CELL_REFS)
    .with_method(&[Object(0x10)], &[], &[0x0066_b0d0, 0x0045_cec0], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x004a_4730, lifecycle::bgsdecalmanager_construct(Ptr, u32) -> Ptr))
        .family(&CELL_REFS)
        .family(&engine_typed::env::ENV)
        .family(&engine_typed::forms::FORMS)
        .with_method(&[Object(0x14), Word], &[], &[0x0040_1050], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x004a_47b0,
        lifecycle::bgsdecalmanager_destruct_2(Ptr)
    ))
    .family(&CELL_REFS)
    .with_method(&[Word], &[], &[0x004e_d900, 0x0048_3710], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x004a_aef0, lifecycle::model_loader_invoke(Ptr)))
        .with_method(&[Object(4)], &[], &[0x004a_fb80], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_af10, lifecycle::model_loader_invoke_2(Ptr)))
        .with_method(&[Object(4)], &[], &[0x004a_fba0], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x004a_dd70,
        lifecycle::bipedanim_call_member_field_9c(Ptr)
    ))
    .with_method(&[Object(0xa0)], &[], &[0x004a_fc80, 0x004a_fe50], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x004a_fb80,
        lifecycle::bipedanim_call_member_recursive_lock_enter(Ptr)
    ))
    .family(&CELL_REFS)
    .with_method(&[Object(0x24)], &[], &[0x0040_fbf0], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x004a_fba0, lifecycle::bipedanim_release(Ptr)))
        .family(&CELL_REFS)
        .with_method(&[Object(0x24)], &[], &[0x0040_fba0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_fc20, lifecycle::bipedanim_destruct_2(Ptr)))
        .family(&CELL_REFS)
        .with_method(&[Object(8)], &[], &[0x004b_0220], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_ffa0, lifecycle::bipedanim_destruct_3(Ptr)))
        .family(&CELL_REFS)
        .with_method(&[Object(4)], &[], &[0x0043_8af0, 0x004b_0000], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_00a0, lifecycle::bipedanim_destruct_4(Ptr)))
        .family(&CELL_REFS)
        .with_method(&[Object(4)], &[], &[0x0043_8af0, 0x004b_0100], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x004b_0130,
        lifecycle::ni_t_pointer_map_tes_object_refr_p_bool_delete_item(Ptr, Ptr)
    ))
    .family(&CELL_REFS)
    .with_method(&[Object(0x10), Object(0xc)], &[], &[0x0045_cee0], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x004d_9380, lifecycle::ragdolldata_clear(Ptr)))
        .family(&CELL_REFS)
        .with_method(&[Object(8)], &[], &[0x0040_1030], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_cce0, lifecycle::renderer_query_callee(Ptr) -> u16))
        .family(&CELL_REFS)
        .with_method(&[Object(0x454)], &[], &[0x0065_8930], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_d2a0, lifecycle::renderer_query_adl_free_slot(Ptr) -> u32))
        .with_method(&[Word], &[], &[0x004d_d270], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004e_ba20, lifecycle::image_space_effect_param_image_space_effect_param(u32) -> u32)).with_method(&[Object(0x18)], &[], &[0x004e_dc90, 0x004e_dcf0], false).run().assert_same();
    Diff::new(entry!(0x004e_bb70, lifecycle::ni_pointer_update_pointer_temp_construct(u32) -> u32))
        .family(&CELL_REFS)
        .with_method(&[Object(0x10)], &[], &[0x0063_3c90], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004e_d110, lifecycle::teswater_query_memory_copy(u32, u32) -> u32))
        .family(&CELL_REFS)
        .with_method(&[Word, Word], &[], &[0x00ec_44d0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004e_d780, lifecycle::teswater_query_setting_store_float(u32, f32) -> u32))
        .with_method(&[Word, Float], &[], &[0x004d_e290], true)
        .run()
        .assert_same();
    Diff::new(entry!(0x004e_d800, lifecycle::teswater_construct(u32, u32) -> u32))
        .with_method(&[Object(4), Word], &[], &[0x004e_db60], false)
        .run()
        .assert_same();
}

#[test]
fn callbacks_from_004edc90() {
    Diff::new(entry!(0x004e_dc90, lifecycle::teswater_construct_2(u32, u32, u32) -> u32))
        .family(&CELL_REFS)
        .with_method(&[Object(4), Word, Word], &[], &[0x004e_df70], false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x004e_dcf0, lifecycle::teswater_install_table_and_call(u32, u32, u32) -> u32),
    )
    .family(&CELL_REFS)
    .with_method(&[Object(4), Word, Word], &[], &[0x004e_dfe0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0052_7c70,
        lifecycle::exteriorcellloader_destruct(Ptr)
    ))
    .family(&CELL_REFS)
    .with_method(&[Object(0x20)], &[], &[0x0040_1030, 0x0044_0640], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0052_95c0, lifecycle::ni_object_destruct(Ptr)))
        .family(&CELL_REFS)
        .with_method(
            &[Object(0x14)],
            &[],
            &[0x0066_b0d0, 0x0045_cec0, 0x00a5_d3d0],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0053_a000, lifecycle::tesland_destruct(Ptr)))
        .family(&CELL_REFS)
        .with_method(&[Object(0x10)], &[], &[0x00aa_10f0, 0x00a7_b300], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0053_ca60, lifecycle::tesland_construct(Ptr) -> Ptr))
        .family(&CELL_REFS)
        .with_method(&[Word], &[], &[0x00b6_00e0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0054_0800, lifecycle::tesland_destruct_2(Ptr)))
        .family(&CELL_REFS)
        .with_method(&[Object(8)], &[], &[0x004e_de70], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0054_0a10, lifecycle::tesland_destruct_3(Ptr)))
        .family(&CELL_REFS)
        .with_method(&[Object(0xc)], &[], &[0x0043_8af0, 0x00aa_10f0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0054_1a60, lifecycle::nav_mesh_array_destruct(Ptr)))
        .family(&CELL_REFS)
        .with_method(&[Word], &[], &[0x0069_bca0, 0x0042_f830], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0054_6890, lifecycle::tesobjectcell_construct(Ptr, u32, u32) -> Ptr))
        .goes_by_address(&[0x0062_40d0])
        .family(&CELL_REFS)
        .with_method(&[Word, Word, Word], &[], &[0x0062_40d0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0054_ab60, lifecycle::tesobjectcell_destruct(Ptr)))
        .family(&CELL_REFS)
        .with_method(&[Object(0x24)], &[], &[0x0045_cec0, 0x0044_0640], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0054_b800, lifecycle::tesobjectcell_clear(Ptr)))
        .family(&CELL_REFS)
        .with_method(&[Object(0xbc)], &[], &[0x0047_6ae0], true)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0055_45f0,
        lifecycle::tesobjectcell_destruct_2(Ptr)
    ))
    .with_method(&[Object(0x10)], &[], &[0x004e_e840, 0x0055_4650], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0055_9460,
        lifecycle::tesobjectcell_destruct_3(Ptr)
    ))
    .family(&CELL_REFS)
    .with_method(&[Object(8)], &[], &[0x004e_de70], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0055_9780, lifecycle::bs_scrap_map_new_item(Ptr) -> Ptr))
        .family(&CELL_REFS)
        .with_method(&[Object(0x18)], &[0x010a_2720], &[0x00aa_54a0], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0055_97a0,
        lifecycle::bs_scrap_map_delete_item(Ptr, Ptr)
    ))
    .family(&CELL_REFS)
    .with_method(&[Object(0x18), Object(0xc)], &[], &[0x00aa_5610], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0055_9c90,
        lifecycle::tesobjectcell_release(Ptr, Ptr)
    ))
    .family(&CELL_REFS)
    .with_method(&[Object(0xc), Object(0xc)], &[], &[0x006b_8310], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0055_9df0,
        lifecycle::tesobjectcell_destruct_4(Ptr)
    ))
    .family(&CELL_REFS)
    .with_method(&[Object(0xc)], &[], &[0x0043_8af0, 0x00aa_10f0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0055_9ff0,
        lifecycle::tesobjectcell_destruct_5(Ptr)
    ))
    .family(&CELL_REFS)
    .with_method(&[Object(0xc)], &[], &[0x0043_8af0, 0x00aa_10f0], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0055_a220, lifecycle::tesobjectcell_construct_7(Ptr) -> Ptr))
        .family(&CELL_REFS)
        .with_method(&[Word], &[], &[0x0055_a270], false)
        .run()
        .assert_same();
}

#[test]
fn callbacks_from_00569280() {
    Diff::new(entry!(
        0x0056_9280,
        lifecycle::tesobjectrefr_invoke_lock_set_locked(Ptr)
    ))
    .family(&CELL_REFS)
    .with_method(&[Object(0x10)], &[], &[0x0043_0a90], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0056_df00, lifecycle::tesobjectrefr_query(Ptr) -> Ptr))
        .family(&CELL_REFS)
        .with_method(&[Word], &[], &[0x0062_1990], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0056_e090, lifecycle::tesobjectrefr_query_2(Ptr) -> Ptr))
        .with_method(&[Word], &[], &[0x0056_e0b0], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0056_e140,
        lifecycle::tesobjectrefr_update_field_10(Ptr)
    ))
    .family(&CELL_REFS)
    .with_method(&[Object(0x2c)], &[], &[0x004b_4fc0], true)
    .run()
    .assert_same();
    Diff::new(entry!(0x0056_e2a0, lifecycle::tesobjectrefr_query_field_10(Ptr) -> Ptr))
        .family(&CELL_REFS)
        .with_method(&[Object(0x24)], &[], &[0x004b_4fa0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0056_e900, lifecycle::tesobjectrefr_query_3(Ptr) -> Ptr))
        .family(&CELL_REFS)
        .with_method(&[Word], &[], &[0x004b_5020], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0057_70e0, lifecycle::tesobjectrefr_query_in_order(Ptr, u32, u32) -> u32))
        .family(&CELL_REFS)
        .with_method(&[Word, Word, Word], &[], &[0x004b_4cf0, 0x0056_0d30], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0057_b1d0,
        lifecycle::tesobjectrefr_update_field_53c(Ptr, f32)
    ))
    .family(&CELL_REFS)
    .with_method(&[Object(0x540), Float], &[], &[0x004a_3e90], true)
    .run()
    .assert_same();
    Diff::new(entry!(0x0057_c2a0, lifecycle::tesobjectrefr_query_field_14(Ptr) -> Ptr))
        .family(&CELL_REFS)
        .with_method(&[Object(0x1c)], &[], &[0x0063_3c90], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0057_c3a0, lifecycle::ni_pointer_destruct(Ptr)))
        .family(&CELL_REFS)
        .with_method(&[Object(0x1c)], &[], &[0x0045_cec0], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0057_c530,
        lifecycle::tesobjectrefr_invoke_in_order(Ptr)
    ))
    .with_method(&[Word], &[], &[0x0057_caf0, 0x0048_3710], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0057_c590,
        lifecycle::ni_t_pointer_list_base_add_tail(Ptr, u32)
    ))
    .with_values(
        &[Word, Word],
        &[],
        &[0x0049_fa80, 0x006e_5cc0, 0x0055_9a70],
        false,
        ADDRESSES,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0057_c780, lifecycle::tesobjectrefr_destruct(Ptr)))
        .with_method(&[Object(4)], &[], &[0x0043_8af0, 0x0055_96a0], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0057_c930,
        lifecycle::tesobjectrefr_destruct_2(Ptr)
    ))
    .family(&CELL_REFS)
    .with_method(&[Object(0xc)], &[], &[0x0043_8af0, 0x00aa_10f0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0057_ca30,
        lifecycle::tesobjectrefr_destruct_3(Ptr)
    ))
    .family(&CELL_REFS)
    .with_method(&[Object(0xc)], &[], &[0x0043_8af0, 0x00aa_10f0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0086_d490,
        lifecycle::tes_object_refr_set_angle_on_reference(Ptr, Ptr)
    ))
    .with_method(&[Word, Object(0xc)], &[], &[0x0057_5700], false)
    .run()
    .assert_same();
}

#[test]
fn construction_from_00439260() {
    Diff::new(entry!(0x0043_9260, lifecycle::ni_property_construct(Ptr) -> Ptr))
        .family(&CELL_REFS)
        .with_method(&[Object(4)], &[], &[0x00a5_c200], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_db30, lifecycle::modelloader_construct(Ptr, Ptr, Ptr, u32) -> Ptr))
        .family(&CELL_REFS)
        .with_method(
            &[Object(0x30), Word, Word, Word],
            &[],
            &[0x00c3_c590],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_69c0, lifecycle::modelloader_construct_2(Ptr, Ptr, u32) -> Ptr))
        .family(&CELL_REFS)
        .with_method(&[Object(0x34), Word, Word], &[], &[0x00c3_c590], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_9f50, lifecycle::modelloader_construct_3(Ptr, u32, u32, u32) -> Ptr))
        .family(&CELL_REFS)
        .with_method(&[Object(4), Word, Word, Word], &[], &[0x0044_c040], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_9fa0, lifecycle::modelloader_construct_4(Ptr, u32, u32, u32) -> Ptr))
        .family(&CELL_REFS)
        .with_method(&[Object(4), Word, Word, Word], &[], &[0x0044_c270], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_a100, lifecycle::modelloader_construct_5(Ptr, u32, u32, u32) -> Ptr))
        .family(&CELL_REFS)
        .with_method(&[Object(4), Word, Word, Word], &[], &[0x0044_c920], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_f700, lifecycle::modelloader_construct_6(Ptr) -> Ptr))
        .family(&CELL_REFS)
        .with_method(&[Object(0x110)], &[], &[0x0040_4d00, 0x0096_a2d0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0045_05f0, lifecycle::ni_node_construct(Ptr) -> Ptr))
        .family(&CELL_REFS)
        .with_method(&[Object(4)], &[], &[0x00a5_ecb0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_0eb0, lifecycle::ni_pointer_construct(Ptr, u32) -> Ptr))
        .family(&CELL_REFS)
        .with_method(
            &[Object(0xc8), Word],
            &[],
            &[0x00a6_9400, 0x0063_3c90],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_fb20, lifecycle::bipedanim_destruct(Ptr, u32) -> Ptr))
        .with_method(&[Object(4), Word], &[], &[0x004a_ff30], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_fb50, lifecycle::bipedanim_construct(Ptr, u32) -> Ptr))
        .with_method(&[Object(4), Word], &[], &[0x004b_0030], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0052_7c00, lifecycle::exteriorcellloader_construct(Ptr, Ptr, Ptr) -> Ptr))
        .with_method(&[Object(0x20), Word, Word], &[], &[0x0044_0540], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0052_8c70, lifecycle::exteriorcellloader_construct_2(Ptr) -> Ptr))
        .family(&CELL_REFS)
        .with_method(&[Object(0x10)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0054_0720, lifecycle::tesland_construct_2(Ptr) -> Ptr))
        .family(&CELL_REFS)
        .with_method(&[Object(0xc)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0054_aa80, lifecycle::check_within_multi_bound_task_check_within_multi_bound_task(Ptr, Ptr, u32) -> Ptr)).with_method(&[Object(0x28), Word, Word], &[], &[0x0044_0540, 0x0063_3c90, 0x0056_9920, 0x0066_b0d0], false).run().assert_same();
    Diff::new(entry!(0x0054_acf0, lifecycle::tesobjectcell_initialize(Ptr) -> Ptr))
        .family(&CELL_REFS)
        .with_method(&[Object(0xc)], &[], &[0x0063_3c90], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0054_ad60, lifecycle::tesobjectcell_initialize_2(Ptr, u32) -> Ptr))
        .family(&CELL_REFS)
        .with_method(&[Object(0xc), Object(5)], &[], &[0x00fd_f0b4], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0054_adb0, lifecycle::tesobjectcell_copy_construct(Ptr, Ptr) -> Ptr))
        .family(&CELL_REFS)
        .with_method(&[Object(0xc), Object(0xc)], &[], &[0x0055_9a40], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0055_4590, lifecycle::tesobjectcell_construct_2(Ptr) -> Ptr))
        .family(&CELL_REFS)
        .with_method(&[Object(4)], &[], &[0x00c7_4760], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0055_8d40, lifecycle::tesobjectcell_construct_3(Ptr, u32) -> Ptr))
        .with_method(&[Object(4), Word], &[], &[0x0055_8eb0], false)
        .run()
        .assert_same();
}

#[test]
fn construction_from_00558d70() {
    Diff::new(entry!(0x0055_8d70, lifecycle::tesobjectcell_construct_4(Ptr, u32) -> Ptr))
        .with_method(&[Object(4), Word], &[], &[0x0055_8fb0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0055_8da0, lifecycle::tesobjectcell_construct_5(Ptr, u32) -> Ptr))
        .with_method(&[Object(4), Word], &[], &[0x0055_90b0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0055_9900, lifecycle::tesobjectcell_initialize_3(Ptr, Ptr) -> Ptr))
        .family(&CELL_REFS)
        .with_method(&[Object(0xc), Object(0xc)], &[], &[0x006e_5cc0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0055_a0c0, lifecycle::tesobjectcell_construct_6(Ptr, u32) -> Ptr))
        .family(&CELL_REFS)
        .with_method(&[Object(0xc), Word], &[], &[0x0063_3c90], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0055_ebf0, lifecycle::tesobjectrefr_construct(Ptr) -> Ptr))
        .family(&CELL_REFS)
        .with_method(&[Object(0x14)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0057_a870, lifecycle::tesobjectrefr_construct_2(Ptr, u32) -> Ptr))
        .with_method(&[Object(0x10), Word], &[], &[0x0040_ec80], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0057_a960, lifecycle::tesobjectrefr_construct_3(Ptr) -> Ptr))
        .with_method(&[Object(0xc)], &[], &[0x0057_a9d0, 0x0057_c700], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0057_bd10, lifecycle::tesobjectrefr_initialize_field_4(Ptr, u32) -> Ptr))
        .family(&CELL_REFS)
        .with_method(&[Object(0xc), Word], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0057_c440, lifecycle::tesobjectrefr_construct_4(Ptr, u32) -> Ptr))
        .with_method(&[Object(4), Word], &[], &[0x0055_9b40], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0057_c700, lifecycle::ni_t_primitive_array_construct(Ptr, u32, u32) -> Ptr))
        .with_method(&[Object(4), Word, Word], &[], &[0x0057_cb70], false)
        .run()
        .assert_same();
}

#[test]
fn fields_from_00439280() {
    Diff::new(entry!(0x0043_9280, lifecycle::ni_property_get_rtti(Ptr) -> Ptr))
        .family(&CELL_REFS)
        .with_method(&[Word], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_92e0, lifecycle::ni_alpha_property_get_rtti(Ptr) -> Ptr))
        .family(&CELL_REFS)
        .with_method(&[Word], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0043_e990,
        lifecycle::modelloader_set_i_post_processing_child_count(Ptr)
    ))
    .family(&CELL_REFS)
    .with_method(&[Object(0x30)], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0045_0620, lifecycle::bs_temp_node_manager_get_rtti(Ptr) -> Ptr))
        .family(&CELL_REFS)
        .with_method(&[Word], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0049_ed30, lifecycle::ni_stencil_property_get_rtti(Ptr) -> Ptr))
        .family(&CELL_REFS)
        .with_method(&[Word], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x004a_3b50,
        lifecycle::bgsdecalmanager_set_field_4(Ptr)
    ))
    .family(&CELL_REFS)
    .with_method(&[Object(8)], &[], &[], true)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x004a_3fb0,
        lifecycle::clear_p_all_collector(Ptr, Ptr)
    ))
    .family(&CELL_REFS)
    .with_method(&[Object(0xac), Word], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x004a_f880, lifecycle::bipedanim_set_field_43(Ptr)))
        .family(&CELL_REFS)
        .with_method(&[Object(0x47)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0053_a070,
        lifecycle::tesland_initialize_field_10(Ptr, u32, u32)
    ))
    .family(&CELL_REFS)
    .with_method(&[Object(0x14), Word, Word], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0055_e1d0,
        lifecycle::tesobjectrefr_set_field_a8(Ptr)
    ))
    .family(&CELL_REFS)
    .with_method(&[Object(0xac)], &[], &[], false)
    .run()
    .assert_same();
}

#[test]
fn globals_from_00539fc0() {
    Diff::new(entry!(0x0053_9fc0, lifecycle::ni_binary_extra_data_get_rtti() -> Ptr))
        .family(&CELL_REFS)
        .with_method(&[], &[], &[], false)
        .run()
        .assert_same();
}
