//! The explored worlds of the functions in `engine_typed::forms`: what each takes, which callees answer made-up words and
//! the constants it reads.

use super::explore::Arg::{Float, Object, Small, Word};
use super::worlds;

worlds! {
    fn_004619b0: 0x0046_19b0, [Object(0)], floats: false,
        answers: [0x0060_0bc0, 0x0040_4dc0, 0x0096_ae90],
        data: [];
    fn_00463070: 0x0046_3070, [Object(0), Small], floats: false,
        answers: [0x0045_39a0, 0x0047_1400, 0x0047_1870, 0x0047_38a0, 0x0047_1a60, 0x0043_b2b0, 0x0047_1af0, 0x0046_01a0, 0x0090_5330, 0x0063_f7b0, 0x0047_0c70, 0x0040_6d30, 0x0040_6d00, 0x00af_5320, 0x00af_4be0, 0x0046_a370, 0x0046_50a0, 0x0046_7780, 0x0086_7890, 0x0061_ba10, 0x0061_a5a0, 0x0045_af00, 0x0058_d680, 0x0058_db10, 0x005f_fc20, 0x0058_b970, 0x0040_8df0, 0x0041_3f40, 0x005f_d850, 0x0046_fb50, 0x008d_50e0, 0x00ec_408c],
        data: [(0x00fd_f064, 0x00d8_0e0e), (0x00fd_f068, 0x00d8_0e1a), (0x00fd_f070, 0x00d8_0e3c)];
    fn_0046a080: 0x0046_a080, [Object(0), Word, Object(1), Object(2), Word, Word], floats: true,
        answers: [0x0058_75a0, 0x009b_ca60],
        data: [];
    fn_0046a190: 0x0046_a190, [Object(0), Word, Object(1), Object(2), Word, Word], floats: true,
        answers: [0x0058_75a0, 0x0057_5d70, 0x00a5_9780, 0x009a_c9c0, 0x0056_5480, 0x0041_d390],
        data: [];
    fn_00477970: 0x0047_7970, [Object(0), Small, Float, Float, Object(1)], floats: true,
        answers: [],
        data: [(0x0101_2054, 0xbf80_0000), (0x0101_7a40, 0x0000_0000), (0x0101_7a44, 0x4059_0000)];
    fn_00512d40: 0x0051_2d40, [Object(0), Word], floats: false,
        answers: [0x0048_7f50],
        data: [];
    fn_00519040: 0x0051_9040, [Object(0), Word], floats: true,
        answers: [0x0050_ee20, 0x00ad_8100, 0x00a5_c570, 0x00aa_13e0, 0x008d_15d0, 0x00a5_bdd0, 0x00c4_2f70, 0x00a5_bc40, 0x00a5_c480],
        data: [];
    fn_00513fa0: 0x0051_3fa0, [Object(0), Word], floats: false,
        answers: [0x00ec_43fb, 0x0048_51b0, 0x0040_1030, 0x0047_0470, 0x0047_02f0, 0x005a_e3d0],
        data: [];
    fn_00514220: 0x0051_4220, [Object(0), Word], floats: false,
        answers: [0x00ec_43fb, 0x0048_5270, 0x00ec_4835],
        data: [];
    fn_0051b280: 0x0051_b280, [Object(0), Object(1)], floats: false,
        answers: [0x0047_2660, 0x0048_5110, 0x0047_26b0, 0x00ec_5ec0, 0x0047_2890, 0x0048_92d0, 0x0048_a7b0, 0x0047_27f0, 0x0047_26f0, 0x00ec_408c],
        data: [];
    fn_0051b4b0: 0x0051_b4b0, [Object(0)], floats: false,
        answers: [0x0048_55a0, 0x0048_a520, 0x0048_58f0, 0x0048_5910, 0x0048_5680],
        data: [];
    fn_004b1e80: 0x004b_1e80, [Object(0), Object(1), Object(2), Object(3)], floats: true,
        answers: [0x004a_0c10, 0x0045_7990],
        data: [(0x0101_2070, 0x0000_0000), (0x0101_2074, 0x3ff0_0000), (0x0101_6970, 0x7f7f_ffff)];
    fn_004b9a20: 0x004b_9a20, [Object(0), Word, Word, Word, Word], floats: false,
        answers: [],
        data: [];
    fn_004b9bf0: 0x004b_9bf0, [Object(0), Object(1), Object(2), Object(3)], floats: false,
        answers: [],
        data: [];
    fn_0057d0a0: 0x0057_d0a0, [Float, Float, Float, Word, Word, Word, Float], floats: true,
        answers: [0x00b6_2970, 0x0057_cf00, 0x00aa_13e0, 0x00a5_ecb0, 0x00a5_b950, 0x0045_1900, 0x0054_fb70, 0x0057_d4f0, 0x00b6_1570, 0x00b5_d9f0, 0x00a5_9c60, 0x00a5_a040],
        data: [(0x0101_1588, 0x0000_0000), (0x0101_158c, 0x3fe0_0000), (0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000)];
    fn_004bf4b0: 0x004b_f4b0, [Object(0), Word], floats: false,
        answers: [0x004c_a200, 0x004c_a330, 0x0042_de90, 0x004b_f630, 0x0044_59e0],
        data: [];
    fn_004bf660: 0x004b_f660, [Object(0), Word, Word], floats: false,
        answers: [0x0040_3d30, 0x004c_a200, 0x004c_a330, 0x0042_de90, 0x0044_59e0, 0x004b_f630],
        data: [];
    fn_00509f80: 0x0050_9f80, [Object(0), Object(1)], floats: false,
        answers: [0x0047_2660, 0x0040_3d30, 0x0048_5110, 0x0047_26b0, 0x00ec_5ec0, 0x0047_2890, 0x0048_92d0, 0x0048_61f0, 0x0050_a120, 0x0047_26f0, 0x00ec_408c],
        data: [];
    fn_0050a2a0: 0x0050_a2a0, [Object(0), Word], floats: true,
        answers: [0x00ec_43fb, 0x0048_5270],
        data: [];
    fn_0050a930: 0x0050_a930, [Object(0), Object(1)], floats: false,
        answers: [0x0047_2660, 0x0048_5110, 0x0047_26b0, 0x00ec_5ec0, 0x0047_2890, 0x0040_3d30, 0x0048_7a60, 0x0040_e780, 0x0047_27f0, 0x0048_92d0, 0x0048_a7b0, 0x0047_26f0, 0x00ec_408c],
        data: [];
    fn_0050af60: 0x0050_af60, [Object(0), Object(1)], floats: false,
        answers: [0x0047_2660, 0x0048_5110, 0x0047_26b0, 0x00ec_5ec0, 0x0047_2890, 0x0040_3d30, 0x0048_7a60, 0x0040_e780, 0x0047_27f0, 0x0048_92d0, 0x0048_a7b0, 0x0047_26f0, 0x00ec_408c],
        data: [];
    fn_0050b560: 0x0050_b560, [Object(0), Object(1)], floats: false,
        answers: [0x0047_2660, 0x0048_5110, 0x0047_26b0, 0x00ec_5ec0, 0x0047_2890, 0x0040_3d30, 0x0048_7a60, 0x0040_e780, 0x0047_27f0, 0x0047_26f0, 0x00ec_408c],
        data: [];
    fn_0050ba30: 0x0050_ba30, [Object(0), Object(1)], floats: false,
        answers: [0x0047_2660, 0x0048_5110, 0x0047_26b0, 0x00ec_5ec0, 0x0047_2890, 0x0040_3d30, 0x0048_7a60, 0x0040_e780, 0x0047_27f0, 0x0047_26f0, 0x00ec_408c],
        data: [];
    fn_0050bd60: 0x0050_bd60, [Object(0), Word, Small, Word, Word, Small], floats: false,
        answers: [0x0048_7f50, 0x00ec_43fb, 0x0040_65e0],
        data: [];
    fn_0050bf90: 0x0050_bf90, [Object(0), Word, Small], floats: false,
        answers: [0x0050_bd60, 0x00ec_43fb],
        data: [];
    fn_0050c1d0: 0x0050_c1d0, [Object(0), Word], floats: false,
        answers: [0x0050_c000, 0x005f_65d0, 0x005a_e3d0, 0x0047_0470, 0x0047_02f0],
        data: [];
    fn_00555c20: 0x0055_5c20, [], floats: true,
        answers: [0x0087_9ca0, 0x0040_3d30, 0x0058_75a0, 0x0055_5f60],
        data: [(0x0101_6970, 0x7f7f_ffff), (0x0101_7a10, 0x0000_0000), (0x0101_7a14, 0x40b0_0000)];
    tesnpc_load: 0x0060_2190, [Object(0), Object(1)], floats: true,
        answers: [0x0047_2660, 0x0048_5110, 0x0047_26b0, 0x00ec_5ec0, 0x0047_2890, 0x0048_7050, 0x0048_92d0, 0x0047_27f0, 0x0048_cd90, 0x0040_3d30, 0x0048_17f0, 0x0040_e780, 0x0048_d290, 0x0047_2840, 0x0047_f0b0, 0x0047_f500, 0x0047_d800, 0x0047_cb90, 0x0047_faa0, 0x0047_81e0, 0x0048_6620, 0x0048_61f0, 0x0060_b340, 0x0060_b370, 0x0048_5d50, 0x0048_39c0, 0x00ec_43fb, 0x005a_e3d0, 0x0047_26f0, 0x0057_5690, 0x00ec_408c],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0101_2070, 0x0000_0000), (0x0101_2074, 0x3ff0_0000)];
    tesnpc_compare: 0x0060_3880, [Object(0), Object(1)], floats: true,
        answers: [0x00ec_43fb, 0x0048_5270, 0x00ec_4835, 0x0065_2900, 0x005a_e380, 0x005f_65d0],
        data: [];
    tesnpc_get_head_part_mod_texture_file_name: 0x0060_4310, [Object(0), Word, Object(1), Word], floats: false,
        answers: [0x0048_4ee0, 0x0045_64f0, 0x0040_6d00],
        data: [];
    fn_00606540: 0x0060_6540, [Object(0), Object(1), Object(2), Small], floats: false,
        answers: [0x004a_b250, 0x00ec_43fb, 0x0042_e8c0, 0x005f_1590, 0x004b_f220, 0x004c_8c10, 0x0044_59e0, 0x0093_44a0, 0x0060_47c0, 0x0060_6820, 0x0060_6050, 0x0060_62e0],
        data: [];
    fn_0060bb70: 0x0060_bb70, [Word, Word, Word], floats: false,
        answers: [0x0060_be50],
        data: [];
    fn_0060bba0: 0x0060_bba0, [Word, Word, Word], floats: false,
        answers: [0x0060_be80],
        data: [];
    fn_0060bc10: 0x0060_bc10, [Word, Word, Word, Word], floats: false,
        answers: [0x0060_bed0],
        data: [];
    fn_0060be00: 0x0060_be00, [Word, Word, Word, Word], floats: false,
        answers: [0x0060_c270],
        data: [];
    fn_0060be80: 0x0060_be80, [Word, Word, Word, Word, Word, Word], floats: false,
        answers: [0x0060_c290],
        data: [];
    tes_race_load: 0x0061_0cd0, [Object(0), Object(1)], floats: true,
        answers: [0x0047_2660, 0x0048_5110, 0x0047_26b0, 0x00ec_5ec0, 0x0047_2890, 0x0048_7050, 0x0047_27f0, 0x0048_d290, 0x0090_5820, 0x0048_61f0, 0x0048_0130, 0x0060_b340, 0x0040_3d30, 0x0060_b370, 0x0048_9100, 0x0047_2840, 0x0048_5d50, 0x0048_39c0, 0x00ec_43fb, 0x0061_3810, 0x0040_1030, 0x0061_3910, 0x0048_e3d0, 0x0048_92d0, 0x0061_1db0, 0x0047_26f0, 0x00ec_408c],
        data: [];
    fn_00611e50: 0x0061_1e50, [Object(0)], floats: true,
        answers: [0x0048_55a0, 0x0048_7010, 0x0048_2cb0, 0x0048_d330, 0x0048_bb70, 0x0061_1db0, 0x0048_5e20, 0x0048_5910, 0x0048_56d0, 0x0048_5710, 0x0048_56f0, 0x00ec_5ec0, 0x0048_0100, 0x0048_91d0, 0x0048_9240, 0x0048_e370, 0x005a_e380, 0x0040_1030, 0x0040_3d30, 0x0060_b370, 0x0048_5950, 0x0048_5680, 0x00ec_408c],
        data: [];
    tes_race_get_body_texture: 0x0061_49b0, [Object(0), Word, Word, Word, Word, Small], floats: true,
        answers: [0x0063_3c90, 0x00ec_782f, 0x0066_b0d0, 0x0060_45f0, 0x0061_4640, 0x0040_37d0, 0x00ec_5fce, 0x0045_cec0, 0x0045_68c0, 0x0061_47e0, 0x0061_48f0, 0x00a6_1b90, 0x0040_6d30, 0x0040_6d50, 0x0065_37d0, 0x0065_1b50, 0x0065_2af0, 0x0065_21e0, 0x0065_29a0, 0x00a6_1fb0, 0x0065_b410, 0x0043_8170, 0x00a5_fba0, 0x0043_81b0, 0x00a6_1c50, 0x00ec_408c],
        data: [];
    tes_object_weap_load: 0x0051_f630, [Object(0), Object(1)], floats: true,
        answers: [0x0047_2660, 0x0048_5110, 0x0047_26b0, 0x00ec_5ec0, 0x0047_2890, 0x0048_7050, 0x0048_92d0, 0x0048_a7b0, 0x0048_e3d0, 0x0047_a290, 0x0047_27f0, 0x0048_cd90, 0x0047_2840, 0x0047_81e0, 0x0048_61f0, 0x0040_3d30, 0x0052_0ff0, 0x0066_eba0, 0x0052_14d0, 0x0048_93e0, 0x0040_37f0, 0x0047_26f0, 0x0052_5b20, 0x0052_5a90, 0x00ec_408c],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0101_6248, 0x3f00_0000), (0x0101_e2bc, 0x3dcc_cccd)];
    fn_00523150: 0x0052_3150, [Object(0), Object(1)], floats: true,
        answers: [0x0052_5980, 0x005e_58f0, 0x0048_7f50, 0x00ec_43fb, 0x0052_5700, 0x008b_bc10, 0x0048_cee0, 0x004b_da70, 0x0052_4c40, 0x00a5_9400, 0x0063_3c90, 0x00c5_84a0, 0x0066_b0d0, 0x00a5_b950, 0x004b_6e90, 0x00b5_7e30, 0x00a5_a040, 0x00a5_9c60, 0x0045_cec0, 0x0083_ac30, 0x008b_0dd0, 0x0052_4b80, 0x0052_4be0, 0x0059_a030, 0x0098_07f0, 0x0049_94f0, 0x004b_1550, 0x0045_7990, 0x004b_54c0, 0x0052_4cf0, 0x00c5_5d50, 0x0052_5a90, 0x009a_8bf0, 0x009a_8600, 0x0067_6140, 0x0047_4a80, 0x00a2_55b0, 0x004b_cf60, 0x0052_5b20, 0x0093_44a0, 0x0047_6b70, 0x004e_44b0, 0x004e_4470, 0x009b_ca60, 0x009c_8b90, 0x009c_8c40, 0x004b_d8d0, 0x0057_1b50, 0x0064_6260, 0x0052_4db0],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0101_2070, 0x0000_0000), (0x0101_2074, 0x3ff0_0000), (0x0101_6248, 0x3f00_0000), (0x0101_7a3c, 0x4580_0000), (0x0101_7b70, 0x0000_0000), (0x0101_7b74, 0x408f_4000), (0x0101_ff38, 0x3fc9_0fdb), (0x0101_ff50, 0x40c9_0fdb), (0x0102_3128, 0xa000_0000), (0x0102_312c, 0x3f91_df46), (0x0102_31a0, 0x4400_0000), (0x0102_caf8, 0xc0a0_0000), (0x0102_cafc, 0x42c0_0000)];
}
