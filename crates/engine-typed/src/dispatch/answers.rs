//! Fixed answers, identity methods and empty callbacks in Bethesda engine vtables.
//! Slot offsets distinguish the unnamed file cache methods. Their unused words are part of the ABI.
use engine_core::prelude::*;

// Typed from 00a0bbd0
pub fn text_tile_type(_e: &mut Engine, _this: Ptr) -> u32 {
    0x387
}

// Typed from 00a0bbe0
pub fn text_tile_name(_e: &mut Engine, _this: Ptr) -> u32 {
    0x0109_48a0
}

// Typed from 00a0bdc0
pub fn model_tile_type(_e: &mut Engine, _this: Ptr) -> u32 {
    0x388
}

// Typed from 00a0bdd0
pub fn model_tile_name(_e: &mut Engine, _this: Ptr) -> u32 {
    0x0109_48d4
}

// Typed from 00a0c080
pub fn tile_extra_data_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    0x011f_4a80
}

// Typed from 00a11b70
pub fn debug_text_data_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    0x011f_33d4
}

// Typed from 00a1f600
pub fn rect_post_parse(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
) -> u32 {
    0
}

// Typed from 00af2470
pub fn awards_status(_e: &mut Engine, _this: u32) -> u8 {
    0
}

// Typed from 00af2c20
pub fn dlc_callback_one(_e: &mut Engine, _this: u32) {}

// Typed from 00af2c30
pub fn dlc_callback_two(_e: &mut Engine, _this: u32) {}

// Typed from 00af2c50
pub fn dlc_status(_e: &mut Engine, _this: u32, _unused_1: u32, _unused_2: u32) -> u8 {
    0
}

// Typed from 00af2c60
pub fn dlc_callback_three(_e: &mut Engine, _this: u32) {}

// Typed from 00af2c70
pub fn dlc_callback_four(_e: &mut Engine, _this: u32) {}

// Typed from 00af2c80
pub fn dlc_idle(_e: &mut Engine, _this: u32) {}

// Typed from 00af2d30
pub fn utility_callback(_e: &mut Engine) {}

// Typed from 00af2d60
pub fn utility_idle(_e: &mut Engine, _this: u32) {}

// Typed from 00af2ff0
pub fn save_data_status(_e: &mut Engine, _this: u32, _unused_1: u32, _unused_2: u32) -> u8 {
    0
}

// Typed from 00af3940
pub fn cache_drive_idle(_e: &mut Engine, _this: u32) {}

// Typed from 00af3a00
pub fn game_data_idle(_e: &mut Engine, _this: u32) {}

// Typed from 00af3ae0
pub fn disc_boot_idle(_e: &mut Engine, _this: u32) {}

// Typed from 00af3b70
pub fn system_info_idle(_e: &mut Engine, _this: u32) {}

// Typed from 00b008a0
pub fn package_idle(_e: &mut Engine, _this: Ptr) {}

// Typed from 00b008e0
pub fn package_tag(_e: &mut Engine, _this: Ptr) -> u32 {
    0x010a_47b3
}

// Typed from 00b008f0
pub fn package_status(_e: &mut Engine, _this: Ptr) -> u32 {
    0
}

// Typed from 00b01070
pub fn file_idle(_e: &mut Engine, _this: Ptr) {}

// Typed from 00b02710
pub fn ignore_file_words(_e: &mut Engine, _this: u32, _unused_1: u32, _unused_2: u32) {}

// Typed from 00afbf50
pub fn archive_query(_e: &mut Engine, _this: Ptr, _unused_1: u32, _unused_2: u32) -> u32 {
    0
}

// Typed from 00afc3e0
pub fn archive_query_one(_e: &mut Engine, _this: Ptr, _unused_1: u32, _unused_2: u32) -> u32 {
    0
}

// Typed from 00afc3f0
pub fn archive_query_two(_e: &mut Engine, _this: Ptr, _unused_1: u32, _unused_2: u32) -> u32 {
    0
}

// Typed from 00afc400
pub fn archive_query_three(_e: &mut Engine, _this: Ptr, _unused_1: u32, _unused_2: u32) -> u32 {
    0
}

// Typed from 00b01c60
pub fn cache_slot_08(_e: &mut Engine, _this: Ptr) {}

// Typed from 00b01c70
pub fn cache_slot_0c(_e: &mut Engine, _this: Ptr, _unused_1: u32, _unused_2: u32) -> u32 {
    0
}

// Typed from 00b01c80
pub fn cache_slot_10(_e: &mut Engine, _this: Ptr, _unused_1: u32) {}

// Typed from 00b01c90
pub fn cache_slot_14(_e: &mut Engine, _this: Ptr, _unused_1: u32) -> u32 {
    0
}

// Typed from 00b01ca0
pub fn cache_slot_18(_e: &mut Engine, _this: Ptr, _unused_1: u32, _unused_2: u32) {}

// Typed from 00b01cb0
pub fn cache_slot_1c(_e: &mut Engine, _this: Ptr, _unused_1: u32) -> bool {
    false
}

// Typed from 00b01cc0
pub fn cache_slot_20(_e: &mut Engine, _this: Ptr, _unused_1: u32) {}

// Typed from 00b01cd0
pub fn cache_slot_24(_e: &mut Engine, _this: Ptr) {}

// Typed from 00b01ce0
pub fn cache_slot_28(_e: &mut Engine, _this: Ptr, _unused_1: u32) {}

// Typed from 00b01d00
pub fn cache_slot_30(_e: &mut Engine, _this: Ptr) {}

// Typed from 00b01d10
pub fn cache_slot_34(_e: &mut Engine, _this: Ptr, _unused_1: u32) -> bool {
    false
}

// Typed from 00a81450
pub fn shade_property_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    0x011f_5ae0
}

// Typed from 00a99f20
pub fn fog_property_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    0x011f_5f34
}

// Typed from 00b57fd0
pub fn distant_lod_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    0x011f_9648
}

// Typed from 00b606e0
pub fn accept_shader(_e: &mut Engine) -> bool {
    true
}

// Typed from 00b60d60
pub fn shader_record(_e: &mut Engine, _this: Ptr) -> u32 {
    0x011f_9f00
}

// Typed from 00b65a80
pub fn accumulator_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    0x011f_a000
}

// Typed from 00b671b0
pub fn lighting_property_rtti(_e: &mut Engine) -> u32 {
    0x011f_a010
}

// Typed from 00b6a660
pub fn water_property_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    0x011f_a018
}

// Typed from 00b811e0
pub fn blood_splatter_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    0x011f_f0f4
}

// Typed from 00b8bd90
pub fn image_space_rtti(_e: &mut Engine) -> u32 {
    0x0126_f554
}

// Typed from 00b9aa70
pub fn batch_renderer_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    0x011f_fe3c
}

// Typed from 00ba5730
pub fn effect_record(_e: &mut Engine, _this: Ptr) -> u32 {
    0x0120_03f8
}

// Typed from 00ba7f10
pub fn particle_property_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    0x0120_0434
}

// Typed from 00ba8eb0
pub fn shader_property_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    0x0120_0464
}

// Typed from 00bb3130
pub fn material_record(_e: &mut Engine) -> u32 {
    0x0120_0788
}

// Typed from 00bb6490
pub fn distant_tree_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    0x0120_07bc
}

// Typed from 00bbc9b0
pub fn lighting_shader_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    0x0120_1f20
}

// Typed from 00bc0f70
pub fn bolt_shader_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    0x0120_1f5c
}

// Typed from 00bcd490
pub fn first_pass_table_end(_e: &mut Engine) -> u32 {
    0x0120_22b4
}

// Typed from 00bcf910
pub fn second_pass_table_end(_e: &mut Engine) -> u32 {
    0x0120_2328
}

// Typed from 00bd7610
pub fn cube_map_camera_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    0x0120_23e8
}

// Typed from 00c3bb80
pub fn handler_path(_e: &mut Engine) -> u32 {
    0x0120_2c50
}

// Typed from 00c3bbd0
pub fn second_handler_path(_e: &mut Engine) -> u32 {
    0x0120_2b48
}

// Typed from 00c3bc20
pub fn third_handler_path(_e: &mut Engine) -> u32 {
    0x0120_2a40
}

// Typed from 00c3bc70
pub fn fourth_handler_path(_e: &mut Engine) -> u32 {
    0x0120_2938
}

// Typed from 00c3bcc0
pub fn path_callback(_e: &mut Engine) {}

// Typed from 00c3bcd0
pub fn path_status(_e: &mut Engine) -> u32 {
    0
}

// Typed from 00c3bce0
pub fn path_idle(_e: &mut Engine) {}

// Typed from 00c3c070
pub fn handler_slot_10(_e: &mut Engine, _this: Ptr, _unused_1: u32) -> u32 {
    0
}

// Typed from 00c3c080
pub fn handler_callback_one(_e: &mut Engine) {}

// Typed from 00c3c090
pub fn handler_callback_two(_e: &mut Engine) {}

// Typed from 00c3c0a0
pub fn handler_callback_three(_e: &mut Engine) {}

// Typed from 00c3c0b0
pub fn handler_callback_four(_e: &mut Engine) {}

// Typed from 00c3c200
pub fn handler_slot_0c(_e: &mut Engine, _this: Ptr) -> u32 {
    0
}

// Typed from 00c3c230
pub fn handler_enabled(_e: &mut Engine) -> bool {
    false
}

// Typed from 00c3c240
pub fn handler_idle(_e: &mut Engine) {}

// Typed from 00c3b9e0
pub fn reference_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    0x0120_43dc
}

// Typed from 00c3ba70
pub fn node_references_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    0x0120_43e4
}

// Typed from 00c430a0
pub fn flags_identity(_e: &mut Engine, this: Ptr, _unused_1: u32) -> Ptr {
    this
}

// Typed from 00c43650
pub fn flags_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    0x0120_2de0
}

// Typed from 00c43cf0
pub fn value_node_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    0x0120_2de8
}

// Typed from 00c46960
pub fn wind_modifier_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    0x0120_2e60
}

// Typed from 00c4f6c0
pub fn shared_node_copy_members(_e: &mut Engine, _this: Ptr, _unused_1: Ptr, _unused_2: Ptr) {}

// Typed from 00c4f8d0
pub fn portal_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    0x0120_30b8
}

// Typed from 00c516f0
pub fn particle_manager_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    0x0120_3110
}

// Typed from 00c53e00
pub fn bone_lod_controller_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    0x0120_31b8
}

// Typed from 00c54030
pub fn furniture_marker_identity(_e: &mut Engine, this: Ptr, _unused_1: u32) -> Ptr {
    this
}

// Typed from 00c54dc0
pub fn extra_data_identity(_e: &mut Engine, this: Ptr, _unused_1: u32) -> Ptr {
    this
}

// Typed from 00c5f560
pub fn texture_data_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    0x0120_4378
}

// Typed from 00c61420
pub fn array_element_identity(_e: &mut Engine, this: Ptr, _unused_1: u32) -> Ptr {
    this
}

// Typed from 00c61810
pub fn array_rtti(_e: &mut Engine) -> u32 {
    0x0120_43a4
}

// Typed from 00c61820
pub fn array_identity(_e: &mut Engine, this: Ptr, _unused_1: u32) -> Ptr {
    this
}

// Typed from 00c63aa0
pub fn parent_velocity_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    0x0120_43c8
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a0_bbd0, text_tile_type(Ptr) -> u32),
        entry!(0x00a0_bbe0, text_tile_name(Ptr) -> u32),
        entry!(0x00a0_bdc0, model_tile_type(Ptr) -> u32),
        entry!(0x00a0_bdd0, model_tile_name(Ptr) -> u32),
        entry!(0x00a0_c080, tile_extra_data_rtti(Ptr) -> u32),
        entry!(0x00a1_1b70, debug_text_data_rtti(Ptr) -> u32),
        entry!(0x00a1_f600, rect_post_parse(Ptr, u32, u32, u32) -> u32),
        entry!(0x00af_2470, awards_status(u32) -> u8),
        entry!(0x00af_2c20, dlc_callback_one(u32)),
        entry!(0x00af_2c30, dlc_callback_two(u32)),
        entry!(0x00af_2c50, dlc_status(u32, u32, u32) -> u8),
        entry!(0x00af_2c60, dlc_callback_three(u32)),
        entry!(0x00af_2c70, dlc_callback_four(u32)),
        entry!(0x00af_2c80, dlc_idle(u32)),
        entry!(0x00af_2d30, utility_callback()),
        entry!(0x00af_2d60, utility_idle(u32)),
        entry!(0x00af_2ff0, save_data_status(u32, u32, u32) -> u8),
        entry!(0x00af_3940, cache_drive_idle(u32)),
        entry!(0x00af_3a00, game_data_idle(u32)),
        entry!(0x00af_3ae0, disc_boot_idle(u32)),
        entry!(0x00af_3b70, system_info_idle(u32)),
        entry!(0x00b0_08a0, package_idle(Ptr)),
        entry!(0x00b0_08e0, package_tag(Ptr) -> u32),
        entry!(0x00b0_08f0, package_status(Ptr) -> u32),
        entry!(0x00b0_1070, file_idle(Ptr)),
        entry!(0x00b0_2710, ignore_file_words(u32, u32, u32)),
        entry!(0x00af_bf50, archive_query(Ptr, u32, u32) -> u32),
        entry!(0x00af_c3e0, archive_query_one(Ptr, u32, u32) -> u32),
        entry!(0x00af_c3f0, archive_query_two(Ptr, u32, u32) -> u32),
        entry!(0x00af_c400, archive_query_three(Ptr, u32, u32) -> u32),
        entry!(0x00b0_1c60, cache_slot_08(Ptr)),
        entry!(0x00b0_1c70, cache_slot_0c(Ptr, u32, u32) -> u32),
        entry!(0x00b0_1c80, cache_slot_10(Ptr, u32)),
        entry!(0x00b0_1c90, cache_slot_14(Ptr, u32) -> u32),
        entry!(0x00b0_1ca0, cache_slot_18(Ptr, u32, u32)),
        entry!(0x00b0_1cb0, cache_slot_1c(Ptr, u32) -> bool),
        entry!(0x00b0_1cc0, cache_slot_20(Ptr, u32)),
        entry!(0x00b0_1cd0, cache_slot_24(Ptr)),
        entry!(0x00b0_1ce0, cache_slot_28(Ptr, u32)),
        entry!(0x00b0_1d00, cache_slot_30(Ptr)),
        entry!(0x00b0_1d10, cache_slot_34(Ptr, u32) -> bool),
        entry!(0x00a8_1450, shade_property_rtti(Ptr) -> u32),
        entry!(0x00a9_9f20, fog_property_rtti(Ptr) -> u32),
        entry!(0x00b5_7fd0, distant_lod_rtti(Ptr) -> u32),
        entry!(0x00b6_06e0, accept_shader() -> bool),
        entry!(0x00b6_0d60, shader_record(Ptr) -> u32),
        entry!(0x00b6_5a80, accumulator_rtti(Ptr) -> u32),
        entry!(0x00b6_71b0, lighting_property_rtti() -> u32),
        entry!(0x00b6_a660, water_property_rtti(Ptr) -> u32),
        entry!(0x00b8_11e0, blood_splatter_rtti(Ptr) -> u32),
        entry!(0x00b8_bd90, image_space_rtti() -> u32),
        entry!(0x00b9_aa70, batch_renderer_rtti(Ptr) -> u32),
        entry!(0x00ba_5730, effect_record(Ptr) -> u32),
        entry!(0x00ba_7f10, particle_property_rtti(Ptr) -> u32),
        entry!(0x00ba_8eb0, shader_property_rtti(Ptr) -> u32),
        entry!(0x00bb_3130, material_record() -> u32),
        entry!(0x00bb_6490, distant_tree_rtti(Ptr) -> u32),
        entry!(0x00bb_c9b0, lighting_shader_rtti(Ptr) -> u32),
        entry!(0x00bc_0f70, bolt_shader_rtti(Ptr) -> u32),
        entry!(0x00bc_d490, first_pass_table_end() -> u32),
        entry!(0x00bc_f910, second_pass_table_end() -> u32),
        entry!(0x00bd_7610, cube_map_camera_rtti(Ptr) -> u32),
        entry!(0x00c3_bb80, handler_path() -> u32),
        entry!(0x00c3_bbd0, second_handler_path() -> u32),
        entry!(0x00c3_bc20, third_handler_path() -> u32),
        entry!(0x00c3_bc70, fourth_handler_path() -> u32),
        entry!(0x00c3_bcc0, path_callback()),
        entry!(0x00c3_bcd0, path_status() -> u32),
        entry!(0x00c3_bce0, path_idle()),
        entry!(0x00c3_c070, handler_slot_10(Ptr, u32) -> u32),
        entry!(0x00c3_c080, handler_callback_one()),
        entry!(0x00c3_c090, handler_callback_two()),
        entry!(0x00c3_c0a0, handler_callback_three()),
        entry!(0x00c3_c0b0, handler_callback_four()),
        entry!(0x00c3_c200, handler_slot_0c(Ptr) -> u32),
        entry!(0x00c3_c230, handler_enabled() -> bool),
        entry!(0x00c3_c240, handler_idle()),
        entry!(0x00c3_b9e0, reference_rtti(Ptr) -> u32),
        entry!(0x00c3_ba70, node_references_rtti(Ptr) -> u32),
        entry!(0x00c4_30a0, flags_identity(Ptr, u32) -> Ptr),
        entry!(0x00c4_3650, flags_rtti(Ptr) -> u32),
        entry!(0x00c4_3cf0, value_node_rtti(Ptr) -> u32),
        entry!(0x00c4_6960, wind_modifier_rtti(Ptr) -> u32),
        entry!(0x00c4_f6c0, shared_node_copy_members(Ptr, Ptr, Ptr)),
        entry!(0x00c4_f8d0, portal_rtti(Ptr) -> u32),
        entry!(0x00c5_16f0, particle_manager_rtti(Ptr) -> u32),
        entry!(0x00c5_3e00, bone_lod_controller_rtti(Ptr) -> u32),
        entry!(0x00c5_4030, furniture_marker_identity(Ptr, u32) -> Ptr),
        entry!(0x00c5_4dc0, extra_data_identity(Ptr, u32) -> Ptr),
        entry!(0x00c5_f560, texture_data_rtti(Ptr) -> u32),
        entry!(0x00c6_1420, array_element_identity(Ptr, u32) -> Ptr),
        entry!(0x00c6_1810, array_rtti() -> u32),
        entry!(0x00c6_1820, array_identity(Ptr, u32) -> Ptr),
        entry!(0x00c6_3aa0, parent_velocity_rtti(Ptr) -> u32),
    ]
}
