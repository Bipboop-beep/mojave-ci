//! Use distinct nonzero words even for slots that ignore their receiver and arguments.
use engine_core::{prelude::*, typed::diff::Diff};
use engine_typed::dispatch::{answers, DISPATCH};

#[test]
fn tile_types() {
    Diff::new(entry!(0x00a0_bbd0, answers::text_tile_type(Ptr) -> u32))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a0_bbe0, answers::text_tile_name(Ptr) -> u32))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a0_bdc0, answers::model_tile_type(Ptr) -> u32))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a0_bdd0, answers::model_tile_name(Ptr) -> u32))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a0_c080, answers::tile_extra_data_rtti(Ptr) -> u32))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a1_1b70, answers::debug_text_data_rtti(Ptr) -> u32))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a1_f600, answers::rect_post_parse(Ptr, u32, u32, u32) -> u32))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678, 0x8054_3210, 0xffff_0001, 0xdead_beef])
        .run()
        .assert_same();
}

#[test]
fn utility_callbacks() {
    Diff::new(entry!(0x00af_2470, answers::awards_status(u32) -> u8))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678])
        .run()
        .assert_same();
    Diff::new(entry!(0x00af_2c20, answers::dlc_callback_one(u32)))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678])
        .run()
        .assert_same();
    Diff::new(entry!(0x00af_2c30, answers::dlc_callback_two(u32)))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678])
        .run()
        .assert_same();
    Diff::new(entry!(0x00af_2c50, answers::dlc_status(u32, u32, u32) -> u8))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678, 0x8054_3210, 0xffff_0001])
        .run()
        .assert_same();
    Diff::new(entry!(0x00af_2c60, answers::dlc_callback_three(u32)))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678])
        .run()
        .assert_same();
    Diff::new(entry!(0x00af_2c70, answers::dlc_callback_four(u32)))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678])
        .run()
        .assert_same();
    Diff::new(entry!(0x00af_2c80, answers::dlc_idle(u32)))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678])
        .run()
        .assert_same();
    Diff::new(entry!(0x00af_2d30, answers::utility_callback()))
        .family(&DISPATCH)
        .setup(|_, _| vec![])
        .run()
        .assert_same();
    Diff::new(entry!(0x00af_2d60, answers::utility_idle(u32)))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678])
        .run()
        .assert_same();
    Diff::new(entry!(0x00af_2ff0, answers::save_data_status(u32, u32, u32) -> u8))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678, 0x8054_3210, 0xffff_0001])
        .run()
        .assert_same();
    Diff::new(entry!(0x00af_3940, answers::cache_drive_idle(u32)))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678])
        .run()
        .assert_same();
    Diff::new(entry!(0x00af_3a00, answers::game_data_idle(u32)))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678])
        .run()
        .assert_same();
    Diff::new(entry!(0x00af_3ae0, answers::disc_boot_idle(u32)))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678])
        .run()
        .assert_same();
    Diff::new(entry!(0x00af_3b70, answers::system_info_idle(u32)))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b0_08a0, answers::package_idle(Ptr)))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b0_08e0, answers::package_tag(Ptr) -> u32))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b0_08f0, answers::package_status(Ptr) -> u32))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b0_1070, answers::file_idle(Ptr)))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00b0_2710,
        answers::ignore_file_words(u32, u32, u32)
    ))
    .family(&DISPATCH)
    .setup(|_, _| vec![0x1234_5678, 0x8054_3210, 0xffff_0001])
    .run()
    .assert_same();
}

#[test]
fn archive_slots() {
    Diff::new(entry!(0x00af_bf50, answers::archive_query(Ptr, u32, u32) -> u32))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678, 0x8054_3210, 0xffff_0001])
        .run()
        .assert_same();
    Diff::new(entry!(0x00af_c3e0, answers::archive_query_one(Ptr, u32, u32) -> u32))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678, 0x8054_3210, 0xffff_0001])
        .run()
        .assert_same();
    Diff::new(entry!(0x00af_c3f0, answers::archive_query_two(Ptr, u32, u32) -> u32))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678, 0x8054_3210, 0xffff_0001])
        .run()
        .assert_same();
    Diff::new(entry!(0x00af_c400, answers::archive_query_three(Ptr, u32, u32) -> u32))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678, 0x8054_3210, 0xffff_0001])
        .run()
        .assert_same();
}

#[test]
fn file_cache_slots() {
    Diff::new(entry!(0x00b0_1c60, answers::cache_slot_08(Ptr)))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b0_1c70, answers::cache_slot_0c(Ptr, u32, u32) -> u32))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678, 0x8054_3210, 0xffff_0001])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b0_1c80, answers::cache_slot_10(Ptr, u32)))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678, 0x8054_3210])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b0_1c90, answers::cache_slot_14(Ptr, u32) -> u32))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678, 0x8054_3210])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b0_1ca0, answers::cache_slot_18(Ptr, u32, u32)))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678, 0x8054_3210, 0xffff_0001])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b0_1cb0, answers::cache_slot_1c(Ptr, u32) -> bool))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678, 0x8054_3210])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b0_1cc0, answers::cache_slot_20(Ptr, u32)))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678, 0x8054_3210])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b0_1cd0, answers::cache_slot_24(Ptr)))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b0_1ce0, answers::cache_slot_28(Ptr, u32)))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678, 0x8054_3210])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b0_1d00, answers::cache_slot_30(Ptr)))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b0_1d10, answers::cache_slot_34(Ptr, u32) -> bool))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678, 0x8054_3210])
        .run()
        .assert_same();
}

#[test]
fn shader_records() {
    Diff::new(entry!(0x00a8_1450, answers::shade_property_rtti(Ptr) -> u32))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a9_9f20, answers::fog_property_rtti(Ptr) -> u32))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b5_7fd0, answers::distant_lod_rtti(Ptr) -> u32))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_06e0, answers::accept_shader() -> bool))
        .family(&DISPATCH)
        .setup(|_, _| vec![])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_0d60, answers::shader_record(Ptr) -> u32))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_5a80, answers::accumulator_rtti(Ptr) -> u32))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_71b0, answers::lighting_property_rtti() -> u32))
        .family(&DISPATCH)
        .setup(|_, _| vec![])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_a660, answers::water_property_rtti(Ptr) -> u32))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b8_11e0, answers::blood_splatter_rtti(Ptr) -> u32))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b8_bd90, answers::image_space_rtti() -> u32))
        .family(&DISPATCH)
        .setup(|_, _| vec![])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b9_aa70, answers::batch_renderer_rtti(Ptr) -> u32))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678])
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_5730, answers::effect_record(Ptr) -> u32))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678])
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_7f10, answers::particle_property_rtti(Ptr) -> u32))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678])
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_8eb0, answers::shader_property_rtti(Ptr) -> u32))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678])
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_3130, answers::material_record() -> u32))
        .family(&DISPATCH)
        .setup(|_, _| vec![])
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_6490, answers::distant_tree_rtti(Ptr) -> u32))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678])
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_c9b0, answers::lighting_shader_rtti(Ptr) -> u32))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678])
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_0f70, answers::bolt_shader_rtti(Ptr) -> u32))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678])
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_d490, answers::first_pass_table_end() -> u32))
        .family(&DISPATCH)
        .setup(|_, _| vec![])
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_f910, answers::second_pass_table_end() -> u32))
        .family(&DISPATCH)
        .setup(|_, _| vec![])
        .run()
        .assert_same();
    Diff::new(entry!(0x00bd_7610, answers::cube_map_camera_rtti(Ptr) -> u32))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678])
        .run()
        .assert_same();
}

#[test]
fn message_paths() {
    Diff::new(entry!(0x00c3_bb80, answers::handler_path() -> u32))
        .family(&DISPATCH)
        .setup(|_, _| vec![])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_bbd0, answers::second_handler_path() -> u32))
        .family(&DISPATCH)
        .setup(|_, _| vec![])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_bc20, answers::third_handler_path() -> u32))
        .family(&DISPATCH)
        .setup(|_, _| vec![])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_bc70, answers::fourth_handler_path() -> u32))
        .family(&DISPATCH)
        .setup(|_, _| vec![])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_bcc0, answers::path_callback()))
        .family(&DISPATCH)
        .setup(|_, _| vec![])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_bcd0, answers::path_status() -> u32))
        .family(&DISPATCH)
        .setup(|_, _| vec![])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_bce0, answers::path_idle()))
        .family(&DISPATCH)
        .setup(|_, _| vec![])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_c070, answers::handler_slot_10(Ptr, u32) -> u32))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678, 0x8054_3210])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_c080, answers::handler_callback_one()))
        .family(&DISPATCH)
        .setup(|_, _| vec![])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_c090, answers::handler_callback_two()))
        .family(&DISPATCH)
        .setup(|_, _| vec![])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_c0a0, answers::handler_callback_three()))
        .family(&DISPATCH)
        .setup(|_, _| vec![])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_c0b0, answers::handler_callback_four()))
        .family(&DISPATCH)
        .setup(|_, _| vec![])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_c200, answers::handler_slot_0c(Ptr) -> u32))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_c230, answers::handler_enabled() -> bool))
        .family(&DISPATCH)
        .setup(|_, _| vec![])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_c240, answers::handler_idle()))
        .family(&DISPATCH)
        .setup(|_, _| vec![])
        .run()
        .assert_same();
}

#[test]
fn scene_records() {
    Diff::new(entry!(0x00c3_b9e0, answers::reference_rtti(Ptr) -> u32))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_ba70, answers::node_references_rtti(Ptr) -> u32))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c4_30a0, answers::flags_identity(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678, 0x8054_3210])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c4_3650, answers::flags_rtti(Ptr) -> u32))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c4_3cf0, answers::value_node_rtti(Ptr) -> u32))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c4_6960, answers::wind_modifier_rtti(Ptr) -> u32))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00c4_f6c0,
        answers::shared_node_copy_members(Ptr, Ptr, Ptr)
    ))
    .family(&DISPATCH)
    .setup(|_, _| vec![0x1234_5678, 0x8054_3210, 0xffff_0001])
    .run()
    .assert_same();
    Diff::new(entry!(0x00c4_f8d0, answers::portal_rtti(Ptr) -> u32))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c5_16f0, answers::particle_manager_rtti(Ptr) -> u32))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c5_3e00, answers::bone_lod_controller_rtti(Ptr) -> u32))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c5_4030, answers::furniture_marker_identity(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678, 0x8054_3210])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c5_4dc0, answers::extra_data_identity(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678, 0x8054_3210])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c5_f560, answers::texture_data_rtti(Ptr) -> u32))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c6_1420, answers::array_element_identity(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678, 0x8054_3210])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c6_1810, answers::array_rtti() -> u32))
        .family(&DISPATCH)
        .setup(|_, _| vec![])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c6_1820, answers::array_identity(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678, 0x8054_3210])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c6_3aa0, answers::parent_velocity_rtti(Ptr) -> u32))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678])
        .run()
        .assert_same();
}
