use super::FieldDiff;
use engine_core::typed::diff::Diff;
use engine_core::{entry, Ptr};
use engine_typed::cell_refs::{fields, CELL_REFS};

#[test]
fn global_from_00435dd0() {
    Diff::new(entry!(0x0043_5dd0, fields::extradataobjects_read_hit_clock() -> f32))
        .family(&CELL_REFS)
        .with_global(0, 0x011f_1bf0, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_bce0, fields::modelloader_read_message_sink_1() -> bool))
        .family(&CELL_REFS)
        .with_global(0, 0x011f_6388, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_bd00, fields::modelloader_read_message_sink_2() -> u32))
        .family(&CELL_REFS)
        .with_global(0, 0x011f_6388, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_c4b0, fields::modelloader_read_default_texture_setting() -> u32))
        .family(&CELL_REFS)
        .with_global(0, 0x011f_4748, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_8a80, fields::modelloader_read_addon_node_name() -> u32))
        .family(&CELL_REFS)
        .with_global(0, 0x0120_2ddc, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0044_ada0,
        fields::modelloader_write_task_manager_flag(u8)
    ))
    .family(&CELL_REFS)
    .with_global(1, 0x0120_2df0, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0045_0430, fields::tes_write_global_u32_1(u32)))
        .family(&CELL_REFS)
        .with_global(1, 0x011f_4300, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0045_0440, fields::tes_write_global_u8_1(u8)))
        .family(&CELL_REFS)
        .with_global(1, 0x0120_2d62, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0045_0450, fields::tes_write_global_u32_2(u32)))
        .family(&CELL_REFS)
        .with_global(1, 0x0126_77b8, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0045_0460, fields::tes_write_global_f32_1(f32)))
        .family(&CELL_REFS)
        .with_global(1, 0x011a_fe70, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x0045_0490, fields::tes_write_global_u8_2(u8)))
        .family(&CELL_REFS)
        .with_global(1, 0x011a_fe59, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0045_04a0, fields::tes_write_global_f32_2(f32)))
        .family(&CELL_REFS)
        .with_global(1, 0x0126_77c0, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x0045_04b0, fields::tes_write_global_f32_3(f32)))
        .family(&CELL_REFS)
        .with_global(1, 0x0126_77bc, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x0045_04c0, fields::tes_write_global_f32_4(f32)))
        .family(&CELL_REFS)
        .with_global(1, 0x011a_fe74, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x0045_04d0, fields::tes_write_global_f32_5(f32)))
        .family(&CELL_REFS)
        .with_global(1, 0x011a_fe78, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x0045_04e0, fields::tes_write_global_u32_3(u32)))
        .family(&CELL_REFS)
        .with_global(1, 0x011a_fe7c, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0045_0510, fields::tes_write_global_f32_6(f32)))
        .family(&CELL_REFS)
        .with_global(1, 0x011a_d7e4, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x0045_0520, fields::tes_write_global_f32_7(f32)))
        .family(&CELL_REFS)
        .with_global(1, 0x011a_d7e8, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x0045_0530, fields::tes_write_global_f32_8(f32)))
        .family(&CELL_REFS)
        .with_global(1, 0x011a_d7ec, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x0045_0540, fields::tes_write_global_f32_9(f32)))
        .family(&CELL_REFS)
        .with_global(1, 0x011a_d7f0, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x0045_0550, fields::tes_write_global_f32_10(f32)))
        .family(&CELL_REFS)
        .with_global(1, 0x011a_d7f4, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x0045_0560, fields::tes_write_global_u8_3(u8)))
        .family(&CELL_REFS)
        .with_global(1, 0x011f_4460, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0045_05d0, fields::tes_write_global_u32_4(u32)))
        .family(&CELL_REFS)
        .with_global(1, 0x0126_7b68, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0045_05e0, fields::tes_write_global_u32_5(u32)))
        .family(&CELL_REFS)
        .with_global(1, 0x0126_7b64, false)
        .run()
        .assert_same();
}

#[test]
fn global_from_00450670() {
    Diff::new(entry!(0x0045_0670, fields::tes_write_global_f32_11(f32)))
        .family(&CELL_REFS)
        .with_global(1, 0x011b_0128, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x0045_0680, fields::tes_write_global_f32_12(f32)))
        .family(&CELL_REFS)
        .with_global(1, 0x011b_0150, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x0045_0690, fields::tes_write_global_f32_13(f32)))
        .family(&CELL_REFS)
        .with_global(1, 0x0126_7bc0, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x0045_06a0, fields::tes_write_global_u32_6(u32)))
        .family(&CELL_REFS)
        .with_global(1, 0x0120_2e08, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0045_1520, fields::tes_write_grid_flag_1(u8)))
        .family(&CELL_REFS)
        .with_global(1, 0x0118_9184, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0045_1590, fields::tes_write_grid_flag_2(u8)))
        .family(&CELL_REFS)
        .with_global(1, 0x011a_d86c, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_0ea0, fields::bgsdecalmanager_read_texture_manager() -> u32))
        .family(&CELL_REFS)
        .with_global(0, 0x011f_91a8, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_2c60, fields::bgsdecalmanager_read_skin_node_value() -> u32))
        .family(&CELL_REFS)
        .with_global(0, 0x011c_61d0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_b220, fields::bipedanim_read_extra_data_key() -> Ptr))
        .family(&CELL_REFS)
        .with_global(0, 0x011c_61e4, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_d1b0, fields::bipedanim_read_clone_copy_type() -> u32))
        .family(&CELL_REFS)
        .with_global(0, 0x011f_4300, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_d1c0, fields::bipedanim_read_clone_append_char() -> u8))
        .family(&CELL_REFS)
        .with_global(0, 0x011a_94a8, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_e780, fields::bipedanim_read_parent_node_key() -> Ptr))
        .family(&CELL_REFS)
        .with_global(0, 0x011c_61e8, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_c010, fields::renderer_write_global_u8_1(u8)))
        .family(&CELL_REFS)
        .with_global(1, 0x011f_4508, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_c040, fields::renderer_read_direct3d_object() -> u32))
        .family(&CELL_REFS)
        .with_global(0, 0x0126_f0d8, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_c050, fields::renderer_write_global_u8_2(u8)))
        .family(&CELL_REFS)
        .with_global(1, 0x011a_9594, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_c090, fields::renderer_write_refraction(u8)))
        .family(&CELL_REFS)
        .with_global(1, 0x011f_9180, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_c0a0, fields::renderer_read_refraction() -> u8))
        .family(&CELL_REFS)
        .with_global(0, 0x011f_9180, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_c0b0, fields::renderer_read_vendor() -> i32))
        .family(&CELL_REFS)
        .with_global(0, 0x011f_94b8, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x004d_c100,
        fields::renderer_write_actor_shadow_pair_result(u32)
    ))
    .family(&CELL_REFS)
    .with_global(1, 0x011f_916c, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x004d_c1e0, fields::renderer_read_render_window() -> u32))
        .family(&CELL_REFS)
        .with_global(0, 0x011c_6fbc, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_c1f0, fields::renderer_read_render_width() -> i32))
        .family(&CELL_REFS)
        .with_global(0, 0x0118_947c, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_c200, fields::renderer_read_render_height() -> i32))
        .family(&CELL_REFS)
        .with_global(0, 0x0118_9480, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_c220, fields::renderer_read_display_flags() -> u32))
        .family(&CELL_REFS)
        .with_global(0, 0x0118_9478, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_c230, fields::renderer_read_renderer_arg_1() -> u32))
        .family(&CELL_REFS)
        .with_global(0, 0x011c_70d4, false)
        .run()
        .assert_same();
}

#[test]
fn global_from_004dc240() {
    Diff::new(entry!(0x004d_c240, fields::renderer_read_renderer_arg_2() -> u32))
        .family(&CELL_REFS)
        .with_global(0, 0x011c_70d8, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_c250, fields::renderer_read_renderer_arg_3() -> u32))
        .family(&CELL_REFS)
        .with_global(0, 0x0118_9464, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_c260, fields::renderer_read_renderer_arg_4() -> u32))
        .family(&CELL_REFS)
        .with_global(0, 0x011c_70d0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_c270, fields::renderer_read_renderer_arg_5() -> u32))
        .family(&CELL_REFS)
        .with_global(0, 0x0118_9470, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_c280, fields::renderer_read_renderer_arg_6() -> u32))
        .family(&CELL_REFS)
        .with_global(0, 0x0118_9474, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_c290, fields::renderer_read_multisample_type() -> u32))
        .family(&CELL_REFS)
        .with_global(0, 0x011c_70cc, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_c2a0, fields::renderer_read_present_interval() -> u32))
        .family(&CELL_REFS)
        .with_global(0, 0x011c_6fb0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_cd80, fields::renderer_read_shader_manager_word_a() -> u32))
        .family(&CELL_REFS)
        .with_global(0, 0x0118_9468, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_cd90, fields::renderer_read_shader_manager_word_b() -> u32))
        .family(&CELL_REFS)
        .with_global(0, 0x0118_946c, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_e070, fields::renderer_read_eyefinity_flag() -> u8))
        .family(&CELL_REFS)
        .with_global(0, 0x011c_70ed, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_e0e0, fields::renderer_read_eyefinity_view_width() -> f32))
        .family(&CELL_REFS)
        .with_global(0, 0x0118_9494, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x004e_3c40, fields::teswater_read_water_flag() -> u8))
        .family(&CELL_REFS)
        .with_global(0, 0x011c_7a58, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004e_4680, fields::teswater_read_flush_object() -> u32))
        .family(&CELL_REFS)
        .with_global(0, 0x011f_fe44, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004e_69d0, fields::teswater_read_water_render_object() -> u32))
        .family(&CELL_REFS)
        .with_global(0, 0x011f_f370, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004e_6a60, fields::teswater_read_water_object() -> u32))
        .family(&CELL_REFS)
        .with_global(0, 0x011f_fff8, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004e_6a70, fields::teswater_read_water_fft_effect() -> u32))
        .family(&CELL_REFS)
        .with_global(0, 0x0120_006c, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0053_9f40, fields::tesland_read_extra_data_key() -> u32))
        .family(&CELL_REFS)
        .with_global(0, 0x011f_94bc, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0054_6a90, fields::tesobjectcell_read_owner_excluded_form() -> u32))
        .family(&CELL_REFS)
        .with_global(0, 0x011c_9520, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0055_2ba0, fields::tesobjectcell_read_render_singleton() -> u32))
        .family(&CELL_REFS)
        .with_global(0, 0x011d_6e2c, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0055_ac70, fields::tesobjectrefr_read_global_u32() -> u32))
        .family(&CELL_REFS)
        .with_global(0, 0x011d_ea24, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0057_43f0,
        fields::tesobjectrefr_write_global_u8_1()
    ))
    .family(&CELL_REFS)
    .with_global(0, 0x011d_d435, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0057_5c90,
        fields::tesobjectrefr_write_global_u8_2(u8)
    ))
    .family(&CELL_REFS)
    .with_global(1, 0x011c_7a58, false)
    .run()
    .assert_same();
}

#[test]
fn object_from_00437b90() {
    Diff::new(entry!(0x0043_7b90, fields::extradataobjects_test_u32_at_8(Ptr) -> bool))
        .family(&CELL_REFS)
        .with_object(1, 0, 8, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_b1d0, fields::modelloader_read_u32(Ptr) -> u32))
        .family(&CELL_REFS)
        .with_object(1, 0, 0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_c030, fields::modelloader_read_u32_at_1c8(Ptr) -> u32))
        .family(&CELL_REFS)
        .with_object(1, 0, 0x1c8, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_c470, fields::modelloader_read_u8_at_3(Ptr) -> u8))
        .family(&CELL_REFS)
        .with_object(1, 0, 3, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_f010, fields::modelloader_read_u32_at_2b0(Ptr) -> Ptr))
        .family(&CELL_REFS)
        .with_object(1, 0, 0x2b0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_1b00, fields::modelloader_test_bit_21_at_1c(Ptr) -> bool))
        .family(&CELL_REFS)
        .with_object(1, 0, 0x1c, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0044_2a80,
        fields::modelloader_write_u32_at_78(Ptr, u32)
    ))
    .family(&CELL_REFS)
    .with_object(2, 0, 0x78, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0044_4d20, fields::modelloader_test_bit_3_at_244(Ptr) -> bool))
        .family(&CELL_REFS)
        .with_object(1, 0, 0x244, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_8a20, fields::modelloader_test_bit_7_at_8(Ptr) -> bool))
        .family(&CELL_REFS)
        .with_object(1, 0, 8, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0044_b4b0,
        fields::modelloader_write_interfaced_class_vtable_1(Ptr)
    ))
    .family(&CELL_REFS)
    .with_object(1, 0, 0, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0044_d7f0, fields::modelloader_write_interfaced_class_vtable_2(Ptr) -> Ptr))
        .family(&CELL_REFS)
        .with_object(1, 0, 0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0045_0b40, fields::tes_write_u8_at_61d(Ptr, u8)))
        .family(&CELL_REFS)
        .with_object(2, 0, 0x61d, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0045_0fd0, fields::tes_read_u8_at_26(Ptr) -> u8))
        .family(&CELL_REFS)
        .with_object(1, 0, 0x26, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0045_16b0, fields::tes_data_handler_read_u8_at_61a(Ptr) -> u8))
        .family(&CELL_REFS)
        .with_object(1, 0, 0x61a, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0045_1cd0, fields::tes_read_u8_at_54(Ptr) -> u8))
        .family(&CELL_REFS)
        .with_object(1, 0, 0x54, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0045_2370, fields::tes_test_bit_24_at_8(Ptr) -> bool))
        .family(&CELL_REFS)
        .with_object(1, 0, 8, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_0350, fields::bgsdecalmanager_read_u8_at_2d(Ptr) -> u8))
        .family(&CELL_REFS)
        .with_object(1, 0, 0x2d, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_0d90, fields::bgsdecalmanager_read_f32_at_11c(Ptr) -> f32))
        .family(&CELL_REFS)
        .with_object(1, 0, 0x11c, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_0db0, fields::bgsdecalmanager_read_f32_at_120(Ptr) -> f32))
        .family(&CELL_REFS)
        .with_object(1, 0, 0x120, true)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x004a_1020,
        fields::bgsdecalmanager_write_u32_at_194(Ptr, u32)
    ))
    .family(&CELL_REFS)
    .with_object(2, 0, 0x194, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x004a_1040,
        fields::bgsdecalmanager_write_u32_at_19c(Ptr, u32)
    ))
    .family(&CELL_REFS)
    .with_object(2, 0, 0x19c, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x004a_3ae0,
        fields::bgsdecalmanager_write_collector_base_vtable(Ptr)
    ))
    .family(&CELL_REFS)
    .with_object(1, 0, 0, false)
    .run()
    .assert_same();
}

#[test]
fn object_from_004a4120() {
    Diff::new(entry!(0x004a_4120, fields::test_bit_0_at_1d(Ptr) -> bool))
        .family(&CELL_REFS)
        .with_object(1, 0, 0x1d, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_4160, fields::test_bit_1_at_1d(Ptr) -> bool))
        .family(&CELL_REFS)
        .with_object(1, 0, 0x1d, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_41a0, fields::test_bit_2_at_1d(Ptr) -> bool))
        .family(&CELL_REFS)
        .with_object(1, 0, 0x1d, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_b730, fields::bipedanim_test_bit_4_at_100(Ptr) -> bool))
        .family(&CELL_REFS)
        .with_object(1, 0, 0x100, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_d010, fields::bipedanim_test_bit_2_at_100(Ptr) -> bool))
        .family(&CELL_REFS)
        .with_object(1, 0, 0x100, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_e8f0, fields::bipedanim_read_u8_at_14(Ptr) -> u8))
        .family(&CELL_REFS)
        .with_object(1, 0, 0x14, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_c020, fields::renderer_read_u32_at_288(Ptr) -> Ptr))
        .family(&CELL_REFS)
        .with_object(1, 0, 0x288, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_c1c0, fields::renderer_read_u32_at_4(Ptr) -> bool))
        .family(&CELL_REFS)
        .with_object(1, 0, 4, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_cd60, fields::renderer_read_u8_at_140(Ptr) -> u8))
        .family(&CELL_REFS)
        .with_object(1, 0, 0x140, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_d220, fields::renderer_read_u32_at_5c8(Ptr) -> u32))
        .family(&CELL_REFS)
        .with_object(1, 0, 0x5c8, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004e_3c20, fields::teswater_write_u32_at_10(Ptr)))
        .family(&CELL_REFS)
        .with_object(1, 0, 0x10, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004e_4690, fields::teswater_read_u8_at_2b8(u32) -> u8))
        .family(&CELL_REFS)
        .with_object(1, 0, 0x2b8, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004e_6560, fields::teswater_read_u16_at_110(u32) -> u16))
        .family(&CELL_REFS)
        .with_object(1, 0, 0x110, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004e_9530, fields::teswater_read_u32_at_200(u32) -> u32))
        .family(&CELL_REFS)
        .with_object(1, 0, 0x200, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x004e_a860,
        fields::teswater_write_u8_at_164(u32, u8)
    ))
    .family(&CELL_REFS)
    .with_object(2, 0, 0x164, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x004e_c7c0,
        fields::teswater_write_u8_at_165(u32, u8)
    ))
    .family(&CELL_REFS)
    .with_object(2, 0, 0x165, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x004e_caf0, fields::teswater_read_u32_at_8b8(u32) -> u32))
        .family(&CELL_REFS)
        .with_object(1, 0, 0x8b8, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004e_d270, fields::teswater_test_bit_2_at_eb(u32) -> bool))
        .family(&CELL_REFS)
        .with_object(1, 0, 0xeb, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0052_8790, fields::exteriorcellloader_read_u8_at_60(Ptr) -> u8))
        .family(&CELL_REFS)
        .with_object(1, 0, 0x60, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0052_8800,
        fields::exteriorcellloader_install_vtable(Ptr)
    ))
    .family(&CELL_REFS)
    .with_object(1, 0, 0, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0052_9ea0, fields::imagespacemodifierinstance_read_u8_at_20(Ptr) -> u8))
        .family(&CELL_REFS)
        .with_object(1, 0, 0x20, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0054_07b0, fields::tesland_write_u8(Ptr, u8)))
        .family(&CELL_REFS)
        .with_object(2, 0, 0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0054_2d20, fields::tesobjectcell_read_u8_at_619(Ptr) -> u8))
        .family(&CELL_REFS)
        .with_object(1, 0, 0x619, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0054_54d0, fields::tesobjectcell_read_u32_at_760(Ptr) -> Ptr))
        .family(&CELL_REFS)
        .with_object(1, 0, 0x760, false)
        .run()
        .assert_same();
}

#[test]
fn object_from_005468d0() {
    Diff::new(entry!(
        0x0054_68d0,
        fields::tesobjectcell_write_u32_at_b0(Ptr, u32)
    ))
    .family(&CELL_REFS)
    .with_object(2, 0, 0xb0, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0054_6950, fields::tesobjectcell_test_bit_4_at_244(Ptr) -> bool))
        .family(&CELL_REFS)
        .with_object(1, 0, 0x244, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0054_9580, fields::tesobjectcell_test_bit_6_at_8(Ptr) -> bool))
        .family(&CELL_REFS)
        .with_object(1, 0, 8, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0055_2490, fields::tesobjectcell_read_u8_at_41(Ptr) -> u8))
        .family(&CELL_REFS)
        .with_object(1, 0, 0x41, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0055_24b0, fields::tesobjectcell_read_u8_at_8c(Ptr) -> u8))
        .family(&CELL_REFS)
        .with_object(1, 0, 0x8c, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0055_2bb0, fields::tesobjectcell_read_u8_at_210(Ptr) -> u8))
        .family(&CELL_REFS)
        .with_object(1, 0, 0x210, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0055_2da0, fields::tesobjectcell_read_u8_at_26(Ptr) -> u8))
        .family(&CELL_REFS)
        .with_object(1, 0, 0x26, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0055_4650,
        fields::tesobjectcell_write_entity_listener_vtable(Ptr)
    ))
    .family(&CELL_REFS)
    .with_object(1, 0, 0, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0055_70b0, fields::tesobjectcell_read_u32(Ptr) -> bool))
        .family(&CELL_REFS)
        .with_object(1, 0, 0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0055_7d30, fields::tes_object_cell_all3d_with_visible_distant_fading_in(Ptr) -> u8)).family(&CELL_REFS).with_object(1, 0,0xd0, false).run().assert_same();
    Diff::new(entry!(0x0055_abe0, fields::tesobjectrefr_test_bit_22_at_8(Ptr) -> bool))
        .family(&CELL_REFS)
        .with_object(1, 0, 8, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0055_ac20,
        fields::tesobjectrefr_write_u32_at_638(Ptr)
    ))
    .family(&CELL_REFS)
    .with_object(1, 0, 0x638, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0055_b9a0, fields::tesobjectrefr_read_u8_at_2a(Ptr) -> u8))
        .family(&CELL_REFS)
        .with_object(1, 0, 0x2a, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0055_f5b0, fields::tes_save_load_game_read_u32_at_48(Ptr) -> bool))
        .family(&CELL_REFS)
        .with_object(1, 0, 0x48, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0056_09f0, fields::tesobjectrefr_read_i8(Ptr) -> bool))
        .family(&CELL_REFS)
        .with_object(1, 0, 0, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0056_0cf0,
        fields::tesobjectrefr_write_f32_at_8(Ptr, f32)
    ))
    .family(&CELL_REFS)
    .with_object(2, 0, 8, true)
    .run()
    .assert_same();
    Diff::new(entry!(0x0056_21d0, fields::tesobjectrefr_test_bit_2_at_244(Ptr) -> bool))
        .family(&CELL_REFS)
        .with_object(1, 0, 0x244, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0056_2d00, fields::tesobjectrefr_test_bit_2_at_28(Ptr) -> bool))
        .family(&CELL_REFS)
        .with_object(1, 0, 0x28, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0056_8ab0,
        fields::tesobjectrefr_write_u8_at_e(Ptr, u8)
    ))
    .family(&CELL_REFS)
    .with_object(2, 0, 0xe, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0056_e350,
        fields::tesobjectrefr_write_u8_at_14(Ptr)
    ))
    .family(&CELL_REFS)
    .with_object(1, 0, 0x14, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0057_2fa0, fields::tes_data_handler_read_u8_at_61f(Ptr) -> u8))
        .family(&CELL_REFS)
        .with_object(1, 0, 0x61f, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0057_37e0, fields::tesobjectrefr_read_u8_at_64c(Ptr) -> u8))
        .family(&CELL_REFS)
        .with_object(1, 0, 0x64c, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0057_3f20,
        fields::tesobjectrefr_write_f32_at_544(Ptr, f32)
    ))
    .family(&CELL_REFS)
    .with_object(2, 0, 0x544, true)
    .run()
    .assert_same();
    Diff::new(entry!(0x0057_60e0, fields::tesobjectrefr_test_bit_26_at_8(Ptr) -> bool))
        .family(&CELL_REFS)
        .with_object(1, 0, 8, false)
        .run()
        .assert_same();
}

#[test]
fn object_from_00577310() {
    Diff::new(entry!(0x0057_7310, fields::tesobjectrefr_read_f32_at_e04(Ptr) -> f32))
        .family(&CELL_REFS)
        .with_object(1, 0, 0xe04, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x0057_8770, fields::tesobjectrefr_test_bit_9_at_34(Ptr) -> bool))
        .family(&CELL_REFS)
        .with_object(1, 0, 0x34, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0057_9200, fields::tesobjectrefr_test_bit_3_at_25(Ptr) -> bool))
        .family(&CELL_REFS)
        .with_object(1, 0, 0x25, false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0057_a9d0, fields::tesobjectrefr_write_vtable_anim_note_receiver_base(Ptr) -> Ptr),
    )
    .family(&CELL_REFS)
    .with_object(1, 0, 0, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0057_bd60,
        fields::tesobjectrefr_write_u32_at_70(Ptr, u32)
    ))
    .family(&CELL_REFS)
    .with_object(2, 0, 0x70, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0071_2380, fields::queued_file_load_get_file_index(Ptr) -> u8))
        .family(&CELL_REFS)
        .with_object(1, 0, 0x34, false)
        .run()
        .assert_same();
}

#[test]
fn values_from_00438220() {
    Diff::new(entry!(0x0043_8220, fields::extradataobjects_return_constant() -> u32))
        .family(&CELL_REFS)
        .with_values(0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_b290, fields::modelloader_return_constant_1() -> u32))
        .family(&CELL_REFS)
        .with_values(0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_c490, fields::modelloader_member_address_at_58(Ptr) -> Ptr))
        .family(&CELL_REFS)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_6ef0, fields::modelloader_return_constant_2() -> u32))
        .family(&CELL_REFS)
        .with_values(0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_0f50, fields::bs_culling_process_get_rtti(Ptr) -> u32))
        .family(&CELL_REFS)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_60e0, fields::bs_occlusion_plane_get_rtti(Ptr) -> u32))
        .family(&CELL_REFS)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_6100, fields::bs_occlusion_plane_q_debug_geom_shape_size(Ptr) -> u32))
        .family(&CELL_REFS)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_62c0, fields::bs_portal_get_rtti(Ptr) -> u32))
        .family(&CELL_REFS)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_7020, fields::bs_multi_bound_aabb_get_rtti(Ptr) -> u32))
        .family(&CELL_REFS)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_7030, fields::bs_multi_bound_aabb_q_debug_geom_shape_size(Ptr) -> u32))
        .family(&CELL_REFS)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_70f0, fields::bs_multi_bound_obb_get_rtti(Ptr) -> u32))
        .family(&CELL_REFS)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_7b90, fields::bs_multi_bound_sphere_get_rtti(Ptr) -> u32))
        .family(&CELL_REFS)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_f340, fields::bipedanim_return_constant_1() -> u32))
        .family(&CELL_REFS)
        .with_values(0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_f350, fields::bipedanim_return_constant_2() -> u32))
        .family(&CELL_REFS)
        .with_values(0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_f860, fields::bipedanim_return_false(Ptr) -> bool))
        .family(&CELL_REFS)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_a650, fields::renderer_member_address_at_204(Ptr) -> Ptr))
        .family(&CELL_REFS)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_c110, fields::renderer_return_constant_1() -> u32))
        .family(&CELL_REFS)
        .with_values(0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_c2c0, fields::renderer_return_constant_2() -> u32))
        .family(&CELL_REFS)
        .with_values(0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_ead0, fields::screencustomsplatter_return_constant(Ptr) -> u32))
        .family(&CELL_REFS)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004e_0530, fields::bs_splatter_extra_data_get_rtti(Ptr) -> u32))
        .family(&CELL_REFS)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004e_3260, fields::teswater_return_constant_1() -> u32))
        .family(&CELL_REFS)
        .with_values(0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004e_a950, fields::sky_member_address_at_60(u32) -> u32))
        .family(&CELL_REFS)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004e_a970, fields::teswater_return_constant_2() -> u32))
        .family(&CELL_REFS)
        .with_values(0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004e_c7b0, fields::teswater_return_constant_3() -> u32))
        .family(&CELL_REFS)
        .with_values(0, false)
        .run()
        .assert_same();
}

#[test]
fn values_from_004ed180() {
    Diff::new(entry!(0x004e_d180, fields::ni_point3_return_constant() -> u32))
        .family(&CELL_REFS)
        .with_values(0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004e_d1f0, fields::teswater_member_address_at_980(u32) -> u32))
        .family(&CELL_REFS)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004e_d210, fields::teswater_member_address_at_9c0(u32) -> u32))
        .family(&CELL_REFS)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0052_9530, fields::ni_object_get_rtti(Ptr) -> u32))
        .family(&CELL_REFS)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0055_78e0, fields::tesobjectcell_return_zero(Ptr, u32, u32, u32) -> u32))
        .family(&CELL_REFS)
        .with_values(4, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0055_ac00, fields::tesobjectrefr_member_address_at_94(Ptr) -> Ptr))
        .family(&CELL_REFS)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0056_9910, fields::tesobjectrefr_return_constant_1() -> u32))
        .family(&CELL_REFS)
        .with_values(0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0056_e410, fields::bhk_phantom_get_rtti(Ptr) -> u32))
        .family(&CELL_REFS)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0056_e450, fields::bhk_shape_phantom_get_rtti(Ptr) -> u32))
        .family(&CELL_REFS)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0056_e490, fields::bhk_simple_shape_phantom_get_rtti(Ptr) -> u32))
        .family(&CELL_REFS)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0056_e4a0, fields::tesobjectrefr_return_constant_2(Ptr) -> u32))
        .family(&CELL_REFS)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0056_e5d0, fields::bhk_aabb_phantom_get_rtti(Ptr) -> u32))
        .family(&CELL_REFS)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0056_e730, fields::bhk_shape_get_rtti(Ptr) -> u32))
        .family(&CELL_REFS)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0056_e770, fields::bhk_sphere_rep_shape_get_rtti(Ptr) -> u32))
        .family(&CELL_REFS)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0056_e7b0, fields::bhk_convex_shape_get_rtti(Ptr) -> u32))
        .family(&CELL_REFS)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0056_e7f0, fields::bhk_box_shape_get_rtti(Ptr) -> u32))
        .family(&CELL_REFS)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0056_e800, fields::tesobjectrefr_return_constant_3(Ptr) -> u32))
        .family(&CELL_REFS)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0056_e9f0, fields::bhk_sphere_shape_get_rtti(Ptr) -> u32))
        .family(&CELL_REFS)
        .with_values(1, false)
        .run()
        .assert_same();
}
