//! The explored worlds of the functions in `engine_typed::scripts`: what each takes, which callees answer made-up words and
//! the constants it reads.

use super::explore::Arg::{Object, Word};

worlds! {
    script_speak_sound_function: 0x005b_c5f0, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: true,
        answers: [0x005a_ccb0, 0x0040_37d0, 0x0040_6d30, 0x00ec_43fb, 0x0040_6f60, 0x0070_3c00, 0x00ec_408c],
        data: [];
    script_help_function: 0x005b_c950, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: false,
        answers: [0x005a_ccb0, 0x0070_3c00, 0x004b_75a0, 0x0044_a670, 0x004d_9100, 0x0040_4a70, 0x0040_1030, 0x0044_f560, 0x004d_9190, 0x00ec_408c],
        data: [];
    script_toggle_nav_mesh_function: 0x005b_cfe0, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: false,
        answers: [0x005a_ccb0, 0x006a_36e0, 0x006a_5ee0, 0x0045_7070, 0x0058_75a0, 0x006a_37a0],
        data: [];
    fn_005bd240: 0x005b_d240, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: false,
        answers: [0x005a_ccb0, 0x00ec_a4a6, 0x0048_4e60, 0x0048_5d50, 0x006c_0720, 0x006c_1150, 0x00ec_408c],
        data: [];
    fn_005bd300: 0x005b_d300, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: false,
        answers: [0x005a_ccb0, 0x00ec_a4a6, 0x0048_4e60, 0x0048_5d50, 0x006c_0720, 0x006c_1130, 0x00ec_408c],
        data: [];
    script_pick_ref_by_id_function: 0x005b_d410, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: true,
        answers: [0x005a_ccb0, 0x0055_d520, 0x0040_6f60, 0x00a0_d9e0, 0x00a0_f8b0, 0x0070_31e0, 0x0040_37d0],
        data: [(0x0101_2054, 0xbf80_0000), (0x0102_1928, 0x0000_0000), (0x0102_192c, 0x4008_0000), (0x0103_a1c4, 0x4420_0000)];
    script_center_on_cell_function: 0x005b_d5e0, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: false,
        answers: [0x005a_ccb0, 0x0070_3da0, 0x0093_db60, 0x00ec_408c],
        data: [];
    script_center_on_exterior_function: 0x005b_d660, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: false,
        answers: [0x005a_ccb0, 0x0052_8540, 0x0058_75a0, 0x0058_5b30, 0x0046_1330, 0x0070_3da0, 0x0093_db60],
        data: [];
    script_center_on_world_function: 0x005b_d780, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: false,
        answers: [0x005a_ccb0, 0x0052_8540, 0x0058_75a0, 0x0058_5b30, 0x0046_1330, 0x0070_3da0, 0x0093_db60],
        data: [];
    script_get_actor_value_info_function: 0x005b_d960, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: true,
        answers: [0x005a_ccb0, 0x0055_d520, 0x0070_3c00, 0x0066_ed60, 0x0087_f4e0],
        data: [];
    fn_005bdcd0: 0x005b_dcd0, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: false,
        answers: [0x005a_ccb0, 0x00ec_43fb, 0x0070_3c00],
        data: [];
    fn_005bde40: 0x005b_de40, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: false,
        answers: [0x005a_ccb0, 0x00ec_43fb, 0x0070_3c00],
        data: [];
    fn_005bdf20: 0x005b_df20, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: true,
        answers: [0x005a_ccb0, 0x00ec_43fb, 0x0040_8840, 0x0070_3c00],
        data: [];
    script_restore_actor_value_function: 0x005b_e080, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: true,
        answers: [0x005a_ccb0, 0x00ec_43fb, 0x0040_8840, 0x0088_b740, 0x0070_3c00],
        data: [];
    fn_005be190: 0x005b_e190, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: true,
        answers: [0x005a_ccb0, 0x00ec_43fb, 0x0070_3c00],
        data: [];
    fn_005be2a0: 0x005b_e2a0, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: true,
        answers: [0x005a_ccb0, 0x00ec_43fb, 0x008c_7aa0, 0x0087_f9f0, 0x0067_05b0, 0x0040_6ce0, 0x008a_1800, 0x0089_d900, 0x008b_51b0, 0x0087_aff0],
        data: [];
    fn_005be4f0: 0x005b_e4f0, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: true,
        answers: [0x005a_ccb0, 0x0089_d900],
        data: [];
    script_is_limb_gone_function: 0x005b_e760, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: true,
        answers: [0x005a_ccb0, 0x0057_3090, 0x005a_3db0],
        data: [];
    fn_005be870: 0x005b_e870, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: true,
        answers: [],
        data: [];
    fn_005be900: 0x005b_e900, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: true,
        answers: [0x005a_ccb0, 0x0040_4a70, 0x004f_8a30, 0x004f_8940, 0x0070_3c00, 0x00ec_408c],
        data: [];
    fn_005beb00: 0x005b_eb00, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: true,
        answers: [0x005a_ccb0, 0x0040_4a70, 0x004f_8a30, 0x004f_8940, 0x00ec_a6d3, 0x0070_3c00, 0x00ec_a573, 0x005e_0190, 0x00ec_408c],
        data: [];
    fn_005becf0: 0x005b_ecf0, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: true,
        answers: [0x005a_ccb0, 0x0044_f560, 0x005e_02b0, 0x004d_e490, 0x004f_8940, 0x0070_3c00, 0x00ec_408c],
        data: [];
    fn_005bee90: 0x005b_ee90, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: true,
        answers: [0x005a_ccb0, 0x0044_f560, 0x005e_02b0, 0x004d_e490, 0x004f_8940, 0x00ec_a6d3, 0x0070_3c00, 0x00ec_a573, 0x005e_0190, 0x00ec_408c],
        data: [];
    fn_005bf130: 0x005b_f130, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: false,
        answers: [0x005a_ccb0, 0x0044_a670, 0x00ec_7ec0, 0x00b5_57d0, 0x004b_af10, 0x0045_1570, 0x00ec_a6d3, 0x00b5_afc0, 0x00b5_b010, 0x00ec_408c],
        data: [];
    fn_005bf8d0: 0x005b_f8d0, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: true,
        answers: [0x005a_ccb0],
        data: [];
    fn_005bf9e0: 0x005b_f9e0, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: true,
        answers: [0x005a_ccb0],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0103_17c4, 0x4820_0000), (0x0103_a480, 0x0000_0000), (0x0103_a484, 0x4104_0000)];
    fn_005bfaf0: 0x005b_faf0, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: true,
        answers: [0x005a_ccb0],
        data: [];
    script_set_tree_mipmap_bias: 0x005b_fbf0, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: true,
        answers: [0x005a_ccb0, 0x0040_6f60, 0x0040_47f0, 0x0070_3c80, 0x0040_37d0],
        data: [];
    script_force_close_file: 0x005b_fd50, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: false,
        answers: [0x005a_ccb0, 0x0046_2f40, 0x0047_1130, 0x0070_3c00, 0x00ec_408c],
        data: [];
    fn_005bfe90: 0x005b_fe90, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: true,
        answers: [0x004a_37b0, 0x008a_1710, 0x00ec_43fb, 0x008b_a410, 0x0058_e9d0, 0x0052_2ba0, 0x004f_b7a0, 0x004a_4240, 0x0047_6b70, 0x0040_6cc0, 0x004a_3fe0, 0x0045_7070],
        data: [(0x0101_3974, 0x447a_0000), (0x0101_e570, 0x4080_0000), (0x0102_49d8, 0x42b4_0000)];
    fn_005c0300: 0x005c_0300, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: true,
        answers: [0x005a_ccb0],
        data: [(0x0102_31d8, 0x0000_0000), (0x0102_31dc, 0x4070_0000)];
    script_rotate_function: 0x005c_03d0, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: true,
        answers: [0x005a_ccb0, 0x0057_5770, 0x0057_57a0, 0x0057_57d0, 0x0056_fa00, 0x00a5_9c60],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0101_ff48, 0x6000_0000), (0x0101_ff4c, 0x4019_21fb), (0x0102_3128, 0xa000_0000), (0x0102_312c, 0x3f91_df46)];
    script_get_pos_function: 0x005c_0590, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: false,
        answers: [0x005a_ccb0, 0x0059_c0c0],
        data: [];
    script_set_pos_function: 0x005c_05f0, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: true,
        answers: [0x005a_ccb0, 0x0057_2c80, 0x0070_3c00, 0x0087_a8b0, 0x005c_0740],
        data: [];
    script_get_starting_pos_function: 0x005c_08a0, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: false,
        answers: [0x005a_ccb0, 0x0059_c230],
        data: [];
    script_get_angle_function: 0x005c_0900, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: false,
        answers: [0x005a_ccb0, 0x0059_c170],
        data: [];
    script_get_starting_angle_function: 0x005c_0960, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: false,
        answers: [0x005a_ccb0, 0x0059_c2d0],
        data: [];
    script_set_angle_function: 0x005c_09c0, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: true,
        answers: [0x005a_ccb0, 0x0057_2c80, 0x0070_3c00, 0x0087_a8b0, 0x005c_0b10],
        data: [];
    script_set_at_start_function: 0x005c_0bf0, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: true,
        answers: [0x0043_f8d0, 0x00a5_9c60],
        data: [];
    script_play_group_function: 0x005c_0df0, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: true,
        answers: [0x005a_ccb0, 0x00ec_43fb, 0x0089_7910, 0x0049_4740, 0x008a_73e0, 0x008a_7570, 0x0065_3270, 0x0043_8170, 0x0047_a520, 0x0043_81b0, 0x0041_3f40, 0x0040_4dc0, 0x0047_b220, 0x0047_aab0],
        data: [(0x0101_ffa0, 0xa000_0000), (0x0101_ffa4, 0x3fb9_9999), (0x0103_9310, 0x7f7f_ffff)];
    script_play_explosion_function: 0x005c_12a0, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: true,
        answers: [0x0043_b300, 0x0047_a520, 0x0041_3f40, 0x0040_4dc0, 0x0047_b220, 0x0047_aab0, 0x0055_d520],
        data: [(0x0103_9310, 0x7f7f_ffff)];
    script_is_anim_playing_function: 0x005c_14a0, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: true,
        answers: [0x005a_ccb0, 0x0043_8170, 0x0047_a520, 0x0043_81b0, 0x0070_3c00],
        data: [];
    script_start_combat_function: 0x005c_1750, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: false,
        answers: [0x005a_ccb0, 0x00ec_43fb, 0x0093_36c0, 0x0055_d520, 0x0096_f400, 0x0097_fa10, 0x0081_5480],
        data: [];
    script_set_scale_function: 0x005c_1b80, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: true,
        answers: [0x005a_ccb0, 0x0087_a8b0, 0x005c_1c10],
        data: [];
    script_mod_scale_function: 0x005c_1c40, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: true,
        answers: [0x005a_ccb0, 0x005c_1c10],
        data: [(0x0101_1588, 0x0000_0000), (0x0101_158c, 0x3fe0_0000), (0x0101_1590, 0x0000_0000), (0x0101_1594, 0x4000_0000), (0x0101_6248, 0x3f00_0000), (0x0101_62c0, 0x4000_0000)];
    script_add_spell_function: 0x005c_1d40, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: true,
        answers: [0x005a_ccb0, 0x00ec_43fb, 0x0055_d520, 0x0070_3c00, 0x0040_6f60, 0x0070_52f0, 0x0040_37d0],
        data: [(0x0101_62c0, 0x4000_0000)];
    script_remove_spell_function: 0x005c_1f00, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: true,
        answers: [0x005a_ccb0, 0x00ec_43fb, 0x0055_d520, 0x0070_3c00],
        data: [];
    script_cast_immediate_on_self_function: 0x005c_1fe0, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: true,
        answers: [0x005a_ccb0, 0x0081_5b00],
        data: [];
    fn_005c21e0: 0x005c_21e0, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: false,
        answers: [0x005a_ccb0, 0x00ad_73b0, 0x00ad_8830],
        data: [];
    fn_005c22f0: 0x005c_22f0, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: true,
        answers: [0x005a_ccb0, 0x00ad_73b0, 0x00ad_8b60, 0x00ad_8f20, 0x00ad_8830],
        data: [];
    fn_005c2460: 0x005c_2460, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: false,
        answers: [0x005a_ccb0, 0x00ec_408c],
        data: [];
    fn_005c2500: 0x005c_2500, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: true,
        answers: [0x005a_ccb0, 0x00ad_8480],
        data: [];
    fn_005c2580: 0x005c_2580, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: false,
        answers: [0x005a_ccb0],
        data: [];
    script_calc_low_path_to_point_function: 0x005c_25f0, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: true,
        answers: [0x00ec_8660, 0x005a_ccb0, 0x006f_48b0, 0x0050_2670, 0x006d_cd70, 0x006d_4f70, 0x0070_3c00, 0x006d_cee0, 0x006d_cc40, 0x0056_8fa0, 0x006d_d6f0, 0x006b_8340, 0x005e_0510, 0x005e_04c0, 0x006b_8c50, 0x005e_04f0, 0x005e_0540, 0x006b_8420, 0x0045_7990, 0x0056_8e50, 0x0056_9160, 0x0040_4820, 0x0040_37d0, 0x006f_49c0, 0x0048_39c0, 0x008a_0b10, 0x004b_3890, 0x0045_8e20, 0x006f_4930],
        data: [(0x0101_2640, 0x0000_0000), (0x0101_2644, 0x40ac_2000), (0x0101_8f5c, 0x41f0_0000)];
    script_show_vars_function: 0x005c_3450, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: true,
        answers: [0x0056_73c0, 0x0056_73e0, 0x0070_3c00, 0x005a_9480, 0x005a_9140, 0x005a_cc90, 0x0055_d310, 0x004b_f220, 0x004c_8fd0, 0x004c_94f0, 0x004b_de40, 0x004b_dea0],
        data: [];
    script_show_quest_vars_function: 0x005c_3960, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: true,
        answers: [0x005a_ccb0, 0x0059_e300, 0x0070_3c00, 0x005a_9480, 0x005a_9140, 0x005a_cc90],
        data: [];
    script_show_anim_function: 0x005c_3cf0, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: false,
        answers: [0x00ec_43fb, 0x0070_3c00, 0x008a_7570, 0x0055_d520, 0x0049_bd30],
        data: [];
    fn_005d9810: 0x005d_9810, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: true,
        answers: [0x005a_ccb0, 0x008d_1d30, 0x008d_43a0, 0x0056_7dd0, 0x0042_1540, 0x0057_5690, 0x0047_ce10, 0x0057_5d70, 0x0046_98a0, 0x005a_cc70],
        data: [];
    fn_005d9b20: 0x005d_9b20, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: false,
        answers: [0x005a_ccb0, 0x0087_a8b0, 0x005d_9bc0],
        data: [];
    fn_005da2a0: 0x005d_a2a0, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: false,
        answers: [0x005a_ccb0, 0x008c_0460, 0x0097_0b30, 0x0056_7790, 0x0097_0a20],
        data: [];
    fn_005da540: 0x005d_a540, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: false,
        answers: [0x0070_3da0, 0x0070_9470],
        data: [];
    script_show_tutorial_menu: 0x005d_a630, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: false,
        answers: [0x005a_ccb0, 0x007e_8890],
        data: [];
    fn_005da690: 0x005d_a690, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: false,
        answers: [0x005a_ccb0, 0x0060_b240, 0x008d_3fa0],
        data: [];
    fn_005da810: 0x005d_a810, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: false,
        answers: [0x005a_ccb0, 0x0065_70e0, 0x0060_b240, 0x008d_3fa0],
        data: [];
    fn_005dab90: 0x005d_ab90, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: false,
        answers: [0x005a_ccb0],
        data: [];
    fn_005dac80: 0x005d_ac80, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: false,
        answers: [0x005a_ccb0],
        data: [];
    fn_005dad70: 0x005d_ad70, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: false,
        answers: [0x0058_6170, 0x006f_d060],
        data: [];
    fn_005dae10: 0x005d_ae10, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: true,
        answers: [0x005a_ccb0, 0x004b_da70, 0x004b_cf00, 0x004b_cdb0, 0x0041_8520, 0x004b_d030],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0101_2070, 0x0000_0000), (0x0101_2074, 0x3ff0_0000), (0x0101_7a40, 0x0000_0000), (0x0101_7a44, 0x4059_0000)];
    fn_005daf90: 0x005d_af90, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: true,
        answers: [0x005a_ccb0, 0x004b_cdb0, 0x0048_73d0, 0x0041_8520, 0x004b_d030],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0101_7a40, 0x0000_0000), (0x0101_7a44, 0x4059_0000)];
    fn_005db270: 0x005d_b270, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: false,
        answers: [],
        data: [];
    script_draw_skeleton: 0x005d_b290, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: true,
        answers: [0x005a_ccb0, 0x00ec_43fb, 0x008b_d630, 0x00c7_9d60],
        data: [(0x0101_6248, 0x3f00_0000)];
    fn_005db490: 0x005d_b490, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: false,
        answers: [],
        data: [];
    fn_005db6c0: 0x005d_b6c0, [Object(0), Object(1), Word, Word, Object(2), Object(3), Object(4), Object(5)], floats: false,
        answers: [0x0070_3da0],
        data: [];
}
