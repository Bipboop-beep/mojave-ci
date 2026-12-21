//! The explored worlds of the functions in `engine_typed::magic`: what each takes, which callees answer made-up words and
//! the constants it reads.

use super::explore::Arg::{Float, Object, Small, Word};
use super::worlds;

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
}
