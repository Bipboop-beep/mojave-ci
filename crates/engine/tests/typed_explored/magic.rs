//! The explored worlds of the functions in `engine_typed::magic`: what each takes, which callees answer made-up words and
//! the constants it reads.

use super::explore::Arg::{Float, Object, Small, Word};

worlds! {
    setting_collection_map_get_viewer_strings: 0x0040_4fd0, [Object(0), Object(1)], floats: false,
        answers: [0x004b_9ba0, 0x006b_7f20, 0x00c3_3280],
        data: [];
    setting_collection_map_write_settings: 0x0040_50a0, [Object(0)], floats: false,
        answers: [0x004b_9ba0, 0x006b_7f20],
        data: [];
    setting_collection_map_read_settings: 0x0040_5120, [Object(0)], floats: false,
        answers: [0x004b_9ba0, 0x006b_7f20],
        data: [];
    fn_00405250: 0x0040_5250, [Object(0)], floats: false,
        answers: [0x00aa_10f0, 0x0040_5310],
        data: [];
    fn_0040dee0: 0x0040_dee0, [Word], floats: true,
        answers: [],
        data: [];
    fn_00683900: 0x0068_3900, [Object(0), Word, Float, Word, Word, Word, Word, Word, Word, Word, Word, Float, Float, Word], floats: true,
        answers: [0x0068_27b0, 0x0063_3c90, 0x0066_b0d0],
        data: [];
    fn_00683a70: 0x0068_3a70, [Object(0), Word, Word, Word, Word, Word, Word], floats: true,
        answers: [],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0101_2070, 0x0000_0000), (0x0101_2074, 0x3ff0_0000), (0x0101_ffa0, 0xa000_0000), (0x0101_ffa4, 0x3fb9_9999)];
    fn_00683c10: 0x0068_3c10, [Object(0)], floats: true,
        answers: [0x0045_bad0, 0x004b_45b0, 0x004b_4500, 0x00c4_b600, 0x0043_f8d0, 0x00a6_7360, 0x00a6_7410, 0x00a6_75b0, 0x00a6_7720, 0x00a6_74b0, 0x00a6_7530, 0x0040_3d30, 0x00ec_782f, 0x0040_1050, 0x0068_5d70, 0x00a5_82f0, 0x0068_5d20, 0x0040_8840, 0x0068_3a70, 0x00aa_1070, 0x0040_1460, 0x0040_1030, 0x00aa_13e0, 0x00a8_1f90, 0x0068_7d90, 0x00a6_73d0],
        data: [(0x00fd_f0c8, 0x00d8_0fd8), (0x0101_1588, 0x0000_0000), (0x0101_158c, 0x3fe0_0000), (0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0102_31d8, 0x0000_0000), (0x0102_31dc, 0x4070_0000), (0x0103_0f28, 0xeb1c_432d), (0x0103_0f2c, 0x3f1a_36e2)];
    fn_00685ef0: 0x0068_5ef0, [Object(0)], floats: true,
        answers: [0x0045_bad0, 0x004b_45b0, 0x004b_4500, 0x00c4_b600, 0x0043_f8d0, 0x0040_3d30, 0x00ec_782f, 0x0040_1050, 0x0068_7d40, 0x00a5_82f0, 0x0068_5d20, 0x0040_8840, 0x0068_3a70, 0x00aa_1070, 0x0040_1460, 0x00aa_13e0, 0x00a8_1f90, 0x0040_1030, 0x0068_7d90],
        data: [(0x00fd_f0c8, 0x00d8_0fd8), (0x0101_1588, 0x0000_0000), (0x0101_158c, 0x3fe0_0000), (0x0102_31d8, 0x0000_0000), (0x0102_31dc, 0x4070_0000)];
    fn_00687d90: 0x0068_7d90, [Object(0), Word, Small, Small, Word, Word, Word, Word, Word, Word], floats: true,
        answers: [0x00aa_13e0, 0x00a7_4410, 0x00a5_b950, 0x00bb_4080, 0x0043_9410, 0x0063_3c90, 0x0043_b300, 0x0066_b0d0, 0x00a8_54c0, 0x0068_8470, 0x004a_ddc0, 0x004a_dde0, 0x00a8_1f90, 0x00a8_4980, 0x0044_0490, 0x00a5_a040, 0x00b5_7e30, 0x0045_cec0],
        data: [];
    bs_temp_effect_geometry_decal_get_save_size: 0x0068_8a10, [Object(0)], floats: false,
        answers: [0x0048_39c0],
        data: [];
    bs_temp_effect_geometry_decal_save_game: 0x0068_8b00, [Object(0)], floats: false,
        answers: [0x0085_79b0, 0x0048_39c0],
        data: [];
    bs_temp_effect_geometry_decal_load_game: 0x0068_8c90, [Object(0)], floats: false,
        answers: [0x0085_79e0, 0x0048_39c0],
        data: [];
    magic_hit_effect_update: 0x0081_b860, [Object(0), Float], floats: true,
        answers: [],
        data: [];
    magic_hit_effect_instantiate_hit_effects: 0x0081_b8e0, [Word], floats: false,
        answers: [0x0082_2b40, 0x00ec_43fb, 0x00aa_13e0, 0x0081_c630, 0x0097_3fd0, 0x0081_f350, 0x005a_e3d0],
        data: [];
    magic_light_init: 0x0081_c030, [Object(0), Word, Word], floats: true,
        answers: [0x0048_39c0, 0x00ec_43fb, 0x00aa_13e0, 0x00a7_d670, 0x0066_b0d0, 0x00b5_c940],
        data: [(0x0101_3d84, 0x43fa_0000), (0x0102_3cd8, 0x437f_0000)];
    fn_0081c320: 0x0081_c320, [Object(0), Float], floats: true,
        answers: [0x0050_de20],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0101_2070, 0x0000_0000), (0x0101_2074, 0x3ff0_0000), (0x0101_e568, 0x0000_0000), (0x0101_e56c, 0x406f_e000)];
    magic_model_hit_effect_update: 0x0081_cc70, [Object(0), Float], floats: true,
        answers: [0x0081_b860, 0x0065_3270, 0x0043_8170, 0x0047_a520, 0x0043_81b0],
        data: [(0x0101_1590, 0x0000_0000), (0x0101_1594, 0x4000_0000)];
    magic_model_hit_effect_update_position: 0x0081_ce20, [Object(0)], floats: true,
        answers: [0x0081_bc70],
        data: [(0x0102_40c0, 0x0000_0000), (0x0102_40c4, 0x4050_0000)];
    magic_model_hit_effect_get_save_size: 0x0081_d0b0, [Object(0), Word, Word], floats: false,
        answers: [0x0065_3270, 0x0055_fdb0],
        data: [];
    magic_model_hit_effect_save_game: 0x0081_d150, [Object(0), Word, Word], floats: true,
        answers: [0x0081_bd80, 0x0065_3270, 0x0055_fdb0, 0x0085_79b0, 0x00ec_43fb, 0x0055_fe70],
        data: [(0x0101_2054, 0xbf80_0000)];
    magic_model_hit_effect_load_game: 0x0081_d2a0, [Object(0), Word, Word], floats: false,
        answers: [0x0081_bde0, 0x0044_4040, 0x0085_79e0, 0x0040_1460],
        data: [];
    magic_model_hit_effect_finish_init_load_game: 0x0081_d3b0, [Object(0), Word, Word, Word], floats: true,
        answers: [0x0085_79e0, 0x0065_3270, 0x00ec_43fb, 0x0055_ffa0, 0x0040_1030],
        data: [(0x0101_2054, 0xbf80_0000)];
    magic_model_hit_effect_get_save_size_ov2: 0x0081_d5d0, [Object(0)], floats: false,
        answers: [0x0044_a670],
        data: [];
    magic_model_hit_effect_save_game_ov3: 0x0081_d800, [Object(0), Word], floats: true,
        answers: [0x0081_be80, 0x0086_5e70, 0x0065_3270, 0x0086_5f20, 0x0056_3f30, 0x0086_5ff0],
        data: [(0x0101_2054, 0xbf80_0000)];
    magic_model_hit_effect_load_game_ov3: 0x0081_d920, [Object(0), Word], floats: false,
        answers: [0x0081_bed0, 0x0086_49a0, 0x0086_55a0, 0x0044_4040],
        data: [];
    magic_model_hit_effect_finish_load_game: 0x0081_d9f0, [Object(0), Word], floats: true,
        answers: [0x0065_3270, 0x0086_4e20, 0x0056_4010, 0x0081_db60, 0x0043_5b20],
        data: [(0x0101_2054, 0xbf80_0000)];
    magic_projectile_magic_projectile: 0x0081_dd00, [Object(0), Word, Word, Word, Word, Word, Word, Word, Word, Word, Word], floats: true,
        answers: [0x0092_eb50, 0x008d_7510, 0x0057_5830, 0x0057_5700, 0x0093_0700, 0x0081_e310, 0x0057_5690],
        data: [];
    magic_projectile_process: 0x0081_df60, [Object(0), Word], floats: true,
        answers: [],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0102_90d0, 0x4000_0000), (0x0102_90d4, 0x3fd3_3333)];
    magic_projectile_launch: 0x0081_e040, [Word, Word, Word, Word, Word, Word, Word, Word, Word, Word, Word, Word], floats: false,
        answers: [0x0080_f810, 0x0081_1980, 0x0081_9360, 0x0082_2920, 0x0096_d450],
        data: [];
    magic_projectile_get_dummy_object_reference: 0x0081_e310, [], floats: false,
        answers: [0x0050_26b0, 0x0046_03b0],
        data: [];
    fn_0081e570: 0x0081_e570, [Object(0), Word], floats: true,
        answers: [0x0081_e440, 0x0057_0f70, 0x0056_fa00, 0x00c6_bd00, 0x00a5_bdd0, 0x0057_7e20, 0x0056_59f0, 0x0044_0490],
        data: [];
    magic_projectile_check_shot_behind_wall: 0x0081_eba0, [Object(0)], floats: true,
        answers: [0x004a_3c20, 0x0093_06d0, 0x0070_c440, 0x0093_1ed0, 0x004a_3da0, 0x004a_3eb0, 0x004a_3a70, 0x0045_43c0, 0x0069_6c30, 0x004b_5820, 0x0056_f930, 0x004a_3bc0, 0x00ec_408c],
        data: [];
    magic_spray_projectile_magic_spray_projectile: 0x0082_2920, [Object(0), Word, Word, Word, Word, Word, Word, Word, Word, Word, Word], floats: false,
        answers: [0x0081_dd00, 0x0093_0c70],
        data: [];
    paralysis_effect_start: 0x0082_63c0, [Object(0)], floats: false,
        answers: [0x0082_2b40, 0x0093_4250, 0x0082_c000],
        data: [];
    paralysis_effect_update: 0x0082_6430, [Object(0), Float], floats: true,
        answers: [0x0082_c660, 0x0082_2b40, 0x0080_4210],
        data: [];
    fn_008265b0: 0x0082_65b0, [Object(0), Word, Word, Word], floats: true,
        answers: [0x0080_3d30],
        data: [];
    reanimate_effect_copy: 0x0082_66a0, [Object(0)], floats: true,
        answers: [0x0082_65b0],
        data: [];
    reanimate_effect_start: 0x0082_67b0, [Object(0)], floats: true,
        answers: [0x0080_4210, 0x0082_2b40, 0x008a_1800, 0x008a_cf10, 0x0057_5830, 0x008a_6840, 0x0056_59f0, 0x008b_0bd0, 0x0067_0b90, 0x0067_0fc0, 0x00c6_a350, 0x0043_8170, 0x0043_81b0, 0x0043_b610, 0x0056_0bc0, 0x0056_0c20],
        data: [];
    reanimate_effect_update: 0x0082_6be0, [Object(0), Float], floats: true,
        answers: [0x0082_2b40, 0x0081_5410, 0x0080_4210, 0x004a_3e00, 0x005d_bf20, 0x005d_bf70, 0x0056_0bc0, 0x004b_5550, 0x00a5_9780, 0x0056_dff0, 0x0082_7200, 0x00cb_2850, 0x00c8_de20, 0x008b_0b00, 0x0049_4740, 0x00c9_bdf0, 0x0041_d490, 0x00c6_a350, 0x00ec_43fb, 0x0060_a950, 0x008a_dcb0, 0x008a_1800, 0x008a_cf10, 0x0080_b850, 0x0080_b8f0, 0x00ec_408c],
        data: [(0x0101_1590, 0x0000_0000), (0x0101_1594, 0x4000_0000), (0x0101_2070, 0x0000_0000), (0x0101_2074, 0x3ff0_0000), (0x0101_6248, 0x3f00_0000), (0x0101_6410, 0x42c8_0000), (0x0101_db80, 0x0000_0000), (0x0101_db84, 0x4010_0000), (0x0102_0998, 0x0000_0000), (0x0102_099c, 0x4014_0000)];
    reanimate_effect_finish: 0x0082_7230, [Object(0)], floats: true,
        answers: [0x0082_2b40, 0x008a_cf10, 0x0089_d900, 0x0081_5410, 0x0080_b9e0],
        data: [];
    reanimate_effect_finish_init_load_game: 0x0082_7580, [Object(0), Word], floats: false,
        answers: [0x0080_5760, 0x008a_dcb0, 0x00c6_a350, 0x0043_8170, 0x0043_81b0, 0x0043_b610],
        data: [];
    fn_0081f580: 0x0081_f580, [Object(0), Word, Word, Float], floats: true,
        answers: [0x0081_b700, 0x0082_2530, 0x0063_3c90, 0x0082_2580, 0x0066_b0d0, 0x0044_7080],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0101_6970, 0x7f7f_ffff)];
    magic_shader_hit_effect_update: 0x0082_0f30, [Object(0), Float], floats: true,
        answers: [0x0081_b860, 0x008c_4850, 0x008c_4890, 0x008c_4640, 0x0043_b300, 0x0050_7da0, 0x00ba_7b60, 0x00b6_bb30, 0x0044_0490, 0x0050_7e30],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0101_3ea4, 0x3c23_d70a), (0x0101_a6b0, 0x0000_0000), (0x0101_a6b4, 0xbff0_0000), (0x0106_682c, 0x3f7d_70a4), (0x0106_d508, 0x8000_0000), (0x0106_d50c, 0x3fef_ae14)];
    magic_shader_hit_effect_reset_alpha_timer: 0x0082_16c0, [Object(0)], floats: true,
        answers: [0x00ba_6cf0],
        data: [];
    magic_shader_hit_effect_update_position: 0x0082_17e0, [Object(0)], floats: true,
        answers: [0x0082_0c10, 0x0065_3270, 0x004b_45b0, 0x0043_f8d0, 0x004b_4500, 0x00a5_9c60, 0x0081_bc70],
        data: [];
    magic_shader_hit_effect_load_game: 0x0082_1ed0, [Object(0), Word, Word], floats: false,
        answers: [0x0081_bde0, 0x0085_79e0, 0x0085_7aa0, 0x0048_39c0, 0x00ec_43fb],
        data: [];
    fn_0068cb60: 0x0068_cb60, [Object(0), Word, Object(1), Object(2), Object(3)], floats: true,
        answers: [0x00aa_42e0, 0x00aa_54a0, 0x004a_1ff0, 0x00aa_1070, 0x0040_3d30, 0x0045_7990, 0x0049_e2f0, 0x007c_b2e0],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0101_3ea4, 0x3c23_d70a), (0x010a_2720, 0x0000_0004)];
    fn_0040e280: 0x0040_e280, [Object(0)], floats: false,
        answers: [],
        data: [];
    fn_0040e3c0: 0x0040_e3c0, [Object(0), Word], floats: false,
        answers: [0x00ec_43fb],
        data: [];
    open_effect_start: 0x0082_6190, [Object(0)], floats: false,
        answers: [0x00ec_43fb, 0x0056_9160, 0x0056_91b0, 0x0056_92a0],
        data: [];
}
