use super::FieldDiff;
use engine_core::typed::diff::Diff;
use engine_core::{entry, Ptr};
use engine_typed::forms::{fields, FORMS};

#[test]
fn global_from_00401500() {
    Diff::new(entry!(0x0040_1500, fields::read_byte_order_flag() -> u8))
        .family(&FORMS)
        .with_global(0, 0x011c_54ba, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0047_1f70, fields::tesfile_read_stream_object() -> u32))
        .family(&FORMS)
        .with_global(0, 0x011f_6078, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0047_3070, fields::tesfile_read_save_buffer(Ptr) -> u32))
        .family(&FORMS)
        .with_global(1, 0x011c_54cc, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0047_3080, fields::tesfile_read_save_buffer_size(Ptr) -> u32))
        .family(&FORMS)
        .with_global(1, 0x011c_54d0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0047_72e0, fields::bgsdestructibleobjectform_read_global_u32() -> u32))
        .family(&FORMS)
        .with_global(0, 0x011c_61d8, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0047_a500, fields::bgsopencloseform_read_open_sequence_name() -> u32))
        .family(&FORMS)
        .with_global(0, 0x011c_61dc, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0047_a510, fields::bgsopencloseform_read_close_sequence_name() -> u32))
        .family(&FORMS)
        .with_global(0, 0x011c_61e0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0048_98e0, fields::tesmodel_read_warn_flag_byte() -> u8))
        .family(&FORMS)
        .with_global(0, 0x011a_cdf8, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_82c0, fields::bgssceneinfo_read_clear_texture_tracker() -> bool))
        .family(&FORMS)
        .with_global(0, 0x0118_868c, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_5f60, fields::globalfunc_read_marker_word_a() -> u32))
        .family(&FORMS)
        .with_global(0, 0x011c_61f0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_5f70, fields::globalfunc_read_marker_word_b() -> u32))
        .family(&FORMS)
        .with_global(0, 0x011c_61f4, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_5f80, fields::globalfunc_read_marker_word_c() -> u32))
        .family(&FORMS)
        .with_global(0, 0x011c_61f8, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_5f90, fields::globalfunc_read_marker_word_d() -> u32))
        .family(&FORMS)
        .with_global(0, 0x011c_61fc, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_c3d0, fields::write_global_u32_1(u32)))
        .family(&FORMS)
        .with_global(1, 0x011f_91d8, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_c3e0, fields::read_global_u32_1() -> u32))
        .family(&FORMS)
        .with_global(0, 0x011f_91d8, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_c440, fields::write_value_single(f32)))
        .family(&FORMS)
        .with_global(1, 0x011f_d880, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_e890, fields::read_splatter_tag() -> Ptr))
        .family(&FORMS)
        .with_global(0, 0x011c_77e4, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_e8a0, fields::write_flare_offset_scale(f32)))
        .family(&FORMS)
        .with_global(1, 0x011f_eda4, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_e8b0, fields::write_flare_mult(f32)))
        .family(&FORMS)
        .with_global(1, 0x011a_d874, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_e8c0, fields::write_flare_fade_in(f32)))
        .family(&FORMS)
        .with_global(1, 0x011a_d878, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_e8d0, fields::read_flare_fade_in() -> f32))
        .family(&FORMS)
        .with_global(0, 0x011a_d878, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x004e_20b0, fields::write_water_byte_7b4(u8)))
        .family(&FORMS)
        .with_global(1, 0x011a_d7b4, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004e_20f0, fields::write_water_byte_1c4(u8)))
        .family(&FORMS)
        .with_global(1, 0x011f_91c4, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004e_2180, fields::read_water_underwater() -> u8))
        .family(&FORMS)
        .with_global(0, 0x011c_7a59, false)
        .run()
        .assert_same();
}

#[test]
fn global_from_004f9230() {
    Diff::new(entry!(0x004f_9230, fields::read_sound_handle_extra_tag() -> Ptr))
        .family(&FORMS)
        .with_global(0, 0x011c_8058, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_39e0, fields::tesammo_read_global_u32() -> u32))
        .family(&FORMS)
        .with_global(0, 0x011c_6200, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_de10, fields::teslight_read_global_u32() -> u32))
        .family(&FORMS)
        .with_global(0, 0x011c_620c, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0052_4cb0, fields::tesobjectweap_read_global_u32_1() -> u32))
        .family(&FORMS)
        .with_global(0, 0x011c_621c, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0052_4cc0, fields::tesobjectweap_read_global_u32_2() -> u32))
        .family(&FORMS)
        .with_global(0, 0x011c_6220, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0052_5420, fields::tesobjectweap_read_global_u8() -> u8))
        .family(&FORMS)
        .with_global(0, 0x011d_ea2a, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0059_3220, fields::run_read_global_u32() -> u32))
        .family(&FORMS)
        .with_global(0, 0x011c_a898, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0060_08f0, fields::tes_idle_manager_get_used_item() -> u32))
        .family(&FORMS)
        .with_global(0, 0x011c_b6a4, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0060_0900,
        fields::tes_idle_manager_set_used_item(u32)
    ))
    .family(&FORMS)
    .with_global(1, 0x011c_b6a4, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0060_0910, fields::tesidlemanager_read_used_item_level() -> u32))
        .family(&FORMS)
        .with_global(0, 0x0119_9c8c, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0060_0920,
        fields::tes_idle_manager_set_used_item_level(u32)
    ))
    .family(&FORMS)
    .with_global(1, 0x0119_9c8c, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0060_0930, fields::tesidlemanager_read_used_item_activate() -> u8))
        .family(&FORMS)
        .with_global(0, 0x011c_b6a8, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0060_0940,
        fields::tes_idle_manager_set_used_item_activate(u8)
    ))
    .family(&FORMS)
    .with_global(1, 0x011c_b6a8, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0060_41c0, fields::tesnpc_read_global_u32_1() -> u32))
        .family(&FORMS)
        .with_global(0, 0x011c_6210, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0060_7340, fields::tesnpc_read_global_u32_2() -> u32))
        .family(&FORMS)
        .with_global(0, 0x011d_5b50, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0061_4630, fields::tesrace_read_global_u32() -> u32))
        .family(&FORMS)
        .with_global(0, 0x0119_b4e4, false)
        .run()
        .assert_same();
}

#[test]
fn object_from_00402d30() {
    Diff::new(entry!(0x0040_2d30, fields::construct_base_component(Ptr) -> Ptr))
        .family(&FORMS)
        .with_object(1, 0, 0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_dee0, fields::construct_zero_word(Ptr) -> Ptr))
        .family(&FORMS)
        .with_object(1, 0, 0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0046_0170, fields::tes_write_u32_at_88(Ptr)))
        .family(&FORMS)
        .with_object(1, 0, 0x88, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0046_0250, fields::tesdatahandler_test_bit_0_at_8(Ptr) -> bool))
        .family(&FORMS)
        .with_object(1, 0, 8, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0046_0340, fields::tesdatahandler_test_bit_1_at_8(Ptr) -> bool))
        .family(&FORMS)
        .with_object(1, 0, 8, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0046_2e60,
        fields::tesdatahandler_write_u8_at_428(Ptr, u8)
    ))
    .family(&FORMS)
    .with_object(2, 0, 0x428, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0046_4d30,
        fields::tesdatahandler_write_u8_at_620(Ptr, u8)
    ))
    .family(&FORMS)
    .with_object(2, 0, 0x620, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0046_4db0, fields::tesdatahandler_read_u8_at_428(Ptr) -> u8))
        .family(&FORMS)
        .with_object(1, 0, 0x428, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0046_4dd0, fields::tesdatahandler_read_u32_at_3e0(Ptr) -> u32))
        .family(&FORMS)
        .with_object(1, 0, 0x3e0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0046_7bb0, fields::tesdatahandler_read_u32_at_264(Ptr) -> u32))
        .family(&FORMS)
        .with_object(1, 0, 0x264, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0046_94c0, fields::tesdatahandler_read_f32_at_3dc(Ptr) -> f32))
        .family(&FORMS)
        .with_object(1, 0, 0x3dc, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x0046_a060, fields::tesdatahandler_test_bit_5_at_a8(Ptr) -> bool))
        .family(&FORMS)
        .with_object(1, 0, 0xa8, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0046_dcc0,
        fields::tesdatahandler_write_u8_at_f4(Ptr, u8)
    ))
    .family(&FORMS)
    .with_object(2, 0, 0xf4, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0046_dce0,
        fields::tesdatahandler_write_f32_at_24(Ptr, f32)
    ))
    .family(&FORMS)
    .with_object(2, 0, 0x24, true)
    .run()
    .assert_same();
    Diff::new(entry!(0x0046_e8c0, fields::tesdatahandler_test_bit_5_at_100(Ptr) -> bool))
        .family(&FORMS)
        .with_object(1, 0, 0x100, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0046_f070, fields::tesdatahandler_test_bit_1_at_a8(Ptr) -> bool))
        .family(&FORMS)
        .with_object(1, 0, 0xa8, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0047_2380, fields::tesfile_read_u32_at_150(Ptr) -> u32))
        .family(&FORMS)
        .with_object(1, 0, 0x150, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0047_6c70,
        fields::bgsdestructibleobjectform_write_u32_at_e0(Ptr, u32)
    ))
    .family(&FORMS)
    .with_object(2, 0, 0xe0, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0047_7ba0, fields::test_bit_23_at_8(Ptr) -> bool))
        .family(&FORMS)
        .with_object(1, 0, 8, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0047_bcf0, fields::test_bit_7_at_100(Ptr) -> bool))
        .family(&FORMS)
        .with_object(1, 0, 0x100, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0047_fe10,
        fields::tes_attack_damage_form_initialize_data_component(Ptr)
    ))
    .family(&FORMS)
    .with_object(1, 0, 4, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0047_ff30, fields::tes_attack_damage_form_get_attack_damage(Ptr) -> u16))
        .family(&FORMS)
        .with_object(1, 0, 4, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0048_0d10, fields::tes_biped_model_form_is_power_armor(Ptr) -> bool))
        .family(&FORMS)
        .with_object(1, 0, 8, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0048_0d30, fields::tesbipedmodelform_test_bit_2_at_8(Ptr) -> bool))
        .family(&FORMS)
        .with_object(1, 0, 8, false)
        .run()
        .assert_same();
}

#[test]
fn object_from_00480d90() {
    Diff::new(entry!(0x0048_0d90, fields::tes_biped_model_form_get_playable(Ptr) -> bool))
        .family(&FORMS)
        .with_object(1, 0, 8, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0048_2f20, fields::tesdescription_read_u8_at_620(Ptr) -> u8))
        .family(&FORMS)
        .with_object(1, 0, 0x620, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0048_3170,
        fields::tesenchantableform_write_u16_at_8(Ptr, u16)
    ))
    .family(&FORMS)
    .with_object(2, 0, 8, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0048_7220,
        fields::tes_health_form_initialize_data_component(Ptr)
    ))
    .family(&FORMS)
    .with_object(1, 0, 4, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0048_bad0,
        fields::tes_reaction_form_initialize_data_component(Ptr)
    ))
    .family(&FORMS)
    .with_object(1, 0, 0xc, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0049_38c0, fields::run_read_u8_at_384(Ptr) -> u8))
        .family(&FORMS)
        .with_object(1, 0, 0x384, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x004a_7cd0,
        fields::bgssceneinfo_write_bgs_scene_info_vtable(Ptr)
    ))
    .family(&FORMS)
    .with_object(1, 0, 0, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x004b_9e00, fields::grid_array_ctor(Ptr) -> Ptr))
        .family(&FORMS)
        .with_object(1, 0, 0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_ca60, fields::inventorychanges_read_u32_at_4(Ptr) -> bool))
        .family(&FORMS)
        .with_object(1, 0, 4, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_e180, fields::inventorychanges_read_f32_at_17c(Ptr) -> f32))
        .family(&FORMS)
        .with_object(1, 0, 0x17c, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_e580, fields::inventorychanges_read_u8_at_240(Ptr) -> u8))
        .family(&FORMS)
        .with_object(1, 0, 0x240, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_fd80, fields::inventorychanges_test_bit_0_at_180(Ptr) -> bool))
        .family(&FORMS)
        .with_object(1, 0, 0x180, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004c_0bd0, fields::inventorychanges_test_bit_7_at_8(Ptr) -> bool))
        .family(&FORMS)
        .with_object(1, 0, 8, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x004c_0cd0,
        fields::inventorychanges_write_u32_at_1f0(Ptr, u32)
    ))
    .family(&FORMS)
    .with_object(2, 0, 0x1f0, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x004c_94d0, fields::inventorychanges_test_bit_1_at_ac(Ptr) -> bool))
        .family(&FORMS)
        .with_object(1, 0, 0xac, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_8a00, fields::read_u16_at_3c(Ptr) -> u16))
        .family(&FORMS)
        .with_object(1, 0, 0x3c, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004e_2100, fields::write_u8_at_166(Ptr, u8)))
        .family(&FORMS)
        .with_object(2, 0, 0x166, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004e_2120, fields::write_u8_at_167(Ptr, u8)))
        .family(&FORMS)
        .with_object(2, 0, 0x167, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004e_2140, fields::write_u32_at_168(Ptr, u32)))
        .family(&FORMS)
        .with_object(2, 0, 0x168, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_b970, fields::read_u8_at_d9(Ptr) -> u8))
        .family(&FORMS)
        .with_object(1, 0, 0xd9, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_bb50, fields::write_u32_at_58(Ptr)))
        .family(&FORMS)
        .with_object(1, 0, 0x58, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x004f_bf00,
        fields::bgsmovablestatic_write_u32_at_6c(Ptr, u32)
    ))
    .family(&FORMS)
    .with_object(2, 0, 0x6c, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x004f_cbd0, fields::write_u8_at_79a(Ptr, u8)))
        .family(&FORMS)
        .with_object(2, 0, 0x79a, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_d3a0, fields::read_u32_at_74(Ptr) -> u32))
        .family(&FORMS)
        .with_object(1, 0, 0x74, false)
        .run()
        .assert_same();
}

#[test]
fn object_from_004fd3c0() {
    Diff::new(entry!(0x004f_d3c0, fields::read_u32_at_84(Ptr) -> u32))
        .family(&FORMS)
        .with_object(1, 0, 0x84, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_d400, fields::read_u32_at_a0(Ptr) -> u32))
        .family(&FORMS)
        .with_object(1, 0, 0xa0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_d4f0, fields::read_u32_at_60_1(Ptr) -> u32))
        .family(&FORMS)
        .with_object(1, 0, 0x60, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x004f_ebb0,
        fields::bgstalkingactivator_write_u32_at_74(Ptr, u32)
    ))
    .family(&FORMS)
    .with_object(2, 0, 0x74, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x004f_ebd0,
        fields::bgstalkingactivator_write_u32_at_7c(Ptr, u32)
    ))
    .family(&FORMS)
    .with_object(2, 0, 0x7c, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x004f_ebf0,
        fields::bgstalkingactivator_write_u32_at_94(Ptr, u32)
    ))
    .family(&FORMS)
    .with_object(2, 0, 0x94, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x004f_f7e0, fields::write_save_game_vtable(Ptr) -> Ptr))
        .family(&FORMS)
        .with_object(1, 0, 0, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0050_2cb0,
        fields::tesammo_write_u32_at_bc(Ptr, u32)
    ))
    .family(&FORMS)
    .with_object(2, 0, 0xbc, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0050_5c00, fields::read_u8_at_99(Ptr) -> u8))
        .family(&FORMS)
        .with_object(1, 0, 0x99, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_5c20, fields::read_u8_at_9a(Ptr) -> u8))
        .family(&FORMS)
        .with_object(1, 0, 0x9a, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0050_7740,
        fields::teseffectshader_write_u32_at_110(Ptr, u32)
    ))
    .family(&FORMS)
    .with_object(2, 0, 0x110, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0050_7760,
        fields::teseffectshader_write_u32_at_114(Ptr, u32)
    ))
    .family(&FORMS)
    .with_object(2, 0, 0x114, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0050_7b00, fields::teseffectshader_read_f32_at_4c(Ptr) -> f32))
        .family(&FORMS)
        .with_object(1, 0, 0x4c, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_7b20, fields::teseffectshader_read_f32_at_118(Ptr) -> f32))
        .family(&FORMS)
        .with_object(1, 0, 0x118, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_7e10, fields::read_f32_at_8c(Ptr) -> f32))
        .family(&FORMS)
        .with_object(1, 0, 0x8c, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_8050, fields::read_f32_at_44(Ptr) -> f32))
        .family(&FORMS)
        .with_object(1, 0, 0x44, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_8070, fields::read_f32_at_110(Ptr) -> f32))
        .family(&FORMS)
        .with_object(1, 0, 0x110, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_8100, fields::read_f32_at_30(Ptr) -> f32))
        .family(&FORMS)
        .with_object(1, 0, 0x30, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_8120, fields::read_f32_at_34(Ptr) -> f32))
        .family(&FORMS)
        .with_object(1, 0, 0x34, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_81b0, fields::read_f32_at_58(Ptr) -> f32))
        .family(&FORMS)
        .with_object(1, 0, 0x58, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_8d70, fields::test_bit_13_at_8(Ptr) -> bool))
        .family(&FORMS)
        .with_object(1, 0, 8, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_94b0, fields::tesfurniture_read_u8_at_e(Ptr) -> u8))
        .family(&FORMS)
        .with_object(1, 0, 0xe, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_9aa0, fields::read_u8_at_4a(Ptr) -> u8))
        .family(&FORMS)
        .with_object(1, 0, 0x4a, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_9b20, fields::write_u16_at_4c(Ptr, u16)))
        .family(&FORMS)
        .with_object(2, 0, 0x4c, false)
        .run()
        .assert_same();
}

#[test]
fn object_from_0050c9e0() {
    Diff::new(entry!(0x0050_c9e0, fields::write_u32_at_b8(Ptr, u32)))
        .family(&FORMS)
        .with_object(2, 0, 0xb8, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_d1d0, fields::teslight_test_bit_3_at_a8(Ptr) -> bool))
        .family(&FORMS)
        .with_object(1, 0, 0xa8, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_d1f0, fields::teslight_test_bit_6_at_a8(Ptr) -> bool))
        .family(&FORMS)
        .with_object(1, 0, 0xa8, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_d210, fields::teslight_test_bit_7_at_a8(Ptr) -> bool))
        .family(&FORMS)
        .with_object(1, 0, 0xa8, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_d230, fields::teslight_test_bit_8_at_a8(Ptr) -> bool))
        .family(&FORMS)
        .with_object(1, 0, 0xa8, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_dd90, fields::test_bit_0_at_a8(Ptr) -> bool))
        .family(&FORMS)
        .with_object(1, 0, 0xa8, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_0620, fields::install_vtable_1(Ptr) -> Ptr))
        .family(&FORMS)
        .with_object(1, 0, 0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_4450, fields::test_bit_3_at_8(Ptr) -> bool))
        .family(&FORMS)
        .with_object(1, 0, 8, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_6bf0, fields::tesobjectcont_read_u32_at_90(Ptr) -> u32))
        .family(&FORMS)
        .with_object(1, 0, 0x90, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_9020, fields::write_u32_at_688(Ptr, u32)))
        .family(&FORMS)
        .with_object(2, 0, 0x688, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_a980, fields::write_u32_at_a8(Ptr)))
        .family(&FORMS)
        .with_object(1, 0, 0xa8, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0052_4cd0, fields::tesobjectweap_read_u8_at_d(Ptr) -> u8))
        .family(&FORMS)
        .with_object(1, 0, 0xd, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0052_4d10, fields::tesobjectweap_read_u8_at_64b(Ptr) -> u8))
        .family(&FORMS)
        .with_object(1, 0, 0x64b, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0052_4d30,
        fields::tesobjectweap_write_u8_at_1f8(Ptr, u8)
    ))
    .family(&FORMS)
    .with_object(2, 0, 0x1f8, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0052_4d50, fields::tesobjectweap_read_u8_at_1f8(Ptr) -> u8))
        .family(&FORMS)
        .with_object(1, 0, 0x1f8, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0052_5be0, fields::tesobjectweap_read_u8_at_b0(Ptr) -> u8))
        .family(&FORMS)
        .with_object(1, 0, 0xb0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_b470, fields::test_bit_7_at_28(Ptr) -> bool))
        .family(&FORMS)
        .with_object(1, 0, 0x28, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_b4d0, fields::test_bit_0_at_28(Ptr) -> bool))
        .family(&FORMS)
        .with_object(1, 0, 0x28, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_b4f0, fields::test_bit_1_at_28(Ptr) -> bool))
        .family(&FORMS)
        .with_object(1, 0, 0x28, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_ccd0, fields::test_bit_0_at_44_1(Ptr) -> bool))
        .family(&FORMS)
        .with_object(1, 0, 0x44, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_ce30, fields::test_bit_1_at_44(Ptr) -> bool))
        .family(&FORMS)
        .with_object(1, 0, 0x44, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_de80, fields::test_bit_0_at_44_2(Ptr) -> bool))
        .family(&FORMS)
        .with_object(1, 0, 0x44, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_e430, fields::write_u32_at_50(Ptr, u32)))
        .family(&FORMS)
        .with_object(2, 0, 0x50, false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x005e_6420, fields::bgsentrypointfunction_write_function_data_vtable_1(Ptr) -> Ptr),
    )
    .family(&FORMS)
    .with_object(1, 0, 0, false)
    .run()
    .assert_same();
}

#[test]
fn object_from_005e6470() {
    Diff::new(entry!(
        0x005e_6470,
        fields::bgsentrypointfunction_write_function_data_vtable_2(Ptr)
    ))
    .family(&FORMS)
    .with_object(1, 0, 0, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x005e_9fb0, fields::bgs_entry_point_perk_entry_get_function(Ptr) -> u8))
        .family(&FORMS)
        .with_object(1, 0, 9, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_5820, fields::write_u32_at_6c(Ptr)))
        .family(&FORMS)
        .with_object(1, 0, 0x6c, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_5f80, fields::read_u32_at_60_2(Ptr) -> u32))
        .family(&FORMS)
        .with_object(1, 0, 0x60, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_5fa0, fields::read_u16_at_64(Ptr) -> u16))
        .family(&FORMS)
        .with_object(1, 0, 0x64, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_5fc0, fields::read_u16_at_66(Ptr) -> u16))
        .family(&FORMS)
        .with_object(1, 0, 0x66, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_5fe0, fields::read_u16_at_68(Ptr) -> u16))
        .family(&FORMS)
        .with_object(1, 0, 0x68, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_60c0, fields::read_u32_at_70(Ptr) -> u32))
        .family(&FORMS)
        .with_object(1, 0, 0x70, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_78e0, fields::tescreature_install_vtable(Ptr) -> Ptr))
        .family(&FORMS)
        .with_object(1, 0, 0, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x005f_a2c0,
        fields::tescreature_write_u8_at_12d(Ptr, u8)
    ))
    .family(&FORMS)
    .with_object(2, 0, 0x12d, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005f_bdb0,
        fields::tescreature_write_u8_at_12c(Ptr, u8)
    ))
    .family(&FORMS)
    .with_object(2, 0, 0x12c, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x005f_c1b0, fields::teseyes_write_u8_at_30(Ptr)))
        .family(&FORMS)
        .with_object(1, 0, 0x30, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_dc30, fields::write_u8_at_48(Ptr)))
        .family(&FORMS)
        .with_object(1, 0, 0x48, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_df60, fields::test_bit_1_at_48(Ptr) -> bool))
        .family(&FORMS)
        .with_object(1, 0, 0x48, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_df80, fields::test_bit_2_at_48(Ptr) -> bool))
        .family(&FORMS)
        .with_object(1, 0, 0x48, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_f260, fields::tesidleform_test_bit_0_at_3e(Ptr) -> bool))
        .family(&FORMS)
        .with_object(1, 0, 0x3e, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0060_47a0, fields::tesnpc_read_u8_at_7c5(Ptr) -> u8))
        .family(&FORMS)
        .with_object(1, 0, 0x7c5, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0060_7350, fields::tesnpc_read_u16_at_4f8(Ptr) -> u16))
        .family(&FORMS)
        .with_object(1, 0, 0x4f8, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0060_7830,
        fields::tesnpc_write_f32_at_1a8(Ptr, f32)
    ))
    .family(&FORMS)
    .with_object(2, 0, 0x1a8, true)
    .run()
    .assert_same();
    Diff::new(entry!(0x0061_3fb0, fields::tesrace_write_u8_at_e1(Ptr, u8)))
        .family(&FORMS)
        .with_object(2, 0, 0xe1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0061_59e0, fields::write_u32_at_e0c(Ptr, u32)))
        .family(&FORMS)
        .with_object(2, 0, 0xe0c, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0064_4640, fields::combatformulas_read_i8_at_7c(Ptr) -> i8))
        .family(&FORMS)
        .with_object(1, 0, 0x7c, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0064_4660, fields::combatformulas_read_f32_at_e0(Ptr) -> f32))
        .family(&FORMS)
        .with_object(1, 0, 0xe0, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x0064_4790, fields::combatformulas_read_f32_at_80(Ptr) -> f32))
        .family(&FORMS)
        .with_object(1, 0, 0x80, true)
        .run()
        .assert_same();
}

#[test]
fn object_from_006447b0() {
    Diff::new(entry!(0x0064_47b0, fields::combatformulas_read_f32_at_84(Ptr) -> f32))
        .family(&FORMS)
        .with_object(1, 0, 0x84, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x0064_47d0, fields::combatformulas_read_f32_at_f4(Ptr) -> f32))
        .family(&FORMS)
        .with_object(1, 0, 0xf4, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x0064_47f0, fields::combatformulas_read_f32_at_fc(Ptr) -> f32))
        .family(&FORMS)
        .with_object(1, 0, 0xfc, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x0064_4930, fields::combatformulas_read_f32_at_94(Ptr) -> f32))
        .family(&FORMS)
        .with_object(1, 0, 0x94, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x0064_4950, fields::combatformulas_read_f32_at_100(Ptr) -> f32))
        .family(&FORMS)
        .with_object(1, 0, 0x100, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x0064_4970, fields::combatformulas_read_f32_at_104(Ptr) -> f32))
        .family(&FORMS)
        .with_object(1, 0, 0x104, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x0064_4a30, fields::combatformulas_read_i8_at_58(Ptr) -> i8))
        .family(&FORMS)
        .with_object(1, 0, 0x58, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0064_4a50, fields::combatformulas_read_f32_at_c4(Ptr) -> f32))
        .family(&FORMS)
        .with_object(1, 0, 0xc4, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x0064_4cc0, fields::combatformulas_read_i8_at_59(Ptr) -> i8))
        .family(&FORMS)
        .with_object(1, 0, 0x59, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0064_6230, fields::combatformulas_test_bit_6_at_12c(Ptr) -> bool))
        .family(&FORMS)
        .with_object(1, 0, 0x12c, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0064_6f50, fields::combatformulas_read_f32_at_124(Ptr) -> f32))
        .family(&FORMS)
        .with_object(1, 0, 0x124, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x0064_7790, fields::combatformulas_test_bit_5_at_12c(Ptr) -> bool))
        .family(&FORMS)
        .with_object(1, 0, 0x12c, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0064_7ac0, fields::run_read_u8_at_62(Ptr) -> u8))
        .family(&FORMS)
        .with_object(1, 0, 0x62, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0067_d920, fields::actor_package_data_write_actor_package_data_vtable_1(Ptr) -> Ptr)).family(&FORMS).with_object(1,
        0,
        0,
        false).run().assert_same();
    Diff::new(entry!(
        0x0067_d970,
        fields::actor_package_data_write_actor_package_data_vtable_2(Ptr)
    ))
    .family(&FORMS)
    .with_object(1, 0, 0, false)
    .run()
    .assert_same();
}

#[test]
fn values_from_0044faa0() {
    Diff::new(entry!(0x0044_faa0, fields::member_address_at_10c(Ptr) -> u32))
        .family(&FORMS)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0046_2270, fields::tesdatahandler_member_address_at_240(Ptr) -> Ptr))
        .family(&FORMS)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0046_2e80, fields::tesdatahandler_member_address_at_124(Ptr) -> Ptr))
        .family(&FORMS)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0046_2ea0, fields::tesdatahandler_member_address_at_29c(Ptr) -> Ptr))
        .family(&FORMS)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0046_4df0, fields::tesdatahandler_member_address_at_3ec(Ptr) -> Ptr))
        .family(&FORMS)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0046_4e10, fields::tesdatahandler_member_address_at_878(Ptr) -> Ptr))
        .family(&FORMS)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0046_4e30, fields::tesdatahandler_member_address_at_6a8(Ptr) -> Ptr))
        .family(&FORMS)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0046_4f30, fields::tesdatahandler_return_self(u32) -> u32))
        .family(&FORMS)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0046_fdf0, fields::tesdatahandler_return_zero(Ptr) -> u32))
        .family(&FORMS)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0047_0bb0, fields::tesfile_return_constant() -> u32))
        .family(&FORMS)
        .with_values(0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0047_3880, fields::tesfile_return_false(Ptr) -> bool))
        .family(&FORMS)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0047_3d00, fields::tesfile_return_true(Ptr, u32, u32) -> bool))
        .family(&FORMS)
        .with_values(3, false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x004a_60f0, fields::use_weapon_actor_package_data_get_package_type(Ptr) -> u32),
    )
    .family(&FORMS)
    .with_values(1, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x004b_5150, fields::bhk_serializable_get_rtti(Ptr) -> u32))
        .family(&FORMS)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_5190, fields::bhk_action_get_rtti(Ptr) -> u32))
        .family(&FORMS)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_51d0, fields::bhk_unary_action_get_rtti(Ptr) -> u32))
        .family(&FORMS)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_5210, fields::bhk_mouse_spring_action_get_rtti(Ptr) -> u32))
        .family(&FORMS)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_5220, fields::globalfunc_return_constant(Ptr) -> u32))
        .family(&FORMS)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_5e00, fields::miscstats_return_constant() -> u32))
        .family(&FORMS)
        .with_values(0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_3650, fields::tesammo_member_address_at_a8(Ptr) -> Ptr))
        .family(&FORMS)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_4e60, fields::member_address_at_1e8(Ptr) -> u32))
        .family(&FORMS)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_6370, fields::teseffectshader_member_address_at_14c(Ptr) -> u32))
        .family(&FORMS)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_6390, fields::tes_effect_shader_member_address_at_158(Ptr) -> u32))
        .family(&FORMS)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_63b0, fields::teseffectshader_member_address_at_164(Ptr) -> u32))
        .family(&FORMS)
        .with_values(1, false)
        .run()
        .assert_same();
}

#[test]
fn values_from_0050c820() {
    Diff::new(entry!(0x0050_c820, fields::member_address_at_bc(Ptr) -> u32))
        .family(&FORMS)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_d100, fields::teslight_member_address_at_9c(Ptr) -> u32))
        .family(&FORMS)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_4f30, fields::tesobjectbook_member_address_at_c0(Ptr) -> u32))
        .family(&FORMS)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_cf90, fields::ni_billboard_node_get_rtti(Ptr) -> u32))
        .family(&FORMS)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_d150, fields::tesobjecttree_return_constant_1(Ptr) -> u32))
        .family(&FORMS)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_d1b0, fields::tesobjecttree_return_constant_2(Ptr) -> u32))
        .family(&FORMS)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0052_cf80, fields::ni_float_data_get_rtti(Ptr) -> u32))
        .family(&FORMS)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0052_d120, fields::ni_color_data_get_rtti(Ptr) -> u32))
        .family(&FORMS)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0057_eef0, fields::teswaterform_member_address_at_84(Ptr) -> Ptr))
        .family(&FORMS)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005e_b7e0, fields::bgsperk_member_address_at_5fc(Ptr) -> u32))
        .family(&FORMS)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_5760, fields::member_address_at_54(Ptr) -> Ptr))
        .family(&FORMS)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0060_6800, fields::tesnpc_member_address_at_16c(Ptr) -> u32))
        .family(&FORMS)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0060_da90, fields::member_address_at_6b0(Ptr) -> Ptr))
        .family(&FORMS)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0061_30e0, fields::tesrace_member_address_at_80(Ptr) -> Ptr))
        .family(&FORMS)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0061_3790, fields::tesrace_member_address_at_50(Ptr) -> Ptr))
        .family(&FORMS)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0061_e5e0, fields::testopicinfo_member_address_at_23(Ptr) -> Ptr))
        .family(&FORMS)
        .with_values(1, false)
        .run()
        .assert_same();
}
